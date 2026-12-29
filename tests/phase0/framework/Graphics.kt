package android.graphics

import android.view.View

open class Paint {
    enum class Align { LEFT, CENTER, RIGHT }
    private var mColor: Int = 0xFF000000.toInt()
    private var mStrokeWidth: Float = 0f
    private var mStyle: Style = Style.FILL
    private var mAlpha: Int = 255
    private var mAntiAlias: Boolean = false
    private var mStrokeCap: Cap = Cap.BUTT
    private var mStrokeJoin: Join = Join.MITER
    private var mStrokeMiter: Float = 4f
    private var mFilterBitmap: Boolean = false
    private var mColorFilter: ColorFilter? = null
    private var mShader: Shader? = null
    private var mPathEffect: PathEffect? = null
    private var mMaskFilter: MaskFilter? = null
    private var mXfermode: Any? = null
    private var mBlendMode: BlendMode? = null
    private var mDither: Boolean = false
    private var mElegantTextHeight: Boolean = false
    private var mFakeBold: Boolean = false
    private var mLinearText: Boolean = false
    private var mSubpixelText: Boolean = false
    private var mShadowRadius: Float = 0f
    private var mShadowDx: Float = 0f
    private var mShadowDy: Float = 0f
    private var mShadowColor: Int = 0
    private var mLeading: Float = 0f
    private var mTextLocales: android.os.LocaleList? = null
    private var mTextRunCursor: Int = 0
    private var mTextAlign: Align = Align.LEFT
    private var mTextSize: Float = 12f
    private var mTextScaleX: Float = 1f
    private var mTextSkewX: Float = 0f
    private var mLetterSpacing: Float = 0f
    private var mTypeface: Typeface? = null
    private var mTextLocale: java.util.Locale? = null
    private var mFontFeatureSettings: String? = null
    private var mBaselineShift: Float = 0f
    private var mAscent: Float = -10f
    private var mDescent: Float = 3f
    private var mUnderline: Boolean = false
    private var mStrikeThru: Boolean = false
    private var mFlags: Int = 0

    constructor() { }
    constructor(flags: Int) { }
    constructor(p: Paint) {
        mColor = p.getColor(); mStrokeWidth = p.getStrokeWidth(); mStyle = p.getStyle(); mAlpha = p.getAlpha()
        mAntiAlias = p.isAntiAlias(); mStrokeCap = p.getStrokeCap(); mStrokeJoin = p.getStrokeJoin()
        mTextSize = p.getTextSize(); mTextScaleX = p.getTextScaleX(); mTextSkewX = p.getTextSkewX()
        mLetterSpacing = p.getLetterSpacing(); mTypeface = p.getTypeface()
    }

    open fun setColor(c: Int) { mColor = c }
    open fun getColor(): Int = mColor
    fun setColor(color: Long) {
        val space = (color and 0x3FL).toInt()
        if (space == 0) {
            mColor = ((color ushr 32) and 0xFFFFFFFFL).toInt()
        } else {
            // Wide-gamut ColorLong: 10-bit channels packed as A[6..15] R[16..25] G[26..35] B[36..45]
            val a = ((color ushr 6) and 0x3FFL).toInt() * 255 / 1023
            val r = ((color ushr 16) and 0x3FFL).toInt() * 255 / 1023
            val g = ((color ushr 26) and 0x3FFL).toInt() * 255 / 1023
            val b = ((color ushr 36) and 0x3FFL).toInt() * 255 / 1023
            mColor = (a shl 24) or (r shl 16) or (g shl 8) or b
        }
        mAlpha = (mColor ushr 24) and 0xFF
    }
    fun getColorLong(): Long = (mColor.toLong() and 0xFFFFFFFFL) shl 32
    open fun setStrokeWidth(w: Float) { mStrokeWidth = w }
    open fun getStrokeWidth(): Float = mStrokeWidth
    open fun setStyle(s: Style) { mStyle = s }
    open fun getStyle(): Style = mStyle
    open fun setAlpha(a: Int) {
        mAlpha = a and 0xFF
        mColor = (mColor and 0x00FFFFFF) or (mAlpha shl 24)
    }
    open fun getAlpha(): Int = mAlpha
    open fun setAntiAlias(b: Boolean) { mAntiAlias = b }
    open fun isAntiAlias(): Boolean = mAntiAlias
    open fun setStrokeCap(c: Cap) { mStrokeCap = c }
    open fun getStrokeCap(): Cap = mStrokeCap
    open fun setStrokeJoin(j: Join) { mStrokeJoin = j }
    open fun getStrokeJoin(): Join = mStrokeJoin
    open fun setStrokeMiter(m: Float) { mStrokeMiter = m }
    open fun getStrokeMiter(): Float = mStrokeMiter
    open fun setFilterBitmap(b: Boolean) { mFilterBitmap = b }
    open fun isFilterBitmap(): Boolean = mFilterBitmap
    open fun setColorFilter(f: ColorFilter?): ColorFilter? { val prev = mColorFilter; mColorFilter = f; return prev }
    open fun getColorFilter(): ColorFilter? = mColorFilter
    open fun setShader(s: Shader?): Shader? { val prev = mShader; mShader = s; return prev }
    open fun getShader(): Shader? = mShader
    open fun setPathEffect(e: PathEffect?): PathEffect? { val prev = mPathEffect; mPathEffect = e; return prev }
    open fun getPathEffect(): PathEffect? = mPathEffect
    open fun setXfermode(x: android.graphics.Xfermode?): android.graphics.Xfermode? { val prev = mXfermode as? android.graphics.Xfermode; mXfermode = x; return prev }
    open fun getXfermode(): android.graphics.Xfermode? = mXfermode as? android.graphics.Xfermode
    open fun setMaskFilter(mf: android.graphics.MaskFilter?): android.graphics.MaskFilter? { val prev = mMaskFilter; mMaskFilter = mf; return prev }
    open fun getMaskFilter(): android.graphics.MaskFilter? = mMaskFilter
    open fun setTextAlign(a: Align) { mTextAlign = a }
    open fun getTextAlign(): Align = mTextAlign
    open fun ascent(): Float { refreshMetrics(); return mAscent }
    open fun descent(): Float { refreshMetrics(); return mDescent }
    open fun getFontSpacing(): Float { refreshMetrics(); return mDescent - mAscent }
    open fun getLeading(): Float { refreshMetrics(); return mLeading }
    open fun getFontMetrics(): FontMetrics { refreshMetrics(); val fm = FontMetrics(); fm.ascent = mAscent; fm.descent = mDescent; fm.top = mAscent * 1.2f; fm.bottom = mDescent * 1.2f; return fm }
    open fun reset() { mColor = 0xFF000000.toInt(); mAlpha = 255; mStrokeWidth = 0f; mStyle = Style.FILL; mPathEffect = null; mXfermode = null; mColorFilter = null; mShader = null }
    open fun setBlendMode(m: BlendMode?) { mBlendMode = m }
    open fun getBlendMode(): BlendMode? = mBlendMode
    external fun nativeMeasureText(text: String, size: Float): Float
    external fun nativeTextMetrics(size: Float): FloatArray
    external fun nativeBreakText(text: String, start: Int, end: Int, maxWidth: Float, size: Float, measuredWidth: FloatArray?): Int
    private var metricsFor: Float = -1f
    private fun refreshMetrics() {
        if (metricsFor == mTextSize) return
        metricsFor = mTextSize
        val m = nativeTextMetrics(mTextSize)
        if (m != null && m.size >= 2 && (m[0] != 0f || m[1] != 0f)) { mAscent = -kotlin.math.abs(m[0]); mDescent = kotlin.math.abs(m[1]) }
        else { mAscent = -mTextSize * 0.8f; mDescent = mTextSize * 0.2f }
    }
    open fun setTextSize(s: Float) { mTextSize = s; metricsFor = -1f }
    open fun getTextSize(): Float = mTextSize
    open fun setTextScaleX(s: Float) { mTextScaleX = s }
    open fun getTextScaleX(): Float = mTextScaleX
    open fun setTextSkewX(s: Float) { mTextSkewX = s }
    open fun getTextSkewX(): Float = mTextSkewX
    open fun setLetterSpacing(s: Float) { mLetterSpacing = s }
    open fun getLetterSpacing(): Float = mLetterSpacing
    open fun setTypeface(t: Typeface?): Typeface? { val prev = mTypeface; mTypeface = t; return prev }
    open fun getTypeface(): Typeface? = mTypeface
    open fun setTextLocale(l: java.util.Locale?) { mTextLocale = l }
    open fun getTextLocale(): java.util.Locale? = mTextLocale
    open fun setFontFeatureSettings(s: String?) { mFontFeatureSettings = s }
    open fun getFontFeatureSettings(): String? = mFontFeatureSettings
    open fun setBaselineShift(s: Float) { mBaselineShift = s }
    open fun getBaselineShift(): Float = mBaselineShift
    open fun setShadowLayer(r: Float, dx: Float, dy: Float, color: Int) { mShadowRadius = r; mShadowDx = dx; mShadowDy = dy; mShadowColor = color }
    open fun getShadowLayerRadius(): Float = mShadowRadius
    open fun getShadowLayerDx(): Float = mShadowDx
    open fun getShadowLayerDy(): Float = mShadowDy
    open fun getShadowLayerColor(): Int = mShadowColor
    open fun setUnderlineText(b: Boolean) { mUnderline = b }
    open fun isUnderlineText(): Boolean = mUnderline
    open fun setStrikeThruText(b: Boolean) { mStrikeThru = b }
    open fun isStrikeThruText(): Boolean = mStrikeThru
    open fun setSubpixelText(b: Boolean) { mSubpixelText = b }
    open fun isSubpixelText(): Boolean = mSubpixelText
    open fun setLinearText(b: Boolean) { mLinearText = b }
    open fun isLinearText(): Boolean = mLinearText
    open fun setElegantTextHeight(b: Boolean) { mElegantTextHeight = b }
    open fun setFakeBoldText(b: Boolean) { mFakeBold = b }
    open fun isFakeBoldText(): Boolean = mFakeBold
    open fun setDither(b: Boolean) { mDither = b }
    open fun isDither(): Boolean = mDither
    open fun setTextLocales(l: android.os.LocaleList?) { mTextLocales = l }
    open fun getTextLocales(): android.os.LocaleList = mTextLocales ?: android.os.LocaleList.getDefault()
    private var mHinting: Int = 0
    open fun setHinting(h: Int) { mHinting = h }
    open fun getHinting(): Int = mHinting
    open fun setFlags(f: Int) { mFlags = f }
    open fun getFlags(): Int = mFlags
    open fun set(p: Paint) {
        mColor = p.getColor(); mStrokeWidth = p.getStrokeWidth(); mStyle = p.getStyle(); mAlpha = p.getAlpha()
        mAntiAlias = p.isAntiAlias(); mTextSize = p.getTextSize(); mTextScaleX = p.getTextScaleX()
        mTextSkewX = p.getTextSkewX(); mLetterSpacing = p.getLetterSpacing(); mTypeface = p.getTypeface()
    }
    private var mFontVariation: String? = null
    open fun setFontVariationSettings(s: String?): Boolean { mFontVariation = s; return s == null || s.isEmpty() || !s.startsWith("'") }
    open fun getFontVariationSettings(): String? = mFontVariation
    open fun hasGlyph(text: String?): Boolean = !text.isNullOrEmpty()
    open fun isElegantTextHeight(): Boolean = mElegantTextHeight
    open fun clearShadowLayer() { mShadowRadius = 0f; mShadowDx = 0f; mShadowDy = 0f; mShadowColor = 0 }
    open fun getTextBounds(text: String, start: Int, end: Int, bounds: Rect) {
        if (end <= start) { bounds.set(0, 0, 0, 0); return }
        val sub = text.substring(start, end)
        val w = kotlin.math.ceil(measureText(sub).toDouble()).toInt()
        val fm = getFontMetricsInt()
        bounds.set(0, fm.ascent, w, fm.descent)
    }
    open fun getTextBounds(text: CharSequence, start: Int, end: Int, bounds: Rect) {
        if (end <= start) { bounds.set(0, 0, 0, 0); return }
        val sub = text.subSequence(start, end).toString()
        val w = kotlin.math.ceil(measureText(sub).toDouble()).toInt()
        val fm = getFontMetricsInt()
        bounds.set(0, fm.ascent, w, fm.descent)
    }
    open fun getTextBounds(text: CharArray, index: Int, count: Int, bounds: Rect) {
        getTextBounds(String(text, index, count), 0, count, bounds)
    }
    open fun getFontMetricsInt(m: FontMetricsInt?): Int {
        refreshMetrics()
        if (m == null) return 0
        m.ascent = mAscent.toInt(); m.descent = mDescent.toInt()
        m.top = mAscent.toInt(); m.bottom = mDescent.toInt(); m.leading = 0
        return 0
    }
    open fun getFontMetricsInt(): FontMetricsInt {
        val m = FontMetricsInt(); getFontMetricsInt(m); return m
    }
    open fun getFontMetrics(m: FontMetrics?): Float {
        refreshMetrics()
        if (m == null) return 0f
        m.ascent = mAscent; m.descent = mDescent; m.top = mAscent; m.bottom = mDescent; m.leading = mLeading
        return 0f
    }
    open fun breakText(text: String, start: Int, end: Int, maxWidth: Float, measuredWidth: FloatArray?): Int {
        val r = nativeBreakText(text, start, end, maxWidth, mTextSize, measuredWidth)
        if (r > 0) return r
        // Fallback: estimate by measuring prefix so positive results are returned
        // even when host font metrics are unavailable.
        var best = 0
        var i = start
        while (i < end && measureText(text.substring(start, i + 1)) <= maxWidth) { best = i - start + 1; i++ }
        if (best == 0 && end > start) best = 1
        if (measuredWidth != null && measuredWidth.isNotEmpty()) measuredWidth[0] = if (best > 0) measureText(text.substring(start, start + best)) else 0f
        return best
    }
    open fun breakText(text: CharArray, start: Int, length: Int, maxWidth: Float, measuredWidth: FloatArray?): Int {
        return nativeBreakText(String(text, start, length), 0, length, maxWidth, mTextSize, measuredWidth)
    }
    open fun breakText(text: String, measureForwards: Boolean, maxWidth: Float, measuredWidth: FloatArray?): Int =
        breakText(text, 0, text.length, maxWidth, measuredWidth)
    open fun breakText(text: CharSequence, start: Int, end: Int, measureForwards: Boolean, maxWidth: Float, measuredWidth: FloatArray?): Int =
        breakText(text.subSequence(start, end).toString(), 0, end - start, maxWidth, measuredWidth)
    open fun measureText(text: String, start: Int, end: Int): Float {
        if (end <= start) return 0f
        return nativeMeasureText(text.substring(start, end), mTextSize)
    }
    open fun measureText(text: String): Float = nativeMeasureText(text, mTextSize)
    open fun measureText(text: CharSequence, start: Int, end: Int): Float = nativeMeasureText(text.subSequence(start, end).toString(), mTextSize)
    open fun measureText(text: CharSequence): Float = nativeMeasureText(text.toString(), mTextSize)
    open fun measureText(text: CharArray, index: Int, count: Int): Float = nativeMeasureText(String(text, index, count), mTextSize)
    open fun getFillPath(src: Path?, dst: Path?): Boolean { if (src != null && dst != null && src !== dst) dst.set(src); return true }
    open fun getRunAdvance(text: CharArray, start: Int, end: Int, contextStart: Int, contextEnd: Int, isRtl: Boolean, offset: Int): Float {
        if (offset <= start) return 0f
        return nativeMeasureText(String(text, start, offset.coerceAtMost(end)), mTextSize)
    }
    open fun getTextRunCursor(text: CharArray, contextStart: Int, contextEnd: Int, flags: Int, offset: Int, cursorOpt: Int, paint: Paint): Int {
        // Offset within the run; clamp into [contextStart, contextEnd].
        val lo = maxOf(0, minOf(contextStart, contextEnd))
        val hi = minOf(text.size, maxOf(contextStart, contextEnd))
        val cur = if (offset < lo) lo else if (offset > hi) hi else offset
        mTextRunCursor = cur
        return cur
    }
    open fun getLastTextRunCursor(): Int = mTextRunCursor

    enum class Style { FILL, STROKE, FILL_AND_STROKE }
    enum class Cap { BUTT, ROUND, SQUARE }
    enum class Join { MITER, ROUND, BEVEL }
    class FontMetrics {
        var top: Float = 0f; var ascent: Float = 0f; var descent: Float = 0f; var bottom: Float = 0f
        var leading: Float = 0f
    }
    class FontMetricsInt {
        var top: Int = 0; var ascent: Int = 0; var descent: Int = 0; var bottom: Int = 0
        var leading: Int = 0
    }
}

open class ColorFilter
open class ColorMatrixColorFilter(val matrix: ColorMatrix) : ColorFilter() { fun getColorMatrix(): ColorMatrix = matrix }
open class LightingColorFilter(val mul: Int, val add: Int) : ColorFilter() {
    fun getColorMultiply(): Int = mul
    fun getColorAdd(): Int = add
}
class PorterDuffXfermode(mode: PorterDuff.Mode) : Xfermode()
class BlendModeColorFilter(val colorValue2: Int, val modeValue2: BlendMode) : ColorFilter() {
    fun getColor(): Int = colorValue2
    fun getMode(): BlendMode = modeValue2
}
open class Shader {
    enum class TileMode { CLAMP, REPEAT, MIRROR, DECAL }
}
open class PathEffect
class CornerPathEffect(radius: Float) : PathEffect()
class DashPathEffect(intervals: FloatArray, phase: Float) : PathEffect()
class PathDashPathEffect(shape: Path, advance: Float, phase: Float, style: Style) : PathEffect() {
    enum class Style { TRANSLATE, ROTATE, MORPH }
}
class ComposePathEffect(outer: PathEffect?, inner: PathEffect?) : PathEffect()
class BitmapShader(bitmap: Bitmap, tx: Shader.TileMode, ty: Shader.TileMode) : Shader()
class LinearGradient : Shader {
    constructor(x0: Float, y0: Float, x1: Float, y1: Float, c0: Int, c1: Int, tile: Shader.TileMode) : super()
    constructor(x0: Float, y0: Float, x1: Float, y1: Float, colors: IntArray, positions: FloatArray?, tile: Shader.TileMode) : super()
}
class RadialGradient(cx: Float, cy: Float, radius: Float, colors: IntArray, positions: FloatArray?, tile: Shader.TileMode) : Shader()
class SweepGradient(cx: Float, cy: Float, colors: IntArray, positions: FloatArray?) : Shader()

enum class BlendMode {
    CLEAR, SRC, DST, SRC_OVER, DST_OVER, SRC_IN, DST_IN, SRC_OUT, DST_OUT, SRC_ATOP, DST_ATOP, XOR, PLUS,
    MODULATE, SCREEN, OVERLAY, DARKEN, LIGHTEN, COLOR_DODGE, COLOR_BURN, HARD_LIGHT, SOFT_LIGHT, DIFFERENCE,
    EXCLUSION, MULTIPLY, HUE, SATURATION, COLOR, LUMINOSITY
}
object PorterDuff {
    enum class Mode { CLEAR, SRC, DST, SRC_OVER, DST_OVER, SRC_IN, DST_IN, SRC_OUT, DST_OUT, SRC_ATOP, DST_ATOP, XOR, ADD, SCREEN, OVERLAY, DARKEN, LIGHTEN, MULTIPLY }
}

class ColorMatrix {
    var values: FloatArray = FloatArray(20)
    constructor() { values[0] = 1f; values[6] = 1f; values[12] = 1f; values[18] = 1f }
    constructor(src: FloatArray) { values = src.copyOf() }
    fun set(src: ColorMatrix) { values = src.values.copyOf() }
    fun getArray(): FloatArray = values
    fun setSaturation(sat: Float) {
        for (i in 0..19) values[i] = 0f
        val r = 0.213f; val g = 0.715f; val b = 0.072f
        val inv = 1f - sat
        values[0] = inv * r + sat; values[1] = inv * g; values[2] = inv * b
        values[5] = inv * r; values[6] = inv * g + sat; values[7] = inv * b
        values[10] = inv * r; values[11] = inv * g; values[12] = inv * b + sat
        values[18] = 1f
    }
    fun setScale(r: Float, g: Float, b: Float, a: Float) {
        for (i in 0..19) values[i] = 0f
        values[0] = r; values[6] = g; values[12] = b; values[18] = a
    }
    fun postConcat(m: ColorMatrix) { setConcat(m, this) }
    fun setConcat(a: ColorMatrix, b: ColorMatrix) {
        val out = FloatArray(20)
        for (i in 0..3) for (j in 0..4) {
            var sum = 0f
            for (k in 0..4) sum += a.values[i * 5 + k] * b.values[k * 5 + j]
            out[i * 5 + j] = sum
        }
        values = out
    }
}

open class ColorSpace(val named: Named?) {
    enum class Model {
        RGB, XYZ, LAB, CMYK;
        fun getComponentCount(): Int = when (this) { RGB -> 3; XYZ -> 3; LAB -> 3; CMYK -> 4 }
    }
    private var modelOverride: Model? = null
    internal fun setModelInternal(m: Model?) { modelOverride = m }
    open fun getModel(): Model = modelOverride ?: when (named) {
        Named.CIE_XYZ -> Model.XYZ
        Named.CIE_LAB, Named.OK_LAB -> Model.LAB
        else -> Model.RGB
    }
    enum class Named { SRGB, LINEAR_SRGB, EXTENDED_SRGB, LINEAR_EXTENDED_SRGB, DISPLAY_P3, BT709, BT2020, ADOBE_RGB, PRO_PHOTO_RGB, ACES, ACESCG, DCI_P3, CIE_XYZ, CIE_LAB, NTSC_1953, SMPTE_C, BT2020_HLG, BT2020_PQ, OK_LAB }
    open class Rgb(name2: String, primaries: FloatArray, whitePoint: FloatArray, oetf: Any?, eotf: Any?, min: Float, max: Float) : ColorSpace(Named.SRGB) {
        constructor(name2: String, primaries: FloatArray, whitePoint: FloatArray, oetf: Any?, eotf: Any?, min: Float, max: Float, tp: TransferParameters) : this(name2, primaries, whitePoint, oetf, eotf, min, max)
        class TransferParameters(val a: Float, val b: Float, val c: Float, val d: Float, val e: Float, val f: Float, val g: Float)
        fun getWhitePoint(): FloatArray = FloatArray(2) { 0.3127f }
        fun getPrimaries(): FloatArray = FloatArray(6)
        fun getTransform(): FloatArray = FloatArray(9)
        fun getTransferParameters(): TransferParameters = TransferParameters(1f, 0f, 0f, 0f, 0f, 0f, 0f)
        var oetfValue: java.util.function.DoubleUnaryOperator? = null
        var eotfValue: java.util.function.DoubleUnaryOperator? = null
        fun getOetf(): java.util.function.DoubleUnaryOperator? = oetfValue
        fun getEotf(): java.util.function.DoubleUnaryOperator? = eotfValue
    }
    private var minValueField: Float = 0f
    private var maxValueField: Float = 1f
    fun getId(): Int = named?.ordinal ?: 0
    fun getMinValue(): Float = minValueField
    fun getMaxValue(): Float = maxValueField
    fun getMinValue(component: Int): Float = minValueField
    fun getMaxValue(component: Int): Float = maxValueField
    fun setRange(min: Float, max: Float) { minValueField = min; maxValueField = max }
    fun getName(): String = named?.name ?: "unknown"
    companion object {
        @JvmField val SRGB_CS = ColorSpace(Named.SRGB)
        @JvmField val LINEAR_SRGB_CS = ColorSpace(Named.LINEAR_SRGB)
        @JvmField val EXTENDED_SRGB_CS = ColorSpace(Named.EXTENDED_SRGB)
        @JvmField val DISPLAY_P3_CS = ColorSpace(Named.DISPLAY_P3)
        @JvmField val BT709_CS = ColorSpace(Named.BT709)
        @JvmField val BT2020_CS = ColorSpace(Named.BT2020)
        @JvmField val ADOBE_RGB_CS = ColorSpace(Named.ADOBE_RGB)
        @JvmField val PRO_PHOTO_RGB_CS = ColorSpace(Named.PRO_PHOTO_RGB)
        @JvmField val ACES_CS = ColorSpace(Named.ACES)
        @JvmField val ACESCG_CS = ColorSpace(Named.ACESCG)
        @JvmField val DCI_P3_CS = ColorSpace(Named.DCI_P3)
        @JvmField val CIE_XYZ_CS = ColorSpace(Named.CIE_XYZ)
        @JvmField val CIE_LAB_CS = ColorSpace(Named.CIE_LAB)
        @JvmStatic fun get(named: Named): ColorSpace = ColorSpace(named)
    }
}

class Matrix {
    val values: FloatArray = FloatArray(9)
    constructor() { reset() }
    constructor(src: Matrix) : this() { setValues(src.values) }
    fun reset() { values.fill(0f); values[0] = 1f; values[4] = 1f; values[8] = 1f }
    fun setValues(v: FloatArray) { for (i in 0..8) values[i] = v[i] }
    fun getValues(v: FloatArray) { for (i in 0..8) v[i] = values[i] }
    fun set(src: Matrix) { setValues(src.values) }
    fun setTranslate(dx: Float, dy: Float) { reset(); values[2] = dx; values[5] = dy }
    fun setScale(sx: Float, sy: Float, px: Float, py: Float) { setScale(sx, sy) }
    fun setScale(sx: Float, sy: Float) { reset(); values[0] = sx; values[4] = sy }
    enum class ScaleToFit { CENTER, START, END, FILL }
    fun setRectToRect(src: RectF?, dst: RectF?, stf: ScaleToFit?): Boolean {
        if (src == null || dst == null) return false
        val sw = src.width(); val sh = src.height()
        if (sw == 0f || sh == 0f) { reset(); return false }
        val sx = dst.width() / sw; val sy = dst.height() / sh
        reset()
        when (stf) {
            ScaleToFit.FILL -> { values[0] = sx; values[4] = sy; values[2] = dst.left - src.left * sx; values[5] = dst.top - src.top * sy }
            else -> {
                val sc = minOf(sx, sy); values[0] = sc; values[4] = sc
                val dx = dst.left - src.left * sc; val dy = dst.top - src.top * sc
                values[2] = dx + if (stf == ScaleToFit.CENTER) (dst.width() - sw * sc) / 2f else if (stf == ScaleToFit.END) (dst.width() - sw * sc) else 0f
                values[5] = dy + if (stf == ScaleToFit.CENTER) (dst.height() - sh * sc) / 2f else if (stf == ScaleToFit.END) (dst.height() - sh * sc) else 0f
            }
        }
        return true
    }
    fun setRotate(degrees: Float) {
        reset()
        val r = degrees * kotlin.math.PI.toFloat() / 180f
        val c = kotlin.math.cos(r); val sn = kotlin.math.sin(r)
        values[0] = c; values[1] = -sn; values[3] = sn; values[4] = c
    }
    fun setRotate(degrees: Float, px: Float, py: Float) {
        setRotate(degrees)
        values[2] = px - (values[0] * px + values[1] * py)
        values[5] = py - (values[3] * px + values[4] * py)
    }
    private fun mulInto(a: FloatArray, b: FloatArray, out: FloatArray) {
        for (i in 0..2) for (j in 0..2) {
            out[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j]
        }
    }
    private fun concatSelf(a: FloatArray) {
        val out = FloatArray(9)
        mulInto(a, values, out)
        setValues(out)
    }
    fun preTranslate(dx: Float, dy: Float): Boolean {
        concatSelf(floatArrayOf(1f, 0f, dx, 0f, 1f, dy, 0f, 0f, 1f)); return true
    }
    fun postTranslate(dx: Float, dy: Float): Boolean {
        val out = FloatArray(9); mulInto(values, floatArrayOf(1f, 0f, dx, 0f, 1f, dy, 0f, 0f, 1f), out); setValues(out); return true
    }
    fun preScale(sx: Float, sy: Float): Boolean { concatSelf(floatArrayOf(sx, 0f, 0f, 0f, sy, 0f, 0f, 0f, 1f)); return true }
    fun postScale(sx: Float, sy: Float): Boolean { val out = FloatArray(9); mulInto(values, floatArrayOf(sx, 0f, 0f, 0f, sy, 0f, 0f, 0f, 1f), out); setValues(out); return true }
    fun postScale(sx: Float, sy: Float, px: Float, py: Float): Boolean {
        postTranslate(px, py); postScale(sx, sy); postTranslate(-px, -py); return true
    }
    fun preRotate(degrees: Float): Boolean {
        val r = degrees * kotlin.math.PI.toFloat() / 180f
        val c = kotlin.math.cos(r); val sn = kotlin.math.sin(r)
        concatSelf(floatArrayOf(c, -sn, 0f, sn, c, 0f, 0f, 0f, 1f)); return true
    }
    fun postRotate(degrees: Float): Boolean {
        val r = degrees * kotlin.math.PI.toFloat() / 180f
        val c = kotlin.math.cos(r); val sn = kotlin.math.sin(r)
        val out = FloatArray(9); mulInto(values, floatArrayOf(c, -sn, 0f, sn, c, 0f, 0f, 0f, 1f), out); setValues(out); return true
    }
    fun postRotate(degrees: Float, px: Float, py: Float): Boolean {
        postTranslate(px, py); postRotate(degrees); postTranslate(-px, -py); return true
    }
    fun preConcat(m: Matrix): Boolean { concatSelf(m.values.copyOf()); return true }
    fun postConcat(m: Matrix): Boolean { val out = FloatArray(9); mulInto(values, m.values, out); setValues(out); return true }
    fun mapPoints(pts: FloatArray) {
        var i = 0
        while (i + 1 < pts.size) {
            val x = pts[i]; val y = pts[i + 1]
            pts[i] = values[0] * x + values[1] * y + values[2]
            pts[i + 1] = values[3] * x + values[4] * y + values[5]
            i += 2
        }
    }
    fun mapVectors(pts: FloatArray) {
        var i = 0
        while (i + 1 < pts.size) {
            val x = pts[i]; val y = pts[i + 1]
            pts[i] = values[0] * x + values[1] * y
            pts[i + 1] = values[3] * x + values[4] * y
            i += 2
        }
    }
    fun mapRect(rect: RectF): Boolean {
        val xs = floatArrayOf(rect.left, rect.top, rect.right, rect.top, rect.left, rect.bottom, rect.right, rect.bottom)
        mapPoints(xs)
        rect.left = minOf(xs[0], xs[2], xs[4], xs[6]); rect.top = minOf(xs[1], xs[3], xs[5], xs[7])
        rect.right = maxOf(xs[0], xs[2], xs[4], xs[6]); rect.bottom = maxOf(xs[1], xs[3], xs[5], xs[7])
        return true
    }
    fun invert(out: Matrix): Boolean {
        val a = values
        val det = a[0] * (a[4] * a[8] - a[5] * a[7]) - a[1] * (a[3] * a[8] - a[5] * a[6]) + a[2] * (a[3] * a[7] - a[4] * a[6])
        if (det == 0f) return false
        val inv = FloatArray(9)
        inv[0] = (a[4] * a[8] - a[5] * a[7]) / det
        inv[1] = (a[2] * a[7] - a[1] * a[8]) / det
        inv[2] = (a[1] * a[5] - a[2] * a[4]) / det
        inv[3] = (a[5] * a[6] - a[3] * a[8]) / det
        inv[4] = (a[0] * a[8] - a[2] * a[6]) / det
        inv[5] = (a[2] * a[3] - a[0] * a[5]) / det
        inv[6] = (a[3] * a[7] - a[4] * a[6]) / det
        inv[7] = (a[1] * a[6] - a[0] * a[7]) / det
        inv[8] = (a[0] * a[4] - a[1] * a[3]) / det
        out.setValues(inv)
        return true
    }
    fun isIdentity(): Boolean = values[0] == 1f && values[4] == 1f && values[8] == 1f && values[2] == 0f && values[5] == 0f
}

class Path {
    enum class Direction { CW, CCW }
    enum class FillType { WINDING, EVEN_ODD, INVERSE_WINDING, INVERSE_EVEN_ODD }
    enum class Op { DIFFERENCE, INTERSECT, UNION, XOR, REVERSE_DIFFERENCE }
    private var mFillType: FillType = FillType.WINDING
    var isEmptyFlag: Boolean = true
    private var boundsInit: Boolean = false
    var bounds: RectF = RectF(0f, 0f, 0f, 0f)
    val ops = ArrayList<PathOp>()

    class PathOp(val kind: Int, val a: Float, val b: Float, val c: Float, val d: Float)

    fun reset() { ops.clear(); isEmptyFlag = true; boundsInit = false; bounds = RectF(0f, 0f, 0f, 0f) }
    fun rewind() { reset() }
    fun setFillType(t: FillType) { mFillType = t }
    fun getFillType(): FillType = mFillType
    fun isConvex(): Boolean = isEmptyFlag || (ops.all { it.kind == 0 || it.kind == 1 || it.kind == 4 } && ops.size <= 5)
    fun isEmpty(): Boolean = isEmptyFlag
    fun moveTo(x: Float, y: Float) { ops.add(PathOp(0, x, y, 0f, 0f)); isEmptyFlag = false; expand(x, y) }
    fun rMoveTo(dx: Float, dy: Float) { moveTo(lastX() + dx, lastY() + dy) }
    fun lineTo(x: Float, y: Float) { ops.add(PathOp(1, x, y, 0f, 0f)); isEmptyFlag = false; expand(x, y) }
    fun rLineTo(dx: Float, dy: Float) { lineTo(lastX() + dx, lastY() + dy) }
    fun quadTo(x1: Float, y1: Float, x2: Float, y2: Float) { ops.add(PathOp(2, x1, y1, x2, y2)); isEmptyFlag = false; expand(x1, y1); expand(x2, y2) }
    fun rQuadTo(dx1: Float, dy1: Float, dx2: Float, dy2: Float) { quadTo(lastX() + dx1, lastY() + dy1, lastX() + dx2, lastY() + dy2) }
    fun cubicTo(x1: Float, y1: Float, x2: Float, y2: Float, x3: Float, y3: Float) {
        ops.add(PathOp(3, x1, y1, x2, y2)); ops.add(PathOp(3, x3, y3, x3, y3)); isEmptyFlag = false
        expand(x1, y1); expand(x2, y2); expand(x3, y3)
    }
    fun rCubicTo(dx1: Float, dy1: Float, dx2: Float, dy2: Float, dx3: Float, dy3: Float) {
        val x = lastX(); val y = lastY()
        cubicTo(x + dx1, y + dy1, x + dx2, y + dy2, x + dx3, y + dy3)
    }
    fun close() { ops.add(PathOp(4, 0f, 0f, 0f, 0f)) }
    fun addRect(l: Float, t: Float, r: Float, b: Float, dir: Direction) { ops.add(PathOp(5, l, t, r, b)); isEmptyFlag = false; expand(l, t); expand(r, b) }
    fun addRect(rect: RectF, dir: Direction) { addRect(rect.left, rect.top, rect.right, rect.bottom, dir) }
    fun addOval(oval: RectF, dir: Direction) { ops.add(PathOp(6, oval.left, oval.top, oval.right, oval.bottom)); isEmptyFlag = false; expand(oval.left, oval.top); expand(oval.right, oval.bottom) }
    fun addRoundRect(rect: RectF, rx: Float, ry: Float, dir: Direction) { addRect(rect.left, rect.top, rect.right, rect.bottom, dir) }
    fun addRoundRect(rect: RectF, radii: FloatArray, dir: Direction) { addRect(rect.left, rect.top, rect.right, rect.bottom, dir) }
    fun addRoundRect(l: Float, t: Float, r: Float, b: Float, rx: Float, ry: Float, dir: Direction) { addRect(l, t, r, b, dir) }
    fun addRoundRect(l: Float, t: Float, r: Float, b: Float, radii: FloatArray, dir: Direction) { addRect(l, t, r, b, dir) }
    fun addRRect(rrect: RectF, dir: Direction) { addRect(rrect.left, rrect.top, rrect.right, rrect.bottom, dir) }
    fun offset(dx: Float, dy: Float) { for (o in ops) { } ; bounds.left += dx; bounds.right += dx; bounds.top += dy; bounds.bottom += dy }
    fun addArc(oval: RectF, startAngle: Float, sweepAngle: Float) { addOval(oval, Direction.CW) }
    fun arcTo(oval: RectF, startAngle: Float, sweepAngle: Float, forceMoveTo: Boolean) { addArc(oval, startAngle, sweepAngle) }
    fun addPath(path: Path, dx: Float, dy: Float) { for (o in path.ops) ops.add(o) }
    fun addPath(path: Path, matrix: Matrix) { addPath(path, 0f, 0f) }
    fun addPath(path: Path) { addPath(path, 0f, 0f) }
    fun set(src: Path) { ops.clear(); for (o in src.ops) ops.add(o); isEmptyFlag = src.isEmptyFlag; boundsInit = src.boundsInit; bounds = RectF(src.bounds.left, src.bounds.top, src.bounds.right, src.bounds.bottom); mFillType = src.mFillType }
    fun op(other: Path, op: Op): Boolean {
        val out = Path()
        val ok = opInto(this, other, out, op)
        if (ok) set(out)
        return ok
    }
    /** Set this path to the result of applying [op] to [path1] and [path2]. */
    fun op(path1: Path, path2: Path, op: Op): Boolean {
        val out = Path()
        val ok = opInto(path1, path2, out, op)
        if (ok) set(out)
        return ok
    }
    private fun opInto(path1: Path, path2: Path, dst: Path, op: Op): Boolean {
        // Bounds-level boolean approximation: union/intersect/difference/xor
        // operate on the axis-aligned bounds; identical inputs short-circuit.
        val a = path1.bounds; val b = path2.bounds
        val out = RectF()
        when (op) {
            Op.UNION -> {
                if (path1.isEmptyFlag) { out.set(b); }
                else if (path2.isEmptyFlag) { out.set(a); }
                else { out.left = minOf(a.left, b.left); out.top = minOf(a.top, b.top); out.right = maxOf(a.right, b.right); out.bottom = maxOf(a.bottom, b.bottom) }
            }
            Op.INTERSECT -> {
                out.left = maxOf(a.left, b.left); out.top = maxOf(a.top, b.top)
                out.right = minOf(a.right, b.right); out.bottom = minOf(a.bottom, b.bottom)
                if (out.right <= out.left || out.bottom <= out.top) return false
            }
            Op.DIFFERENCE, Op.REVERSE_DIFFERENCE, Op.XOR -> {
                if (path1.isEmptyFlag || path2.isEmptyFlag) { out.set(if (op == Op.REVERSE_DIFFERENCE) a else b); }
                else { out.left = minOf(a.left, b.left); out.top = minOf(a.top, b.top); out.right = maxOf(a.right, b.right); out.bottom = maxOf(a.bottom, b.bottom) }
            }
        }
        dst.reset()
        dst.addRect(out, Direction.CW)
        return true
    }
    fun transform(matrix: Matrix) {
        for (o in ops) { transformOp(matrix, o) }
        val pts = floatArrayOf(bounds.left, bounds.top, bounds.right, bounds.bottom)
        matrix.mapPoints(pts)
        bounds.left = minOf(pts[0], pts[2]); bounds.top = minOf(pts[1], pts[3])
        bounds.right = maxOf(pts[0], pts[2]); bounds.bottom = maxOf(pts[1], pts[3])
    }
    fun transform(matrix: Matrix, dst: Path) { dst.set(this); dst.transform(matrix) }
    private fun transformOp(matrix: Matrix, o: PathOp) {
        // PathOp fields are immutable; rebuild the list entry via reflection-free
        // replacement: transform in place through a mutable holder is avoided by
        // storing new ops on a temp list (see transform()).
        val pts = floatArrayOf(o.a, o.b, o.c, o.d)
        matrix.mapPoints(pts)
        val idx = ops.indexOf(o)
        if (idx >= 0) ops[idx] = PathOp(o.kind, pts[0], pts[1], pts[2], pts[3])
    }
    fun arcTo(oval: RectF, startAngle: Float, sweepAngle: Float) { addArc(oval, startAngle, sweepAngle) }
    fun computeBounds(bounds: RectF, exact: Boolean) {
        bounds.left = this.bounds.left; bounds.top = this.bounds.top; bounds.right = this.bounds.right; bounds.bottom = this.bounds.bottom
    }
    fun computeBounds(out: Rect, exact: Boolean) {
        out.set(this.bounds.left.toInt(), this.bounds.top.toInt(), this.bounds.right.toInt(), this.bounds.bottom.toInt())
    }
    private fun lastX(): Float = if (ops.isEmpty()) 0f else ops.get(ops.size - 1).a
    private fun lastY(): Float = if (ops.isEmpty()) 0f else ops.get(ops.size - 1).b
    private fun expand(x: Float, y: Float) {
        if (!boundsInit) { bounds.left = x; bounds.top = y; bounds.right = x; bounds.bottom = y; boundsInit = true; return }
        bounds.left = minOf(bounds.left, x); bounds.top = minOf(bounds.top, y)
        bounds.right = maxOf(bounds.right, x); bounds.bottom = maxOf(bounds.bottom, y)
    }
}

class PathMeasure(path: Path?, forceClosed: Boolean) {
    constructor() : this(null, false)
    private var pathValue: Path? = path
    private var length: Float = 0f
    init { if (path != null) setPath(path, forceClosed) }
    fun setPath(path: Path, forceClosed: Boolean) {
        pathValue = path
        var x = 0f; var y = 0f; var len = 0f
        for (o in path.ops) {
            when (o.kind) {
                0, 1 -> { len += kotlin.math.sqrt((o.a - x) * (o.a - x) + (o.b - y) * (o.b - y)); x = o.a; y = o.b }
            }
        }
        length = len
    }
    fun getLength(): Float = length
    fun getPosTan(distance: Float, pos: FloatArray?, tan: FloatArray?): Boolean { if (pos != null) { pos[0] = distance; pos[1] = 0f }; if (tan != null) { tan[0] = 1f; tan[1] = 0f }; return true }
    fun getSegment(startD: Float, stopD: Float, dst: Path, startWithMoveTo: Boolean): Boolean {
        val total = length
        if (total <= 0f) return false
        var start = startD; var stop = stopD
        if (start < 0f) start = 0f
        if (stop > total) stop = total
        if (stop < start) { val t = start; start = stop; stop = t }
        if (stop <= start) return false
        // Walk the recorded line segments (kind 0/1) and emit the portion
        // between startD and stopD, interpolating the endpoints.
        var x = 0f; var y = 0f; var dist = 0f
        var started = false
        val pv = pathValue ?: return false
        for (o in pv.ops) {
            if (o.kind != 0 && o.kind != 1) continue
            val nx = o.a; val ny = o.b
            val seg = kotlin.math.sqrt((nx - x) * (nx - x) + (ny - y) * (ny - y))
            if (seg > 0f && dist + seg >= start && dist <= stop) {
                val t0 = if (seg > 0f) ((start - dist) / seg).coerceIn(0f, 1f) else 0f
                val t1 = if (seg > 0f) ((stop - dist) / seg).coerceIn(0f, 1f) else 0f
                val sx = x + (nx - x) * t0; val sy = y + (ny - y) * t0
                val ex = x + (nx - x) * t1; val ey = y + (ny - y) * t1
                if (!started) {
                    if (startWithMoveTo) dst.moveTo(sx, sy)
                    else dst.lineTo(sx, sy)
                    started = true
                }
                if (o.kind == 1 || t0 > 0f) dst.lineTo(ex, ey)
            }
            dist += seg; x = nx; y = ny
            if (dist > stop) break
        }
        return started
    }
}

class Picture {
    var width: Int = 0
    var height: Int = 0
    private var recorded: Canvas? = null
    private var commands: ArrayList<DrawCommand> = ArrayList()
    private var recordingDone: Boolean = false
    fun beginRecording(w: Int, h: Int): Canvas {
        width = w; height = h
        val c = Canvas()
        c.canvasWidth = w; c.canvasHeight = h
        val node = android.graphics.RenderNode("picture")
        c.recordTarget = node
        recorded = c
        return c
    }
    fun endRecording() { recordingDone = true }
    fun isRecordingDone(): Boolean = recordingDone
    fun draw(canvas: Canvas) {
        val src = recorded ?: return
        // Replay the recorded display list through the target canvas.
        for (c in src.recordTarget?.commands ?: emptyList()) {
            when (c.kind) {
                0 -> canvas.drawRect(c.l, c.t, c.r, c.b, Paint().also { it.setColor(c.color) })
                1 -> canvas.drawLine(c.l, c.t, c.r, c.b, Paint().also { it.setColor(c.color); it.setStrokeWidth(c.stroke) })
                2 -> canvas.drawCircle(c.l, c.t, c.r, Paint().also { it.setColor(c.color) })
                3 -> canvas.drawText(c.text, c.l, c.t, Paint().also { it.setColor(c.color); it.setTextSize(c.size) })
            }
        }
    }
}

class Outline {
    var alphaValue: Float = 1f
    var radiusValue: Float = 0f
    var rectValue: Rect? = null
    var pathValue: Path? = null
    var roundValue: Boolean = false
    fun setAlpha(a: Float) { alphaValue = a }
    fun getAlpha(): Float = alphaValue
    fun setRoundRect(l: Int, t: Int, r: Int, b: Int, radius: Float) { rectValue = Rect(l, t, r, b); radiusValue = radius; roundValue = true; pathValue = null }
    fun setRoundRect(r: Rect, radius: Float) { rectValue = Rect(r); radiusValue = radius; roundValue = true; pathValue = null }
    fun setOval(l: Int, t: Int, r: Int, b: Int) { rectValue = Rect(l, t, r, b); radiusValue = -1f; roundValue = false; pathValue = null }
    fun setRect(l: Int, t: Int, r: Int, b: Int) { rectValue = Rect(l, t, r, b); radiusValue = 0f; roundValue = false; pathValue = null }
    fun setPath(path: Path) { pathValue = path; rectValue = null }
    fun setConvexPath(path: Path) { setPath(path) }
    fun set(other: Outline) { alphaValue = other.alphaValue; radiusValue = other.radiusValue; rectValue = other.rectValue?.let { Rect(it) }; pathValue = other.pathValue; roundValue = other.roundValue }
    fun setEmpty() { rectValue = null; pathValue = null; radiusValue = 0f; alphaValue = 1f; roundValue = false }
    fun canClip(): Boolean = rectValue != null || pathValue != null
    fun isEmpty(): Boolean = rectValue == null && pathValue == null
    fun getRect(out: Rect): Boolean { val r = rectValue ?: return false; out.set(r.left, r.top, r.right, r.bottom); return true }
    fun getRadius(): Float = radiusValue
}

class RenderEffect {
    companion object {
        @JvmStatic fun createBlurEffect(radiusX: Float, radiusY: Float, input: RenderEffect?, edgeTreatment: Any?): RenderEffect = RenderEffect()
        @JvmStatic fun createOffsetEffect(offsetX: Float, offsetY: Float): RenderEffect = RenderEffect()
        @JvmStatic fun createOffsetEffect(offsetX: Float, offsetY: Float, input: RenderEffect?): RenderEffect = RenderEffect()
    }
}

class Typeface {
    var styleValue: Int = 0
    var weightValue: Int = 400
    var instance: Typeface? = null
    fun getStyle(): Int = styleValue
    fun getWeight(): Int = weightValue
    fun isBold(): Boolean = (styleValue and 1) != 0
    fun isItalic(): Boolean = (styleValue and 2) != 0
    override fun equals(other: Any?): Boolean = other is Typeface && other.styleValue == styleValue && other.weightValue == weightValue
    override fun hashCode(): Int = styleValue * 31 + weightValue
    class CustomFallbackBuilder(family: android.graphics.fonts.FontFamily?) {
        fun setStyle(style: android.graphics.fonts.FontStyle?): CustomFallbackBuilder = this
        fun setStyle(style: android.graphics.fonts.FontStyle?, weight: Int, italic: Boolean): CustomFallbackBuilder = this
        fun build(): Typeface = Typeface()
    }
    class Builder(family: Typeface?) {
        fun setWeight(w: Int): Builder { return this }
        fun setItalic(i: Boolean): Builder { return this }
        fun setFallback(f: Typeface?): Builder { return this }
        fun build(): Typeface = Typeface()
    }
    companion object {
        @JvmField val DEFAULT = Typeface()
        @JvmField val DEFAULT_BOLD = Typeface()
        @JvmField val SANS_SERIF = Typeface()
        @JvmField val SERIF = Typeface()
        @JvmField val MONOSPACE = Typeface()
        const val NORMAL = 0
        const val BOLD = 1
        const val ITALIC = 2
        const val BOLD_ITALIC = 3
        @JvmStatic fun create(family: String?, style: Int): Typeface = Typeface()
        @JvmStatic fun create(family: Typeface?, style: Int): Typeface = Typeface()
        @JvmStatic fun create(family: Typeface?, style: Int, italic: Boolean): Typeface = Typeface()
        @JvmStatic fun defaultFromStyle(style: Int): Typeface = Typeface()
        @JvmStatic fun createFromAsset(assets: android.content.res.AssetManager?, path: String?): Typeface = Typeface()
        @JvmStatic fun createFromFile(path: String?): Typeface = Typeface()
        @JvmStatic fun createFromFile(file: java.io.File?): Typeface = Typeface()
        @JvmStatic fun createFromResourcesFontFile(res: android.content.res.Resources?, id: Int, path: String?, style: Int): Typeface = Typeface()
    }
}

enum class BitmapConfig { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }
class Bitmap {
    var widthValue: Int = 0
    var heightValue: Int = 0
    var configValue: Config = Config.ARGB_8888
    var recycledValue: Boolean = false
    val pixels: IntArray
    constructor(w: Int, h: Int, cfg: Config) {
        widthValue = w; heightValue = h; configValue = cfg
        pixels = IntArray(w * h)
    }
    constructor(w: Int, h: Int, cfg: Config, px: IntArray) {
        widthValue = w; heightValue = h; configValue = cfg
        pixels = px
    }
    fun getWidth(): Int = widthValue
    fun getHeight(): Int = heightValue
    fun getConfig(): Config = configValue
    fun getColorSpace(): ColorSpace = ColorSpace.SRGB_CS
    fun hasAlpha(): Boolean = true
    fun getColor(x: Int, y: Int): Int = if (x in 0 until widthValue && y in 0 until heightValue) pixels[y * widthValue + x] else 0
    var densityValue: Int = 160
    var prepared: Boolean = false
    fun prepareToDraw() { prepared = true }
    fun recycle() { recycledValue = true }
    fun isRecycled(): Boolean = recycledValue
    fun getRowBytes(): Int = widthValue * 4
    fun getByteCount(): Int = widthValue * heightValue * 4
    fun getAllocationByteCount(): Int = getByteCount()
    fun isMutable(): Boolean = true
    fun setDensity(d: Int) { densityValue = d }
    fun getDensity(): Int = densityValue
    fun copy(cfg: Config, mutable: Boolean): Bitmap { val out = Bitmap(widthValue, heightValue, cfg); for (i in pixels.indices) if (i < out.pixels.size) out.pixels[i] = pixels[i]; return out }
    fun getPixels(pixels: IntArray, offset: Int, stride: Int, x: Int, y: Int, width: Int, height: Int) {
        for (yy in 0 until height) for (xx in 0 until width) {
            val sx = x + xx; val sy = y + yy
            val v = if (sx in 0 until widthValue && sy in 0 until heightValue) this.pixels[sy * widthValue + sx] else 0
            val di = offset + yy * stride + xx
            if (di in pixels.indices) pixels[di] = v
        }
    }
    fun setPixels(pixels: IntArray, offset: Int, stride: Int, x: Int, y: Int, width: Int, height: Int) {
        for (yy in 0 until height) for (xx in 0 until width) {
            val sx = x + xx; val sy = y + yy
            val di = offset + yy * stride + xx
            if (sx in 0 until widthValue && sy in 0 until heightValue && di in pixels.indices) this.pixels[sy * widthValue + sx] = pixels[di]
        }
    }
    fun eraseColor(c: Int) { pixels.fill(c) }
    fun setPixel(x: Int, y: Int, c: Int) { if (x in 0 until widthValue && y in 0 until heightValue) pixels[y * widthValue + x] = c }
    fun getPixel(x: Int, y: Int): Int = if (x in 0 until widthValue && y in 0 until heightValue) pixels[y * widthValue + x] else 0
    fun compress(format: CompressFormat, quality: Int, stream: java.io.OutputStream?): Boolean {
        if (stream == null) return false
        val bytes = nativeCompressPng(pixels, widthValue, heightValue)
        return try { stream.write(bytes); stream.flush(); true } catch (e: Throwable) { false }
    }
    enum class CompressFormat { JPEG, PNG, WEBP, WEBP_LOSSY, WEBP_LOSSLESS }

    enum class Config { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }
    companion object {
        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, config)
        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, config)
        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int): Bitmap {
            val px = IntArray(w * h)
            val sw = src.widthValue; val sh = src.heightValue
            for (yy in 0 until h) {
                val sy = y + yy
                if (sy < 0 || sy >= sh) continue
                for (xx in 0 until w) {
                    val sx = x + xx
                    if (sx < 0 || sx >= sw) continue
                    px[yy * w + xx] = src.pixels[sy * sw + sx]
                }
            }
            return Bitmap(w, h, src.configValue, px)
        }
        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int, m: Matrix?, filter: Boolean): Bitmap = createBitmap(src, x, y, w, h)
        @JvmStatic external fun nativeScaleBitmap(pixels: IntArray, w: Int, h: Int, dw: Int, dh: Int): IntArray
        @JvmStatic external fun nativeCompressPng(pixels: IntArray, width: Int, height: Int): ByteArray
        @JvmStatic fun createScaledBitmap(src: Bitmap, dstWidth: Int, dstHeight: Int, filter: Boolean): Bitmap {
            if (src.widthValue == dstWidth && src.heightValue == dstHeight) return src
            val px = nativeScaleBitmap(src.pixels, src.widthValue, src.heightValue, dstWidth, dstHeight)
            return Bitmap(dstWidth, dstHeight, src.configValue, px)
        }
        @JvmStatic fun createBitmap(colors: IntArray, width: Int, height: Int, config: Config): Bitmap {
            val b = Bitmap(width, height, config); for (i in 0 until minOf(width * height, colors.size)) b.pixels[i] = colors[i]; return b
        }
        @JvmStatic fun createBitmap(colors: IntArray, offset: Int, stride: Int, width: Int, height: Int, config: Config): Bitmap {
            val b = Bitmap(width, height, config)
            for (y in 0 until height) for (x in 0 until width) b.setPixel(x, y, colors[offset + y * stride + x])
            return b
        }
        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, config)
        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, config)
    }
}

class Rect {
    var left: Int = 0
    var top: Int = 0
    var right: Int = 0
    var bottom: Int = 0
    constructor() { }
    constructor(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
    constructor(src: Rect) { left = src.left; top = src.top; right = src.right; bottom = src.bottom }
    fun set(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
    fun set(src: Rect) { left = src.left; top = src.top; right = src.right; bottom = src.bottom }
    val width: Int get() = right - left
    val height: Int get() = bottom - top
    fun width(): Int = right - left
    fun height(): Int = bottom - top
    fun exactCenterX(): Float = (left + right) * 0.5f
    fun exactCenterY(): Float = (top + bottom) * 0.5f
    fun isEmpty(): Boolean = left >= right || top >= bottom
    fun contains(x: Int, y: Int): Boolean = x >= left && x < right && y >= top && y < bottom
    fun contains(r: Rect): Boolean = r.left >= left && r.right <= right && r.top >= top && r.bottom <= bottom
    fun intersect(r: Rect): Boolean {
        if (left < r.right && r.left < right && top < r.bottom && r.top < bottom) {
            if (left < r.left) left = r.left
            if (top < r.top) top = r.top
            if (right > r.right) right = r.right
            if (bottom > r.bottom) bottom = r.bottom
            return true
        }
        return false
    }
    fun intersect(l: Int, t: Int, r: Int, b: Int): Boolean {
        if (left < r && l < right && top < b && t < bottom) {
            if (left < l) left = l
            if (top < t) top = t
            if (right > r) right = r
            if (bottom > b) bottom = b
            return true
        }
        return false
    }
    fun intersects(l: Int, t: Int, r: Int, b: Int): Boolean = left < r && l < right && top < b && t < bottom
    fun intersects(r: Rect): Boolean = left < r.right && r.left < right && top < r.bottom && r.top < bottom
    fun union(r: Rect) {
        if (left > r.left) left = r.left
        if (top > r.top) top = r.top
        if (right < r.right) right = r.right
        if (bottom < r.bottom) bottom = r.bottom
    }
    fun union(l: Int, t: Int, r: Int, b: Int) {
        if (left > l) left = l
        if (top > t) top = t
        if (right < r) right = r
        if (bottom < b) bottom = b
    }
    fun offsetTo(left2: Int, top2: Int) { right += left2 - left; bottom += top2 - top; left = left2; top = top2 }
    fun sort() {
        if (left > right) { val t = left; left = right; right = t }
        if (top > bottom) { val t = top; top = bottom; bottom = t }
    }
    fun offset(dx: Int, dy: Int) { left += dx; right += dx; top += dy; bottom += dy }
    fun inset(dx: Int, dy: Int) { left += dx; right -= dx; top += dy; bottom -= dy }
    fun setEmpty() { left = 0; top = 0; right = 0; bottom = 0 }
    fun centerX(): Int = (left + right) shr 1
    fun centerY(): Int = (top + bottom) shr 1
    fun setIntersect(a: Rect, b: Rect): Boolean {
        if (a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom) {
            left = maxOf(a.left, b.left); top = maxOf(a.top, b.top)
            right = minOf(a.right, b.right); bottom = minOf(a.bottom, b.bottom)
            return true
        }
        return false
    }
    override fun equals(other: Any?): Boolean = other is Rect && other.left == left && other.top == top && other.right == right && other.bottom == bottom
    override fun hashCode(): Int = ((left * 31 + top) * 31 + right) * 31 + bottom
    override fun toString(): String = "Rect($left, $top - $right, $bottom)"
}

class RectF {
    var left: Float = 0f
    var top: Float = 0f
    var right: Float = 0f
    var bottom: Float = 0f
    constructor() { }
    constructor(l: Float, t: Float, r: Float, b: Float) { left = l; top = t; right = r; bottom = b }
    constructor(src: RectF) { left = src.left; top = src.top; right = src.right; bottom = src.bottom }
    constructor(src: Rect) { left = src.left.toFloat(); top = src.top.toFloat(); right = src.right.toFloat(); bottom = src.bottom.toFloat() }
    fun set(l: Float, t: Float, r: Float, b: Float) { left = l; top = t; right = r; bottom = b }
    fun set(src: RectF) { left = src.left; top = src.top; right = src.right; bottom = src.bottom }
    fun set(src: Rect) { left = src.left.toFloat(); top = src.top.toFloat(); right = src.right.toFloat(); bottom = src.bottom.toFloat() }
    fun setEmpty() { left = 0f; top = 0f; right = 0f; bottom = 0f }
    fun width(): Float = right - left
    fun height(): Float = bottom - top
    fun isEmpty(): Boolean = left >= right || top >= bottom
    fun centerX(): Float = (left + right) * 0.5f
    fun centerY(): Float = (top + bottom) * 0.5f
    fun offset(dx: Float, dy: Float) { left += dx; right += dx; top += dy; bottom += dy }
    fun inset(dx: Float, dy: Float) { left += dx; right -= dx; top += dy; bottom -= dy }
    fun intersects(l: Float, t: Float, r: Float, b: Float): Boolean = left < r && l < right && top < b && t < bottom
    fun intersects(r: RectF): Boolean = left < r.right && r.left < right && top < r.bottom && r.top < bottom
    fun intersect(r: RectF): Boolean {
        if (left < r.right && r.left < right && top < r.bottom && r.top < bottom) {
            if (left < r.left) left = r.left
            if (top < r.top) top = r.top
            if (right > r.right) right = r.right
            if (bottom > r.bottom) bottom = r.bottom
            return true
        }
        return false
    }
    fun union(r: RectF) {
        if (left > r.left) left = r.left
        if (top > r.top) top = r.top
        if (right < r.right) right = r.right
        if (bottom < r.bottom) bottom = r.bottom
    }
    override fun equals(other: Any?): Boolean = other is RectF && other.left == left && other.top == top && other.right == right && other.bottom == bottom
    override fun hashCode(): Int = ((left.hashCode() * 31 + top.hashCode()) * 31 + right.hashCode()) * 31 + bottom.hashCode()
    fun round(out: Rect) { out.set(left.toInt(), top.toInt(), right.toInt(), bottom.toInt()) }
    override fun toString(): String = "RectF($left, $top, $right, $bottom)"
}

class Point {
    var x: Int = 0; var y: Int = 0
    constructor() { }
    constructor(x: Int, y: Int) { this.x = x; this.y = y }
}
class PointF {
    var x: Float = 0f; var y: Float = 0f
    constructor() { }
    constructor(x: Float, y: Float) { this.x = x; this.y = y }
    fun set(x: Float, y: Float) { this.x = x; this.y = y }
    fun set(p: PointF) { x = p.x; y = p.y }
    fun length(): Float = kotlin.math.sqrt(x * x + y * y)
    fun offset(dx: Float, dy: Float) { x += dx; y += dy }
    override fun equals(other: Any?): Boolean = other is PointF && other.x == x && other.y == y
    override fun hashCode(): Int = x.hashCode() * 31 + y.hashCode()
    override fun toString(): String = "PointF($x, $y)"
}

class Region {
    private var boundsValue: Rect = Rect()
    private var emptyValue: Boolean = true
    constructor() { }
    constructor(l: Int, t: Int, r: Int, b: Int) { set(l, t, r, b) }
    constructor(rect: Rect) { set(rect) }
    constructor(region: Region) { set(region) }
    enum class Op { DIFFERENCE, INTERSECT, UNION, XOR, REVERSE_DIFFERENCE, REPLACE }
    fun set(l: Int, t: Int, r: Int, b: Int): Boolean {
        if (l < r && t < b) { boundsValue.set(l, t, r, b); emptyValue = false } else { boundsValue.setEmpty(); emptyValue = true }
        return true
    }
    fun set(rect: Rect): Boolean = set(rect.left, rect.top, rect.right, rect.bottom)
    fun set(region: Region): Boolean {
        if (region.emptyValue) { boundsValue.setEmpty(); emptyValue = true } else { boundsValue.set(region.boundsValue); emptyValue = false }
        return true
    }
    fun union(rect: Rect): Boolean {
        if (rect.isEmpty()) return false
        if (emptyValue) { boundsValue.set(rect); emptyValue = false; return true }
        boundsValue.union(rect)
        return true
    }
    fun union(l: Int, t: Int, r: Int, b: Int): Boolean = union(Rect(l, t, r, b))
    fun op(other: Region, op: Op): Boolean {
        when (op) {
            Op.UNION -> { if (!other.emptyValue) union(other.boundsValue) }
            Op.INTERSECT -> { if (emptyValue || other.emptyValue) { emptyValue = true; boundsValue.setEmpty() } else boundsValue.intersect(other.boundsValue) }
            Op.DIFFERENCE, Op.REVERSE_DIFFERENCE, Op.XOR -> {
                if (op == Op.XOR && !emptyValue && !other.emptyValue) { boundsValue.union(other.boundsValue) }
                else if (op == Op.DIFFERENCE && !emptyValue && !other.emptyValue) { if (!boundsValue.intersect(other.boundsValue)) { boundsValue.setEmpty(); emptyValue = true } }
            }
            Op.REPLACE -> { set(other) }
        }
        return true
    }
    fun contains(x: Int, y: Int): Boolean = !emptyValue && boundsValue.contains(x, y)
    fun isEmpty(): Boolean = emptyValue
    fun getBounds(): Rect = Rect(boundsValue)
    fun getBounds(out: Rect) { out.set(boundsValue) }
    fun setEmpty() { emptyValue = true; boundsValue.setEmpty() }
    fun quickContains(l: Int, t: Int, r: Int, b: Int): Boolean = !emptyValue && boundsValue.contains(Rect(l, t, r, b))
}

class DrawCommand {
    var kind: Int = 0 // 0 rect, 1 line, 2 circle, 3 text, 4 bitmap, 6 renderNode
    var l: Float = 0f; var t: Float = 0f; var r: Float = 0f; var b: Float = 0f
    var color: Int = 0
    var stroke: Float = 1f
    var text: String = ""
    var size: Float = 12f
    var bitmap: Bitmap? = null
    var node: android.graphics.RenderNode? = null
    var clipL: Float = 0f; var clipT: Float = 0f; var clipR: Float = 0f; var clipB: Float = 0f
}

open class Canvas {
    var handle: Long = 0
    var canvasWidth: Int = 0
    var canvasHeight: Int = 0
    private var saveCount: Int = 1
    private var canvasMatrix: Matrix = Matrix()
    var clipRect: RectF = RectF(-100000f, -100000f, 100000f, 100000f)
    private var pendingText: ArrayList<String> = ArrayList()
    private val saveMatrixStack: ArrayList<FloatArray> = ArrayList()
    private val saveClipStack: ArrayList<FloatArray> = ArrayList()
    var recordTarget: android.graphics.RenderNode? = null

    private fun appendCmd(c: DrawCommand) {
        c.clipL = clipRect.left; c.clipT = clipRect.top; c.clipR = clipRect.right; c.clipB = clipRect.bottom
        recordTarget?.commands?.add(c)
    }

    constructor() { }
    constructor(bitmap: Bitmap) {
        canvasWidth = bitmap.widthValue; canvasHeight = bitmap.heightValue
        clipRect = RectF(0f, 0f, canvasWidth.toFloat(), canvasHeight.toFloat())
    }

    private fun mapX(x: Float, y: Float): Float { val v = canvasMatrix.values; return v[0] * x + v[1] * y + v[2] }
    private fun mapY(x: Float, y: Float): Float { val v = canvasMatrix.values; return v[3] * x + v[4] * y + v[5] }
    private fun concatMat(m: FloatArray) {
        val a = canvasMatrix.values
        val r = FloatArray(9)
        r[0] = a[0] * m[0] + a[1] * m[3]
        r[1] = a[0] * m[1] + a[1] * m[4]
        r[2] = a[0] * m[2] + a[1] * m[5] + a[2]
        r[3] = a[3] * m[0] + a[4] * m[3]
        r[4] = a[3] * m[1] + a[4] * m[4]
        r[5] = a[3] * m[2] + a[4] * m[5] + a[5]
        r[6] = 0f; r[7] = 0f; r[8] = 1f
        a[0] = r[0]; a[1] = r[1]; a[2] = r[2]; a[3] = r[3]; a[4] = r[4]; a[5] = r[5]
    }
    private fun scaleDet(): Float {
        val v = canvasMatrix.values
        val d = v[0] * v[4] - v[1] * v[3]
        return kotlin.math.sqrt(kotlin.math.abs(d)).coerceAtLeast(0.01f)
    }
    private fun drawDeviceRect(x0: Float, y0: Float, x1: Float, y1: Float, color: Int) {
        if (clipRect.left >= clipRect.right || clipRect.top >= clipRect.bottom) return
        var l = minOf(x0, x1).coerceIn(clipRect.left, clipRect.right)
        var r = maxOf(x0, x1).coerceIn(clipRect.left, clipRect.right)
        var t = minOf(y0, y1).coerceIn(clipRect.top, clipRect.bottom)
        var b = maxOf(y0, y1).coerceIn(clipRect.top, clipRect.bottom)
        if (r <= l || b <= t) return
        nativeDrawRectColor(handle, kotlin.math.floor(l).toInt(), kotlin.math.floor(t).toInt(), kotlin.math.ceil(r).toInt(), kotlin.math.ceil(b).toInt(), color)
    }
    private fun drawLocalRect(l: Float, t: Float, r: Float, b: Float, color: Int) {
        if ((color ushr 24) == 0) return
        if (recordTarget == null && (clipRect.left >= clipRect.right || clipRect.top >= clipRect.bottom)) return
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 0
            c.l = minOf(l, r); c.t = minOf(t, b); c.r = maxOf(l, r); c.b = maxOf(t, b); c.color = color
            appendCmd(c); return
        }
        // Transform all four corners (supports translate/scale/rotation).
        val x0 = mapX(l, t); val y0 = mapY(l, t)
        val x1 = mapX(r, t); val y1 = mapY(r, t)
        val x2 = mapX(l, b); val y2 = mapY(l, b)
        val x3 = mapX(r, b); val y3 = mapY(r, b)
        val minX = minOf(x0, x1, x2, x3); val maxX = maxOf(x0, x1, x2, x3)
        val minY = minOf(y0, y1, y2, y3); val maxY = maxOf(y0, y1, y2, y3)
        drawDeviceRect(minX, minY, maxX, maxY, color)
    }

    external fun nativeDrawRect(handle: Long, l: Int, t: Int, r: Int, b: Int)
    external fun nativeDrawRectColor(handle: Long, l: Int, t: Int, r: Int, b: Int, color: Int)
    external fun nativeDrawCircleColor(handle: Long, cx: Int, cy: Int, radius: Int, color: Int)
    external fun nativeDrawBitmapPixels(handle: Long, pixels: IntArray, w: Int, h: Int, x: Int, y: Int, dw: Int, dh: Int)
    external fun nativeClearColor(handle: Long, color: Int)
    external fun nativeDrawText(handle: Long, x: Int, y: Int, color: Int, text: String)
    external fun nativeDrawTextSized(handle: Long, x: Int, y: Int, color: Int, text: String, size: Float)

    fun drawRect(l: Int, t: Int, r: Int, b: Int, paint: Paint) { drawLocalRect(l.toFloat(), t.toFloat(), r.toFloat(), b.toFloat(), paint.getColor()) }
    fun drawRect(left: Float, top: Float, right: Float, bottom: Float, paint: Paint) {
        drawLocalRect(left, top, right, bottom, paint.getColor())
    }
    fun drawRect(rect: Rect, paint: Paint) { drawLocalRect(rect.left.toFloat(), rect.top.toFloat(), rect.right.toFloat(), rect.bottom.toFloat(), paint.getColor()) }
    fun drawRect(rect: RectF, paint: Paint) {
        drawLocalRect(rect.left, rect.top, rect.right, rect.bottom, paint.getColor())
    }
    fun drawRoundRect(l: Float, t: Float, r: Float, b: Float, rx: Float, ry: Float, paint: Paint) {
        drawLocalRect(l, t, r, b, paint.getColor())
    }
    fun drawRoundRect(rect: RectF, rx: Float, ry: Float, paint: Paint) { drawRect(rect, paint) }
    private fun drawCircleColor(cx: Float, cy: Float, radius: Float, color: Int) {
        if ((color ushr 24) == 0) return
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 2
            c.l = cx; c.t = cy; c.r = radius; c.color = color
            appendCmd(c); return
        }
        val sy = scaleDet()
        val ccx = mapX(cx, cy); val ccy = mapY(cx, cy)
        val rr = radius * sy
        if (ccx + rr < clipRect.left || ccx - rr > clipRect.right || ccy + rr < clipRect.top || ccy - rr > clipRect.bottom) return
        nativeDrawCircleColor(handle, ccx.toInt(), ccy.toInt(), rr.toInt(), color)
    }
    fun drawCircle(cx: Float, cy: Float, radius: Float, paint: Paint) { drawCircleColor(cx, cy, radius, paint.getColor()) }
    fun drawOval(oval: RectF, paint: Paint) { drawRoundRect(oval.left, oval.top, oval.right, oval.bottom, 0f, 0f, paint) }
    fun drawOval(l: Float, t: Float, r: Float, b: Float, paint: Paint) { drawLocalRect(l, t, r, b, paint.getColor()) }
    fun drawArc(oval: RectF, startAngle: Float, sweepAngle: Float, useCenter: Boolean, paint: Paint) { drawLocalRect(oval.left, oval.top, oval.right, oval.bottom, paint.getColor()) }
    fun drawArc(l: Float, t: Float, r: Float, b: Float, startAngle: Float, sweepAngle: Float, useCenter: Boolean, paint: Paint) { drawLocalRect(l, t, r, b, paint.getColor()) }
    fun drawDoubleRoundRect(outer: RectF, outerRx: Float, outerRy: Float, inner: RectF, innerRx: Float, innerRy: Float, paint: Paint) { drawLocalRect(outer.left, outer.top, outer.right, outer.bottom, paint.getColor()) }
    fun drawDoubleRoundRect(outer: RectF, outerRadii: FloatArray, inner: RectF, innerRadii: FloatArray, paint: Paint) { drawLocalRect(outer.left, outer.top, outer.right, outer.bottom, paint.getColor()) }
    private fun drawLineColor(startX: Float, startY: Float, stopX: Float, stopY: Float, w: Float, color: Int) {
        if ((color ushr 24) == 0) return
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 1
            c.l = startX; c.t = startY; c.r = stopX; c.b = stopY; c.stroke = w; c.color = color
            appendCmd(c); return
        }
        val x0 = mapX(startX, startY); val y0 = mapY(startX, startY)
        val x1 = mapX(stopX, stopY); val y1 = mapY(stopX, stopY)
        val half = w * scaleDet() * 0.5f
        if (kotlin.math.abs(y1 - y0) >= kotlin.math.abs(x1 - x0)) {
            drawDeviceRect(minOf(x0, x1) - half, minOf(y0, y1), maxOf(x0, x1) + half, maxOf(y0, y1), color)
        } else {
            drawDeviceRect(minOf(x0, x1), minOf(y0, y1) - half, maxOf(x0, x1), maxOf(y0, y1) + half, color)
        }
    }
    fun drawLine(startX: Float, startY: Float, stopX: Float, stopY: Float, paint: Paint) {
        val w = if (paint.getStrokeWidth() > 0f) paint.getStrokeWidth() else 1f
        drawLineColor(startX, startY, stopX, stopY, w, paint.getColor())
    }
    fun drawLines(pts: FloatArray, offset: Int, count: Int, paint: Paint) {
        var i = offset
        val end = minOf(pts.size, offset + count)
        while (i + 3 < end) { drawLine(pts[i], pts[i + 1], pts[i + 2], pts[i + 3], paint); i += 4 }
    }
    fun drawLines(pts: FloatArray, paint: Paint) { drawLines(pts, 0, pts.size, paint) }
    fun drawPoint(x: Float, y: Float, paint: Paint) { drawDeviceRect(mapX(x, y), mapY(x, y), mapX(x, y) + 1f, mapY(x, y) + 1f, paint.getColor()) }
    fun drawPoints(pts: FloatArray, offset: Int, count: Int, paint: Paint) {
        val end = minOf(pts.size, offset + count)
        var i = offset
        while (i + 1 < end) { drawPoint(pts[i], pts[i + 1], paint); i += 2 }
    }
    private var pathCursorX: Float = 0f
    private var pathCursorY: Float = 0f
    fun drawPath(path: Path, paint: Paint) {
        val color = paint.getColor()
        for (o in path.ops) {
            when (o.kind) {
                0 -> { pathCursorX = o.a; pathCursorY = o.b }
                1 -> { drawLine(pathCursorX, pathCursorY, o.a, o.b, paint); pathCursorX = o.a; pathCursorY = o.b }
                2 -> {
                    // quadratic: approximate with two straight segments via control point
                    drawLine(pathCursorX, pathCursorY, o.a, o.b, paint)
                    drawLine(o.a, o.b, o.c, o.d, paint)
                    pathCursorX = o.c; pathCursorY = o.d
                }
                3 -> { drawLine(pathCursorX, pathCursorY, o.a, o.b, paint); pathCursorX = o.a; pathCursorY = o.b }
                5 -> drawLocalRect(o.a, o.b, o.c, o.d, color)
                6 -> drawLocalRect(o.a, o.b, o.c, o.d, color)
                else -> { }
            }
        }
        val b = path.bounds
        if (!path.isEmptyFlag && path.ops.isEmpty() && (b.width() > 0f || b.height() > 0f)) drawLocalRect(b.left, b.top, b.right, b.bottom, color)
    }
    fun drawBitmap(bitmap: Bitmap, left: Float, top: Float, paint: Paint?) {
        val p = paint ?: Paint()
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 4
            c.bitmap = bitmap; c.l = left; c.t = top; c.color = p.getColor()
            appendCmd(c); return
        }
        val w = bitmap.widthValue; val h = bitmap.heightValue
        if (w > 0 && h > 0) {
            // Native blit (avoids per-pixel DEX loops for large bitmaps);
            // map the top-left through the canvas matrix and scale by its determinant.
            val sx = scaleDet()
            val dx = mapX(left, top); val dy = mapY(left, top)
            val dw = (w * sx).toInt(); val dh = (h * sx).toInt()
            nativeDrawBitmapPixels(handle, bitmap.pixels, w, h, dx.toInt(), dy.toInt(), if (dw > 0) dw else w, if (dh > 0) dh else h)
        }
    }
    fun drawBitmapScaled(bitmap: Bitmap, left: Float, top: Float, right: Float, bottom: Float) {
        val w = bitmap.widthValue; val h = bitmap.heightValue
        if (w <= 0 || h <= 0) return
        val x0 = mapX(left, top); val y0 = mapY(left, top)
        val x1 = mapX(right, bottom); val y1 = mapY(right, bottom)
        val iw = (x1 - x0).toInt(); val ih = (y1 - y0).toInt()
        nativeDrawBitmapPixels(handle, bitmap.pixels, w, h, x0.toInt(), y0.toInt(), if (iw > 0) iw else 1, if (ih > 0) ih else 1)
    }
    fun drawBitmap(bitmap: Bitmap, src: Rect?, dst: RectF, paint: Paint?) { drawBitmap(bitmap, dst.left, dst.top, paint) }
    fun drawBitmap(bitmap: Bitmap, src: Rect?, dst: Rect, paint: Paint?) { drawBitmap(bitmap, dst.left.toFloat(), dst.top.toFloat(), paint) }
    fun drawColor(color: Int) { nativeClearColor(handle, color) }
    fun drawColor(color: Int, mode: PorterDuff.Mode) { nativeClearColor(handle, color) }
    fun drawColor(color: Long) { nativeClearColor(handle, color.toInt()) }
    fun drawPaint(paint: Paint) { nativeClearColor(handle, paint.getColor()) }
    private fun drawTextAbsolute(text: String, x: Float, y: Float, size: Float, color: Int) {
        if (text.isEmpty()) return
        if ((color ushr 24) == 0) return
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 3
            c.text = text; c.l = x; c.t = y; c.size = size; c.color = color
            appendCmd(c); return
        }
        val dx = mapX(x, y); val dy = mapY(x, y)
        val sz = size * scaleDet()
        if (dx > clipRect.right || dy - sz > clipRect.bottom || dy < clipRect.top - sz) return
        nativeDrawTextSized(handle, dx.toInt(), dy.toInt(), color, text, sz)
    }
    private fun drawTextMapped(text: String, x: Float, y: Float, paint: Paint) {
        drawTextAbsolute(text, x, y, paint.getTextSize(), paint.getColor())
    }
    fun drawText(text: String, x: Float, y: Float, paint: Paint) { drawTextMapped(text, x, y, paint) }
    fun drawText(text: CharArray, index: Int, count: Int, x: Float, y: Float, paint: Paint) { drawTextMapped(String(text, index, count), x, y, paint) }
    fun drawText(text: CharSequence, start: Int, end: Int, x: Float, y: Float, paint: Paint) {
        val sub = text.subSequence(start, end).toString()
        // Split explicit newlines (Layout.draw invokes us per line, but simple callers may not).
        if (sub.indexOf('\n') < 0) { drawTextMapped(sub, x, y, paint); return }
        val lh = (paint.getFontMetricsInt().descent - paint.getFontMetricsInt().ascent).toFloat().coerceAtLeast(paint.getTextSize())
        var cy = y
        for (line in sub.split("\n")) { drawTextMapped(line, x, cy, paint); cy += lh }
    }
    fun drawTextRun(text: CharArray, index: Int, count: Int, contextIndex: Int, contextCount: Int, x: Float, y: Float, isRtl: Boolean, paint: Paint) {
        drawTextMapped(String(text, index, count), x, y, paint)
    }
    fun drawTextRun(text: CharSequence, start: Int, end: Int, contextStart: Int, contextEnd: Int, x: Float, y: Float, isRtl: Boolean, paint: Paint) {
        drawTextMapped(text.subSequence(start, end).toString(), x, y, paint)
    }
    fun drawPicture(picture: Picture) { picture.draw(this) }
    fun drawRenderNode(node: android.graphics.RenderNode) {
        if (recordTarget != null) {
            val c = DrawCommand(); c.kind = 6; c.node = node
            appendCmd(c); return
        }
        val cmds = node.commands
        if (cmds.isEmpty()) return
        val savedMatrix = canvasMatrix.values.copyOf()
        val savedClip = floatArrayOf(clipRect.left, clipRect.top, clipRect.right, clipRect.bottom)
        if (node.clipToBoundsValue && node.right > node.left && node.bottom > node.top) {
            clipMapped(node.left.toFloat(), node.top.toFloat(), node.right.toFloat(), node.bottom.toFloat())
        }
        for (c in cmds) {
            val beforeClip = floatArrayOf(clipRect.left, clipRect.top, clipRect.right, clipRect.bottom)
            clipMapped(c.clipL, c.clipT, c.clipR, c.clipB)
            when (c.kind) {
                0 -> drawLocalRect(c.l, c.t, c.r, c.b, c.color)
                1 -> drawLineColor(c.l, c.t, c.r, c.b, c.stroke, c.color)
                2 -> drawCircleColor(c.l, c.t, c.r, c.color)
                3 -> drawTextAbsolute(c.text, c.l, c.t, c.size, c.color)
                4 -> {
                    val bmp = c.bitmap
                    if (bmp != null) {
                        val bp = Paint(); bp.setColor(c.color)
                        drawBitmap(bmp, c.l, c.t, bp)
                    }
                }
                6 -> { val n = c.node; if (n != null) drawRenderNode(n) }
                else -> { }
            }
            clipRect.set(beforeClip[0], beforeClip[1], beforeClip[2], beforeClip[3])
        }
        clipRect.set(savedClip[0], savedClip[1], savedClip[2], savedClip[3])
        canvasMatrix.setValues(savedMatrix)
    }
    fun drawDisplayList(node: Any?) {
        if (node is android.graphics.RenderNode) drawRenderNode(node)
        else if (node is android.graphics.Picture) drawPicture(node)
    }
    fun drawVertices(mode: VertexMode, vertexCount: Int, verts: FloatArray?, vertOffset: Int, texs: FloatArray?, texOffset: Int, colors: IntArray?, colorOffset: Int, indices: ShortArray?, indexOffset: Int, indexCount: Int, paint: Paint) {
        val v = verts ?: return
        val col = paint.getColor()
        if (indices != null && indexCount > 0) {
            var k = indexOffset
            val end = minOf(indices.size, indexOffset + indexCount)
            while (k + 2 < end) {
                val i0 = indices[k].toInt() and 0xFFFF; val i1 = indices[k + 1].toInt() and 0xFFFF; val i2 = indices[k + 2].toInt() and 0xFFFF
                val p0 = vertOffset + i0 * 2; val p1 = vertOffset + i1 * 2; val p2 = vertOffset + i2 * 2
                if (p2 + 1 < v.size) {
                    val minX = minOf(v[p0], v[p1], v[p2]); val maxX = maxOf(v[p0], v[p1], v[p2])
                    val minY = minOf(v[p0 + 1], v[p1 + 1], v[p2 + 1]); val maxY = maxOf(v[p0 + 1], v[p1 + 1], v[p2 + 1])
                    drawLocalRect(minX, minY, maxX, maxY, col)
                }
                k += 3
            }
        } else {
            var i = vertOffset
            val end = minOf(v.size, vertOffset + vertexCount * 2)
            while (i + 1 < end) { drawLocalRect(v[i], v[i + 1], v[i] + 1f, v[i + 1] + 1f, col); i += 2 }
        }
    }
    fun save(): Int {
        saveMatrixStack.add(canvasMatrix.values.copyOf())
        saveClipStack.add(floatArrayOf(clipRect.left, clipRect.top, clipRect.right, clipRect.bottom))
        saveCount++
        return saveCount
    }
    fun restore() {
        if (saveCount > 1) {
            saveCount--
            if (saveMatrixStack.isNotEmpty()) {
                val m = saveMatrixStack.removeAt(saveMatrixStack.size - 1)
                canvasMatrix.setValues(m)
            }
            if (saveClipStack.isNotEmpty()) {
                val c = saveClipStack.removeAt(saveClipStack.size - 1)
                clipRect.set(c[0], c[1], c[2], c[3])
            }
        }
    }
    fun restoreToCount(count: Int) { while (saveCount > count && saveCount > 1) restore() }
    fun getSaveCount(): Int = saveCount
    // Layers are composited directly: flatten into the current canvas (see GraphicsLayer software path).
    fun saveLayer(bounds: RectF?, paint: Paint?): Int = save()
    fun saveLayer(left: Float, top: Float, right: Float, bottom: Float, paint: Paint?): Int = save()
    fun translate(dx: Float, dy: Float) { concatMat(floatArrayOf(1f, 0f, dx, 0f, 1f, dy, 0f, 0f, 1f)) }
    fun scale(sx: Float, sy: Float) { concatMat(floatArrayOf(sx, 0f, 0f, 0f, sy, 0f, 0f, 0f, 1f)) }
    fun rotate(degrees: Float) {
        val r = degrees * kotlin.math.PI.toFloat() / 180f
        val c = kotlin.math.cos(r); val s = kotlin.math.sin(r)
        concatMat(floatArrayOf(c, -s, 0f, s, c, 0f, 0f, 0f, 1f))
    }
    fun rotate(degrees: Float, px: Float, py: Float) { translate(px, py); rotate(degrees); translate(-px, -py) }
    fun skew(sx: Float, sy: Float) { concatMat(floatArrayOf(1f, sx, 0f, sy, 1f, 0f, 0f, 0f, 1f)) }
    fun concat(matrix: Matrix) { concatMat(matrix.values.copyOf()) }
    fun setMatrix(matrix: Matrix?) { if (matrix != null) canvasMatrix = matrix }
    fun getMatrix(): Matrix = canvasMatrix
    private fun clipMapped(l: Float, t: Float, r: Float, b: Float): Boolean {
        val x0 = mapX(l, t); val y0 = mapY(l, t)
        val x1 = mapX(r, t); val y1 = mapY(r, t)
        val x2 = mapX(l, b); val y2 = mapY(l, b)
        val x3 = mapX(r, b); val y3 = mapY(r, b)
        val minX = minOf(x0, x1, x2, x3); val maxX = maxOf(x0, x1, x2, x3)
        val minY = minOf(y0, y1, y2, y3); val maxY = maxOf(y0, y1, y2, y3)
        val nl = maxOf(clipRect.left, minX); val nt = maxOf(clipRect.top, minY)
        val nr = minOf(clipRect.right, maxX); val nb = minOf(clipRect.bottom, maxY)
        if (nr <= nl || nb <= nt) {
            // Empty intersection: collapse to a zero-size rect at (nl, nt) so
            // clipRect never becomes inverted (min > max breaks coerceIn).
            clipRect.set(nl, nt, nl, nt)
            return false
        }
        clipRect.set(nl, nt, nr, nb)
        return true
    }
    fun clipRect(l: Int, t: Int, r: Int, b: Int): Boolean = clipMapped(l.toFloat(), t.toFloat(), r.toFloat(), b.toFloat())
    fun clipRect(l: Float, t: Float, r: Float, b: Float): Boolean = clipMapped(l, t, r, b)
    fun clipRect(rect: Rect): Boolean = clipMapped(rect.left.toFloat(), rect.top.toFloat(), rect.right.toFloat(), rect.bottom.toFloat())
    fun clipRect(rect: RectF): Boolean = clipMapped(rect.left, rect.top, rect.right, rect.bottom)
    fun clipPath(path: Path): Boolean = clipMapped(path.bounds.left, path.bounds.top, path.bounds.right, path.bounds.bottom)
    fun clipPath(path: Path, op: Region.Op): Boolean = clipPath(path)
    fun clipPath(path: Path, op: Any?): Boolean = clipPath(path)
    fun clipRect(l: Float, t: Float, r: Float, b: Float, op: Region.Op): Boolean = clipMapped(l, t, r, b)
    fun clipRect(l: Int, t: Int, r: Int, b: Int, op: Region.Op): Boolean = clipMapped(l.toFloat(), t.toFloat(), r.toFloat(), b.toFloat())
    fun clipRect(rect: Rect, op: Region.Op): Boolean = clipMapped(rect.left.toFloat(), rect.top.toFloat(), rect.right.toFloat(), rect.bottom.toFloat())
    fun clipRect(rect: RectF, op: Region.Op): Boolean = clipMapped(rect.left, rect.top, rect.right, rect.bottom)
    fun clipOutRect(rect: Rect): Boolean = true
    fun clipOutRect(l: Float, t: Float, r: Float, b: Float): Boolean = true
    fun clipOutRect(l: Int, t: Int, r: Int, b: Int): Boolean = true
    fun clipOutRect(rect: RectF): Boolean = true
    fun clipOutPath(path: Path): Boolean = true
    private var hardwareAccelerated: Boolean = false
    private var zEnabled: Boolean = true
    private var densityValue: Int = 160
    fun getDensity(): Int = densityValue
    fun setDensity(d: Int) { densityValue = d }
    fun isHardwareAccelerated(): Boolean = hardwareAccelerated
    fun enableZ() { zEnabled = true }
    fun disableZ() { zEnabled = false }
    fun isZEnabled(): Boolean = zEnabled
    fun getWidth(): Int = canvasWidth
    fun getHeight(): Int = canvasHeight
    fun getClipBounds(): Rect { return Rect(clipRect.left.toInt(), clipRect.top.toInt(), clipRect.right.toInt(), clipRect.bottom.toInt()) }
    fun getClipBounds(out: Rect): Boolean { out.set(clipRect.left.toInt(), clipRect.top.toInt(), clipRect.right.toInt(), clipRect.bottom.toInt()); return true }

    enum class VertexMode { TRIANGLES, TRIANGLE_STRIP, TRIANGLE_FAN }
    enum class EdgeType { BW, AA }
}
