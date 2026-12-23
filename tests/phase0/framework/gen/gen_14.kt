package android.graphics

import andru.stub.Stub

open class BitmapFactory {
    constructor()
    companion object {
        @JvmStatic fun decodeByteArray(b: ByteArray, i: Int, i2: Int): android.graphics.Bitmap = Stub.make("Landroid/graphics/Bitmap;", 3) as android.graphics.Bitmap
        @JvmStatic fun decodeFile(ljavalangstring: String): android.graphics.Bitmap = Stub.make("Landroid/graphics/Bitmap;", 3) as android.graphics.Bitmap
        @JvmStatic fun decodeStream(ljavaioinputstream: Any?): android.graphics.Bitmap = Stub.make("Landroid/graphics/Bitmap;", 3) as android.graphics.Bitmap
    }
}

open class Color {
    constructor()
    open fun alpha(): Float = 0f
    open fun convert(landroidgraphicscolorspace: android.graphics.ColorSpace): android.graphics.Color = Stub.make("Landroid/graphics/Color;", 2) as android.graphics.Color
    open fun getColorSpace(): android.graphics.ColorSpace = Stub.make("Landroid/graphics/ColorSpace;", 2) as android.graphics.ColorSpace
    open fun getComponentCount(): Int = 0
    open fun getComponents(): FloatArray = Stub.make("[F", 2) as FloatArray
    open fun getModel(): Any? = null
    companion object {
        @JvmStatic fun alpha(i: Int): Int = 0
        @JvmStatic fun argb(i: Int, i2: Int, i3: Int, i4: Int): Int = 0
        @JvmStatic fun blue(i: Int): Int = 0
        @JvmStatic fun green(i: Int): Int = 0
        @JvmStatic fun red(i: Int): Int = 0
        @JvmStatic fun rgb(i: Int, i2: Int, i3: Int): Int = 0
        @JvmStatic fun valueOf(f: FloatArray, landroidgraphicscolorspace: android.graphics.ColorSpace): android.graphics.Color = Stub.make("Landroid/graphics/Color;", 3) as android.graphics.Color
    }
}

open class DrawFilter {
    constructor()
}

open class Insets {
    constructor()
    @JvmField var bottom: Int = 0
    @JvmField var left: Int = 0
    @JvmField var right: Int = 0
    @JvmField var top: Int = 0
    companion object {
        @JvmStatic fun of(i: Int, i2: Int, i3: Int, i4: Int): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 3) as android.graphics.Insets
    }
}

open class NinePatch {
    constructor()
}

open class PorterDuffColorFilter {
    constructor(i: Int, landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode)
}

open class RecordingCanvas {
    constructor()
}

open class SurfaceTexture {
    constructor()
    open fun setDefaultBufferSize(i: Int, i2: Int): Unit { }
}

open class Xfermode {
    constructor()
}
