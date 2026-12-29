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
    override fun getNamespace(): String? = "http://schemas.android.com/apk/res/android"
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
            val buf = ByteArray(8192)
            if (input != null) {
                while (true) {
                    val n = input.read(buf)
                    if (n <= 0) break
                    b.write(buf, 0, n)
                }
            }
            String(b.toByteArray(), java.nio.charset.StandardCharsets.UTF_8)
        } catch (e: Throwable) { "" }
        val encoded = try { nativeParsePlainXml(raw) } catch (e: Throwable) { "" }
        val root = if (encoded.isNotEmpty()) try { LayoutInflater(null).parseLayoutTree(encoded) } catch (e: Throwable) { null } else null
        events.add(Event(org.xmlpull.v1.XmlPullParser.START_DOCUMENT, "", 0, null))
        if (root != null) walk(root, 1)
        events.add(Event(org.xmlpull.v1.XmlPullParser.END_DOCUMENT, "", 0, null))
        index = 0
    }
    override fun nativeParsePlainXml(raw: String): String = ""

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
    override fun getAttributeNamespace(index: Int): String? = "http://schemas.android.com/apk/res/android"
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
    override fun getIdAttribute(): String? = currentNode()?.named?.get("id")
    override fun getIdAttributeResourceValue(defaultValue: Int): Int {
        val v = getIdAttribute() ?: return defaultValue
        val n = if (v.startsWith("@")) v.substring(1) else v
        return n.toIntOrNull() ?: defaultValue
    }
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
        // Re-open the document at the given XML resource id (used by
        // Resources.getXml + AppCompat/menu inflation helpers).
        open(res, resId)
    }
}
