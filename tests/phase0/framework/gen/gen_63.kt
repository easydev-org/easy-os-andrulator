package android.webkit

import andru.stub.Stub

open class MimeTypeMap {
    private val extToMime = java.util.HashMap<String, String>()
    private val mimeToExt = java.util.HashMap<String, String>()
    constructor() {
        for ((e, m) in DEFAULT_TYPES) { extToMime[e] = m; if (!mimeToExt.containsKey(m)) mimeToExt[m] = e }
    }
    open fun getMimeTypeFromExtension(ext: String?): String? {
        val e = (ext ?: "").lowercase().removePrefix(".")
        return extToMime[e]
    }
    open fun hasExtension(ext: String?): Boolean = getMimeTypeFromExtension(ext) != null
    open fun getExtensionFromMimeType(mime: String?): String? = mimeToExt[(mime ?: "").lowercase()]
    open fun hasMimeType(mime: String?): Boolean = mimeToExt.containsKey((mime ?: "").lowercase())
    companion object {
        private val DEFAULT_TYPES = listOf(
            "txt" to "text/plain", "html" to "text/html", "htm" to "text/html", "css" to "text/css",
            "js" to "application/javascript", "json" to "application/json", "xml" to "application/xml",
            "png" to "image/png", "jpg" to "image/jpeg", "jpeg" to "image/jpeg", "gif" to "image/gif",
            "webp" to "image/webp", "svg" to "image/svg+xml", "bmp" to "image/bmp", "ico" to "image/x-icon",
            "mp3" to "audio/mpeg", "ogg" to "audio/ogg", "wav" to "audio/x-wav", "m4a" to "audio/mp4",
            "mp4" to "video/mp4", "webm" to "video/webm", "mkv" to "video/x-matroska", "avi" to "video/x-msvideo",
            "pdf" to "application/pdf", "zip" to "application/zip", "gz" to "application/gzip",
            "apk" to "application/vnd.android.package-archive", "epub" to "application/epub+zip",
            "ttf" to "font/ttf", "otf" to "font/otf", "woff" to "font/woff", "woff2" to "font/woff2"
        )
        private val instanceValue = MimeTypeMap()
        @JvmStatic fun getSingleton(): android.webkit.MimeTypeMap = instanceValue
    }
}

open class WebView : android.view.ViewGroup {
    constructor() : super()
    constructor(context: android.content.Context?) : super(context)
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super(context, attrs)
    private var urlValue: String? = null
    private var titleValue: String? = null
    private var clientValue: android.webkit.WebViewClient? = null
    private var chromeClientValue: android.webkit.WebChromeClient? = null
    private var contentText: String = ""
    private var contentView: android.widget.TextView? = null
    private val jsInterfaces: HashMap<String, Any?> = HashMap()
    private val lastJsResult: HashMap<String, String> = HashMap()
    private var lastScriptResult: String = "null"
    private var currentHtml: String = ""
    private var baseUrl: String? = null
    private var stateId: Int = 0
    external fun nativeTapLine(sid: Int, line: String): String
    override fun onInterceptTouchEvent(ev: android.view.MotionEvent): Boolean = true
    override fun onTouchEvent(event: android.view.MotionEvent): Boolean {
        if (!isEnabled()) return false
        if (event.getActionMasked() == android.view.MotionEvent.ACTION_UP) {
            val tv = contentView
            if (tv != null && stateId > 0) {
                val y = event.getY() - tv.top
                val lay = try { tv.getLayout() } catch (e: Throwable) { null }
                if (lay != null && lay.getLineCount() > 0) {
                    val lineIdx = lay.getLineForVertical(y.toInt().coerceAtLeast(0)).coerceIn(0, lay.getLineCount() - 1)
                    val full = tv.getText()?.toString() ?: ""
                    val s = lay.getLineStart(lineIdx); val e = lay.getLineEnd(lineIdx)
                    if (s <= e && e <= full.length) {
                        val line = full.substring(s, e).trim()
                        if (line.isNotEmpty()) {
                            try {
                                val res = nativeTapLine(stateId, line)
                                val parsed = try { nativeJsonParse(res) } catch (t: Throwable) { null }
                                if (parsed is Map<*, *>) {
                                    val t = parsed["text"] as? String
                                    if (t != null) { contentText = t; tv.setText(t) }
                                }
                                requestLayout(); invalidate()
                                return true
                            } catch (t: Throwable) { }
                        }
                    }
                }
            }
        }
        return true
    }
    external fun nativeJsCall(obj: Any?, method: String, argsJson: String): String
    external fun nativeJsonParse(json: String): Any?
    external fun nativeJsonStringify(value: Any?): String
    external fun nativeLoadHtml(html: String, scripts: Array<String>, scriptSrcs: Array<String>, baseUrl: String, bridgeNames: Array<String>, bridgeObjs: Array<Any?>): String
    external fun nativeEvalJs(html: String, script: String, bridgeNames: Array<String>, bridgeObjs: Array<Any?>): String
    private fun bridgeNames(): Array<String> = jsInterfaces.keys.toTypedArray()
    private fun bridgeObjs(): Array<Any?> = jsInterfaces.values.toTypedArray()
    open fun loadUrl(url: String?) { loadUrl(url, null) }
    open fun loadUrl(url: String?, additionalHttpHeaders: MutableMap<String, String>?) {
        urlValue = url
        if (url != null && !url.startsWith("javascript:")) recordHistory(url)
        var html: String? = null
        val u = url ?: ""
        if (u.startsWith("javascript:")) {
            // Execute as script and ignore the result (like Android).
            evaluateJavascript(u.substring("javascript:".length), null)
            return
        }
        val host = when {
            u.startsWith("https://localhost") -> "https://localhost"
            u.startsWith("http://localhost") -> "http://localhost"
            u.startsWith("capacitor://localhost") -> "capacitor://localhost"
            else -> null
        }
        if (host != null) {
            var path = u.substring(host.length).substringBefore('#').substringBefore('?')
            if (path.isEmpty() || path == "/") path = "/index.html"
            val assetPath = "public" + path
            html = try {
                val st = context?.getAssets()?.open(assetPath)
                if (st != null) {
                    val b = java.io.ByteArrayOutputStream()
                    val buf = ByteArray(8192)
                    while (true) { val n = st.read(buf); if (n <= 0) break; b.write(buf, 0, n) }
                    st.close()
                    String(b.toByteArray(), java.nio.charset.StandardCharsets.UTF_8)
                } else null
            } catch (e: Throwable) { null }
        }
        if (html == null && u.startsWith("file:///android_asset/")) {
            val assetPath = u.substring("file:///android_asset/".length).substringBefore('#').substringBefore('?')
            html = try {
                val st = context?.getAssets()?.open(assetPath)
                if (st != null) {
                    val b = java.io.ByteArrayOutputStream()
                    val buf = ByteArray(8192)
                    while (true) { val n = st.read(buf); if (n <= 0) break; b.write(buf, 0, n) }
                    st.close()
                    String(b.toByteArray(), java.nio.charset.StandardCharsets.UTF_8)
                } else null
            } catch (e: Throwable) { null }
        }
        if (html == null && (u.startsWith("file://") || u.startsWith("/"))) {
            html = try { java.io.File(if (u.startsWith("file://")) u.substring(7) else u).readText() } catch (e: Throwable) { null }
        }
        loadHtml(url, html ?: "")
    }
    open fun loadData(data: String?, mimeType: String?, encoding: String?) { loadHtml(null, data ?: "") }
    open fun loadDataWithBaseURL(baseUrl: String?, data: String?, mimeType: String?, encoding: String?, historyUrl: String?) { loadHtml(baseUrl, data ?: "") }
    private fun loadHtml(base: String?, html: String) {
        currentHtml = html
        baseUrl = base
        contentText = extractVisibleText(html)
        titleValue = extractTitle(html)
        // Run the page's scripts (inline + external from assets) through the
        // minimal JS/DOM interpreter and render the resulting DOM text.
        try {
            val srcs = ArrayList<String>()
            val m = Regex("(?is)<script[^>]*\\bsrc\\s*=\\s*[\"']([^\"']+)[\"'][^>]*>").findAll(html)
            for (x in m) srcs.add(x.groupValues[1])
            val res = nativeLoadHtml(html, emptyArray(), srcs.toTypedArray(), base ?: "", bridgeNames(), bridgeObjs())
            val parsed = try { nativeJsonParse(res) } catch (e: Throwable) { null }
            if (parsed is Map<*, *>) {
                val t = parsed["text"] as? String
                // If the scripted DOM produced no visible text (e.g. a SPA
                // bundle that renders through a framework we only partially
                // interpret), keep the static HTML text as a fallback.
                if (!t.isNullOrBlank()) contentText = t
                val ti = parsed["title"] as? String
                if (!ti.isNullOrEmpty()) titleValue = ti
                val sidv = parsed["sid"]
                stateId = when (sidv) { is Number -> sidv.toInt(); is String -> sidv.toIntOrNull() ?: 0; else -> 0 }
            }
        } catch (e: Throwable) { }
        try { clientValue?.onPageStarted(this, base, null) } catch (e: Throwable) { }
        val tv = contentView ?: android.widget.TextView(context).also { tv ->
            tv.setTextSize(14f)
            tv.setTextColor(0xFF000000.toInt())
            tv.setLayoutParams(android.view.ViewGroup.LayoutParams(
                android.view.ViewGroup.LayoutParams.MATCH_PARENT,
                android.view.ViewGroup.LayoutParams.MATCH_PARENT))
            contentView = tv
            addView(tv)
        }
        tv.setText(contentText)
        try { chromeClientValue?.onProgressChanged(this, 100) } catch (e: Throwable) { }
        try { clientValue?.onPageFinished(this, base) } catch (e: Throwable) { }
        requestLayout(); invalidate()
    }
    /** Very small HTML-to-visible-text reduction (title, scripts/styles removed). */
    private fun extractVisibleText(html: String): String {
        var s = html
        s = s.replace(Regex("(?is)<script[^>]*>.*?</script>"), " ")
        s = s.replace(Regex("(?is)<style[^>]*>.*?</style>"), " ")
        s = s.replace(Regex("(?is)<noscript[^>]*>.*?</noscript>"), " ")
        s = s.replace(Regex("(?s)<!--.*?-->"), " ")
        s = s.replace(Regex("(?is)<(br|/p|/div|/li|/h[1-6]|/tr|/section|/article|/header|/footer|/title)[^>]*>"), "\n")
        s = s.replace(Regex("(?s)<[^>]+>"), " ")
        s = s.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'")
        val lines = ArrayList<String>()
        for (raw in s.split('\n')) {
            val line = raw.replace(Regex("\\s+"), " ").trim()
            if (line.isNotEmpty()) lines.add(line)
        }
        return lines.joinToString("\n")
    }
    private fun extractTitle(html: String): String? {
        val m = Regex("(?is)<title[^>]*>(.*?)</title>").find(html) ?: return null
        return m.groupValues[1].trim()
    }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
        val c = contentView
        if (c != null) c.measure(MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(h, MeasureSpec.AT_MOST))
    }
    /** Headless test hook: click the element whose visible line text matches label. */
    fun tapText(label: String): Boolean {
        if (stateId <= 0) return false
        return try {
            val res = nativeTapLine(stateId, label)
            val parsed = try { nativeJsonParse(res) } catch (t: Throwable) { null }
            if (parsed is Map<*, *>) {
                val t = parsed["text"] as? String
                if (t != null) { contentText = t; contentView?.setText(t); requestLayout(); invalidate() }
                true
            } else false
        } catch (t: Throwable) { false }
    }
    open fun getUrl(): String? = urlValue
    open fun getTitle(): String? = titleValue
    open fun getProgress(): Int = 100
    private val historyList: ArrayList<String?> = ArrayList()
    private var historyIndex: Int = -1
    private var timersPausedValue: Boolean = false
    private var networkAvailableValue: Boolean = true
    private var destroyedValue: Boolean = false
    private var cacheClearedCount: Int = 0
    private var clearHistoryCount: Int = 0
    private var reloadCount: Int = 0
    private var stopLoadingCount: Int = 0
    private var downloadListenerValue: android.webkit.DownloadListener? = null
    private var lastOverScroll: IntArray? = null
    private var contextMenuCount: Int = 0
    internal fun recordHistory(url: String?) {
        if (url == null) return
        if (historyIndex < historyList.size - 1) { while (historyList.size > historyIndex + 1) historyList.removeAt(historyList.size - 1) }
        if (historyList.isEmpty() || historyList[historyList.size - 1] != url) { historyList.add(url); historyIndex = historyList.size - 1 }
    }
    open fun canGoBack(): Boolean = historyIndex > 0
    open fun canGoForward(): Boolean = historyIndex >= 0 && historyIndex < historyList.size - 1
    open fun goBack() { if (canGoBack()) { historyIndex--; urlValue = historyList[historyIndex] } }
    open fun goForward() { if (canGoForward()) { historyIndex++; urlValue = historyList[historyIndex] } }
    open fun reload() { reloadCount++ }
    open fun stopLoading() { stopLoadingCount++ }
    open fun clearHistory() { historyList.clear(); historyIndex = -1; clearHistoryCount++ }
    open fun clearCache(b: Boolean) { cacheClearedCount++ }
    fun getCacheClearedCount(): Int = cacheClearedCount
    fun getHistorySize(): Int = historyList.size
    fun isDestroyed(): Boolean = destroyedValue
    fun areTimersPaused(): Boolean = timersPausedValue
    fun isNetworkAvailable(): Boolean = networkAvailableValue
    fun getReloadCount(): Int = reloadCount
    fun getStopLoadingCount(): Int = stopLoadingCount
    fun getDownloadListener(): android.webkit.DownloadListener? = downloadListenerValue
    fun getLastOverScroll(): IntArray? = lastOverScroll
    fun getContextMenuCount(): Int = contextMenuCount
    open fun getSettings(): android.webkit.WebSettings = android.webkit.WebSettings()
    open fun setWebViewClient(client: android.webkit.WebViewClient?) { clientValue = client }
    open fun setWebChromeClient(client: android.webkit.WebChromeClient?) { chromeClientValue = client }
    open fun setDownloadListener(l: android.webkit.DownloadListener?) { downloadListenerValue = l }
    open fun addJavascriptInterface(obj: Any?, name: String?) {
        if (name != null) jsInterfaces[name] = obj
    }
    open fun removeJavascriptInterface(name: String?) {
        if (name != null) jsInterfaces.remove(name)
    }
    /**
     * Minimal JavaScript evaluator: supports calling registered JS interfaces
     * (`name.method(args...)`), `JSON.stringify(...)` / `JSON.parse(...)`,
     * `document.title`, `document.getElementById(...).value` reads/writes and
     * simple string/number/boolean literals. Returns a JSON-encoded result.
     */
    open fun evaluateJavascript(script: String?, resultCallback: android.webkit.ValueCallback<String>?) {
        val src = script ?: ""
        val res = try {
            val r = nativeEvalJs(currentHtml, src, bridgeNames(), bridgeObjs())
            if (r == "null" || r == "undefined") runScript(src) else r
        } catch (e: Throwable) { try { runScript(src) } catch (e2: Throwable) { "null" } }
        lastScriptResult = res
        try { resultCallback?.onReceiveValue(res) } catch (e: Throwable) { }
    }
    fun runScript(script: String): String {
        var s = script.trim()
        while (s.endsWith(";")) s = s.substring(0, s.length - 1).trim()
        if (s.isEmpty()) return "null"
        if (s == "true" || s == "false") return s
        if (s == "null" || s == "undefined") return "null"
        if (s.startsWith("\"") && s.endsWith("\"") && s.length >= 2) return s
        if (s.startsWith("'") && s.endsWith("'") && s.length >= 2) return "\"" + s.substring(1, s.length - 1).replace("\"", "\\\"") + "\""
        if (s.toDoubleOrNull() != null) return s
        if (s.startsWith("JSON.stringify(") && s.endsWith(")")) {
            val inner = s.substring("JSON.stringify(".length, s.length - 1).trim()
            val v = evalValue(inner)
            return "\"" + nativeJsonStringify(v).replace("\\", "\\\\").replace("\"", "\\\"") + "\""
        }
        if (s.startsWith("JSON.parse(") && s.endsWith(")")) {
            val inner = evalValue(s.substring("JSON.parse(".length, s.length - 1).trim())
            if (inner is String) return nativeJsonStringify(nativeJsonParse(inner)) else return "null"
        }
        if (s == "document.title") return "\"" + (titleValue ?: "") + "\""
        // Simple assignment: document.getElementById('id').value = 'x'
        val eq = findTopLevelAssign(s)
        if (eq > 0) {
            val lhs = s.substring(0, eq).trim()
            val rhs = evalValue(s.substring(eq + 1).trim())
            val rhsStr = if (rhs is String) rhs else nativeJsonStringify(rhs)
            lastJsResult[lhs] = rhsStr
            return "null"
        }
        // Property read of previously assigned expression.
        if (lastJsResult.containsKey(s)) {
            val v = lastJsResult[s] ?: "null"
            return if (v == "null" || v == "true" || v == "false" || v.toDoubleOrNull() != null) v else "\"" + v.replace("\"", "\\\"") + "\""
        }
        // Interface call: name.method(args...)
        val dot = s.indexOf('.')
        val lp = s.indexOf('(')
        if (dot > 0 && lp > dot && s.endsWith(")")) {
            val iface = s.substring(0, dot).trim()
            val method = s.substring(dot + 1, lp).trim()
            val argsRaw = s.substring(lp + 1, s.length - 1).trim()
            val obj = jsInterfaces[iface]
            if (obj != null && method.isNotEmpty()) {
                val jargs = buildJsArgs(argsRaw)
                return try { nativeJsCall(obj, method, jargs) } catch (e: Throwable) { "null" }
            }
        }
        return "null"
    }
    private fun findTopLevelAssign(s: String): Int {
        var depth = 0; var quote = 0.toChar(); var i = 0
        while (i < s.length) {
            val c = s[i]
            if (quote != 0.toChar()) { if (c == quote && (i == 0 || s[i - 1] != '\\')) quote = 0.toChar() }
            else if (c == '\'' || c == '"') quote = c
            else if (c == '(' || c == '[') depth++
            else if (c == ')' || c == ']') depth--
            else if (c == '=' && depth == 0) {
                val prev = if (i > 0) s[i - 1] else ' '
                val next = if (i + 1 < s.length) s[i + 1] else ' '
                if (prev != '=' && prev != '!' && prev != '<' && prev != '>' && next != '=') return i
            }
            i++
        }
        return -1
    }
    /** Evaluate a JS literal or interface call and return a Kotlin value. */
    private fun evalValue(expr: String): Any? {
        val e = expr.trim()
        if (e == "null" || e == "undefined") return null
        if (e == "true") return true
        if (e == "false") return false
        if (e.startsWith("'") && e.endsWith("'") && e.length >= 2) return e.substring(1, e.length - 1).replace("\\'", "'")
        if (e.startsWith("\"") && e.endsWith("\"") && e.length >= 2) return e.substring(1, e.length - 1).replace("\\\"", "\"")
        val num = e.toDoubleOrNull()
        if (num != null) return if (num == num.toLong().toDouble()) num.toLong() else num
        if (e.startsWith("JSON.parse(") && e.endsWith(")")) {
            val inner = evalValue(e.substring("JSON.parse(".length, e.length - 1))
            if (inner is String) return nativeJsonParse(inner)
            return null
        }
        if (e.startsWith("JSON.stringify(") && e.endsWith(")")) {
            return nativeJsonStringify(evalValue(e.substring("JSON.stringify(".length, e.length - 1)))
        }
        val dot = e.indexOf('.')
        val lp = e.indexOf('(')
        if (dot > 0 && lp > dot && e.endsWith(")")) {
            val iface = e.substring(0, dot).trim()
            val method = e.substring(dot + 1, lp).trim()
            val obj = jsInterfaces[iface]
            if (obj != null && method.isNotEmpty()) {
                val jargs = buildJsArgs(e.substring(lp + 1, e.length - 1).trim())
                val res = try { nativeJsCall(obj, method, jargs) } catch (ex: Throwable) { "null" }
                return nativeJsonParse(res)
            }
        }
        if (lastJsResult.containsKey(e)) return lastJsResult[e]
        return null
    }
    /** Convert a JS argument list into a JSON array string. */
    private fun buildJsArgs(raw: String): String {
        val parts = ArrayList<String>()
        if (raw.isNotEmpty()) {
            var depth = 0; var quote = 0.toChar(); var start = 0; var i = 0
            while (i < raw.length) {
                val c = raw[i]
                if (quote != 0.toChar()) { if (c == quote && (i == 0 || raw[i - 1] != '\\')) quote = 0.toChar() }
                else if (c == '\'' || c == '"') quote = c
                else if (c == '(' || c == '[' || c == '{') depth++
                else if (c == ')' || c == ']' || c == '}') depth--
                else if (c == ',' && depth == 0) { parts.add(raw.substring(start, i)); start = i + 1 }
                i++
            }
            parts.add(raw.substring(start))
        }
        val b = StringBuilder("[")
        for ((idx, p) in parts.withIndex()) {
            if (idx > 0) b.append(',')
            b.append(nativeJsonStringify(evalValue(p)))
        }
        b.append(']')
        return b.toString()
    }
    open fun postUrl(url: String?, postData: ByteArray?) { loadUrl(url) }
    open fun setNetworkAvailable(networkUp: Boolean) { networkAvailableValue = networkUp }
    open fun getWebViewClassLoader(): ClassLoader? = WebView::class.java.classLoader
    open fun destroy() { destroyedValue = true; historyList.clear(); historyIndex = -1 }
    open fun onPause() { }
    open fun onResume() { }
    open fun getSettings2(): Any? = getSettings()
    open fun resumeTimers() { timersPausedValue = false }
    override fun onCreateContextMenu(menu: android.view.ContextMenu?) { contextMenuCount++ }
    open fun onOverScrolled(scrollX: Int, scrollY: Int, clampedX: Boolean, clampedY: Boolean) { lastOverScroll = intArrayOf(scrollX, scrollY, if (clampedX) 1 else 0, if (clampedY) 1 else 0) }
    open fun pauseTimers() { timersPausedValue = true }
    companion object {
        @JvmStatic fun findAddress(ljavalangstring: String): String = ""
        private var debuggingEnabledValue: Boolean = false
        @JvmStatic fun setWebContentsDebuggingEnabled(enabled: Boolean) { debuggingEnabledValue = enabled }
        fun isWebContentsDebuggingEnabled(): Boolean = debuggingEnabledValue
        @JvmStatic fun getCurrentWebViewPackage(): android.content.pm.PackageInfo = android.content.pm.PackageInfo("com.android.webview")
    }
}


open class WebSettings {
    constructor()
    private var javaScriptEnabled: Boolean = true
    private var geolocationEnabled: Boolean = true
    private var domStorageEnabled: Boolean = true
    private var databaseEnabled: Boolean = true
    private var loadsImagesAutomatically: Boolean = true
    private var blockNetworkImage: Boolean = false
    private var allowFileAccess: Boolean = true
    private var allowContentAccess: Boolean = true
    private var supportZoom: Boolean = true
    private var builtInZoomControls: Boolean = false
    private var displayZoomControls: Boolean = false
    private var useWideViewPort: Boolean = true
    private var loadWithOverviewMode: Boolean = true
    private var userAgentString: String? = null
    private var textZoom: Int = 100
    open fun setGeolocationEnabled(b: Boolean) { geolocationEnabled = b }
    open fun setAppCacheEnabled(flag: Boolean) { appCacheEnabledValue = flag }
    open fun setAppCachePath(appCachePath: String?) { appCachePathValue = appCachePath }
    open fun setAppCacheMaxSize(appCacheMaxSize: Long) { appCacheMaxSizeValue = appCacheMaxSize }
    open fun getGeolocationEnabled(): Boolean = geolocationEnabled
    open fun setJavaScriptEnabled(b: Boolean) { javaScriptEnabled = b }
    open fun getJavaScriptEnabled(): Boolean = javaScriptEnabled
    open fun setDomStorageEnabled(b: Boolean) { domStorageEnabled = b }
    open fun getDomStorageEnabled(): Boolean = domStorageEnabled
    open fun setDatabaseEnabled(b: Boolean) { databaseEnabled = b }
    open fun getDatabaseEnabled(): Boolean = databaseEnabled
    open fun setLoadsImagesAutomatically(b: Boolean) { loadsImagesAutomatically = b }
    open fun getLoadsImagesAutomatically(): Boolean = loadsImagesAutomatically
    open fun setBlockNetworkImage(b: Boolean) { blockNetworkImage = b }
    open fun getBlockNetworkImage(): Boolean = blockNetworkImage
    open fun setAllowFileAccess(b: Boolean) { allowFileAccess = b }
    open fun getAllowFileAccess(): Boolean = allowFileAccess
    open fun setAllowContentAccess(b: Boolean) { allowContentAccess = b }
    open fun getAllowContentAccess(): Boolean = allowContentAccess
    open fun setSupportZoom(b: Boolean) { supportZoom = b }
    open fun supportZoom(): Boolean = supportZoom
    open fun setBuiltInZoomControls(b: Boolean) { builtInZoomControls = b }
    open fun getBuiltInZoomControls(): Boolean = builtInZoomControls
    open fun setDisplayZoomControls(b: Boolean) { displayZoomControls = b }
    open fun getDisplayZoomControls(): Boolean = displayZoomControls
    open fun setUseWideViewPort(b: Boolean) { useWideViewPort = b }
    open fun getUseWideViewPort(): Boolean = useWideViewPort
    open fun setLoadWithOverviewMode(b: Boolean) { loadWithOverviewMode = b }
    open fun getLoadWithOverviewMode(): Boolean = loadWithOverviewMode
    open fun setUserAgentString(s: String?) { userAgentString = s }
    open fun getUserAgentString(): String? = userAgentString ?: "Mozilla/5.0 (Linux; Android 14; easyos) AppleWebKit/537.36"
    open fun setTextZoom(z: Int) { textZoom = z }
    open fun getTextZoom(): Int = textZoom
    private var defaultTextEncoding: String? = "UTF-8"
    private var layoutAlgorithm: Any? = null
    private var mixedContentModeValue: Int = 0
    private var cacheModeValue: Int = -1
    private var mediaPlaybackRequiresUserGestureValue: Boolean = true
    private var javaScriptCanOpenWindowsAutomaticallyValue: Boolean = false
    private var supportMultipleWindowsValue: Boolean = false
    private var offscreenPreRasterValue: Boolean = false
    private var safeBrowsingEnabledValue: Boolean = true
    private var appCacheEnabledValue: Boolean = false
    private var appCachePathValue: String? = null
    private var appCacheMaxSizeValue: Long = 0L
    open fun setDefaultTextEncodingName(s: String?) { defaultTextEncoding = s }
    open fun getDefaultTextEncodingName(): String? = defaultTextEncoding
    open fun setLayoutAlgorithm(a: Any?) { layoutAlgorithm = a }
    open fun getLayoutAlgorithm(): Any? = layoutAlgorithm
    open fun setMixedContentMode(m: Int) { mixedContentModeValue = m }
    open fun getMixedContentMode(): Int = mixedContentModeValue
    open fun setCacheMode(m: Int) { cacheModeValue = m }
    open fun getCacheMode(): Int = cacheModeValue
    open fun setMediaPlaybackRequiresUserGesture(b: Boolean) { mediaPlaybackRequiresUserGestureValue = b }
    open fun getMediaPlaybackRequiresUserGesture(): Boolean = mediaPlaybackRequiresUserGestureValue
    open fun setJavaScriptCanOpenWindowsAutomatically(b: Boolean) { javaScriptCanOpenWindowsAutomaticallyValue = b }
    open fun getJavaScriptCanOpenWindowsAutomatically(): Boolean = javaScriptCanOpenWindowsAutomaticallyValue
    open fun setSupportMultipleWindows(b: Boolean) { supportMultipleWindowsValue = b }
    open fun supportMultipleWindows(): Boolean = supportMultipleWindowsValue
    open fun setOffscreenPreRaster(b: Boolean) { offscreenPreRasterValue = b }
    open fun getOffscreenPreRaster(): Boolean = offscreenPreRasterValue
    open fun setSafeBrowsingEnabled(b: Boolean) { safeBrowsingEnabledValue = b }
    open fun getSafeBrowsingEnabled(): Boolean = safeBrowsingEnabledValue
}

open class WebViewClient {
    constructor()
    open fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean = false
    open fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean = false
    open fun onPageStarted(view: WebView?, url: String?, favicon: android.graphics.Bitmap?) { }
    open fun onPageFinished(view: WebView?, url: String?) { }
    open fun onLoadResource(view: WebView?, url: String?) { }
    open fun onReceivedError(view: WebView?, request: WebResourceRequest?, error: WebResourceError?) { }
    open fun onReceivedError(view: WebView?, errorCode: Int, description: String?, failingUrl: String?) { }
    open fun onReceivedHttpError(view: WebView?, request: WebResourceRequest?, errorResponse: WebResourceResponse?) { }
    open fun onReceivedSslError(view: WebView?, handler: SslErrorHandler?, error: Any?) { }
    open fun onReceivedHttpAuthRequest(view: WebView?, handler: HttpAuthHandler?, host: String?, realm: String?) { }
    open fun shouldInterceptRequest(view: WebView?, url: String?): WebResourceResponse? = null
    open fun shouldInterceptRequest(view: WebView?, request: WebResourceRequest?): WebResourceResponse? = null
    open fun doUpdateVisitedHistory(view: WebView?, url: String?, isReload: Boolean) { }
    open fun onScaleChanged(view: WebView?, oldScale: Float, newScale: Float) { }
    open fun shouldOverrideKeyEvent(view: WebView?, event: android.view.KeyEvent?): Boolean = false
    open fun onTooManyRedirects(view: WebView?, cancelMsg: android.os.Message?, continueMsg: android.os.Message?) { }
}

open class WebChromeClient {
    constructor()
    open fun onProgressChanged(view: WebView?, newProgress: Int) { }
    open fun onReceivedTitle(view: WebView?, title: String?) { }
    open fun onReceivedIcon(view: WebView?, icon: android.graphics.Bitmap?) { }
    open fun onConsoleMessage(consoleMessage: Any?): Boolean = false
    open fun onConsoleMessage(message: String?, lineNumber: Int, sourceID: String?): Boolean = false
    open fun onShowFileChooser(webView: WebView?, filePathCallback: ValueCallback<Array<android.net.Uri>>?, fileChooserParams: Any?): Boolean = false
    open fun onCreateWindow(view: WebView?, isDialog: Boolean, isUserGesture: Boolean, resultMsg: android.os.Message?): Boolean = false
    open fun onCloseWindow(window: WebView?) { }
    open fun onRequestFocus(view: WebView?) { }
    open fun onJsAlert(view: WebView?, url: String?, message: String?, result: Any?): Boolean = false
    open fun onJsConfirm(view: WebView?, url: String?, message: String?, result: Any?): Boolean = false
    open fun onJsPrompt(view: WebView?, url: String?, message: String?, defaultValue: String?, result: Any?): Boolean = false
    open fun onGeolocationPermissionsShowPrompt(origin: String?, callback: Any?) { }
    open fun onPermissionRequest(request: Any?) { }
}

interface DownloadListener {
    fun onDownloadStart(url: String?, userAgent: String?, contentDisposition: String?, mimetype: String?, contentLength: Long)
}

interface ValueCallback<T> {
    fun onReceiveValue(value: T?)
}

interface WebResourceRequest {
    fun getUrl(): android.net.Uri?
    fun isForMainFrame(): Boolean
    fun isRedirect(): Boolean
    fun hasGesture(): Boolean
    fun getMethod(): String?
    fun getRequestHeaders(): MutableMap<String, String>?
}

abstract class WebResourceError {
    abstract fun getErrorCode(): Int
    abstract fun getDescription(): CharSequence?
}

open class WebResourceResponse {
    private var mimeTypeValue: String? = null
    private var encodingValue: String? = null
    private var statusCodeValue: Int = 200
    private var reasonPhraseValue: String? = null
    private var responseHeadersValue: MutableMap<String, String>? = null
    private var dataValue: java.io.InputStream? = null
    constructor()
    constructor(mimeType: String?, encoding: String?, data: java.io.InputStream?) { mimeTypeValue = mimeType; encodingValue = encoding; dataValue = data }
    constructor(mimeType: String?, encoding: String?, statusCode: Int, reasonPhrase: String?, responseHeaders: MutableMap<String, String>?, data: java.io.InputStream?) {
        mimeTypeValue = mimeType; encodingValue = encoding; statusCodeValue = statusCode
        reasonPhraseValue = reasonPhrase; responseHeadersValue = responseHeaders; dataValue = data
    }
    open fun getMimeType(): String? = mimeTypeValue
    open fun getEncoding(): String? = encodingValue
    open fun getStatusCode(): Int = statusCodeValue
    open fun getReasonPhrase(): String? = reasonPhraseValue
    open fun getResponseHeaders(): MutableMap<String, String>? = responseHeadersValue
    open fun getData(): java.io.InputStream? = dataValue
    open fun setMimeType(s: String?) { mimeTypeValue = s }
    open fun setEncoding(s: String?) { encodingValue = s }
    open fun setStatusCode(i: Int) { statusCodeValue = i }
    open fun setResponseHeaders(h: MutableMap<String, String>?) { responseHeadersValue = h }
    open fun setData(d: java.io.InputStream?) { dataValue = d }
}

open class SslErrorHandler {
    private var handled: Boolean = false
    private var proceedValue: Boolean = false
    constructor()
    open fun proceed() { handled = true; proceedValue = true }
    open fun cancel() { handled = true; proceedValue = false }
    internal fun wasProceeded(): Boolean = proceedValue
    internal fun wasHandled(): Boolean = handled
}

open class HttpAuthHandler {
    private var handled: Boolean = false
    private var usernameValue: String? = null
    private var passwordValue: String? = null
    constructor()
    open fun proceed(username: String?, password: String?) { handled = true; usernameValue = username; passwordValue = password }
    open fun cancel() { handled = true; usernameValue = null; passwordValue = null }
    private var useHttpAuthValue: Boolean = true
    fun setUseHttpAuthUsernamePassword(b: Boolean) { useHttpAuthValue = b }
    open fun useHttpAuthUsernamePassword(): Boolean = useHttpAuthValue
    internal fun wasHandled(): Boolean = handled
    internal fun getUsername(): String? = usernameValue
    internal fun getPassword(): String? = passwordValue
}

open class GeolocationPermissions {
    private val allowed = java.util.HashMap<String, Boolean>()
    constructor()
    open fun getAllowed(origin: String?, callback: ValueCallback<Boolean>?) { callback?.onReceiveValue(allowed[origin] ?: true) }
    open fun clear(origin: String?) { allowed.remove(origin) }
    open fun clearAll() { allowed.clear() }
    internal fun setAllowed(origin: String?, allow: Boolean) { if (origin != null) allowed[origin] = allow }
    companion object {
        private val instanceValue = GeolocationPermissions()
        @JvmStatic fun getInstance(): GeolocationPermissions = instanceValue
    }
}

open class CookieManager {
    private var acceptCookieValue: Boolean = true
    private var acceptThirdPartyValue: Boolean = true
    private val cookies = java.util.LinkedHashMap<String, String>()
    constructor()
    open fun setAcceptCookie(accept: Boolean) { acceptCookieValue = accept }
    open fun acceptCookie(): Boolean = acceptCookieValue
    open fun setAcceptThirdPartyCookies(webview: WebView?, accept: Boolean) { acceptThirdPartyValue = accept }
    open fun acceptThirdPartyCookies(webview: WebView?): Boolean = acceptThirdPartyValue
    open fun setCookie(url: String?, value: String?) {
        if (!acceptCookieValue) return
        val u = url ?: return
        val host = hostKey(u)
        if (value == null) { cookies.remove(host); return }
        val existing = cookies[host]
        if (existing.isNullOrEmpty()) cookies[host] = value
        else {
            val name = value.substringBefore("=", "").trim()
            val parts = existing.split(";").filter { it.isNotBlank() && !(name.isNotEmpty() && it.trim().startsWith(name + "=")) }.toMutableList()
            parts.add(value)
            cookies[host] = parts.joinToString("; ")
        }
    }
    open fun setCookie(url: String?, value: String?, callback: ValueCallback<Boolean>?) { setCookie(url, value); callback?.onReceiveValue(true) }
    open fun getCookie(url: String?): String? {
        val u = url ?: return null
        return cookies[hostKey(u)]
    }
    private fun hostKey(url: String): String {
        return try {
            val h = java.net.URI(url).getHost()
            if (h.isNullOrEmpty()) url else h.lowercase()
        } catch (e: Throwable) { url.lowercase() }
    }
    open fun removeAllCookies(callback: ValueCallback<Boolean>?) { cookies.clear(); callback?.onReceiveValue(true) }
    open fun removeAllCookies() { cookies.clear() }
    open fun removeSessionCookies(callback: ValueCallback<Boolean>?) { cookies.clear(); callback?.onReceiveValue(true) }
    open fun removeSessionCookies() { cookies.clear() }
    private var flushCount: Int = 0
    open fun flush() { flushCount++ }
    fun getFlushCount(): Int = flushCount
    companion object {
        private val instanceValue = CookieManager()
        @JvmStatic fun getInstance(): CookieManager = instanceValue
        @JvmStatic fun getInstance(context: android.content.Context?): CookieManager = instanceValue
    }
}

open class WebIconDatabase {
    private var opened: Boolean = false
    private var pathValue: String? = null
    private val icons = java.util.HashMap<String, Any?>()
    constructor()
    open fun open(path: String?) { opened = true; pathValue = path }
    open fun close() { opened = false }
    open fun removeAllIcons() { icons.clear() }
    private var iconRequestCount: Int = 0
    private var lastIconUrl: String? = null
    open fun requestIconForPageUrl(url: String?, listener: Any?) {
        iconRequestCount++; lastIconUrl = url
        if (url != null && listener != null) {
            try { listener.javaClass.getMethod("onReceiveIcon", android.graphics.Bitmap::class.java, String::class.java, Int::class.javaPrimitiveType)?.invoke(listener, icons[url], url, 0) } catch (e: Throwable) { }
        }
    }
    fun getIconRequestCount(): Int = iconRequestCount
    fun getLastIconUrl(): String? = lastIconUrl
    companion object {
        private val instanceValue = WebIconDatabase()
        @JvmStatic fun getInstance(): WebIconDatabase = instanceValue
    }
}

open class WebBackForwardList {
    private val items = ArrayList<Any?>()
    private var currentIndexValue: Int = -1
    constructor()
    open fun getCurrentIndex(): Int = currentIndexValue
    open fun getSize(): Int = items.size
    open fun getItemAtIndex(index: Int): Any? = if (index in 0 until items.size) items[index] else null
    open fun getCurrentItem(): Any? = if (currentIndexValue in 0 until items.size) items[currentIndexValue] else null
    open fun clone(): WebBackForwardList {
        val c = WebBackForwardList()
        c.items.addAll(items); c.currentIndexValue = currentIndexValue
        return c
    }
    internal fun addHistoryItem(item: Any?) {
        if (currentIndexValue < items.size - 1) { while (items.size > currentIndexValue + 1) items.removeAt(items.size - 1) }
        items.add(item); currentIndexValue = items.size - 1
    }
}
