package android.graphics.fonts

import andru.stub.Stub

open class Font {
    constructor()
    open fun getStyle(): android.graphics.fonts.FontStyle = Stub.make("Landroid/graphics/fonts/FontStyle;", 2) as android.graphics.fonts.FontStyle

    open class Builder {
        constructor(landroidcontentresresources: android.content.res.Resources, i: Int)
        constructor(landroidosparcelfiledescriptor: android.os.ParcelFileDescriptor)
        open fun build(): android.graphics.fonts.Font = Stub.make("Landroid/graphics/fonts/Font;", 2) as android.graphics.fonts.Font
        open fun setFontVariationSettings(ljavalangstring: String): android.graphics.fonts.Font.Builder = Stub.make("Landroid/graphics/fonts/Font\$Builder;", 2) as android.graphics.fonts.Font.Builder
        open fun setSlant(i: Int): android.graphics.fonts.Font.Builder = Stub.make("Landroid/graphics/fonts/Font\$Builder;", 2) as android.graphics.fonts.Font.Builder
        open fun setTtcIndex(i: Int): android.graphics.fonts.Font.Builder = Stub.make("Landroid/graphics/fonts/Font\$Builder;", 2) as android.graphics.fonts.Font.Builder
        open fun setWeight(i: Int): android.graphics.fonts.Font.Builder = Stub.make("Landroid/graphics/fonts/Font\$Builder;", 2) as android.graphics.fonts.Font.Builder
    }
}

open class FontFamily {
    private var fonts: ArrayList<android.graphics.fonts.Font> = ArrayList()
    constructor()
    constructor(font: android.graphics.fonts.Font) { fonts.add(font) }
    open fun getFont(i: Int): android.graphics.fonts.Font = if (i in 0 until fonts.size) fonts[i] else android.graphics.fonts.Font()
    open fun getSize(): Int = fonts.size

    open class Builder {
        constructor(landroidgraphicsfontsfont: android.graphics.fonts.Font)
        open fun addFont(landroidgraphicsfontsfont: android.graphics.fonts.Font): android.graphics.fonts.FontFamily.Builder = Stub.make("Landroid/graphics/fonts/FontFamily\$Builder;", 2) as android.graphics.fonts.FontFamily.Builder
        open fun build(): android.graphics.fonts.FontFamily = Stub.make("Landroid/graphics/fonts/FontFamily;", 2) as android.graphics.fonts.FontFamily
    }
}

open class FontStyle {
    private var weightValue: Int = 400
    private var slantValue: Int = 0
    constructor(i: Int, i2: Int) { weightValue = i; slantValue = i2 }
    open fun getSlant(): Int = slantValue
    open fun getWeight(): Int = weightValue
}

open class FontVariationAxis {
    constructor(ljavalangstring: String, f: Float)
    companion object {
        @JvmStatic fun fromFontVariationSettings(ljavalangstring: String): Array<Any?> = Stub.make("[Landroid/graphics/fonts/FontVariationAxis;", 3) as Array<Any?>
    }
}
