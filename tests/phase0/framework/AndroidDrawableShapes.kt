package android.graphics.drawable.shapes

import andru.stub.Stub

open class Shape : Cloneable {
    private var widthValue: Float = 0f
    private var heightValue: Float = 0f
    constructor()
    open fun getWidth(): Float = widthValue
    open fun getHeight(): Float = heightValue
    open fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    open fun hasAlpha(): Boolean = false
    open fun resize(width: Float, height: Float) {
        if (width < 0f || height < 0f) throw IllegalArgumentException("width and height must be >= 0")
        widthValue = width; heightValue = height
        onResize(width, height)
    }
    protected open fun onResize(width: Float, height: Float) { }
    open fun getOutline(outline: android.graphics.Outline?) {
        if (outline == null) return
        outline.setRect(0, 0, widthValue.toInt(), heightValue.toInt())
    }
    override fun clone(): Shape = Shape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = (widthValue.toBits() * 31) xor heightValue.toBits()
}

open class RectShape : Shape {
    private val rectValue: android.graphics.RectF = android.graphics.RectF()
    constructor() : super()
    open fun rect(): android.graphics.RectF = rectValue
    override fun onResize(width: Float, height: Float) { rectValue.set(0f, 0f, width, height) }
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) {
        if (canvas == null || paint == null) return
        val r = rect()
        canvas.drawRect(r, paint)
    }
    override fun getOutline(outline: android.graphics.Outline?) {
        val r = rect()
        outline?.setRect(r.left.toInt(), r.top.toInt(), r.right.toInt(), r.bottom.toInt())
    }
    override fun clone(): RectShape = RectShape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = (rectValue.left * 31 + rectValue.top).toInt() xor (rectValue.right * 31 + rectValue.bottom).toInt()
}

open class RoundRectShape : RectShape {
    private var outerRadiiValue: FloatArray? = null
    private var insetValue: android.graphics.RectF? = null
    private var innerRadiiValue: FloatArray? = null
    constructor() : super()
    constructor(outerRadii: FloatArray?, inset: android.graphics.RectF?, innerRadii: FloatArray?) : super() {
        outerRadiiValue = outerRadii; insetValue = inset; innerRadiiValue = innerRadii
    }
    override fun onResize(width: Float, height: Float) { super.onResize(width, height) }
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) {
        if (canvas == null || paint == null) return
        val r = rect()
        val rr = outerRadiiValue
        val radius = if (rr != null && rr.isNotEmpty()) rr[0] else 0f
        canvas.drawRoundRect(r.left, r.top, r.right, r.bottom, radius, radius, paint)
    }
    override fun getOutline(outline: android.graphics.Outline?) {
        val r = rect()
        val rr = outerRadiiValue
        val radius = if (rr != null && rr.isNotEmpty()) rr[0] else 0f
        if (radius > 0f) outline?.setRoundRect(r.left.toInt(), r.top.toInt(), r.right.toInt(), r.bottom.toInt(), radius)
        else outline?.setRect(r.left.toInt(), r.top.toInt(), r.right.toInt(), r.bottom.toInt())
    }
    override fun clone(): RoundRectShape = RoundRectShape(outerRadiiValue?.copyOf(), insetValue?.let { android.graphics.RectF(it.left, it.top, it.right, it.bottom) }, innerRadiiValue?.copyOf())
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = (outerRadiiValue?.contentHashCode() ?: 0) * 31 + (innerRadiiValue?.contentHashCode() ?: 0)
}

open class OvalShape : RectShape {
    constructor() : super()
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) {
        if (canvas == null || paint == null) return
        val r = rect()
        canvas.drawOval(r, paint)
    }
    override fun getOutline(outline: android.graphics.Outline?) {
        val r = rect()
        outline?.setOval(r.left.toInt(), r.top.toInt(), r.right.toInt(), r.bottom.toInt())
    }
    override fun clone(): OvalShape = OvalShape()
}

open class PathShape : Shape {
    private var pathValue: android.graphics.Path? = null
    private var stdWidth: Float = 0f
    private var stdHeight: Float = 0f
    constructor() : super()
    constructor(path: android.graphics.Path?, stdWidth: Float, stdHeight: Float) : super() {
        pathValue = path; this.stdWidth = stdWidth; this.stdHeight = stdHeight
    }
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) {
        val p = pathValue ?: return
        if (canvas == null || paint == null) return
        canvas.save()
        if (stdWidth > 0f) canvas.scale(getWidth() / stdWidth, getHeight() / stdHeight)
        canvas.drawPath(p, paint)
        canvas.restore()
    }
    override fun onResize(width: Float, height: Float) { }
    override fun getOutline(outline: android.graphics.Outline?) {
        val p = pathValue ?: return
        val b = p.bounds
        if (stdWidth > 0f && stdHeight > 0f) {
            val sx = getWidth() / stdWidth; val sy = getHeight() / stdHeight
            outline?.setRect(b.left.toInt(), b.top.toInt(), (b.right * sx).toInt(), (b.bottom * sy).toInt())
        } else outline?.setRect(b.left.toInt(), b.top.toInt(), b.right.toInt(), b.bottom.toInt())
    }
    override fun clone(): PathShape = PathShape(pathValue, stdWidth, stdHeight)
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = (pathValue?.hashCode() ?: 0) * 31 + stdWidth.toBits() + stdHeight.toBits()
}

open class ArcShape : Shape {
    private var startAngleValue: Float = 0f
    private var sweepAngleValue: Float = 0f
    constructor() : super()
    constructor(startAngle: Float, sweepAngle: Float) : super() { startAngleValue = startAngle; sweepAngleValue = sweepAngle }
    open fun getStartAngle(): Float = startAngleValue
    open fun getSweepAngle(): Float = sweepAngleValue
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) {
        if (canvas == null || paint == null) return
        val oval = android.graphics.RectF(0f, 0f, getWidth(), getHeight())
        canvas.drawArc(oval, startAngleValue, sweepAngleValue, true, paint)
    }
    override fun getOutline(outline: android.graphics.Outline?) {
        outline?.setOval(0, 0, getWidth().toInt(), getHeight().toInt())
    }
    override fun clone(): ArcShape = ArcShape(startAngleValue, sweepAngleValue)
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = (startAngleValue.toBits() * 31) xor sweepAngleValue.toBits()
}
