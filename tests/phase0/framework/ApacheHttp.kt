package org.apache.http

open class HttpHost(private val hostname: String?, private val port: Int, private val scheme: String?) {
    constructor(hostname: String?) : this(hostname, -1, null)
    constructor(hostname: String?, port: Int) : this(hostname, port, null)
    fun getHostName(): String? = hostname
    fun getPort(): Int = port
    fun getSchemeName(): String? = scheme
    open fun toURI(): String = (scheme ?: "http") + "://" + (hostname ?: "") + (if (port > 0) ":" + port else "")
}

interface HttpRequest {
    fun getRequestLine(): Any?
    fun getAllHeaders(): Array<Any?>?
    fun getHeaders(name: String?): Array<Any?>?
    fun getFirstHeader(name: String?): Any?
    fun addHeader(header: Any?) { }
    fun addHeader(name: String?, value: String?) { }
    fun setHeader(header: Any?) { }
    fun setHeader(name: String?, value: String?) { }
    fun removeHeader(header: Any?) { }
    fun removeHeaders(name: String?) { }
    fun containsHeader(name: String?): Boolean = false
    fun getParams(): org.apache.http.params.HttpParams? = null
    fun setParams(params: org.apache.http.params.HttpParams?) { }
}

interface HttpResponse {
    fun getStatusLine(): Any?
    fun getEntity(): HttpEntity?
    fun setEntity(entity: HttpEntity?) { }
    fun getAllHeaders(): Array<Any?>?
    fun getHeaders(name: String?): Array<Any?>?
    fun getFirstHeader(name: String?): Any?
    fun addHeader(header: Any?) { }
    fun addHeader(name: String?, value: String?) { }
    fun setHeader(header: Any?) { }
    fun setHeader(name: String?, value: String?) { }
    fun removeHeader(header: Any?) { }
    fun removeHeaders(name: String?) { }
    fun containsHeader(name: String?): Boolean = false
    fun getParams(): org.apache.http.params.HttpParams? = null
    fun setParams(params: org.apache.http.params.HttpParams?) { }
}

interface HttpEntity {
    fun getContent(): java.io.InputStream?
    fun getContentLength(): Long = -1L
    fun getContentType(): Any? = null
    fun isStreaming(): Boolean = false
    fun isChunked(): Boolean = false
    fun isRepeatable(): Boolean = false
    fun writeTo(out: java.io.OutputStream?) { }
    fun consumeContent() { }
}

interface StatusLine {
    fun getStatusCode(): Int = 0
    fun getReasonPhrase(): String? = null
    fun getProtocolVersion(): Any? = null
}
