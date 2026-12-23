package android.app

import android.content.Context

open class NotificationManager(private val context: Context?) {
    constructor() : this(null)
    external fun nativeNotify(pkg: String, text: String): Boolean
    private val posted: ArrayList<String> = ArrayList()

    fun notify(id: Int, notification: Any?) {
        val text = notification?.toString() ?: ("notif#" + id)
        posted.add(text)
        nativeNotify(context?.packageName ?: "app", text)
    }
    fun notify(tag: String?, id: Int, notification: Any?) { notify(id, notification) }
    fun cancel(id: Int) { }
    fun cancel(tag: String?, id: Int) { }
    fun cancelAll() { posted.clear() }
    fun getPosted(): ArrayList<String> = posted
    companion object {
        @JvmField val IMPORTANCE_NONE = 0
        @JvmField val IMPORTANCE_MIN = 1
        @JvmField val IMPORTANCE_LOW = 2
        @JvmField val IMPORTANCE_DEFAULT = 3
        @JvmField val IMPORTANCE_HIGH = 4
        @JvmField val IMPORTANCE_MAX = 5
    }
}

class Notification {
    class Builder(private val context: Context?) {
        private var title: String = ""
        private var text: String = ""
        fun setContentTitle(t: CharSequence?): Builder { title = t?.toString() ?: ""; return this }
        fun setContentText(t: CharSequence?): Builder { text = t?.toString() ?: ""; return this }
        fun setSmallIcon(i: Int): Builder { return this }
        fun setAutoCancel(b: Boolean): Builder { return this }
        fun setPriority(p: Int): Builder { return this }
        fun build(): Notification { return Notification(title, text) }
    }
    var title: String = ""
    var text: String = ""
    constructor()
    constructor(title: String, text: String) { this.title = title; this.text = text }
    override fun toString(): String = "Notification($title: $text)"
}
