package com.misatv.plugin.spider

import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.ContextWrapper
import android.os.Handler
import android.os.Looper
import dalvik.system.DexClassLoader
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileOutputStream
import java.io.InputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.URLDecoder
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.zip.ZipFile

/**
 * Android 版 TVBox/CatVod 蜘蛛运行器（移植自上游 yagami-hue/MisaTV 的 SpiderHostPlugin.kt）。
 *
 * 加固壳 JAR 结构：classes.dex（转发 stub）+ assets/wexguard_v7|v8.so（native 解密）+ assets 目录下的 .guard 文件（加密真实实现）。
 * 流程：System.load .so → Init.init(Application) 触发 native 解密 guard → DexClassLoader 加载真实蜘蛛 → 反射调用。
 */
internal class SpiderHost(private val activity: Activity) {

    private data class SpiderHolder(val instance: Any, val clazz: Class<*>, val loader: ClassLoader)

    private val appContext: Context = activity.applicationContext

    init {
        // 与 Tauri app_data_dir()/logs 对齐：实测 app_data_dir = /data/user/0/<包名>
        try {
            val dir = File(appContext.applicationInfo.dataDir, "logs")
            com.github.catvod.crawler.SpiderDebug.setLogDir(dir)
        } catch (_: Throwable) {}
    }

    private val loaders = ConcurrentHashMap<String, ClassLoader>()
    private val spiders = ConcurrentHashMap<String, SpiderHolder>()
    private val initializedShells: MutableSet<String> = ConcurrentHashMap.newKeySet()
    /** 每个 dexPath 的壳初始化门闩：并发加载同一 JAR 时，后来者等待首个线程解密完成再取类。 */
    private val shellFutures = ConcurrentHashMap<String, CompletableFuture<Void>>()
    @Volatile private var lastClassName: String? = null

    @Volatile private var driveCookies = mapOf<String, String>()
    @Volatile private var driveSeed = mapOf<String, String>()
    @Volatile private var driveCacheDir = ""

    @Volatile private var proxyPort = 0
    private var proxyServer: ServerSocket? = null
    private val proxyExecutor = Executors.newCachedThreadPool()
    private val workExecutor = Executors.newCachedThreadPool()
    private val mainHandler = Handler(Looper.getMainLooper())

    @Volatile private var boundApp: Application? = null
    fun bindApplication(app: Application?) { if (app != null) boundApp = app }

    // ------------------------------------------------------------------
    // 异步桥：耗时调用离开主线程，回调回主线程
    // ------------------------------------------------------------------
    private fun runAsync(block: () -> Map<String, Any?>, cb: (Map<String, Any?>) -> Unit) {
        workExecutor.execute {
            val reply = try { block() } catch (t: Throwable) { err("host: ${errorChain(t)}") }
            mainHandler.post { cb(reply) }
        }
    }

    fun loadSpider(
        paths: List<String>, className: String, ext: String, cacheDir: String,
        instanceKey: String, cb: (Map<String, Any?>) -> Unit,
    ) = runAsync({ loadSpiderInternal(paths, className, ext, cacheDir, instanceKey) }, cb)

    fun invoke(
        method: String, args: List<String>, className: String, instanceKey: String,
        cb: (Map<String, Any?>) -> Unit,
    ) = runAsync({ invokeInternal(method, args, className, instanceKey) }, cb)

    private fun loadSpiderInternal(
        paths: List<String>, className: String, ext: String, cacheDir: String, instanceKey: String,
    ): Map<String, Any?> {
        return try {
        if (cacheDir.isNotEmpty()) driveCacheDir = cacheDir
        syncDriveInternal()
        if (paths.isEmpty()) throw IllegalArgumentException("paths 为空")
        if (className.isEmpty()) throw IllegalArgumentException("className 为空")

        // Android 14+ 动态代码加载要求文件不可写
        val jars = paths.map { path ->
            val f = File(path)
            if (!f.exists()) throw IllegalArgumentException("蜘蛛文件不存在: $path")
            makeReadOnly(f)
            f
        }
        val dexPath = jars.joinToString(File.pathSeparator) { it.absolutePath }

        // 落 jar 内 assets（.so/.guard）到私有目录，供 System.load 兜底
        val base = appContext.cacheDir
        val assetsDir = File(base, "guard_assets/${dexPath.hashCode()}").apply { mkdirs() }
        for (jar in jars) extractJarAssets(jar, assetsDir)

        val optimizedDir = File(appContext.codeCacheDir, "spider_dex").apply { mkdirs() }
        val loader = loaders.getOrPut(dexPath) {
            SpiderDexClassLoader(dexPath, optimizedDir.absolutePath, assetsDir.absolutePath, jars)
        }

        startProxy()
        val cacheKey = instanceKey.ifEmpty { className }
        if (spiders.containsKey(cacheKey)) {
            lastClassName = cacheKey
            return ok(null, proxyPort)
        }

        val prevTccl = Thread.currentThread().contextClassLoader
        Thread.currentThread().contextClassLoader = loader
        try {
            initShell(dexPath, loader)
            val clazz = Class.forName(className, true, loader)
            val instance = clazz.getDeclaredConstructor().newInstance()
            try {
                clazz.getMethod("init", Context::class.java, String::class.java).invoke(instance, appContext, ext)
            } catch (_: NoSuchMethodException) {
                try { clazz.getMethod("init", Context::class.java).invoke(instance, appContext) } catch (_: NoSuchMethodException) {}
            }
            try {
                val apiCls = Class.forName("com.github.catvod.crawler.SpiderApi", true, loader)
                val api = apiCls.getDeclaredConstructor().newInstance()
                clazz.getMethod("initApi", apiCls).invoke(instance, api)
            } catch (_: Throwable) {}
            spiders[cacheKey] = SpiderHolder(instance, clazz, loader)
            lastClassName = cacheKey
            ok(null, proxyPort)
        } finally {
            Thread.currentThread().contextClassLoader = prevTccl
        }
        } catch (t: Throwable) { err(errorChain(t)) }
    }

    private fun invokeInternal(
        method: String, args: List<String>, className: String, instanceKey: String,
    ): Map<String, Any?> {
        val name = instanceKey.ifEmpty { className.ifEmpty { lastClassName ?: "" } }
        val holder = spiders[name] ?: return err("蜘蛛尚未加载: $name")
        val sp = holder.instance
        val clazz = holder.clazz
        lastClassName = name
        val prevTccl = Thread.currentThread().contextClassLoader
        Thread.currentThread().contextClassLoader = holder.loader
        return try {
            val data = when (method) {
                "homeContent" -> clazz.getMethod("homeContent", Boolean::class.javaPrimitiveType).invoke(sp, true) as? String ?: ""
                "homeVideoContent" -> clazz.getMethod("homeVideoContent").invoke(sp) as? String ?: ""
                "categoryContent" -> {
                    val extend = java.util.LinkedHashMap<String, String>()
                    if (args.size > 2 && args[2].isNotEmpty()) {
                        args[2].split("&").forEach { kv ->
                            val eq = kv.indexOf('=')
                            if (eq > 0) extend[decode(kv.substring(0, eq))] = decode(kv.substring(eq + 1))
                        }
                    }
                    clazz.getMethod("categoryContent", String::class.java, String::class.java,
                        Boolean::class.javaPrimitiveType, java.util.HashMap::class.java)
                        .invoke(sp, args.getOrNull(0) ?: "", args.getOrNull(1) ?: "1", true, extend) as? String ?: ""
                }
                "detailContent" -> {
                    val raw = args.getOrNull(0) ?: ""
                    val ids = if (args.size > 1) args.toMutableList()
                        else if (raw.contains("$$$") || raw.contains("://") || raw.startsWith("{")) mutableListOf(raw)
                        else raw.split(",").toMutableList()
                    clazz.getMethod("detailContent", List::class.java).invoke(sp, ids) as? String ?: ""
                }
                "searchContent" -> {
                    val wd = args.getOrNull(0) ?: ""
                    try {
                        clazz.getMethod("searchContent", String::class.java, Boolean::class.javaPrimitiveType, String::class.java)
                            .invoke(sp, wd, false, args.getOrNull(1) ?: "1") as? String ?: ""
                    } catch (_: NoSuchMethodException) {
                        clazz.getMethod("searchContent", String::class.java, Boolean::class.javaPrimitiveType)
                            .invoke(sp, wd, false) as? String ?: ""
                    }
                }
                "playerContent" -> {
                    val flag = args.getOrNull(0) ?: ""
                    val playId = args.getOrNull(1) ?: ""
                    val vips = (args.getOrNull(2) ?: "").split(",").map { it.trim() }.filter { it.isNotEmpty() }.toMutableList()
                    DriveLoginGuard.skip(sp, flag, holder.loader)
                    com.github.catvod.crawler.SpiderDebug.clearRecent()
                    clazz.getMethod("playerContent", String::class.java, String::class.java, List::class.java)
                        .invoke(sp, flag, playId, vips) as? String ?: ""
                }
                "liveContent" -> clazz.getMethod("liveContent", String::class.java).invoke(sp, args.getOrNull(0) ?: "") as? String ?: ""
                "proxy" -> {
                    val params = java.util.LinkedHashMap<String, String>()
                    if (args.isNotEmpty() && args[0].isNotEmpty()) {
                        try { val o = JSONObject(args[0]); o.keys().forEach { params[it] = o.optString(it) } } catch (_: Throwable) {}
                    }
                    val ret = try { clazz.getMethod("proxy", Map::class.java).invoke(sp, params) } catch (_: NoSuchMethodException) { null }
                    ret?.let { toProxyJson(it) } ?: ""
                }
                else -> return err("未知方法: $method")
            }
            mapOf("ok" to true, "data" to data)
        } catch (t: Throwable) { err(errorChain(t)) } finally {
            Thread.currentThread().contextClassLoader = prevTccl
        }
    }

    // ------------------------------------------------------------------
    // 加固壳原生解包
    // ------------------------------------------------------------------
    private fun initShell(dexPath: String, loader: ClassLoader) {
        // 并发加载同一 JAR：只有拿到新建 future 的线程负责解密，其余线程等待其完成。
        val fresh = CompletableFuture<Void>()
        val future = shellFutures.putIfAbsent(dexPath, fresh) ?: fresh
        val owner = future === fresh
        if (!owner) {
            future.join() // 异常会以 CompletionException 抛出，交给上层 err()
            return
        }
        try {
            if (initializedShells.add(dexPath)) {
                val initCls = try { Class.forName("com.github.catvod.spider.Init", false, loader) }
                    catch (_: ClassNotFoundException) { null }
                if (initCls != null) {
                    val methods = initCls.declaredMethods.filter { it.name == "init" }
                    val target = methods.firstOrNull { m ->
                        val ps = m.parameterTypes; ps.size == 1 && ps[0].isAssignableFrom(Application::class.java)
                    } ?: methods.firstOrNull { it.parameterTypes.isEmpty() }
                    if (target != null) {
                        val app = if (target.parameterTypes.isEmpty()) null else applicationObject()
                        if (target.parameterTypes.isNotEmpty() && app == null)
                            throw IllegalStateException("无法取得 Application: ${contextDiagnostics()}")
                        target.isAccessible = true
                        if (target.parameterTypes.isEmpty()) target.invoke(null) else target.invoke(null, app)
                    }
                }
            }
            future.complete(null)
        } catch (t: Throwable) {
            initializedShells.remove(dexPath)
            shellFutures.remove(dexPath, future)
            future.completeExceptionally(t)
            throw t
        }
    }

    private fun applicationObject(): Application? {
        boundApp?.let { return it }
        try { (appContext.applicationContext as? Application)?.let { return it } } catch (_: Throwable) {}
        var ctx: Context? = appContext
        var hops = 0
        val seen = java.util.Collections.newSetFromMap(java.util.IdentityHashMap<Context, Boolean>())
        while (ctx != null && hops++ < 8 && seen.add(ctx)) {
            if (ctx is Application) return ctx
            try { (ctx.applicationContext as? Application)?.let { return it } } catch (_: Throwable) {}
            ctx = (ctx as? ContextWrapper)?.baseContext
        }
        for (spec in arrayOf("android.app.ActivityThread" to "currentApplication", "android.app.AppGlobals" to "getInitialApplication")) {
            try {
                val m = Class.forName(spec.first).getDeclaredMethod(spec.second).apply { isAccessible = true }
                (m.invoke(null) as? Application)?.let { return it }
            } catch (_: Throwable) {}
        }
        // ContextImpl.mPackageInfo.mApplication 兜底
        try {
            var base: Context? = appContext
            repeat(8) { base = (base as? ContextWrapper)?.baseContext ?: base }
            base?.let { b ->
                val pkg = b.javaClass.getDeclaredField("mPackageInfo").apply { isAccessible = true }.get(b)
                (pkg.javaClass.getDeclaredField("mApplication").apply { isAccessible = true }
                    .get(pkg) as? Application)?.let { return it }
            }
        } catch (_: Throwable) {}
        return null
    }

    private fun contextDiagnostics(): String = "appContext=${appContext.javaClass.name}, boundApp=${boundApp?.javaClass?.name}"

    /** 把 jar 内 assets/ 下的 .so/.guard 落到私有目录。.so 补 lib 前缀别名。 */
    private fun extractJarAssets(jar: File, outDir: File) {
        try {
            outDir.mkdirs()
            ZipFile(jar).use { zip ->
                val entries = zip.entries()
                while (entries.hasMoreElements()) {
                    val entry = entries.nextElement()
                    val name = entry.name
                    if (entry.isDirectory || !name.startsWith("assets/")) continue
                    val target = File(outDir, name.removePrefix("assets/"))
                    if (!target.canonicalPath.startsWith(outDir.canonicalPath + File.separator)) continue
                    if (target.exists() && target.length() == entry.size) continue
                    target.parentFile?.mkdirs()
                    zip.getInputStream(entry).use { input -> FileOutputStream(target).use { out -> input.copyTo(out) } }
                    if (name.endsWith(".so")) {
                        makeReadOnly(target)
                        val leaf = target.name
                        if (!leaf.startsWith("lib")) {
                            val alias = File(target.parentFile, "lib$leaf")
                            if (!alias.exists()) { target.copyTo(alias, overwrite = true); makeReadOnly(alias) }
                        }
                    }
                }
            }
        } catch (_: Throwable) {}
    }

    // ------------------------------------------------------------------
    // 网盘凭据同步（对齐壳读取路径）
    // ------------------------------------------------------------------
    fun syncDrive(cookies: Map<String, String>, seed: Map<String, String>, cacheDir: String): Map<String, Any?> = try {
        driveCookies = cookies; driveSeed = seed
        if (cacheDir.isNotEmpty()) driveCacheDir = cacheDir
        syncDriveInternal()
        ok(null)
    } catch (t: Throwable) { err(errorChain(t)) }

    private fun syncDriveInternal() {
        try {
            if (driveCacheDir.isNotEmpty()) {
                File(driveCacheDir).mkdirs()
                System.setProperty("tvbox.spiderCacheDir", driveCacheDir)
            }
            System.setProperty("java.io.tmpdir", appContext.cacheDir.absolutePath)
            // 部分壳家族读系统属性而不是 SharedPreferences；两者都写，避免
            // 走到 Go 多线程取流并报「Go多线程启动失败」。
            System.setProperty("pan.thread_proxy_mode", "java")
        } catch (_: Throwable) {}

        val prefKeys = mapOf(
            "quark" to listOf("Wex_quark_cookie"), "uc" to listOf("Wex_ucpan_cookie"),
            "baidu" to listOf("Wex_baidu_cookie"),
            "115" to listOf("Wex_pan115_cookie", "Wex_115_cookie", "115_cookie", "cookie_115", "pan115_cookie"),
            "thunder" to listOf("thunderCfg", "Wex_thunder_token"),
            "guangya" to listOf("Wex_GuangYa_Cache", "Wex_guangya_token"),
        )
        try {
            val edit = appContext.getSharedPreferences("NewWexFnw_preferences", Context.MODE_PRIVATE).edit()
            for ((provider, keys) in prefKeys) {
                val value = driveCookies[provider].orEmpty().ifEmpty { if (provider == "aliyun") driveCookies["ali"].orEmpty() else "" }
                for (key in keys) if (value.isNotEmpty()) edit.putString(key, formatWexPref(key, value))
            }
            edit.putString("pan.thread_proxy_mode", "java")
            for ((k, v) in driveSeed) if (k.isNotEmpty() && v.isNotEmpty()) edit.putString(k, v)
            edit.apply()
        } catch (_: Throwable) {}

        val fileNames = mapOf(
            "quark" to listOf(".quarkcookie", "quark_cookie.txt"),
            "uc" to listOf(".ucpancookie", "uc_cookie.txt"),
            "baidu" to listOf(".baiducookie", "baidu_cookie.txt", "baidu.txt"),
            "115" to listOf(".115cookie", "115_cookie.txt", "115.txt"),
            "bili" to listOf("bili_cookie.txt", ".bilicookie"),
        )
        val roots = mutableSetOf<File>()
        try {
            appContext.filesDir?.let { roots.add(File(it, "TV")); roots.add(File(it, "files/TV")); roots.add(File(it, "TVBox")) }
            roots.add(appContext.getDir("TV", Context.MODE_PRIVATE))
            roots.add(File(appContext.dataDir, "files/TV"))
            roots.add(File(appContext.cacheDir, "TVBox"))
            if (driveCacheDir.isNotEmpty()) roots.add(File(driveCacheDir, "files/TV"))
        } catch (_: Throwable) {}
        for ((provider, names) in fileNames) {
            val value = driveCookies[provider].orEmpty()
            if (value.isEmpty()) continue
            for (root in roots) for (name in names) {
                try { root.mkdirs(); File(root, name).writeText(value) } catch (_: Throwable) {}
            }
        }
    }

    private fun formatWexPref(key: String, raw: String): String {
        val trimmed = raw.trim()
        return when (key) {
            "Wex_GuangYa_Cache" -> {
                var tokenType = "Bearer"; var access = ""; var refresh = ""
                if (trimmed.startsWith("{")) try {
                    val o = JSONObject(trimmed)
                    tokenType = o.optString("token_type").ifEmpty { o.optString("tokenType") }.ifEmpty { "Bearer" }
                    access = o.optString("access_token").ifEmpty { o.optString("accessToken") }
                    refresh = o.optString("refresh_token").ifEmpty { o.optString("refreshToken") }
                } catch (_: Throwable) { refresh = trimmed } else refresh = trimmed
                JSONObject().put("token_type", tokenType).put("access_token", access).put("refresh_token", refresh).toString()
            }
            else -> trimmed
        }
    }

    // ------------------------------------------------------------------
    // 进程内 HTTP 代理（壳返回的 127.0.0.1 取流地址）
    // ------------------------------------------------------------------
    @Synchronized
    private fun startProxy() {
        if (proxyServer?.isClosed == false && proxyPort > 0) return
        try {
            val server = ServerSocket(0, 50, InetAddress.getLoopbackAddress())
            proxyPort = server.localPort
            proxyServer = server
            proxyExecutor.execute {
                while (!server.isClosed) {
                    try {
                        val sock = server.accept() ?: break
                        proxyExecutor.execute { handleProxy(sock) }
                    } catch (_: Throwable) { if (server.isClosed) break }
                }
            }
        } catch (_: Throwable) { proxyServer = null; proxyPort = 0 }
    }

    private fun handleProxy(sock: java.net.Socket) {
        try {
            sock.soTimeout = 30000
            val reader = sock.getInputStream().bufferedReader()
            val parts = (reader.readLine() ?: return).split(" ")
            if (parts.size < 2) return
            val isHead = parts[0].equals("HEAD", true)
            val uri = java.net.URI.create("http://localhost" + parts[1])
            val params = java.util.LinkedHashMap<String, String>()
            uri.query?.split("&")?.forEach { pair ->
                val eq = pair.indexOf('=')
                if (eq > 0) params[decode(pair.substring(0, eq))] = decode(pair.substring(eq + 1))
            }
            val rawPath = uri.rawPath ?: ""
            if (rawPath.startsWith("/proxy/")) {
                val sub = rawPath.removePrefix("/proxy/")
                val idx = sub.indexOf('/')
                if (!params.containsKey("do")) params["do"] = decode(if (idx >= 0) sub.substring(0, idx) else sub)
                params["path"] = decode(sub)
            }
            while (true) {
                val line = reader.readLine() ?: break
                if (line.isEmpty()) break
                val colon = line.indexOf(':')
                if (colon > 0) params.putIfAbsent(line.substring(0, colon).trim().lowercase(), line.substring(colon + 1).trim())
            }
            val out = if (params["do"] == "ck") ProxyResp(200, "text/plain", "ok".toByteArray(), null)
                else invokeProxy(params)
            val headers = buildString {
                append("HTTP/1.1 ${out.status} OK\r\n")
                out.contentType?.let { append("Content-Type: $it\r\n") }
                out.bytes?.let { append("Content-Length: ${it.size}\r\n") }
                append("Access-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n")
            }
            val os = sock.getOutputStream()
            os.write(headers.toByteArray())
            if (!isHead) out.bytes?.let { os.write(it) }
            os.flush()
        } catch (_: Throwable) {} finally { try { sock.close() } catch (_: Throwable) {} }
    }

    private data class ProxyResp(val status: Int, val contentType: String?, val bytes: ByteArray?, val stream: InputStream?)

    private fun invokeProxy(params: Map<String, String>): ProxyResp {
        val holder = lastClassName?.let { spiders[it] }
            ?: return ProxyResp(500, "text/plain", "spider not loaded".toByteArray(), null)
        return try {
            var ret: Any? = try {
                Class.forName("com.github.catvod.spider.Proxy", true, holder.loader)
                    .getMethod("proxy", Map::class.java).invoke(null, params)
            } catch (_: Throwable) { null }
            if (ret == null) ret = try { holder.clazz.getMethod("proxy", Map::class.java).invoke(holder.instance, params) } catch (_: Throwable) { null }
            val arr = ret as? Array<*>
            if (arr != null && arr.size >= 3) {
                val status = (arr[0] as? Number)?.toInt() ?: 200
                val ct = arr[1] as? String
                val bytes = when (val b = arr[2]) {
                    is ByteArray -> b
                    is InputStream -> b.readBytes()
                    is String -> b.toByteArray()
                    else -> null
                }
                ProxyResp(status, ct, bytes, null)
            } else ProxyResp(200, "text/plain", (ret?.toString() ?: "").toByteArray(), null)
        } catch (t: Throwable) { ProxyResp(500, "text/plain", errorChain(t).toByteArray(), null) }
    }

    fun unload(): Map<String, Any?> {
        spiders.clear(); loaders.clear(); lastClassName = null
        try { proxyServer?.close() } catch (_: Throwable) {}
        proxyServer = null; proxyPort = 0
        return ok(null)
    }

    fun proxyPort(): Int = proxyPort

    // ------------------------------------------------------------------
    // 工具
    // ------------------------------------------------------------------
    private fun ok(data: Any?, port: Int = 0): Map<String, Any?> =
        mapOf("ok" to true, "data" to (data ?: ""), "proxyPort" to port)
    private fun err(msg: String): Map<String, Any?> {
        com.github.catvod.crawler.SpiderDebug.log(msg)
        return mapOf("ok" to false, "error" to msg)
    }

    private fun errorChain(t: Throwable): String {
        val parts = mutableListOf<String>(); var cur: Throwable? = t; var hops = 0
        while (cur != null && hops++ < 6) {
            val m = cur.message
            parts.add(cur.javaClass.name + if (m.isNullOrEmpty()) "" else ": $m")
            cur = cur.cause
        }
        return parts.joinToString(" <- ")
    }

    private fun decode(s: String): String = try { URLDecoder.decode(s, "UTF-8") } catch (_: Throwable) { s }

    private fun toProxyJson(ret: Any): String {
        val arr = ret as? Array<*> ?: return ""
        val o = JSONObject()
        o.put("status", (arr.getOrNull(0) as? Number)?.toInt() ?: 200)
        o.put("contentType", arr.getOrNull(1)?.toString() ?: "")
        o.put("data", when (val b = arr.getOrNull(2)) {
            is ByteArray -> String(b, charset("UTF-8"))
            is InputStream -> String(b.readBytes(), charset("UTF-8"))
            else -> b?.toString() ?: ""
        })
        return o.toString()
    }

    private fun makeReadOnly(file: File): Boolean {
        if (!file.exists()) return false
        if (file.canWrite()) file.setReadOnly()
        if (file.canWrite()) try { Runtime.getRuntime().exec(arrayOf("/system/bin/chmod", "444", file.absolutePath)).waitFor() } catch (_: Throwable) {}
        return !file.canWrite()
    }

    /** 自定义 DexClassLoader：显式从 jar(zip) 读 assets 资源（各版本 BaseDexClassLoader 支持不一）。 */
    private class SpiderDexClassLoader(
        dexPath: String, optimizedDir: String, libraryPath: String, private val jars: List<File>,
    ) : DexClassLoader(dexPath, optimizedDir, libraryPath, SpiderDexClassLoader::class.java.classLoader) {
        private fun jarEntryUrl(name: String): java.net.URL? {
            val key = name.removePrefix("/")
            for (jar in jars) {
                try {
                    ZipFile(jar).use { zip ->
                        if (zip.getEntry(key) == null) return@use
                        return java.net.URL("jar:" + jar.toURI().toURL().toExternalForm() + "!/" + key)
                    }
                } catch (_: Throwable) {}
            }
            return null
        }

        override fun getResourceAsStream(name: String): InputStream? {
            if (name.isEmpty()) return null
            val key = name.removePrefix("/")
            for (jar in jars) {
                try {
                    ZipFile(jar).use { zip ->
                        val entry = zip.getEntry(key) ?: return@use
                        val bytes = zip.getInputStream(entry).use { it.readBytes() }
                        return ByteArrayInputStream(bytes)
                    }
                } catch (_: Throwable) {}
            }
            return super.getResourceAsStream(name)
        }

        override fun findResource(name: String?): java.net.URL? {
            if (name.isNullOrEmpty()) return super.findResource(name)
            return jarEntryUrl(name) ?: super.findResource(name)
        }

        override fun getResource(name: String?): java.net.URL? {
            if (name.isNullOrEmpty()) return super.getResource(name)
            // 壳的 assets/* 优先取 jar 内的副本，别被宿主 APK 同名资源遮蔽。
            return jarEntryUrl(name) ?: super.getResource(name)
        }

        override fun getResources(name: String?): java.util.Enumeration<java.net.URL> {
            if (name.isNullOrEmpty()) return super.getResources(name)
            val own = jarEntryUrl(name) ?: return super.getResources(name)
            val rest = try {
                super.getResources(name)
            } catch (_: Throwable) {
                java.util.Collections.emptyEnumeration<java.net.URL>()
            }
            val list = mutableListOf(own)
            while (rest.hasMoreElements()) list.add(rest.nextElement())
            return java.util.Collections.enumeration(list)
        }
    }
}
