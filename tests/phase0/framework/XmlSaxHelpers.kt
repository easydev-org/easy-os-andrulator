package org.xml.sax.helpers

import org.xml.sax.InputSource
import org.xml.sax.Locator
import org.xml.sax.Attributes
import org.xml.sax.SAXParseException

/**
 * The SAX helper package is not part of our framework overlay, but
 * jackrabbit-webdav (Nextcloud) constructs `org.xml.sax.helpers.DefaultHandler`
 * as a benign ErrorHandler/EntityResolver for WebDAV XML parsing.
 */
open class DefaultHandler : org.xml.sax.EntityResolver, org.xml.sax.DTDHandler, org.xml.sax.ContentHandler, org.xml.sax.ErrorHandler {
    constructor()
    override fun resolveEntity(publicId: String?, systemId: String?): InputSource? = null
    override fun notationDecl(name: String?, publicId: String?, systemId: String?) { }
    override fun unparsedEntityDecl(name: String?, publicId: String?, systemId: String?, notationName: String?) { }
    override fun warning(exception: SAXParseException?) { }
    override fun error(exception: SAXParseException?) { }
    override fun fatalError(exception: SAXParseException?) { }
    override fun setDocumentLocator(locator: Locator?) { }
    override fun startDocument() { }
    override fun endDocument() { }
    override fun startPrefixMapping(prefix: String?, uri: String?) { }
    override fun endPrefixMapping(prefix: String?) { }
    override fun startElement(uri: String?, localName: String?, qName: String?, atts: Attributes?) { }
    override fun endElement(uri: String?, localName: String?, qName: String?) { }
    override fun characters(ch: CharArray?, start: Int, length: Int) { }
    override fun ignorableWhitespace(ch: CharArray?, start: Int, length: Int) { }
    override fun processingInstruction(target: String?, data: String?) { }
    override fun skippedEntity(name: String?) { }
}
