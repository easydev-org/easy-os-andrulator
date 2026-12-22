package android.view

import android.graphics.Canvas
import android.graphics.Paint

interface Renderer {
    fun draw(c: Canvas, p: Paint)
}

class View(val width: Int, val height: Int) {
    var content: Renderer? = null
    var handle: Long = nativeCreateView(width, height)
    external fun nativeCreateView(width: Int, height: Int): Long
    external fun nativeRenderView(handle: Long): Int

    fun bind(r: Renderer) { content = r }

    fun render(): Boolean {
        val c = Canvas()
        c.handle = handle
        val p = Paint()
        content?.draw(c, p)
        return nativeRenderView(handle) != 0
    }
}
