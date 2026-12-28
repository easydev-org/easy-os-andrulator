package org.apache.http.params

open class HttpParams {
    constructor()
    open fun getParameter(name: String?): Any? = null
    open fun setParameter(name: String?, value: Any?): HttpParams = this
    open fun removeParameter(name: String?) { }
    open fun copy(): HttpParams = HttpParams()
}
