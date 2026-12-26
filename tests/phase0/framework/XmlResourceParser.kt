package android.content.res

import android.util.AttributeSet
import android.util.AttrValue
import android.view.LayoutInflater
import android.view.LayoutNode

/**
 * Real XmlResourceParser backed by the host-parsed AXML tree encoded in the
 * resource table. Implements both XmlPullParser and AttributeSet so
 * MenuInflater / TypedArray can read menu/xml/drawable XML resources.
 */
open class XmlResourceParserImpl : XmlResourceParser {
    private var events: ArrayList<Event> = ArrayList()
    private var index: Int = 0
    private var started: Boolean = false
    private var closed: Boolean = false

    class Event(val type: Int, val name: String, val depth: Int, val node: LayoutNode?)

    fun open(res: Resources, resId: Int) {
        // Like Android, follow resource references (e.g. @color/alias -> xml)
        // when opening an XML resource (getXml/getLayout on an alias).
        var id = resId
        var raw: String? = null
        var depth = 0
        while (depth < 24) {
            raw = try { res.nativeInflateXml(id) } catch (e: Throwable) { null }
            if (raw != null && raw.isNotEmpty()) break
            val t = try { res.nativeResolveType(id) } catch (e: Throwable) { 0 }
            if (t != 1) break
            val d = try { res.nativeResolveData(id) } catch (e: Throwable) { 0 }
            if (d == 0 || d == id) break
            id = d
            depth++
        }
        raw = raw ?: ""
        val tree = try { LayoutInflater(null).parseLayoutTree(raw) } catch (e: Throwable) { null }
        events.clear()
        events.add(Event(org.xmlpull.v1.XmlPullParser.START_DOCUMENT, "", 0, null))
        if (tree != null && tree.name.isNotEmpty()) walk(tree, 1)
        events.add(Event(org.xmlpull.v1.XmlPullParser.END_DOCUMENT, "", 0, null))
        // Android's XmlBlock.Parser returned by Resources.getXml/getLayout starts
        // at START_DOCUMENT; callers advance with next() to reach the root START_TAG
        // (e.g. Compose's seekToStartTag() and MenuInflater).
        index = 0
    }
    private fun walk(node: LayoutNode, depth: Int) {
        events.add(Event(org.xmlpull.v1.XmlPullParser.START_TAG, node.name, depth, node))
        for (c in node.children) walk(c, depth + 1)
        events.add(Event(org.xmlpull.v1.XmlPullParser.END_TAG, node.name, depth, node))
    }
    private fun cur(): Event = if (index in events.indices) events[index] else events[events.size - 1]
    private fun currentNode(): LayoutNode? = cur().node

    override fun getEventType(): Int = cur().type
    override fun getName(): String? = cur().name.ifEmpty { null }
    override fun getNamespace(): String? = null
    override fun getDepth(): Int = cur().depth
    override fun getLineNumber(): Int = 1
    override fun next(): Int {
        if (index < events.size - 1) index++
        return getEventType()
    }
    override fun nextTag(): Int {
        var t = next()
        while (t == org.xmlpull.v1.XmlPullParser.TEXT || t == org.xmlpull.v1.XmlPullParser.COMMENT) t = next()
        return t
    }
    override fun close() { closed = true }

    /** Parse a plain-text XML document from an InputStream (XmlPullParser.setInput). */
    override fun setInput(input: java.io.InputStream?, encoding: String?) {
        events.clear()
        val raw = try {
            val b = java.io.ByteArrayOutputStream()
            val buf = ByteArray(4096)
            if (input != null) {
                while (true) {
                    val n = input.read(buf)
                    if (n <= 0) break
                    b.write(buf, 0, n)
                }
            }
            String(b.toByteArray(), java.nio.charset.StandardCharsets.UTF_8)
        } catch (e: Throwable) { "" }
        events.add(Event(org.xmlpull.v1.XmlPullParser.START_DOCUMENT, "", 0, null))
        val root = parseXmlText(raw)
        if (root != null) walk(root, 1)
        events.add(Event(org.xmlpull.v1.XmlPullParser.END_DOCUMENT, "", 0, null))
        index = 0
    }
    private fun parseXmlText(raw: String): LayoutNode? {
        val rootHolder = LayoutNode("", HashMap(), ArrayList())
        val stack = ArrayList<LayoutNode>()
        stack.add(rootHolder)
        var i = 0
        val n = raw.length
        while (i < n) {
            val lt = raw.indexOf('<', i)
            if (lt < 0) break
            if (raw.startsWith("<!--", lt)) { val e = raw.indexOf("-->", lt + 4); i = if (e < 0) n else e + 3; continue }
            if (raw.startsWith("<![CDATA[", lt)) { val e = raw.indexOf("]]>", lt + 9); i = if (e < 0) n else e + 3; continue }
            if (raw.startsWith("<?", lt)) { val e = raw.indexOf("?>", lt + 2); i = if (e < 0) n else e + 2; continue }
            if (raw.startsWith("<!", lt)) { val e = raw.indexOf('>', lt + 2); i = if (e < 0) n else e + 1; continue }
            val gt = raw.indexOf('>', lt + 1)
            if (gt < 0) break
            var body = raw.substring(lt + 1, gt).trim()
            i = gt + 1
            if (body.startsWith("/")) {
                if (stack.size > 1) stack.removeAt(stack.size - 1)
                continue
            }
            var selfClosing = false
            if (body.endsWith("/")) { selfClosing = true; body = body.substring(0, body.length - 1).trim() }
            // tag name
            var sp = 0
            while (sp < body.length && !body[sp].isWhitespace()) sp++
            val name = body.substring(0, sp)
            if (name.isEmpty()) continue
            val attrs = HashMap<Int, String>()
            val named = HashMap<String, String>()
            val attrTypes = HashMap<Int, Int>()
            val namedTypes = HashMap<String, Int>()
            var p = sp
            while (p < body.length) {
                while (p < body.length && body[p].isWhitespace()) p++
                if (p >= body.length) break
                val ks = p
                while (p < body.length && !body[p].isWhitespace() && body[p] != '=') p++
                val an = body.substring(ks, p)
                while (p < body.length && body[p].isWhitespace()) p++
                if (p >= body.length || body[p] != '=') { if (an.isNotEmpty()) { named[an] = "" }; continue }
                p++
                while (p < body.length && body[p].isWhitespace()) p++
                if (p >= body.length) break
                val q = body[p]
                var av = ""
                if (q == '"' || q == '\'') {
                    p++
                    val vs = p
                    while (p < body.length && body[p] != q) p++
                    av = body.substring(vs, p)
                    if (p < body.length) p++
                } else {
                    val vs = p
                    while (p < body.length && !body[p].isWhitespace()) p++
                    av = body.substring(vs, p)
                }
                val local = if (an.contains(':')) an.substringAfter(':') else an
                named[local] = av
                namedTypes[local] = 0
            }
            val node = LayoutNode(name, attrs, ArrayList())
            node.named.putAll(named)
            node.attrTypes.putAll(attrTypes)
            node.namedTypes.putAll(namedTypes)
            stack.get(stack.size - 1).children.add(node)
            if (!selfClosing) stack.add(node)
        }
        return if (rootHolder.children.size > 0) rootHolder.children[0] else null
    }

    // ---- AttributeSet ----
    override fun getAttributeCount(): Int = currentNode()?.attrs?.size ?: 0
    private fun attrList(): ArrayList<Pair<Int, String>> {
        val out = ArrayList<Pair<Int, String>>()
        val n = currentNode() ?: return out
        for (k in n.attrs.keys) out.add(Pair(k, n.attrs[k] ?: ""))
        return out
    }
    override fun getAttributeName(index: Int): String? {
        val n = currentNode() ?: return null
        val list = attrList()
        if (index < 0 || index >= list.size) return null
        val id = list[index].first
        for ((name, v) in n.named) {
            val idv = if (v.startsWith("@")) v.substring(1).toIntOrNull() ?: 0 else v.toIntOrNull() ?: 0
            if (idv == id) return name
        }
        return id.toString()
    }
    override fun getAttributeNamespace(index: Int): String? = null
    override fun getAttributeValue(index: Int): String? {
        val list = attrList()
        if (index < 0 || index >= list.size) return null
        return list[index].second
    }
    override fun getAttributeValue(namespace: String?, name: String?): String? {
        val n = currentNode() ?: return null
        if (name == null) return null
        return n.named[name]
    }
    override fun getAttributeNameResource(index: Int): Int {
        val list = attrList()
        if (index < 0 || index >= list.size) return 0
        return list[index].first
    }
    override fun getAttributeIntValue(namespace: String?, attribute: String?, defaultValue: Int): Int {
        val v = getAttributeValue(namespace, attribute) ?: return defaultValue
        return parseInt(v) ?: defaultValue
    }
    override fun getAttributeIntValue(index: Int, defaultValue: Int): Int {
        val v = getAttributeValue(index) ?: return defaultValue
        return parseInt(v) ?: defaultValue
    }
    private fun parseInt(v: String): Int? {
        if (v.startsWith("@") || v.startsWith("?")) return v.substring(1).toIntOrNull()
        return v.toIntOrNull()
    }
    override fun getAttributeBooleanValue(namespace: String?, attribute: String?, defaultValue: Boolean): Boolean {
        val v = getAttributeValue(namespace, attribute) ?: return defaultValue
        return if (v == "true" || v == "1") true else if (v == "false" || v == "0") false else defaultValue
    }
    override fun getAttributeBooleanValue(index: Int, defaultValue: Boolean): Boolean {
        val v = getAttributeValue(index) ?: return defaultValue
        return if (v == "true" || v == "1") true else if (v == "false" || v == "0") false else defaultValue
    }
    override fun getAttributeFloatValue(namespace: String?, attribute: String?, defaultValue: Float): Float {
        val v = getAttributeValue(namespace, attribute) ?: return defaultValue
        return v.toFloatOrNull() ?: defaultValue
    }
    override fun getAttributeFloatValue(index: Int, defaultValue: Float): Float {
        val v = getAttributeValue(index) ?: return defaultValue
        return v.toFloatOrNull() ?: defaultValue
    }
    override fun getAttributeListValue(namespace: String?, attribute: String?, options: Array<String>?, defaultValue: Int): Int = defaultValue
    override fun getAttributeListValue(index: Int, options: Array<String>?, defaultValue: Int): Int = defaultValue
    override fun getIdAttribute(): String? = null
    override fun getIdAttributeResourceValue(defaultValue: Int): Int = defaultValue
    override fun getStyleAttribute(): Int {
        val v = getAttributeValue("", "style") ?: return 0
        return parseInt(v) ?: 0
    }
    override fun getClassAttribute(): String? = getAttributeValue("", "class")
    override fun getPositionDescription(): String? = "XML document"
    fun getAttr(attrId: Int): AttrValue? {
        val n = currentNode() ?: return null
        val v = n.attrs[attrId] ?: return null
        val vt = n.attrTypes[attrId] ?: 0
        if (vt != 0) return AttrValue.ofTyped(v, vt)
        return AttrValue.of(v)
    }
    fun findByResourceId(res: Resources, resId: Int) {
        // internal helper used by Resources.getXml
    }
}
