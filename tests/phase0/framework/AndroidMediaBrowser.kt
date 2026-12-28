package android.service.media

open class MediaBrowserService : android.app.Service() {
    private var sessionTokenValue: android.media.session.MediaSession.Token? = null
    override fun onBind(intent: android.content.Intent?): android.os.IBinder? = null
    override fun onCreate() { super.onCreate() }
    open fun onGetRoot(clientPackageName: String?, clientUid: Int, rootHints: android.os.Bundle?): BrowserRoot? = null
    open fun onLoadChildren(parentId: String?, result: Result<*>?) { }
    open fun onLoadChildren(parentId: String?, result: Result<*>?, options: android.os.Bundle?) { }
    open fun onLoadItem(itemId: String?, result: Result<*>?) { }
    fun setSessionToken(token: android.media.session.MediaSession.Token?) { sessionTokenValue = token }
    fun getSessionToken(): android.media.session.MediaSession.Token? = sessionTokenValue
    fun notifyChildrenChanged(parentId: String?) { }
    fun notifyChildrenChanged(parentId: String?, options: android.os.Bundle?) { }
    fun getBrowserRootHints(): android.os.Bundle? = null
    fun getCurrentBrowserInfo(): android.media.session.MediaSessionManager.RemoteUserInfo? = null
    override fun dump(fd: java.io.FileDescriptor?, writer: java.io.PrintWriter?, args: Array<String>?) { }

    open class BrowserRoot(private val rootIdValue: String?, private val extrasValue: android.os.Bundle?) {
        fun getRootId(): String? = rootIdValue
        fun getExtras(): android.os.Bundle? = extrasValue
    }
    open class Result<T> {
        fun sendResult(result: T?) { }
        fun detach() { }
    }
}
