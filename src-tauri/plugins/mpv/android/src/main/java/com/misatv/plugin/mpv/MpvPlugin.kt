package com.misatv.plugin.mpv

import android.app.Activity
import android.content.pm.ActivityInfo
import android.graphics.Color
import android.os.Build
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.webkit.WebView
import android.widget.FrameLayout
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import fr.nextv.libmpv.LibMpv
import fr.nextv.libmpv.MpvConfiguration
import fr.nextv.libmpv.MpvPlayer
import fr.nextv.libmpv.command
import fr.nextv.libmpv.onSurfaceCreated
import fr.nextv.libmpv.onSurfaceDestroyed
import fr.nextv.libmpv.onSurfaceSizeChanged
import fr.nextv.libmpv.observeProperty
import fr.nextv.libmpv.play
import fr.nextv.libmpv.pause
import fr.nextv.libmpv.setProperty
import fr.nextv.libmpv.setMediaSource
import fr.nextv.libmpv.tracks
import java.io.File
import java.text.SimpleDateFormat
import java.util.Locale
import java.util.TimeZone
import java.util.concurrent.ConcurrentHashMap

@InvokeArg
class LoadFileArgs {
    lateinit var url: String
    var headers: Map<String, String>? = null
}

@InvokeArg
class SeekArgs {
    var seconds: Double = 0.0
}

@InvokeArg
class RateArgs {
    var rate: Double = 1.0
}

@InvokeArg
class VolumeArgs {
    var volume: Double = 100.0
}

@InvokeArg
class PropertyArgs {
    lateinit var key: String
    var value: String? = null
}

@InvokeArg
class SubtitleArgs {
    lateinit var url: String
    var title: String? = null
    var lang: String? = null
}

@InvokeArg
class OrientationArgs {
    var portrait: Boolean = false
}

@TauriPlugin
class MpvPlugin(private val activity: Activity) : Plugin(activity) {

    private var player: MpvPlayer? = null
    private var surfaceView: SurfaceView? = null
    private var surfaceReady = false
    private var pendingLoad: LoadFileArgs? = null
    // 方向切换会销毁并重建 SurfaceView：记录当前媒体与进度，surface 恢复后
    // 自动重新 setMediaSource 并 seek 回去，否则 mpv 的 vo 挂在旧 surface 上，
    // 表现为反复 VideoReconfig、time-pos 永远停在 0（播放器卡死）。
    private var currentMedia: LoadFileArgs? = null
    private var resumeAfterSurface = false
    private var resumePos = 0.0
    private val props = ConcurrentHashMap<String, Any>()

    override fun load(webView: WebView) {
        webView.setBackgroundColor(Color.TRANSPARENT)
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, error ->
            log(
                "ERROR",
                "uncaught on ${thread.name}: ${error.javaClass.name}: ${error.message}\n" +
                    error.stackTrace.take(12).joinToString("\n") { "  at $it" },
            )
            previous?.uncaughtException(thread, error)
        }
    }

    /**
     * 进入沉浸式全屏：横屏播放时系统导航栏会从底部移到右侧，
     * 挡住控制栏最右边的按钮（截图里被红圈标出的系统返回/主页/菜单）。
     * 对齐上游全屏播放：进入播放器即隐藏状态栏与导航栏，单击屏幕才唤出。
     * API 30+ 用 WindowInsetsController，低版本用 IMMERSIVE_STICKY flag 兜底。
     */
    private fun enterImmersiveFullscreen() {
        activity.runOnUiThread {
            val window = activity.window
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                window.insetsController?.let { c ->
                    c.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                    c.systemBarsBehavior =
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                }
            } else {
                @Suppress("DEPRECATION")
                window.decorView.systemUiVisibility = (
                    View.SYSTEM_UI_FLAG_FULLSCREEN
                        or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    )
            }
        }
    }

    /**
     * libmpv-android 不会自动加载 .so；必须先 load 再调官方初始化。
     * 官方 initializeLibMpv() 用 finally 无条件置 initialized=true，首次失败后无法重试，
     * 所以这里先自行 loadLibrary，拿到真实错误再交给官方方法。
     */
    private fun ensureMpvNative() {
        log("INFO", "ensureMpvNative: begin")
        System.loadLibrary("mpv")
        System.loadLibrary("mpv-android")
        LibMpv.initializeLibMpv()
        log("INFO", "ensureMpvNative: done")
    }

    @Command
    fun create(invoke: Invoke) {
        try {
            log("INFO", "create: begin")
            activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
            enterImmersiveFullscreen()
            if (player == null) {
                ensureMpvNative()
                // 对齐官方示例：默认 MediaCodecEmbed + MediaCodec，vo 初始为 null，
                // 只有 Surface 创建后才切到 mediacodec_embed，避免 GPU vo 无 Surface 时 native 崩溃。
                val config = MpvConfiguration(playerName = "misatv")
                val p = MpvPlayer(config)
                // 竖屏视频（如短剧）在宽屏 Surface 上必须保持原始比例并居中，
                // 不能拉伸铺满：keepaspect + 居中对齐，黑边 letterbox。
                // 对齐上游 _videoView 的 PlayerFit.contain（Center + AspectRatio）。
                checkResult("keepaspect", p.setProperty("keepaspect", "yes"))
                // 夸克网盘 /chunk 分片流（video/x-iso）在 MediaCodec 硬解下会反复
                // VideoReconfig / PlaybackRestart，time-pos 卡在 0（见 2026-12-07 日志）。
                // 改用软解 + 更大缓冲，避免硬解重建死循环；软解对这类分片流更稳。
                checkResult("hwdec", p.setProperty("hwdec", "no"))
                checkResult("cache-pause", p.setProperty("cache-pause", "no"))
                checkResult("cache-secs", p.setProperty("cache-secs", "8"))
                checkResult("demuxer-max-bytes", p.setProperty("demuxer-max-bytes", "32MiB"))
                // video-align-x/y 默认即 0（居中），mpv 会按源比例 letterbox，
                // 竖屏视频在宽屏上自然居中留黑边，无需写入数值属性（避免格式错误）。
                // 不覆盖视频比例：video-aspect-override 保持默认 no（用源比例）。
                // 注意不要在 loadFile 时反复写该属性，部分 libmpv 构建会报
                // ErrorPropertyFormat 并触发 VideoReconfig（表现为播放卡住）。
                observeProperties(p)
                p.registerEventListener { event ->
                    val obj = JSObject()
                    obj.put("type", event.javaClass.simpleName)
                    obj.put("raw", event.toString())
                    if (event is LibMpv.Event.PropertyChange) {
                        // double 属性的观察值来自 MpvDouble(Float)，是未初始化内存的垃圾值；
                        // 直接问内核拿真实值再落缓存，避免 time-pos/duration 污染 UI。
                        val value = when (event.name) {
                            "time-pos", "duration" -> nativeProperty(event.name) ?: 0.0
                            else -> event.value.toPlainValue()
                        }
                        props[event.name] = value
                        // 关键起播属性落盘：loadFile 成功但无画面时，靠这些判断卡在哪一步。
                        when (event.name) {
                            "duration", "time-pos", "pause", "path" ->
                                log("INFO", "prop ${event.name}=$value")
                        }
                    }
                    when (event) {
                        // mpv 内核的真实错误（demuxer / http / vo）只走 LogMessage，
                        // 不记录它就无法区分「流打不开」和「画面被 WebView 盖住」。
                        // level 数值对齐 LibMpv.LogLevel：Warn=30 / Error=20 / Fatal=10。
                        // 不引用 LogLevel.Warn.nativeValue（AAR 里是 internal，跨模块不可见）。
                        is LibMpv.Event.LogMessage ->
                            if (event.level <= 30) {
                                log("MPV", "L${event.level} ${event.prefix}: ${event.text.take(300)}")
                            }
                        is LibMpv.Event.StartFile -> log("INFO", "mpv StartFile: entry=${event.playlistEntryId}")
                        is LibMpv.Event.EndFile ->
                            log("INFO", "mpv EndFile: reason=${event.reason}, error=${event.error}")
                        is LibMpv.Event.SimpleEvent -> when (event) {
                            LibMpv.Event.SimpleEvent.FileLoaded -> log("INFO", "mpv FileLoaded")
                            LibMpv.Event.SimpleEvent.VideoReconfig -> log("INFO", "mpv VideoReconfig")
                            LibMpv.Event.SimpleEvent.AudioReconfig -> log("INFO", "mpv AudioReconfig")
                            LibMpv.Event.SimpleEvent.PlaybackRestart -> log("INFO", "mpv PlaybackRestart")
                            else -> Unit
                        }
                        else -> Unit
                    }
                    trigger("event", obj)
                }
                player = p
                log("INFO", "create: player ready")
            }
            attachSurfaceView()
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "create failed: ${e.javaClass.name}: ${e.message}")
            invoke.reject("mpv create failed: ${e.message}")
        }
    }

    @Command
    fun loadFile(invoke: Invoke) {
        val args = invoke.parseArgs(LoadFileArgs::class.java)
        try {
            if (!surfaceReady || player == null) {
                log("INFO", "loadFile: queued until surface ready (${args.url.take(160)})")
                pendingLoad = args
                invoke.resolve()
                return
            }
            doLoadFile(args.url, args.headers.orEmpty())
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "loadFile failed: ${e.javaClass.name}: ${e.message}")
            invoke.reject("mpv loadfile failed: ${e.message}")
        }
    }

    private fun doLoadFile(url: String, headers: Map<String, String>) {
        val p = player ?: return
        val cleanUrl = url.trim()
        if (cleanUrl.isEmpty()) {
            log("ERROR", "loadFile: empty url")
            return
        }
        // 记住当前媒体，供方向切换后 surface 重建时恢复播放。
        currentMedia = LoadFileArgs().apply { this.url = cleanUrl; this.headers = headers }
        resumeAfterSurface = false
        if (headers.isNotEmpty()) {
            val headerString = headers.entries.joinToString("\r\n") { (k, v) ->
                "${sanitize(k)}: ${sanitize(v)}"
            } + "\r\n"
            checkResult("http-header-fields", p.setProperty("http-header-fields", headerString))
        } else {
            checkResult("http-header-fields", p.setProperty("http-header-fields", ""))
        }
        log("INFO", "loadFile: ${cleanUrl.take(240)}")
        val result = p.setMediaSource(url = cleanUrl)
        if (result != LibMpv.Result.Success) {
            log("ERROR", "loadFile returned $result")
        }
    }

    private fun sanitize(value: String): String =
        value.replace(Regex("[\\r\\n]+"), " ").trim()

    private fun checkResult(name: String, result: LibMpv.Result) {
        if (result != LibMpv.Result.Success) {
            log("ERROR", "$name returned $result")
        }
    }

    @Command
    fun play(invoke: Invoke) {
        try {
            player?.play()
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "play failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    @Command
    fun pause(invoke: Invoke) {
        try {
            player?.pause()
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "pause failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    @Command
    fun seek(invoke: Invoke) {
        val args = invoke.parseArgs(SeekArgs::class.java)
        try {
            val p = player ?: throw IllegalStateException("player not created")
            checkResult(
                "seek",
                p.command(arrayOf<String?>("seek", args.seconds.toString(), "relative")),
            )
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "seek failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    @Command
    fun setRate(invoke: Invoke) {
        val args = invoke.parseArgs(RateArgs::class.java)
        try {
            val p = player ?: throw IllegalStateException("player not created")
            checkResult("speed", p.setProperty("speed", args.rate))
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "setRate failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    @Command
    fun setVolume(invoke: Invoke) {
        val args = invoke.parseArgs(VolumeArgs::class.java)
        try {
            val p = player ?: throw IllegalStateException("player not created")
            checkResult("volume", p.setProperty("volume", args.volume))
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "setVolume failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    /**
     * 切换横竖屏：对齐上游 player_page.dart 的 _applyAndroidOrientation。
     * 竖屏时恢复系统栏、退出沉浸；横屏时重新进入沉浸全屏。
     */
    @Command
    fun setOrientation(invoke: Invoke) {
        val args = invoke.parseArgs(OrientationArgs::class.java)
        try {
            // 切换方向前记录播放进度；surface 重建后据此恢复，避免卡在 0。
            if (currentMedia != null) {
                resumePos = (nativeProperty("time-pos") as? Double) ?: 0.0
                resumeAfterSurface = true
                log("INFO", "setOrientation: 记录恢复进度 resumePos=$resumePos")
            }
            activity.requestedOrientation = if (args.portrait) {
                ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
            } else {
                ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
            }
            activity.runOnUiThread {
                if (args.portrait) {
                    // 竖屏：显示系统栏，避免返回/导航键无法操作。
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                        activity.window.insetsController?.show(
                            WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars()
                        )
                    } else {
                        @Suppress("DEPRECATION")
                        activity.window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_VISIBLE
                    }
                    // 竖屏仍在播放：WebView 背景保持透明，否则会把 mpv Surface 盖住。
                } else {
                    enterImmersiveFullscreen()
                }
            }
            // Tauri Android 插件按 Kotlin 方法名索引命令；Rust mobile.rs 调用的是
            // run_mobile_plugin("setOrientation")，方法名必须一致，否则命令直接被拒
            // （前端 catch 静默吞掉，表现为「全屏按钮没反应」）。
            log("INFO", "setOrientation: portrait=${args.portrait}")
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "setOrientation failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    @Command
    fun destroy(invoke: Invoke) {
        try {
            log("INFO", "destroy: begin")
            val p = player
            surfaceView?.holder?.removeCallback(surfaceCallback)
            surfaceView?.let { (it.parent as? ViewGroup)?.removeView(it) }
            surfaceView = null
            surfaceReady = false
            pendingLoad = null
            currentMedia = null
            resumeAfterSurface = false
            resumePos = 0.0
            p?.onSurfaceDestroyed()
            p?.release()
            player = null
            props.clear()
            activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            log("INFO", "destroy: done")
            invoke.resolve()
        } catch (e: Throwable) {
            log("ERROR", "destroy failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    /**
     * 直接从 mpv 内核读属性值（反射 getNativePlayer）。
     *
     * 不能再用 props 缓存：libmpv AAR 把 double 属性观察事件存成 MpvDouble(Float)，
     * 32 位浮点读 double 会得到未初始化内存的垃圾值（实测 time-pos 出现
     * 4.05E29、-1.5E14、89128.96，duration 出现 1.09E-5），前端据此显示
     * 「123288:44:48」。官方 PlayerUtils 用 nativePlayer.getPropertyDouble /
     * getPropertyInt("time-pos/full")，这里用反射走同一条 JNI 路径。
     */
    private fun nativeProperty(key: String): Any? {
        val p = player ?: return null
        return try {
            // Kotlin internal getter 在字节码里是 public getNativePlayer()；
            // 某些 R8 混淆版本会改名，逐个尝试。
            var jni: Any? = null
            for (name in listOf("getNativePlayer")) {
                jni = try {
                    MpvPlayer::class.java.getDeclaredMethod(name).apply { isAccessible = true }.invoke(p)
                } catch (_: Throwable) { null }
                if (jni != null) break
            }
            jni ?: return null
            val cls = jni.javaClass
            when {
                key == "time-pos" || key == "duration" -> {
                    val v = cls.getMethod("getPropertyDouble", String::class.java)
                        .invoke(jni, key) as? Double
                    // 过滤未初始化内存产生的非法值；负数 / 超大值一律视为无进度。
                    if (v == null || v.isNaN() || v.isInfinite() || v < 0.0 || v > 1.0e9) null else v
                }
                key == "pause" || key == "eof-reached" ->
                    cls.getMethod("getPropertyBoolean", String::class.java)
                        .invoke(jni, key) as? Boolean
                else -> cls.getMethod("getPropertyString", String::class.java)
                    .invoke(jni, key) as? String
            }
        } catch (e: Throwable) {
            log("WARN", "nativeProperty($key) 失败: ${e.javaClass.simpleName}: ${e.message}")
            null
        }
    }

    /** 一次性读取播放状态：直接问 mpv 内核，不用被污染的观察缓存。 */
    @Command
    fun getState(invoke: Invoke) {
        try {
            val obj = JSObject()
            obj.put("timePos", nativeProperty("time-pos") as? Double ?: 0.0)
            obj.put("duration", nativeProperty("duration") as? Double ?: 0.0)
            obj.put("paused", nativeProperty("pause") as? Boolean ?: false)
            obj.put("eofReached", nativeProperty("eof-reached") as? Boolean ?: false)
            obj.put("path", nativeProperty("path") as? String ?: "")
            invoke.resolve(obj)
        } catch (e: Throwable) {
            invoke.reject(e.message)
        }
    }

    @Command
    fun getProperty(invoke: Invoke) {
        val args = invoke.parseArgs(PropertyArgs::class.java)
        try {
            val obj = JSObject()
            val value = nativeProperty(args.key)
            obj.put("value", value?.toString() ?: "")
            invoke.resolve(obj)
        } catch (e: Throwable) {
            invoke.reject(e.message)
        }
    }

    @Command
    fun setProperty(invoke: Invoke) {
        val args = invoke.parseArgs(PropertyArgs::class.java)
        try {
            val p = player ?: throw IllegalStateException("player not created")
            checkResult(args.key, p.setProperty(args.key, args.value ?: ""))
            invoke.resolve()
        } catch (e: Throwable) {
            invoke.reject(e.message)
        }
    }

    /** 返回 track-list 解析出的音轨/字幕/视频轨列表。 */
    @Command
    fun tracks(invoke: Invoke) {
        try {
            val arr = org.json.JSONArray()
            player?.tracks?.forEach { track ->
                val obj = org.json.JSONObject()
                when (track) {
                    is LibMpv.Track.Video -> {
                        obj.put("id", track.id.toLong())
                        obj.put("kind", "video")
                        obj.put("title", "视频 ${track.id} (${track.width}x${track.height})")
                        obj.put("lang", "")
                        obj.put("selected", track.selected)
                        obj.put("external", false)
                    }
                    is LibMpv.Track.Audio -> {
                        obj.put("id", track.id.toLong())
                        obj.put("kind", "audio")
                        obj.put("title", track.name.ifBlank { "音轨 ${track.id}" })
                        obj.put("lang", "")
                        obj.put("selected", track.selected)
                        obj.put("external", false)
                    }
                    is LibMpv.Track.Text -> {
                        obj.put("id", track.id.toLong())
                        obj.put("kind", "sub")
                        obj.put("title", track.name.ifBlank { "字幕 ${track.id}" })
                        obj.put("lang", track.lang ?: "")
                        obj.put("selected", track.selected)
                        obj.put("external", false)
                    }
                }
                arr.put(obj)
            }
            val result = JSObject()
            result.put("tracks", arr)
            invoke.resolve(result)
        } catch (e: Throwable) {
            log("ERROR", "tracks failed: ${e.message}")
            invoke.reject(e.message)
        }
    }

    /** 加载外挂字幕。 */
    @Command
    fun addSubtitle(invoke: Invoke) {
        val args = invoke.parseArgs(SubtitleArgs::class.java)
        try {
            val p = player ?: throw IllegalStateException("player not created")
            checkResult(
                "sub-add",
                p.command(
                    arrayOf<String?>(
                        "sub-add", args.url, "select", args.title ?: "", args.lang ?: "",
                    ),
                ),
            )
            invoke.resolve()
        } catch (e: Throwable) {
            invoke.reject(e.message)
        }
    }

    /** 截图，返回落盘路径。 */
    @Command
    fun screenshot(invoke: Invoke) {
        try {
            val dir = activity.getExternalFilesDir("screenshots")?.absolutePath
                ?: activity.cacheDir.absolutePath
            val p = player ?: throw IllegalStateException("player not created")
            checkResult("screenshot-directory", p.setProperty("screenshot-directory", dir))
            checkResult("screenshot-format", p.setProperty("screenshot-format", "jpg"))
            checkResult("screenshot", p.command(arrayOf<String?>("screenshot")))
            val obj = JSObject()
            obj.put("path", dir)
            invoke.resolve(obj)
        } catch (e: Throwable) {
            invoke.reject(e.message)
        }
    }

    private fun observeProperties(p: MpvPlayer) {
        p.observeProperty("time-pos", LibMpv.Format.Double)
        p.observeProperty("duration", LibMpv.Format.Double)
        p.observeProperty("pause", LibMpv.Format.Flag)
        p.observeProperty("eof-reached", LibMpv.Format.Flag)
        p.observeProperty("path", LibMpv.Format.String)
    }

    private fun LibMpv.Value.toPlainValue(): Any = when (this) {
        is LibMpv.Value.MpvNone -> ""
        is LibMpv.Value.MpvString -> value
        is LibMpv.Value.MpvDouble -> value.toDouble()
        is LibMpv.Value.MpvLong -> value
        is LibMpv.Value.MpvBoolean -> value
    }

    private val surfaceCallback = object : SurfaceHolder.Callback {
        override fun surfaceCreated(holder: SurfaceHolder) {
            log("INFO", "surfaceCreated")
            player?.onSurfaceCreated(holder.surface)
            surfaceReady = true
            val media = currentMedia
            val needResume = resumeAfterSurface && media != null
            when {
                // 方向切换后重建：重新 setMediaSource 并 seek 回原进度，
                // 否则 mpv 的 vo 仍绑定在已销毁的旧 surface，画面卡在 0。
                needResume -> {
                    val pos = resumePos
                    resumeAfterSurface = false
                    log("INFO", "surfaceCreated: 方向切换恢复播放 seek=$pos")
                    doLoadFile(media!!.url, media.headers.orEmpty())
                    // 恢复到切换前的播放进度。
                    if (pos > 0.5) {
                        player?.command(arrayOf<String?>("seek", pos.toString(), "absolute"))
                    }
                }
                pendingLoad != null -> {
                    doLoadFile(pendingLoad!!.url, pendingLoad!!.headers.orEmpty())
                    pendingLoad = null
                }
            }
        }

        override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
            player?.onSurfaceSizeChanged(width, height)
        }

        override fun surfaceDestroyed(holder: SurfaceHolder) {
            log("INFO", "surfaceDestroyed")
            surfaceReady = false
            player?.onSurfaceDestroyed()
        }
    }

    private fun attachSurfaceView() {
        if (surfaceView != null) return
        val view = SurfaceView(activity)
        // 对齐 libmpv-android 官方示例 PlayerView：SurfaceView 用默认 OPAQUE 格式。
        // mediacodec_embed VO 把视频帧直接送进 MediaCodec 的 Surface，透明格式
        // （RGBA_8888 + alpha）会让画面渲染成黑屏 —— 这正是「loadFile 成功但没画面」
        // 的根因之一。ZOrderOnTop=false 让它垫在 WebView 下，WebView 透明区即可见。
        view.setZOrderOnTop(false)

        val decor = activity.window.decorView as ViewGroup
        val params = FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT,
        )
        decor.addView(view, 0, params)
        view.holder.addCallback(surfaceCallback)
        surfaceView = view
    }

    /** 与 Rust 运行日志同目录同格式，native 崩溃前也能留下最后一步。 */
    private fun log(level: String, message: String) {
        try {
            val zone = TimeZone.getTimeZone("Asia/Shanghai")
            val stamp = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.getDefault()).apply {
                timeZone = zone
            }.format(java.util.Date())
            val date = SimpleDateFormat("yyyy-MM-dd", Locale.getDefault()).apply {
                timeZone = zone
            }.format(java.util.Date())
            val dir = File(activity.applicationInfo.dataDir, "logs")
            if (!dir.exists()) dir.mkdirs()
            File(dir, "misatv-$date.log").appendText("$stamp [$level] [mpv] $message\n")
            val cutoff = System.currentTimeMillis() - 7L * 24 * 60 * 60 * 1000
            dir.listFiles { f -> f.name.startsWith("misatv-") && f.name.endsWith(".log") }
                ?.filter { it.lastModified() < cutoff }
                ?.forEach { it.delete() }
        } catch (_: Throwable) {
            // 日志失败不能影响播放
        }
    }
}
