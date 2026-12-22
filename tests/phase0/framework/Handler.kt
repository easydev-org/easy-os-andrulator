package android.os

open class Handler(val looper: Looper = Looper.getMainLooper()) {
    open fun handleMessage(msg: Looper.Message) { }
    fun sendMessage(msg: Looper.Message) { looper.post(msg) }
}
