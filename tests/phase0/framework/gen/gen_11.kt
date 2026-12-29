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
    fun openFd(fileName: String): AssetFileDescriptor {
        val bytes = nativeOpen(fileName)
        if (bytes == null) throw java.io.FileNotFoundException("Asset not found: " + fileName)
        val afd = AssetFileDescriptor()
        afd.declaredLengthValue = bytes.size.toLong()
        afd.startOffsetValue = 0L
        afd.lengthValue = bytes.size.toLong()
        return afd
    }
    fun openNonAssetFd(fileName: String): AssetFileDescriptor = openFd(fileName)
    private var closedValue: Boolean = false
    fun list(path: String): Array<String> = nativeList(path) ?: emptyArray()
    fun close() { closedValue = true }
    fun isClosed(): Boolean = closedValue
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

open class AssetFileDescriptor {
    internal var declaredLengthValue: Long = -1L
    internal var startOffsetValue: Long = 0L
    internal var lengthValue: Long = -1L
    var fd: java.io.FileDescriptor? = null
    constructor()
    fun getDeclaredLength(): Long = declaredLengthValue
    fun getStartOffset(): Long = startOffsetValue
    fun getLength(): Long = lengthValue
    fun getFileDescriptor(): java.io.FileDescriptor? = fd
    private var closedValue: Boolean = false
    fun createInputStream(): java.io.InputStream = java.io.ByteArrayInputStream(ByteArray(0))
    fun close() { closedValue = true }
    fun isClosed(): Boolean = closedValue
}
