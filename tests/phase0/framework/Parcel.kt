package android.os

interface Parcelable {
    fun describeContents(): Int
    fun writeToParcel(dest: Parcel, flags: Int)

    interface Creator<T> {
        fun createFromParcel(source: Parcel): T
        fun newArray(size: Int): Array<T?>
    }

    interface ClassLoaderCreator<T> : Creator<T> {
        fun createFromParcel(source: Parcel, loader: ClassLoader?): T
    }
}

class Parcel {
    private val buf = java.io.ByteArrayOutputStream()
    private val view = java.io.DataOutputStream(buf)
    private val bytes: ByteArray
        get() = buf.toByteArray()
    private var pos: Int = 0
    private var reader: java.io.DataInputStream? = null
    fun writeInt(v: Int) { view.writeInt(v); pos = buf.size() }
    fun writeLong(v: Long) { view.writeLong(v); pos = buf.size() }
    fun writeFloat(v: Float) { view.writeFloat(v); pos = buf.size() }
    fun writeDouble(v: Double) { view.writeDouble(v); pos = buf.size() }
    fun writeByte(v: Byte) { view.writeByte(v.toInt()); pos = buf.size() }
    fun writeString(v: String?) {
        if (v == null) { view.writeInt(-1); pos = buf.size(); return }
        view.writeInt(v.length); view.writeChars(v); pos = buf.size()
    }
    private fun ensureReader(): java.io.DataInputStream {
        var r = reader
        if (r == null || rpos != pos) { r = java.io.DataInputStream(java.io.ByteArrayInputStream(bytes)); skipFully(r, pos); reader = r; rpos = pos }
        return r
    }
    private var rpos: Int = -1
    private fun skipFully(r: java.io.DataInputStream, n: Int) { var left = n; while (left > 0) { val s = r.skip(left.toLong()); if (s <= 0) break; left -= s.toInt() } }
    fun readInt(): Int { val r = ensureReader(); val v = r.readInt(); pos += 4; rpos = pos; return v }
    fun readLong(): Long { val r = ensureReader(); val v = r.readLong(); pos += 8; rpos = pos; return v }
    fun readFloat(): Float { val r = ensureReader(); val v = r.readFloat(); pos += 4; rpos = pos; return v }
    fun readDouble(): Double { val r = ensureReader(); val v = r.readDouble(); pos += 8; rpos = pos; return v }
    fun readByte(): Byte { val r = ensureReader(); val v = r.readByte(); pos += 1; rpos = pos; return v }
    fun readString(): String? {
        val r = ensureReader()
        val len = r.readInt(); pos += 4
        if (len < 0) { rpos = pos; return null }
        val sb = StringBuilder()
        for (i in 0 until len) sb.append(r.readChar())
        pos += len * 2; rpos = pos
        return sb.toString()
    }
    fun writeValue(v: Any?) {
        when (v) {
            null -> writeInt(0)
            is Int -> { writeInt(1); writeInt(v) }
            is Long -> { writeInt(2); writeLong(v) }
            is Float -> { writeInt(3); writeFloat(v) }
            is Double -> { writeInt(4); writeDouble(v) }
            is Boolean -> { writeInt(5); writeInt(if (v) 1 else 0) }
            is String -> { writeInt(6); writeString(v) }
            is Byte -> { writeInt(7); writeByte(v) }
            is Short -> { writeInt(8); writeInt(v.toInt()) }
            is Char -> { writeInt(9); writeInt(v.code) }
            is IntArray -> { writeInt(10); writeInt(v.size); for (x in v) writeInt(x) }
            is LongArray -> { writeInt(11); writeInt(v.size); for (x in v) writeLong(x) }
            is FloatArray -> { writeInt(12); writeInt(v.size); for (x in v) writeFloat(x) }
            is DoubleArray -> { writeInt(13); writeInt(v.size); for (x in v) writeDouble(x) }
            is BooleanArray -> { writeInt(14); writeInt(v.size); for (x in v) writeInt(if (x) 1 else 0) }
            is ByteArray -> { writeInt(15); writeInt(v.size); for (x in v) writeByte(x) }
            is Bundle -> {
                writeInt(16)
                val bs = v.toByteArray()
                writeInt(bs.size)
                for (x in bs) writeByte(x)
            }
            else -> { writeInt(99); writeString(v.toString()) }
        }
    }
    fun readValue(): Any? {
        return when (val t = readInt()) {
            0 -> null
            1 -> readInt()
            2 -> readLong()
            3 -> readFloat()
            4 -> readDouble()
            5 -> readInt() != 0
            6 -> readString()
            7 -> readByte()
            8 -> readInt().toShort()
            9 -> readInt().toChar()
            10 -> { val n = readInt(); val a = IntArray(n); for (i in 0 until n) a[i] = readInt(); a }
            11 -> { val n = readInt(); val a = LongArray(n); for (i in 0 until n) a[i] = readLong(); a }
            12 -> { val n = readInt(); val a = FloatArray(n); for (i in 0 until n) a[i] = readFloat(); a }
            13 -> { val n = readInt(); val a = DoubleArray(n); for (i in 0 until n) a[i] = readDouble(); a }
            14 -> { val n = readInt(); val a = BooleanArray(n); for (i in 0 until n) a[i] = readInt() != 0; a }
            15 -> { val n = readInt(); val a = ByteArray(n); for (i in 0 until n) a[i] = readByte(); a }
            16 -> {
                val n = readInt()
                val bs = ByteArray(n)
                for (i in 0 until n) bs[i] = readByte()
                Bundle.fromByteArray(bs)
            }
            else -> readString()
        }
    }
    fun dataSize(): Int = buf.size()
    fun dataPosition(): Int = pos
    fun setDataPosition(v: Int) { pos = v; rpos = -1 }
    fun recycle() { pos = 0; rpos = -1 }
    /** Serialise the current buffer (for Binder transactions / cross-process marshalling). */
    fun marshall(): ByteArray = buf.toByteArray()
    fun unmarshall(data: ByteArray, offset: Int, length: Int) {
        buf.reset(); buf.write(data, offset, length); pos = 0; reader = null; rpos = -1
    }
    fun unmarshall(data: ByteArray) = unmarshall(data, 0, data.size)
    fun appendFrom(other: Parcel, offset: Int, length: Int) {
        val b = other.marshall(); buf.write(b, offset, length); pos = buf.size()
    }
}
