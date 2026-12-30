package javax.xml.transform.sax

import javax.xml.transform.Transformer
import javax.xml.transform.Result
import java.util.ArrayList

open class SaxTransformerHandler : TransformerHandler, org.xml.sax.ext.LexicalHandler {
    private var result: javax.xml.transform.Result? = null
    private var transformer = Transformer()
    private val stack: ArrayList<String> = ArrayList()
    private val sb = StringBuilder()
    private val prefixNames: ArrayList<String> = ArrayList()
    private val prefixUris: ArrayList<String> = ArrayList()
    override fun setResult(result: javax.xml.transform.Result?) { this.result = result }
    override fun getTransformer(): Transformer = transformer
    override fun setSystemId(systemId: String?) { }
    override fun getSystemId(): String? = null
    private fun write(text: String) {
        val r = result
        if (r is javax.xml.transform.stream.StreamResult) {
            val w = r.getWriter()
            if (w != null) { w.write(text); w.flush() }
            else r.getOutputStream()?.write(text.toByteArray(java.nio.charset.StandardCharsets.UTF_8))
        }
    }
    override fun startDocument() {
        sb.setLength(0); stack.clear(); prefixNames.clear(); prefixUris.clear()
        sb.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
    }
    override fun endDocument() { write(sb.toString()) }
    override fun startPrefixMapping(prefix: String?, uri: String?) { prefixNames.add(prefix ?: ""); prefixUris.add(uri ?: "") }
    override fun endPrefixMapping(prefix: String?) { }
    override fun startElement(uri: String?, localName: String?, qName: String?, atts: org.xml.sax.Attributes?) {
        val name = qName ?: localName ?: ""
        sb.append('<').append(name)
        var pi = 0
        while (pi < prefixNames.size) {
            sb.append(" xmlns:").append(prefixNames.get(pi)).append("=\"").append(prefixUris.get(pi)).append('"')
            pi += 1
        }
        prefixNames.clear(); prefixUris.clear()
        if (atts != null) {
            var i = 0
            while (i < atts.getLength()) {
                val q = atts.getQName(i) ?: atts.getLocalName(i) ?: ""
                val v = atts.getValue(i) ?: ""
                sb.append(' ').append(q).append("=\"").append(v.replace("&", "&amp;").replace("<", "&lt;").replace("\"", "&quot;")).append('"')
                i += 1
            }
        }
        sb.append('>')
        stack.add(name)
    }
    override fun endElement(uri: String?, localName: String?, qName: String?) {
        val idx = stack.size - 1
        val name = if (idx >= 0) stack.removeAt(idx) else (qName ?: localName ?: "")
        sb.append("</").append(name).append('>')
    }
    override fun characters(ch: CharArray?, start: Int, length: Int) {
        if (ch != null) sb.append(String(ch, start, length).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))
    }
    override fun ignorableWhitespace(ch: CharArray?, start: Int, length: Int) { characters(ch, start, length) }
    override fun processingInstruction(target: String?, data: String?) { }
    override fun setDocumentLocator(locator: org.xml.sax.Locator?) { }
    override fun skippedEntity(name: String?) { }
    override fun startDTD(name: String?, publicId: String?, systemId: String?) { }
    override fun endDTD() { }
    override fun startEntity(name: String?) { }
    override fun endEntity(name: String?) { }
    override fun startCDATA() { }
    override fun endCDATA() { }
    override fun comment(ch: CharArray?, start: Int, length: Int) { }
}

interface TransformerHandler : org.xml.sax.ContentHandler {
    fun setResult(result: javax.xml.transform.Result?)
    fun getTransformer(): Transformer
    fun setSystemId(systemId: String?)
    fun getSystemId(): String?
}

open class SAXResult : Result {
    private var handler: org.xml.sax.ContentHandler? = null
    constructor() : super()
    constructor(handler: org.xml.sax.ContentHandler?) : super() { this.handler = handler }
    open fun getHandler(): org.xml.sax.ContentHandler? = handler
    open fun setHandler(handler: org.xml.sax.ContentHandler?) { this.handler = handler }
}



open class SAXTransformerFactory : javax.xml.transform.TransformerFactory() {
    open fun newTransformerHandler(): TransformerHandler = SaxTransformerHandler()
    open fun newTransformerHandler(src: javax.xml.transform.Source?): TransformerHandler = SaxTransformerHandler()
    open fun newTransformerHandler(templates: Any?): TransformerHandler = SaxTransformerHandler()
}
