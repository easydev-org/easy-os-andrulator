// ABI client: android.media real state through the public SDK surface
// (MediaSession callback/controller/parcel/queue-items, MediaMetadata parcel,
// Rating parcel, RingtoneManager default/haptic/valid URI).
fun main() {
    val ctx = android.app.Application()

    // MediaSession: callback + controller + transport controls
    val session = android.media.session.MediaSession(ctx, "tag")
    var played = 0; var paused = 0; var seeked = -1L
    val cb = object : android.media.session.MediaSession.Callback() {
        override fun onPlay() { played++ }
        override fun onPause() { paused++ }
        override fun onSeekTo(pos: Long) { seeked = pos }
    }
    session.setCallback(cb)
    session.setMediaButtonReceiver(android.app.PendingIntent.getActivity(ctx, 1, android.content.Intent("x"), 0))
    session.setMediaButtonBroadcastReceiver(android.content.ComponentName("com.example", "com.example.Recv"))
    session.sendSessionEvent("event1", android.os.Bundle().apply { putInt("x", 1) })
    session.setFlags(3)
    session.setActive(true)
    println("session.state=" + session.isActive())
    val ctrl = session.getController()
    val tc = ctrl.getTransportControls()
    tc.play(); tc.pause(); tc.seekTo(500L)
    println("controls=" + played + "," + paused + "," + seeked)
    println("controller.state=" + (ctrl.getPlaybackState() == null) + " token=" + (ctrl.getSessionToken() != null))

    // Token parcel
    val tok = ctrl.getSessionToken()
    println("token.eq=" + (tok == ctrl.getSessionToken()))

    // Parcel round-trip for Metadata/Rating/PlaybackState/Token
    val parcel = android.os.Parcel.obtain()
    val md = android.media.MediaMetadata.Builder().putString("android.media.metadata.TITLE", "Song").putLong("android.media.metadata.DURATION", 1000L).build()
    md.writeToParcel(parcel, 0)
    val r = android.media.Rating.newStarRating(android.media.Rating.RATING_5_STARS, 4.5f)
    r.writeToParcel(parcel, 0)
    val ps = android.media.session.PlaybackState.Builder().setState(3, 1200L, 1.0f).setActions(7L).build()
    ps.writeToParcel(parcel, 0)
    tok.writeToParcel(parcel, 0)
    println("parcel.size=" + parcel.dataSize())
    parcel.recycle()

    // RingtoneManager
    val uri = android.net.Uri.parse("content://custom/ringtone")
    println("ring.isDefault=" + android.media.RingtoneManager.isDefault(android.net.Uri.parse("content://settings/system/ringtone")) + "," + android.media.RingtoneManager.isDefault(uri))
    android.media.RingtoneManager.setActualDefaultRingtoneUri(ctx, android.media.RingtoneManager.TYPE_RINGTONE, uri)
    println("ring.isDefault2=" + android.media.RingtoneManager.isDefault(uri))
    println("ring.haptic=" + android.media.RingtoneManager.hasHapticChannels(uri) + " valid=" + (android.media.RingtoneManager.getValidRingtoneUri(ctx) != null))

    println("END")
}
