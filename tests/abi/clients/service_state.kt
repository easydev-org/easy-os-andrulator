// ABI client: android.service real state through the public SDK surface
// (MediaBrowserService session token + bind + overridable callbacks,
// BrowserRoot, TileService startActivityAndCollapse).
fun main() {
    var bindCalled = 0
    val svc = object : android.service.media.MediaBrowserService() {
        override fun onGetRoot(clientPackageName: String, clientUid: Int, rootHints: android.os.Bundle?): android.service.media.MediaBrowserService.BrowserRoot =
            android.service.media.MediaBrowserService.BrowserRoot("root-" + clientPackageName, rootHints)
        override fun onLoadChildren(parentId: String, result: android.service.media.MediaBrowserService.Result<MutableList<android.media.browse.MediaBrowser.MediaItem>>) { }
        override fun onBind(intent: android.content.Intent?): android.os.IBinder? { bindCalled++; return super.onBind(intent) }
    }
    val token = android.media.session.MediaSession(android.app.Application(), "t").getSessionToken()
    svc.setSessionToken(token)
    println("mbs.token=" + (svc.getSessionToken() === token))
    val root = svc.onGetRoot("com.client", 1000, android.os.Bundle().apply { putString("k", "v") })
    println("mbs.root=" + root?.getRootId() + " " + root?.getExtras()?.getString("k"))
    svc.onBind(null)
    println("mbs.bind=" + bindCalled)

    // TileService
    val ts = android.service.quicksettings.TileService()
    val pi = android.app.PendingIntent.getActivity(android.app.Application(), 1, android.content.Intent("x"), 0)
    ts.startActivityAndCollapse(pi)
    ts.startActivityAndCollapse(android.content.Intent("y"))
    println("tile=ok")

    println("END")
}
