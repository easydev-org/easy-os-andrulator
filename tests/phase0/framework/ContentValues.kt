package android.content

open class ContentValues {
    private val map: LinkedHashMap<String, Any?> = LinkedHashMap()

    constructor() { }
    constructor(size: Int) { }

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
}
