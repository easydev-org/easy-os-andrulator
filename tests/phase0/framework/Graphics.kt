package android.graphics

class Paint

class Rect(val left: Int, val top: Int, val right: Int, val bottom: Int)

class Canvas {
    var handle: Long = 0
    external fun nativeDrawRect(handle: Long, l: Int, t: Int, r: Int, b: Int)
    fun drawRect(l: Int, t: Int, r: Int, b: Int, paint: Paint) {
        nativeDrawRect(handle, l, t, r, b)
    }
}
