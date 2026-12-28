package android.window

import andru.stub.Stub

open class BackEvent {
    constructor(f: Float, f2: Float, f3: Float, i: Int)
    open fun getProgress(): Float = 0f
    open fun getSwipeEdge(): Int = 0
    open fun getTouchX(): Float = 0f
    open fun getTouchY(): Float = 0f
    open fun getFrameTimeMillis(): Long = 0L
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
