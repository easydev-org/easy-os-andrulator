package android.util

class SparseArray<E> {
    private val map = java.util.TreeMap<Int, E>()
    constructor()
    constructor(initialCapacity: Int)
    fun put(key: Int, value: E) { map.put(key, value) }
    fun append(key: Int, value: E) { map.put(key, value) }
    fun get(key: Int): E? = map.get(key)
    fun get(key: Int, def: E): E = if (map.containsKey(key)) map.get(key) as E else def
    fun size(): Int = map.size
    fun remove(key: Int) { map.remove(key) }
    fun removeAt(index: Int) { val k = keyAt(index); if (map.containsKey(k)) map.remove(k) }
    fun clear() { map.clear() }
    fun keyAt(i: Int): Int = if (i in 0 until map.size) map.keys.toList().get(i) else 0
    fun valueAt(i: Int): E? = if (i in 0 until map.size) map.values.toList().get(i) else null
    fun valueAt(i: Int, def: E): E = if (i in 0 until map.size) map.values.toList().get(i) else def
    fun indexOfKey(key: Int): Int = map.keys.toList().indexOf(key)
    fun indexOfValue(value: E): Int = map.values.toList().indexOf(value)
    fun contains(key: Int): Boolean = map.containsKey(key)
    fun clone(): SparseArray<E> { val c = SparseArray<E>(); c.map.putAll(map); return c }
}

class LongSparseArray<E> {
    private val map = HashMap<Long, E>()
    constructor()
    constructor(initialCapacity: Int)
    fun put(key: Long, value: E) { map.put(key, value) }
    fun get(key: Long): E? = map.get(key)
    fun size(): Int = map.size
    fun remove(key: Long) { map.remove(key) }
    fun clear() { map.clear() }
}

class SparseBooleanArray {
    private val map = HashMap<Int, Boolean>()
    constructor()
    constructor(initialCapacity: Int)
    fun put(key: Int, value: Boolean) { map.put(key, value) }
    fun get(key: Int): Boolean = map.get(key) ?: false
    fun get(key: Int, def: Boolean): Boolean = map.get(key) ?: def
    fun size(): Int = map.size
    fun clear() { map.clear() }
}

class SparseIntArray {
    private val map = LinkedHashMap<Int, Int>()
    private var sorted: Boolean = true
    constructor()
    constructor(initialCapacity: Int)
    private fun keysSorted() { if (!sorted) { val arr = ArrayList(map.keys); arr.sort(); val old = LinkedHashMap(map); map.clear(); for (k in arr) map.put(k, old.get(k) ?: 0); sorted = true } }
    fun put(key: Int, value: Int) { map.put(key, value); sorted = false }
    fun append(key: Int, value: Int) { map.put(key, value); sorted = false }
    fun get(key: Int): Int = map.get(key) ?: 0
    fun get(key: Int, def: Int): Int = map.get(key) ?: def
    fun size(): Int = map.size
    fun keyAt(i: Int): Int { keysSorted(); return map.keys.toList().getOrNull(i) ?: 0 }
    fun valueAt(i: Int): Int { keysSorted(); return map.values.toList().getOrNull(i) ?: 0 }
    fun indexOfKey(key: Int): Int { keysSorted(); return map.keys.toList().indexOf(key) }
    fun indexOfValue(v: Int): Int { keysSorted(); return map.values.toList().indexOf(v) }
    fun removeAt(i: Int) { keysSorted(); val k = keyAt(i); if (map.containsKey(k)) map.remove(k) }
    fun delete(key: Int) { map.remove(key) }
    fun clear() { map.clear() }
    fun clone(): SparseIntArray { val c = SparseIntArray(); keysSorted(); for ((k, v) in map) c.map.put(k, v); return c }
}

object DisplayInfo {
    external fun nativeWidth(): Int
    external fun nativeHeight(): Int
    external fun nativeDensityDpi(): Int
    fun width(): Int { val w = nativeWidth(); return if (w > 0) w else 180 }
    fun height(): Int { val h = nativeHeight(); return if (h > 0) h else 320 }
    fun densityDpi(): Int { val d = nativeDensityDpi(); return if (d > 0) d else 160 }
    fun density(): Float = densityDpi() / 160.0f
}

class DisplayMetrics {
    @JvmField var density: Float = 1.0f
    @JvmField var densityDpi: Int = 160
    @JvmField var widthPixels: Int = 180
    @JvmField var heightPixels: Int = 320
    @JvmField var scaledDensity: Float = 1.0f
    @JvmField var xdpi: Float = 160f
    @JvmField var ydpi: Float = 160f
}

class TypedValue {
    @JvmField var type: Int = 0
    @JvmField var data: Int = 0
    @JvmField var assetCookie: Int = 0
    @JvmField var resourceId: Int = 0
    @JvmField var string: CharSequence? = null
    companion object {
        @JvmField val TYPE_NULL: Int = 0
        @JvmField val TYPE_REFERENCE: Int = 1
        @JvmField val TYPE_ATTRIBUTE: Int = 2
        @JvmField val TYPE_STRING: Int = 3
        @JvmField val TYPE_FLOAT: Int = 4
        @JvmField val TYPE_DIMENSION: Int = 5
        @JvmField val TYPE_FRACTION: Int = 6
        @JvmField val TYPE_INT_DEC: Int = 16
        @JvmField val TYPE_INT_HEX: Int = 17
        @JvmField val TYPE_INT_BOOLEAN: Int = 18
        @JvmField val COMPLEX_UNIT_PX: Int = 0
        @JvmField val COMPLEX_UNIT_DIP: Int = 1
        @JvmField val COMPLEX_UNIT_SP: Int = 2
        @JvmField val COMPLEX_UNIT_PT: Int = 3
        @JvmField val COMPLEX_UNIT_IN: Int = 4
        @JvmField val COMPLEX_UNIT_MM: Int = 5
        @JvmField val COMPLEX_UNIT_FRACTION: Int = 0
        @JvmField val COMPLEX_UNIT_FRACTION_PARENT: Int = 1
        @JvmField val COMPLEX_UNIT_MASK: Int = 0xf
        @JvmField val COMPLEX_MANTISSA_MASK: Int = 0x00ffffff
        @JvmField val COMPLEX_MANTISSA_SHIFT: Int = 8
        @JvmField val COMPLEX_RADIX_MASK: Int = 0x3
        @JvmField val COMPLEX_RADIX_SHIFT: Int = 4
        @JvmField val COMPLEX_RADIX_23p0: Int = 0
        @JvmField val COMPLEX_RADIX_16p7: Int = 1
        @JvmField val COMPLEX_RADIX_8p15: Int = 2
        @JvmField val COMPLEX_RADIX_0p23: Int = 3
        @JvmStatic fun applyDimension(unit: Int, value: Float, metrics: DisplayMetrics): Float = when (unit) {
            COMPLEX_UNIT_PX -> value
            COMPLEX_UNIT_DIP -> value * metrics.density
            COMPLEX_UNIT_SP -> value * metrics.scaledDensity
            COMPLEX_UNIT_PT -> value * metrics.xdpi * (1.0f / 72)
            COMPLEX_UNIT_IN -> value * metrics.xdpi
            COMPLEX_UNIT_MM -> value * metrics.xdpi * (1.0f / 25.4f)
            else -> value
        }
        /** Android TypedValue.complexToFloat: decode mantissa/radix (no unit scaling). */
        @JvmStatic fun complexToFloat(complex: Int): Float {
            val mantissa = (complex and (0x00FFFFFF shl 8))
            val radix = (complex shr 4) and 0x3
            val mult = when (radix) {
                0 -> 1.0f / (1 shl 23)
                1 -> 1.0f / (1 shl 16)
                2 -> 1.0f / (1 shl 8)
                else -> 1.0f
            }
            return mantissa.toFloat() * mult
        }
        @JvmStatic fun complexToDimension(data: Int, metrics: DisplayMetrics): Float = applyDimension(data and 0xf, complexToFloat(data), metrics)
        @JvmStatic fun complexToDimensionPixelSize(data: Int, metrics: DisplayMetrics): Int {
            val f = complexToDimension(data, metrics)
            val res = if (f >= 0) (f + 0.5f).toInt() else (f - 0.5f).toInt()
            return if (res != 0 || (data and 0xf) == COMPLEX_UNIT_PX || data == 0) res else if (f == 0f) 0 else if (f > 0f) 1 else -1
        }
        @JvmStatic fun complexToFraction(data: Int, base: Float, pbase: Float): Float = when (data and 0xf) {
            COMPLEX_UNIT_FRACTION -> complexToFloat(data) * base
            COMPLEX_UNIT_FRACTION_PARENT -> complexToFloat(data) * pbase
            else -> complexToFloat(data)
        }
    }
    private fun complexDecode(data: Int): Float = TypedValue.complexToFloat(data)
    fun getFloat(): Float = when (type) {
        TYPE_FLOAT -> java.lang.Float.intBitsToFloat(data)
        TYPE_DIMENSION, TYPE_FRACTION -> complexDecode(data)
        TYPE_INT_DEC, TYPE_INT_HEX -> data.toFloat()
        else -> 0f
    }
    fun getFraction(): Float = if (type == TYPE_FRACTION) complexDecode(data) / 100f else 0f
    fun getFraction(base: Float, pbase: Float): Float = if (type == TYPE_FRACTION) TypedValue.complexToFraction(data, base, pbase) else 0f
    fun getInt(): Int = when (type) {
        TYPE_INT_DEC, TYPE_INT_HEX -> data
        TYPE_INT_BOOLEAN -> if (data != 0) 1 else 0
        else -> 0
    }
    fun getDimension(metrics: DisplayMetrics): Float {
        if (type == TYPE_DIMENSION) return TypedValue.applyDimension(data and 0xf, complexDecode(data), metrics)
        return getFloat()
    }
    fun coerceToString(): CharSequence? = when (type) {
        TYPE_NULL -> null
        TYPE_STRING -> string
        TYPE_FLOAT -> java.lang.Float.toString(java.lang.Float.intBitsToFloat(data))
        TYPE_DIMENSION, TYPE_FRACTION -> getFloat().toString()
        TYPE_INT_DEC, TYPE_INT_HEX -> data.toString()
        TYPE_INT_BOOLEAN -> if (data != 0) "true" else "false"
        else -> string ?: data.toString()
    }
}

class Size(val width: Int, val height: Int)
class SizeF(val width: Float, val height: Float)
interface AttributeSet {
    fun getAttributeCount(): Int = 0
    fun getAttributeName(index: Int): String? = null
    fun getAttributeNamespace(index: Int): String? = null
    fun getAttributeNameResource(index: Int): Int = 0
    fun getAttributeIntValue(namespace: String?, attribute: String?, defaultValue: Int): Int = defaultValue
    fun getAttributeIntValue(index: Int, defaultValue: Int): Int = defaultValue
    fun getAttributeBooleanValue(namespace: String?, attribute: String?, defaultValue: Boolean): Boolean = defaultValue
    fun getAttributeBooleanValue(index: Int, defaultValue: Boolean): Boolean = defaultValue
    fun getAttributeFloatValue(namespace: String?, attribute: String?, defaultValue: Float): Float = defaultValue
    fun getAttributeFloatValue(index: Int, defaultValue: Float): Float = defaultValue
    fun getAttributeValue(namespace: String?, attribute: String?): String? = null
    fun getAttributeValue(index: Int): String? = null
    fun getAttributeListValue(namespace: String?, attribute: String?, options: Array<String>?, defaultValue: Int): Int = defaultValue
    fun getAttributeListValue(index: Int, options: Array<String>?, defaultValue: Int): Int = defaultValue
    fun getIdAttribute(): String? = null
    fun getIdAttributeResourceValue(defaultValue: Int): Int = defaultValue
    fun getStyleAttribute(): Int = 0
    fun getClassAttribute(): String? = null
    fun getPositionDescription(): String? = null
}

object Base64 {
    private const val ALPHA = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    private const val ALPHA_URL = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
    @JvmField val DEFAULT: Int = 0
    @JvmField val NO_PADDING: Int = 1
    @JvmField val NO_WRAP: Int = 2
    @JvmField val CRLF: Int = 4
    @JvmField val URL_SAFE: Int = 8
    @JvmField val NO_CLOSE: Int = 16
    @JvmStatic fun encodeToString(input: ByteArray, flags: Int): String {
        val table = if ((flags and URL_SAFE) != 0) ALPHA_URL else ALPHA
        val sb = StringBuilder()
        var i = 0
        while (i < input.size) {
            val b0 = input[i].toInt() and 0xff
            val b1 = if (i + 1 < input.size) input[i + 1].toInt() and 0xff else 0
            val b2 = if (i + 2 < input.size) input[i + 2].toInt() and 0xff else 0
            sb.append(table[b0 shr 2])
            sb.append(table[((b0 and 3) shl 4) or (b1 shr 4)])
            if (i + 1 < input.size) sb.append(table[((b1 and 0xf) shl 2) or (b2 shr 6)]) else if ((flags and NO_PADDING) == 0) sb.append('=')
            if (i + 2 < input.size) sb.append(table[b2 and 0x3f]) else if ((flags and NO_PADDING) == 0) sb.append('=')
            if ((flags and NO_WRAP) == 0 && ((i + 3) % 57 == 0 || i + 3 >= input.size)) sb.append('\n')
            i += 3
        }
        return sb.toString()
    }
    @JvmStatic fun decode(str: String, flags: Int): ByteArray {
        val bad = if ((flags and URL_SAFE) != 0) listOf('\n', '\r', ' ', '\t') else listOf('\n', '\r', ' ', '\t')
        val clean = StringBuilder()
        for (c in str) if (c !in bad) clean.append(c)
        fun valOf(c: Char): Int {
            if (c in 'A'..'Z') return c - 'A'
            if (c in 'a'..'z') return c - 'a' + 26
            if (c in '0'..'9') return c - '0' + 52
            if (c == '+' || c == '-') return 62
            if (c == '/' || c == '_') return 63
            return -1
        }
        val out = java.io.ByteArrayOutputStream()
        var i = 0
        val s = clean.toString()
        while (i + 1 < s.length) {
            val c0 = valOf(s[i]); val c1 = valOf(s[i + 1])
            if (c0 < 0 || c1 < 0) break
            val c2 = if (i + 2 < s.length) valOf(s[i + 2]) else -1
            val c3 = if (i + 3 < s.length) valOf(s[i + 3]) else -1
            out.write((c0 shl 2) or (c1 shr 4))
            if (c2 >= 0) {
                out.write(((c1 and 0xf) shl 4) or (c2 shr 2))
                if (c3 >= 0) out.write(((c2 and 3) shl 6) or c3)
            }
            i += 4
        }
        return out.toByteArray()
    }
}

object Xml {
    @JvmStatic fun newPullParser(): org.xmlpull.v1.XmlPullParser = android.content.res.XmlResourceParserImpl()
    @JvmStatic fun newStringReader(content: String): Any = Any()
    @JvmStatic fun asAttributeSet(parser: org.xmlpull.v1.XmlPullParser): AttributeSet = parser as? AttributeSet ?: object : AttributeSet {}
}

class AttrValue {
    @JvmField var type: Int = 0
    @JvmField var data: Int = 0
    @JvmField var string: String? = null
    companion object {
        @JvmStatic fun of(v: String): AttrValue {
            val a = AttrValue()
            if (v.startsWith("@")) { a.type = 1; a.data = v.substring(1).toIntOrNull() ?: 0 }
            else if (v.startsWith("?")) { a.type = 2; a.data = v.substring(1).toIntOrNull() ?: 0 }
            else if (v == "true" || v == "false") { a.type = 0x12; a.data = if (v == "true") 1 else 0 }
            else { a.type = 3; a.string = v }
            return a
        }
        /** Build an AttrValue preserving the raw Res_value type from the XML. */
        @JvmStatic fun ofTyped(v: String, vt: Int): AttrValue {
            val a = AttrValue()
            when (vt) {
                0x03 -> { a.type = 3; a.string = v }
                0x01 -> { a.type = 1; a.data = v.substring(1).toIntOrNull() ?: v.toIntOrNull() ?: 0 }
                0x02 -> { a.type = 2; a.data = v.substring(1).toIntOrNull() ?: v.toIntOrNull() ?: 0 }
                0x04 -> { a.type = 4; a.data = java.lang.Float.floatToRawIntBits(v.toFloatOrNull() ?: 0f) }
                0x05, 0x06 -> { a.type = vt; a.data = v.toLongOrNull()?.toInt() ?: v.toDoubleOrNull()?.toInt() ?: 0 }
                0x12 -> { a.type = 0x12; a.data = if (v == "true" || v == "1") 1 else 0 }
                0x1c, 0x1d, 0x1e, 0x1f -> { a.type = vt; a.data = v.toLongOrNull()?.toInt() ?: 0 }
                0x10, 0x11 -> { a.type = vt; a.data = v.toLongOrNull()?.toInt() ?: 0 }
                else -> return of(v)
            }
            return a
        }
    }
}

class LruCache<K, V>(private val maxSize: Int) {
    private val map = LinkedHashMap<K, V>()
    private var createCountValue: Int = 0
    private var evictionCountValue: Int = 0
    private var hitCountValue: Int = 0
    private var missCountValue: Int = 0
    private var putCountValue: Int = 0
    protected open fun create(key: K): V? = null
    protected open fun sizeOf(key: K, value: V): Int = 1
    protected open fun entryRemoved(evicted: Boolean, key: K, oldValue: V, newValue: V?) { }
    fun put(key: K, value: V): V? {
        putCountValue++
        val old = map.put(key, value)
        if (old != null) entryRemoved(false, key, old, value)
        trimToSize(maxSize)
        return old
    }
    fun get(key: K): V? {
        val v = map.get(key)
        if (v != null) { hitCountValue++; return v }
        missCountValue++
        val created = create(key)
        if (created != null) { createCountValue++; map.put(key, created); trimToSize(maxSize) }
        return created
    }
    fun remove(key: K): V? {
        val old = map.remove(key)
        if (old != null) entryRemoved(false, key, old, null)
        return old
    }
    fun evictAll() {
        val n = map.size
        map.clear()
        if (n > 0) { evictionCountValue += n; }
    }
    fun size(): Int = map.size
    fun maxSize(): Int = maxSize
    fun snapshot(): MutableMap<K, V> = LinkedHashMap(map)
    fun createCount(): Int = createCountValue
    fun hitCount(): Int = hitCountValue
    fun missCount(): Int = missCountValue
    fun putCount(): Int = putCountValue
    fun evictionCount(): Int = evictionCountValue
    private fun trimToSize(max: Int) {
        while (map.size > max) {
            val it = map.keys.iterator()
            if (it.hasNext()) {
                val k = it.next(); val v = map[k]
                it.remove()
                if (v != null) { evictionCountValue++; entryRemoved(true, k, v, null) }
            } else break
        }
    }
}

object Patterns {
    private const val GOOD_IRI_CHAR = "a-zA-Z0-9\\u00a0-\\uffff"
    private const val TOP_LEVEL_DOMAIN_STR = "(?:aero|arpa|asia|a[a-z]{2,}|biz|cat|com|coop|edu|gov|info|int|jobs|mil|mobi|museum|name|net|org|pro|tel|travel|xxx)"
    @JvmField val TOP_LEVEL_DOMAIN_STR_FOR_WEB_URL = "(?:$TOP_LEVEL_DOMAIN_STR|(?:xn--[a-z0-9-]+))"
    @JvmField val TOP_LEVEL_DOMAIN: java.util.regex.Pattern = java.util.regex.Pattern.compile("($TOP_LEVEL_DOMAIN_STR)")
    @JvmField val DOMAIN_NAME: java.util.regex.Pattern = java.util.regex.Pattern.compile("([$GOOD_IRI_CHAR][$GOOD_IRI_CHAR\\-]{0,61}[$GOOD_IRI_CHAR])+(\\.([$GOOD_IRI_CHAR][$GOOD_IRI_CHAR\\-]{0,61}[$GOOD_IRI_CHAR])+)*\\.?$TOP_LEVEL_DOMAIN_STR")
    @JvmField val IP_ADDRESS: java.util.regex.Pattern = java.util.regex.Pattern.compile("((25[0-5]|2[0-4][0-9]|[0-1][0-9]{2}|[1-9][0-9]|[1-9])\\.(25[0-5]|2[0-4][0-9]|[0-1][0-9]{2}|[1-9][0-9]|[1-9]|0)\\.(25[0-5]|2[0-4][0-9]|[0-1][0-9]{2}|[1-9][0-9]|[1-9]|0)\\.(25[0-5]|2[0-4][0-9]|[0-1][0-9]{2}|[1-9][0-9]|[0-9]))")
    @JvmField val WEB_URL: java.util.regex.Pattern = java.util.regex.Pattern.compile("^((?:https?://)?)([\\w\\-]+(?:\\.[\\w\\-]+)+)(?::\\d+)?(?:[/?#][^\\s]*)?$")
    @JvmField val EMAIL_ADDRESS: java.util.regex.Pattern = java.util.regex.Pattern.compile("[a-zA-Z0-9+._\\-]+@[a-zA-Z0-9.\\-]+\\.[a-zA-Z]{2,}")
    @JvmField val PHONE: java.util.regex.Pattern = java.util.regex.Pattern.compile("\\+?[0-9().\\-\\s]{3,}")
    @JvmField val GOOD_IRI_CHAR_FIELD: String = GOOD_IRI_CHAR
}

class ArrayMap<K, V> {
    private val map = LinkedHashMap<K, V>()
    constructor()
    constructor(capacity: Int)
    constructor(map2: ArrayMap<out K, out V>) { map.putAll(map2.map) }
    fun size(): Int = map.size
    fun containsKey(key: K): Boolean = map.containsKey(key)
    fun containsValue(value: V): Boolean = map.containsValue(value)
    fun get(key: K): V? = map.get(key)
    fun put(key: K, value: V): V? = map.put(key, value)
    fun remove(key: K): V? = map.remove(key)
    fun clear() = map.clear()
    fun entrySet(): MutableSet<MutableMap.MutableEntry<K, V>> = map.entries
    fun keySet(): MutableSet<K> = map.keys
    fun values(): MutableCollection<V> = map.values
    fun putAll(from: Map<out K, V>) { map.putAll(from) }
    fun isEmpty(): Boolean = map.isEmpty()
    override fun toString(): String = map.toString()
    override fun hashCode(): Int = map.hashCode()
    override fun equals(other: Any?): Boolean = other is Map<*, *> && map == other
    fun keyAt(index: Int): K = map.keys.toList().get(index)
    fun valueAt(index: Int): V = map.values.toList().get(index)
    fun setValueAt(index: Int, value: V): V {
        val k = keyAt(index); val old = map.get(k) as V; map.put(k, value); return old
    }
    fun indexOfKey(key: K): Int = map.keys.toList().indexOf(key)
    fun indexOfValue(value: V): Int = map.values.toList().indexOf(value)
    fun removeAt(index: Int): V { val k = keyAt(index); return map.remove(k) as V }
}
