package org.xml.sax

import java.io.InputStream

open class InputSource {
    private var byteStream: InputStream? = null
    constructor()
    constructor(byteStream: InputStream?) { this.byteStream = byteStream }
    open fun getByteStream(): InputStream? = byteStream
    open fun setByteStream(s: InputStream?) { byteStream = s }
}
