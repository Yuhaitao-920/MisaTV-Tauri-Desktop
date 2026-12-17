package com.misatv.plugin.sniff

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.app.Dialog
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.webkit.CookieManager
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.net.HttpURLConnection
import java.net.URI
import java.net.URL
import java.util.Locale

@InvokeArg
class SniffArgs {
    lateinit var url: String
    var headers: Map<String, String> = emptyMap()
    var click: String = ""
    var timeoutMs: Int = 20000
}

@InvokeArg
class DriveLoginArgs {
    lateinit var provider: String
    var name: String = ""
    lateinit var loginUrl: String
    var scope: String = ""
    var authCookies: List<String> = emptyList()
    var cookieScopes: List<String> = emptyList()
    var readyCookies: List<String> = emptyList()
    var checkUrl: String = ""
    var checkReferer: String = ""
    var hint: String = ""
    var isolate: Boolean = false
    var loginSelectors: List<String> = emptyList()
    var hideSelectors: List<String> = emptyList()
    var extraCss: String = ""
    var useLocalStorageToken: Boolean = false
    var timeoutMs: Int = 180000
}

/**
 * 对齐上游 yagami-hue/MisaTV 的网页嗅探：隐藏 WebView 打开解析页，
 * hook XHR/fetch、抓资源请求、扫 video/source/iframe，命中 m3u8 立即返回。
 */
@TauriPlugin
class SniffPlugin(private val activity: Activity) : Plugin(activity) {
    private val handler = Handler(Looper.getMainLooper())

    @Volatile
    private var busy = false

    /**
     * 对齐上游 SafeArea：把 Android 状态栏 / 导航栏高度交给前端，避免页面内容顶到状态栏下面。
     * 单位是 dp（Web CSS px），前端注入到 CSS 变量 --safe-top / --safe-bottom。
     */
    @Command
    fun window_insets(invoke: Invoke) {
        val density = activity.resources.displayMetrics.density
        fun pxToDp(px: Int): Float = if (density > 0f) px / density else 0f
        fun dimen(name: String): Int {
            val id = activity.resources.getIdentifier(name, "dimen", "android")
            return if (id > 0) activity.resources.getDimensionPixelSize(id) else 0
        }
        val result = JSObject()
        result.put("top", pxToDp(dimen("status_bar_height")).toDouble())
        result.put("bottom", pxToDp(dimen("navigation_bar_height")).toDouble())
        invoke.resolve(result)
    }

    @Command
    fun sniff(invoke: Invoke) {
        val args = try {
            invoke.parseArgs(SniffArgs::class.java)
        } catch (e: Exception) {
            respond(invoke, false, error = "嗅探参数无效: ${e.message ?: e.javaClass.simpleName}")
            return
        }
        if (busy) {
            respond(invoke, false, error = "已有嗅探窗口在运行")
            return
        }
        busy = true
        activity.runOnUiThread {
            try {
                Session(invoke, args).start()
            } catch (e: Exception) {
                busy = false
                respond(invoke, false, error = "启动嗅探失败: ${e.message ?: e.javaClass.simpleName}")
            }
        }
    }

    /**
     * 对齐上游 drive_web_login_dialog：在应用内打开网盘官方登录页（页面自带二维码），
     * 扫完码后从 CookieManager 取会话 Cookie，并用官方 member/info 接口确认登录态。
     */
    @Command
    fun drive_login(invoke: Invoke) {
        val args = try {
            invoke.parseArgs(DriveLoginArgs::class.java)
        } catch (e: Exception) {
            respondLogin(invoke, false, error = "登录参数无效: ${e.message ?: e.javaClass.simpleName}")
            return
        }
        activity.runOnUiThread {
            try {
                LoginSession(invoke, args).start()
            } catch (e: Exception) {
                respondLogin(invoke, false, error = "启动登录窗口失败: ${e.message ?: e.javaClass.simpleName}")
            }
        }
    }

    private fun respondLogin(
        invoke: Invoke,
        ok: Boolean,
        cookie: String = "",
        nickname: String = "",
        error: String = "",
    ) {
        val obj = JSObject()
        obj.put("ok", ok)
        obj.put("cookie", cookie)
        obj.put("nickname", nickname)
        obj.put("error", error)
        invoke.resolve(obj)
    }

    private fun respond(
        invoke: Invoke,
        ok: Boolean,
        url: String = "",
        headers: Map<String, String> = emptyMap(),
        via: String = "",
        error: String = "",
    ) {
        val obj = JSObject()
        obj.put("ok", ok)
        obj.put("url", url)
        obj.put("via", via)
        obj.put("error", error)
        val hs = JSObject()
        for ((k, v) in headers) hs.put(k, v)
        obj.put("headers", hs)
        invoke.resolve(obj)
    }

    @SuppressLint("SetJavaScriptEnabled")
    private inner class LoginSession(private val invoke: Invoke, private val args: DriveLoginArgs) {
        private var dialog: Dialog? = null
        private var webView: WebView? = null
        private var statusView: TextView? = null
        private var done = false
        private var storageCleared = false

        private val scopes: List<String> = run {
            val derived = try {
                val uri = URI(args.loginUrl)
                if (uri.scheme != null && uri.host != null) "${uri.scheme}://${uri.host}" else ""
            } catch (_: Exception) { "" }
            (listOf(args.scope) + args.cookieScopes + listOf(derived))
                .filter { it.isNotBlank() }.distinct()
        }

        private fun dp(value: Float): Int =
            TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, activity.resources.displayMetrics).toInt()

        private fun cookieJar(): LinkedHashMap<String, String> {
            val manager = CookieManager.getInstance()
            val merged = LinkedHashMap<String, String>()
            for (scope in scopes) {
                val raw = manager.getCookie(scope).orEmpty()
                for (part in raw.split(';')) {
                    val eq = part.indexOf('=')
                    if (eq <= 0) continue
                    val key = part.substring(0, eq).trim()
                    val value = part.substring(eq + 1).trim()
                    if (key.isNotEmpty() && value.isNotEmpty()) merged.putIfAbsent(key, value)
                }
            }
            return merged
        }

        private fun collectCookies(): String =
            cookieJar().entries.joinToString("; ") { "${it.key}=${it.value}" }

        /** 对齐上游 _isLoggedIn / _isReady：任一 authCookie 有效即可，readyCookies 必须齐全。 */
        private fun isLoggedIn(): Boolean {
            val jar = cookieJar()
            if (jar.isEmpty()) return false
            if (args.authCookies.isEmpty()) return true
            return args.authCookies.any { name -> jar[name]?.length?.let { it >= 6 } == true }
        }

        private fun isReady(): Boolean {
            if (args.readyCookies.isEmpty()) return true
            val jar = cookieJar()
            return args.readyCookies.all { name -> jar[name]?.length?.let { it >= 6 } == true }
        }

        /** 上游 refresh*Session 的等价实现：官方 member/info 返回 code=0 才算登录态。 */
        private fun validate(cookie: String): Boolean {
            if (args.checkUrl.isEmpty()) return true
            return try {
                val connection = URL(args.checkUrl).openConnection() as HttpURLConnection
                connection.requestMethod = "GET"
                connection.connectTimeout = 8000
                connection.readTimeout = 8000
                connection.setRequestProperty("User-Agent", DESKTOP_UA)
                connection.setRequestProperty("Referer", args.checkReferer.ifEmpty { args.loginUrl })
                connection.setRequestProperty("Cookie", cookie)
                val code = connection.responseCode
                val text = connection.inputStream.bufferedReader().use { it.readText() }
                connection.disconnect()
                val json = JSONObject(text)
                code == 200 && (json.optInt("code", -1) == 0 || json.optJSONObject("data") != null)
            } catch (_: Exception) {
                false
            }
        }

        private fun finish(ok: Boolean, cookie: String = "", error: String = "") {
            if (done) return
            done = true
            handler.removeCallbacksAndMessages(null)
            try { dialog?.dismiss() } catch (_: Exception) {}
            respondLogin(invoke, ok, cookie, "", error)
        }

        /** 1:1 移植上游 _buildLoginScript：隐藏营销区，把登录卡片/二维码摆到视口中央。 */
        private fun isolationScript(): String {
            val login = JSONArray(); args.loginSelectors.forEach { login.put(it) }
            val hide = JSONArray(); args.hideSelectors.forEach { hide.put(it) }
            val cfg = JSONObject().apply {
                put("login", login)
                put("hide", hide)
                put("css", args.extraCss)
            }.toString()
            return """
(function () {
  var cfg = $cfg;
  var style = document.getElementById('__kniephos_login_style');
  if (!style) {
    style = document.createElement('style');
    style.id = '__kniephos_login_style';
    (document.head || document.documentElement).appendChild(style);
  }
  style.textContent = cfg.css || '';

  (cfg.hide || []).forEach(function (sel) {
    Array.prototype.forEach.call(document.querySelectorAll(sel), function (el) {
      el.style.setProperty('display', 'none', 'important');
    });
  });

  function keep(el) {
    var tag = (el.tagName || '').toLowerCase();
    if (tag === 'iframe' || tag === 'canvas' || tag === 'img' || tag === 'input' || tag === 'form') return true;
    var hint = ((el.className || '') + ' ' + (el.id || '')).toString();
    return /login|qrcode|qr|code|account|passport|tab|sms|phone/i.test(hint);
  }

  var target = null;
  var selectors = cfg.login || [];
  for (var i = 0; i < selectors.length && !target; i++) {
    target = document.querySelector(selectors[i]);
  }
  if (!target) return;

  var chain = [];
  var node = target;
  while (node && node.parentElement && node.parentElement !== document.documentElement) {
    var parent = node.parentElement;
    Array.prototype.forEach.call(parent.children, function (sib) {
      if (sib === node || sib.contains(target) || keep(sib)) return;
      sib.style.setProperty('display', 'none', 'important');
    });
    chain.push(parent);
    node = parent;
  }
  if (node && node.parentElement === document.documentElement) {
    Array.prototype.forEach.call(node.parentElement.children, function (sib) {
      if (sib === node || sib.contains(target) || keep(sib)) return;
      sib.style.setProperty('display', 'none', 'important');
    });
  }

  chain.forEach(function (el, index) {
    el.style.setProperty('display', 'flex', 'important');
    el.style.setProperty('align-items', 'center', 'important');
    el.style.setProperty('justify-content', 'center', 'important');
    el.style.setProperty('width', '100%', 'important');
    el.style.setProperty('max-width', 'none', 'important');
    el.style.setProperty('min-width', '0', 'important');
    el.style.setProperty('margin', '0', 'important');
    el.style.setProperty('padding', '0', 'important');
    el.style.setProperty('transform', 'none', 'important');
    el.style.setProperty('overflow', 'visible', 'important');
    el.style.setProperty('float', 'none', 'important');
    if (index === chain.length - 1) {
      el.style.setProperty('height', 'auto', 'important');
      el.style.setProperty('min-height', '100vh', 'important');
    }
  });
  document.documentElement.style.setProperty('overflow', 'hidden', 'important');
  if (document.body) {
    document.body.style.setProperty('overflow', 'hidden', 'important');
    document.body.style.setProperty('background', '#fff', 'important');
  }
  window.scrollTo(0, 0);
  try { target.scrollIntoView({ block: 'center', inline: 'center' }); } catch (e) {}
})();
""".trimIndent()
        }

        private val poll = object : Runnable {
            override fun run() {
                if (done) return
                val cookie = collectCookies()
                if (cookie.isNotEmpty() && isLoggedIn() && isReady()) {
                    Thread {
                        val valid = validate(cookie)
                        activity.runOnUiThread {
                            if (valid) finish(true, cookie) else scheduleNext()
                        }
                    }.start()
                } else {
                    scheduleNext()
                }
            }
        }

        private fun scheduleNext() {
            if (done) return
            handler.postDelayed(poll, 1500)
        }

        private fun manualCookie() {
            val input = EditText(activity).apply {
                inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
                hint = "粘贴 Cookie"
                setText(collectCookies())
            }
            AlertDialog.Builder(activity)
                .setTitle("手动 Cookie")
                .setView(input)
                .setNegativeButton("取消", null)
                .setPositiveButton("保存") { _, _ ->
                    val cookie = input.text.toString().trim()
                    if (cookie.isEmpty()) finish(false, error = "没有拿到登录 Cookie")
                    else finish(true, cookie)
                }
                .show()
        }

        private fun reload() {
            if (done) return
            statusView?.text = "正在重新加载…"
            storageCleared = false
            val web = webView ?: return
            web.evaluateJavascript("try{localStorage.clear();sessionStorage.clear();}catch(e){}") { web.reload() }
        }

        private fun smallButton(label: String, click: () -> Unit): Button = Button(activity).apply {
            text = label
            textSize = 12f
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            setOnClickListener { click() }
        }

        fun start() {
            val metrics = activity.resources.displayMetrics
            val width = (metrics.widthPixels - dp(32f)).coerceAtLeast(dp(280f)).coerceAtMost(dp(660f))
            val height = (metrics.heightPixels * 0.9f).toInt().coerceAtLeast(dp(420f)).coerceAtMost(dp(820f))

            val title = TextView(activity).apply {
                text = "登录 ${args.name.ifEmpty { args.provider }}"
                setTextColor(Color.rgb(28, 32, 28))
                textSize = 16f
                setTypeface(typeface, android.graphics.Typeface.BOLD)
            }
            val hint = TextView(activity).apply {
                text = args.hint.ifEmpty { "在下方官方网页中扫码登录，成功后自动读取 Cookie" }
                setTextColor(Color.rgb(110, 118, 110))
                textSize = 12f
                setPadding(0, dp(3f), 0, 0)
            }
            val titleTexts = LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                addView(title)
                addView(hint)
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
            }
            val close = TextView(activity).apply {
                text = "✕"
                textSize = 20f
                setTextColor(Color.rgb(110, 118, 110))
                setPadding(dp(8f), 0, dp(4f), 0)
                setOnClickListener { finish(false, error = "用户取消") }
            }
            val head = LinearLayout(activity).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(dp(18f), dp(14f), dp(8f), dp(10f))
                addView(titleTexts)
                addView(close)
            }
            fun divider() = View(activity).apply {
                setBackgroundColor(Color.rgb(230, 232, 230))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1f))
            }

            val web = WebView(activity).apply {
                settings.javaScriptEnabled = true
                settings.domStorageEnabled = true
                settings.loadWithOverviewMode = true
                settings.useWideViewPort = true
                settings.builtInZoomControls = true
                settings.displayZoomControls = false
                settings.userAgentString = DESKTOP_UA
                CookieManager.getInstance().setAcceptCookie(true)
                CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)
                webViewClient = object : WebViewClient() {
                    override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                        super.onPageStarted(view, url, favicon)
                        statusView?.text = "正在加载网页…"
                    }
                    override fun onPageFinished(view: WebView?, url: String?) {
                        super.onPageFinished(view, url)
                        if (done || view == null) return
                        if (!storageCleared && (url?.startsWith("http") == true)) {
                            // 上游 _resetSession：清旧会话再重载，确保看到扫码二维码。
                            storageCleared = true
                            CookieManager.getInstance().removeAllCookies(null)
                            view.evaluateJavascript("try{localStorage.clear();sessionStorage.clear();}catch(e){}") {
                                view.reload()
                            }
                            return
                        }
                        if (args.isolate) view.evaluateJavascript(isolationScript(), null)
                        statusView?.text = "等待扫码…"
                        scheduleNext()
                    }
                }
            }
            webView = web
            val webHost = FrameLayout(activity).apply {
                addView(web, FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f)
            }

            statusView = TextView(activity).apply {
                text = "正在打开网页…"
                setTextColor(Color.rgb(74, 122, 82))
                textSize = 12f
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
            }
            val qrIcon = TextView(activity).apply {
                text = "▦"
                textSize = 20f
                setTextColor(Color.rgb(74, 122, 82))
                setPadding(0, 0, dp(8f), 0)
            }
            val statusRow = LinearLayout(activity).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(dp(16f), dp(8f), dp(8f), dp(10f))
                addView(qrIcon)
                addView(statusView)
                addView(smallButton("手动 Cookie") { manualCookie() })
                addView(smallButton("刷新") { reload() })
                addView(smallButton("关闭") { finish(false, error = "用户取消") })
            }

            val root = LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                background = GradientDrawable().apply {
                    shape = GradientDrawable.RECTANGLE
                    setColor(Color.WHITE)
                    cornerRadius = dp(22f).toFloat()
                }
                addView(head)
                addView(divider())
                addView(webHost)
                addView(divider())
                addView(statusRow)
            }

            dialog = Dialog(activity).apply {
                setContentView(root)
                setCancelable(false)
                setOnDismissListener { if (!done) finish(false, error = "登录窗口关闭") }
                show()
                window?.setLayout(width, height)
            }
            web.loadUrl(args.loginUrl)
            handler.postDelayed({ finish(false, error = "扫码登录超时") }, args.timeoutMs.toLong())
        }
    }

    private inner class Session(private val invoke: Invoke, private val args: SniffArgs) {
        private val requestHeaders = LinkedHashMap<String, String>().apply { putAll(args.headers) }
        private val userAgent: String
            get() = requestHeaders["User-Agent"]
                ?: requestHeaders["user-agent"]
                ?: DESKTOP_UA
        private val originalUrl = args.url.trim()
        private var dialog: Dialog? = null
        private var webView: WebView? = null
        private var overlay: TextView? = null
        private var status: TextView? = null
        private var bestUrl = ""
        private var bestRank = 0
        private var pageUrl = originalUrl
        private var done = false
        private var scanning = false
        private var clicked = false
        private var frameHops = 0
        private var lastHoppedFrame = ""
        private var deadlineAt = 0L
        private var pausedRemaining = 0L
        private var deadlineRunnable: Runnable? = null
        private var settleRunnable: Runnable? = null
        private val pollRunnable = object : Runnable {
            override fun run() {
                if (done) return
                webView?.let { scan(it) }
                handler.postDelayed(this, 1000)
            }
        }

        @SuppressLint("SetJavaScriptEnabled")
        fun start() {
            if (originalUrl.isEmpty() || !originalUrl.lowercase(Locale.ROOT).startsWith("http")) {
                finish("目标地址无效")
                return
            }
            requestHeaders["User-Agent"] = userAgent

            val density = activity.resources.displayMetrics.density
            val smallWidth = (340 * density).toInt()
            val smallHeight = (smallWidth * 9 / 16).coerceAtLeast(160)
            val root = LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                setBackgroundColor(Color.rgb(24, 26, 28))
                setPadding((16 * density).toInt(), (14 * density).toInt(), (16 * density).toInt(), (8 * density).toInt())
            }
            val frame = FrameLayout(activity)
            val web = WebView(activity)
            webView = web
            frame.addView(
                web,
                FrameLayout.LayoutParams(smallWidth, smallHeight, Gravity.CENTER_HORIZONTAL),
            )
            val cover = TextView(activity).apply {
                text = "正在打开解析页…"
                gravity = Gravity.CENTER
                setTextColor(Color.WHITE)
                setBackgroundColor(Color.rgb(24, 26, 28))
                textSize = 13f
                maxLines = 3
            }
            overlay = cover
            frame.addView(cover, FrameLayout.LayoutParams(smallWidth, smallHeight, Gravity.CENTER_HORIZONTAL))
            root.addView(frame, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))

            status = TextView(activity).apply {
                text = "正在网页嗅探"
                setTextColor(Color.WHITE)
                textSize = 13f
                setPadding(0, (8 * density).toInt(), 0, 0)
            }
            root.addView(status)

            val buttons = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL }
            val webButton = Button(activity).apply { text = "显示网页" }
            val extendButton = Button(activity).apply { text = "延长 30 秒" }
            val cancelButton = Button(activity).apply { text = "取消" }
            var showWeb = false
            webButton.setOnClickListener {
                showWeb = !showWeb
                webButton.text = if (showWeb) "隐藏网页" else "显示网页"
                cover.visibility = if (showWeb) View.GONE else View.VISIBLE
                if (showWeb) {
                    pauseDeadline()
                    setStatus("网页已打开，可手动完成页面确认")
                } else {
                    resumeDeadline(30_000)
                    setStatus("继续嗅探中…")
                }
                dialog?.window?.setLayout(
                    if (showWeb) ViewGroup.LayoutParams.MATCH_PARENT else ViewGroup.LayoutParams.WRAP_CONTENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                )
            }
            extendButton.setOnClickListener { extend(30_000) }
            cancelButton.setOnClickListener { finish("用户取消") }
            buttons.addView(webButton)
            buttons.addView(extendButton)
            buttons.addView(cancelButton)
            root.addView(buttons)

            dialog = Dialog(activity).apply {
                setTitle("正在网页嗅探")
                setCancelable(false)
                setContentView(root)
                setOnDismissListener { webView?.destroy() }
                show()
            }

            web.settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                databaseEnabled = true
                mediaPlaybackRequiresUserGesture = false
                loadWithOverviewMode = true
                useWideViewPort = true
                userAgentString = userAgent
                cacheMode = WebSettings.LOAD_NO_CACHE
            }
            CookieManager.getInstance().setAcceptCookie(true)
            web.webViewClient = object : WebViewClient() {
                override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                    // 文档开始时挂 hook，抓 fetch/XHR 的清单请求。
                    view?.evaluateJavascript(HOOK_SCRIPT, null)
                    if (!url.isNullOrEmpty()) setStatus("正在加载解析页…")
                }

                override fun onPageFinished(view: WebView?, url: String?) {
                    if (!url.isNullOrEmpty()) pageUrl = url
                    view?.let {
                        maybeClick(it)
                        scan(it)
                    }
                    if (!done) handler.postDelayed(pollRunnable, 1000)
                }

                override fun shouldInterceptRequest(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): WebResourceResponse? {
                    // shouldInterceptRequest 在 WebView 线程，UI 更新必须切回主线程。
                    request?.url?.toString()?.let { url -> handler.post { consider(url, "网络") } }
                    return null
                }
            }
            startDeadline(args.timeoutMs.coerceAtLeast(1000).toLong())
            web.loadUrl(originalUrl, requestHeaders)
        }

        private fun setStatus(text: String) {
            status?.text = text
        }

        private fun startDeadline(ms: Long) {
            deadlineAt = System.currentTimeMillis() + ms
            deadlineRunnable?.let { handler.removeCallbacks(it) }
            val runnable = Runnable { finish("超时 ${ms / 1000}s") }
            deadlineRunnable = runnable
            handler.postDelayed(runnable, ms)
        }

        private fun pauseDeadline() {
            pausedRemaining = if (deadlineAt > 0) (deadlineAt - System.currentTimeMillis()).coerceAtLeast(0) else pausedRemaining
            deadlineRunnable?.let { handler.removeCallbacks(it) }
            deadlineAt = 0
        }

        private fun resumeDeadline(extra: Long) {
            val left = if (deadlineAt > 0) deadlineAt - System.currentTimeMillis() else pausedRemaining
            pausedRemaining = 0
            startDeadline((left + extra).coerceAtLeast(1000))
        }

        private fun extend(extra: Long) {
            if (done) return
            if (deadlineAt > 0) resumeDeadline(extra) else pausedRemaining += extra
            setStatus("已延长 ${extra / 1000} 秒，继续嗅探…")
        }

        private fun rank(url: String): Int {
            val lower = url.lowercase(Locale.ROOT)
            return when {
                lower.contains(".m3u8") -> 3
                lower.contains(".mp4") || lower.contains(".flv") -> 2
                lower.contains(".ts") || lower.contains(".m4s") -> 1
                else -> 0
            }
        }

        private fun isJunk(url: String): Boolean {
            val lower = url.lowercase(Locale.ROOT)
            return JUNK.any { lower.contains(it) }
        }

        private fun consider(raw: String, source: String) {
            if (done) return
            val url = raw.trim()
            if (url.isEmpty() || url.startsWith("blob:") || url.startsWith("data:")) return
            if (isJunk(url)) return
            val value = rank(url)
            if (value <= 0 || value <= bestRank) return
            bestUrl = url
            bestRank = value
            setStatus(if (value >= 3) "找到播放地址，正在确认…" else "找到候选地址，继续等待更高清线路…")
            if (value >= 3) {
                settleRunnable?.let { handler.removeCallbacks(it) }
                finish("命中 m3u8")
            } else if (value == 2) {
                settleRunnable?.let { handler.removeCallbacks(it) }
                val settle = Runnable { finish("候选 mp4/flv") }
                settleRunnable = settle
                handler.postDelayed(settle, 1500)
            }
        }

        private fun looksLikePlayerFrame(url: String): Boolean {
            val lower = url.lowercase(Locale.ROOT)
            return FRAME_HINTS.any { lower.contains(it) }
        }

        private fun pickFrame(raw: JSONArray?): String {
            if (raw == null) return ""
            var best = ""
            var bestScore = -1.0
            for (i in 0 until raw.length()) {
                val item = raw.optJSONObject(i) ?: continue
                val src = item.optString("src", "").trim()
                if (src.isEmpty() || !src.startsWith("http") || isJunk(src)) continue
                val area = item.optDouble("w", 0.0) * item.optDouble("h", 0.0)
                val player = looksLikePlayerFrame(src)
                if (area < 4000 && !player) continue
                val score = area + (if (player) 200000.0 else 0.0)
                if (score > bestScore) {
                    bestScore = score
                    best = src
                }
            }
            return best
        }

        private fun maybeClick(view: WebView) {
            if (clicked || args.click.trim().isEmpty()) return
            val parts = args.click.split(';', limit = 2)
            if (parts.size < 2) return
            val host = parts[0].trim()
            val selector = parts[1].trim()
            if (host.isEmpty() || selector.isEmpty() || !pageUrl.contains(host)) return
            clicked = true
            val sel = JSONObject.quote(selector)
            view.evaluateJavascript("document.querySelector($sel)?.click();", null)
        }

        private fun scan(view: WebView) {
            if (done || scanning) return
            scanning = true
            view.evaluateJavascript(SCAN_SCRIPT) { raw ->
                try {
                    handleScan(raw)
                } catch (_: Exception) {
                    // 页面结构千奇百怪，扫描失败不影响下一轮。
                } finally {
                    scanning = false
                }
            }
        }

        private fun handleScan(raw: String?) {
            if (done || raw.isNullOrBlank()) return
            val text = if (raw.trim().startsWith("\"")) {
                JSONTokener(raw).nextValue() as? String ?: return
            } else {
                raw
            }
            val json = JSONObject(text)
            json.optJSONArray("media")?.let { media ->
                for (i in 0 until media.length()) {
                    media.optString(i, "").let { consider(it, "页面扫描") }
                }
            }
            val failed = json.optBoolean("failed", false)
            if (!done && failed && bestRank == 0) {
                finish("播放器提示资源不可用")
                return
            }
            if (done || bestRank >= 2 || frameHops >= 2) return
            val frame = pickFrame(json.optJSONArray("frames"))
            if (frame.isEmpty() || frame == lastHoppedFrame || frame == pageUrl) return
            lastHoppedFrame = frame
            frameHops++
            pageUrl = frame
            setStatus("正在加载播放器页面…")
            val headers = LinkedHashMap(requestHeaders)
            headers["Referer"] = originalUrl
            webView?.loadUrl(frame, headers)
        }

        private fun finish(reason: String) {
            if (done) return
            done = true
            deadlineRunnable?.let { handler.removeCallbacks(it) }
            settleRunnable?.let { handler.removeCallbacks(it) }
            handler.removeCallbacks(pollRunnable)
            busy = false
            val currentPage = pageUrl
            val cookie = try {
                CookieManager.getInstance().getCookie(currentPage)
            } catch (_: Exception) {
                null
            }
            val headers = LinkedHashMap(requestHeaders)
            headers["User-Agent"] = userAgent
            headers["Referer"] = currentPage
            if (!cookie.isNullOrEmpty()) headers["Cookie"] = cookie
            try {
                dialog?.dismiss()
            } catch (_: Exception) {
                // 已经关闭时忽略
            }
            if (bestUrl.isEmpty()) {
                respond(invoke, false, error = "$reason：网页嗅探没有找到可播放地址")
            } else {
                respond(invoke, true, bestUrl, headers, "webview:$reason")
            }
        }
    }

    companion object {
        private const val DESKTOP_UA =
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 " +
                "(KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"

        private val JUNK = listOf(
            "adposter", "advert", "adserver", "/ads/", "ad_", "banner", "poster",
            "placeholder", "loading", "logo", "sprite", "thumb", "hm.js",
            "google-analytics", "googletagmanager", "doubleclick",
        )

        private val FRAME_HINTS = listOf(
            "player", "play", "/vip", "cloudplay", "jx.", "/jx/", "parse",
            "embed", "iframe", "m3u8", "video",
        )

        private const val HOOK_SCRIPT = """
(function () {
  if (window.__misatvSniff) return;
  window.__misatvSniff = [];
  function push(u) {
    try {
      if (typeof u === 'string' && u.length > 0 && window.__misatvSniff.length < 200) {
        window.__misatvSniff.push(u);
      }
    } catch (e) {}
  }
  try {
    var open = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function (method, url) {
      push(url);
      return open.apply(this, arguments);
    };
  } catch (e) {}
  try {
    var origFetch = window.fetch;
    if (origFetch) {
      window.fetch = function (input) {
        try { push(typeof input === 'string' ? input : (input && input.url)); } catch (e) {}
        return origFetch.apply(this, arguments);
      };
    }
  } catch (e) {}
})();
"""

        private const val SCAN_SCRIPT = """
(function () {
  var media = [], frames = [], seen = {};
  function add(u, base) {
    if (!u || typeof u !== 'string') return;
    if (u.indexOf('blob:') === 0 || u.indexOf('data:') === 0) return;
    if (base && u.indexOf('http') !== 0) {
      try { u = new URL(u, base).href; } catch (e) { return; }
    }
    if (seen[u]) return;
    seen[u] = 1;
    if (media.length < 60) media.push(u);
  }
  try {
    var hooked = window.__misatvSniff || [];
    for (var h = 0; h < hooked.length && h < 50; h++) add(hooked[h], location.href);
  } catch (e) {}
  try {
    performance.getEntriesByType('resource').forEach(function (e) { add(e.name, location.href); });
  } catch (e) {}
  document.querySelectorAll('video,audio').forEach(function (v) {
    add(v.currentSrc, location.href);
    add(v.src, location.href);
    try { v.muted = true; } catch (e) {}
    try { var p = v.play(); if (p && p.catch) p.catch(function () {}); } catch (e) {}
  });
  document.querySelectorAll('source').forEach(function (s) { add(s.src, location.href); });
  document.querySelectorAll('embed,object').forEach(function (o) {
    add(o.src || o.getAttribute('data'), location.href);
  });
  document.querySelectorAll('meta[property="og:video"],meta[property="og:video:url"]').forEach(function (m) {
    add(m.getAttribute('content'), location.href);
  });
  var html = document.documentElement ? document.documentElement.innerHTML : '';
  var m = html.match(/https?:\/\/[^"'\s<>]+\.(?:m3u8|mp4|flv|m4s|ts)[^"'\s<>]*/gi) || [];
  for (var i = 0; i < m.length && i < 30; i++) add(m[i], location.href);
  document.querySelectorAll('iframe').forEach(function (f) {
    var src = f.src || f.getAttribute('data-src') || '';
    if (!src) return;
    var r = null;
    try { r = f.getBoundingClientRect(); } catch (e) {}
    frames.push({ src: src, w: r ? Math.round(r.width) : 0, h: r ? Math.round(r.height) : 0 });
    try {
      var d = f.contentDocument;
      if (d) {
        d.querySelectorAll('video,source').forEach(function (v) { add(v.currentSrc || v.src, src); });
        f.contentWindow.performance.getEntriesByType('resource').forEach(function (e) { add(e.name, src); });
      }
    } catch (e) {}
  });
  var text = document.body ? (document.body.innerText || '') : '';
  var failed = /视频加载失败|资源未同步|播放失败|无法播放|not found/i.test(text);
  return JSON.stringify({ media: media, frames: frames, failed: failed });
})();
"""
    }
}
