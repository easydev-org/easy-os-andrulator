package android.content.res

class Resources {
    external fun nativeGetString(id: Int): String
    external fun nativeGetColor(id: Int): Int
    fun getString(id: Int): String = nativeGetString(id)
    fun getColor(id: Int): Int = nativeGetColor(id)
}
