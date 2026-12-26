package android.graphics

import android.content.res.Resources

/**
 * Real android.graphics.BitmapFactory: decodes PNG resources/streams/byte
 * arrays through the host's pure-Rust PNG decoder (nativeDecodePng), honoring
 * BitmapFactory.Options.inJustDecodeBounds and inSampleSize.
 */
open class BitmapFactory {
    constructor()

    class Options {
        @JvmField var inJustDecodeBounds: Boolean = false
        @JvmField var inSampleSize: Int = 1
        @JvmField var inPreferredConfig: Bitmap.Config = Bitmap.Config.ARGB_8888
        @JvmField var inScaled: Boolean = true
        @JvmField var inDensity: Int = 0
        @JvmField var inTargetDensity: Int = 0
        @JvmField var inScreenDensity: Int = 0
        @JvmField var inMutable: Boolean = false
        @JvmField var inPremultiplied: Boolean = true
        @JvmField var inDither: Boolean = false
        @JvmField var inPurgeable: Boolean = false
        @JvmField var inInputShareable: Boolean = false
        @JvmField var inPreferQualityOverSpeed: Boolean = false
        @JvmField var inBitmap: Bitmap? = null
        @JvmField var inPreferredColorSpace: ColorSpace? = null
        @JvmField var inTempStorage: ByteArray? = null
        @JvmField var outWidth: Int = -1
        @JvmField var outHeight: Int = -1
        @JvmField var outMimeType: String? = null
        @JvmField var outConfig: Bitmap.Config? = null
        @JvmField var outColorSpace: ColorSpace? = null
        @JvmField var mCancel: Boolean = false
        fun requestCancelDecode() { mCancel = true }
    }

    companion object {
        @JvmStatic external fun nativeDecodePng(data: ByteArray, sampleSize: Int, justBounds: Boolean): IntArray?

        private fun decodeBytes(data: ByteArray?, opts: Options?): Bitmap? {
            if (data == null || data.isEmpty()) return null
            val sample = (opts?.inSampleSize ?: 1).let { if (it < 1) 1 else it }
            val just = opts?.inJustDecodeBounds ?: false
            val res = try { nativeDecodePng(data, sample, just) } catch (e: Throwable) { null } ?: return null
            if (res.size < 2) return null
            val w = res[0]; val h = res[1]
            if (opts != null) {
                opts.outWidth = w; opts.outHeight = h
                opts.outMimeType = "image/png"
                opts.outConfig = opts.inPreferredConfig
                opts.outColorSpace = ColorSpace.SRGB_CS
            }
            if (just || w <= 0 || h <= 0) return null
            val n = w * h
            if (res.size < 2 + n) return null
            val px = IntArray(n)
            for (i in 0 until n) px[i] = res[2 + i]
            return Bitmap(w, h, opts?.inPreferredConfig ?: Bitmap.Config.ARGB_8888, px)
        }

        @JvmStatic fun decodeByteArray(data: ByteArray?, offset: Int, length: Int, opts: Options?): Bitmap? {
            if (data == null || offset < 0 || length <= 0 || offset + length > data.size) return null
            if (offset == 0 && length == data.size) return decodeBytes(data, opts)
            val sub = ByteArray(length)
            System.arraycopy(data, offset, sub, 0, length)
            return decodeBytes(sub, opts)
        }
        @JvmStatic fun decodeByteArray(data: ByteArray?, offset: Int, length: Int): Bitmap? = decodeByteArray(data, offset, length, null)

        @JvmStatic fun decodeResource(res: Resources?, id: Int, opts: Options?): Bitmap? {
            if (res == null) return null
            val bytes = try { res.nativeGetFile(id) } catch (e: Throwable) { null } ?: return null
            return decodeBytes(bytes, opts)
        }
        @JvmStatic fun decodeResource(res: Resources?, id: Int): Bitmap? = decodeResource(res, id, null)

        @JvmStatic fun decodeStream(is_: java.io.InputStream?, outPadding: Rect?, opts: Options?): Bitmap? {
            if (is_ == null) return null
            val bytes = try { readAll(is_) } catch (e: Throwable) { null } ?: return null
            return decodeBytes(bytes, opts)
        }
        @JvmStatic fun decodeStream(is_: java.io.InputStream?): Bitmap? = decodeStream(is_, null, null)

        @JvmStatic fun decodeFile(pathName: String?, opts: Options?): Bitmap? {
            if (pathName == null) return null
            return try {
                val bytes = java.io.FileInputStream(pathName).use { readAll(it) }
                decodeBytes(bytes, opts)
            } catch (e: Throwable) { null }
        }
        @JvmStatic fun decodeFile(pathName: String?): Bitmap? = decodeFile(pathName, null)

        @JvmStatic fun decodeFileDescriptor(fd: java.io.FileDescriptor?, outPadding: Rect?, opts: Options?): Bitmap? = null

        private fun readAll(is_: java.io.InputStream): ByteArray {
            val bos = java.io.ByteArrayOutputStream()
            val buf = ByteArray(8192)
            while (true) {
                val n = is_.read(buf)
                if (n <= 0) break
                bos.write(buf, 0, n)
            }
            return bos.toByteArray()
        }
    }
}
