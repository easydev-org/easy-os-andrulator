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
    constructor() { looper = Looper.getMainLooper() }
    constructor(l: Looper) { looper = l }
    constructor(l: Looper, cb: Callback?) { looper = l }
    interface Callback { fun handleMessage(msg: Looper.Message): Boolean }
    open fun handleMessage(msg: Looper.Message) { }
    fun sendMessage(msg: Looper.Message) { looper.post(msg) }
    fun post(r: Runnable): Boolean { r.run(); return true }
    fun hasMessages(what: Int): Boolean = false
    fun sendMessageAtFrontOfQueue(msg: Looper.Message) { looper.post(msg) }
    fun sendEmptyMessage(what: Int) { looper.post(Looper.Message(what, null)) }
    fun postDelayed(r: Runnable, delayMillis: Long): Boolean { return true }
    fun removeCallbacks(r: Runnable) { }
    companion object {
        @JvmStatic fun createAsync(l: Looper, cb: Callback?): Handler = Handler(l)
        @JvmStatic fun createAsync(l: Looper): Handler = Handler(l)
    }
}

interface IBinder
class Binder : IBinder
