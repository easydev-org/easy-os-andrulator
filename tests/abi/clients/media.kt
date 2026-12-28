// ABI client: MediaSession/PlaybackState/Notification.Action+BigTextStyle/ShapeDrawable+shapes/KeyCharacterMap/RemoteCallbackList/Context system services.
fun main() {
    // PlaybackState.Builder -> MediaSession
    val ps = android.media.session.PlaybackState.Builder()
        .setState(3, 1200L, 1.0f)
        .setActions(7L)
        .setBufferedPosition(500L)
        .setActiveQueueItemId(4L)
        .setErrorMessage("err")
        .setExtras(android.os.Bundle().apply { putString("k", "v") })
        .build()
    println("ps.state=" + ps.state + " pos=" + ps.position + " speed=" + ps.playbackSpeed + " actions=" + ps.actions + " buffered=" + ps.bufferedPosition + " qid=" + ps.activeQueueItemId + " err=" + ps.errorMessage + " extra=" + ps.extras?.getString("k") + " active=" + ps.isActive)
    val session = android.media.session.MediaSession(android.app.Application(), "tag")
    session.setCallback(object : android.media.session.MediaSession.Callback() {})
    session.setCallback(object : android.media.session.MediaSession.Callback() {}, android.os.Handler())
    session.setActive(true)
    session.setPlaybackState(ps)
    println("session.active=" + session.isActive + " token=" + (session.sessionToken != null))
    session.setFlags(3)
    session.setMediaButtonReceiver(null)
    session.release()
    println("session.released=" + session.isActive)

    // Notification.Action.Builder + BigTextStyle
    val action = android.app.Notification.Action.Builder(0, "Go", null)
        .setAllowGeneratedReplies(true)
        .setAuthenticationRequired(false)
        .setContextual(false)
        .setSemanticAction(1)
        .addExtras(android.os.Bundle().apply { putInt("x", 1) })
        .build()
    println("action.title=" + action.title + " extras=" + action.extras.size())
    val big = android.app.Notification.BigTextStyle().bigText("long text").setBigContentTitle("title")
    println("bigtext=" + (big != null))
    val ch = android.app.NotificationChannel("id", "name", 3)
    ch.setAllowBubbles(true)
    ch.setLockscreenVisibility(1)
    println("channel=" + ch.id + " " + ch.lockscreenVisibility)

    // ShapeDrawable + shapes
    val sd = android.graphics.drawable.ShapeDrawable(android.graphics.drawable.shapes.OvalShape())
    sd.paint.setColor(0xFF00FF00.toInt())
    println("shape.paint=" + Integer.toHexString(sd.paint.color) + " shape=" + (sd.shape != null))
    val rr = android.graphics.drawable.shapes.RoundRectShape(floatArrayOf(1f, 1f, 1f, 1f, 1f, 1f, 1f, 1f), null, null)
    println("shape.rr=" + (rr.clone() != null) + " rect=" + (android.graphics.drawable.shapes.RectShape() != null))

    // KeyCharacterMap
    val kcm = android.view.KeyCharacterMap.load(-1)
    println("kcm.type=" + kcm.keyboardType + " dead=" + android.view.KeyCharacterMap.getDeadChar(1, 2))

    // RemoteCallbackList + CloseGuard + Debug
    val rcl = android.os.RemoteCallbackList<android.os.IInterface>()
    println("rcl.empty=" + (rcl.beginBroadcast() == 0))
    rcl.finishBroadcast()
    rcl.kill()
    println("rcl.killed=" + rcl.registeredCallbackCount)
    println("debug=" + android.os.Debug.isDebuggerConnected())

    // Context system services resolve to real classes
    val ctx = android.app.Application()
    println("svc.alarm=" + (ctx.getSystemService(android.content.Context.ALARM_SERVICE) is android.app.AlarmManager))
    println("svc.locale=" + (ctx.getSystemService("locale") is android.app.LocaleManager))
    println("svc.restrictions=" + (ctx.getSystemService("restrictions") is android.content.RestrictionsManager))
    println("svc.keyguard=" + (ctx.getSystemService(android.content.Context.KEYGUARD_SERVICE) is android.app.KeyguardManager))

    println("END")
}
