package android.view

import android.graphics.Canvas
import android.graphics.Paint

interface Renderer {
    fun draw(c: Canvas, p: Paint)
}

open class View(val width: Int, val height: Int) {
    var content: Renderer? = null
    var handle: Long = nativeCreateView(width, height)
    var x: Int = 0
    var y: Int = 0
    var visible: Boolean = true
    var tag: String = ""
    val children = ArrayList<View>()
    var measuredWidth: Int = width
    var measuredHeight: Int = height
    var backgroundColor: Int = 0
        set(value) {
            field = value
            if (handle != 0L) nativeSetColor(handle, value)
        }

    external fun nativeCreateView(width: Int, height: Int): Long
    external fun nativeRenderView(handle: Long): Int
    external fun nativeSetFrame(handle: Long, left: Int, top: Int, right: Int, bottom: Int)
    external fun nativeSetColor(handle: Long, color: Int)

    fun bind(r: Renderer) { content = r }

    open fun addView(v: View) { children.add(v) }
    open fun removeAllViews() { children.clear() }

    open fun measure(maxWidth: Int, maxHeight: Int) {
        measuredWidth = if (width > 0) width else maxWidth
        measuredHeight = if (height > 0) height else maxHeight
    }

    open fun layout(left: Int, top: Int, right: Int, bottom: Int) {
        x = left
        y = top
        if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom)
    }

    open fun draw(canvas: Canvas) {
        if (!visible) return
        if (backgroundColor != 0) {
            val p = Paint()
            p.color = backgroundColor
            canvas.drawRect(x, y, x + measuredWidth, y + measuredHeight, p)
        }
        val p = Paint()
        content?.draw(canvas, p)
        for (v in children) v.draw(canvas)
    }

    fun render(): Boolean {
        val c = Canvas()
        c.handle = handle
        c.width = width
        c.height = height
        val p = Paint()
        val child = content
        if (child != null) {
            child.draw(c, p)
        } else {
            draw(c)
        }
        return nativeRenderView(handle) != 0
    }
}

open class ViewGroup(width: Int, height: Int) : View(width, height) {
    override fun measure(maxWidth: Int, maxHeight: Int) {
        super.measure(maxWidth, maxHeight)
        for (v in children) v.measure(measuredWidth, measuredHeight)
    }
    override fun layout(left: Int, top: Int, right: Int, bottom: Int) {
        super.layout(left, top, right, bottom)
        var cursor = top
        for (v in children) {
            val cw = v.measuredWidth
            val ch = v.measuredHeight
            v.layout(left, cursor, left + cw, cursor + ch)
            cursor += ch
        }
    }
    override fun draw(canvas: Canvas) {
        if (!visible) return
        if (backgroundColor != 0) {
            val p = Paint()
            p.color = backgroundColor
            canvas.drawRect(x, y, x + measuredWidth, y + measuredHeight, p)
        }
        val p = Paint()
        content?.draw(canvas, p)
        for (v in children) v.draw(canvas)
    }
}
