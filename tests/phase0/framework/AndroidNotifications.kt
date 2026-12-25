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
    private val channels: ArrayList<String> = ArrayList()
    fun createNotificationChannel(channel: Any?) { if (channel != null) channels.add(channel.toString()) }
    fun createNotificationChannels(channelsList: MutableList<Any?>?) { if (channelsList != null) for (c in channelsList) if (c != null) channels.add(c.toString()) }
    fun getNotificationChannels(): MutableList<Any?> = ArrayList(channels)
    fun getActiveNotifications(): Array<Any?> = emptyArray()
    fun notify(tag: String?, id: Int, notification: android.app.Notification?) { notify(id, notification) }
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
        private var channelId: String = ""
        private var contentIntent: Any? = null
        private var largeIcon: Any? = null
        private var actions: ArrayList<Any?> = ArrayList()
        private var extras: android.os.Bundle? = null
        var autoCancel: Boolean = false
        var ongoing: Boolean = false
        fun setContentTitle(t: CharSequence?): Builder { title = t?.toString() ?: ""; return this }
        fun setContentText(t: CharSequence?): Builder { text = t?.toString() ?: ""; return this }
        fun setSubText(t: CharSequence?): Builder { return this }
        fun setSmallIcon(i: Int): Builder { return this }
        fun setLargeIcon(i: Int): Builder { return this }
        fun setLargeIcon(icon: Any?): Builder { largeIcon = icon; return this }
        fun setAutoCancel(b: Boolean): Builder { autoCancel = b; return this }
        fun setPriority(p: Int): Builder { return this }
        fun setDefaults(d: Int): Builder { return this }
        fun setLights(c: Int, on: Int, off: Int): Builder { return this }
        fun setVibrate(v: LongArray?): Builder { return this }
        fun setSound(u: Any?): Builder { return this }
        fun setSound(u: Any?, a: Int): Builder { return this }
        fun setColor(c: Int): Builder { return this }
        fun setContentIntent(p: Any?): Builder { contentIntent = p; return this }
        fun setDeleteIntent(p: Any?): Builder { return this }
        fun setFullScreenIntent(p: Any?, high: Boolean): Builder { return this }
        fun setContentInfo(t: CharSequence?): Builder { return this }
        fun setCategory(c: String?): Builder { return this }
        fun setGroup(g: String?): Builder { return this }
        fun setGroupSummary(b: Boolean): Builder { return this }
        fun setGroupAlertBehavior(b: Int): Builder { return this }
        fun setLocalOnly(b: Boolean): Builder { return this }
        fun setOnlyAlertOnce(b: Boolean): Builder { return this }
        fun setOngoing(b: Boolean): Builder { ongoing = b; return this }
        fun setNumber(n: Int): Builder { return this }
        fun setProgress(max: Int, progress: Int, indeterminate: Boolean): Builder { return this }
        fun setPublicVersion(n: Any?): Builder { return this }
        fun setRemoteInputHistory(a: Array<CharSequence?>?): Builder { return this }
        fun setSettingsText(t: CharSequence?): Builder { return this }
        fun setShortcutId(id: String?): Builder { return this }
        fun setBadgeIconType(t: Int): Builder { return this }
        fun setBubbleMetadata(m: Any?): Builder { return this }
        fun setAllowSystemGeneratedContextualActions(b: Boolean): Builder { return this }
        fun setChannelId(id: String?): Builder { channelId = id ?: ""; return this }
        fun setShowWhen(b: Boolean): Builder { return this }
        fun setWhen(w: Long): Builder { return this }
        fun setUsesChronometer(b: Boolean): Builder { return this }
        fun setTicker(t: CharSequence?): Builder { return this }
        fun setVisibility(v: Int): Builder { return this }
        fun setForegroundServiceBehavior(b: Int): Builder { return this }
        fun setSilent(b: Boolean): Builder { return this }
        fun setPriority(p: Any?): Builder { return this }
        fun setExtras(b: android.os.Bundle?): Builder { extras = b; return this }
        fun setStyle(style: Any?): Builder { return this }
        fun addAction(icon: Int, title: CharSequence?, intent: Any?): Builder { return this }
        fun addAction(action: Any?): Builder { return this }
        fun setContent(view: Any?): Builder { return this }
        fun setCustomContentView(view: Any?): Builder { return this }
        fun setCustomBigContentView(view: Any?): Builder { return this }
        fun setCustomHeadsUpContentView(view: Any?): Builder { return this }
        fun build(): Notification {
            val n = Notification(title, text)
            n.channelId = channelId
            n.contentIntent = contentIntent
            n.autoCancel = autoCancel
            n.ongoing = ongoing
            n.extras = extras
            return n
        }
    }
    var title: String = ""
    var text: String = ""
    var channelId: String = ""
    var contentIntent: Any? = null
    var autoCancel: Boolean = false
    var ongoing: Boolean = false
    var extras: android.os.Bundle? = null
    constructor()
    constructor(title: String, text: String) { this.title = title; this.text = text }
    override fun toString(): String = "Notification($title: $text)"
}
