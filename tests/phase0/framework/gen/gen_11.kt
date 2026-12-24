package android.content.res

import andru.stub.Stub

open class AssetManager {
    external fun nativeOpen(name: String): ByteArray?
    external fun nativeList(path: String): Array<String>?

    fun open(fileName: String): java.io.InputStream = open(fileName, ACCESS_STREAMING)
    fun open(fileName: String, accessMode: Int): java.io.InputStream {
        val bytes = nativeOpen(fileName)
        if (bytes == null) {
            throw java.io.FileNotFoundException("Asset not found: " + fileName)
        }
        return java.io.ByteArrayInputStream(bytes)
    }
    fun list(path: String): Array<String> = nativeList(path) ?: emptyArray()
    fun close() { }
    fun getLocales(): Array<String> = arrayOf("en-US")
    fun getAssetCookie(name: String): Int = 1
    fun getAssetLength(name: String): Long = nativeOpen(name)?.size?.toLong() ?: -1L
    companion object {
        const val ACCESS_UNKNOWN = 0
        const val ACCESS_RANDOM = 1
        const val ACCESS_STREAMING = 2
        const val ACCESS_BUFFER = 3
    }
}
