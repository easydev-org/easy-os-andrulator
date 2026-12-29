package android.service.media

open class MediaBrowserService : android.app.Service() {
    private var sessionTokenValue: android.media.session.MediaSession.Token? = null
    private var browserRootHintsValue: android.os.Bundle? = null
    private var currentBrowserInfoValue: android.media.session.MediaSessionManager.RemoteUserInfo? = null
    private val childrenChangedCalls: ArrayList<Pair<String?, android.os.Bundle?>> = ArrayList()
    private var dumpCount: Int = 0
    private var lastDumpLine: String? = null
    private var bindCount: Int = 0
    override fun onBind(intent: android.content.Intent?): android.os.IBinder? { bindCount++; return null }
    override fun onCreate() { super.onCreate() }
    fun getBindCount(): Int = bindCount
    open fun onGetRoot(clientPackageName: String?, clientUid: Int, rootHints: android.os.Bundle?): BrowserRoot? = null
    open fun onLoadChildren(parentId: String?, result: Result<*>?) { }
    open fun onLoadChildren(parentId: String?, result: Result<*>?, options: android.os.Bundle?) { }
    open fun onLoadItem(itemId: String?, result: Result<*>?) { }
    fun setSessionToken(token: android.media.session.MediaSession.Token?) { sessionTokenValue = token }
    fun getSessionToken(): android.media.session.MediaSession.Token? = sessionTokenValue
    fun notifyChildrenChanged(parentId: String?) { notifyChildrenChanged(parentId, null) }
    fun notifyChildrenChanged(parentId: String?, options: android.os.Bundle?) { childrenChangedCalls.add(Pair(parentId, options)) }
    fun getChildrenChangedCount(): Int = childrenChangedCalls.size
    fun getLastChildrenChangedParent(): String? = childrenChangedCalls.lastOrNull()?.first
    fun getLastChildrenChangedOptions(): android.os.Bundle? = childrenChangedCalls.lastOrNull()?.second
    fun setBrowserRootHintsForTest(hints: android.os.Bundle?) { browserRootHintsValue = hints }
    fun setCurrentBrowserInfoForTest(info: android.media.session.MediaSessionManager.RemoteUserInfo?) { currentBrowserInfoValue = info }
    fun getBrowserRootHints(): android.os.Bundle? = browserRootHintsValue
    fun getCurrentBrowserInfo(): android.media.session.MediaSessionManager.RemoteUserInfo? = currentBrowserInfoValue
    override fun dump(fd: java.io.FileDescriptor?, writer: java.io.PrintWriter?, args: Array<String>?) {
        dumpCount++
        val line = "MediaBrowserService{dump=" + dumpCount + "}"
        lastDumpLine = line
        try { writer?.println(line) } catch (e: Throwable) { }
    }
    fun getDumpCount(): Int = dumpCount
    fun getLastDumpLine(): String? = lastDumpLine

    open class BrowserRoot(private val rootIdValue: String?, private val extrasValue: android.os.Bundle?) {
        fun getRootId(): String? = rootIdValue
        fun getExtras(): android.os.Bundle? = extrasValue
    }
    open class Result<T> {
        private var resultValue: T? = null
        private var sent: Boolean = false
        private var detached: Boolean = false
        private var sendCount: Int = 0
        fun sendResult(result: T?) { resultValue = result; sent = true; sendCount++ }
        fun detach() { detached = true }
        fun getResult(): T? = resultValue
        fun isSent(): Boolean = sent
        fun isDetached(): Boolean = detached
        fun getSendCount(): Int = sendCount
    }
}
