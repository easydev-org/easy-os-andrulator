package android.graphics.drawable.shapes

open class Shape : Cloneable {
    constructor()
    open fun getWidth(): Float = 0f
    open fun getHeight(): Float = 0f
    open fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    open fun hasAlpha(): Boolean = false
    open fun resize(width: Float, height: Float) { onResize(width, height) }
    protected open fun onResize(width: Float, height: Float) { }
    open fun getOutline(outline: android.graphics.Outline?) { }
    override fun clone(): Shape = Shape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 0
}

open class RectShape : Shape {
    constructor() : super()
    private val rectValue: android.graphics.RectF = android.graphics.RectF()
    open fun rect(): android.graphics.RectF = rectValue
    override fun onResize(width: Float, height: Float) { rectValue.set(0f, 0f, width, height) }
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    override fun getOutline(outline: android.graphics.Outline?) { }
    override fun clone(): RectShape = RectShape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 0
}

open class RoundRectShape : RectShape {
    constructor() : super()
    constructor(outerRadii: FloatArray?, inset: android.graphics.RectF?, innerRadii: FloatArray?) : super()
    override fun onResize(width: Float, height: Float) { super.onResize(width, height) }
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    override fun getOutline(outline: android.graphics.Outline?) { }
    override fun clone(): RoundRectShape = RoundRectShape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 0
}

open class OvalShape : RectShape {
    constructor() : super()
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    override fun getOutline(outline: android.graphics.Outline?) { }
    override fun clone(): OvalShape = OvalShape()
}

open class PathShape : Shape {
    constructor() : super()
    constructor(path: android.graphics.Path?, stdWidth: Float, stdHeight: Float) : super()
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    override fun onResize(width: Float, height: Float) { }
    override fun clone(): PathShape = PathShape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 0
}

open class ArcShape : Shape {
    constructor() : super()
    constructor(startAngle: Float, sweepAngle: Float) : super()
    open fun getStartAngle(): Float = 0f
    open fun getSweepAngle(): Float = 0f
    override fun draw(canvas: android.graphics.Canvas?, paint: android.graphics.Paint?) { }
    override fun getOutline(outline: android.graphics.Outline?) { }
    override fun clone(): ArcShape = ArcShape()
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 0
}
