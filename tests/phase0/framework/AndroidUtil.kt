package android.util

class SparseArray<E> {
    private val map = HashMap<Int, E>()
    constructor()
    constructor(initialCapacity: Int)
    fun put(key: Int, value: E) { map.put(key, value) }
    fun append(key: Int, value: E) { map.put(key, value) }
    fun get(key: Int): E? = map.get(key)
    fun get(key: Int, def: E): E = map.get(key) ?: def
    fun size(): Int = map.size
    fun remove(key: Int) { map.remove(key) }
    fun removeAt(index: Int) { val k = keyAt(index); if (k != 0 || map.containsKey(k)) map.remove(k) }
    fun clear() { map.clear() }
    fun keyAt(i: Int): Int = map.keys.toList().getOrNull(i) ?: 0
    fun valueAt(i: Int): E? = map.values.toList().getOrNull(i)
    fun valueAt(i: Int, def: E): E = map.values.toList().getOrNull(i) ?: def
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
        @JvmStatic fun applyDimension(unit: Int, value: Float, metrics: DisplayMetrics): Float = when (unit) {
            COMPLEX_UNIT_PX -> value
            COMPLEX_UNIT_DIP -> value * metrics.density
            COMPLEX_UNIT_SP -> value * metrics.scaledDensity
            COMPLEX_UNIT_PT -> value * metrics.xdpi / 72f
            COMPLEX_UNIT_IN -> value * metrics.xdpi
            COMPLEX_UNIT_MM -> value * metrics.xdpi / 25.4f
            else -> value
        }
    }
    /** Decode a complex dimension/fraction value (as encoded by aapt). */
    private fun complexToFloat(data: Int): Float {
        val mantissa = data and 0x00FFFFFF
        val radix = (data shr 4) and 0x3
        val unit = data and 0xf
        var value = mantissa.toFloat() / (1 shl (23 - 4 * radix))
        if ((data and 0x80000000.toInt()) != 0) value = -value
        return when (unit) {
            0 -> value
            1 -> value * 160f
            2 -> value * 160f
            3 -> value * 160f * 72f / 160f
            4 -> value * 160f * 72f
            5 -> value * 160f * 72f / 25.4f
            6 -> value * 160f * 72f / 2.54f
            else -> value
        }
    }
    fun getFloat(): Float = when (type) {
        TYPE_FLOAT -> java.lang.Float.intBitsToFloat(data)
        TYPE_DIMENSION, TYPE_FRACTION -> complexToFloat(data)
        TYPE_INT_DEC, TYPE_INT_HEX -> data.toFloat()
        else -> 0f
    }
    fun getFraction(): Float = if (type == TYPE_FRACTION) complexToFloat(data) / 100f else 0f
    fun getInt(): Int = when (type) {
        TYPE_INT_DEC, TYPE_INT_HEX -> data
        TYPE_INT_BOOLEAN -> if (data != 0) 1 else 0
        else -> 0
    }
    fun getDimension(metrics: DisplayMetrics): Float {
        if (type == TYPE_DIMENSION) {
            val unit = data and 0xf
            val value = complexToFloat(data) / when (unit) {
                0 -> 1f; 1, 2 -> 160f; 3 -> 72f; 4 -> 72f; 5 -> 72f / 25.4f; 6 -> 72f / 2.54f; else -> 1f
            }
            return applyDimension(unit, value, metrics)
        }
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
    @JvmStatic fun encodeToString(input: ByteArray, flags: Int): String = ""
    @JvmStatic fun decode(str: String, flags: Int): ByteArray = ByteArray(0)
    @JvmField val DEFAULT: Int = 0
    @JvmField val NO_WRAP: Int = 2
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
