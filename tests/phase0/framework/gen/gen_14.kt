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
    constructor() { left = 0; top = 0; right = 0; bottom = 0 }
    private constructor(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
    @JvmField var bottom: Int = 0
    @JvmField var left: Int = 0
    @JvmField var right: Int = 0
    @JvmField var top: Int = 0
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Insets) return false
        return left == other.left && top == other.top && right == other.right && bottom == other.bottom
    }
    override fun hashCode(): Int = ((left * 31 + top) * 31 + right) * 31 + bottom
    override fun toString(): String = "Insets(left=$left, top=$top, right=$right, bottom=$bottom)"
    companion object {
        @JvmField val NONE: android.graphics.Insets = Insets(0, 0, 0, 0)
        @JvmStatic fun of(i: Int, i2: Int, i3: Int, i4: Int): android.graphics.Insets = Insets(i, i2, i3, i4)
        @JvmStatic fun max(a: Insets, b: Insets): Insets = Insets(maxOf(a.left, b.left), maxOf(a.top, b.top), maxOf(a.right, b.right), maxOf(a.bottom, b.bottom))
        @JvmStatic fun min(a: Insets, b: Insets): Insets = Insets(minOf(a.left, b.left), minOf(a.top, b.top), minOf(a.right, b.right), minOf(a.bottom, b.bottom))
        @JvmStatic fun add(a: Insets, b: Insets): Insets = Insets(a.left + b.left, a.top + b.top, a.right + b.right, a.bottom + b.bottom)
        @JvmStatic fun subtract(a: Insets, b: Insets): Insets = Insets(a.left - b.left, a.top - b.top, a.right - b.right, a.bottom - b.bottom)
    }
}

open class NinePatch {
    constructor()
}

open class PorterDuffColorFilter {
    constructor(i: Int, landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode)
}

open class RecordingCanvas : android.graphics.Canvas {
    constructor() : super()
    constructor(bitmap: android.graphics.Bitmap) : super(bitmap)
}

open class SurfaceTexture {
    constructor()
    open fun setDefaultBufferSize(i: Int, i2: Int): Unit { }
}

open class Xfermode {
    constructor()
}


open class MaskFilter {
    constructor()
}
