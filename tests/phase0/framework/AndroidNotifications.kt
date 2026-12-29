package android.app

import android.content.Context

open class NotificationManager(private val context: Context?) {
    constructor() : this(null)
    external fun nativeNotify(pkg: String, text: String): Boolean
    private val posted: ArrayList<String> = ArrayList()

    fun notify(id: Int, notification: Any?) {
        val text = notification?.toString() ?: ("notif#" + id)
        posted.add(text); activeIds[id] = text
        nativeNotify(context?.packageName ?: "app", text)
    }
    fun notify(tag: String?, id: Int, notification: Any?) { notify(id, notification) }
    private val activeIds = LinkedHashMap<Int, String>()
    fun cancel(id: Int) { activeIds.remove(id) }
    fun cancel(tag: String?, id: Int) { activeIds.remove(id) }
    fun cancelAll() { posted.clear() }
    fun getPosted(): ArrayList<String> = posted
    private val channels: ArrayList<android.app.NotificationChannel> = ArrayList()
    private val channelMap: LinkedHashMap<String, android.app.NotificationChannel> = LinkedHashMap()
    fun createNotificationChannel(channel: android.app.NotificationChannel?) {
        if (channel == null) return
        val id = channel.getId()
        val existing = channelMap[id]
        if (existing != null) channels.remove(existing)
        channelMap[id] = channel; channels.add(channel)
    }
    fun createNotificationChannels(channelsList: MutableList<android.app.NotificationChannel>?) { if (channelsList != null) for (c in channelsList) if (c != null) createNotificationChannel(c) }
    fun getNotificationChannels(): MutableList<android.app.NotificationChannel> = ArrayList(channels)
    fun getNotificationChannel(channelId: String?): android.app.NotificationChannel? = if (channelId == null) null else channelMap[channelId]
    fun deleteNotificationChannel(channelId: String?) { if (channelId != null) { val old = channelMap.remove(channelId); if (old != null) channels.remove(old) } }
    private val channelGroups: LinkedHashMap<String, Any> = LinkedHashMap()
    fun createNotificationChannelGroup(group: android.app.NotificationChannelGroup?) { if (group != null) { try { channelGroups[group.getId()] = group } catch (e: Throwable) { } } }
    fun createNotificationChannelGroups(groups: MutableList<android.app.NotificationChannelGroup>?) { if (groups != null) for (g in groups) createNotificationChannelGroup(g) }
    fun deleteNotificationChannelGroup(groupId: String?) { if (groupId != null) channelGroups.remove(groupId) }
    fun getNotificationChannelGroup(groupId: String?): Any? = if (groupId == null) null else channelGroups[groupId]
    fun getNotificationChannelGroups(): MutableList<Any?> = ArrayList()
    fun getActiveNotifications(): Array<Any?> = emptyArray()
    private var fullScreenIntentAllowed: Boolean = false
    fun canUseFullScreenIntent(): Boolean = fullScreenIntentAllowed
    fun setCanUseFullScreenIntentForTest(b: Boolean) { fullScreenIntentAllowed = b }
    fun areNotificationsEnabled(): Boolean = true
    private var listenerAccessGranted: Boolean = false
    private var policyAccessGranted: Boolean = false
    fun isNotificationListenerAccessGranted(component: android.content.ComponentName?): Boolean = listenerAccessGranted
    fun isNotificationPolicyAccessGranted(): Boolean = policyAccessGranted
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
    open class Action {
        @JvmField var icon: Int = 0
        @JvmField var title: CharSequence? = null
        @JvmField var actionIntent: android.app.PendingIntent? = null
        private var extrasValue: android.os.Bundle = android.os.Bundle()
        constructor(icon: Int, title: CharSequence?, intent: android.app.PendingIntent?) { this.icon = icon; this.title = title; actionIntent = intent }
        constructor(icon: Int, title: CharSequence?, intent: android.app.PendingIntent?, input: Any?) : this(icon, title, intent)
        open fun getIcon(): Int = icon
        open fun getTitle(): CharSequence? = title
        open fun getActionIntent(): android.app.PendingIntent? = actionIntent
        private var remoteInputs: Array<android.app.RemoteInput?>? = null
        private var allowGeneratedReplies: Boolean = false
        private var showsUserInterface: Boolean = true
        private var semanticAction: Int = 0
        private var contextual: Boolean = false
        private var contentDescriptionValue: CharSequence? = null
        open fun getRemoteInputs(): Array<Any?>? = remoteInputs as Array<Any?>?
        open fun setRemoteInputs(inputs: Array<android.app.RemoteInput?>?) { remoteInputs = inputs }
        open fun getAllowGeneratedReplies(): Boolean = allowGeneratedReplies
        open fun getShowsUserInterface(): Boolean = showsUserInterface
        open fun getSemanticAction(): Int = semanticAction
        open fun isContextual(): Boolean = contextual
        open fun getContentDescription(): CharSequence? = contentDescriptionValue
        open fun getExtras(): android.os.Bundle = extrasValue
        open class Builder {
            private val action: Action
            constructor(icon: Int, title: CharSequence?, intent: android.app.PendingIntent?) { action = Action(icon, title, intent) }
            constructor(action: Action?) { this.action = action ?: Action(0, null, null) }
            fun addExtras(extras: android.os.Bundle?): Builder { if (extras != null) action.getExtras().putAll(extras); return this }
            fun setAllowGeneratedReplies(allow: Boolean): Builder { action.allowGeneratedReplies = allow; return this }
            fun setAuthenticationRequired(auth: Boolean): Builder = this
            fun setContextual(contextual: Boolean): Builder { action.contextual = contextual; return this }
            fun setSemanticAction(semanticAction: Int): Builder { action.semanticAction = semanticAction; return this }
            fun setShowsUserInterface(shows: Boolean): Builder { action.showsUserInterface = shows; return this }
            fun setContentDescription(cd: CharSequence?): Builder { action.contentDescriptionValue = cd; return this }
            fun addRemoteInput(input: android.app.RemoteInput?): Builder {
                val cur = action.remoteInputs ?: emptyArray()
                action.remoteInputs = cur + input
                return this
            }
            fun build(): Action = action
        }
    }
    open class Style {
        private var builderValue: Any? = null
        constructor()
        open fun setBuilder(builder: Builder?): Any? { builderValue = builder; return builder }
        fun getBuilder(): Any? = builderValue
    }
    open class BigTextStyle : Style {
        constructor()
        constructor(builder: Builder?)
        fun bigText(cs: CharSequence?): BigTextStyle = this
        fun setBigContentTitle(title: CharSequence?): BigTextStyle = this
        fun setSummaryText(cs: CharSequence?): BigTextStyle = this
    }
    open class BigPictureStyle : Style {
        constructor()
        fun bigPicture(b: android.graphics.Bitmap?): BigPictureStyle = this
        fun setBigContentTitle(title: CharSequence?): BigPictureStyle = this
    }
    open class InboxStyle : Style {
        constructor()
        fun addLine(cs: CharSequence?): InboxStyle = this
        fun setBigContentTitle(title: CharSequence?): InboxStyle = this
    }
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
        fun setShortCriticalText(text: String?): Builder { return this }
        fun setSmallIcon(i: Int): Builder { return this }
        fun setSmallIcon(i: Int, level: Int): Builder { return this }
        fun setSortKey(key: String?): Builder { return this }
        fun setSound(u: android.net.Uri?, attrs: android.media.AudioAttributes?): Builder { return this }
        fun setTicker(t: CharSequence?, views: android.widget.RemoteViews?): Builder { return this }
        fun setTimeoutAfter(durationMs: Long): Builder { return this }
        fun setLargeIcon(i: Int): Builder { return this }
        fun setLargeIcon(icon: Any?): Builder { largeIcon = icon; return this }
        fun setAutoCancel(b: Boolean): Builder { autoCancel = b; return this }
        private var priorityValue: Int = 0
        private var onlyAlertOnceValue: Boolean = false
        private var progressMaxValue: Int = 0
        private var progressValue: Int = 0
        private var progressIndeterminateValue: Boolean = false
        private var publicVersionValue: Any? = null
        fun setPriority(p: Int): Builder { priorityValue = p; return this }
        fun getPriority(): Int = priorityValue
        fun setOnlyAlertOnce(b: Boolean): Builder { onlyAlertOnceValue = b; return this }
        fun setProgress(max: Int, progress: Int, indeterminate: Boolean): Builder { progressMaxValue = max; progressValue = progress; progressIndeterminateValue = indeterminate; return this }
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
        fun setOngoing(b: Boolean): Builder { ongoing = b; return this }
        fun setNumber(n: Int): Builder { return this }
        fun setPublicVersion(n: Any?): Builder { publicVersionValue = n; return this }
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
