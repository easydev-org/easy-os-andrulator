package android.graphics.drawable

import andru.stub.Stub

/**
 * Real drawable classes used by layouts/themes. Vector drawables currently
 * carry the resource id (enough for AppCompat configuration checks and image
 * tint wrappers); actual path drawing is handled by the renderer later.
 */
open class VectorDrawable : Drawable() {
    var sourceResId: Int = 0
    var intrinsicW: Int = 24
    var intrinsicH: Int = 24
    override fun getIntrinsicWidth(): Int = intrinsicW
    override fun getIntrinsicHeight(): Int = intrinsicH
}

open class ColorDrawable(color: Int = 0) : Drawable() {
    private var colorValue: Int = color
    constructor() : this(0)
    fun getColor(): Int = colorValue
    fun setColor(color: Int) { colorValue = color; invalidateSelf() }
}

open class LayerDrawable(vararg layers: Drawable?) : Drawable() {
    private val layers: ArrayList<Drawable?> = ArrayList()
    private val layerIds: ArrayList<Int> = ArrayList()
    private val insetLeft: ArrayList<Int> = ArrayList()
    private val insetTop: ArrayList<Int> = ArrayList()
    private val insetRight: ArrayList<Int> = ArrayList()
    private val insetBottom: ArrayList<Int> = ArrayList()
    private val gravity: ArrayList<Int> = ArrayList()
    private val layerWidth: ArrayList<Int> = ArrayList()
    private val layerHeight: ArrayList<Int> = ArrayList()
    private val layerStart: ArrayList<Int> = ArrayList()
    private val layerEnd: ArrayList<Int> = ArrayList()
    init {
        for (l in layers) {
            this.layers.add(l); this.layerIds.add(0)
            insetLeft.add(0); insetTop.add(0); insetRight.add(0); insetBottom.add(0)
            gravity.add(0); layerWidth.add(-1); layerHeight.add(-1); layerStart.add(-1); layerEnd.add(-1)
        }
    }
    fun getNumberOfLayers(): Int = layers.size
    fun getDrawable(index: Int): Drawable? = if (index in 0 until layers.size) layers[index] else null
    fun addLayer(d: Drawable?, id: Int) {
        layers.add(d); layerIds.add(id)
        insetLeft.add(0); insetTop.add(0); insetRight.add(0); insetBottom.add(0)
        gravity.add(0); layerWidth.add(-1); layerHeight.add(-1); layerStart.add(-1); layerEnd.add(-1)
    }
    fun findDrawableByLayerId(id: Int): Drawable? {
        for (i in 0 until layerIds.size) if (layerIds[i] == id) return layers[i]
        return null
    }
    fun setId(index: Int, id: Int) { if (index in 0 until layerIds.size) layerIds[index] = id }
    private fun valid(index: Int): Boolean = index in 0 until layers.size
    fun setLayerInset(index: Int, l: Int, t: Int, r: Int, b: Int) {
        if (!valid(index)) return
        insetLeft[index] = l; insetTop[index] = t; insetRight[index] = r; insetBottom[index] = b
    }
    fun setLayerGravity(index: Int, g: Int) { if (valid(index)) gravity[index] = g }
    fun setLayerSize(index: Int, w: Int, h: Int) { if (!valid(index)) return; layerWidth[index] = w; layerHeight[index] = h }
    fun setLayerWidth(index: Int, w: Int) { if (valid(index)) layerWidth[index] = w }
    fun setLayerHeight(index: Int, h: Int) { if (valid(index)) layerHeight[index] = h }
    fun setLayerInsetLeft(index: Int, l: Int) { if (valid(index)) insetLeft[index] = l }
    fun setLayerInsetTop(index: Int, t: Int) { if (valid(index)) insetTop[index] = t }
    fun setLayerInsetRight(index: Int, r: Int) { if (valid(index)) insetRight[index] = r }
    fun setLayerInsetBottom(index: Int, b: Int) { if (valid(index)) insetBottom[index] = b }
    fun setLayerInsetStart(index: Int, s: Int) { if (valid(index)) layerStart[index] = s }
    fun setLayerInsetEnd(index: Int, e: Int) { if (valid(index)) layerEnd[index] = e }
    fun getLayerInsetLeft(index: Int): Int = if (valid(index)) insetLeft[index] else 0
    fun getLayerInsetTop(index: Int): Int = if (valid(index)) insetTop[index] else 0
    fun getLayerInsetRight(index: Int): Int = if (valid(index)) insetRight[index] else 0
    fun getLayerInsetBottom(index: Int): Int = if (valid(index)) insetBottom[index] else 0
    fun getLayerInsetStart(index: Int): Int = if (valid(index)) layerStart[index] else -1
    fun getLayerInsetEnd(index: Int): Int = if (valid(index)) layerEnd[index] else -1
    fun getLayerWidth(index: Int): Int = if (valid(index)) layerWidth[index] else -1
    fun getLayerHeight(index: Int): Int = if (valid(index)) layerHeight[index] else -1
    fun setDrawable(index: Int, d: Drawable?) { if (index in 0 until layers.size) layers[index] = d }
    override fun draw(canvas: android.graphics.Canvas) { for (l in layers) l?.draw(canvas) }
    override fun setState(state: IntArray): Boolean { var ch = false; for (l in layers) if (l?.setState(state) == true) ch = true; return ch }
    override fun isStateful(): Boolean = layers.any { it?.isStateful() == true }
    override fun setAlpha(a: Int) { for (l in layers) l?.setAlpha(a) }
    override fun invalidateSelf() { for (l in layers) l?.invalidateSelf() }
    override fun getIntrinsicWidth(): Int = layers.maxOfOrNull { it?.getIntrinsicWidth() ?: -1 } ?: -1
    override fun getIntrinsicHeight(): Int = layers.maxOfOrNull { it?.getIntrinsicHeight() ?: -1 } ?: -1
    override fun getConstantState(): Drawable.ConstantState = Stub.make("Landroid/graphics/drawable/Drawable\$ConstantState;", 2) as Drawable.ConstantState
    override fun mutate(): Drawable { for (l in layers) l?.mutate(); return this }
}

open class GradientDrawable : Drawable() {
    private var shapeVal: Int = 0
    private var cornerRadiusVal: Float = 0f
    private var sizeWidth: Int = -1
    private var sizeHeight: Int = -1
    fun setSize(w: Int, h: Int) { sizeWidth = w; sizeHeight = h }
    fun getSizeWidth(): Int = sizeWidth
    fun getSizeHeight(): Int = sizeHeight
    override fun getIntrinsicWidth(): Int = sizeWidth
    override fun getIntrinsicHeight(): Int = sizeHeight
    var fillColor: Int = 0
    var hasFill: Boolean = false
    var strokeWidth: Int = 0
    var strokeColor: Int = 0
    fun setShape(s: Int) { shapeVal = s }
    fun getShape(): Int = shapeVal
    fun setCornerRadius(r: Float) { cornerRadiusVal = r }
    fun getCornerRadius(): Float = cornerRadiusVal
    fun setColor(c: Int) { fillColor = c; hasFill = true }
    fun setStroke(w: Int, c: Int) { strokeWidth = w; strokeColor = c }
    fun getColor(): Any? = if (hasFill) android.content.res.ColorStateList.valueOf(fillColor) else null
}

open class RippleDrawable : LayerDrawable {
    var baseColor: Int = 0
    constructor() : super()
    constructor(color: Int) : super()
    constructor(color: android.content.res.ColorStateList?) : super()
    constructor(color: android.content.res.ColorStateList?, content: Drawable?, mask: Drawable?) : super(content)
    fun setColor(color: Int) { baseColor = color }
    fun setColor(color: android.content.res.ColorStateList?) { if (color != null) baseColor = color.getDefaultColor() }
    private var radiusValue: Int = -1
    fun setRadius(r: Int) { radiusValue = r }
    fun getRadius(): Int = radiusValue
}

open class StateListDrawable : Drawable() {
    private val stateSpecs: ArrayList<IntArray> = ArrayList()
    private val states: ArrayList<Drawable> = ArrayList()
    private var currentValue: Drawable? = null
    fun addState(stateSet: IntArray, d: Drawable?) {
        if (d == null) return
        stateSpecs.add(stateSet.copyOf()); states.add(d)
        if (stateSet.isEmpty()) currentValue = d
        if (currentValue == null) currentValue = d
    }
    fun getStateCount(): Int = states.size
    fun getStateDrawable(index: Int): Drawable? = if (index in 0 until states.size) states[index] else null
    override fun getCurrent(): Drawable = currentValue ?: this
    override fun setState(state: IntArray): Boolean {
        var best: Drawable? = null
        var bestLen = -1
        for (i in states.indices) {
            val spec = stateSpecs[i]
            if (spec.isEmpty()) { if (best == null) { best = states[i]; bestLen = 0 }; continue }
            if (spec.all { need -> state.any { it == need } }) {
                if (spec.size > bestLen) { best = states[i]; bestLen = spec.size }
            }
        }
        val next = best ?: currentValue
        val changed = next !== currentValue
        currentValue = next
        return changed
    }
    override fun draw(canvas: android.graphics.Canvas) { currentValue?.draw(canvas) }
    override fun getIntrinsicWidth(): Int = currentValue?.getIntrinsicWidth() ?: -1
    override fun getIntrinsicHeight(): Int = currentValue?.getIntrinsicHeight() ?: -1
    override fun isStateful(): Boolean = true
}

open class InsetDrawable : DrawableWrapper {
    var inset: Int = 0
    constructor() : super(null)
    constructor(drawable: Drawable?, inset: Int) : super(drawable) { this.inset = inset }
    constructor(drawable: Drawable?, insetLeft: Int, insetTop: Int, insetRight: Int, insetBottom: Int) : super(drawable) { this.inset = insetLeft }
    override fun getIntrinsicWidth(): Int = (getDrawable()?.getIntrinsicWidth() ?: -1).let { if (it > 0) it + inset * 2 else it }
    override fun getIntrinsicHeight(): Int = (getDrawable()?.getIntrinsicHeight() ?: -1).let { if (it > 0) it + inset * 2 else it }
}

open class ScaleDrawable : Drawable() { }


/**
 * Two-layer cross-fade drawable (android:drawable="@drawable/a", "@drawable/b").
 * Used by Nextcloud's on-boarding ProgressIndicator dots (whats_new_progress_transition).
 */
open class TransitionDrawable : Drawable {
    private val layers: ArrayList<Drawable?> = ArrayList()
    private var crossFade: Boolean = false
    private var transitionStarted: Int = 0
    private var transitionReset: Int = 0
    private var transitionDuration: Int = 0
    private var levelValue: Int = 0
    constructor() : super()
    constructor(layers: Array<Drawable?>?) : super() {
        if (layers != null) for (l in layers) this.layers.add(l)
    }
    fun startTransition(durationMillis: Int) { transitionStarted++; transitionDuration = durationMillis; levelValue = 1; invalidateSelf() }
    fun resetTransition() { transitionReset++; levelValue = 0; invalidateSelf() }
    fun reverseTransition(duration: Int) { transitionStarted++; transitionDuration = duration; levelValue = 1 - levelValue; invalidateSelf() }
    fun setCrossFadeEnabled(b: Boolean) { crossFade = b }
    fun isCrossFadeEnabled(): Boolean = crossFade
    override fun setLevel(level: Int): Boolean { levelValue = level; return true }
    override fun getLevel(): Int = levelValue
    fun getTransitionStartedCount(): Int = transitionStarted
    fun getTransitionResetCount(): Int = transitionReset
    fun getTransitionDuration(): Int = transitionDuration
    override fun draw(canvas: android.graphics.Canvas) {
        val idx = if (levelValue <= 0) 0 else 1
        if (idx < layers.size) layers[idx]?.draw(canvas)
    }
    override fun getIntrinsicWidth(): Int = layers.firstOrNull { it != null }?.getIntrinsicWidth() ?: -1
    override fun getIntrinsicHeight(): Int = layers.firstOrNull { it != null }?.getIntrinsicHeight() ?: -1
    override fun setAlpha(a: Int) { for (l in layers) l?.setAlpha(a) }
    override fun invalidateSelf() { for (l in layers) l?.invalidateSelf() }
    override fun setState(state: IntArray): Boolean { var ch = false; for (l in layers) if (l?.setState(state) == true) ch = true; return ch }
}

open class DrawableWrapper(private var wrapped: Drawable?) : Drawable() {
    constructor() : this(null)
    fun setDrawable(d: Drawable?) { wrapped = d }
    fun getDrawable(): Drawable? = wrapped
    override fun draw(canvas: android.graphics.Canvas) { wrapped?.draw(canvas) }
    override fun invalidateSelf() { wrapped?.invalidateSelf() }
    override fun getIntrinsicWidth(): Int = wrapped?.getIntrinsicWidth() ?: -1
    override fun getIntrinsicHeight(): Int = wrapped?.getIntrinsicHeight() ?: -1
    override fun mutate(): Drawable { wrapped?.mutate(); return this }
    override fun setAlpha(a: Int) { wrapped?.setAlpha(a) }
    override fun setColorFilter(c: android.graphics.ColorFilter?) { wrapped?.setColorFilter(c) }
    override fun getColorFilter(): android.graphics.ColorFilter? = wrapped?.getColorFilter()
    override fun getOpacity(): Int = wrapped?.getOpacity() ?: 0
    override fun setVisible(visible: Boolean, restart: Boolean): Boolean = wrapped?.setVisible(visible, restart) ?: false
    override fun isStateful(): Boolean = wrapped?.isStateful() ?: false
    override fun setState(state: IntArray): Boolean = wrapped?.setState(state) ?: false
    override fun onStateChange(state: IntArray): Boolean = wrapped?.onStateChange(state) ?: false
    override fun getConstantState(): Drawable.ConstantState = wrapped?.getConstantState() ?: Stub.make("Landroid/graphics/drawable/Drawable\$ConstantState;", 2) as Drawable.ConstantState
}
open class RotateDrawable : Drawable() {
    private var toDegreesValue: Float = 0f
    fun setToDegrees(degrees: Float) { toDegreesValue = degrees }
    fun getToDegrees(): Float = toDegreesValue
}
open class ClipDrawable : Drawable() { }

open class NinePatchDrawable(bitmap: Any? = null) : Drawable()

open class ShapeDrawable : Drawable {
    private var paintValue: android.graphics.Paint? = null
    private var shapeValue: Any? = null
    constructor() : super()
    constructor(shape: android.graphics.drawable.shapes.Shape?) : super() { shapeValue = shape }
    fun getPaint(): android.graphics.Paint {
        var p = paintValue
        if (p == null) { p = android.graphics.Paint(); paintValue = p }
        return p
    }
    fun setShape(shape: android.graphics.drawable.shapes.Shape?) { shapeValue = shape }
    fun setShape(shape: Any?) { shapeValue = shape }
    fun getShape(): Any? = shapeValue
    override fun getIntrinsicWidth(): Int { val s = shapeValue as? android.graphics.drawable.shapes.Shape ?: return 0; return s.getWidth().toInt() }
    override fun getIntrinsicHeight(): Int { val s = shapeValue as? android.graphics.drawable.shapes.Shape ?: return 0; return s.getHeight().toInt() }
    override fun getOpacity(): Int = -1
    override fun draw(canvas: android.graphics.Canvas) {
        val s = shapeValue as? android.graphics.drawable.shapes.Shape ?: return
        val b = getBounds()
        s.resize(b.width().toFloat(), b.height().toFloat())
        canvas.save()
        canvas.translate(b.left.toFloat(), b.top.toFloat())
        s.draw(canvas, getPaint())
        canvas.restore()
    }
}
