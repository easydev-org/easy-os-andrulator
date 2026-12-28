package android.content

open class ContentValues {
    private val map: LinkedHashMap<String, Any?> = LinkedHashMap()

    constructor() { }
    constructor(size: Int) { }
    constructor(other: ContentValues) { map.putAll(other.map) }

    fun put(key: String, value: Int?) { map[key] = value }
    fun put(key: String, value: Long?) { map[key] = value }
    fun put(key: String, value: Double?) { map[key] = value }
    fun put(key: String, value: Float?) { map[key] = value }
    fun put(key: String, value: Boolean?) { map[key] = value }
    fun put(key: String, value: String?) { map[key] = value }
    fun put(key: String, value: ByteArray?) { map[key] = value }
    fun put(key: String, value: Short?) { map[key] = value }
    fun put(key: String, value: Byte?) { map[key] = value }
    fun putNull(key: String) { map[key] = null }
    fun get(key: String): Any? = map[key]
    fun containsKey(key: String): Boolean = map.containsKey(key)
    fun size(): Int = map.size
    fun keySet(): Set<String> = map.keys
    fun remove(key: String) { map.remove(key) }
    fun clear() { map.clear() }
    fun putAll(other: ContentValues) { map.putAll(other.map) }
    fun valueSet(): Set<Map.Entry<String, Any?>> = map.entries
    fun isEmpty(): Boolean = map.isEmpty()
    fun getAsString(key: String): String? = map[key]?.toString()
    fun getAsByte(key: String): Byte? = when (val v = map[key]) { is Byte -> v; is Number -> v.toByte(); is String -> v.toByteOrNull(); else -> null }
    fun getAsShort(key: String): Short? = when (val v = map[key]) { is Short -> v; is Number -> v.toShort(); is String -> v.toShortOrNull(); else -> null }
    fun getAsInteger(key: String): Int? = when (val v = map[key]) { is Int -> v; is Number -> v.toInt(); is String -> v.toIntOrNull(); else -> null }
    fun getAsLong(key: String): Long? = when (val v = map[key]) { is Long -> v; is Number -> v.toLong(); is String -> v.toLongOrNull(); else -> null }
    fun getAsFloat(key: String): Float? = when (val v = map[key]) { is Float -> v; is Number -> v.toFloat(); is String -> v.toFloatOrNull(); else -> null }
    fun getAsDouble(key: String): Double? = when (val v = map[key]) { is Double -> v; is Number -> v.toDouble(); is String -> v.toDoubleOrNull(); else -> null }
    fun getAsBoolean(key: String): Boolean? = when (val v = map[key]) { is Boolean -> v; is Number -> v.toInt() != 0; is String -> v.equals("true", ignoreCase = true); else -> null }
    fun getAsByteArray(key: String): ByteArray? = map[key] as? ByteArray
}
