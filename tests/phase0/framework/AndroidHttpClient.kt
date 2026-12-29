package android.net.http

import android.content.Context

open class AndroidHttpClient private constructor() {
    private var params: org.apache.http.params.HttpParams? = null
    private var closed: Boolean = false
    private var closeCount: Int = 0
    private var curlLogging: Boolean = false
    private var curlLoggingName: String? = null
    private var curlLoggingLevel: Int = 0
    private var userAgentValue: String? = null
    private var lastRequest: org.apache.http.HttpRequest? = null
    private var lastHost: org.apache.http.HttpHost? = null
    private var lastContext: Any? = null
    private var lastResponse: org.apache.http.HttpResponse? = null
    private var executeCount: Int = 0
    open fun close() { closed = true; closeCount++ }
    fun isClosed(): Boolean = closed
    fun getCloseCount(): Int = closeCount
    open fun execute(host: org.apache.http.HttpHost?, request: org.apache.http.HttpRequest?): org.apache.http.HttpResponse? {
        lastHost = host; lastRequest = request; executeCount++
        return lastResponse
    }
    open fun execute(request: org.apache.http.HttpRequest?): org.apache.http.HttpResponse? {
        lastRequest = request; executeCount++
        return lastResponse
    }
    open fun execute(host: org.apache.http.HttpHost?, request: org.apache.http.HttpRequest?, context: Any?): org.apache.http.HttpResponse? {
        lastHost = host; lastRequest = request; lastContext = context; executeCount++
        return lastResponse
    }
    fun setResponseForTest(resp: org.apache.http.HttpResponse?) { lastResponse = resp }
    fun getExecuteCount(): Int = executeCount
    fun getLastRequest(): org.apache.http.HttpRequest? = lastRequest
    fun getLastHost(): org.apache.http.HttpHost? = lastHost
    fun getLastContext(): Any? = lastContext
    fun getUserAgent(): String? = userAgentValue
    open fun getParams(): org.apache.http.params.HttpParams? = params
    open fun enableCurlLogging(name: String?, level: Int) { curlLogging = true; curlLoggingName = name; curlLoggingLevel = level }
    open fun disableCurlLogging() { curlLogging = false; curlLoggingName = null; curlLoggingLevel = 0 }
    fun isCurlLoggingEnabled(): Boolean = curlLogging
    fun getCurlLoggingName(): String? = curlLoggingName
    fun getCurlLoggingLevel(): Int = curlLoggingLevel
    companion object {
        const val DEFAULT_SYNC_MIN_GZIP_BYTES: Long = 0L
        private var minGzipSize: Long = 0L
        private var lastGzipModifiedRequest: Any? = null
        private var lastCompressedEntityData: ByteArray? = null
        @JvmStatic fun newInstance(userAgent: String?): AndroidHttpClient = AndroidHttpClient().also { it.userAgentValue = userAgent }
        @JvmStatic fun newInstance(userAgent: String?, context: Context?): AndroidHttpClient = AndroidHttpClient().also { it.userAgentValue = userAgent }
        @JvmStatic fun getMinGzipSize(context: Context?): Long = minGzipSize
        @JvmStatic fun setMinGzipSizeForTest(v: Long) { minGzipSize = v }
        @JvmStatic fun parseDate(dateString: String?): Long = 0L
        @JvmStatic fun modifyRequestToAcceptGzipResponse(request: Any?) { lastGzipModifiedRequest = request }
        fun getLastGzipModifiedRequest(): Any? = lastGzipModifiedRequest
        @JvmStatic fun getUngzippedContent(entity: Any?): java.io.InputStream = java.io.ByteArrayInputStream(ByteArray(0))
        @JvmStatic fun getCompressedEntity(data: ByteArray?, resolver: android.content.ContentResolver?): Any? {
            lastCompressedEntityData = data
            return if (data == null) null else java.io.ByteArrayInputStream(data)
        }
        fun getLastCompressedEntityData(): ByteArray? = lastCompressedEntityData
    }
}
