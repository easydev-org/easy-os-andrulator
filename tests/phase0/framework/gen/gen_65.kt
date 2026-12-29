package android.window

import andru.stub.Stub

open class BackEvent {
    private var progressValue: Float = 0f
    private var touchXValue: Float = 0f
    private var touchYValue: Float = 0f
    private var swipeEdgeValue: Int = 0
    private var frameTimeMillisValue: Long = 0L
    constructor(progress: Float, touchX: Float, touchY: Float, swipeEdge: Int) {
        progressValue = progress; touchXValue = touchX; touchYValue = touchY; swipeEdgeValue = swipeEdge
    }
    open fun getProgress(): Float = progressValue
    open fun getSwipeEdge(): Int = swipeEdgeValue
    open fun getTouchX(): Float = touchXValue
    open fun getTouchY(): Float = touchYValue
    open fun getFrameTimeMillis(): Long = frameTimeMillisValue
    fun setFrameTimeMillis(t: Long) { frameTimeMillisValue = t }
    override fun toString(): String = "BackEvent(progress=$progressValue, touchX=$touchXValue, touchY=$touchYValue, swipeEdge=$swipeEdgeValue)"
    companion object {
        const val EDGE_LEFT = 0
        const val EDGE_RIGHT = 1
    }
}

interface OnBackInvokedCallback {
    fun onBackInvoked() { }
}

interface OnBackAnimationCallback : OnBackInvokedCallback {
    fun onBackStarted(backEvent: BackEvent?) { }
    fun onBackProgressed(backEvent: BackEvent?) { }
    fun onBackCancelled() { }
}

open class OnBackInvokedDispatcher {
    private val callbacks = java.util.LinkedHashMap<Any?, Int>()
    constructor()
    open fun registerOnBackInvokedCallback(i: Int, landroidwindowonbackinvokedcallback: Any?): Unit { callbacks.put(landroidwindowonbackinvokedcallback, i) }
    open fun unregisterOnBackInvokedCallback(landroidwindowonbackinvokedcallback: Any?): Unit { callbacks.remove(landroidwindowonbackinvokedcallback) }
}
