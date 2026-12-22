package android.graphics

class Paint {
    var color: Int = 0xFF000000.toInt()
    var strokeWidth: Float = 0f
    var style: Style = Style.FILL
    enum class Style { FILL, STROKE, FILL_AND_STROKE }
}

class Rect {
    var left: Int = 0
    var top: Int = 0
    var right: Int = 0
    var bottom: Int = 0
    constructor() { }
    constructor(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
}

class RectF(val left: Float, val top: Float, val right: Float, val bottom: Float) {
    val width: Float get() = right - left
    val height: Float get() = bottom - top
}

class Canvas {
    var handle: Long = 0
    var width: Int = 0
    var height: Int = 0
    external fun nativeDrawRect(handle: Long, l: Int, t: Int, r: Int, b: Int)
    external fun nativeDrawRectColor(handle: Long, l: Int, t: Int, r: Int, b: Int, color: Int)
    external fun nativeDrawCircleColor(handle: Long, cx: Int, cy: Int, radius: Int, color: Int)
    external fun nativeClearColor(handle: Long, color: Int)
    fun drawRect(l: Int, t: Int, r: Int, b: Int, paint: Paint) { nativeDrawRectColor(handle, l, t, r, b, paint.color) }
    fun drawRect(left: Float, top: Float, right: Float, bottom: Float, paint: Paint) {
        nativeDrawRectColor(handle, left.toInt(), top.toInt(), right.toInt(), bottom.toInt(), paint.color)
    }
    fun drawRect(rect: Rect, paint: Paint) { nativeDrawRectColor(handle, rect.left, rect.top, rect.right, rect.bottom, paint.color) }
    fun drawRect(rect: RectF, paint: Paint) {
        nativeDrawRectColor(handle, rect.left.toInt(), rect.top.toInt(), rect.right.toInt(), rect.bottom.toInt(), paint.color)
    }
    fun drawCircle(cx: Float, cy: Float, radius: Float, paint: Paint) {
        nativeDrawCircleColor(handle, cx.toInt(), cy.toInt(), radius.toInt(), paint.color)
    }
    fun drawColor(color: Int) { nativeClearColor(handle, color) }
}
