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
    open fun loadUrl(url: String?) { }
    open fun loadUrl(url: String?, additionalHttpHeaders: MutableMap<String, String>?) { }
    open fun loadData(data: String?, mimeType: String?, encoding: String?) { }
    open fun loadDataWithBaseURL(baseUrl: String?, data: String?, mimeType: String?, encoding: String?, historyUrl: String?) { }
    open fun getUrl(): String? = null
    open fun getTitle(): String? = null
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
    open fun setWebViewClient(client: android.webkit.WebViewClient?) { }
    open fun setWebChromeClient(client: android.webkit.WebChromeClient?) { }
    open fun setDownloadListener(l: android.webkit.DownloadListener?) { }
    open fun evaluateJavascript(script: String?, resultCallback: android.webkit.ValueCallback<String>?) { }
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
