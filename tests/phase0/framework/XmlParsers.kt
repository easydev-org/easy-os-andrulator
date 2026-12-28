package javax.xml.parsers

import org.w3c.dom.Document
import org.w3c.dom.Element
import org.w3c.dom.Node
import org.w3c.dom.NodeList
import java.io.InputStream

/** DomNodeList backed by an ArrayList of DOM nodes. */
open class SimpleNodeList(private val items: ArrayList<Node>) : NodeList {
    override fun getLength(): Int = items.size
    override fun item(index: Int): Node? = if (index in items.indices) items[index] else null
}

private fun decodeDomEsc(s: String): String {
    if (s.indexOf('\\') < 0) return s
    val b = StringBuilder()
    var i = 0
    while (i < s.length) {
        val c = s.get(i)
        if (c == '\\' && i + 1 < s.length) {
            val n = s.get(i + 1)
            when (n) {
                'n' -> { b.append('\n'); i += 2 }
                'r' -> { b.append('\r'); i += 2 }
                't' -> { b.append('\t'); i += 2 }
                else -> { b.append(n); i += 2 }
            }
        } else { b.append(c); i++ }
    }
    return b.toString()
}

open class DomElement(
    private val qname: String,
    private val ns: String?,
    private val local: String?,
    val attrs: ArrayList<DomAttr>,
    val children: ArrayList<Node>,
    private val parent: DomElement?
) : Element {
    override fun getNodeName(): String = qname
    override fun getNamespaceURI(): String? = ns
    override fun getLocalName(): String? = local
    override fun getChildNodes(): NodeList = SimpleNodeList(children)
    override fun lookupPrefix(namespaceURI: String?): String? {
        if (namespaceURI == null) return null
        for (a in attrs) {
            if (a.qname == "xmlns" && namespaceURI.isEmpty()) return null
            if (a.qname.startsWith("xmlns:") && a.value == namespaceURI) return a.qname.substring(6)
        }
        return parent?.lookupPrefix(namespaceURI)
    }
    override fun getAttribute(name: String): String {
        for (a in attrs) if (a.qname == name || a.local == name) return a.value
        return ""
    }
    override fun getAttributeNS(namespaceURI: String?, localName: String?): String {
        val wantNs = namespaceURI ?: ""
        for (a in attrs) {
            if (a.local == localName && (a.ns ?: "") == wantNs) return a.value
        }
        return ""
    }
}

open class DomAttr(val qname: String, val ns: String?, val local: String?, val value: String)

open class DomText(private val data: String) : Node {
    override fun getNodeName(): String = "#text"
    override fun getChildNodes(): NodeList = SimpleNodeList(ArrayList())
    override fun getNamespaceURI(): String? = null
    override fun getLocalName(): String? = null
    override fun lookupPrefix(namespaceURI: String?): String? = null
}

open class DomDocument(private val root: DomElement) : Document {
    override fun getNodeName(): String = "#document"
    override fun getChildNodes(): NodeList { val l = ArrayList<Node>(); l.add(root); return SimpleNodeList(l) }
    override fun getNamespaceURI(): String? = null
    override fun getLocalName(): String? = null
    override fun lookupPrefix(namespaceURI: String?): String? = null
    override fun getDocumentElement(): Element? = root
}

/**
 * Minimal DOM parser layer: the raw XML text is parsed by the host
 * (javax.xml.parsers.DomParser.nativeParseDom) into a compact record
 * encoding, then materialised into DOM nodes here.
 */
open class DomParser {
    companion object {
        @JvmStatic external fun nativeParseDom(raw: String): String
    }
}

private class DomBuilder {
    val all = ArrayList<DomElement>()
    val parentIdx = ArrayList<Int>()
    var root: DomElement? = null

    fun build(encoded: String): Document? {
        if (encoded.isEmpty()) return null
        val lines = encoded.split('\n')
        for (line in lines) {
            if (line.isEmpty()) continue
            val f = line.split('\u001f')
            if (f.isEmpty()) continue
            when (f[0]) {
                "E" -> {
                    if (f.size < 6) continue
                    val idx = f[1].toIntOrNull() ?: continue
                    val pIdx = f[2].toIntOrNull() ?: -1
                    val qname = decodeDomEsc(f[3])
                    val ns = decodeDomEsc(f[4]).ifEmpty { null }
                    val local = decodeDomEsc(f[5]).ifEmpty { null }
                    val parent = if (pIdx >= 0 && pIdx < all.size) all[pIdx] else null
                    val el = DomElement(qname, ns, local, ArrayList(), ArrayList(), parent)
                    while (all.size <= idx) { all.add(el); parentIdx.add(-1) }
                    all[idx] = el; parentIdx[idx] = pIdx
                    if (parent != null) parent.children.add(el)
                    if (pIdx < 0) root = el
                }
                "A" -> {
                    if (f.size < 6) continue
                    val owner = f[1].toIntOrNull() ?: continue
                    if (owner < 0 || owner >= all.size) continue
                    val a = DomAttr(decodeDomEsc(f[2]), decodeDomEsc(f[3]).ifEmpty { null }, decodeDomEsc(f[4]).ifEmpty { null }, decodeDomEsc(f[5]))
                    all[owner].attrs.add(a)
                }
                "T" -> {
                    if (f.size < 4) continue
                    val owner = f[1].toIntOrNull() ?: continue
                    if (owner < 0 || owner >= all.size) continue
                    val text = decodeDomEsc(f[2])
                    if (text.isEmpty()) continue
                    all[owner].children.add(DomText(text))
                }
            }
        }
        return if (root != null) DomDocument(root!!) else null
    }
}

open class DocumentBuilder {
    open fun parse(source: org.xml.sax.InputSource?): Document? {
        val input = source?.getByteStream() ?: return null
        return parse(input)
    }
    open fun parse(input: InputStream?): Document? {
        if (input == null) return null
        val b = java.io.ByteArrayOutputStream()
        val buf = ByteArray(8192)
        while (true) {
            val n = input.read(buf)
            if (n <= 0) break
            b.write(buf, 0, n)
        }
        val raw = String(b.toByteArray(), java.nio.charset.StandardCharsets.UTF_8)
        val enc = try { DomParser.nativeParseDom(raw) } catch (e: Throwable) { "" }
        return try { DomBuilder().build(enc) } catch (e: Throwable) { null }
    }
}

open class DocumentBuilderFactory {
    private var namespaceAware: Boolean = false
    open fun setNamespaceAware(v: Boolean) { namespaceAware = v }
    open fun isNamespaceAware(): Boolean = namespaceAware
    open fun newDocumentBuilder(): DocumentBuilder = DocumentBuilder()
    companion object {
        @JvmStatic fun newInstance(): DocumentBuilderFactory = DocumentBuilderFactory()
    }
}
