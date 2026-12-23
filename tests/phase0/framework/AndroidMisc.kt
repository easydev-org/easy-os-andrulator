package android.os

class CancellationSignal {
    interface OnCancelListener { fun onCancel() }
    fun setOnCancelListener(l: OnCancelListener?) { }
    fun cancel() { }
    fun throwIfCanceled() { }
    fun isCanceled(): Boolean = false
}

open class Handler {
    var looper: Looper
    private var callback: Callback? = null
    constructor() { looper = Looper.getMainLooper() }
    constructor(l: Looper) { looper = l }
    constructor(l: Looper, cb: Callback?) { looper = l; callback = cb }
    interface Callback { fun handleMessage(msg: Looper.Message): Boolean }
    open fun handleMessage(msg: Looper.Message) { }
    internal fun dispatchMessage(msg: Looper.Message): Boolean {
        val cb = callback
        if (cb != null) return cb.handleMessage(msg)
        return false
    }
    fun sendMessage(msg: Looper.Message): Boolean {
        msg.target = this
        msg.whenMillis = Looper.now()
        looper.enqueue(msg)
        return true
    }
    fun sendMessageDelayed(msg: Looper.Message, delayMillis: Long): Boolean {
        msg.target = this
        msg.whenMillis = Looper.now() + delayMillis
        looper.enqueue(msg)
        return true
    }
    fun sendMessageAtTime(msg: Looper.Message, uptimeMillis: Long): Boolean {
        msg.target = this
        msg.whenMillis = uptimeMillis
        looper.enqueue(msg)
        return true
    }
    fun post(r: Runnable): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = Looper.now()
        looper.enqueue(m)
        return true
    }
    fun postDelayed(r: Runnable, delayMillis: Long): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = Looper.now() + delayMillis
        looper.enqueue(m)
        return true
    }
    fun postAtTime(r: Runnable, uptimeMillis: Long): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = uptimeMillis
        looper.enqueue(m)
        return true
    }
    fun postAtFrontOfQueue(r: Runnable): Boolean { return post(r) }
    fun hasMessages(what: Int): Boolean { return false }
    fun sendEmptyMessage(what: Int): Boolean { return sendMessage(Looper.Message(what, null)) }
    fun sendEmptyMessageDelayed(what: Int, delayMillis: Long): Boolean { return sendMessageDelayed(Looper.Message(what, null), delayMillis) }
    fun sendEmptyMessageAtTime(what: Int, uptimeMillis: Long): Boolean { return sendMessageAtTime(Looper.Message(what, null), uptimeMillis) }
    fun sendMessageAtFrontOfQueue(msg: Looper.Message): Boolean { return sendMessage(msg) }
    fun removeCallbacks(r: Runnable) { }
    fun removeMessages(what: Int) { }
    fun removeCallbacksAndMessages(token: Any?) { }
    companion object {
        @JvmStatic fun createAsync(l: Looper, cb: Callback?): Handler = Handler(l, cb)
        @JvmStatic fun createAsync(l: Looper): Handler = Handler(l)
    }
}

interface IBinder
open class Binder : IBinder
