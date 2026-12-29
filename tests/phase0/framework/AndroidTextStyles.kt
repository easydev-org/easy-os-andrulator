package android.text.style

import android.graphics.Paint
import android.text.TextPaint

open class CharacterStyle {
    private var updateCount: Int = 0
    open fun updateDrawState(tp: TextPaint) { }
    open fun updateMeasureState(tp: TextPaint) { }
    open fun getUnderlying(): CharacterStyle? = this
    fun getUpdateCount(): Int = updateCount
    internal fun markUpdated() { updateCount++ }
}

open class MetricAffectingSpan : CharacterStyle() {
    override fun updateMeasureState(tp: TextPaint) { markUpdated() }
}

open class ReplacementSpan : MetricAffectingSpan() {
    open fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, fm: Paint.FontMetricsInt?): Int {
        val s = if (text == null) "" else text.subSequence(start, end).toString()
        val w = kotlin.math.ceil(paint.measureText(s).toDouble()).toInt()
        return w
    }
    open fun draw(canvas: android.graphics.Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) {
        val s = if (text == null) "" else text.subSequence(start, end).toString()
        canvas.drawText(s, x, y.toFloat(), paint)
    }
}

open class ForegroundColorSpan(val color: Int) : CharacterStyle() {
    fun getForegroundColor(): Int = color
    override fun updateDrawState(tp: TextPaint) { tp.setColor(color) }
}
open class BackgroundColorSpan(val color: Int) : CharacterStyle() {
    fun getBackgroundColor(): Int = color
}
open class AbsoluteSizeSpan(var size: Int) : MetricAffectingSpan() {
    constructor(size: Int, dip: Boolean) : this(size)
    override fun updateMeasureState(tp: TextPaint) { tp.setTextSize(size.toFloat()) }
    override fun updateDrawState(tp: TextPaint) { tp.setTextSize(size.toFloat()) }
}
class RelativeSizeSpan(val proportion: Float) : MetricAffectingSpan()
class ScaleXSpan(val proportion: Float) : MetricAffectingSpan()
class StyleSpan(val style: Int) : MetricAffectingSpan()
class TypefaceSpan(val family: String?) : MetricAffectingSpan()
class StrikethroughSpan : CharacterStyle()
class UnderlineSpan : CharacterStyle()
open class ClickableSpan : CharacterStyle()
class URLSpan(val url: String) : ClickableSpan() { fun getURL(): String = url }
class LocaleSpan(val locale: java.util.Locale) : MetricAffectingSpan()
interface LeadingMarginSpan
class LeadingMarginSpanStandard(val margin: Int) : LeadingMarginSpan
interface AlignmentSpan { fun getAlignment(): android.text.Layout.Alignment }
class TtsSpan {
    class VerbatimBuilder(arg: String) {
        fun build(): TtsSpan = TtsSpan()
    }
}
