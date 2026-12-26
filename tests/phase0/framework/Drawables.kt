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
    fun setColor(color: Int) { colorValue = color }
}

open class LayerDrawable(vararg layers: Drawable?) : Drawable() {
    private val layers: ArrayList<Drawable?> = ArrayList()
    private val layerIds: ArrayList<Int> = ArrayList()
    init { for (l in layers) { this.layers.add(l); this.layerIds.add(0) } }
    fun getNumberOfLayers(): Int = layers.size
    fun getDrawable(index: Int): Drawable? = if (index in 0 until layers.size) layers[index] else null
    fun addLayer(d: Drawable?, id: Int) { layers.add(d); layerIds.add(id) }
    fun findDrawableByLayerId(id: Int): Drawable? {
        for (i in 0 until layerIds.size) if (layerIds[i] == id) return layers[i]
        return null
    }
    fun setId(index: Int, id: Int) { if (index in 0 until layerIds.size) layerIds[index] = id }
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
    fun getColor(): Any? = null
}

open class RippleDrawable : LayerDrawable {
    var baseColor: Int = 0
    constructor() : super()
    constructor(color: Int) : super()
    constructor(color: android.content.res.ColorStateList?) : super()
    constructor(color: android.content.res.ColorStateList?, content: Drawable?, mask: Drawable?) : super(content)
    fun setColor(color: Int) { baseColor = color }
    fun setRadius(r: Float) { }
    fun setMaxRadius(r: Int) { }
}

open class StateListDrawable : Drawable() {
    private val states: ArrayList<Drawable> = ArrayList()
    fun addState(states: IntArray, d: Drawable) { this.states.add(d) }
    fun getStateCount(): Int = states.size
    fun getStateDrawable(index: Int): Drawable? = if (index in 0 until states.size) states[index] else null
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
    override fun setColorFilter(c: android.graphics.ColorFilter) { }
    override fun getOpacity(): Int = wrapped?.getOpacity() ?: 0
    override fun setVisible(visible: Boolean, restart: Boolean): Boolean = wrapped?.setVisible(visible, restart) ?: false
    override fun isStateful(): Boolean = wrapped?.isStateful() ?: false
    override fun setState(state: IntArray): Boolean = wrapped?.setState(state) ?: false
    override fun getConstantState(): Drawable.ConstantState = wrapped?.getConstantState() ?: Stub.make("Landroid/graphics/drawable/Drawable\$ConstantState;", 2) as Drawable.ConstantState
}
open class RotateDrawable : Drawable() { }
open class ClipDrawable : Drawable() { }

open class NinePatchDrawable(bitmap: Any? = null) : Drawable()
