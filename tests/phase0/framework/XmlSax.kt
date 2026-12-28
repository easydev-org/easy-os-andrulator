package org.xml.sax

import java.io.InputStream

open class InputSource {
    private var byteStream: InputStream? = null
    private var systemId: String? = null
    private var publicId: String? = null
    constructor()
    constructor(byteStream: InputStream?) { this.byteStream = byteStream }
    constructor(systemId: String?) { this.systemId = systemId }
    open fun getByteStream(): InputStream? = byteStream
    open fun setByteStream(s: InputStream?) { byteStream = s }
    open fun getSystemId(): String? = systemId
    open fun setSystemId(s: String?) { systemId = s }
    open fun getPublicId(): String? = publicId
    open fun setPublicId(s: String?) { publicId = s }
}

open class SAXParseException : Exception {
    private var locatorValue: Locator? = null
    private var publicIdValue: String? = null
    private var systemIdValue: String? = null
    private var lineNumberValue: Int = -1
    private var columnNumberValue: Int = -1
    constructor(message: String?) : super(message)
    constructor(message: String?, locator: Locator?) : super(message) {
        locatorValue = locator
        publicIdValue = locator?.getPublicId(); systemIdValue = locator?.getSystemId()
        lineNumberValue = locator?.getLineNumber() ?: -1; columnNumberValue = locator?.getColumnNumber() ?: -1
    }
    constructor(message: String?, publicId: String?, systemId: String?, lineNumber: Int, columnNumber: Int) : super(message) {
        publicIdValue = publicId; systemIdValue = systemId; lineNumberValue = lineNumber; columnNumberValue = columnNumber
    }
    open fun getLocator(): Locator? = locatorValue
    open fun getPublicId(): String? = publicIdValue
    open fun getSystemId(): String? = systemIdValue
    open fun getLineNumber(): Int = lineNumberValue
    open fun getColumnNumber(): Int = columnNumberValue
}

open class SAXNotRecognizedException(message: String?) : Exception(message) { constructor() : this(null) }
open class SAXNotSupportedException(message: String?) : Exception(message) { constructor() : this(null) }
open class SAXException(message: String?) : Exception(message) {
    constructor() : this(null)
    constructor(message: String?, e: Exception?) : this(message)
}

interface Locator {
    fun getPublicId(): String?
    fun getSystemId(): String?
    fun getLineNumber(): Int
    fun getColumnNumber(): Int
}

interface EntityResolver { fun resolveEntity(publicId: String?, systemId: String?): InputSource? = null }
interface DTDHandler { fun notationDecl(name: String?, publicId: String?, systemId: String?) { }; fun unparsedEntityDecl(name: String?, publicId: String?, systemId: String?, notationName: String?) { } }
interface ErrorHandler { fun warning(exception: SAXParseException?) { }; fun error(exception: SAXParseException?) { }; fun fatalError(exception: SAXParseException?) { } }

interface ContentHandler {
    fun setDocumentLocator(locator: Locator?) { }
    fun startDocument() { }
    fun endDocument() { }
    fun startPrefixMapping(prefix: String?, uri: String?) { }
    fun endPrefixMapping(prefix: String?) { }
    fun startElement(uri: String?, localName: String?, qName: String?, atts: Attributes?) { }
    fun endElement(uri: String?, localName: String?, qName: String?) { }
    fun characters(ch: CharArray?, start: Int, length: Int) { }
    fun ignorableWhitespace(ch: CharArray?, start: Int, length: Int) { }
    fun processingInstruction(target: String?, data: String?) { }
    fun skippedEntity(name: String?) { }
}

open class DefaultHandler : EntityResolver, DTDHandler, ContentHandler, ErrorHandler {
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

interface Attributes {
    fun getLength(): Int = 0
    fun getURI(index: Int): String? = null
    fun getLocalName(index: Int): String? = null
    fun getQName(index: Int): String? = null
    fun getType(index: Int): String? = null
    fun getValue(index: Int): String? = null
    fun getIndex(uri: String?, localName: String?): Int = -1
    fun getIndex(qName: String?): Int = -1
    fun getType(uri: String?, localName: String?): String? = null
    fun getType(qName: String?): String? = null
    fun getValue(uri: String?, localName: String?): String? = null
    fun getValue(qName: String?): String? = null
}

interface Attributes2 : Attributes {
    fun isDeclared(i: Int): Boolean = false
    fun isDeclared(qName: String?): Boolean = false
}

interface XMLReader {
    fun getContentHandler(): ContentHandler?
    fun setContentHandler(handler: ContentHandler?)
    fun getDTDHandler(): DTDHandler?
    fun setDTDHandler(handler: DTDHandler?)
    fun getEntityResolver(): EntityResolver?
    fun setEntityResolver(resolver: EntityResolver?)
    fun getErrorHandler(): ErrorHandler?
    fun setErrorHandler(handler: ErrorHandler?)
    fun setFeature(name: String?, value: Boolean)
    fun getFeature(name: String?): Boolean
    fun setProperty(name: String?, value: Any?)
    fun getProperty(name: String?): Any?
    fun parse(input: InputSource?)
    fun parse(systemId: String?)
}
