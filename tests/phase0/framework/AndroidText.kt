package android.text

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface

open class TextPaint : Paint {
    @JvmField var bgColor: Int = 0
    @JvmField var underlineColor: Int = 0
    @JvmField var drawableState: IntArray = IntArray(0)
    @JvmField var density: Float = 1.0f
    private var locales: android.os.LocaleList? = null
    constructor() : super()
    constructor(flags: Int) : super()
    constructor(p: Paint) : super(p)
    fun setUnderlineText(color: Int) { underlineColor = color }
    override fun getTextLocales(): android.os.LocaleList = locales ?: android.os.LocaleList.getDefault()
    override fun setTextLocales(l: android.os.LocaleList?) { locales = l }
}

interface InputFilter {
    fun filter(source: CharSequence?, start: Int, end: Int, dest: Spanned?, dstart: Int, dend: Int): CharSequence?
    class LengthFilter(private val max: Int) : InputFilter {
        override fun filter(source: CharSequence?, start: Int, end: Int, dest: Spanned?, dstart: Int, dend: Int): CharSequence? {
            val cur = (dest?.length ?: 0) - (dend - dstart)
            val avail = max - cur
            if (avail <= 0) return ""
            return if (end - start > avail) source?.subSequence(start, start + avail) else null
        }
    }
    class AllCaps : InputFilter { override fun filter(source: CharSequence?, start: Int, end: Int, dest: Spanned?, dstart: Int, dend: Int): CharSequence? = source?.subSequence(start, end)?.toString()?.uppercase() }
}
interface CharSequence2
interface TextWatcher {
    fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) { }
    fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) { }
    fun afterTextChanged(s: Editable?) { }
}
interface GetChars : CharSequence {
    fun getChars(start: Int, end: Int, dest: CharArray, destoff: Int)
}
interface Spanned : CharSequence {
    override val length: Int
    fun getSpans(start: Int, end: Int, type: Class<*>): Array<Any>
    fun nextSpanTransition(start: Int, limit: Int, type: Class<*>): Int
    fun getSpanStart(tag: Any?): Int
    fun getSpanEnd(tag: Any?): Int
    fun getSpanFlags(tag: Any?): Int
    override fun get(index: Int): Char
    companion object {
        const val SPAN_INCLUSIVE_EXCLUSIVE = 17
        const val SPAN_INCLUSIVE_INCLUSIVE = 18
        const val SPAN_EXCLUSIVE_EXCLUSIVE = 33
        const val SPAN_EXCLUSIVE_INCLUSIVE = 34
        const val SPAN_MARK_MARK = 17
        const val SPAN_MARK_POINT = 18
        const val SPAN_POINT_MARK = 33
        const val SPAN_POINT_POINT = 34
        const val SPAN_PARAGRAPH = 51
        const val SPAN_COMPOSING = 256
        const val SPAN_INTERMEDIATE = 512
        const val SPAN_USER = -16777216
        const val SPAN_USER_SHIFT = 24
        const val SPAN_PRIORITY = 16711680
        const val SPAN_PRIORITY_SHIFT = 16
    }
}

/** android.text.InputType constants (used by KeyListener.getInputType and widgets). */
object InputType {
    const val TYPE_CLASS_TEXT = 1
    const val TYPE_CLASS_NUMBER = 2
    const val TYPE_CLASS_PHONE = 3
    const val TYPE_CLASS_DATETIME = 4
    const val TYPE_TEXT_FLAG_CAP_CHARACTERS = 0x1000
    const val TYPE_TEXT_FLAG_CAP_WORDS = 0x2000
    const val TYPE_TEXT_FLAG_CAP_SENTENCES = 0x4000
    const val TYPE_TEXT_FLAG_AUTO_CORRECT = 0x8000
    const val TYPE_TEXT_FLAG_AUTO_COMPLETE = 0x10000
    const val TYPE_TEXT_FLAG_MULTI_LINE = 0x20000
    const val TYPE_TEXT_FLAG_NO_SUGGESTIONS = 0x80000
    const val TYPE_TEXT_VARIATION_NORMAL = 0
    const val TYPE_TEXT_VARIATION_URI = 0x10
    const val TYPE_TEXT_VARIATION_EMAIL_ADDRESS = 0x20
    const val TYPE_TEXT_VARIATION_EMAIL_SUBJECT = 0x30
    const val TYPE_TEXT_VARIATION_PASSWORD = 0x80
    const val TYPE_TEXT_VARIATION_VISIBLE_PASSWORD = 0x90
    const val TYPE_TEXT_VARIATION_WEB_EDIT_TEXT = 0xa0
    const val TYPE_TEXT_VARIATION_FILTER = 0xb0
    const val TYPE_TEXT_VARIATION_PHONETIC = 0xc0
    const val TYPE_NUMBER_FLAG_SIGNED = 0x1000
    const val TYPE_NUMBER_FLAG_DECIMAL = 0x2000
    const val TYPE_NUMBER_VARIATION_PASSWORD = 0x10
    const val TYPE_DATETIME_VARIATION_NORMAL = 0
    const val TYPE_DATETIME_VARIATION_DATE = 0x10
    const val TYPE_DATETIME_VARIATION_TIME = 0x20
    const val TYPE_NULL = 0
}
interface Editable : GetChars, Spannable, Appendable, CharSequence {
    class Factory {
        constructor()
        open fun newEditable(source: CharSequence?): Editable = SpannableStringBuilder(source ?: "")
    }
    override fun setSpan(what: Any?, start: Int, end: Int, flags: Int)
    override fun removeSpan(what: Any?)
    fun clear()
    override fun append(c: Char): Editable
    override fun append(text: CharSequence?): Editable
    override fun append(text: CharSequence?, start: Int, end: Int): Editable
    fun replace(st: Int, en: Int, text: CharSequence?): Editable
    fun replace(st: Int, en: Int, text: CharSequence?, start: Int, end: Int): Editable
    fun insert(where: Int, text: CharSequence?): Editable
    fun insert(where: Int, text: CharSequence?, start: Int, end: Int): Editable
    fun delete(st: Int, en: Int): Editable
}
interface Spannable : Spanned {
    fun setSpan(what: Any?, start: Int, end: Int, flags: Int)
    fun removeSpan(what: Any?)
}
/** Mutable SpannableStringBuilder used by EditText.getText() / Editable APIs. */
open class SpannableStringBuilder : Editable {
    private val sb: StringBuilder = StringBuilder()
    private val spans: ArrayList<SpannableString.SpanEntry> = ArrayList()
    constructor() : super()
    constructor(text: CharSequence?) : super() { if (text != null) sb.append(text) }
    override val length: Int get() = sb.length
    override fun get(index: Int): Char = sb[index]
    override fun getChars(start: Int, end: Int, dest: CharArray, destoff: Int) { sb.toString().toCharArray(dest, destoff, start, end) }
    override fun subSequence(start: Int, end: Int): CharSequence = sb.substring(start, end)
    override fun toString(): String = sb.toString()
    override fun clear() { sb.setLength(0); spans.clear() }
    override fun append(c: Char): Editable { sb.append(c); return this }
    override fun append(text: CharSequence?): Editable { if (text != null) sb.append(text); return this }
    override fun append(text: CharSequence?, start: Int, end: Int): Editable { if (text != null) sb.append(text, start, end); return this }
    override fun replace(st: Int, en: Int, text: CharSequence?): Editable { sb.replace(st, en, text?.toString() ?: ""); return this }
    override fun replace(st: Int, en: Int, text: CharSequence?, start: Int, end: Int): Editable { sb.replace(st, en, text?.subSequence(start, end)?.toString() ?: ""); return this }
    override fun insert(where: Int, text: CharSequence?): Editable { sb.insert(where, text?.toString() ?: ""); return this }
    override fun insert(where: Int, text: CharSequence?, start: Int, end: Int): Editable { sb.insert(where, text?.subSequence(start, end)?.toString() ?: ""); return this }
    override fun delete(st: Int, en: Int): Editable { if (st >= 0 && en <= sb.length && st < en) sb.delete(st, en); return this }
    override fun setSpan(what: Any?, start: Int, end: Int, flags: Int) {
        spans.removeAll { it.what == what }
        spans.add(SpannableString.SpanEntry(what, start, end, flags))
    }
    override fun getSpans(start: Int, end: Int, type: Class<*>): Array<Any> {
        val out = ArrayList<Any>()
        for (s in spans) if (type.isInstance(s.what) && s.start <= end && s.end >= start) out.add(s.what as Any)
        return out.toTypedArray()
    }
    override fun getSpanFlags(what: Any?): Int = spans.firstOrNull { it.what == what }?.flags ?: 0
    override fun getSpanStart(what: Any?): Int = spans.firstOrNull { it.what == what }?.start ?: -1
    override fun getSpanEnd(what: Any?): Int = spans.firstOrNull { it.what == what }?.end ?: -1
    override fun removeSpan(what: Any?) { spans.removeAll { it.what == what } }
    override fun nextSpanTransition(start: Int, limit: Int, type: Class<*>): Int {
        var best = limit
        for (e in spans) {
            if (type != null && !type.isInstance(e.what)) continue
            if (e.start > start && e.start < best) best = e.start
            if (e.end > start && e.end < best) best = e.end
        }
        return best
    }
}
open class SpannableString(text: CharSequence) : Spannable, GetChars, CharSequence {
    val text: CharSequence = text
    private val spans: ArrayList<SpanEntry> = ArrayList()
    class SpanEntry(val what: Any?, val start: Int, val end: Int, val flags: Int)
    override val length: Int get() = text.length
    override fun setSpan(what: Any?, start: Int, end: Int, flags: Int) {
        spans.removeAll { it.what == what }
        spans.add(SpanEntry(what, start, end, flags))
    }
    override fun getSpans(start: Int, end: Int, type: Class<*>): Array<Any> {
        val out = ArrayList<Any>()
        for (s in spans) {
            if (type.isInstance(s.what) && s.start <= end && s.end >= start) out.add(s.what as Any)
        }
        return out.toTypedArray()
    }
    override fun getSpanFlags(what: Any?): Int = spans.firstOrNull { it.what == what }?.flags ?: 0
    override fun getSpanStart(what: Any?): Int = spans.firstOrNull { it.what == what }?.start ?: -1
    override fun getSpanEnd(what: Any?): Int = spans.firstOrNull { it.what == what }?.end ?: -1
    override fun get(index: Int): Char = text[index]
    override fun getChars(start: Int, end: Int, dest: CharArray, destoff: Int) { for (i in start until end) dest[destoff + i - start] = text[i] }
    override fun removeSpan(what: Any?) { spans.removeAll { it.what == what } }
    override fun nextSpanTransition(start: Int, limit: Int, type: Class<*>): Int {
        var best = limit
        for (e in spans) {
            if (type != null && !type.isInstance(e.what)) continue
            if (e.start > start && e.start < best) best = e.start
            if (e.end > start && e.end < best) best = e.end
        }
        return best
    }
    override fun toString(): String = text.toString()
    override fun subSequence(start: Int, end: Int): CharSequence = text.subSequence(start, end)
}
class Annotation(private val keyValue: String, private val valueValue: String) {
    fun getKey(): String = keyValue
    fun getValue(): String = valueValue
}

open class Layout(textValue: CharSequence, paintValue: TextPaint?, widthValue: Int) {
    var heightValue: Int = 10
    var textValue: CharSequence = textValue
    var paintValue: TextPaint = paintValue ?: TextPaint()
    var widthValue: Int = widthValue
    // Line layout computed lazily from real font advances (wraps at width and
    // at explicit newlines; hard-breaks over-long words).
    private var linesStart: IntArray = IntArray(0)
    private var linesEnd: IntArray = IntArray(0)
    private var linesTop: IntArray = IntArray(0)
    private var linesWidth: FloatArray = FloatArray(0)
    private var lineSpacingMult: Float = 1f
    private var lineSpacingAdd: Float = 0f
    private var maxLinesValue: Int = Int.MAX_VALUE
    private var metricsAscent: Int = 0
    private var metricsDescent: Int = 0
    private var metricsLineH: Int = 10
    private var laidOut: Boolean = false

    private fun ensureLayout() {
        if (laidOut) return
        laidOut = true
        val p = paintValue
        val m = p.getFontMetricsInt()
        metricsAscent = m.ascent
        metricsDescent = m.descent
        val lh = ((m.descent - m.ascent) * lineSpacingMult + lineSpacingAdd).toInt().coerceAtLeast(1)
        metricsLineH = lh
        // textValue may be null when a DEX caller passes null (Java/Kotlin
        // interop); treat it as empty instead of NPEing in Layout.
        val text = (textValue as Any?)?.toString() ?: ""
        val n = text.length
        val starts = ArrayList<Int>()
        val ends = ArrayList<Int>()
        val tops = ArrayList<Int>()
        val widths = ArrayList<Float>()
        var i = 0
        var top = 0
        if (n == 0) {
            starts.add(0); ends.add(0); tops.add(0); widths.add(0f)
        }
        while (i < n && starts.size < maxLinesValue) {
            // one paragraph up to '\n'
            var paraEnd = i
            while (paraEnd < n && text[paraEnd] != '\n') paraEnd++
            var p = i
            while (p < paraEnd && starts.size < maxLinesValue) {
                val avail = if (widthValue > 0) widthValue.toFloat() else Float.MAX_VALUE
                val cnt = paintValue.breakText(text, p, paraEnd, avail, null)
                var e = p + (if (cnt <= 0) 1 else cnt)
                if (e > paraEnd) e = paraEnd
                // prefer breaking at the last space within the segment
                if (e < paraEnd && text[e] != ' ' && e > p) {
                    var sp = e
                    while (sp > p && text[sp] != ' ') sp--
                    if (sp > p) e = sp
                }
                val w = paintValue.measureText(text, p, e)
                starts.add(p); ends.add(e); tops.add(top); widths.add(w)
                top += lh
                p = e
                while (p < paraEnd && text[p] == ' ') p++
            }
            i = paraEnd
            if (i < n && text[i] == '\n') i++
            if (i == n && starts.size == 0) { starts.add(0); ends.add(0); tops.add(0); widths.add(0f) }
        }
        if (starts.size == 0) { starts.add(0); ends.add(0); tops.add(0); widths.add(0f) }
        linesStart = starts.toIntArray()
        linesEnd = ends.toIntArray()
        linesTop = tops.toIntArray()
        linesWidth = widths.toFloatArray()
        heightValue = top.coerceAtLeast(lh)
    }
    open fun getText(): CharSequence = textValue
    open fun getPaint(): TextPaint = paintValue
    open fun getWidth(): Int = widthValue
    open fun getHeight(): Int { ensureLayout(); return heightValue }
    open fun getLineCount(): Int { ensureLayout(); return linesStart.size }
    open fun getLineTop(line: Int): Int { ensureLayout(); return if (line <= 0) 0 else if (line < linesTop.size) linesTop[line] else linesTop[linesTop.size - 1] + metricsLineH }
    open fun getLineBottom(line: Int): Int { ensureLayout(); return getLineTop(line + 1) }
    open fun getLineBaseline(line: Int): Int { ensureLayout(); return getLineTop(line) - metricsAscent }
    open fun getLineAscent(line: Int): Int { ensureLayout(); return metricsAscent }
    open fun getLineDescent(line: Int): Int { ensureLayout(); return metricsDescent }
    open fun getLineStart(line: Int): Int { ensureLayout(); return if (line in 0 until linesStart.size) linesStart[line] else ((textValue as Any?)?.toString()?.length ?: 0) }
    open fun getLineEnd(line: Int): Int { ensureLayout(); return if (line in 0 until linesEnd.size) linesEnd[line] else ((textValue as Any?)?.toString()?.length ?: 0) }
    open fun getLineLeft(line: Int): Float {
        ensureLayout()
        val w = if (line in 0 until linesWidth.size) linesWidth[line] else 0f
        return when (getParagraphAlignment(line)) {
            Alignment.ALIGN_CENTER -> (widthValue - w) / 2f
            Alignment.ALIGN_OPPOSITE -> widthValue - w
            else -> 0f
        }
    }
    open fun getLineRight(line: Int): Float { ensureLayout(); return if (line in 0 until linesWidth.size) linesWidth[line] else 0f }
    open fun getLineWidth(line: Int): Float { ensureLayout(); return if (line in 0 until linesWidth.size) linesWidth[line] else 0f }
    open fun getLineMax(line: Int): Float = getLineWidth(line)
    open fun getLineVisibleEnd(line: Int): Int = getLineEnd(line)
    open fun getLineExtra(line: Int): Int = lineSpacingAdd.toInt()
    open fun getLineForOffset(offset: Int): Int {
        ensureLayout()
        for (i in linesStart.indices) if (offset <= linesEnd[i]) return i
        return linesStart.size - 1
    }
    open fun getLineForVertical(vertical: Int): Int {
        ensureLayout()
        for (i in linesTop.indices) if (vertical < linesTop[i] + metricsLineH) return i
        return linesTop.size - 1
    }
    open fun getPrimaryHorizontal(offset: Int): Float {
        val line = getLineForOffset(offset)
        val s = getLineStart(line)
        val e = getLineEnd(line)
        if (offset <= s) return 0f
        val text = textValue.toString()
        return paintValue.measureText(text, s, offset.coerceAtMost(e))
    }
    open fun getSecondaryHorizontal(offset: Int): Float = getPrimaryHorizontal(offset)
    open fun getOffsetForHorizontal(line: Int, horiz: Float): Int {
        val s = getLineStart(line)
        val e = getLineEnd(line)
        val text = textValue.toString()
        var best = s
        for (i in s..e) {
            val w = paintValue.measureText(text, s, i)
            if (w <= horiz) best = i else break
        }
        return best
    }
    open fun getParagraphDirection(line: Int): Int = 1
    open fun getParagraphAlignment(line: Int): Alignment = Alignment.ALIGN_NORMAL
    open fun isRtlCharAt(offset: Int): Boolean {
        val text = (textValue as Any?)?.toString() ?: return false
        if (offset < 0 || offset >= text.length) return false
        // Arabic/Hebrew ranges (RTL scripts).
        val c = text[offset].code
        return (c in 0x0590..0x08FF) || (c in 0xFB1D..0xFDFF) || (c in 0xFE70..0xFEFF)
    }
    private var ellipsisStartValue: Int = 0
    private var ellipsisCountValue: Int = 0
    internal var ellipsizeValue: Any? = null
    internal var ellipsizedWidthValue: Int = -1
    internal fun setEllipsis(start: Int, count: Int) { ellipsisStartValue = start; ellipsisCountValue = count }
    internal fun recomputeEllipsis() {
        ensureLayout()
        val text = (textValue as Any?)?.toString() ?: ""
        if (ellipsizeValue != null) {
            val lastEnd = getLineEnd(getLineCount() - 1)
            if (lastEnd < text.length) setEllipsis(lastEnd, text.length - lastEnd)
        }
    }
    open fun getEllipsisStart(line: Int): Int = if (line == getLineCount() - 1) ellipsisStartValue else 0
    open fun getEllipsisCount(line: Int): Int = if (line == getLineCount() - 1) ellipsisCountValue else 0
    private var topPaddingValue: Int = 0
    private var bottomPaddingValue: Int = 0
    internal fun setTopPaddingInternal(v: Int) { topPaddingValue = v }
    internal fun setBottomPaddingInternal(v: Int) { bottomPaddingValue = v }
    open fun getTopPadding(): Int = topPaddingValue
    open fun getBottomPadding(): Int = bottomPaddingValue
    open fun getSelectionPath(start: Int, end: Int, dest: android.graphics.Path?) {
        if (dest == null) return
        val a = minOf(start, end); val b = maxOf(start, end)
        if (b <= a) return
        val sLine = getLineForOffset(a); val eLine = getLineForOffset(b)
        for (line in sLine..eLine) {
            val ls = getLineStart(line); val le = getLineEnd(line)
            val x0 = getPrimaryHorizontal(maxOf(a, ls).coerceAtMost(le))
            val x1 = getPrimaryHorizontal(minOf(b, le).coerceAtLeast(ls))
            val top = getLineTop(line).toFloat(); val bottom = getLineBottom(line).toFloat()
            dest.addRect(minOf(x0, x1), top, maxOf(x0, x1), bottom, android.graphics.Path.Direction.CW)
        }
    }
    open fun getRangeForRect(rect: android.graphics.RectF?, strategy: Any?, out: Array<Any>?) {
        if (rect == null) return
        val text = (textValue as Any?)?.toString() ?: ""
        var start = 0
        while (start < text.length && getLineBottom(getLineForOffset(start)) <= rect.top) start++
        var end = text.length
        while (end > start && getLineTop(getLineForOffset(end - 1)) >= rect.bottom) end--
        if (out != null && out.size >= 2) { out[0] = start; out[1] = end }
    }
    open fun draw(canvas: Canvas) {
        ensureLayout()
        val text = (textValue as Any?)?.toString() ?: ""
        for (line in linesStart.indices) {
            val s = linesStart[line]
            val e = linesEnd[line]
            if (e <= s) continue
            val seg = text.substring(s, e)
            val baseline = getLineBaseline(line)
            canvas.drawText(seg, 0f, baseline.toFloat(), paintValue)
        }
    }
    internal fun setLineSpacingInternal(mult: Float, add: Float) {
        lineSpacingMult = mult; lineSpacingAdd = add; laidOut = false
    }
    internal fun setMaxLinesInternal(m: Int) { maxLinesValue = m; laidOut = false }
    private fun lineHeight(): Int { ensureLayout(); return metricsLineH }

    enum class Alignment { ALIGN_NORMAL, ALIGN_OPPOSITE, ALIGN_CENTER }

    companion object {
        @JvmStatic fun getDesiredWidth(text: CharSequence, paint: TextPaint): Float = paint.measureText(text.toString())
        @JvmStatic fun getDesiredWidth(text: CharSequence, start: Int, end: Int, paint: TextPaint): Float = paint.measureText(text, start, end)
    }
}

class StaticLayout : Layout {
    var alignment: Layout.Alignment = Layout.Alignment.ALIGN_NORMAL
    var spacingAdd: Float = 0f
    var spacingMult: Float = 1f
    var includePad: Boolean = true
    var ellipsize: Any?
        get() = ellipsizeValue
        set(v) { ellipsizeValue = v }
    var ellipsizedWidth: Int = 0
    var maxLines: Int = Int.MAX_VALUE
    var lineBreakConfig: Any? = null
    var justificationMode: Int = 0
    var breakStrategy: Int = 0
    var hyphenationFrequency: Int = 0
    var textDirection: Any? = null
    var lineSpacing: Float = 0f
    var useLineSpacingFromFallbacks: Boolean = false

    constructor(source: CharSequence, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, includePad: Boolean) : super(source, paint, width) {
        alignment = align; this.spacingMult = spacingMult; this.spacingAdd = spacingAdd; this.includePad = includePad
        applySpacing(spacingMult, spacingAdd)
    }
    constructor(source: CharSequence, start: Int, end: Int, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, includePad: Boolean) : super(source.subSequence(start, end), paint, width) {
        alignment = align; this.spacingMult = spacingMult; this.spacingAdd = spacingAdd; this.includePad = includePad
        applySpacing(spacingMult, spacingAdd)
    }
    constructor(source: CharSequence, start: Int, end: Int, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, includePad: Boolean, ellipsize: Any?, ellipsizedWidth: Int) : super(source.subSequence(start, end), paint, width) {
        alignment = align; this.spacingMult = spacingMult; this.spacingAdd = spacingAdd; this.includePad = includePad
        applySpacing(spacingMult, spacingAdd)
    }
    constructor(source: CharSequence, start: Int, end: Int, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, includePad: Boolean, ellipsize: TextUtils.TruncateAt?, ellipsizedWidth: Int, maxLines: Int) : super(source.subSequence(start, end), paint, width) {
        alignment = align; this.spacingMult = spacingMult; this.spacingAdd = spacingAdd; this.includePad = includePad; this.maxLines = maxLines
        ellipsizeValue = ellipsize
        applySpacing(spacingMult, spacingAdd); setMaxLinesInternal(maxLines)
        recomputeEllipsis()
    }
    private fun applySpacing(mult: Float, add: Float) {
        // Layout's private spacing knobs are set via a helper to avoid exposing fields.
        setLineSpacingInternal(mult, add)
    }
    private var fallbackLineSpacing: Boolean = false
    fun isFallbackLineSpacingEnabled(): Boolean = fallbackLineSpacing
    fun setFallbackLineSpacingEnabled(b: Boolean) { fallbackLineSpacing = b }

    class Builder(source: CharSequence, paint: TextPaint, width: Int) {
        var layout: StaticLayout = StaticLayout(source, paint, width, Layout.Alignment.ALIGN_NORMAL, 1f, 0f, true)
        constructor(source: CharSequence, start: Int, end: Int, paint: TextPaint, width: Int) : this(source.subSequence(start, end), paint, width)
        fun setJustificationMode(m: Int): Builder { layout.justificationMode = m; return this }
        fun setUseLineSpacingFromFallbacks(b: Boolean): Builder { layout.useLineSpacingFromFallbacks = b; return this }
        fun setLineBreakConfig(c: Any?): Builder { layout.lineBreakConfig = c; return this }
        fun setTextDirection(d: TextDirectionHeuristic?): Builder { layout.textDirection = d; return this }
        fun setAlignment(a: Layout.Alignment): Builder { layout.alignment = a; return this }
        fun setMaxLines(m: Int): Builder { layout.maxLines = m; layout.setMaxLinesInternal(m); layout.recomputeEllipsis(); return this }
        fun setEllipsize(e: Any?): Builder { layout.ellipsize = e; layout.recomputeEllipsis(); return this }
        fun setEllipsize(e: TextUtils.TruncateAt?): Builder { layout.ellipsize = e; layout.recomputeEllipsis(); return this }
        fun setLineBreakConfig(c: android.graphics.text.LineBreakConfig?): Builder { layout.lineBreakConfig = c; return this }
        fun setUseBoundsForWidth(b: Boolean): Builder { return this }
        fun setShiftDrawingOffsetForStartOverhang(b: Boolean): Builder { return this }
        fun setEllipsizedWidth(w: Int): Builder { layout.ellipsizedWidth = w; return this }
        fun setLineSpacing(add: Float, mult: Float): Builder { layout.spacingAdd = add; layout.spacingMult = mult; layout.setLineSpacingInternal(mult, add); return this }
        fun setIncludePad(b: Boolean): Builder { layout.includePad = b; return this }
        fun setBreakStrategy(s: Int): Builder { layout.breakStrategy = s; return this }
        fun setHyphenationFrequency(f: Int): Builder { layout.hyphenationFrequency = f; return this }
        fun setIndents(l: Int, r: Int): Builder { return this }
        fun setIndents(l: IntArray, r: IntArray): Builder { return this }
        fun build(): StaticLayout = layout
        companion object {
            @JvmStatic fun obtain(source: CharSequence, paint: TextPaint, width: Int): Builder = Builder(source, paint, width)
            @JvmStatic fun obtain(source: CharSequence, start: Int, end: Int, paint: TextPaint, width: Int): Builder = Builder(source, start, end, paint, width)
        }
    }
}

open class BoringLayout : Layout {
    var metrics: BoringLayout.Metrics? = null
    constructor(source: CharSequence, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, metrics: BoringLayout.Metrics?, includePad: Boolean) : super(source, paint, width) {
        this.metrics = metrics
    }
    constructor(source: CharSequence, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, metrics: BoringLayout.Metrics?, includePad: Boolean, ellipsize: TextUtils.TruncateAt?, ellipsizedWidth: Int) : super(source, paint, width) {
        this.metrics = metrics
    }
    constructor(source: CharSequence, paint: TextPaint, width: Int, align: Layout.Alignment, spacingMult: Float, spacingAdd: Float, metrics: BoringLayout.Metrics?, includePad: Boolean, ellipsize: TextUtils.TruncateAt?, ellipsizedWidth: Int, useFallbackLineSpacing: Boolean) : super(source, paint, width) {
        this.metrics = metrics
    }
    private var fallbackLineSpacing: Boolean = false
    fun isFallbackLineSpacingEnabled(flag: Boolean): Boolean { fallbackLineSpacing = flag; return fallbackLineSpacing }
    fun isBoring(text: CharSequence, paint: TextPaint): Boolean = true
    fun isFallbackLineSpacingEnabled(): Boolean = fallbackLineSpacing
    class Metrics {
        var width: Int = 0
        var ascent: Int = 0
        var descent: Int = 0
        var leading: Int = 0
        var bottom: Int = 0
        var top: Int = 0
    }
    companion object {
        @JvmStatic fun measureMetrics(text: CharSequence, paint: TextPaint): BoringLayout.Metrics {
            val m = BoringLayout.Metrics()
            val s = text.toString()
            m.width = kotlin.math.ceil(paint.measureText(s).toDouble()).toInt()
            val fm = paint.getFontMetricsInt()
            m.ascent = fm.ascent
            m.descent = fm.descent
            m.top = fm.top
            m.bottom = fm.bottom
            m.leading = fm.leading
            return m
        }
        @JvmStatic fun isBoring(text: CharSequence, paint: TextPaint): BoringLayout.Metrics? {
            if (text.indexOf('\n') >= 0) return null
            return measureMetrics(text, paint)
        }
        @JvmStatic fun isBoring(text: CharSequence, paint: TextPaint, metrics: BoringLayout.Metrics?): BoringLayout.Metrics? {
            if (text.indexOf('\n') >= 0) return null
            val m = metrics ?: BoringLayout.Metrics()
            val fresh = measureMetrics(text, paint)
            m.width = fresh.width; m.ascent = fresh.ascent; m.descent = fresh.descent
            m.top = fresh.top; m.bottom = fresh.bottom; m.leading = fresh.leading
            return m
        }
        @JvmStatic fun isBoring(text: CharSequence, paint: TextPaint, heuristic: TextDirectionHeuristic?, includePad: Boolean, metrics: BoringLayout.Metrics?): BoringLayout.Metrics? {
            if (heuristic != null && heuristic.isRtl(text, 0, text.length)) return null
            return isBoring(text, paint, metrics)
        }
        @JvmStatic fun isBoring(text: CharSequence, paint: TextPaint, heuristic: TextDirectionHeuristic?): BoringLayout.Metrics? {
            if (heuristic != null && heuristic.isRtl(text, 0, text.length)) return null
            return isBoring(text, paint)
        }
    }
}

class DynamicLayout(source: CharSequence, paint: TextPaint, width: Int) : Layout(source, paint, width)

interface TextDirectionHeuristic {
    fun isRtl(charSequence: CharSequence, start: Int, count: Int): Boolean
}
object TextDirectionHeuristics {
    @JvmField val LTR: TextDirectionHeuristic = object : TextDirectionHeuristic {
        override fun isRtl(charSequence: CharSequence, start: Int, count: Int): Boolean = false
    }
    @JvmField val RTL: TextDirectionHeuristic = object : TextDirectionHeuristic {
        override fun isRtl(charSequence: CharSequence, start: Int, count: Int): Boolean = true
    }
    @JvmField val ANYRTL_LTR: TextDirectionHeuristic = LTR
    @JvmField val LOCALE: TextDirectionHeuristic = LTR
    @JvmField val FIRSTSTRONG_LTR: TextDirectionHeuristic = LTR
    @JvmField val FIRSTSTRONG_RTL: TextDirectionHeuristic = LTR
    @JvmField val HEURISTIC_FIRST_STRONG: TextDirectionHeuristic = LTR
    @JvmField val FIRSTSTRONG_LTR_DEFAULT: TextDirectionHeuristic = LTR
}
abstract class SegmentFinder {
    abstract fun nextStartBoundary(offset: Int, preceding: Boolean): Int
    abstract fun previousStartBoundary(offset: Int): Int
    abstract fun nextEndBoundary(offset: Int): Int
    abstract fun previousEndBoundary(offset: Int, following: Boolean): Int
}
class GraphemeClusterSegmentFinder(text: CharSequence, vararg args: Any?) : SegmentFinder() {
    override fun nextStartBoundary(offset: Int, preceding: Boolean): Int = offset + 1
    override fun previousStartBoundary(offset: Int): Int = offset - 1
    override fun nextEndBoundary(offset: Int): Int = offset + 1
    override fun previousEndBoundary(offset: Int, following: Boolean): Int = offset - 1
}

object TextUtils {
    @JvmStatic fun getCapsMode(cs: CharSequence?, off: Int, reqModes: Int): Int {
        if (cs == null) return 0
        var caps = 0
        val pos = off.coerceIn(0, cs.length)
        if ((reqModes and 1) != 0 && pos == 0) caps = caps or 1
        if ((reqModes and 2) != 0 && pos > 0) {
            val before = cs[pos - 1]
            if (before == '.' || before == '!' || before == '?' || before == '\n') caps = caps or 2
        }
        return caps
    }
    @JvmStatic fun getChars(s: CharSequence, start: Int, end: Int, dest: CharArray, destoff: Int) {
        for (i in start until end) dest[destoff + i - start] = s[i]
    }
    @JvmStatic fun isEmpty(str: CharSequence?): Boolean = str == null || str.length == 0
    @JvmStatic fun equals(a: CharSequence?, b: CharSequence?): Boolean = a.toString() == b.toString()
    @JvmStatic fun join(delimiter: CharSequence, vararg tokens: Any?): String = tokens.joinToString(delimiter.toString())
    @JvmStatic fun join(delimiter: CharSequence, tokens: Iterable<*>): String = tokens.joinToString(delimiter.toString())
    @JvmStatic fun split(text: String, expression: String): Array<String> = text.split(Regex(expression)).toTypedArray()
    @JvmStatic fun split(text: String, pattern: java.util.regex.Pattern): Array<String> = pattern.split(text)
    @JvmStatic fun concat(vararg text: CharSequence?): CharSequence {
        val sb = StringBuilder()
        for (t in text) if (t != null) sb.append(t)
        return sb.toString()
    }
    @JvmStatic fun isDigitsOnly(str: CharSequence?): Boolean {
        if (str == null) return false
        if (str.isEmpty()) return true
        for (i in 0 until str.length) if (!str[i].isDigit()) return false
        return true
    }
    @JvmStatic fun substring(text: CharSequence, start: Int, end: Int): String = text.subSequence(start, end).toString()
    @JvmStatic fun replace(template: CharSequence, vararg sources: String, destinations: CharSequence): CharSequence {
        var out = template.toString()
        for (i in sources.indices) out = out.replace(sources[i], destinations[i].toString())
        return out
    }
    @JvmStatic fun getTrimmedLength(s: CharSequence?): Int {
        if (s == null) return 0
        var start = 0; var end = s.length
        while (start < end && s[start].isWhitespace()) start++
        while (end > start && s[end - 1].isWhitespace()) end--
        return end - start
    }
    @JvmStatic fun htmlEncode(s: String): String = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    @JvmStatic fun truncateAt(t: CharSequence?, maxLength: Int, ellipsis: CharSequence?): CharSequence = t ?: ""
    @JvmStatic fun ellipsize(text: CharSequence?, p: TextPaint?, avail: Float, where: Any?): CharSequence {
        if (text == null) return ""
        val paint = p ?: TextPaint()
        if (paint.measureText(text.toString()) <= avail) return text
        val ell = "\u2026"
        val maxW = (avail - paint.measureText(ell)).coerceAtLeast(0f)
        val n = paint.breakText(text.toString(), 0, text.length, maxW, null)
        if (n <= 0) return ell
        val mode = (where as? TruncateAt) ?: TruncateAt.END
        return when (mode) {
            TruncateAt.START -> ell + text.subSequence(text.length - n, text.length)
            TruncateAt.MIDDLE -> {
                val half = n / 2
                text.subSequence(0, half).toString() + ell + text.subSequence(text.length - (n - half), text.length)
            }
            else -> text.subSequence(0, n).toString() + ell
        }
    }
    @JvmStatic fun getLayoutDirectionFromLocale(locale: java.util.Locale?): Int {
        val lang = locale?.language ?: return 0
        return if (lang in setOf("ar", "he", "fa", "ur")) 1 else 0
    }
    enum class TruncateAt { START, MIDDLE, END, MARQUEE }

    /** android.text.TextUtils.SimpleStringSplitter: splits a string on one char. */
    class SimpleStringSplitter(private val delimiter: Char) : StringSplitter, Iterator<String> {
        private var text: String = ""
        private var pos: Int = 0
        private var nextPos: Int = -1
        override fun setString(string: String?) { text = string ?: ""; pos = 0; nextPos = -1 }
        override fun iterator(): Iterator<String> = this
        override fun hasNext(): Boolean {
            if (nextPos >= 0) return true
            if (pos > text.length) return false
            if (pos == text.length) { nextPos = -2; return true }
            val i = text.indexOf(delimiter, pos)
            if (i < 0) { nextPos = text.length; return true }
            nextPos = i
            return true
        }
        override fun next(): String {
            if (!hasNext()) throw NoSuchElementException()
            if (nextPos == -2) { pos = text.length + 1; nextPos = -1; return "" }
            val start = pos
            val end = nextPos
            pos = end + 1
            nextPos = -1
            return text.substring(start, end)
        }
        fun remove() { throw UnsupportedOperationException("remove() is not supported") }
    }

    /** android.text.TextUtils.StringSplitter (legacy interface). */
    interface StringSplitter : Iterable<String> {
        fun setString(string: String?)
    }
}
