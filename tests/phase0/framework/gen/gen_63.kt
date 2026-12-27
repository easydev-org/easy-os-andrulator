package android.webkit

import andru.stub.Stub

open class MimeTypeMap {
    constructor()
    open fun getMimeTypeFromExtension(ljavalangstring: String): String = ""
    companion object {
        @JvmStatic fun getSingleton(): android.webkit.MimeTypeMap = Stub.make("Landroid/webkit/MimeTypeMap;", 3) as android.webkit.MimeTypeMap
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
    open fun loadUrl(url: String?) { loadUrl(url, null) }
    open fun loadUrl(url: String?, additionalHttpHeaders: MutableMap<String, String>?) {
        urlValue = url
        var html: String? = null
        val u = url ?: ""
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
        contentText = extractVisibleText(html)
        titleValue = extractTitle(html)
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
    open fun getUrl(): String? = urlValue
    open fun getTitle(): String? = titleValue
    open fun getProgress(): Int = 100
    open fun canGoBack(): Boolean = false
    open fun canGoForward(): Boolean = false
    open fun goBack() { }
    open fun goForward() { }
    open fun reload() { }
    open fun stopLoading() { }
    open fun clearHistory() { }
    open fun clearCache(b: Boolean) { }
    open fun getSettings(): android.webkit.WebSettings = android.webkit.WebSettings()
    open fun setWebViewClient(client: android.webkit.WebViewClient?) { clientValue = client }
    open fun setWebChromeClient(client: android.webkit.WebChromeClient?) { chromeClientValue = client }
    open fun setDownloadListener(l: android.webkit.DownloadListener?) { }
    open fun addJavascriptInterface(obj: Any?, name: String?) { }
    open fun removeJavascriptInterface(name: String?) { }
    open fun evaluateJavascript(script: String?, resultCallback: android.webkit.ValueCallback<String>?) {
        try { resultCallback?.onReceiveValue("null") } catch (e: Throwable) { }
    }
    open fun postUrl(url: String?, postData: ByteArray?) { loadUrl(url) }
    open fun setNetworkAvailable(networkUp: Boolean) { }
    open fun getWebViewClassLoader(): ClassLoader? = WebView::class.java.classLoader
    open fun destroy() { }
    open fun onPause() { }
    open fun onResume() { }
    open fun getSettings2(): Any? = getSettings()
    companion object {
        @JvmStatic fun findAddress(ljavalangstring: String): String = ""
    }
}


open class WebSettings {
    constructor()
    private var javaScriptEnabled: Boolean = true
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
    open fun setDefaultTextEncodingName(s: String?) { }
    open fun setLayoutAlgorithm(a: Any?) { }
    open fun setMixedContentMode(m: Int) { }
    open fun setCacheMode(m: Int) { }
    open fun setMediaPlaybackRequiresUserGesture(b: Boolean) { }
    open fun setJavaScriptCanOpenWindowsAutomatically(b: Boolean) { }
    open fun setSupportMultipleWindows(b: Boolean) { }
    open fun setOffscreenPreRaster(b: Boolean) { }
    open fun setSafeBrowsingEnabled(b: Boolean) { }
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

interface WebResourceError {
    fun getErrorCode(): Int
    fun getDescription(): CharSequence?
}

open class WebResourceResponse {
    constructor()
    constructor(mimeType: String?, encoding: String?, data: java.io.InputStream?)
    constructor(mimeType: String?, encoding: String?, statusCode: Int, reasonPhrase: String?, responseHeaders: MutableMap<String, String>?, data: java.io.InputStream?)
    open fun getMimeType(): String? = null
    open fun getEncoding(): String? = null
    open fun getStatusCode(): Int = 200
    open fun getReasonPhrase(): String? = null
    open fun getResponseHeaders(): MutableMap<String, String>? = null
    open fun getData(): java.io.InputStream? = null
    open fun setMimeType(s: String?) { }
    open fun setEncoding(s: String?) { }
    open fun setStatusCode(i: Int) { }
    open fun setResponseHeaders(h: MutableMap<String, String>?) { }
    open fun setData(d: java.io.InputStream?) { }
}

open class SslErrorHandler {
    constructor()
    open fun proceed() { }
    open fun cancel() { }
}

open class HttpAuthHandler {
    constructor()
    open fun proceed(username: String?, password: String?) { }
    open fun cancel() { }
    open fun useHttpAuthUsernamePassword(): Boolean = false
}

open class GeolocationPermissions {
    constructor()
    open fun getAllowed(origin: String?, callback: ValueCallback<Boolean>?) { callback?.onReceiveValue(true) }
    open fun clear(origin: String?) { }
    open fun clearAll() { }
    companion object {
        @JvmStatic fun getInstance(): GeolocationPermissions = GeolocationPermissions()
    }
}

open class CookieManager {
    constructor()
    open fun setAcceptCookie(accept: Boolean) { }
    open fun acceptCookie(): Boolean = true
    open fun setAcceptThirdPartyCookies(webview: WebView?, accept: Boolean) { }
    open fun acceptThirdPartyCookies(webview: WebView?): Boolean = true
    open fun setCookie(url: String?, value: String?) { }
    open fun setCookie(url: String?, value: String?, callback: ValueCallback<Boolean>?) { callback?.onReceiveValue(true) }
    open fun getCookie(url: String?): String? = null
    open fun removeAllCookies(callback: ValueCallback<Boolean>?) { callback?.onReceiveValue(true) }
    open fun removeAllCookies() { }
    open fun removeSessionCookies(callback: ValueCallback<Boolean>?) { callback?.onReceiveValue(true) }
    open fun removeSessionCookies() { }
    open fun flush() { }
    companion object {
        @JvmStatic fun getInstance(): CookieManager = CookieManager()
        @JvmStatic fun getInstance(context: android.content.Context?): CookieManager = CookieManager()
    }
}

open class WebIconDatabase {
    constructor()
    open fun open(path: String?) { }
    open fun close() { }
    open fun removeAllIcons() { }
    open fun requestIconForPageUrl(url: String?, listener: Any?) { }
    companion object {
        @JvmStatic fun getInstance(): WebIconDatabase = WebIconDatabase()
    }
}

open class WebBackForwardList {
    constructor()
    open fun getCurrentIndex(): Int = 0
    open fun getSize(): Int = 0
    open fun getItemAtIndex(index: Int): Any? = null
    open fun getCurrentItem(): Any? = null
    open fun clone(): WebBackForwardList = WebBackForwardList()
}
