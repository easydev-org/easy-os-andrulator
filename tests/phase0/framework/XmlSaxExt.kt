package org.xml.sax.ext

/** Minimal SAX lexical handler interfaces used by jackrabbit-webdav's
 *  ResultHelper (it checks `instanceof LexicalHandler` on the ContentHandler). */
interface LexicalHandler {
    fun startDTD(name: String?, publicId: String?, systemId: String?) { }
    fun endDTD() { }
    fun startEntity(name: String?) { }
    fun endEntity(name: String?) { }
    fun startCDATA() { }
    fun endCDATA() { }
    fun comment(ch: CharArray?, start: Int, length: Int) { }
}
