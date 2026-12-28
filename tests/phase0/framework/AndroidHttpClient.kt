package android.net.http

import android.content.Context

open class AndroidHttpClient private constructor() {
    private var params: org.apache.http.params.HttpParams? = null
    open fun close() { }
    open fun execute(host: org.apache.http.HttpHost?, request: org.apache.http.HttpRequest?): org.apache.http.HttpResponse? = null
    open fun execute(request: org.apache.http.HttpRequest?): org.apache.http.HttpResponse? = null
    open fun execute(host: org.apache.http.HttpHost?, request: org.apache.http.HttpRequest?, context: Any?): org.apache.http.HttpResponse? = null
    open fun getParams(): org.apache.http.params.HttpParams? = params
    open fun enableCurlLogging(name: String?, level: Int) { }
    open fun disableCurlLogging() { }
    companion object {
        const val DEFAULT_SYNC_MIN_GZIP_BYTES: Long = 0L
        @JvmStatic fun newInstance(userAgent: String?): AndroidHttpClient = AndroidHttpClient()
        @JvmStatic fun newInstance(userAgent: String?, context: Context?): AndroidHttpClient = AndroidHttpClient()
        @JvmStatic fun getMinGzipSize(context: Context?): Long = 0L
        @JvmStatic fun parseDate(dateString: String?): Long = 0L
        @JvmStatic fun modifyRequestToAcceptGzipResponse(request: Any?) { }
        @JvmStatic fun getUngzippedContent(entity: Any?): java.io.InputStream = java.io.ByteArrayInputStream(ByteArray(0))
        @JvmStatic fun getCompressedEntity(data: ByteArray?, resolver: android.content.ContentResolver?): Any? = null
    }
}
