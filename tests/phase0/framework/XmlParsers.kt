package javax.xml.parsers

import org.w3c.dom.Document
import org.w3c.dom.Element
import org.w3c.dom.Node
import org.w3c.dom.NodeList
import org.w3c.dom.Text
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
    override fun getNodeType(): Short = 1
    override fun getNamespaceURI(): String? = ns
    override fun getLocalName(): String? = local
    override fun getTagName(): String = qname
    override fun getParentNode(): Node? = parent
    override fun getChildNodes(): NodeList = SimpleNodeList(children)
    override fun getFirstChild(): Node? = children.firstOrNull()
    override fun getLastChild(): Node? = children.lastOrNull()
    override fun getNextSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i >= 0 && i + 1 < p.children.size) p.children[i + 1] else null
    }
    override fun getPreviousSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i > 0) p.children[i - 1] else null
    }
    override fun getTextContent(): String? {
        val sb = StringBuilder()
        for (c in children) { val t = c.getTextContent(); if (t != null) sb.append(t) }
        return sb.toString()
    }
    override fun setTextContent(text: String?) {
        children.clear()
        if (!text.isNullOrEmpty()) children.add(DomText(text, this))
    }
    override fun lookupPrefix(namespaceURI: String?): String? {
        if (namespaceURI == null) return null
        for (a in attrs) {
            if (a.qname == "xmlns" && namespaceURI.isEmpty()) return null
            if (a.qname.startsWith("xmlns:") && a.textValue == namespaceURI) return a.qname.substring(6)
        }
        return parent?.lookupPrefix(namespaceURI)
    }
    override fun lookupNamespaceURI(prefix: String?): String? {
        val want = prefix ?: ""
        for (a in attrs) {
            if (want.isEmpty() && a.qname == "xmlns") return a.textValue
            if (want.isNotEmpty() && a.qname == "xmlns:$want") return a.textValue
        }
        return parent?.lookupNamespaceURI(prefix)
    }
    override fun getAttribute(name: String): String {
        for (a in attrs) if (a.qname == name || a.local == name) return a.textValue
        return ""
    }
    override fun getAttributeNS(namespaceURI: String?, localName: String?): String {
        val wantNs = namespaceURI ?: ""
        for (a in attrs) {
            if (a.local == localName && (a.ns ?: "") == wantNs) return a.textValue
        }
        return ""
    }
    override fun hasAttribute(name: String): Boolean {
        for (a in attrs) if (a.qname == name || a.local == name) return true
        return false
    }
    override fun hasAttributeNS(namespaceURI: String?, localName: String?): Boolean {
        val wantNs = namespaceURI ?: ""
        for (a in attrs) if (a.local == localName && (a.ns ?: "") == wantNs) return true
        return false
    }
    override fun getAttributeNode(name: String): org.w3c.dom.Attr? {
        for (a in attrs) if (a.qname == name || a.local == name) return a
        return null
    }
    override fun getAttributeNodeNS(namespaceURI: String?, localName: String?): org.w3c.dom.Attr? {
        val wantNs = namespaceURI ?: ""
        for (a in attrs) if (a.local == localName && (a.ns ?: "") == wantNs) return a
        return null
    }
    override fun setAttribute(name: String, value: String) {
        for (a in attrs) if (a.qname == name) { a.textValue = value; return }
        attrs.add(DomAttr(name, null, null, value, this))
    }
    override fun setAttributeNS(namespaceURI: String?, qualifiedName: String?, value: String) {
        val q = qualifiedName ?: ""
        val l = if (q.contains(':')) q.substringAfter(':') else q
        for (a in attrs) if (a.local == l && (a.ns ?: "") == (namespaceURI ?: "")) { a.textValue = value; return }
        attrs.add(DomAttr(q, namespaceURI, l, value, this))
    }
    override fun removeAttribute(name: String) {
        attrs.removeAll { it.qname == name }
    }
    override fun removeAttributeNS(namespaceURI: String?, localName: String?) {
        val wantNs = namespaceURI ?: ""
        attrs.removeAll { it.local == localName && (it.ns ?: "") == wantNs }
    }
    override fun getAttributes(): org.w3c.dom.NamedNodeMap = AttrMap(attrs)
    override fun hasAttributes(): Boolean = attrs.isNotEmpty()
    override fun getElementsByTagName(name: String): NodeList = collectByTag(name, null)
    override fun getElementsByTagNameNS(namespaceURI: String?, localName: String?): NodeList = collectByTag(null, namespaceURI to localName)
    private fun collectByTag(tag: String?, nsLocal: Pair<String?, String?>?): NodeList {
        val out = ArrayList<Node>()
        fun walk(n: Node) {
            for (i in 0 until n.getChildNodes().getLength()) {
                val c = n.getChildNodes().item(i) ?: continue
                if (c is Element) {
                    val match = if (nsLocal == null) {
                        tag == "*" || c.getTagName() == tag || c.getLocalName() == tag
                    } else {
                        (nsLocal.first == "*" || c.getNamespaceURI() == nsLocal.first) &&
                        (nsLocal.second == "*" || c.getLocalName() == nsLocal.second)
                    }
                    if (match) out.add(c)
                    walk(c)
                }
            }
        }
        walk(this)
        return SimpleNodeList(out)
    }
}

open class DomAttr(
    val qname: String,
    val ns: String?,
    val local: String?,
    var textValue: String,
    private val owner: DomElement? = null
) : org.w3c.dom.Attr {
    override fun getValue(): String? = textValue
    override fun setValue(value: String?) { textValue = value ?: "" }
    override fun getNodeName(): String = qname
    override fun getNodeType(): Short = 2
    override fun getNodeValue(): String? = textValue
    override fun setNodeValue(value: String?) { textValue = value ?: "" }
    override fun getLocalName(): String? = local
    override fun getNamespaceURI(): String? = ns
    override fun getName(): String = qname
    override fun getChildNodes(): NodeList = SimpleNodeList(ArrayList())
    override fun lookupPrefix(namespaceURI: String?): String? = null
    override fun getTextContent(): String? = textValue
    override fun getOwnerElement(): Element? = owner
}

open class AttrMap(private val attrs: ArrayList<DomAttr>) : org.w3c.dom.NamedNodeMap {
    override fun getLength(): Int = attrs.size
    override fun item(index: Int): Node? = if (index in attrs.indices) attrs[index] else null
    override fun getNamedItem(name: String?): Node? = attrs.firstOrNull { it.qname == name }
    override fun getNamedItemNS(namespaceURI: String?, localName: String?): Node? =
        attrs.firstOrNull { it.local == localName && (it.ns ?: "") == (namespaceURI ?: "") }
}

open class DomText(private val data: String, private val parent: DomElement? = null) : org.w3c.dom.Text {
    override fun getNodeName(): String = "#text"
    override fun getNodeType(): Short = 3
    override fun getNodeValue(): String? = data
    override fun getTextContent(): String? = data
    override fun getData(): String = data
    override fun getParentNode(): Node? = parent
    override fun getNextSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i >= 0 && i + 1 < p.children.size) p.children[i + 1] else null
    }
    override fun getPreviousSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i > 0) p.children[i - 1] else null
    }
    override fun getChildNodes(): NodeList = SimpleNodeList(ArrayList())
    override fun getNamespaceURI(): String? = null
    override fun getLocalName(): String? = null
    override fun lookupPrefix(namespaceURI: String?): String? = null
}

open class DomComment(private val data: String, private val parent: DomElement? = null) : org.w3c.dom.Comment {
    override fun getNodeName(): String = "#comment"
    override fun getNodeType(): Short = 8
    override fun getNodeValue(): String? = data
    override fun getTextContent(): String? = data
    override fun getData(): String = data
    override fun getParentNode(): Node? = parent
    override fun getNextSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i >= 0 && i + 1 < p.children.size) p.children[i + 1] else null
    }
    override fun getPreviousSibling(): Node? {
        val p = parent ?: return null
        val i = p.children.indexOfFirst { it === this }
        return if (i > 0) p.children[i - 1] else null
    }
    override fun getChildNodes(): NodeList = SimpleNodeList(ArrayList())
    override fun getNamespaceURI(): String? = null
    override fun getLocalName(): String? = null
    override fun lookupPrefix(namespaceURI: String?): String? = null
}

open class DomDocument(private var root: DomElement? = null) : Document {
    private val createdChildren: ArrayList<Node> = ArrayList()
    override fun getNodeName(): String = "#document"
    override fun getNodeType(): Short = 9
    override fun getChildNodes(): NodeList {
        val l = ArrayList<Node>()
        root?.let { l.add(it) }
        l.addAll(createdChildren)
        return SimpleNodeList(l)
    }
    override fun getNamespaceURI(): String? = null
    override fun getLocalName(): String? = null
    override fun lookupPrefix(namespaceURI: String?): String? = null
    override fun getDocumentElement(): Element? = root ?: createdChildren.firstOrNull { it.getNodeType().toInt() == 1 } as? Element
    override fun getTextContent(): String? = root?.getTextContent() ?: ""
    override fun getElementsByTagName(name: String): NodeList {
        val out = ArrayList<Node>()
        val r = root
        if (r != null) {
            if (name == "*" || r.getTagName() == name || r.getLocalName() == name) out.add(r)
            val sub = r.getElementsByTagName(name)
            for (i in 0 until sub.getLength()) sub.item(i)?.let { out.add(it) }
        }
        return SimpleNodeList(out)
    }
    override fun getElementsByTagNameNS(namespaceURI: String?, localName: String?): NodeList {
        val out = ArrayList<Node>()
        val r = root
        if (r != null) {
            val sub = r.getElementsByTagNameNS(namespaceURI, localName)
            for (i in 0 until sub.getLength()) sub.item(i)?.let { out.add(it) }
        }
        return SimpleNodeList(out)
    }
    override fun createElement(tagName: String): Element {
        val e = DomElement(tagName, null, null, ArrayList(), ArrayList(), null)
        if (root == null) root = e else createdChildren.add(e)
        return e
    }
    override fun createElementNS(namespaceURI: String?, qualifiedName: String?): Element {
        val q = qualifiedName ?: ""
        val e = DomElement(q, namespaceURI, if (q.contains(':')) q.substringAfter(':') else q, ArrayList(), ArrayList(), null)
        if (root == null) root = e else createdChildren.add(e)
        return e
    }
    override fun createTextNode(data: String?): Text {
        val t = DomText(data ?: "")
        createdChildren.add(t)
        return t
    }
    override fun createComment(data: String?): org.w3c.dom.Comment {
        val c = DomComment(data ?: "")
        createdChildren.add(c)
        return c
    }
    override fun createAttribute(name: String): org.w3c.dom.Attr = DomAttr(name, null, null, "")
    override fun createAttributeNS(namespaceURI: String?, qualifiedName: String?): org.w3c.dom.Attr {
        val q = qualifiedName ?: ""
        return DomAttr(q, namespaceURI, if (q.contains(':')) q.substringAfter(':') else q, "")
    }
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
                    all[owner].children.add(DomText(text, all[owner]))
                }
            }
        }
        return if (root != null) DomDocument(root!!) else null
    }
}

open class DocumentBuilder {
    private var entityResolver: org.xml.sax.EntityResolver? = null
    private var errorHandler: org.xml.sax.ErrorHandler? = null
    open fun setEntityResolver(resolver: org.xml.sax.EntityResolver?) { entityResolver = resolver }
    open fun getEntityResolver(): org.xml.sax.EntityResolver? = entityResolver
    open fun setErrorHandler(handler: org.xml.sax.ErrorHandler?) { errorHandler = handler }
    open fun getErrorHandler(): org.xml.sax.ErrorHandler? = errorHandler

    open fun setSchema(schema: javax.xml.validation.Schema?) { }
    open fun getSchema(): javax.xml.validation.Schema? = null
    open fun setValidationMode(mode: Int) { }
    open fun getValidationMode(): Int = 0
    open fun newDocument(): Document = DomDocument()
    open fun parse(file: java.io.File?): Document? {
        if (file == null) return null
        return parse(java.io.FileInputStream(file))
    }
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
    private var ignoringComments: Boolean = false
    private var ignoringElementContentWhitespace: Boolean = false
    private var coalescing: Boolean = false
    private var expandEntityReferences: Boolean = true
    private var validating: Boolean = false
    private var xincludeAware: Boolean = false
    private val features: HashMap<String, Boolean> = HashMap()
    private val attributes: HashMap<String, Any?> = HashMap()
    open fun setNamespaceAware(v: Boolean) { namespaceAware = v }
    open fun isNamespaceAware(): Boolean = namespaceAware
    open fun setIgnoringComments(v: Boolean) { ignoringComments = v }
    open fun isIgnoringComments(): Boolean = ignoringComments
    open fun setIgnoringElementContentWhitespace(v: Boolean) { ignoringElementContentWhitespace = v }
    open fun isIgnoringElementContentWhitespace(): Boolean = ignoringElementContentWhitespace
    open fun setCoalescing(v: Boolean) { coalescing = v }
    open fun isCoalescing(): Boolean = coalescing
    open fun setExpandEntityReferences(v: Boolean) { expandEntityReferences = v }
    open fun isExpandEntityReferences(): Boolean = expandEntityReferences
    open fun setValidating(v: Boolean) { validating = v }
    open fun isValidating(): Boolean = validating
    open fun setXIncludeAware(v: Boolean) { xincludeAware = v }
    open fun isXIncludeAware(): Boolean = xincludeAware
    open fun setFeature(name: String, value: Boolean) { features[name] = value }
    open fun getFeature(name: String): Boolean = features[name] ?: false
    open fun setAttribute(name: String, value: Any?) { attributes[name] = value }
    open fun getAttribute(name: String): Any? = attributes[name]
    open fun setSchema(schema: javax.xml.validation.Schema?) { }
    open fun getSchema(): javax.xml.validation.Schema? = null
    open fun newDocumentBuilder(): DocumentBuilder = DocumentBuilder()
    companion object {
        @JvmStatic fun newInstance(): DocumentBuilderFactory = DocumentBuilderFactory()
        @JvmStatic fun newInstance(factoryClassName: String?, classLoader: ClassLoader?): DocumentBuilderFactory = DocumentBuilderFactory()
    }
}
