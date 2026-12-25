package android.os

class CancellationSignal {
    interface OnCancelListener { fun onCancel() }
    fun setOnCancelListener(l: OnCancelListener?) { }
    fun cancel() { }
    fun throwIfCanceled() { }
    fun isCanceled(): Boolean = false
}

open class Handler {
    private var looperField: Looper
    private var callback: Callback? = null
    constructor() { looperField = Looper.getMainLooper() }
    constructor(cb: Callback?) { looperField = Looper.getMainLooper(); callback = cb }
    constructor(l: Looper) { looperField = l }
    constructor(l: Looper, cb: Callback?) { looperField = l; callback = cb }
    constructor(l: Looper, cb: Callback?, async: Boolean) { looperField = l; callback = cb }
    fun getLooper(): Looper = looperField
    fun getImpl(): Any? = this
    fun getMessageName(msg: Looper.Message?): String? = msg?.let { "Message(" + it.what + ")" }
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
        looperField.enqueue(msg)
        return true
    }
    fun sendMessageDelayed(msg: Looper.Message, delayMillis: Long): Boolean {
        msg.target = this
        msg.whenMillis = Looper.now() + delayMillis
        looperField.enqueue(msg)
        return true
    }
    fun sendMessageAtTime(msg: Looper.Message, uptimeMillis: Long): Boolean {
        msg.target = this
        msg.whenMillis = uptimeMillis
        looperField.enqueue(msg)
        return true
    }
    fun post(r: Runnable): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = Looper.now()
        looperField.enqueue(m)
        return true
    }
    fun postDelayed(r: Runnable, delayMillis: Long): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = Looper.now() + delayMillis
        looperField.enqueue(m)
        return true
    }
    fun postAtTime(r: Runnable, uptimeMillis: Long): Boolean {
        val m = Looper.Message()
        m.callback = r
        m.target = this
        m.whenMillis = uptimeMillis
        looperField.enqueue(m)
        return true
    }
    fun postAtFrontOfQueue(r: Runnable): Boolean { return post(r) }
    fun hasMessages(what: Int): Boolean { return false }
    fun sendEmptyMessage(what: Int): Boolean { return sendMessage(Looper.Message(what, null)) }
    fun sendEmptyMessageDelayed(what: Int, delayMillis: Long): Boolean { return sendMessageDelayed(Looper.Message(what, null), delayMillis) }
    fun sendEmptyMessageAtTime(what: Int, uptimeMillis: Long): Boolean { return sendMessageAtTime(Looper.Message(what, null), uptimeMillis) }
    fun sendMessageAtFrontOfQueue(msg: Looper.Message): Boolean { return sendMessage(msg) }
    fun removeCallbacks(r: Runnable): Boolean { looperField.removeCallbacks(r, null); return true }
    fun removeCallbacks(r: Runnable, token: Any?) { looperField.removeCallbacks(r, token) }
    fun removeMessages(what: Int) { looperField.removeMessages(what, null) }
    fun removeMessages(what: Int, obj: Any?) { looperField.removeMessages(what, obj) }
    fun removeCallbacksAndMessages(token: Any?) { looperField.removeCallbacksAndMessages(token) }
    companion object {
        @JvmStatic fun createAsync(l: Looper, cb: Callback?): Handler = Handler(l, cb)
        @JvmStatic fun createAsync(l: Looper): Handler = Handler(l)
    }
}

interface IBinder
open class Binder : IBinder
