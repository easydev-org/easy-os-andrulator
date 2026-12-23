package android.webkit

import andru.stub.Stub

open class MimeTypeMap {
    constructor()
    open fun getMimeTypeFromExtension(ljavalangstring: String): String = ""
    companion object {
        @JvmStatic fun getSingleton(): android.webkit.MimeTypeMap = Stub.make("Landroid/webkit/MimeTypeMap;", 3) as android.webkit.MimeTypeMap
    }
}

open class WebView {
    constructor()
    companion object {
        @JvmStatic fun findAddress(ljavalangstring: String): String = ""
    }
}
