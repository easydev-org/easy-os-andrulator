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
    fun readValue(): Any? = null
    fun writeValue(v: Any?) { }
    fun dataSize(): Int = buf.size()
    fun dataPosition(): Int = pos
    fun setDataPosition(v: Int) { pos = v; rpos = -1 }
    fun recycle() { pos = 0; rpos = -1 }
}
