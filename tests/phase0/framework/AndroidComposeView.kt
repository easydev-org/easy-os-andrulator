package android.view

import android.graphics.Canvas

/** A ViewGroup that hosts a Compose UI root and drives measure/layout/draw. */
open class ViewRootImpl(val rootWidth: Int, val rootHeight: Int) {
    var root: View = ViewGroup(rootWidth, rootHeight)
    var attached: View? = null

    fun setView(v: View) {
        attached = v
    }

    /** Traverse measure -> layout -> draw for the attached tree. */
    fun performTraversals(): Boolean {
        val v = attached ?: root
        v.measure(rootWidth, rootHeight)
        v.layout(0, 0, rootWidth, rootHeight)
        if (v.handle != 0L) {
            val c = Canvas()
            c.handle = v.handle
            c.width = rootWidth
            c.height = rootHeight
            v.draw(c)
            return v.nativeRenderView(v.handle) != 0
        }
        return false
    }
}

/** Choreographer stand-in: runs queued frame callbacks synchronously. */
object Choreographer {
    interface FrameCallback {
        fun doFrame(frameTimeNanos: Long)
    }
    private var nextFrameTime = 0L
    private val callbacks = ArrayList<FrameCallback>()
    fun postFrameCallback(cb: FrameCallback) { callbacks.add(cb) }
    fun postFrameCallbackDelayed(cb: FrameCallback, delayMillis: Long) { callbacks.add(cb) }
    fun removeFrameCallback(cb: FrameCallback) { callbacks.remove(cb) }
    fun doFrame(frameTimeNanos: Long) {
        nextFrameTime = frameTimeNanos
        val pending = ArrayList(callbacks)
        callbacks.clear()
        for (cb in pending) cb.doFrame(frameTimeNanos)
    }
    fun getFrameTimeNanos(): Long = nextFrameTime
}
