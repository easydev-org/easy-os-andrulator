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
    fun readInt(): Int = 0
    fun writeInt(v: Int) { }
    fun readString(): String? = null
    fun writeString(v: String?) { }
    fun readLong(): Long = 0
    fun writeLong(v: Long) { }
    fun readFloat(): Float = 0f
    fun writeFloat(v: Float) { }
    fun readDouble(): Double = 0.0
    fun writeDouble(v: Double) { }
    fun readByte(): Byte = 0
    fun writeByte(v: Byte) { }
    fun readValue(): Any? = null
    fun writeValue(v: Any?) { }
    fun dataSize(): Int = 0
    fun dataPosition(): Int = 0
    fun setDataPosition(v: Int) { }
    fun recycle() { }
}
