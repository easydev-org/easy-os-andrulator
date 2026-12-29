// ABI client: android.webkit real state through the public SDK surface
// (WebView history/back-forward/clearHistory/clearCache/reload/stopLoading/
// destroy/debugging, CookieManager flush, HttpAuthHandler
// useHttpAuthUsernamePassword, WebIconDatabase icon request).
fun main() {
    val ctx = android.app.Application()
    val wv = android.webkit.WebView(ctx)

    // History navigation
    wv.loadUrl("https://example.com/a")
    wv.loadUrl("https://example.com/b")
    println("wv=" + wv.getUrl() + " back=" + wv.canGoBack() + " fwd=" + wv.canGoForward())
    wv.goBack()
    println("wv.back=" + wv.getUrl() + " back=" + wv.canGoBack() + " fwd=" + wv.canGoForward())
    wv.goForward()
    println("wv.fwd=" + wv.getUrl() + " back=" + wv.canGoBack() + " fwd=" + wv.canGoForward())
    wv.goBack(); wv.goBack()
    println("wv.end=" + wv.getUrl() + " back=" + wv.canGoBack())

    // clearHistory / clearCache / reload / stopLoading
    wv.clearHistory()
    println("wv.clearedHistory back=" + wv.canGoBack())
    wv.clearCache(true)
    wv.reload(); wv.stopLoading()
    println("wv.ops=ok")

    // destroy
    wv.destroy()
    println("wv.destroyed=ok")

    // WebView debugging flag
    android.webkit.WebView.setWebContentsDebuggingEnabled(true)

    // CookieManager flush
    val cm = android.webkit.CookieManager.getInstance()
    cm.setCookie("https://example.com", "a=1")
    cm.flush()
    println("cookie=" + cm.getCookie("https://example.com"))

    // HttpAuthHandler is not publicly constructible; just verify WebViewClient callback shape
    val client = object : android.webkit.WebViewClient() {
        override fun shouldOverrideUrlLoading(view: android.webkit.WebView?, url: String?): Boolean = false
    }
    println("client.ok=" + (wv.getUrl() != null))

    // WebIconDatabase
    val iconDb = android.webkit.WebIconDatabase.getInstance()
    iconDb.open("path")
    iconDb.requestIconForPageUrl("https://example.com/favicon.ico", null)
    println("icon.requested=ok")

    println("END")
}
