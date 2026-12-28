package android.os

open class RemoteCallbackList<E : IInterface> {
    private val callbacks = ArrayList<Any?>()
    private val cookies = ArrayList<Any?>()
    private var broadcasting: ArrayList<Any?>? = null
    constructor()
    fun register(callback: Any?): Boolean { if (callback == null) return false; callbacks.add(callback); cookies.add(null); return true }
    fun register(callback: Any?, cookie: Any?): Boolean { if (callback == null) return false; callbacks.add(callback); cookies.add(cookie); return true }
    fun unregister(callback: Any?): Boolean { val i = callbacks.indexOf(callback); if (i < 0) return false; callbacks.removeAt(i); cookies.removeAt(i); return true }
    fun beginBroadcast(): Int { broadcasting = ArrayList(callbacks); return broadcasting!!.size }
    fun finishBroadcast() { broadcasting = null }
    fun getBroadcastItem(index: Int): Any? = broadcasting?.getOrNull(index)
    fun getBroadcastCookie(index: Int): Any? = cookies.getOrNull(index)
    fun getRegisteredCallbackCount(): Int = callbacks.size
    fun getRegisteredCallbackItem(index: Int): Any? = callbacks.getOrNull(index)
    fun getRegisteredCallbackCookie(index: Int): Any? = cookies.getOrNull(index)
    fun kill() { callbacks.clear(); cookies.clear(); broadcasting = null }
    open fun onCallbackDied(callback: Any?) { }
    open fun onCallbackDied(callback: Any?, cookie: Any?) { }
}

open class CloseGuard {
    constructor()
    fun open(closer: String?) { }
    fun close() { }
    fun warnIfOpen() { }
    companion object {
        @JvmStatic fun get(): CloseGuard = CloseGuard()
    }
}
