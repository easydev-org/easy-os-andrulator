package android.os

import java.util.LinkedHashMap

open class Bundle : Parcelable {
    override fun describeContents(): Int = 0
    override fun writeToParcel(dest: Parcel, flags: Int) {
        dest.writeInt(map.size)
        for (k in map.keys) {
            dest.writeString(k)
            dest.writeValue(map[k])
        }
    }
    /** Serialize this Bundle into a flat byte array (used by Parcel type 16). */
    fun toByteArray(): ByteArray {
        val p = Parcel()
        writeToParcel(p, 0)
        val out = ByteArray(p.dataSize())
        p.setDataPosition(0)
        for (i in 0 until out.size) out[i] = p.readByte()
        return out
    }
    private val map: LinkedHashMap<String, Any?> = LinkedHashMap()
    private var classLoader: ClassLoader? = null

    constructor()
    constructor(capacity: Int) { }
    constructor(other: Bundle?) { if (other != null) map.putAll(other.map) }
    fun getClassLoader(): ClassLoader? = classLoader
    fun setClassLoader(cl: ClassLoader?) { classLoader = cl }
    fun putBoolean(key: String, value: Boolean) { map.put(key, value) }
    fun putByte(key: String, value: Byte) { map.put(key, value) }
    fun putChar(key: String, value: Char) { map.put(key, value) }
    fun putShort(key: String, value: Short) { map.put(key, value) }
    fun putInt(key: String, value: Int) { map.put(key, value) }
    fun putLong(key: String, value: Long) { map.put(key, value) }
    fun putFloat(key: String, value: Float) { map.put(key, value) }
    fun putDouble(key: String, value: Double) { map.put(key, value) }
    fun putString(key: String, value: String?) { map.put(key, value) }
    fun putCharSequence(key: String, value: CharSequence?) { map.put(key, value) }
    fun putParcelable(key: String, value: Any?) { map.put(key, value) }
    fun putSerializable(key: String, value: Any?) { map.put(key, value) }
    fun putBooleanArray(key: String, value: BooleanArray?) { map.put(key, value) }
    fun putParcelableArray(key: String, value: Array<Any?>?) { map.put(key, value) }
    fun putIntegerArrayList(key: String, value: ArrayList<Int>?) { map.put(key, value) }
    fun getIntegerArrayList(key: String): ArrayList<Int>? = map[key] as? ArrayList<Int>
    fun putStringArrayList(key: String, value: ArrayList<String>?) { map.put(key, value) }
    fun getStringArrayList(key: String): ArrayList<String>? = map[key] as? ArrayList<String>
    fun putSerializable2(key: String, value: Any?) { map.put(key, value) }
    fun putLongArray(key: String, value: LongArray?) { map.put(key, value) }
    fun putFloatArray(key: String, value: FloatArray?) { map.put(key, value) }
    fun putDoubleArray(key: String, value: DoubleArray?) { map.put(key, value) }
    fun putCharArray(key: String, value: CharArray?) { map.put(key, value) }
    fun putShortArray(key: String, value: ShortArray?) { map.put(key, value) }
    fun putSparseParcelableArray(key: String, value: Any?) { map.put(key, value) }
    fun putParcelableArrayList(key: String, value: ArrayList<Any?>?) { map.put(key, value) }
    fun putIntArray(key: String, value: IntArray?) { map.put(key, value) }
    fun putStringArray(key: String, value: Array<String>?) { map.put(key, value) }
    fun putByteArray(key: String, value: ByteArray?) { map.put(key, value) }
    fun putBundle(key: String, value: Bundle?) { map.put(key, value) }
    fun putAll(b: Bundle) { map.putAll(b.map) }
    fun put(key: String, value: Any?) { map.put(key, value) }
    fun get(key: String): Any? = map.get(key)
    fun containsKey(key: String): Boolean = map.containsKey(key)
    fun remove(key: String) { map.remove(key) }
    fun clear() { map.clear() }
    fun size(): Int = map.size
    fun isEmpty(): Boolean = map.isEmpty()
    fun keySet(): Set<String> = map.keys
    
    fun getBoolean(key: String): Boolean = (map.get(key) as? Boolean) ?: false
    fun getBoolean(key: String, defaultValue: Boolean): Boolean = (map.get(key) as? Boolean) ?: defaultValue
    fun getByte(key: String): Byte = (map.get(key) as? Byte) ?: 0
    fun getByte(key: String, defaultValue: Byte): Byte = (map.get(key) as? Byte) ?: defaultValue
    fun getChar(key: String): Char = (map.get(key) as? Char) ?: '\u0000'
    fun getChar(key: String, defaultValue: Char): Char = (map.get(key) as? Char) ?: defaultValue
    fun getShort(key: String): Short = (map.get(key) as? Short) ?: 0
    fun getShort(key: String, defaultValue: Short): Short = (map.get(key) as? Short) ?: defaultValue
    fun getInt(key: String): Int = (map.get(key) as? Int) ?: 0
    fun getInt(key: String, defaultValue: Int): Int = (map.get(key) as? Int) ?: defaultValue
    fun getLong(key: String): Long = (map.get(key) as? Long) ?: 0L
    fun getLong(key: String, defaultValue: Long): Long = (map.get(key) as? Long) ?: defaultValue
    fun getFloat(key: String): Float = (map.get(key) as? Float) ?: 0f
    fun getFloat(key: String, defaultValue: Float): Float = (map.get(key) as? Float) ?: defaultValue
    fun getDouble(key: String): Double = (map.get(key) as? Double) ?: 0.0
    fun getDouble(key: String, defaultValue: Double): Double = (map.get(key) as? Double) ?: defaultValue
    fun getString(key: String): String? = map.get(key) as? String
    fun getString(key: String, defaultValue: String?): String? = (map.get(key) as? String) ?: defaultValue
    fun getCharSequence(key: String): CharSequence? = map.get(key) as? CharSequence
    fun getIntArray(key: String): IntArray? = map.get(key) as? IntArray
    fun getStringArray(key: String): Array<String>? = map.get(key) as? Array<String>
    fun getByteArray(key: String): ByteArray? = map.get(key) as? ByteArray
    fun getBundle(key: String): Bundle? = map.get(key) as? Bundle
    @Suppress("UNCHECKED_CAST") fun <T : Parcelable> getParcelable(key: String): T? = map.get(key) as? T
    fun <T> getParcelable(key: String, clazz: Class<T>?): T? {
        val v = map.get(key) ?: return null
        if (clazz != null && clazz.isInstance(v)) return v as T
        return null
    }
    fun getSerializable(key: String): java.io.Serializable? = map.get(key) as? java.io.Serializable
    fun <T> getParcelableArrayList(key: String): ArrayList<T>? = map.get(key) as? ArrayList<T>

    companion object {
        @JvmField val EMPTY = Bundle()
        @JvmStatic fun fromByteArray(bytes: ByteArray): Bundle {
            val p = Parcel()
            for (b in bytes) p.writeByte(b)
            p.setDataPosition(0)
            return readFromParcel(p)
        }
        @JvmStatic fun readFromParcel(p: Parcel): Bundle {
            val b = Bundle()
            val n = p.readInt()
            for (i in 0 until n) {
                val k = p.readString() ?: continue
                b.put(k, p.readValue())
            }
            return b
        }
    }
}
