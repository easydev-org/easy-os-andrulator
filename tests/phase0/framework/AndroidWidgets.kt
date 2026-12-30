package android.widget

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.database.DataSetObservable
import android.database.DataSetObserver
import android.util.AttributeSet
import android.view.View
import android.view.ViewGroup


/** android.widget layouts are the same real ViewGroups as android.view.*. */
open class FrameLayout : android.view.FrameLayout {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    class LayoutParams : android.view.ViewGroup.MarginLayoutParams {
        var gravity: Int = -1
        constructor(w: Int, h: Int) : super(w, h)
        constructor(w: Int, h: Int, gravity: Int) : super(w, h) { this.gravity = gravity }
        constructor(source: android.view.ViewGroup.LayoutParams) : super(source.width, source.height)
        constructor(source: android.view.ViewGroup.MarginLayoutParams) : super(source)
    }
    override fun generateLayoutParams(attrs: AttributeSet?): ViewGroup.LayoutParams = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
    override fun generateLayoutParams(p: ViewGroup.LayoutParams?): ViewGroup.LayoutParams = if (p != null) LayoutParams(p) else LayoutParams(-2, -2)
    override fun checkLayoutParams(p: ViewGroup.LayoutParams?): Boolean = p is LayoutParams
    override fun generateDefaultLayoutParams(): LayoutParams = LayoutParams(-2, -2)
}

open class LinearLayout : android.view.LinearLayout {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    class LayoutParams : android.view.LinearLayout.LayoutParams {
        constructor(w: Int, h: Int) : super(w, h)
        constructor(w: Int, h: Int, weight: Float) : super(w, h) { this.weight = weight }
        constructor(source: android.view.ViewGroup.LayoutParams) : super(source.width, source.height)
        constructor(source: android.view.ViewGroup.MarginLayoutParams) : super(source)
        constructor(source: LayoutParams) : super(source.width, source.height) { weight = source.weight; gravity = source.gravity }
        constructor(context: Context?, attrs: AttributeSet?) : super(-2, -2)
        override fun toString(): String = "LinearLayout.LayoutParams(w=$width,h=$height,weight=$weight)"
    }
    override fun generateLayoutParams(attrs: AttributeSet?): ViewGroup.LayoutParams {
        val lp = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
        if (attrs != null) {
            for (i in 0 until attrs.getAttributeCount()) {
                val name = attrs.getAttributeName(i)
                if (name == "layout_weight") lp.weight = attrs.getAttributeValue(i)?.toFloatOrNull() ?: 0f
                else if (name == "layout_gravity") lp.gravity = attrs.getAttributeValue(i)?.toIntOrNull() ?: -1
            }
        }
        return lp
    }
    override fun checkLayoutParams(p: ViewGroup.LayoutParams?): Boolean = p is LayoutParams
    override fun generateLayoutParams(p: ViewGroup.LayoutParams?): ViewGroup.LayoutParams {
        if (p is LayoutParams) return LayoutParams(p)
        if (p is ViewGroup.MarginLayoutParams) return LayoutParams(p)
        if (p != null) return LayoutParams(p)
        return LayoutParams(-2, -2)
    }
    override fun generateDefaultLayoutParams(): LayoutParams = LayoutParams(-2, -2)
}

/** A real TextView: text, size, color, gravity, checked state, drawing. */
open class TextView : View {
    private var textValue: CharSequence = ""
    private var hintValue: CharSequence = ""
    private var textSizeValue: Float = 14f
    private var textColorValue: Int = 0xFF000000.toInt()
    private var gravityValue: Int = -1
    private var maxLinesValue: Int = Int.MAX_VALUE
    private var linesValue: Int = 0
    private var singleLineValue: Boolean = false
    private var checkedValue: Boolean = false
    private var textOnValue: CharSequence = ""
    private var textOffValue: CharSequence = ""
    private var selectableValue: Boolean = false
    private var inputTypeValue: Int = 0
    private var typefaceValue: android.graphics.Typeface? = null
    private var textWatchers: ArrayList<Any?> = ArrayList()
    private var compoundDrawables: Array<Any?> = arrayOf(null, null, null, null)
    private var compoundDrawablePadding: Int = 0
    private var lineCountValue: Int = -1
    private var imeOptionsValue: Int = 0
    private var editorActionListener: android.widget.TextView.OnEditorActionListener? = null
    private var paintFlagsValue: Int = 0
    private var emsValue: Int = -1
    private var maxEmsValue: Int = -1
    private var minEmsValue: Int = -1
    private var maxWidthValue: Int = Int.MAX_VALUE
    private var maxHeightValue: Int = Int.MAX_VALUE
    private var lineSpacingAdd: Float = 0f
    private var lineSpacingMult: Float = 1f
    private var movementMethodValue: Any? = null
    private var linksClickableValue: Boolean = true
    private var fontFeatureSettingsValue: String? = null
    private var textScaleXValue: Float = 1f
    private var horizontallyScrollingValue: Boolean = false
    private var shadowLayerValues: FloatArray = floatArrayOf(0f, 0f, 0f, 0f)
    private var compoundIntrinsicBounds: IntArray = intArrayOf(0, 0, 0, 0)
    private var lastSelectionStart: Int = 0
    private var lastSelectionEnd: Int = 0
    private var lastTextChanged: String? = null

    interface OnEditorActionListener {
        fun onEditorAction(v: TextView?, actionId: Int, event: android.view.KeyEvent?): Boolean
    }

    open fun setOnEditorActionListener(l: android.widget.TextView.OnEditorActionListener?) { editorActionListener = l }
    open fun getOnEditorActionListener(): android.widget.TextView.OnEditorActionListener? = editorActionListener
    internal fun getEditorActionListener(): android.widget.TextView.OnEditorActionListener? = editorActionListener
    open fun getImeOptions(): Int = imeOptionsValue
    open fun setImeOptions(o: Int) { imeOptionsValue = o }
    internal fun fireEditorAction(): Boolean {
        val l = editorActionListener ?: return false
        return l.onEditorAction(this, imeOptionsValue, null)
    }

    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)

    open fun addTextChangedListener(w: android.text.TextWatcher?) { if (w != null) textWatchers.add(w) }
    open fun removeTextChangedListener(w: android.text.TextWatcher?) { textWatchers.remove(w) }
    open fun addTextChangedListenerAny(w: Any?) { if (w != null) textWatchers.add(w) }
    private var transformationMethodValue: android.text.method.TransformationMethod? = null
    private var transformationMethodAny: Any? = null
    open fun setTransformationMethod(m: Any?) { transformationMethodAny = m; if (m is android.text.method.TransformationMethod) transformationMethodValue = m }
    open fun getTransformationMethod(): android.text.method.TransformationMethod? = transformationMethodValue
    enum class BufferType { NORMAL, SPANNABLE, EDITABLE }
    open fun setText(t: CharSequence?, type: BufferType?) { setText(t) }
    open fun setText(t: CharSequence?, type: BufferType?, notify: Boolean) { setText(t) }
    open fun getBufferType(): BufferType = BufferType.NORMAL
    internal fun setTextValue(t: CharSequence?) {
        val old = textValue
        val nv = t ?: ""
        textValue = nv
        layoutValue = null
        invalidate()
        // Dispatch TextWatcher callbacks when text changes (real Android
        // notifies after setText; IME/editor action and reactive UIs rely on it).
        if (old !== nv && (old.toString() != nv.toString() || textWatchers.isNotEmpty())) {
            for (w in ArrayList(textWatchers)) {
                try { (w as? android.text.TextWatcher)?.beforeTextChanged(old, 0, old.length, nv.length) } catch (e: Throwable) { }
            }
            try { onTextChanged(nv, 0, old.length, nv.length) } catch (e: Throwable) { }
            for (w in ArrayList(textWatchers)) {
                try { (w as? android.text.TextWatcher)?.onTextChanged(nv, 0, old.length, nv.length) } catch (e: Throwable) { }
            }
            for (w in ArrayList(textWatchers)) {
                try { (w as? android.text.TextWatcher)?.afterTextChanged(null) } catch (e: Throwable) { }
            }
        }
    }
    open fun setText(t: CharSequence?) { setTextValue(t) }
    open fun setText(resid: Int) { try { textValue = context!!.resources.getString(resid) } catch (e: Throwable) { } }
    open fun setText(resid: Int, type: BufferType?) { setText(resid) }
    open fun getText(): CharSequence = textValue
    open fun length(): Int = textValue.length
    open fun onTextChanged(text: CharSequence?, start: Int, before: Int, count: Int) { }
    private var filtersValue: Array<android.text.InputFilter?> = emptyArray()
    private var linkTextColorValue: Int = 0
    private var autoSizeTextTypeValue: Int = 0
    open fun setFilters(f: Array<out android.text.InputFilter?>?) {
        if (f == null) { filtersValue = emptyArray(); return }
        val out = Array<android.text.InputFilter?>(f.size) { i -> f[i] }
        filtersValue = out
    }
    open fun getFilters(): Array<android.text.InputFilter?> = filtersValue
    open fun setAutoSizeTextTypeWithDefaults(autoSizeTextType: Int) { autoSizeTextTypeValue = autoSizeTextType }
    open fun getAutoSizeTextType(): Int = autoSizeTextTypeValue
    open fun setAutoSizeTextTypeUniformWithConfiguration(min: Int, max: Int, step: Int, unit: Int) { autoSizeTextTypeValue = 1 }
    open fun setAutoSizeTextTypeUniformWithPresetSizes(presetSizes: IntArray?, unit: Int) { autoSizeTextTypeValue = 1 }
    open fun setLinkTextColor(color: Int) { linkTextColorValue = color }
    open fun getLinkTextColor(): Int = linkTextColorValue
    open fun setHint(h: CharSequence?) { hintValue = h ?: "" }
    open fun getHint(): CharSequence = hintValue
    open fun setTextSize(size: Float) { textSizeValue = size; layoutValue = null; invalidate() }
    open fun setTextSize(unit: Int, size: Float) { textSizeValue = size; invalidate() }
    open fun getTextSize(): Float = textSizeValue
    open fun setTextColor(color: Int) { textColorValue = color; invalidate() }
    open fun setTextColor(colors: android.content.res.ColorStateList?) {
        if (colors != null) { textColorValue = colors.getDefaultColor(); invalidate() }
    }
    open fun getTextColors(): android.content.res.ColorStateList = android.content.res.ColorStateList.valueOf(textColorValue)
    open fun getCurrentTextColor(): Int = textColorValue
    open fun setGravity(g: Int) { gravityValue = g }
    open fun getGravity(): Int = gravityValue
    open fun setMaxLines(m: Int) { maxLinesValue = m }
    open fun getMaxLines(): Int = maxLinesValue
    open fun setLines(l: Int) { linesValue = l }
    open fun setSingleLine(b: Boolean) { singleLineValue = b }
    open fun setSingleLine() { singleLineValue = true }
    open fun isSingleLine(): Boolean = singleLineValue
    open fun setChecked(c: Boolean) { checkedValue = c; invalidate() }
    open fun isChecked(): Boolean = checkedValue
    open fun setTextOn(t: CharSequence?) { textOnValue = t ?: "" }
    open fun setTextOff(t: CharSequence?) { textOffValue = t ?: "" }
    open fun setTextIsSelectable(b: Boolean) { selectableValue = b }
    open fun setInputType(t: Int) { inputTypeValue = t }
    open fun getInputType(): Int = inputTypeValue
    open fun setCompoundDrawables(l: android.graphics.drawable.Drawable?, t: android.graphics.drawable.Drawable?, r: android.graphics.drawable.Drawable?, b: android.graphics.drawable.Drawable?) { compoundDrawables = arrayOf(l, t, r, b); requestLayout(); invalidate() }
    open fun getCompoundDrawables(): Array<android.graphics.drawable.Drawable?> = arrayOf(compoundDrawables[0] as? android.graphics.drawable.Drawable, compoundDrawables[1] as? android.graphics.drawable.Drawable, compoundDrawables[2] as? android.graphics.drawable.Drawable, compoundDrawables[3] as? android.graphics.drawable.Drawable)
    open fun setCompoundDrawablesRelative(l: android.graphics.drawable.Drawable?, t: android.graphics.drawable.Drawable?, r: android.graphics.drawable.Drawable?, b: android.graphics.drawable.Drawable?) { compoundDrawables = arrayOf(l, t, r, b); requestLayout(); invalidate() }
    open fun getCompoundDrawablesRelative(): Array<android.graphics.drawable.Drawable?> = getCompoundDrawables()
    open fun setCompoundDrawablePadding(pad: Int) { compoundDrawablePadding = pad }
    open fun getCompoundDrawablePadding(): Int = compoundDrawablePadding
    open fun setCompoundDrawablesRelativeWithIntrinsicBounds(l: android.graphics.drawable.Drawable?, t: android.graphics.drawable.Drawable?, r: android.graphics.drawable.Drawable?, b: android.graphics.drawable.Drawable?) { setCompoundDrawablesRelative(l, t, r, b) }
    open fun setCompoundDrawablesRelativeWithIntrinsicBounds(l: Int, t: Int, r: Int, b: Int) { compoundIntrinsicBounds = intArrayOf(l, t, r, b) }
    open fun setCompoundDrawablesWithIntrinsicBounds(l: android.graphics.drawable.Drawable?, t: android.graphics.drawable.Drawable?, r: android.graphics.drawable.Drawable?, b: android.graphics.drawable.Drawable?) { setCompoundDrawablesRelative(l, t, r, b) }
    open fun setCompoundDrawablesWithIntrinsicBounds(l: Int, t: Int, r: Int, b: Int) { compoundIntrinsicBounds = intArrayOf(l, t, r, b) }
    open fun setTypeface(tf: Any?) { typefaceValue = tf as? android.graphics.Typeface; invalidate() }
    open fun setTypeface(tf: Any?, style: Int) { typefaceValue = tf as? android.graphics.Typeface; invalidate() }
    open fun getTypeface(): android.graphics.Typeface? = typefaceValue
    open fun getLineCount(): Int { if (lineCountValue < 0) lineCountValue = textValue.toString().count { it == '\n' } + 1; return lineCountValue }
    open fun getPaintFlags(): Int = paintFlagsValue
    private var layoutValue: android.text.Layout? = null
    open fun getLayout(): android.text.Layout? {
        if (layoutValue == null) {
            val tp = android.text.TextPaint()
            tp.setTextSize(if (textSizeValue > 0f) textSizeValue else 14f)
            tp.setColor(textColorValue)
            layoutValue = android.text.Layout(textValue, tp, if (measuredWidth > 0) measuredWidth else fixedWidth)
        }
        return layoutValue
    }
    internal fun invalidateLayout() { layoutValue = null }
    private var textAppearanceRes: Int = 0
    private var ellipsizeValue: Any? = null
    open fun setTextAppearance(style: Int) { textAppearanceRes = style; try { val ctx = context; if (ctx != null) setTextAppearance(ctx, style) } catch (e: Throwable) { } }
    open fun getTextAppearanceRes(): Int = textAppearanceRes
    open fun setLineSpacing(add: Float, mult: Float) { lineSpacingAdd = add; lineSpacingMult = mult }
    open fun setMovementMethod(m: Any?) { movementMethodValue = m }
    open fun setLinksClickable(b: Boolean) { linksClickableValue = b }
    private var allCapsValue: Boolean = false
    open fun setAllCaps(b: Boolean) { allCapsValue = b; invalidate() }
    open fun isAllCaps(): Boolean = allCapsValue
    private var letterSpacingValue: Float = 0f
    private var highlightColorValue: Int = 0
    private var hintTextColorValue: Int = 0
    private var minWidthValue: Int = 0
    private var lineHeightAdd: Int = 0
    private var lineHeightMult: Float = 1f
    private var textCursorDrawableValue: android.graphics.drawable.Drawable? = null
    private var keyListenerValue: android.text.method.KeyListener? = null
    private var editableFactoryValue: android.text.Editable.Factory? = null
    private var showSoftInputOnFocusValue: Boolean = true
    private var compoundDrawableTintListValue: android.content.res.ColorStateList? = null
    open fun setEllipsize(where: Any?) { ellipsizeValue = where; invalidate() }
    open fun getEllipsize(): Any? = ellipsizeValue
    open fun setLetterSpacing(l: Float) { letterSpacingValue = l }
    open fun getLetterSpacing(): Float = letterSpacingValue
    open fun setHighlightColor(c: Int) { highlightColorValue = c }
    open fun getHighlightColor(): Int = highlightColorValue
    open fun setHintTextColor(c: Int) { hintTextColorValue = c }
    open fun getHintTextColor(): Int = hintTextColorValue
    open fun setMinWidth(min: Int) { minWidthValue = min }
    open fun getMinWidth(): Int = minWidthValue
    open fun setLineHeight(lineHeight: Int, fontMetrics: Float) { lineHeightAdd = lineHeight; lineHeightMult = fontMetrics }
    open fun setShowSoftInputOnFocus(show: Boolean) { showSoftInputOnFocusValue = show }
    open fun getShowSoftInputOnFocus(): Boolean = showSoftInputOnFocusValue
    open fun setCompoundDrawableTintList(tint: android.content.res.ColorStateList?) { compoundDrawableTintListValue = tint }
    open fun getCompoundDrawableTintList(): android.content.res.ColorStateList? = compoundDrawableTintListValue
    private var paintValue: android.text.TextPaint? = null
    private var minHeightValue: Int = 0
    private var marqueeRepeatLimitValue: Int = 3
    open fun getPaint(): android.text.TextPaint {
        var p = paintValue
        if (p == null) { p = android.text.TextPaint(); p.setTextSize(if (textSizeValue > 0f) textSizeValue else 14f); p.setColor(textColorValue); paintValue = p }
        return p
    }
    open fun setMinHeight(min: Int) { minHeightValue = min }
    open fun getMinHeight(): Int = minHeightValue
    open fun setHintTextColors(colors: android.content.res.ColorStateList?) { if (colors != null) hintTextColorValue = colors.getDefaultColor() }
    open fun getHintTextColors(): android.content.res.ColorStateList? = android.content.res.ColorStateList.valueOf(hintTextColorValue)
    open fun setMarqueeRepeatLimit(limit: Int) { marqueeRepeatLimitValue = limit }
    open fun getMarqueeRepeatLimit(): Int = marqueeRepeatLimitValue
    override fun onCheckIsTextEditor(): Boolean = true
    open fun onSelectionChanged(selStart: Int, selEnd: Int) { }
    open fun getTextCursorDrawable(): android.graphics.drawable.Drawable? = textCursorDrawableValue
    open fun setTextCursorDrawable(d: android.graphics.drawable.Drawable?) { textCursorDrawableValue = d }
    open fun getKeyListener(): android.text.method.KeyListener? = keyListenerValue
    open fun setKeyListener(l: android.text.method.KeyListener?) { keyListenerValue = l }
    open fun setEditableFactory(f: android.text.Editable.Factory?) { editableFactoryValue = f }
    open fun getAutoSizeStepGranularity(): Int = -1
    open fun getCompoundPaddingLeft(): Int = getPaddingLeft()
    open fun getCompoundPaddingRight(): Int = getPaddingRight()
    open fun getCompoundPaddingTop(): Int = getPaddingTop()
    open fun getCompoundPaddingBottom(): Int = getPaddingBottom()
    open fun setFontFeatureSettings(s: String?) { fontFeatureSettingsValue = s }
    open fun setTextScaleX(s: Float) { textScaleXValue = s }
    private var includeFontPaddingValue: Boolean = true
    open fun setIncludeFontPadding(b: Boolean) { includeFontPaddingValue = b; invalidate() }
    open fun getIncludeFontPadding(): Boolean = includeFontPaddingValue
    open fun setEms(n: Int) { emsValue = n }
    open fun setMaxEms(n: Int) { maxEmsValue = n }
    open fun setMinEms(n: Int) { minEmsValue = n }
    open fun setMaxWidth(n: Int) { maxWidthValue = n }
    open fun setMaxHeight(n: Int) { maxHeightValue = n }
    open fun setHorizontallyScrolling(b: Boolean) { horizontallyScrollingValue = b }
    open fun setShadowLayer(a: Float, b: Float, c: Float, d: Int) { shadowLayerValues = floatArrayOf(a, b, c, d.toFloat()) }
    open fun setPaintFlags(f: Int) { paintFlagsValue = f }
    open fun append(t: CharSequence?) { textValue = textValue.toString() + (t ?: "") }
    open fun setTextAppearance(context: Context?, resId: Int) { textAppearanceRes = resId }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val wMode = MeasureSpec.getMode(widthMeasureSpec); val wSize = MeasureSpec.getSize(widthMeasureSpec)
        val hMode = MeasureSpec.getMode(heightMeasureSpec); val hSize = MeasureSpec.getSize(heightMeasureSpec)
        val t = textValue.toString()
        val paint = Paint(); paint.setTextSize(if (textSizeValue > 0f) textSizeValue else 14f)
        var tw = 0f
        var lines = 1
        if (t.isNotEmpty()) {
            for (line in t.split('\n')) tw = maxOf(tw, paint.measureText(line))
            lines = t.count { it == '\n' } + 1
        }
        var desiredW = kotlin.math.ceil(tw).toInt() + getPaddingLeft() + getPaddingRight()
        var desiredH = kotlin.math.ceil((if (textSizeValue > 0f) textSizeValue else 14f) * 1.3f * lines).toInt() + getPaddingTop() + getPaddingBottom()
        if (singleLineValue) { lines = 1; desiredH = kotlin.math.ceil((if (textSizeValue > 0f) textSizeValue else 14f) * 1.3f).toInt() + getPaddingTop() + getPaddingBottom() }
        var mw = desiredW; var mh = desiredH
        if (wMode == MeasureSpec.EXACTLY) mw = wSize
        else if (wMode == MeasureSpec.AT_MOST) mw = minOf(desiredW, wSize)
        if (hMode == MeasureSpec.EXACTLY) mh = hSize
        else if (hMode == MeasureSpec.AT_MOST) mh = minOf(desiredH, hSize)
        setMeasuredDimension(mw, mh)
    }
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val t = textValue.toString()
        if (t.isEmpty()) return
        val p = Paint()
        p.setColor(textColorValue)
        p.setTextSize(textSizeValue)
        val x = left + paddingLeft()
        val baseline = top + textSizeValue.toInt() + paddingTop()
        canvas.drawText(t, x.toFloat(), baseline.toFloat(), p)
    }
    private fun paddingLeft(): Int = getPaddingLeft()
    private fun paddingTop(): Int = getPaddingTop()
}

/** android.widget.TextClock: a TextView that renders the current time. */
open class TextClock : TextView {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    private var format12: String = "h:mm:ss aa"
    private var format24: String = "H:mm:ss"
    private var tz: String? = null
    open fun setFormat12Hour(f: CharSequence?) { if (f != null) format12 = f.toString() }
    open fun setFormat24Hour(f: CharSequence?) { if (f != null) format24 = f.toString() }
    open fun getFormat12Hour(): CharSequence = format12
    open fun getFormat24Hour(): CharSequence = format24
    open fun setTimeZone(t: String?) { tz = t }
    open fun getTimeZone(): String? = tz
    open fun is24HourModeEnabled(): Boolean = true
    private fun currentTimeText(): String {
        val ms = System.currentTimeMillis()
        val totalMin = ((ms / 60000) % 1440).toInt()
        val h24 = totalMin / 60; val mi = totalMin % 60
        return if (is24HourModeEnabled()) {
            String.format("%02d:%02d", h24, mi)
        } else {
            val h12 = if (h24 % 12 == 0) 12 else h24 % 12
            val ampm = if (h24 < 12) "AM" else "PM"
            String.format("%d:%02d %s", h12, mi, ampm)
        }
    }
    open fun refreshTime() { setText(currentTimeText(), BufferType.NORMAL) }
    override fun onAttachedToWindow() { super.onAttachedToWindow(); refreshTime() }
    override fun setVisibility(v: Int) {
        val was = getVisibility()
        super.setVisibility(v)
        if (v == 0 && was != 0) refreshTime()
    }
    override fun onVisibilityChanged(changedView: View?, visibility: Int) {
        if (visibility == 0) refreshTime()
    }
}

/** android.widget.DigitalClock: legacy TextView displaying the time. */
open class DigitalClock : TextView {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

/** android.widget.Chronometer: TextView showing elapsed time. */
open class Chronometer : TextView {
    private var chronometerTickListener: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    private var base: Long = 0
    private var started: Boolean = false
    open fun setBase(b: Long) { base = b }
    open fun getBase(): Long = base
    open fun start() { started = true }
    open fun stop() { started = false }
    open fun setOnChronometerTickListener(l: Any?) { chronometerTickListener = l }
    open fun getOnChronometerTickListener(): Any? = chronometerTickListener
    interface OnChronometerTickListener { fun onChronometerTick(chronometer: Chronometer?) }
}

open class AnalogClock : View {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

open class Button : TextView {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun compareTo(other: Any?): Int = if (other === this) 0 else 1
}

open class EditText : TextView {
    private var editableValue: android.text.SpannableStringBuilder? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    override fun setText(t: CharSequence?) {
        var e = editableValue
        if (e == null) { e = android.text.SpannableStringBuilder(); editableValue = e }
        e.clear(); e.append(t ?: "")
        setTextValue(e.toString())
    }
    override fun getText(): CharSequence {
        var e = editableValue
        if (e == null) {
            e = android.text.SpannableStringBuilder(super.getText().toString())
            editableValue = e
            setTextValue(e.toString())
        }
        return e
    }
    override fun append(t: CharSequence?) {
        var e = editableValue
        if (e == null) { getText(); e = editableValue }
        e?.append(t)
        setTextValue(e?.toString() ?: "")
    }
    private var selStart: Int = 0
    private var selEnd: Int = 0
    open fun setSelection(i: Int) { val n = getText().length; selStart = i.coerceIn(0, n); selEnd = selStart; onSelectionChanged(selStart, selEnd) }
    open fun setSelection(a: Int, b: Int) { val n = getText().length; selStart = a.coerceIn(0, n); selEnd = b.coerceIn(0, n); onSelectionChanged(selStart, selEnd) }
    open fun getSelectionStart(): Int = selStart
    open fun getSelectionEnd(): Int = selEnd
}

open class CompoundButton : Button {
    private var checked: Boolean = false
    private var onCheckedChangeListener: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    override fun setChecked(c: Boolean) { checked = c; super.setChecked(c) }
    override fun isChecked(): Boolean = checked
    private var buttonTintListValue: android.content.res.ColorStateList? = null
    private var buttonTintModeValue: Any? = null
    open fun setOnCheckedChangeListener(l: Any?) { onCheckedChangeListener = l }
    open fun setButtonTintList(l: android.content.res.ColorStateList?) { buttonTintListValue = l; invalidate() }
    open fun getButtonTintList(): android.content.res.ColorStateList? = buttonTintListValue
    open fun setButtonTintMode(m: Any?) { buttonTintModeValue = m; invalidate() }
    open fun getButtonTintMode(): Any? = buttonTintModeValue
    open fun toggle() { setChecked(!checked) }
}

open class CheckBox : CompoundButton {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

open class RadioButton : CompoundButton {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

open class RadioGroup : android.widget.LinearLayout {
    private var checkedId: Int = -1
    private var listener: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    class LayoutParams : android.view.LinearLayout.LayoutParams {
        constructor(w: Int, h: Int) : super(w, h)
        constructor(source: android.view.ViewGroup.LayoutParams) : super(source)
    }
    override fun checkLayoutParams(p: android.view.ViewGroup.LayoutParams?): Boolean = p is LayoutParams || p is android.view.LinearLayout.LayoutParams || p is android.view.ViewGroup.MarginLayoutParams
    open fun check(id: Int) {
        if (id == -1) { clearCheck(); return }
        val v = findViewById<View>(id)
        if (v is CompoundButton) { v.setChecked(true) }
        checkedId = id
    }
    open fun clearCheck() {
        if (checkedId != -1) {
            val v = findViewById<View>(checkedId)
            if (v is CompoundButton) v.setChecked(false)
        }
        checkedId = -1
    }
    open fun getCheckedRadioButtonId(): Int = checkedId
    open fun setOnCheckedChangeListener(l: Any?) { listener = l }
    open fun setOnCheckedStateChangeListener(l: Any?) { listener = l }
    override fun addView(v: View) {
        super.addView(v)
        if (v is CompoundButton && v.isChecked()) { checkedId = v.getId() }
    }
}

open class ToggleButton : CompoundButton {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

open class Switch : CompoundButton {
    private var showTextValue: Boolean = false
    private var thumbTintListValue: android.content.res.ColorStateList? = null
    private var trackTintListValue: android.content.res.ColorStateList? = null
    private var thumbTintModeValue: android.graphics.PorterDuff.Mode? = null
    private var trackTintModeValue: android.graphics.PorterDuff.Mode? = null
    private var thumbResourceValue: Int = 0
    private var trackResourceValue: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setShowText(b: Boolean) { showTextValue = b }
    open fun getShowText(): Boolean = showTextValue
    open fun setThumbTintList(tint: android.content.res.ColorStateList?) { thumbTintListValue = tint }
    open fun setTrackTintList(tint: android.content.res.ColorStateList?) { trackTintListValue = tint }
    open fun setThumbTintMode(mode: android.graphics.PorterDuff.Mode?) { thumbTintModeValue = mode }
    open fun setTrackTintMode(mode: android.graphics.PorterDuff.Mode?) { trackTintModeValue = mode }
    open fun setThumbResource(id: Int) { thumbResourceValue = id }
    open fun setTrackResource(id: Int) { trackResourceValue = id }
}

open class CheckedTextView : TextView {
    private var checkMarkDrawableValue: android.graphics.drawable.Drawable? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setCheckMarkDrawable(d: android.graphics.drawable.Drawable?) { checkMarkDrawableValue = d; invalidate() }
    open fun setCheckMarkDrawable(id: Int) { checkMarkDrawableValue = context?.resources?.getDrawable(id, context?.getTheme()); invalidate() }
    open fun getCheckMarkDrawable(): android.graphics.drawable.Drawable? = checkMarkDrawableValue
    open fun toggle() { setChecked(!isChecked()) }
}

open class ImageView : View {
    private var explicitBaseline: Int = -1
    fun setBaseline(baseline: Int) { explicitBaseline = baseline }
    private var drawableValue: android.graphics.drawable.Drawable? = null
    private var scaleTypeValue: ScaleType = ScaleType.FIT_CENTER
    private var adjustViewBoundsValue: Boolean = false
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setFrame(l: Int, t: Int, r: Int, b: Int): Boolean { val changed = left != l || top != t || right != r || bottom != b; left = l; top = t; right = r; bottom = b; return changed }
    private var imageTintListValue: android.content.res.ColorStateList? = null
    private var imageTintModeValue: android.graphics.PorterDuff.Mode? = null
    private var colorFilterValue: android.graphics.ColorFilter? = null
    private var baselineAlignBottomValue: Boolean = false
    private var imageLevelValue: Int = 0
    private var imageMatrixValue: android.graphics.Matrix? = null
    private var maxWidthValue: Int = 0
    private var maxHeightValue: Int = 0
    open fun clearColorFilter() { colorFilterValue = null }
    open fun setImageTintList(tint: android.content.res.ColorStateList?) { imageTintListValue = tint; invalidate() }
    open fun getImageTintList(): android.content.res.ColorStateList? = imageTintListValue
    open fun setImageTintMode(mode: android.graphics.PorterDuff.Mode?) { imageTintModeValue = mode }
    open fun getImageTintMode(): android.graphics.PorterDuff.Mode? = imageTintModeValue
    open fun setImageDrawable(d: android.graphics.drawable.Drawable?) { drawableValue = d; invalidate() }
    open fun setImageResource(resid: Int) { drawableValue = context?.resources?.getDrawable(resid, context?.getTheme()); invalidate() }
    open fun setImageBitmap(b: Any?) { if (b is android.graphics.Bitmap) setImageBitmap(b) }
    private var imageUriValue: android.net.Uri? = null
    private var imageIconValue: Any? = null
    open fun setImageURI(uri: android.net.Uri?) { imageUriValue = uri; drawableValue = if (uri != null) android.graphics.drawable.ColorDrawable(0) else null; invalidate() }
    fun getImageURI(): android.net.Uri? = imageUriValue
    open fun setImageIcon(icon: Any?) { imageIconValue = icon; drawableValue = if (icon != null) android.graphics.drawable.ColorDrawable(0) else null; invalidate() }
    fun getImageIcon(): Any? = imageIconValue
    open fun setColorFilter(color: Int) { colorFilterValue = android.graphics.PorterDuffColorFilter(color, android.graphics.PorterDuff.Mode.SRC_ATOP) }
    open fun setColorFilter(color: Int, mode: android.graphics.PorterDuff.Mode?) { colorFilterValue = android.graphics.PorterDuffColorFilter(color, mode ?: android.graphics.PorterDuff.Mode.SRC_ATOP) }
    open fun setColorFilter(cf: android.graphics.ColorFilter?) { colorFilterValue = cf }
    open fun setBaselineAlignBottom(aligned: Boolean) { baselineAlignBottomValue = aligned }
    open fun getBaselineAlignBottom(): Boolean = baselineAlignBottomValue
    open fun setImageLevel(level: Int) { imageLevelValue = level }
    open fun setImageMatrix(matrix: android.graphics.Matrix?) { imageMatrixValue = matrix }
    open fun getImageMatrix(): android.graphics.Matrix? = imageMatrixValue
    open fun setMaxWidth(w: Int) { maxWidthValue = w }
    open fun setMaxHeight(h: Int) { maxHeightValue = h }
    open fun getDrawable(): android.graphics.drawable.Drawable? = drawableValue
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val d = drawableValue ?: return
        val dw = d.getIntrinsicWidth(); val dh = d.getIntrinsicHeight()
        val vw = right - left; val vh = bottom - top
        if (vw <= 0 || vh <= 0) return
        if (dw <= 0 || dh <= 0) { d.setBounds(left, top, right, bottom) }
        else {
            when (scaleTypeValue) {
                ScaleType.FIT_XY -> d.setBounds(left, top, right, bottom)
                ScaleType.CENTER -> d.setBounds(left + (vw - dw) / 2, top + (vh - dh) / 2, left + (vw + dw) / 2, top + (vh + dh) / 2)
                else -> {
                    val sc = minOf(vw.toFloat() / dw, vh.toFloat() / dh)
                    val w = (dw * sc).toInt(); val h = (dh * sc).toInt()
                    val x = left + (vw - w) / 2; val y = top + (vh - h) / 2
                    d.setBounds(x, y, x + w, y + h)
                }
            }
        }
        try { d.draw(canvas) } catch (e: Throwable) { }
    }
    open fun setScaleType(t: ScaleType?) { if (t != null) scaleTypeValue = t }
    open fun getScaleType(): ScaleType = scaleTypeValue
    enum class ScaleType { MATRIX, FIT_XY, FIT_START, FIT_CENTER, FIT_END, CENTER, CENTER_CROP, CENTER_INSIDE }
    open fun setImageBitmap(b: android.graphics.Bitmap?) { drawableValue = if (b != null) android.graphics.drawable.BitmapDrawable(b) else null; invalidate() }
    private var backgroundResValue: Int = 0
    override fun setBackgroundResource(r: Int) { backgroundResValue = r; super.setBackgroundResource(r) }
    fun getBackgroundResource(): Int = backgroundResValue
    override fun setBackgroundDrawable(d: android.graphics.drawable.Drawable?) { setBackground(d) }
    open fun setAdjustViewBounds(b: Boolean) { adjustViewBoundsValue = b }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val wMode = MeasureSpec.getMode(widthMeasureSpec); val wSize = MeasureSpec.getSize(widthMeasureSpec)
        val hMode = MeasureSpec.getMode(heightMeasureSpec); val hSize = MeasureSpec.getSize(heightMeasureSpec)
        val d = drawableValue
        var dw = 0; var dh = 0
        if (d != null) { dw = d.getIntrinsicWidth(); dh = d.getIntrinsicHeight() }
        var mw = dw; var mh = dh
        if (wMode == MeasureSpec.EXACTLY) mw = wSize
        else if (wMode == MeasureSpec.AT_MOST) mw = if (dw > 0) minOf(dw, wSize) else 0
        if (hMode == MeasureSpec.EXACTLY) mh = hSize
        else if (hMode == MeasureSpec.AT_MOST) mh = if (dh > 0) minOf(dh, hSize) else 0
        setMeasuredDimension(mw, mh)
    }
}

open class ProgressBar : View {
    private var progress: Int = 0
    private var maxValue: Int = 100
    private var indeterminate: Boolean = false
    private var progressDrawableValue: android.graphics.drawable.Drawable? = android.graphics.drawable.ColorDrawable(0)
    // Android always provides an indeterminate drawable; theme utils call
    // getIndeterminateDrawable().setColorFilter(...) directly (Nextcloud).
    private var indeterminateDrawableValue: android.graphics.drawable.Drawable? = android.graphics.drawable.ColorDrawable(0)
    private var secondaryProgressDrawableValue: android.graphics.drawable.Drawable? = android.graphics.drawable.ColorDrawable(0)
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setProgress(p: Int) { progress = p; invalidate() }
    open fun getProgress(): Int = progress
    open fun setMax(m: Int) { maxValue = m }
    open fun getMax(): Int = maxValue
    open fun setIndeterminate(b: Boolean) { indeterminate = b }
    open fun isIndeterminate(): Boolean = indeterminate
    private var secondaryProgressValue: Int = 0
    open fun setSecondaryProgress(p: Int) { secondaryProgressValue = p }
    open fun getSecondaryProgress(): Int = secondaryProgressValue
    open fun setProgressDrawable(d: android.graphics.drawable.Drawable?) { progressDrawableValue = d }
    open fun getProgressDrawable(): android.graphics.drawable.Drawable? = progressDrawableValue
    open fun setIndeterminateDrawable(d: android.graphics.drawable.Drawable?) { indeterminateDrawableValue = d }
    open fun getIndeterminateDrawable(): android.graphics.drawable.Drawable? = indeterminateDrawableValue
    open fun setSecondaryProgressDrawable(d: android.graphics.drawable.Drawable?) { secondaryProgressDrawableValue = d }
    open fun getSecondaryProgressDrawable(): android.graphics.drawable.Drawable? = secondaryProgressDrawableValue
    private var progressTintListValue: android.content.res.ColorStateList? = null
    private var indeterminateTintListValue: android.content.res.ColorStateList? = null
    open fun setProgressTintList(l: android.content.res.ColorStateList?) { progressTintListValue = l }
    open fun getProgressTintList(): android.content.res.ColorStateList? = progressTintListValue
    open fun setIndeterminateTintList(l: android.content.res.ColorStateList?) { indeterminateTintListValue = l }
    open fun getIndeterminateTintList(): android.content.res.ColorStateList? = indeterminateTintListValue
    open fun incrementProgressBy(d: Int) { progress += d }
}

open class AbsSeekBar : ProgressBar {
    private var thumbOffsetValue: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setThumbOffset(o: Int) { thumbOffsetValue = o }
    open fun getThumbOffset(): Int = thumbOffsetValue
    private var thumbValue: android.graphics.drawable.Drawable? = android.graphics.drawable.ColorDrawable(0)
    open fun setThumb(d: android.graphics.drawable.Drawable?) { thumbValue = d }
    open fun getThumb(): android.graphics.drawable.Drawable? = thumbValue
    private var keyProgressIncrementValue: Int = 1
    open fun setKeyProgressIncrement(i: Int) { keyProgressIncrementValue = i }
    open fun getKeyProgressIncrement(): Int = keyProgressIncrementValue
}

open class SeekBar : AbsSeekBar {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    private var onSeekBarChangeListenerValue: Any? = null
    open fun setOnSeekBarChangeListener(l: Any?) { onSeekBarChangeListenerValue = l }
    fun getOnSeekBarChangeListener(): Any? = onSeekBarChangeListenerValue
}

open class RatingBar : ProgressBar {
    private var ratingValue: Float = 0f
    private var numStarsValue: Int = 5
    private var stepSizeValue: Float = 0.5f
    private var ratingListenerValue: Any? = null
    private var fromUserValue: Boolean = false
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setRating(r: Float) { ratingValue = r.coerceIn(0f, numStarsValue.toFloat()); fromUserValue = false }
    open fun getRating(): Float = ratingValue
    open fun setNumStars(n: Int) { numStarsValue = n; if (ratingValue > n) ratingValue = n.toFloat() }
    open fun getNumStars(): Int = numStarsValue
    open fun setStepSize(s: Float) { stepSizeValue = s }
    open fun getStepSize(): Float = stepSizeValue
    open fun setOnRatingBarChangeListener(l: Any?) { ratingListenerValue = l }
    fun getOnRatingBarChangeListener(): Any? = ratingListenerValue
    open fun setIsIndicator(b: Boolean) { }
    fun isFromUser(): Boolean = fromUserValue
}

open class ScrollView : FrameLayout {
    private var fillViewportValue: Boolean = false
    var scrollYValue: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setFillViewport(b: Boolean) { fillViewportValue = b }
    open fun isFillViewport(): Boolean = fillViewportValue
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        var contentH = 0
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            // Android ScrollView: measure the content with an UNSPECIFIED height so
            // tall content gets its full measured height (scrollable), and with
            // getChildMeasureSpec for the width so a MATCH_PARENT child of an
            // EXACTLY-sized ScrollView receives EXACTLY (its children like
            // TextInputLayout/EditText then fill the width instead of wrapping 0).
            val lp = c.getLayoutParams()
            val wSpec = getChildMeasureSpec(widthMeasureSpec, mPaddingLeft + mPaddingRight, lp?.width ?: ViewGroup.LayoutParams.MATCH_PARENT)
            c.measure(wSpec, MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED))
            if (c.measuredHeight > contentH) contentH = c.measuredHeight
        }
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            c.layout(l, t - scrollYValue, r, t - scrollYValue + c.measuredHeight)
        }
    }
    override fun scrollTo(x: Int, y: Int) { scrollYValue = y; super.scrollTo(x, y) }
    open fun fullScroll(direction: Int): Boolean = true
    open fun smoothScrollTo(x: Int, y: Int) { scrollTo(x, y) }
    open fun pageScroll(direction: Int): Boolean = true
}

open class HorizontalScrollView : FrameLayout {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun fullScroll(direction: Int): Boolean = true
    open fun smoothScrollTo(x: Int, y: Int) { scrollTo(x, y) }
}

open class AdapterView<T> : ViewGroup {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    interface OnItemClickListener { fun onItemClick(parent: AdapterView<*>?, view: View?, position: Int, id: Long) }
    interface OnItemLongClickListener { fun onItemLongClick(parent: AdapterView<*>?, view: View?, position: Int, id: Long): Boolean }
    interface OnItemSelectedListener {
        fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long)
        fun onNothingSelected(parent: AdapterView<*>?)
    }
    private var itemClickListener: OnItemClickListener? = null
    private var itemLongClickListener: OnItemLongClickListener? = null
    private var itemSelectedListener: OnItemSelectedListener? = null
    private var selectedPositionValue: Int = -1
    open fun setOnItemClickListener(l: OnItemClickListener?) { itemClickListener = l }
    open fun setOnItemLongClickListener(l: OnItemLongClickListener?) { itemLongClickListener = l }
    open fun setOnItemSelectedListener(l: OnItemSelectedListener?) { itemSelectedListener = l }
    open fun getSelectedItemPosition(): Int = selectedPositionValue
    private var selectedItemValue: Any? = null
    open fun setSelectedItemValue(v: Any?) { selectedItemValue = v }
    open fun getSelectedItem(): Any? = selectedItemValue
    open fun getSelectedItemId(): Long = selectedPositionValue.toLong()
}

interface Adapter {
    fun getCount(): Int
    fun getView(position: Int, convertView: View?, parent: ViewGroup?): View?
    fun getItem(position: Int): Any?
    fun getItemId(position: Int): Long
    fun hasStableIds(): Boolean = false
    fun isEmpty(): Boolean = getCount() == 0
    fun getItemViewType(position: Int): Int = 0
    fun getViewTypeCount(): Int = 1
    fun registerDataSetObserver(o: Any?) { }
    fun unregisterDataSetObserver(o: Any?) { }
}
interface ListAdapter : Adapter {
    fun areAllItemsEnabled(): Boolean = true
    fun isEnabled(position: Int): Boolean = true
}
interface ExpandableListAdapter {
    fun getGroupCount(): Int
    fun getChildrenCount(groupPosition: Int): Int
    fun getGroup(groupPosition: Int): Any?
    fun getChild(groupPosition: Int, childPosition: Int): Any?
    fun getGroupId(groupPosition: Int): Long
    fun getChildId(groupPosition: Int, childPosition: Int): Long
    fun hasStableIds(): Boolean
    fun getGroupView(groupPosition: Int, isExpanded: Boolean, convertView: View?, parent: ViewGroup?): View?
    fun getChildView(groupPosition: Int, childPosition: Int, isLastChild: Boolean, convertView: View?, parent: ViewGroup?): View?
    fun isChildSelectable(groupPosition: Int, childPosition: Int): Boolean
    fun areAllChildrenSelectable(): Boolean = true
    fun isEmpty(): Boolean = getGroupCount() == 0
    fun onGroupCollapsed(groupPosition: Int) { }
    fun onGroupExpanded(groupPosition: Int) { }
    fun registerDataSetObserver(o: Any?) { }
    fun unregisterDataSetObserver(o: Any?) { }
}
open class BaseExpandableListAdapter : ExpandableListAdapter {
    private val dataSetObservable: DataSetObservable = DataSetObservable()
    private var changedCount: Int = 0
    private var invalidatedCount: Int = 0
    constructor()
    override fun getGroupCount(): Int = 0
    override fun getChildrenCount(groupPosition: Int): Int = 0
    override fun getGroup(groupPosition: Int): Any? = null
    override fun getChild(groupPosition: Int, childPosition: Int): Any? = null
    override fun getGroupId(groupPosition: Int): Long = groupPosition.toLong()
    override fun getChildId(groupPosition: Int, childPosition: Int): Long = childPosition.toLong()
    override fun hasStableIds(): Boolean = false
    override fun getGroupView(groupPosition: Int, isExpanded: Boolean, convertView: View?, parent: ViewGroup?): View? = convertView
    override fun getChildView(groupPosition: Int, childPosition: Int, isLastChild: Boolean, convertView: View?, parent: ViewGroup?): View? = convertView
    override fun isChildSelectable(groupPosition: Int, childPosition: Int): Boolean = true
    open fun notifyDataSetChanged() { changedCount++; try { dataSetObservable.notifyChanged() } catch (e: Throwable) { } }
    open fun notifyDataSetInvalidated() { invalidatedCount++; try { dataSetObservable.notifyInvalidated() } catch (e: Throwable) { } }
    fun getChangedCount(): Int = changedCount
    fun getInvalidatedCount(): Int = invalidatedCount
    override fun registerDataSetObserver(observer: Any?) { if (observer is DataSetObserver) dataSetObservable.registerObserver(observer) }
    override fun unregisterDataSetObserver(observer: Any?) { if (observer is DataSetObserver) dataSetObservable.unregisterObserver(observer) }
}
interface SpinnerAdapter : Adapter {
    fun getDropDownView(position: Int, convertView: View?, parent: ViewGroup?): View? = getView(position, convertView, parent)
}

/** Base implementation of Adapter (real: subclasses override getCount/getView). */
open class BaseAdapter : ListAdapter, SpinnerAdapter {
    private val mDataSetObservable: DataSetObservable = DataSetObservable()
    private var countValue: Int = 0
    private var itemValue: Any? = null
    private var stableIdsValue: Boolean = false
    private var itemViewTypeValue: Int = 0
    private var viewTypeCountValue: Int = 1
    private var allItemsEnabledValue: Boolean = true
    private var enabledValue: Boolean = true
    constructor()
    override fun getCount(): Int = countValue
    fun setCount(n: Int) { countValue = n }
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View? = convertView
    override fun getDropDownView(position: Int, convertView: View?, parent: ViewGroup?): View? = getView(position, convertView, parent)
    override fun getItem(position: Int): Any? = itemValue
    fun setItem(v: Any?) { itemValue = v }
    override fun getItemId(position: Int): Long = position.toLong()
    override fun hasStableIds(): Boolean = stableIdsValue
    fun setHasStableIds(b: Boolean) { stableIdsValue = b }
    override fun areAllItemsEnabled(): Boolean = allItemsEnabledValue
    override fun isEnabled(position: Int): Boolean = enabledValue
    open fun notifyDataSetChanged() { mDataSetObservable.notifyChanged() }
    open fun notifyDataSetInvalidated() { mDataSetObservable.notifyInvalidated() }
    override fun isEmpty(): Boolean = getCount() == 0
    override fun getItemViewType(position: Int): Int = itemViewTypeValue
    fun setItemViewType(t: Int) { itemViewTypeValue = t }
    override fun getViewTypeCount(): Int = viewTypeCountValue
    fun setViewTypeCount(c: Int) { viewTypeCountValue = c }
    override fun registerDataSetObserver(o: Any?) {
        if (o is DataSetObserver) mDataSetObservable.registerObserver(o)
    }
    override fun unregisterDataSetObserver(o: Any?) {
        if (o is DataSetObserver) mDataSetObservable.unregisterObserver(o)
    }
}

/** Real ArrayAdapter backed by an in-memory list of items. */
open class ArrayAdapter<T> : BaseAdapter {
    private val items: ArrayList<T?> = ArrayList()
    private var contextValue: Context? = null
    private var resourceValue: Int = 0
    private var dropDownResource: Int = 0
    private var fieldId: Int = 0
    private var notifyOnChange: Boolean = true
    constructor(context: Context?, resource: Int) { contextValue = context; resourceValue = resource; dropDownResource = resource }
    constructor(context: Context?, resource: Int, textViewResourceId: Int) : this(context, resource) { fieldId = textViewResourceId }
    constructor(context: Context?, resource: Int, objects: Array<T?>?) : this(context, resource) { if (objects != null) for (o in objects) items.add(o) }
    constructor(context: Context?, resource: Int, textViewResourceId: Int, objects: Array<T?>?) : this(context, resource, textViewResourceId) { if (objects != null) for (o in objects) items.add(o) }
    constructor(context: Context?, resource: Int, objects: MutableList<T?>?) : this(context, resource) { if (objects != null) items.addAll(objects) }
    constructor(context: Context?, resource: Int, textViewResourceId: Int, objects: MutableList<T?>?) : this(context, resource, textViewResourceId) { if (objects != null) items.addAll(objects) }
    override fun getCount(): Int = items.size
    override fun getItem(position: Int): T? = if (position in items.indices) items[position] else null
    override fun getItemId(position: Int): Long = position.toLong()
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View? {
        val tv: TextView = (convertView as? TextView) ?: TextView()
        tv.context = contextValue
        val v = getItem(position)
        tv.setText(v?.toString() ?: "")
        return tv
    }
    open fun add(item: T?) { items.add(item); if (notifyOnChange) notifyDataSetChanged() }
    open fun addAll(collection: Collection<T?>?) { if (collection != null) items.addAll(collection); if (notifyOnChange) notifyDataSetChanged() }
    open fun addAll(vararg items2: T?) { for (x in items2) items.add(x); if (notifyOnChange) notifyDataSetChanged() }
    open fun insert(item: T?, index: Int) { if (index in 0..items.size) items.add(index, item) else items.add(item); if (notifyOnChange) notifyDataSetChanged() }
    open fun remove(item: T?) { items.remove(item); if (notifyOnChange) notifyDataSetChanged() }
    open fun clear() { items.clear(); if (notifyOnChange) notifyDataSetChanged() }
    open fun setNotifyOnChange(b: Boolean) { notifyOnChange = b }
    open fun setDropDownViewResource(resource: Int) { dropDownResource = resource }
    open fun getPosition(item: T?): Int = items.indexOf(item)
    open fun getContext(): Context? = contextValue
    open fun sort(cmp: Comparator<T?>?) { items.sortWith(cmp as Comparator<T?>); if (notifyOnChange) notifyDataSetChanged() }
}

/** Real CursorAdapter base (subclasses override newView/bindView). */
interface FilterQueryProvider {
    fun runQuery(constraint: CharSequence?): android.database.Cursor?
}
open class Filter {
    private var provider: FilterQueryProvider? = null
    private var results: Any? = null
    fun setProvider(p: FilterQueryProvider?) { provider = p }
    fun filter(constraint: CharSequence?) {
        val c = try { provider?.runQuery(constraint) } catch (e: Throwable) { null }
        results = c
    }
    fun filter(constraint: CharSequence?, listener: Any?) { filter(constraint) }
    open fun convertResultToString(resultValue: Any?): CharSequence = resultValue?.toString() ?: ""
}
open class CursorAdapter : BaseAdapter {
    private var cursorValue: android.database.Cursor? = null
    private var contextValue: Context? = null
    private var autoRequery: Boolean = true
    private var flagsValue: Int = 0
    private var filterValue: Filter = Filter()
    constructor(context: Context?, c: android.database.Cursor?, autoRequery: Boolean) { contextValue = context; cursorValue = c; this.autoRequery = autoRequery }
    constructor(context: Context?, c: android.database.Cursor?, flags: Int) { contextValue = context; cursorValue = c; flagsValue = flags }
    open fun getFilter(): Filter = filterValue
    open fun setFilterQueryProvider(p: FilterQueryProvider?) { filterQueryProviderValue = p; filterValue.setProvider(p) }
    private var filterQueryProviderValue: FilterQueryProvider? = null
    open fun getFilterQueryProvider(): FilterQueryProvider? = filterQueryProviderValue
    open fun getCursor(): android.database.Cursor? = cursorValue
    open fun changeCursor(cursor: android.database.Cursor?) { cursorValue = cursor; notifyDataSetChanged() }
    open fun swapCursor(cursor: android.database.Cursor?): android.database.Cursor? { val old = cursorValue; cursorValue = cursor; notifyDataSetChanged(); return old }
    override fun getCount(): Int = cursorValue?.getCount() ?: 0
    override fun getItem(position: Int): Any? = cursorValue
    override fun getItemId(position: Int): Long = position.toLong()
    override fun getView(position: Int, convertView: View?, parent: ViewGroup?): View? {
        if (convertView == null) return newView(contextValue, cursorValue, parent)
        bindView(convertView, contextValue, cursorValue)
        return convertView
    }
    open fun newView(context: Context?, cursor: android.database.Cursor?, parent: ViewGroup?): View? = null
    open fun bindView(view: View?, context: Context?, cursor: android.database.Cursor?) { }
    open fun convertToString(cursor: android.database.Cursor?): CharSequence = cursor?.getString(0) ?: ""
}

open class ListView : ViewGroup {
    private val headerViews: ArrayList<View> = ArrayList()
    private val footerViews: ArrayList<View> = ArrayList()
    private var adapterValue: android.widget.ListAdapter? = null
    private var onItemClickListener: Any? = null
    private var divider: Any? = null
    private var dividerHeight: Int = 0
    private var choiceModeValue: Int = 0
    private var dataSetObserver: DataSetObserver? = null
    private var itemsCanFocusValue: Boolean = false
    private var onItemLongClickListenerValue: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setItemsCanFocus(b: Boolean) { itemsCanFocusValue = b }
    open fun getItemsCanFocus(): Boolean = itemsCanFocusValue
    open fun setOnItemLongClickListener(l: Any?) { onItemLongClickListenerValue = l }
    fun getOnItemLongClickListener(): Any? = onItemLongClickListenerValue
    open fun getOnItemClickListener(): Any? = onItemClickListener
    open fun addHeaderView(v: View?) { if (v != null) { headerViews.add(v); addView(v) } }
    open fun addHeaderView(v: View?, data: Any?, isSelectable: Boolean) { addHeaderView(v) }
    open fun removeHeaderView(v: View?): Boolean { if (v == null) return false; val ok = headerViews.remove(v); removeView(v); return ok }
    open fun addFooterView(v: View?) { if (v != null) { footerViews.add(v); addView(v) } }
    open fun removeFooterView(v: View?): Boolean { if (v == null) return false; val ok = footerViews.remove(v); removeView(v); return ok }
    open fun getHeaderViewsCount(): Int = headerViews.size
    open fun getFooterViewsCount(): Int = footerViews.size
    private fun rebuildItems() {
        removeAllViews()
        val a = adapterValue ?: return
        val n = try { a.getCount() } catch (e: Throwable) { 0 }
        if (n <= 0) return
        for (i in 0 until n) {
            val v = try { a.getView(i, null, this) } catch (e: Throwable) { null }
            if (v != null) {
                if (v.getLayoutParams() == null) v.setLayoutParams(ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
                addView(v)
            }
        }
        requestLayout()
        invalidate()
    }
    open fun setAdapter(a: ListAdapter?) {
        val old = adapterValue
        if (old != null && dataSetObserver != null) {
            try { old.unregisterDataSetObserver(dataSetObserver) } catch (e: Throwable) { }
        }
        adapterValue = a
        if (a != null) {
            val obs = object : DataSetObserver() {
                override fun onChanged() { rebuildItems() }
                override fun onInvalidated() { rebuildItems() }
            }
            dataSetObserver = obs
            try { a.registerDataSetObserver(obs) } catch (e: Throwable) { }
        }
        rebuildItems()
    }
    open fun setAdapter(a: Adapter?) { setAdapter(a as? ListAdapter) }
    open fun getAdapter(): ListAdapter? = adapterValue
    open fun setOnItemClickListener(l: Any?) { onItemClickListener = l }
    open fun setDivider(d: Any?) { divider = d }
    open fun setDividerHeight(h: Int) { dividerHeight = h }
    open fun setChoiceMode(m: Int) { choiceModeValue = m }
    private var selectedPosition: Int = -1
    private var emptyView: View? = null
    private var stackFromBottom: Boolean = false
    private var fastScrollEnabled: Boolean = false
    private var textFilterEnabled: Boolean = false
    private var transcriptMode: Int = 0
    private var cacheColorHint: Int = 0
    private var selector: Any? = null
    private var scrollYList: Int = 0
    open fun setEmptyView(v: View?) { emptyView = v }
    open fun getEmptyView(): View? = emptyView
    open fun setSelection(pos: Int) { selectedPosition = pos }
    open fun smoothScrollToPosition(pos: Int) { selectedPosition = pos }
    open fun getCount(): Int = adapterValue?.getCount() ?: 0
    open fun getFirstVisiblePosition(): Int = if (selectedPosition > 0) selectedPosition else 0
    open fun getLastVisiblePosition(): Int = maxOf(getCount() - 1, getFirstVisiblePosition())
    open fun canScrollList(d: Int): Boolean { val n = getCount(); return if (d > 0) getFirstVisiblePosition() < n - 1 else getFirstVisiblePosition() > 0 }
    open fun scrollListBy(d: Int) { scrollYList += d }
    open fun setStackFromBottom(b: Boolean) { stackFromBottom = b }
    open fun setFastScrollEnabled(b: Boolean) { fastScrollEnabled = b }
    open fun setTextFilterEnabled(b: Boolean) { textFilterEnabled = b }
    open fun setTranscriptMode(m: Int) { transcriptMode = m }
    open fun setCacheColorHint(c: Int) { cacheColorHint = c }
    open fun setSelector(s: Any?) { selector = s }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }
}

open class TableLayout : android.widget.LinearLayout {
    private val stretchableColumns = java.util.HashSet<Int>()
    private val shrinkableColumns = java.util.HashSet<Int>()
    private val collapsedColumns = java.util.HashSet<Int>()
    private var stretchAllColumnsValue: Boolean = false
    private var shrinkAllColumnsValue: Boolean = false
    private var stripEnabledValue: Boolean = false
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setColumnStretchable(column: Int, stretchable: Boolean) { if (stretchable) stretchableColumns.add(column) else stretchableColumns.remove(column) }
    open fun setColumnShrinkable(column: Int, shrinkable: Boolean) { if (shrinkable) shrinkableColumns.add(column) else shrinkableColumns.remove(column) }
    open fun setColumnCollapsed(column: Int, collapsed: Boolean) { if (collapsed) collapsedColumns.add(column) else collapsedColumns.remove(column) }
    open fun setStretchAllColumns(stretchAll: Boolean) { stretchAllColumnsValue = stretchAll }
    open fun setShrinkAllColumns(shrinkAll: Boolean) { shrinkAllColumnsValue = shrinkAll }
    open fun setStripEnabled(stripEnabled: Boolean) { stripEnabledValue = stripEnabled }
    open fun isColumnStretchable(column: Int): Boolean = stretchAllColumnsValue || stretchableColumns.contains(column)
    open fun isColumnShrinkable(column: Int): Boolean = shrinkAllColumnsValue || shrinkableColumns.contains(column)
    open fun isColumnCollapsed(column: Int): Boolean = collapsedColumns.contains(column)
}

open class TableRow : android.widget.LinearLayout {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun getVirtualChildAt(i: Int): View? = getChildAt(i)
    open fun getVirtualChildCount(): Int = getChildCount()
    override fun checkLayoutParams(p: ViewGroup.LayoutParams?): Boolean = p is android.view.LinearLayout.LayoutParams || p is ViewGroup.MarginLayoutParams
}

open class ExpandableListView : ListView {
    private var expandableAdapter: ExpandableListAdapter? = null
    private val expandedGroups = java.util.HashSet<Int>()
    private var groupExpandListener: Any? = null
    private var groupCollapseListener: Any? = null
    private var childClickListener: Any? = null
    private var groupClickListener: Any? = null
    private var indicatorLeft: Int = 0; private var indicatorRight: Int = 0
    private var childIndicatorLeft: Int = 0; private var childIndicatorRight: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setAdapter(a: ExpandableListAdapter?) { expandableAdapter = a; expandedGroups.clear() }
    open fun getExpandableListAdapter(): ExpandableListAdapter? = expandableAdapter
    open fun getFlatListPosition(packedPosition: Long): Int {
        val group = android.widget.ExpandableListView.getPackedPositionGroup(packedPosition)
        val child = android.widget.ExpandableListView.getPackedPositionChild(packedPosition)
        if (group < 0) return -1
        var pos = 0
        val a = expandableAdapter ?: return group
        for (g in 0 until group) {
            pos += 1
            if (expandedGroups.contains(g)) pos += a.getChildrenCount(g)
        }
        if (child >= 0) pos += child + 1
        return pos
    }
    open fun expandGroup(groupPos: Int): Boolean = expandGroup(groupPos, false)
    open fun expandGroup(groupPos: Int, animate: Boolean): Boolean { val added = expandedGroups.add(groupPos); if (added) { try { (groupExpandListener as? OnGroupExpandListener)?.onGroupExpand(groupPos) } catch (e: Throwable) { } }; return added }
    open fun collapseGroup(groupPos: Int): Boolean = collapseGroup(groupPos, false)
    open fun collapseGroup(groupPos: Int, animate: Boolean): Boolean { val removed = expandedGroups.remove(groupPos); if (removed) { try { (groupCollapseListener as? OnGroupCollapseListener)?.onGroupCollapse(groupPos) } catch (e: Throwable) { } }; return removed }
    open fun isGroupExpanded(groupPosition: Int): Boolean = expandedGroups.contains(groupPosition)
    open fun setOnGroupExpandListener(l: Any?) { groupExpandListener = l }
    open fun setOnGroupCollapseListener(l: Any?) { groupCollapseListener = l }
    open fun setOnChildClickListener(l: Any?) { childClickListener = l }
    open fun setOnGroupClickListener(l: Any?) { groupClickListener = l }
    open fun setIndicatorBounds(left: Int, right: Int) { indicatorLeft = left; indicatorRight = right }
    open fun setChildIndicatorBounds(left: Int, right: Int) { childIndicatorLeft = left; childIndicatorRight = right }
    open fun getExpandableListPosition(flatListPosition: Int): Long = 0L
    interface OnGroupExpandListener { fun onGroupExpand(groupPosition: Int) }
    interface OnGroupCollapseListener { fun onGroupCollapse(groupPosition: Int) }
    companion object {
        @JvmStatic fun getPackedPositionForGroup(groupPosition: Int): Long = packExpandable(groupPosition, 0, 0)
        @JvmStatic fun getPackedPositionForChild(groupPosition: Int, childPosition: Int): Long = packExpandable(groupPosition, 1, childPosition)
        @JvmStatic fun getPackedPositionType(packedPosition: Long): Int = ((packedPosition shr 32) and 0xFF).toInt()
        @JvmStatic fun getPackedPositionGroup(packedPosition: Long): Int = (packedPosition and 0xFFFFFFFFL).toInt()
        @JvmStatic fun getPackedPositionChild(packedPosition: Long): Int = ((packedPosition shr 40) and 0xFFFFFF).toInt()
        private fun packExpandable(group: Int, type: Int, child: Int): Long = ((type.toLong() and 0xFF) shl 32) or ((child.toLong() and 0xFFFFFF) shl 40) or (group.toLong() and 0xFFFFFFFFL)
    }
}

open class GridView : ViewGroup {
    private var adapterValue: Any? = null
    private var numColumns: Int = 1
    private var onItemClickListenerValue: Any? = null
    private var onItemLongClickListenerValue: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setAdapter(a: Any?) { adapterValue = a }
    open fun getAdapter(): Any? = adapterValue
    open fun setNumColumns(n: Int) { numColumns = n }
    open fun getNumColumns(): Int = numColumns
    open fun setOnItemClickListener(l: Any?) { onItemClickListenerValue = l }
    fun getOnItemClickListener(): Any? = onItemClickListenerValue
    open fun setOnItemLongClickListener(l: Any?) { onItemLongClickListenerValue = l }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), MeasureSpec.getSize(heightMeasureSpec))
    }
}

open class RelativeLayout : ViewGroup {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    class LayoutParams : ViewGroup.MarginLayoutParams {
        val rules: HashMap<Int, Int> = HashMap()
        constructor(w: Int, h: Int) : super(w, h)
        constructor(source: ViewGroup.LayoutParams) : super(source.width, source.height)
        fun addRule(verb: Int) { rules.put(verb, 0) }
        fun addRule(verb: Int, subject: Int) { rules.put(verb, subject) }
        fun removeRule(verb: Int) { rules.remove(verb) }
        fun getRules(): IntArray = IntArray(0)
    }
    override fun generateLayoutParams(attrs: AttributeSet?): ViewGroup.LayoutParams = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            val lp = c.getLayoutParams()
            val lpW = lp?.width ?: ViewGroup.LayoutParams.WRAP_CONTENT
            val lpH = lp?.height ?: ViewGroup.LayoutParams.WRAP_CONTENT
            val cw = if (lpW > 0) lpW else w
            val ch = if (lpH > 0) lpH else h
            // MATCH_PARENT children of an EXACTLY-measured parent get an
            // EXACTLY spec (Android getChildMeasureSpec semantics); other
            // children keep the legacy AT_MOST behavior.
            val wSpec = if (lpW == ViewGroup.LayoutParams.MATCH_PARENT && MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY)
                MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY)
            else MeasureSpec.makeMeasureSpec(cw, MeasureSpec.AT_MOST)
            val hSpec = if (lpH == ViewGroup.LayoutParams.MATCH_PARENT && MeasureSpec.getMode(heightMeasureSpec) == MeasureSpec.EXACTLY)
                MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY)
            else MeasureSpec.makeMeasureSpec(ch, MeasureSpec.AT_MOST)
            c.measure(wSpec, hSpec)
        }
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            val cw = c.measuredWidth; val ch = c.measuredHeight
            c.layout(l, t, l + cw, t + ch)
        }
    }
    companion object {
        const val TRUE = -1
        const val ALIGN_PARENT_TOP = 10
        const val ALIGN_PARENT_BOTTOM = 12
        const val ALIGN_PARENT_LEFT = 9
        const val ALIGN_PARENT_RIGHT = 11
        const val CENTER_HORIZONTAL = 14
        const val CENTER_VERTICAL = 15
        const val CENTER_IN_PARENT = 13
        const val BELOW = 3
        const val ABOVE = 2
        const val LEFT_OF = 0
        const val RIGHT_OF = 1
        const val ALIGN_TOP = 6
        const val ALIGN_BOTTOM = 8
        const val ALIGN_LEFT = 5
        const val ALIGN_RIGHT = 7
        const val ALIGN_BASELINE = 4
        const val START_OF = 16
        const val END_OF = 17
        const val ALIGN_START = 18
        const val ALIGN_END = 19
        const val ALIGN_WITH_PARENT_IF_MISSING = 20
    }
}

open class Toolbar : ViewGroup {
    private var titleValue: CharSequence = ""
    private var subtitleValue: CharSequence = ""
    private var navigationIconValue: android.graphics.drawable.Drawable? = null
    private var navigationOnClickListener: Any? = null
    private var menuItemClickListener: Any? = null
    private var logoValue: android.graphics.drawable.Drawable? = null
    private var titleTextColorValue: Int = 0
    private var subtitleTextColorValue: Int = 0
    private var contentInsetStartWithNavigationValue: Int = 0
    private var inflatedMenuId: Int = 0
    private var menuValue: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setTitle(t: CharSequence?) { titleValue = t ?: "" }
    open fun setTitle(id: Int) { titleValue = context?.resources?.getText(id) ?: "" }
    open fun getTitle(): CharSequence = titleValue
    open fun setSubtitle(t: CharSequence?) { subtitleValue = t ?: "" }
    open fun getSubtitle(): CharSequence = subtitleValue
    open fun setNavigationIcon(i: android.graphics.drawable.Drawable?) { navigationIconValue = i }
    open fun setNavigationIcon(id: Int) { navigationIconValue = context?.resources?.getDrawable(id, context?.getTheme()) }
    open fun getNavigationIcon(): android.graphics.drawable.Drawable? = navigationIconValue
    open fun setNavigationOnClickListener(l: Any?) { navigationOnClickListener = l }
    open fun setOnMenuItemClickListener(l: Any?) { menuItemClickListener = l }
    open fun setLogo(id: Int) { logoValue = context?.resources?.getDrawable(id, context?.getTheme()) }
    open fun setTitleTextColor(c: Int) { titleTextColorValue = c }
    open fun setSubtitleTextColor(c: Int) { subtitleTextColorValue = c }
    open fun setContentInsetStartWithNavigation(i: Int) { contentInsetStartWithNavigationValue = i }
    open fun inflateMenu(id: Int) { inflatedMenuId = id }
    open fun getMenu(): Any? = menuValue
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), if (fixedHeight > 0) fixedHeight else 48)
    }
}

open class Space : View {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
}

open class ImageButton : ImageView {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
}

open class AutoCompleteTextView : EditText {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun convertSelectionToString(selectedItem: Any?): CharSequence = selectedItem?.toString() ?: ""
    private var lastFilterText: CharSequence? = null
    private var filterCount: Int = 0
    open fun performFiltering(text: CharSequence?, keyCode: Int) { lastFilterText = text; filterCount++ }
    fun getLastFilterText(): CharSequence? = lastFilterText
    fun getFilterCount(): Int = filterCount
    open fun setAdapter(a: Any?) { adapterValue = a }
    private var thresholdValue: Int = 2
    private var dropDownAnchorValue: Int = 0
    open fun setThreshold(t: Int) { thresholdValue = t }
    open fun getThreshold(): Int = thresholdValue
    open fun getDropDownAnchor(): Int = dropDownAnchorValue
    open fun setDropDownAnchor(id: Int) { dropDownAnchorValue = id }
    private var onItemSelectedListener: Any? = null
    open fun setOnItemSelectedListener(l: Any?) { onItemSelectedListener = l }
    private var adapterValue: Any? = null
    open fun setAdapter2(a: Any?) { adapterValue = a }
    open fun getAdapter(): android.widget.ListAdapter? = adapterValue as? android.widget.ListAdapter
    private var dropDownBackground: android.graphics.drawable.Drawable? = null
    open fun getDropDownBackground(): android.graphics.drawable.Drawable? = dropDownBackground
    private var dismissListener: OnDismissListener? = null
    open fun setOnDismissListener(l: OnDismissListener?) { dismissListener = l }
    open fun setText(text: CharSequence?, notify: Boolean) { setText(text) }
    interface OnDismissListener { fun onDismiss() }
    open fun setDropDownBackgroundResource(id: Int) { dropDownBackground = context?.resources?.getDrawable(id, context?.getTheme()) }
    open fun setDropDownBackgroundDrawable(d: android.graphics.drawable.Drawable?) { dropDownBackground = d }
    private var itemClickListener: Any? = null
    open fun setOnItemClickListener(l: Any?) { itemClickListener = l }
}

open class MultiAutoCompleteTextView : AutoCompleteTextView {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
}

open class Spinner : ViewGroup {
    private var adapterValue: Any? = null
    private var selectedPosition: Int = 0
    private var selectedItemListenerValue: Any? = null
    private var dropDownWidthValue: Int = -2
    private var promptValue: CharSequence? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setAdapter(a: Any?) { adapterValue = a }
    open fun getAdapter(): Any? = adapterValue
    open fun setSelection(p: Int) { selectedPosition = p }
    open fun setSelection(position: Int, animate: Boolean) { selectedPosition = position }
    open fun getSelectedItemPosition(): Int = selectedPosition
    open fun getSelectedItem(): Any? {
        val a = adapterValue as? android.widget.ListAdapter ?: return null
        return if (selectedPosition in 0 until a.getCount()) a.getItem(selectedPosition) else null
    }
    open fun setOnItemSelectedListener(l: Any?) { selectedItemListenerValue = l }
    fun getOnItemSelectedListener(): Any? = selectedItemListenerValue
    open fun setDropDownWidth(w: Int) { dropDownWidthValue = w }
    open fun getDropDownWidth(): Int = dropDownWidthValue
    open fun setPrompt(p: CharSequence?) { promptValue = p }
    open fun getPrompt(): CharSequence? = promptValue
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), if (fixedHeight > 0) fixedHeight else 48)
    }
}

open class ViewAnimator : ViewGroup {
    private var displayedChild: Int = 0
    private var inAnimationValue: Any? = null
    private var outAnimationValue: Any? = null
    private var animateFirstView: Boolean = true
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    open fun setDisplayedChild(which: Int) { displayedChild = which; invalidate() }
    open fun getDisplayedChild(): Int = displayedChild
    open fun showNext() { if (getChildCount() > 0) displayedChild = (displayedChild + 1) % getChildCount() }
    open fun showPrevious() { if (getChildCount() > 0) displayedChild = if (displayedChild <= 0) getChildCount() - 1 else displayedChild - 1 }
    open fun setInAnimation(a: Any?) { inAnimationValue = a }
    open fun setOutAnimation(a: Any?) { outAnimationValue = a }
    open fun getInAnimation(): Any? = inAnimationValue
    open fun getOutAnimation(): Any? = outAnimationValue
    open fun setAnimateFirstView(b: Boolean) { animateFirstView = b }
    open fun getAnimateFirstView(): Boolean = animateFirstView
    private var inAnimationRes: Int = 0
    private var outAnimationRes: Int = 0
    open fun setInAnimation(context: Context?, resId: Int) { inAnimationRes = resId; inAnimationValue = resId }
    open fun setOutAnimation(context: Context?, resId: Int) { outAnimationRes = resId; outAnimationValue = resId }
    fun getInAnimationRes(): Int = inAnimationRes
    fun getOutAnimationRes(): Int = outAnimationRes
    override fun addView(v: View, index: Int, params: ViewGroup.LayoutParams?) { super.addView(v, index, params) }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        var maxW = 0; var maxH = 0
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            c.measure(widthMeasureSpec, heightMeasureSpec)
            if (c.measuredWidth > maxW) maxW = c.measuredWidth
            if (c.measuredHeight > maxH) maxH = c.measuredHeight
        }
        val wMode = MeasureSpec.getMode(widthMeasureSpec); val hMode = MeasureSpec.getMode(heightMeasureSpec)
        val w = if (wMode == MeasureSpec.EXACTLY) MeasureSpec.getSize(widthMeasureSpec) else maxW
        val h = if (hMode == MeasureSpec.EXACTLY) MeasureSpec.getSize(heightMeasureSpec) else maxH
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }
}

open class ViewSwitcher : ViewAnimator {
    interface ViewFactory { fun makeView(): View }
    private var factory: ViewFactory? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setFactory(f: ViewFactory?) { factory = f }
    open fun getFactory(): ViewFactory? = factory
    override fun addView(v: View, index: Int, params: ViewGroup.LayoutParams?) { super.addView(v, index, params) }
}

open class ImageSwitcher : ViewSwitcher {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setImageResource(resId: Int) {
        val iv = (if (getChildCount() > 0) getChildAt(0) else null) as? ImageView
        if (iv != null) iv.setImageResource(resId)
    }
    open fun setImageDrawable(d: android.graphics.drawable.Drawable?) {
        val iv = (if (getChildCount() > 0) getChildAt(0) else null) as? ImageView
        if (iv != null) iv.setImageDrawable(d)
    }
    private var imageUriValue: android.net.Uri? = null
    open fun setImageURI(u: android.net.Uri?) {
        imageUriValue = u
        val iv = (if (getChildCount() > 0) getChildAt(0) else null) as? ImageView
        iv?.setImageURI(u)
    }
    fun getImageURI(): android.net.Uri? = imageUriValue
    open fun getDrawable(): android.graphics.drawable.Drawable? = ((if (getChildCount() > 0) getChildAt(0) else null) as? ImageView)?.getDrawable()
}

open class TextSwitcher : ViewSwitcher {
    private var currentTextValue: CharSequence = ""
    private var setTextCount: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    open fun setText(t: CharSequence?) { setTextCount++; currentTextValue = t ?: ""; (if (getChildCount() > 0) getChildAt(0) else null)?.let { (it as? TextView)?.setText(t) } }
    open fun setCurrentText(t: CharSequence?) { currentTextValue = t ?: ""; (if (getChildCount() > 0) getChildAt(0) else null)?.let { (it as? TextView)?.setText(t) } }
    open fun getCurrentText(): CharSequence = currentTextValue
    fun getSetTextCount(): Int = setTextCount
}

open class CheckedTextView2 : CheckedTextView()

/** Minimal GridLayout: grid container with row/column specs. */
open class GridLayout : ViewGroup {
    private var rowsValue: Int = 0
    private var colsValue: Int = 0
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    class LayoutParams : ViewGroup.MarginLayoutParams {
        var rowSpec: Any? = null
        var columnSpec: Any? = null
        constructor(w: Int, h: Int) : super(w, h)
        constructor(source: ViewGroup.LayoutParams) : super(source.width, source.height)
    }
    class Spec {
        companion object {
            @JvmStatic fun row(start: Int): Spec = Spec()
            @JvmStatic fun row(start: Int, size: Int): Spec = Spec()
            @JvmStatic fun column(start: Int): Spec = Spec()
            @JvmStatic fun column(start: Int, size: Int): Spec = Spec()
            @JvmStatic fun spec(start: Int, size: Int): Spec = Spec()
        }
    }
    fun setRowCount(n: Int) { rowsValue = n }
    fun setColumnCount(n: Int) { colsValue = n }
    fun getRowCount(): Int = rowsValue
    fun getColumnCount(): Int = colsValue
    override fun generateLayoutParams(attrs: AttributeSet?): ViewGroup.LayoutParams = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
    override fun generateLayoutParams(p: ViewGroup.LayoutParams?): ViewGroup.LayoutParams = if (p != null) LayoutParams(p) else LayoutParams(-2, -2)
    override fun generateDefaultLayoutParams(): ViewGroup.LayoutParams = LayoutParams(-2, -2)
    override fun checkLayoutParams(p: ViewGroup.LayoutParams?): Boolean = p is LayoutParams
}

open class AbsListView : ViewGroup {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    private var scrollListener: OnScrollListener? = null
    private var drawSelectorOnTop: Boolean = false
    private var selectedPosition: Int = -1
    private var selectionTop: Int = 0
    private var fastScrollEnabled: Boolean = false
    private var smoothScrollbarEnabled: Boolean = true
    private var layoutGeneration: Int = 0
    open fun setOnScrollListener(l: OnScrollListener?) { scrollListener = l }
    open fun getOnScrollListener(): OnScrollListener? = scrollListener
    open fun invalidateViews() { requestLayout(); invalidate() }
    open fun layoutChildren() { layoutGeneration += 1; requestLayout() }
    open fun setDrawSelectorOnTop(onTop: Boolean) { drawSelectorOnTop = onTop }
    open fun isDrawSelectorOnTop(): Boolean = drawSelectorOnTop
    open fun setSelectionFromTop(position: Int, y: Int) { selectedPosition = position; selectionTop = y }
    open fun setSelection(position: Int) { selectedPosition = position }
    open fun getSelectedItemPosition(): Int = selectedPosition
    open fun setFastScrollEnabled(enabled: Boolean) { fastScrollEnabled = enabled }
    open fun setSmoothScrollbarEnabled(enabled: Boolean) { smoothScrollbarEnabled = enabled }
    interface OnScrollListener {
        fun onScrollStateChanged(view: AbsListView?, scrollState: Int) { }
        fun onScroll(view: AbsListView?, firstVisibleItem: Int, visibleItemCount: Int, totalItemCount: Int) { }
        companion object {
            const val SCROLL_STATE_IDLE = 0
            const val SCROLL_STATE_TOUCH_SCROLL = 1
            const val SCROLL_STATE_FLING = 2
        }
    }
}
open class Scroller {
    private var startXValue: Int = 0; private var startYValue: Int = 0
    private var finalXValue: Int = 0; private var finalYValue: Int = 0
    private var currXValue: Int = 0; private var currYValue: Int = 0
    private var durationValue: Int = 0; private var startTimeValue: Long = 0L
    private var finishedValue: Boolean = true
    constructor()
    constructor(context: Context?)
    open fun startScroll(startX: Int, startY: Int, dx: Int, dy: Int) { startScroll(startX, startY, dx, dy, 250) }
    open fun startScroll(startX: Int, startY: Int, dx: Int, dy: Int, duration: Int) {
        startXValue = startX; startYValue = startY; finalXValue = startX + dx; finalYValue = startY + dy
        currXValue = startX; currYValue = startY; durationValue = duration; startTimeValue = android.os.SystemClock.uptimeMillis(); finishedValue = false
    }
    open fun computeScrollOffset(): Boolean {
        if (finishedValue) return false
        val elapsed = android.os.SystemClock.uptimeMillis() - startTimeValue
        if (durationValue <= 0 || elapsed >= durationValue) { currXValue = finalXValue; currYValue = finalYValue; finishedValue = true; return true }
        val t = elapsed.toFloat() / durationValue
        currXValue = (startXValue + ((finalXValue - startXValue) * t)).toInt()
        currYValue = (startYValue + ((finalYValue - startYValue) * t)).toInt()
        return true
    }
    open fun forceFinished(finished: Boolean) { finishedValue = finished }
    open fun isFinished(): Boolean = finishedValue
    open fun getCurrX(): Int = currXValue
    open fun getCurrY(): Int = currYValue
    open fun getFinalX(): Int = finalXValue
    open fun getFinalY(): Int = finalYValue
    open fun abortAnimation() { finishedValue = true; currXValue = finalXValue; currYValue = finalYValue }
}
