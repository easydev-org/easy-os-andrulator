package android.view

import android.content.Context
import android.content.res.Resources
import android.util.AttributeSet
import android.widget.RelativeLayout
import android.widget.ScrollView
import android.widget.HorizontalScrollView
import android.widget.ProgressBar
import android.widget.ListView
import android.widget.ImageView
import android.widget.TextView

/**
 * Binary XML layout inflation (LayoutInflater) and the real view widgets used
 * by typical Android layouts. The layout XML is parsed by the host (AXML) and
 * exposed through LayoutInflater.inflateLayout(resId) as a tree of
 * [LayoutNode]s carrying resolved attributes.
 */
class LayoutNode(val name: String, @JvmField val attrs: HashMap<Int, String>, @JvmField val children: ArrayList<LayoutNode>) {
    @JvmField val attrsId: Int = System.identityHashCode(attrs)
    @JvmField var named: HashMap<String, String> = HashMap()
    /** Raw Res_value type per attribute resource id (0 = unknown). */
    @JvmField var attrTypes: HashMap<Int, Int> = HashMap()
    /** Raw Res_value type per named attribute (0 = unknown). */
    @JvmField var namedTypes: HashMap<String, Int> = HashMap()
    constructor(name: String, attrs: HashMap<Int, String>, children: ArrayList<LayoutNode>,
                named: HashMap<String, String>, attrTypes: HashMap<Int, Int>, namedTypes: HashMap<String, Int>) : this(name, attrs, children) {
        this.named = named; this.attrTypes = attrTypes; this.namedTypes = namedTypes
    }
    /** Shared per-node AttrValue cache (AttributeSetImpl is created several times per node). */
    @JvmField val attrValueCache: HashMap<Int, android.util.AttrValue> = HashMap()
    // Resolved TypedArray snapshots for obtainStyledAttributes(node, attrs, defStyleAttr, defStyleRes)
    // (identity of attrs array + defStyleAttr + defStyleRes).
    // Cache entries: [attrsArray(ref), themeId, defStyleAttr, defStyleRes] -> snapshot.
    // attrs is compared by reference identity (===), never by hash.
    // Cache entries keyed by (attrs reference identity hash, themeId, def styles)
    // in a HashMap; the stored entry re-checks reference identity on hit so hash
    // collisions can never return another array's snapshot.
    @JvmField val typedArrays: HashMap<Long, Array<Any?>> = HashMap()
    private var lastKeyAttrs: IntArray? = null
    private var lastKeyTheme: Int = -1
    private var lastKeyAttr: Int = 0
    private var lastKeyRes: Int = 0
    private var lastKeyVal: Array<Any?>? = null
    private fun keyOf(themeId: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): Long =
        ((System.identityHashCode(attrs).toLong() and 0xffffffffL) shl 32) or
            ((themeId.toLong() and 0xffffL) shl 16) or
            ((defStyleAttr.toLong() and 0xffL) shl 8) or (defStyleRes.toLong() and 0xffL)
    fun getTypedArrayCache(themeId: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): Array<Any?>? {
        if (lastKeyVal != null && lastKeyAttrs === attrs && lastKeyTheme == themeId && lastKeyAttr == defStyleAttr && lastKeyRes == defStyleRes) return lastKeyVal
        val e = typedArrays[keyOf(themeId, attrs, defStyleAttr, defStyleRes)] ?: return null
        if ((e[0] as IntArray) !== attrs || e[1] != themeId || e[2] != defStyleAttr || e[3] != defStyleRes) return null
        @Suppress("UNCHECKED_CAST")
        val v = e[4] as Array<Any?>
        lastKeyAttrs = attrs; lastKeyTheme = themeId; lastKeyAttr = defStyleAttr; lastKeyRes = defStyleRes; lastKeyVal = v
        return v
    }
    fun putTypedArrayCache(themeId: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int, snap: Array<Any?>) {
        if (typedArrays.size >= 32) return
        typedArrays[keyOf(themeId, attrs, defStyleAttr, defStyleRes)] = arrayOf(attrs, themeId, defStyleAttr, defStyleRes, snap)
        lastKeyAttrs = attrs; lastKeyTheme = themeId; lastKeyAttr = defStyleAttr; lastKeyRes = defStyleRes; lastKeyVal = snap
    }
    // Whole TypedArray instances by the same key (obtainStyledAttributes returns
    // the same read-only TypedArray for repeated inflations of this node).
    @JvmField val typedArrayObjs: HashMap<Long, Any> = HashMap()
    fun getTypedArrayObj(themeId: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): Any? {
        if (lastObjAttrs === attrs && lastObjTheme == themeId && lastObjAttr == defStyleAttr && lastObjRes == defStyleRes) return lastObjVal
        val e = typedArrayObjs[keyOf(themeId, attrs, defStyleAttr, defStyleRes)] ?: return null
        val arr = e as Array<Any>
        if ((arr[0] as IntArray) !== attrs || arr[1] != themeId || arr[2] != defStyleAttr || arr[3] != defStyleRes) return null
        lastObjAttrs = attrs; lastObjTheme = themeId; lastObjAttr = defStyleAttr; lastObjRes = defStyleRes; lastObjVal = arr[4]
        return arr[4]
    }
    fun putTypedArrayObj(themeId: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int, obj: Any) {
        if (typedArrayObjs.size >= 32) return
        typedArrayObjs[keyOf(themeId, attrs, defStyleAttr, defStyleRes)] = arrayOf(attrs, themeId, defStyleAttr, defStyleRes, obj)
        lastObjAttrs = attrs; lastObjTheme = themeId; lastObjAttr = defStyleAttr; lastObjRes = defStyleRes; lastObjVal = obj
    }
    private var lastObjAttrs: IntArray? = null
    private var lastObjTheme: Int = -1
    private var lastObjAttr: Int = 0
    private var lastObjRes: Int = 0
    private var lastObjVal: Any? = null
    // Resolved XML attribute strings per Theme instance (or a sentinel for null theme).
    @JvmField val resolvedAttrCache: HashMap<Int, HashMap<Int, String>> = HashMap()
}

@JvmField internal val MISSING_ATTR = android.util.AttrValue()

/** Parsed layout trees by raw host encoding (immutable; shared across
 * LayoutInflater instances). */
@JvmField internal val layoutTreeCache: HashMap<String, LayoutNode> = HashMap()

object XmlAttrs {
    // android:* attribute resource ids
    const val ID = 0x010100d0
    const val TEXT = 0x0101014f
    const val TEXT_SIZE = 0x01010095
    const val TEXT_COLOR = 0x01010098
    const val HINT = 0x01010150
    const val LAYOUT_WIDTH = 0x010100f4
    const val LAYOUT_HEIGHT = 0x010100f5
    const val LAYOUT_WEIGHT = 0x01010181
    const val LAYOUT_GRAVITY = 0x010100b3
    const val LAYOUT_MARGIN = 0x010100f6
    const val LAYOUT_MARGIN_LEFT = 0x010100f7
    const val LAYOUT_MARGIN_TOP = 0x010100f8
    const val LAYOUT_MARGIN_RIGHT = 0x010100f9
    const val LAYOUT_MARGIN_BOTTOM = 0x010100fa
    const val ORIENTATION = 0x010100c4
    const val GRAVITY = 0x010100af
    const val PADDING = 0x010100d5
    const val PADDING_LEFT = 0x010100d6
    const val PADDING_TOP = 0x010100d7
    const val PADDING_RIGHT = 0x010100d8
    const val PADDING_BOTTOM = 0x010100d9
    const val PADDING_START = 0x010103b2
    const val PADDING_END = 0x010103b3
    const val BACKGROUND = 0x010100d4
    const val SRC = 0x01010119
    const val VISIBILITY = 0x010100dc
    const val CLICKABLE = 0x010100e5
    const val ENABLED = 0x0101000e
    const val FOCUSABLE = 0x010100da
    const val MAX_LINES = 0x01010153
    const val SINGLE_LINE = 0x0101015d
    const val LINES = 0x01010154
    const val MIN_HEIGHT = 0x01010120
    const val MIN_WIDTH = 0x0101011f
    const val TAG = 0x010100d1
    const val CONTENT_DESCRIPTION = 0x01010273
    const val ALPHA = 0x0101031f
    const val ELEVATION = 0x01010440
    const val SCALE_TYPE = 0x0101011d
    const val PROGRESS = 0x01010137
    const val MAX = 0x01010136
    const val CHECKED = 0x01010106
    const val BUTTON = 0x01010019
    const val TEXT_ON = 0x01010124
    const val TEXT_OFF = 0x01010125
    const val TEXT_STYLE = 0x01010097
    const val TEXT_APPEARANCE = 0x01010034
    const val LINE_SPACING_EXTRA = 0x01010217
    const val LINE_SPACING_MULTIPLIER = 0x01010218
    const val FONT_FAMILY = 0x010103ac
    const val TEXT_IS_SELECTABLE = 0x0101015b
    const val ELLIPSIZE = 0x0101009b
    const val INPUT_TYPE = 0x01010220
    const val IME_OPTIONS = 0x01010264
    const val DRAWABLE_START = 0x010103b4
    const val DRAWABLE_END = 0x010103b6
    const val DRAWABLE_LEFT = 0x01010102
    const val DRAWABLE_TOP = 0x01010103
    const val DRAWABLE_RIGHT = 0x01010104
    const val DRAWABLE_BOTTOM = 0x01010105
    const val INDETERMINATE = 0x01010139
    const val DIVIDER = 0x01010129
    const val LIST_DIVIDER = 0x010100b2
    const val CLIP_TO_PADDING = 0x010100eb
    const val SCROLLBARS = 0x010100aa
    const val FADING_EDGE = 0x010100e0
    const val LAYOUT_ALIGN_PARENT_TOP = 0x010100b4
    const val LAYOUT_ALIGN_PARENT_BOTTOM = 0x010100b5
    const val LAYOUT_ALIGN_PARENT_LEFT = 0x010100b6
    const val LAYOUT_ALIGN_PARENT_RIGHT = 0x010100b7
    const val LAYOUT_CENTER_HORIZONTAL = 0x010100b8
    const val LAYOUT_CENTER_VERTICAL = 0x010100b9
    const val LAYOUT_CENTER_IN_PARENT = 0x010100ba
    const val LAYOUT_BELOW = 0x010100bb
    const val LAYOUT_ABOVE = 0x010100bc
    const val LAYOUT_TO_LEFT_OF = 0x010100bd
    const val LAYOUT_TO_RIGHT_OF = 0x010100be
    const val LAYOUT_ALIGN_TOP = 0x010100bf
    const val LAYOUT_ALIGN_BOTTOM = 0x010100c0
    const val LAYOUT_ALIGN_LEFT = 0x010100c1
    const val LAYOUT_ALIGN_RIGHT = 0x010100c2
    const val LAYOUT_ALIGN_BASELINE = 0x010100c3
    const val LAYOUT_ALIGN_START = 0x0101035a
    const val LAYOUT_ALIGN_END = 0x0101035b
    const val LAYOUT_TO_START_OF = 0x0101035c
    const val LAYOUT_TO_END_OF = 0x0101035d
    const val LAYOUT_ALIGN_WITH_PARENT_IF_MISSING = 0x010100c4 + 0x10000
    const val WEIGHT_SUM = 0x01010182
    const val BASELINE_ALIGNED = 0x01010178
    const val ORIENTATION_VERTICAL = 1
    const val ORIENTATION_HORIZONTAL = 0
    const val VISIBLE = 0
    const val INVISIBLE = 4
    const val GONE = 8
    const val MATCH_PARENT = -1
    const val WRAP_CONTENT = -2
}

/** Resolve attributes for a view being inflated (like obtainStyledAttributes). */
class LayoutAttrResolver(@JvmField val context: Context?, @JvmField val node: LayoutNode) {
    @JvmField val theme: Resources.Theme? = try { context?.getTheme() } catch (e: Throwable) { null }
    @JvmField val res: Resources? = try { context?.resources } catch (e: Throwable) { null }
    @JvmField val themeId: Int = theme?.themeId ?: 0
    @JvmField val typed: HashMap<Int, String> = node.resolvedAttrCache[themeId] ?: HashMap<Int, String>().also { node.resolvedAttrCache[themeId] = it }
    // Single-entry fast path: most views query the same attr (id/text/background)
    // several times in a row during inflation.
    @JvmField var lastAttr: Int = Int.MIN_VALUE
    @JvmField var lastVal: String? = null
    private fun value(attr: Int): String? {
        if (attr == lastAttr) return lastVal
        val c = typed[attr]
        if (c != null) { lastAttr = attr; lastVal = c; return c }
        val raw = node.attrs[attr]
        if (raw == null) { typed[attr] = ""; lastAttr = attr; lastVal = ""; return null }
        val v = resolveRaw(attr, raw)
        typed[attr] = v
        lastAttr = attr; lastVal = v
        return v
    }
    private fun resolveRaw(attr: Int, raw: String): String {
        val th = theme
        if (th != null) return th.resolveRawString(raw)
        if (raw.startsWith("@")) {
            val id = raw.substring(1).toIntOrNull() ?: return ""
            val r = res ?: return ""
            // id resources resolve to themselves (aapt stores them as false/0)
            val tn = try { r.nativeGetTypeName(id) } catch (e: Throwable) { "" }
            if (tn == "id") return id.toString()
            val t = try { r.nativeResolveType(id) } catch (e: Throwable) { 0 }
            val d = try { r.nativeResolveData(id) } catch (e: Throwable) { 0 }
            // ?attr reference stored as a resource reference (vtype=2): resolve
            // through the theme so ?attr/actionBarSize etc. yield a real value.
            if (t == 2) {
                val tv: android.util.TypedValue? = try { theme?.resolveAttrValue(id) } catch (e: Throwable) { null }
                if (tv != null) {
                    if (tv.type == 3) return (tv.string ?: "").toString()
                    if (tv.type in 0x1c..0x1f) return "#" + tv.data.toUInt().toString(16).padStart(8, '0')
                    return tv.data.toString()
                }
                return ""
            }
            // Framework resource ids (android.R.*, package 0x01) referenced
            // directly from a layout: ids resolve to themselves; colors/strings
            // resolve through the flat framework maps exposed by the host.
            if (id >= 0x01000000 && id < 0x02000000) {
                if (t == 3) return try { r.nativeResolveString(id) } catch (e: Throwable) { "" }
                if (t in 0x1c..0x1f) return "#" + d.toUInt().toString(16).padStart(8, '0')
                // android.R.id.* lives in type 0x02 (attr/id); treat unknown
                // framework refs as id references.
                return id.toString()
            }
            if (t == 3) return try { r.nativeResolveString(id) } catch (e: Throwable) { "" }
            if (t in 0x1c..0x1f) return "#" + d.toUInt().toString(16).padStart(8, '0')
            // id resources are self-referential references (data 0) -> the id itself
            if (t == 1 && d == 0) return id.toString()
            if (t == 1 && r.nativeGetTypeName(id) == "id") return d.toString()
            return d.toString()
        }
        if (raw.startsWith("?")) {
            val id = raw.substring(1).toIntOrNull() ?: return ""
            val tv: android.util.TypedValue? = try { theme?.resolveAttrValue(id) } catch (e: Throwable) { null }
            if (tv != null) {
                if (tv.type == 3) return (tv.string ?: "").toString()
                if (tv.type in 0x1c..0x1f) return "#" + tv.data.toUInt().toString(16).padStart(8, '0')
                return tv.data.toString()
            }
            return ""
        }
        return raw
    }
    fun has(attr: Int): Boolean {
        // Only XML attributes count for LayoutAttrResolver.has; missing attrs
        // never need theme resolution. Cache misses as "" so repeated probes
        // for the same absent attr are a single map hit.
        if (attr == lastAttr) return lastVal != null && lastVal != ""
        val c = typed[attr]
        if (c != null) { lastAttr = attr; lastVal = c; return c != "" }
        if (!node.attrs.containsKey(attr)) { typed[attr] = ""; lastAttr = attr; lastVal = ""; return false }
        return hasValue(attr)
    }
    private fun hasValue(attr: Int): Boolean {
        val raw = node.attrs[attr] ?: return false
        val v = resolveRaw(attr, raw)
        typed[attr] = v; lastAttr = attr; lastVal = v
        return v != ""
    }
    internal fun computeValue(attr: Int): String? {
        val raw = node.attrs[attr]
        if (raw == null) { typed[attr] = ""; lastAttr = attr; lastVal = ""; return null }
        val v = resolveRaw(attr, raw)
        typed[attr] = v
        lastAttr = attr; lastVal = v
        return v
    }
    fun str(attr: Int): String = value(attr) ?: ""
    fun int(attr: Int, def: Int): Int = value(attr)?.toIntOrNull() ?: def
    /** Integer attribute that may also be a dimension (layout_width/height, margins). */
    fun dimenInt(attr: Int, def: Int): Int {
        val s = value(attr) ?: return def
        val vt = node.attrTypes[attr] ?: 0
        if (vt == 0x10 || vt == 0x11) return s.toIntOrNull() ?: def
        val r = res ?: return s.toIntOrNull() ?: def
        return try { parseDim(s, r).toInt() } catch (e: Throwable) { s.toIntOrNull() ?: def }
    }
    fun bool(attr: Int, def: Boolean): Boolean = value(attr)?.let { it == "true" || it == "1" } ?: def
    fun float(attr: Int, def: Float): Float = value(attr)?.toFloatOrNull() ?: def
    fun dimen(attr: Int, def: Float): Float {
        val s = value(attr) ?: return def
        val vt = node.attrTypes[attr] ?: 0
        if (vt == 0x10 || vt == 0x11) return s.toIntOrNull()?.toFloat() ?: def
        if (vt == 0x04) return s.toFloatOrNull() ?: def
        val r = res ?: return def
        return try { r.nativeResolve(0).let { _ -> parseDim(s, r) } } catch (e: Throwable) { def }
    }
    private fun parseDim(s: String, r: Resources): Float {
        val m = r.getDisplayMetrics()
        val d = m.density
        val iv = s.toIntOrNull()
        if (iv != null) {
            // aapt complex dimension: mantissa<<8 | radix<<4 | unit
            val unit = iv and 0xf
            val radix = (iv shr 4) and 3
            val mant = (iv and -256).toFloat()
            val v = mant / (256.0f * (1 shl (8 * radix)))
            return when (unit) {
                0 -> v
                1 -> v * d
                2 -> v * m.scaledDensity
                3 -> v * m.xdpi / 72f
                4 -> v * m.xdpi
                5 -> v * m.xdpi / 25.4f
                else -> v
            }
        }
        return when {
            s.endsWith("dp") || s.endsWith("dip") -> s.dropLast(2).toFloatOrNull()?.times(d) ?: 0f
            s.endsWith("sp") -> s.dropLast(2).toFloatOrNull()?.times(m.scaledDensity) ?: 0f
            s.endsWith("px") -> s.dropLast(2).toFloatOrNull() ?: 0f
            s.endsWith("pt") -> s.dropLast(2).toFloatOrNull()?.times(m.xdpi / 72f) ?: 0f
            s.endsWith("mm") -> s.dropLast(2).toFloatOrNull()?.times(m.xdpi / 25.4f) ?: 0f
            s.endsWith("in") -> s.dropLast(2).toFloatOrNull()?.times(m.xdpi) ?: 0f
            else -> s.toFloatOrNull() ?: 0f
        }
    }
    fun color(attr: Int, def: Int): Int {
        val s = value(attr) ?: return def
        if (!s.startsWith("#")) return s.toIntOrNull() ?: s.toLongOrNull()?.toInt() ?: def
        return parseColorString(s) ?: def
    }
    fun parseColorString(s: String): Int? {
        if (!s.startsWith("#")) return null
        val h = s.substring(1)
        return try {
            when (h.length) {
                8 -> h.toLong(16).toInt()
                6 -> (0xFF000000.toInt()) or h.toInt(16)
                3 -> (0xFF000000.toInt()) or (h[0].toString().toInt(16) * 17 shl 16) or (h[1].toString().toInt(16) * 17 shl 8) or (h[2].toString().toInt(16) * 17)
                else -> null
            }
        } catch (e: Throwable) { null }
    }
    fun drawableId(attr: Int): Int {
        val s = value(attr) ?: return 0
        if (s.startsWith("@")) return s.substring(1).toIntOrNull() ?: 0
        return 0
    }
}

/** AttributeSet backed by a parsed layout node. */
open class AttributeSetImpl(val node: LayoutNode, private val contextRef: Context? = null) : AttributeSet {
    var ids: IntArray = IntArray(0)
    // Deterministic attribute ordering: named (android:*/app:*) attributes
    // first (sorted by name), then numeric resource-id attributes.
    internal var names: ArrayList<String>? = null
    internal var nameAt: ArrayList<String>? = null
    private fun ensureNames() {
        if (names != null) return
        val n = ArrayList<String>(node.named.size + node.attrs.size)
        val na = ArrayList<String>(node.named.size + node.attrs.size)
        for (k in node.named.keys) { na.add(k); n.add(k) }
        for (k in node.attrs.keys) { na.add(k.toString()); n.add("") }
        names = n; nameAt = na
    }
    private fun resolveAttrInt(v: String, vt: Int = 0): Int {
        if (v.isEmpty()) return 0
        // Typed values (dimension/float/boolean/color/int) must be converted
        // according to their raw Res_value type: e.g. aapt encodes 0dp as a
        // complex dimension (type 5) with data 0x1, which is NOT 1px.
        if (vt == 5) {
            val iv = v.toLongOrNull()?.toInt() ?: v.toIntOrNull() ?: 0
            val ctx = contextRef
            val r = try { ctx?.resources } catch (e: Throwable) { null }
            return try { Math.round(r?.resolveComplexDimension(iv) ?: 0f) } catch (e: Throwable) { 0 }
        }
        if (vt == 4) return java.lang.Float.floatToRawIntBits(v.toFloatOrNull() ?: 0f)
        if (vt == 0x12) return if (v == "true" || v == "1") 1 else 0
        if (v.startsWith("@")) {
            val n = v.substring(1)
            val id = n.toLongOrNull()?.toInt() ?: 0
            if (id == 0) return 0
            val ctx = contextRef
            val r = try { ctx?.resources } catch (e: Throwable) { null } ?: return id
            val tn = try { r.nativeGetTypeName(id) } catch (e: Throwable) { "" }
            if (tn == "id") return id
            val t = try { r.nativeResolveType(id) } catch (e: Throwable) { 0 }
            val d = try { r.nativeResolveData(id) } catch (e: Throwable) { 0 }
            if (t == 2) {
                val tv = try { ctx?.getTheme()?.resolveAttrValue(id) } catch (e: Throwable) { null }
                if (tv != null) {
                    if (tv.type == 5) return try { Math.round(r.resolveDimension(if (tv.resourceId != 0) tv.resourceId else tv.data, ctx?.getTheme())) } catch (e2: Throwable) { tv.data }
                    if (tv.type == 4) return java.lang.Float.floatToRawIntBits(java.lang.Float.intBitsToFloat(tv.data))
                    return tv.data
                }
                return 0
            }
            if (t == 5) return try { Math.round(r.resolveDimension(id, null)) } catch (e: Throwable) { d }
            if (t == 1) {
                // alias: follow one level
                if (d != 0 && d != id) return try { Math.round(r.resolveDimension(d, null)) } catch (e: Throwable) { d }
                return id
            }
            if (t in 0x1c..0x1f) return d
            return d
        }
        if (v.startsWith("?")) {
            val id = v.substring(1).toLongOrNull()?.toInt() ?: 0
            val ctx = contextRef ?: return 0
            val r = try { ctx.resources } catch (e: Throwable) { null }
            val tv = try { ctx.getTheme().resolveAttrValue(id) } catch (e: Throwable) { null }
            if (tv != null && r != null) {
                if (tv.type == 5) return try { Math.round(r.resolveDimension(if (tv.resourceId != 0) tv.resourceId else tv.data, ctx.getTheme())) } catch (e: Throwable) { tv.data }
                return tv.data
            }
            return 0
        }
        if (v.startsWith("#")) return parseHexColor(v)
        return v.toLongOrNull()?.toInt() ?: v.toDoubleOrNull()?.toInt() ?: 0
    }
    override fun getAttributeCount(): Int { ensureNames(); return nameAt!!.size }
    override fun getAttributeName(index: Int): String? { ensureNames(); val na = nameAt!!; return if (index in na.indices) na[index] else null }
    override fun getAttributeNamespace(index: Int): String? = "http://schemas.android.com/apk/res/android"
    override fun getAttributeNameResource(index: Int): Int {
        val n = getAttributeName(index) ?: return 0
        return n.toIntOrNull() ?: 0
    }
    override fun getAttributeIntValue(namespace: String?, attribute: String?, defaultValue: Int): Int {
        val a = attribute ?: return defaultValue
        val v = node.named[a] ?: return defaultValue
        return resolveAttrInt(v, node.namedTypes[a] ?: 0)
    }
    override fun getAttributeIntValue(index: Int, defaultValue: Int): Int {
        val v = getAttributeValue(index) ?: return defaultValue
        ensureNames(); val na = nameAt!!
        val vt = if (index < node.named.size) node.namedTypes[na[index]] ?: 0
                 else node.attrTypes[na[index].toIntOrNull() ?: 0] ?: 0
        return resolveAttrInt(v, vt)
    }
    override fun getAttributeBooleanValue(namespace: String?, attribute: String?, defaultValue: Boolean): Boolean {
        val a = attribute ?: return defaultValue
        val v = node.named[a] ?: return defaultValue
        return v == "true" || v == "1"
    }
    override fun getAttributeBooleanValue(index: Int, defaultValue: Boolean): Boolean {
        val v = getAttributeValue(index) ?: return defaultValue
        return v == "true" || v == "1"
    }
    override fun getAttributeFloatValue(namespace: String?, attribute: String?, defaultValue: Float): Float {
        val a = attribute ?: return defaultValue
        val v = node.named[a] ?: return defaultValue
        return v.toFloatOrNull() ?: defaultValue
    }
    override fun getAttributeFloatValue(index: Int, defaultValue: Float): Float {
        val v = getAttributeValue(index) ?: return defaultValue
        return v.toFloatOrNull() ?: defaultValue
    }
    override fun getAttributeValue(namespace: String?, attribute: String?): String? {
        val a = attribute ?: return null
        return node.named[a]
    }
    override fun getAttributeValue(index: Int): String? {
        ensureNames(); val na = nameAt!!
        if (index !in na.indices) return null
        if (index < node.named.size) {
            val k = na[index]
            return node.named[k]
        }
        val k = na[index].toIntOrNull() ?: return null
        return node.attrs[k]
    }
    override fun getAttributeListValue(namespace: String?, attribute: String?, options: Array<String>?, defaultValue: Int): Int = defaultValue
    override fun getAttributeListValue(index: Int, options: Array<String>?, defaultValue: Int): Int = defaultValue
    override fun getIdAttribute(): String? = node.named["id"]
    override fun getIdAttributeResourceValue(defaultValue: Int): Int {
        val v = node.named["id"] ?: return defaultValue
        return v.substring(1).toLongOrNull()?.toInt() ?: v.toLongOrNull()?.toInt() ?: defaultValue
    }
    override fun getStyleAttribute(): Int {
        val v = node.named["style"] ?: return 0
        if (v.startsWith("@")) return v.substring(1).toLongOrNull()?.toInt() ?: 0
        return v.toLongOrNull()?.toInt() ?: 0
    }
    override fun getClassAttribute(): String? = node.named["class"]
    override fun getPositionDescription(): String? = "<" + node.name + ">"
    fun getAttr(attrId: Int): android.util.AttrValue? {
        val cached = node.attrValueCache[attrId]
        if (cached != null) return if (cached === MISSING_ATTR) null else cached
        val v = node.attrs[attrId]
        if (v == null) { node.attrValueCache[attrId] = MISSING_ATTR; return null }
        val vt = node.attrTypes[attrId] ?: 0
        val a: android.util.AttrValue = if (vt != 0) android.util.AttrValue.ofTyped(v, vt)
            else if (v.startsWith("#")) { val x = android.util.AttrValue(); x.type = 0x1c; x.data = parseHexColor(v); x }
            else android.util.AttrValue.of(v)
        node.attrValueCache[attrId] = a
        return a
    }
    fun getAttrImpl(attrId: Int): android.util.AttrValue? {
        val cached = node.attrValueCache[attrId]
        if (cached != null) return if (cached === MISSING_ATTR) null else cached
        val v = node.attrs[attrId]
        if (v == null) { node.attrValueCache[attrId] = MISSING_ATTR; return null }
        val vt = node.attrTypes[attrId] ?: 0
        val a: android.util.AttrValue = if (vt != 0) android.util.AttrValue.ofTyped(v, vt)
            else if (v.startsWith("#")) { val x = android.util.AttrValue(); x.type = 0x1c; x.data = parseHexColor(v); x }
            else android.util.AttrValue.of(v)
        node.attrValueCache[attrId] = a
        return a
    }
    private fun parseHexColor(s: String): Int {
        val h = s.substring(1)
        return try {
            when (h.length) {
                8 -> h.toLong(16).toInt()
                6 -> (0xFF000000.toInt()) or h.toInt(16)
                else -> 0
            }
        } catch (e: Throwable) { 0 }
    }
}

/** Inflates layout XML resources (parsed by the host) into a View tree. */
open class LayoutInflater(val context: Context?) {
    constructor() : this(null)
    private var factory: Factory? = null
    private var factory2: Factory2? = null
    private var privateFactory: Factory2? = null
    fun setFactory(f: Factory?) { factory = f }
    fun setFactory2(f: Factory2?) { factory2 = f; factory = f }
    fun setPrivateFactory(f: Factory2?) { privateFactory = f }
    fun getFactory(): Factory? = factory
    fun getFactory2(): Factory2? = factory2
    fun getPrivateFactory(): Factory2? = privateFactory
    open fun onCreateView(name: String?, attrs: android.util.AttributeSet?): View? = null
    interface Factory { fun onCreateView(name: String, context: Context, attrs: android.util.AttributeSet?): View? }
    interface Factory2 : Factory { fun onCreateView(parent: View?, name: String, context: Context, attrs: android.util.AttributeSet?): View? }
    fun cloneInContext(newContext: Context?): LayoutInflater {
        val l = LayoutInflater(newContext)
        l.factory = factory; l.factory2 = factory2; l.privateFactory = privateFactory
        return l
    }

    open fun inflate(resource: Int, root: ViewGroup?): View? = inflate(resource, root, root != null)
    open fun inflate(resource: Int, root: ViewGroup?, attachToRoot: Boolean): View? {
        val raw = try { nativeInflate(resource) } catch (e: Throwable) { null } ?: return null
        val node = parseLayoutTree(raw) ?: return null
        val v = createViewFromNode(node, root)
        if (v != null && attachToRoot && root != null && v !== root) {
            if (v.getParent() != null) (v.getParent() as ViewGroup).removeView(v)
            root.addView(v)
        }
        return v
    }
    open fun inflate(parser: Any?, root: ViewGroup?, attachToRoot: Boolean): View? {
        val node = try { nativeParseLayout(parser) } catch (e: Throwable) { null } ?: return null
        val v = createViewFromNode(node, root)
        if (v != null && attachToRoot && root != null && v !== root) root.addView(v)
        return v
    }
    external fun nativeInflate(resId: Int): String?
    fun nativeParseLayout(parser: Any?): LayoutNode? {
        if (parser is String) return parseLayoutTree(parser)
        return null
    }

    /** Parse the host's line-based layout encoding into a LayoutNode tree. */
    fun parseLayoutTree(raw: String): LayoutNode? {
        val cached = layoutTreeCache[raw]
        if (cached != null) return cached
        val parsed = parseLayoutTreeUncached(raw) ?: return null
        if (layoutTreeCache.size < 512) layoutTreeCache[raw] = parsed
        return parsed
    }
    private fun parseLayoutTreeUncached(raw: String): LayoutNode? = nativeParseTree(raw)
    private fun nativeParseTree(raw: String): LayoutNode? = parseLayoutTreeKt(raw)
    private fun parseLayoutTreeKt(raw: String): LayoutNode? {
        val lines = raw.split('\n')
        val root = LayoutNode("", HashMap(), ArrayList())
        val stack = ArrayList<LayoutNode>()
        stack.add(root)
        for (line in lines) {
            if (line.isEmpty()) continue
            val parts = line.split('\u0001')
            if (parts.size < 2) continue
            val depth = parts[0].toIntOrNull() ?: 0
            val name = parts[1]
            val attrs = HashMap<Int, String>()
            val named = HashMap<String, String>()
            val attrTypes = HashMap<Int, Int>()
            val namedTypes = HashMap<String, Int>()
            if (parts.size >= 3 && parts[2].isNotEmpty()) {
                for (kv in parts[2].split('\u0002')) {
                    val eq = kv.indexOf('=')
                    if (eq <= 0) continue
                    val k = kv.substring(0, eq)
                    var v = kv.substring(eq + 1)
                    var vt = 0
                    // Host encoding appends "\u0004<vtype>" to every attribute value.
                    val sep = v.lastIndexOf('\u0004')
                    if (sep >= 0) {
                        vt = v.substring(sep + 1).toIntOrNull() ?: 0
                        v = v.substring(0, sep)
                    }
                    if (k.startsWith("@")) {
                        val n = k.substring(1)
                        named.put(n, v); namedTypes.put(n, vt)
                    } else {
                        val ki = k.toIntOrNull() ?: continue
                        attrs.put(ki, v); attrTypes.put(ki, vt)
                    }
                }
            }
            val node = LayoutNode(name, attrs, ArrayList(), named, attrTypes, namedTypes)
            while (stack.size > depth + 1) stack.removeAt(stack.size - 1)
            stack.get(stack.size - 1).children.add(node)
            stack.add(node)
        }
        return if (root.children.size > 0) root.children[0] else null
    }

    private fun createViewFromNode(node: LayoutNode, parent: ViewGroup?): View? {
        val name = node.name
        if (name == "merge") {
            // <merge>: inflate children directly into the parent. Return the
            // parent itself; if the parent is temporarily a placeholder we must
            // not add the parent as its own child.
            if (parent != null) {
                for (c in node.children) {
                    val cv = createViewFromNode(c, parent)
                    if (cv != null && cv !== parent) parent.addView(cv)
                }
            }
            return parent
        }
        if (name == "view" || name == "View" && node.named.containsKey("class")) {
            // <view class="..."/> / <View class="..."/>: inflate the named class.
            val clsName = node.named["class"]
            if (clsName != null && clsName.isNotEmpty()) {
                val clone = LayoutNode(clsName, node.attrs, node.children)
                clone.named.putAll(node.named); clone.named.remove("class")
                clone.attrTypes.putAll(node.attrTypes); clone.namedTypes.putAll(node.namedTypes)
                return createViewFromNode(clone, parent)
            }
        }
        if (name == "include") {
            // <include layout="@layout/..."/>: inflate the referenced layout in place.
            val lv = node.named["layout"] ?: return null
            val lid = if (lv.startsWith("@")) lv.substring(1).toIntOrNull() ?: 0 else lv.toIntOrNull() ?: 0
            if (lid == 0) return null
            val raw = try { nativeInflate(lid) } catch (e: Throwable) { null } ?: return null
            val sub = parseLayoutTree(raw) ?: return null
            val v = createViewFromNode(sub, parent)
            // <include android:id="..."> overrides the root view's id
            val idAttr = node.attrs[XmlAttrs.ID]
            if (v != null && v !== parent && idAttr != null) {
                val idv = idAttr.substring(1).toIntOrNull() ?: idAttr.toIntOrNull() ?: 0
                if (idv != 0) v.setId(idv)
            }
            return if (v === parent) null else v
        }
        if (name == "requestFocus" || name == "tag") return null
        val ctx = context
        val attrs = AttributeSetImpl(node, ctx)
        // Ask any installed Factory2/Factory first (AppCompat/Material install
        // one to substitute widgets, and FragmentActivity's fragment factory
        // creates FragmentContainerView/Fragment views with android:name).
        var factoryView: View? = null
        val f2 = factory2
        val f1 = factory
        val pf = privateFactory
        if (ctx != null) {
            try {
                factoryView = f2?.onCreateView(parent, name, ctx, attrs)
                if (factoryView == null && f1 != null) factoryView = f1.onCreateView(name, ctx, attrs)
                if (factoryView == null && pf != null) factoryView = pf.onCreateView(parent, name, ctx, attrs)
            } catch (e: Throwable) { factoryView = null }
        }
        val view: View = factoryView ?: try {
            createView(name, ctx, attrs, node)
        } catch (e: Throwable) {
            null
        } ?: return null
        // Every inflated view gets the inflater's Context (Android View holds
        // the construction Context; View.getContext() must not return null).
        if (view.context == null) view.context = ctx
        // common view attributes
        val ar = LayoutAttrResolver(ctx, node)
        val idRaw = ar.str(XmlAttrs.ID)
        val id = if (idRaw.startsWith("@")) idRaw.substring(1).toIntOrNull() ?: 0 else idRaw.toIntOrNull() ?: 0
        // A factory-created view may deliberately override the XML id (AppCompat's
        // subdecor factory relocates the original content view and gives the new
        // ContentFrameLayout android.R.id.content); do not overwrite a non-default
        // id it already assigned.
        if (id != 0 && (factoryView == null || view.getId() == -1)) view.setId(id)
        if (ar.has(XmlAttrs.VISIBILITY)) {
            val v = ar.str(XmlAttrs.VISIBILITY)
            // android:visibility enum: 0=visible, 1=invisible, 2=gone; compiled
            // integer constants are View.VISIBLE=0/INVISIBLE=4/GONE=8.
            view.setVisibility(when (v) {
                "gone", "8", "2" -> 8
                "invisible", "4", "1" -> 4
                else -> 0
            })
        }
        val hasBgAttr = ar.has(XmlAttrs.BACKGROUND) || node.attrs.containsKey(XmlAttrs.BACKGROUND) || node.named.containsKey("background")
        if (hasBgAttr) {
            val bg = ar.str(XmlAttrs.BACKGROUND)
            val c = ar.parseColorString(bg)
            if (c != null) {
                view.setBackgroundColor(c)
            } else {
                // @drawable/... or ?attr/... resolving to a drawable resource:
                // Android always installs a non-null Drawable background so
                // app code can call getBackground().mutate()/setColorFilter().
                // Prefer the raw reference id for @drawable/@color/@mipmap
                // attributes: theme.resolveRawString resolves string-typed
                // resource values to their data/string, which would lose the
                // resource id for a drawable XML whose entry is type STRING.
                val rawBg = node.attrs[XmlAttrs.BACKGROUND]
                val id = if (rawBg != null && rawBg.startsWith("@")) rawBg.substring(1).toIntOrNull() ?: 0
                    else if (bg.startsWith("@") || bg.startsWith("?")) bg.substring(1).toIntOrNull() ?: 0
                    else bg.toIntOrNull() ?: 0
                val r = try { ctx?.resources } catch (e: Throwable) { null }
                val d = if (id != 0 && r != null) try { r.getDrawable(id, try { ctx?.getTheme() } catch (e: Throwable) { null }) } catch (e: Throwable) { null } else null
                view.setBackground(d ?: android.graphics.drawable.RippleDrawable())
            }
        }
        // ImageView android:src (drawable or color reference) must be installed
        // on inflation: app code (Fossify Calendar onResume) reads
        // imageView.getDrawable() and dereferences it.
        if (view is android.widget.ImageView && ar.has(XmlAttrs.SRC)) {
            val src = ar.str(XmlAttrs.SRC)
            val rawSrc = node.attrs[XmlAttrs.SRC]
            val c = ar.parseColorString(src)
            if (c != null) {
                view.setImageDrawable(android.graphics.drawable.ColorDrawable(c))
            } else {
                val id = if (rawSrc != null && rawSrc.startsWith("@")) rawSrc.substring(1).toIntOrNull() ?: 0
                    else if (src.startsWith("@") || src.startsWith("?")) src.substring(1).toIntOrNull() ?: 0
                    else src.toIntOrNull() ?: 0
                val r = try { ctx?.resources } catch (e: Throwable) { null }
                val d = if (id != 0 && r != null) try { r.getDrawable(id, try { ctx?.getTheme() } catch (e: Throwable) { null }) } catch (e: Throwable) { null } else null
                view.setImageDrawable(d ?: android.graphics.drawable.ColorDrawable(0))
            }
        }
        if (ar.has(XmlAttrs.PADDING)) { val p = ar.dimen(XmlAttrs.PADDING, 0f).toInt(); view.setPadding(p, p, p, p) }
        if (ar.has(XmlAttrs.PADDING_LEFT)) view.setPadding(ar.dimen(XmlAttrs.PADDING_LEFT, 0f).toInt(), view.getPaddingTop(), view.getPaddingRight(), view.getPaddingBottom())
        if (ar.has(XmlAttrs.PADDING_TOP)) view.setPadding(view.getPaddingLeft(), ar.dimen(XmlAttrs.PADDING_TOP, 0f).toInt(), view.getPaddingRight(), view.getPaddingBottom())
        if (ar.has(XmlAttrs.PADDING_RIGHT)) view.setPadding(view.getPaddingLeft(), view.getPaddingTop(), ar.dimen(XmlAttrs.PADDING_RIGHT, 0f).toInt(), view.getPaddingBottom())
        if (ar.has(XmlAttrs.PADDING_BOTTOM)) view.setPadding(view.getPaddingLeft(), view.getPaddingTop(), view.getPaddingRight(), ar.dimen(XmlAttrs.PADDING_BOTTOM, 0f).toInt())
        if (ar.has(XmlAttrs.PADDING_START)) view.setPadding(ar.dimen(XmlAttrs.PADDING_START, 0f).toInt(), view.getPaddingTop(), view.getPaddingRight(), view.getPaddingBottom())
        if (ar.has(XmlAttrs.PADDING_END)) view.setPadding(view.getPaddingLeft(), view.getPaddingTop(), ar.dimen(XmlAttrs.PADDING_END, 0f).toInt(), view.getPaddingBottom())
        if (ar.has(XmlAttrs.CLICKABLE)) view.setClickable(ar.bool(XmlAttrs.CLICKABLE, false))
        if (ar.has(XmlAttrs.ENABLED)) view.setEnabled(ar.bool(XmlAttrs.ENABLED, true))
        if (ar.has(XmlAttrs.FOCUSABLE)) view.setFocusable(ar.bool(XmlAttrs.FOCUSABLE, false))
        if (ar.has(XmlAttrs.MIN_HEIGHT)) view.setMinimumHeight(ar.dimen(XmlAttrs.MIN_HEIGHT, 0f).toInt())
        if (ar.has(XmlAttrs.MIN_WIDTH)) view.setMinimumWidth(ar.dimen(XmlAttrs.MIN_WIDTH, 0f).toInt())
        if (ar.has(XmlAttrs.ALPHA)) view.setAlpha(ar.float(XmlAttrs.ALPHA, 1f))
        if (ar.has(XmlAttrs.TAG)) view.setTag(ar.str(XmlAttrs.TAG))
        if (ar.has(XmlAttrs.CONTENT_DESCRIPTION)) view.setContentDescription(ar.str(XmlAttrs.CONTENT_DESCRIPTION))
        // TextView attributes on custom TextView subclasses (e.g. app-defined
        // MyTextView inflated through its DEX constructor): the framework
        // TextView base does not read XML attrs in its constructor, so apply
        // the common android:text* attributes here.
        if (view is android.widget.TextView) {
            val tv = view
            if (ar.has(XmlAttrs.TEXT)) tv.setText(ar.str(XmlAttrs.TEXT))
            if (ar.has(XmlAttrs.TEXT_SIZE)) tv.setTextSize(ar.dimen(XmlAttrs.TEXT_SIZE, 14f))
            if (ar.has(XmlAttrs.TEXT_COLOR)) tv.setTextColor(ar.color(XmlAttrs.TEXT_COLOR, 0xFF000000.toInt()))
            if (ar.has(XmlAttrs.HINT)) tv.setHint(ar.str(XmlAttrs.HINT))
            if (ar.has(XmlAttrs.MAX_LINES)) tv.setMaxLines(ar.int(XmlAttrs.MAX_LINES, 1))
            if (ar.bool(XmlAttrs.SINGLE_LINE, false)) tv.setSingleLine(true)
            if (ar.has(XmlAttrs.LINES)) tv.setLines(ar.int(XmlAttrs.LINES, 1))
            if (ar.has(XmlAttrs.GRAVITY)) tv.setGravity(parseGravity(ar.str(XmlAttrs.GRAVITY)))
            if (ar.bool(XmlAttrs.CHECKED, false)) tv.setChecked(true)
            if (ar.has(XmlAttrs.TEXT_ON)) tv.setTextOn(ar.str(XmlAttrs.TEXT_ON))
            if (ar.has(XmlAttrs.TEXT_OFF)) tv.setTextOff(ar.str(XmlAttrs.TEXT_OFF))
            if (ar.bool(XmlAttrs.TEXT_IS_SELECTABLE, false)) tv.setTextIsSelectable(true)
            if (ar.has(XmlAttrs.INPUT_TYPE)) tv.setInputType(ar.int(XmlAttrs.INPUT_TYPE, 0))
        }
        // layout params: custom ViewGroups (e.g. CoordinatorLayout) create
        // their own subclass through generateLayoutParams(AttributeSet); framework
        // widgets use the standard layout-params mapping below.
        var lp: ViewGroup.LayoutParams? = null
        if (parent != null) {
            val pn = parent.javaClass.name
            val isFrameworkParent = pn.startsWith("android.widget.") || pn.startsWith("android.view.") || pn.startsWith("android.app.")
            if (!isFrameworkParent) {
                try {
                    val aset = AttributeSetImpl(node, ctx)
                    lp = parent.generateLayoutParams(aset)
                } catch (e: Throwable) { lp = null }
            }
        }
        if (lp == null) lp = generateLayoutParamsFor(parent, name, ar)
        if (lp != null) view.setLayoutParams(lp)
        // children
        if (view is ViewGroup) {
            for (c in node.children) {
                val cv = createViewFromNode(c, view)
                if (cv != null && cv !== view) view.addView(cv)
            }
        }
        // Android LayoutInflater calls onFinishInflate() once the view and its
        // subtree are complete (androidx/material widgets resolve child views here).
        try { view.onFinishInflate() } catch (e: Throwable) { }
        return view
    }

    private fun generateLayoutParamsFor(parent: ViewGroup?, name: String, ar: LayoutAttrResolver): ViewGroup.LayoutParams? {
        val w = ar.dimenInt(XmlAttrs.LAYOUT_WIDTH, XmlAttrs.WRAP_CONTENT)
        val h = ar.dimenInt(XmlAttrs.LAYOUT_HEIGHT, XmlAttrs.WRAP_CONTENT)
        val pname = parent?.javaClass?.name ?: ""
        // Match by runtime type (not just class-name text) so subclasses of
        // FrameLayout/LinearLayout/RelativeLayout (including DEX-defined ones)
        // get the right LayoutParams subclass.
        val isLinear = parent is android.widget.LinearLayout || pname.contains("LinearLayout")
        val isFrame = parent is android.view.FrameLayout || pname.contains("FrameLayout")
        val isRelative = parent is android.widget.RelativeLayout || pname.contains("RelativeLayout")
        if (isLinear) {
            val lp = LinearLayout.LayoutParams(w, h)
            lp.weight = ar.float(XmlAttrs.LAYOUT_WEIGHT, 0f)
            lp.gravity = parseGravity(ar.str(XmlAttrs.LAYOUT_GRAVITY))
            applyMargins(lp, ar)
            return lp
        }
        if (isFrame) {
            val lp = FrameLayout.LayoutParams(w, h)
            lp.gravity = parseGravity(ar.str(XmlAttrs.LAYOUT_GRAVITY))
            applyMargins(lp, ar)
            return lp
        }
        if (isRelative) {
            val lp = RelativeLayout.LayoutParams(w, h)
            applyRelative(lp, ar)
            applyMargins(lp, ar)
            return lp
        }
        val lp = ViewGroup.MarginLayoutParams(w, h)
        applyMargins(lp, ar)
        return lp
    }
    private fun applyMargins(lp: ViewGroup.MarginLayoutParams, ar: LayoutAttrResolver) {
        if (ar.has(XmlAttrs.LAYOUT_MARGIN)) {
            val m = ar.dimen(XmlAttrs.LAYOUT_MARGIN, 0f).toInt()
            lp.leftMargin = m; lp.topMargin = m; lp.rightMargin = m; lp.bottomMargin = m
        }
        if (ar.has(XmlAttrs.LAYOUT_MARGIN_LEFT)) lp.leftMargin = ar.dimen(XmlAttrs.LAYOUT_MARGIN_LEFT, 0f).toInt()
        if (ar.has(XmlAttrs.LAYOUT_MARGIN_TOP)) lp.topMargin = ar.dimen(XmlAttrs.LAYOUT_MARGIN_TOP, 0f).toInt()
        if (ar.has(XmlAttrs.LAYOUT_MARGIN_RIGHT)) lp.rightMargin = ar.dimen(XmlAttrs.LAYOUT_MARGIN_RIGHT, 0f).toInt()
        if (ar.has(XmlAttrs.LAYOUT_MARGIN_BOTTOM)) lp.bottomMargin = ar.dimen(XmlAttrs.LAYOUT_MARGIN_BOTTOM, 0f).toInt()
    }
    private fun applyRelative(lp: RelativeLayout.LayoutParams, ar: LayoutAttrResolver) {
        if (ar.bool(XmlAttrs.LAYOUT_ALIGN_PARENT_TOP, false)) lp.addRule(RelativeLayout.ALIGN_PARENT_TOP)
        if (ar.bool(XmlAttrs.LAYOUT_ALIGN_PARENT_BOTTOM, false)) lp.addRule(RelativeLayout.ALIGN_PARENT_BOTTOM)
        if (ar.bool(XmlAttrs.LAYOUT_ALIGN_PARENT_LEFT, false)) lp.addRule(RelativeLayout.ALIGN_PARENT_LEFT)
        if (ar.bool(XmlAttrs.LAYOUT_ALIGN_PARENT_RIGHT, false)) lp.addRule(RelativeLayout.ALIGN_PARENT_RIGHT)
        if (ar.bool(XmlAttrs.LAYOUT_CENTER_HORIZONTAL, false)) lp.addRule(RelativeLayout.CENTER_HORIZONTAL)
        if (ar.bool(XmlAttrs.LAYOUT_CENTER_VERTICAL, false)) lp.addRule(RelativeLayout.CENTER_VERTICAL)
        if (ar.bool(XmlAttrs.LAYOUT_CENTER_IN_PARENT, false)) lp.addRule(RelativeLayout.CENTER_IN_PARENT)
        if (ar.has(XmlAttrs.LAYOUT_BELOW)) lp.addRule(RelativeLayout.BELOW, ar.int(XmlAttrs.LAYOUT_BELOW, 0))
        if (ar.has(XmlAttrs.LAYOUT_ABOVE)) lp.addRule(RelativeLayout.ABOVE, ar.int(XmlAttrs.LAYOUT_ABOVE, 0))
        if (ar.has(XmlAttrs.LAYOUT_TO_LEFT_OF)) lp.addRule(RelativeLayout.LEFT_OF, ar.int(XmlAttrs.LAYOUT_TO_LEFT_OF, 0))
        if (ar.has(XmlAttrs.LAYOUT_TO_RIGHT_OF)) lp.addRule(RelativeLayout.RIGHT_OF, ar.int(XmlAttrs.LAYOUT_TO_RIGHT_OF, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_TOP)) lp.addRule(RelativeLayout.ALIGN_TOP, ar.int(XmlAttrs.LAYOUT_ALIGN_TOP, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_BOTTOM)) lp.addRule(RelativeLayout.ALIGN_BOTTOM, ar.int(XmlAttrs.LAYOUT_ALIGN_BOTTOM, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_LEFT)) lp.addRule(RelativeLayout.ALIGN_LEFT, ar.int(XmlAttrs.LAYOUT_ALIGN_LEFT, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_RIGHT)) lp.addRule(RelativeLayout.ALIGN_RIGHT, ar.int(XmlAttrs.LAYOUT_ALIGN_RIGHT, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_BASELINE)) lp.addRule(RelativeLayout.ALIGN_BASELINE, ar.int(XmlAttrs.LAYOUT_ALIGN_BASELINE, 0))
        if (ar.has(XmlAttrs.LAYOUT_TO_START_OF)) lp.addRule(RelativeLayout.START_OF, ar.int(XmlAttrs.LAYOUT_TO_START_OF, 0))
        if (ar.has(XmlAttrs.LAYOUT_TO_END_OF)) lp.addRule(RelativeLayout.END_OF, ar.int(XmlAttrs.LAYOUT_TO_END_OF, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_START)) lp.addRule(RelativeLayout.ALIGN_START, ar.int(XmlAttrs.LAYOUT_ALIGN_START, 0))
        if (ar.has(XmlAttrs.LAYOUT_ALIGN_END)) lp.addRule(RelativeLayout.ALIGN_END, ar.int(XmlAttrs.LAYOUT_ALIGN_END, 0))
    }
    private fun parseGravity(s: String): Int {
        if (s.isEmpty()) return -1
        var g = 0
        val t = s.toIntOrNull()
        if (t != null) return t
        for (p in s.split('|')) {
            when (p.trim()) {
                "center" -> g = g or (Gravity.CENTER_HORIZONTAL or Gravity.CENTER_VERTICAL)
                "center_horizontal" -> g = g or Gravity.CENTER_HORIZONTAL
                "center_vertical" -> g = g or Gravity.CENTER_VERTICAL
                "left", "start" -> g = g or Gravity.LEFT
                "right", "end" -> g = g or Gravity.RIGHT
                "top" -> g = g or Gravity.TOP
                "bottom" -> g = g or Gravity.BOTTOM
                "fill_horizontal" -> g = g or Gravity.FILL_HORIZONTAL
                "fill_vertical" -> g = g or Gravity.FILL_VERTICAL
                "fill" -> g = g or Gravity.FILL
            }
        }
        return if (g == 0) -1 else g
    }

    /** Try to instantiate a real DEX-defined View subclass (e.g. AppCompat widget). */
    private fun tryInstantiateView(name: String, context: Context?, attrs: AttributeSet?): View? {
        try {
            val cls = Class.forName(name)
            var ctor = try { cls.getConstructor(Context::class.java, AttributeSet::class.java) } catch (e: Throwable) { null }
            if (ctor == null) ctor = try { cls.getConstructor(Context::class.java) } catch (e: Throwable) { null }
            if (ctor != null) {
                val obj = if (ctor.getParameterTypes().size >= 2) ctor.newInstance(context, attrs) else ctor.newInstance(context)
                if (obj is View) return obj
            }
        } catch (e: Throwable) { }
        return null
    }
    private fun createView(name: String, context: Context?, attrs: AttributeSet?, node: LayoutNode): View? {
        // Apps cast inflated ImageViews to AppCompatImageView (AppCompat
        // normally substitutes its subclasses); instantiate the real DEX class
        // when available so the cast and AppCompat-specific APIs work.
        val appCompat = when (name) {
            "ImageView", "android.widget.ImageView" -> "androidx.appcompat.widget.AppCompatImageView"
            "ImageButton", "android.widget.ImageButton" -> "androidx.appcompat.widget.AppCompatImageButton"
            else -> ""
        }
        if (appCompat.isNotEmpty()) {
            val v = tryInstantiateView(appCompat, context, attrs)
            if (v != null) return v
        }
        // Fully-qualified names: try to load directly.
        if (name.contains('.')) {
            if (name.startsWith("android.widget.") || name.startsWith("android.view.") || name.startsWith("android.app.") ||
                name.startsWith("android.webkit.")) {
                return createFrameworkView(name, context, LayoutAttrResolver(context, node))
            }
            // Custom / app-DEX classes (including androidx.* / material defined in
            // the APK) are instantiated through their real (Context, AttributeSet)
            // or (Context) constructor first, so casts in app code succeed.
            try {
                val cls = Class.forName(name)
                var ctor = try { cls.getConstructor(Context::class.java, AttributeSet::class.java) } catch (e: Throwable) { null }
                if (ctor == null) ctor = try { cls.getConstructor(Context::class.java) } catch (e: Throwable) { null }
                if (ctor != null) {
                    val obj = if (ctor.getParameterTypes().size >= 2) ctor.newInstance(context, attrs) else ctor.newInstance(context)
                    if (obj is View) return obj
                }
            } catch (e: Throwable) { }
            if (name.startsWith("androidx.") || name.startsWith("com.google.android.") || name.startsWith("android.support.")) {
                return createFrameworkView(name, context, LayoutAttrResolver(context, node))
            }
            return null
        }
        // Shorthand names (TextView, LinearLayout, ...): android.widget then android.view,
        // then android.webkit (WebView).
        if (name == "WebView") return createFrameworkView("android.webkit.WebView", context, LayoutAttrResolver(context, node))
        val w = createFrameworkView("android.widget.$name", context, LayoutAttrResolver(context, node))
        if (w != null) return w
        val v = createFrameworkView("android.view.$name", context, LayoutAttrResolver(context, node))
        if (v != null) return v
        return createFrameworkView("android.webkit.$name", context, LayoutAttrResolver(context, node))
    }

    private fun createFrameworkView(name: String, context: Context?, ar: LayoutAttrResolver): View? {
        // Real widgets with attribute support
        if (name == "android.widget.TextView" || name == "android.widget.EditText" || name == "android.widget.Button" ||
            name == "android.widget.CheckBox" || name == "android.widget.Switch" || name == "android.widget.ToggleButton" ||
            name == "android.widget.RadioButton" || name == "android.widget.CheckedTextView" || name == "android.widget.CompoundButton") {
            val tv: TextView = when (name) {
                "android.widget.Button" -> android.widget.Button()
                "android.widget.EditText" -> android.widget.EditText()
                "android.widget.CheckBox" -> android.widget.CheckBox()
                "android.widget.Switch" -> android.widget.Switch()
                "android.widget.ToggleButton" -> android.widget.ToggleButton()
                "android.widget.RadioButton" -> android.widget.RadioButton()
                "android.widget.CheckedTextView" -> android.widget.CheckedTextView()
                "android.widget.CompoundButton" -> android.widget.CompoundButton()
                else -> TextView()
            }
            tv.context = context
            if (ar.has(XmlAttrs.TEXT)) tv.setText(ar.str(XmlAttrs.TEXT))
            if (ar.has(XmlAttrs.TEXT_SIZE)) tv.setTextSize(ar.dimen(XmlAttrs.TEXT_SIZE, 14f))
            if (ar.has(XmlAttrs.TEXT_COLOR)) tv.setTextColor(ar.color(XmlAttrs.TEXT_COLOR, 0xFF000000.toInt()))
            if (ar.has(XmlAttrs.HINT)) tv.setHint(ar.str(XmlAttrs.HINT))
            if (ar.has(XmlAttrs.MAX_LINES)) tv.setMaxLines(ar.int(XmlAttrs.MAX_LINES, 1))
            if (ar.bool(XmlAttrs.SINGLE_LINE, false)) tv.setSingleLine(true)
            if (ar.has(XmlAttrs.LINES)) tv.setLines(ar.int(XmlAttrs.LINES, 1))
            if (ar.has(XmlAttrs.GRAVITY)) tv.setGravity(parseGravity(ar.str(XmlAttrs.GRAVITY)))
            if (ar.bool(XmlAttrs.CHECKED, false)) tv.setChecked(true)
            if (ar.has(XmlAttrs.TEXT_ON)) tv.setTextOn(ar.str(XmlAttrs.TEXT_ON))
            if (ar.has(XmlAttrs.TEXT_OFF)) tv.setTextOff(ar.str(XmlAttrs.TEXT_OFF))
            if (ar.bool(XmlAttrs.TEXT_IS_SELECTABLE, false)) tv.setTextIsSelectable(true)
            if (ar.has(XmlAttrs.INPUT_TYPE)) tv.setInputType(ar.int(XmlAttrs.INPUT_TYPE, 0))
            return tv
        }
        if (name == "android.widget.ImageView" || name == "android.widget.ImageButton") {
            val iv: ImageView = if (name == "android.widget.ImageButton") android.widget.ImageButton() else ImageView()
            iv.context = context
            return iv
        }
        if (name == "android.widget.LinearLayout") {
            val ll = android.widget.LinearLayout(context)
            val o = ar.str(XmlAttrs.ORIENTATION)
            if (o == "horizontal" || o == "0") ll.setOrientation(LinearLayout.HORIZONTAL) else ll.setOrientation(LinearLayout.VERTICAL)
            if (ar.has(XmlAttrs.GRAVITY)) ll.setGravity(parseGravity(ar.str(XmlAttrs.GRAVITY)))
            if (ar.has(XmlAttrs.WEIGHT_SUM)) ll.setWeightSum(ar.float(XmlAttrs.WEIGHT_SUM, 0f))
            return ll
        }
        if (name == "android.widget.FrameLayout") {
            return android.widget.FrameLayout(context)
        }
        if (name == "android.widget.ScrollView") {
            val sv = ScrollView()
            sv.context = context
            return sv
        }
        if (name == "android.widget.HorizontalScrollView") {
            val sv = HorizontalScrollView()
            sv.context = context
            return sv
        }
        if (name == "android.widget.RelativeLayout") {
            return RelativeLayout(context)
        }
        if (name == "android.widget.ProgressBar") {
            val pb = ProgressBar()
            pb.context = context
            if (ar.has(XmlAttrs.PROGRESS)) pb.setProgress(ar.int(XmlAttrs.PROGRESS, 0))
            if (ar.has(XmlAttrs.MAX)) pb.setMax(ar.int(XmlAttrs.MAX, 100))
            if (ar.bool(XmlAttrs.INDETERMINATE, false)) pb.setIndeterminate(true)
            return pb
        }
        if (name == "android.widget.Space" || name == "android.view.Space") {
            return android.widget.Space(context)
        }
        if (name == "android.view.View" || name == "android.widget.View") {
            return View()
        }
        if (name == "android.widget.ListView") {
            val lv = ListView()
            lv.context = context
            return lv
        }
        if (name == "android.webkit.WebView") {
            val wv = android.webkit.WebView(context)
            wv.context = context
            return wv
        }
        // Any other framework widget/container: instantiate the real class
        // (SeekBar, GridView, Spinner, WebView, GridLayout, ...) so the object
        // has the right runtime type and app casts succeed; children then
        // inflate through the normal ViewGroup path.
        if (name.startsWith("android.widget.") || name.startsWith("android.view.") ||
            name.startsWith("android.webkit.")) {
            try {
                val cls = Class.forName(name)
                var obj: Any? = null
                val attrSet = AttributeSetImpl(ar.node, context)
                val ctors = listOf(
                    arrayOf<Class<*>>(Context::class.java, AttributeSet::class.java),
                    arrayOf<Class<*>>(Context::class.java),
                    emptyArray<Class<*>>()
                )
                for (sig in ctors) {
                    val ctor = try { cls.getConstructor(*sig) } catch (e: Throwable) { null } ?: continue
                    obj = try {
                        when (sig.size) {
                            2 -> ctor.newInstance(context, attrSet)
                            1 -> ctor.newInstance(context)
                            else -> ctor.newInstance()
                        }
                    } catch (e: Throwable) { null }
                    if (obj != null) break
                }
                if (obj is View) return obj
            } catch (e: Throwable) { }
            val v = GenericWidget(name)
            v.context = context
            return v
        }
        // androidx / material / appcompat widgets: map by class-name suffix to our
        // real widget implementations so casts (e.g. to TextView) succeed.
        if (name.startsWith("androidx.") || name.startsWith("com.google.android.material.") ||
            name.startsWith("com.google.android.") || name.startsWith("android.support.")) {
            val simple = name.substringAfterLast('.')
            // Toolbar subclasses (androidx.appcompat.widget.Toolbar,
            // com.google.android.material.appbar.MaterialToolbar) exist in the
            // APK DEX and app code casts the inflated view to them; instantiate
            // the real class when available (falling back to the mapped widget).
            if (simple.endsWith("Toolbar")) {
                try {
                    val cls = Class.forName(name)
                    val attrSet = AttributeSetImpl(ar.node, context)
                    val ctor = try { cls.getConstructor(Context::class.java, AttributeSet::class.java) } catch (e: Throwable) { null }
                        ?: try { cls.getConstructor(Context::class.java) } catch (e: Throwable) { null }
                    if (ctor != null) {
                        val obj = if (ctor.getParameterTypes().size >= 2) ctor.newInstance(context, attrSet) else ctor.newInstance(context)
                        if (obj is View) return obj
                    }
                } catch (e: Throwable) { }
            }
            val mapped = when {
                simple.endsWith("FloatingActionButton") -> "android.widget.ImageView"
                simple.endsWith("TextView") || simple.endsWith("Button") || simple.endsWith("EditText") ||
                    simple.endsWith("CheckBox") || simple.endsWith("Switch") || simple.endsWith("ToggleButton") ||
                    simple.endsWith("RadioButton") || simple.endsWith("Chip") || simple.endsWith("Tab") ||
                    simple.endsWith("AppCompatTextView") || simple.endsWith("MaterialButton") -> "android.widget.TextView"
                simple.endsWith("ImageView") || simple.endsWith("ImageButton") -> "android.widget.ImageView"
                simple.endsWith("LinearLayout") -> "android.widget.LinearLayout"
                simple.endsWith("FrameLayout") -> "android.widget.FrameLayout"
                simple.endsWith("RelativeLayout") -> "android.widget.RelativeLayout"
                simple.endsWith("ScrollView") -> "android.widget.ScrollView"
                simple.endsWith("HorizontalScrollView") -> "android.widget.HorizontalScrollView"
                simple.endsWith("ProgressBar") || simple.endsWith("SeekBar") || simple.endsWith("RatingBar") -> "android.widget.ProgressBar"
                simple.endsWith("ListView") -> "android.widget.ListView"
                simple.endsWith("Toolbar") || simple.endsWith("ActionBar") -> "android.widget.Toolbar"
                else -> ""
            }
            if (mapped.isNotEmpty()) return createFrameworkView(mapped, context, ar)
            val v = GenericWidget(name)
            v.context = context
            return v
        }
        return null
    }
    companion object {
        @JvmStatic fun from(context: Context?): LayoutInflater {
            val svc = try { context?.getSystemService(android.content.Context.LAYOUT_INFLATER_SERVICE) } catch (e: Throwable) { null }
            if (svc is LayoutInflater) return svc
            return LayoutInflater(context)
        }
    }
}

/** Generic widget for androidx/material types: a View with the common attrs. */
open class GenericWidget(val typeName: String) : ViewGroup() {
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }
}

/** Real MenuInflater: parses menu XML through the framework XmlResourceParser. */
open class MenuInflater(val context: Context?) {
    constructor() : this(null)
    open fun inflate(menuRes: Int, menu: android.view.Menu) {
        val res = context?.resources ?: return
        val parser = res.getLayout(menuRes)
        try {
            var event = parser.getEventType()
            if (event == org.xmlpull.v1.XmlPullParser.START_DOCUMENT) event = parser.next()
            var depth = 0
            while (event != org.xmlpull.v1.XmlPullParser.END_DOCUMENT) {
                if (event == org.xmlpull.v1.XmlPullParser.START_TAG && parser.getName() == "item") {
                    val title = parser.getAttributeValue(null, "title")
                    val idStr = parser.getAttributeValue(null, "id")
                    val mid = idStr?.let { if (it.startsWith("@")) it.substring(1).toIntOrNull() ?: 0 else it.toIntOrNull() ?: 0 } ?: 0
                    menu.add(title)
                }
                event = parser.next()
            }
        } finally { parser.close() }
    }
}
