package android.media.session

open class MediaSession(context: android.content.Context?, tag: String?) {
    constructor(context: android.content.Context?, tag: String?, extras: android.os.Bundle?) : this(context, tag)
    private var callbackValue: Callback? = null
    private var activeValue: Boolean = false
    private var playbackStateValue: PlaybackState? = null
    private var flagsValue: Int = 0
    private var tokenValue: Token = Token()
    fun setCallback(callback: Callback?) { callbackValue = callback }
    fun setCallback(callback: Callback?, handler: android.os.Handler?) { callbackValue = callback }
    fun setActive(active: Boolean) { activeValue = active }
    fun isActive(): Boolean = activeValue
    fun setFlags(flags: Int) { flagsValue = flags }
    fun getFlags(): Int = flagsValue
    fun setMediaButtonReceiver(pi: android.app.PendingIntent?) { }
    fun setMediaButtonBroadcastReceiver(receiver: android.content.ComponentName?) { }
    fun setPlaybackState(state: PlaybackState?) { playbackStateValue = state }
    fun getPlaybackState(): PlaybackState? = playbackStateValue
    fun getSessionToken(): Token = tokenValue
    fun getController(): MediaController = MediaController()
    fun release() { activeValue = false; callbackValue = null }
    fun sendSessionEvent(event: String?, extras: android.os.Bundle?) { }
    fun setMetadata(metadata: android.media.MediaMetadata?) { }
    fun setSessionActivity(pi: android.app.PendingIntent?) { }
    fun setPlaybackToLocal(attrs: android.media.AudioAttributes?) { }
    fun setPlaybackToRemote(volumeProvider: Any?) { }
    fun setQueue(queue: MutableList<QueueItem>?) { }
    fun setQueueTitle(title: CharSequence?) { }
    fun setRatingType(type: Int) { }
    fun setExtras(extras: android.os.Bundle?) { }
    fun getCurrentControllerInfo(): android.media.session.MediaSessionManager.RemoteUserInfo = android.media.session.MediaSessionManager.RemoteUserInfo("app", 0, 0)

    open class Token {
        constructor()
        override fun equals(other: Any?): Boolean = other is Token
        override fun hashCode(): Int = 0
        fun describeContents(): Int = 0
        fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
    }
    abstract class Callback {
        constructor()
        open fun onCommand(command: String?, extras: android.os.Bundle?, cb: Any?) { }
        open fun onCustomAction(action: String?, extras: android.os.Bundle?) { }
        open fun onPlay() { }
        open fun onPlayFromMediaId(mediaId: String?, extras: android.os.Bundle?) { }
        open fun onPlayFromSearch(query: String?, extras: android.os.Bundle?) { }
        open fun onPlayFromUri(uri: android.net.Uri?, extras: android.os.Bundle?) { }
        open fun onPrepare() { }
        open fun onPrepareFromMediaId(mediaId: String?, extras: android.os.Bundle?) { }
        open fun onPrepareFromSearch(query: String?, extras: android.os.Bundle?) { }
        open fun onPrepareFromUri(uri: android.net.Uri?, extras: android.os.Bundle?) { }
        open fun onPause() { }
        open fun onStop() { }
        open fun onSkipToNext() { }
        open fun onSkipToPrevious() { }
        open fun onFastForward() { }
        open fun onRewind() { }
        open fun onSeekTo(pos: Long) { }
        open fun onSetRating(rating: android.media.Rating?) { }
        open fun onSetPlaybackSpeed(speed: Float) { }
        open fun onMediaButtonEvent(mediaButtonIntent: android.content.Intent?): Boolean = false
    }
    open class QueueItem {
        constructor()
        constructor(description: Any?, id: Long)
        fun getDescription(): Any? = null
        fun getQueueId(): Long = 0L
    }
}

open class MediaController {
    constructor()
    fun getSessionToken(): MediaSession.Token = MediaSession.Token()
    fun getPlaybackState(): PlaybackState? = null
    fun getMetadata(): android.media.MediaMetadata? = null
    fun getTransportControls(): Any? = null
    fun registerCallback(cb: Any?) { }
    fun unregisterCallback(cb: Any?) { }
}

open class PlaybackState {
    internal var stateValue: Int = 0
    internal var positionValue: Long = 0L
    internal var playbackSpeedValue: Float = 0f
    internal var actionsValue: Long = 0L
    internal var bufferedPositionValue: Long = 0L
    internal var activeQueueItemIdValue: Long = -1L
    internal var errorMessageValue: CharSequence? = null
    internal var extrasValue: android.os.Bundle? = null
    constructor()
    fun getState(): Int = stateValue
    fun getPosition(): Long = positionValue
    fun getPlaybackSpeed(): Float = playbackSpeedValue
    fun getActions(): Long = actionsValue
    fun getBufferedPosition(): Long = bufferedPositionValue
    fun getActiveQueueItemId(): Long = activeQueueItemIdValue
    fun getErrorMessage(): CharSequence? = errorMessageValue
    fun getExtras(): android.os.Bundle? = extrasValue
    fun getCustomActions(): MutableList<Any?> = ArrayList()
    fun getLastPositionUpdateTime(): Long = 0L
    fun isActive(): Boolean = stateValue == 3 || stateValue == 4 || stateValue == 5 || stateValue == 6 || stateValue == 8 || stateValue == 9
    override fun toString(): String = "PlaybackState(state=$stateValue)"
    fun describeContents(): Int = 0
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }

    open class Builder {
        private val state: PlaybackState = PlaybackState()
        constructor()
        constructor(from: PlaybackState?) {
            if (from != null) {
                state.stateValue = from.stateValue; state.positionValue = from.positionValue; state.playbackSpeedValue = from.playbackSpeedValue
                state.actionsValue = from.actionsValue; state.bufferedPositionValue = from.bufferedPositionValue
                state.activeQueueItemIdValue = from.activeQueueItemIdValue; state.errorMessageValue = from.errorMessageValue; state.extrasValue = from.extrasValue
            }
        }
        fun setState(stateInt: Int, position: Long, playbackSpeed: Float): Builder { state.stateValue = stateInt; state.positionValue = position; state.playbackSpeedValue = playbackSpeed; return this }
        fun setState(stateInt: Int, position: Long, playbackSpeed: Float, updateTime: Long): Builder { return setState(stateInt, position, playbackSpeed) }
        fun setActions(actions: Long): Builder { state.actionsValue = actions; return this }
        fun setBufferedPosition(bufferedPosition: Long): Builder { state.bufferedPositionValue = bufferedPosition; return this }
        fun setActiveQueueItemId(id: Long): Builder { state.activeQueueItemIdValue = id; return this }
        fun setErrorMessage(errorMessage: CharSequence?): Builder { state.errorMessageValue = errorMessage; return this }
        fun setExtras(extras: android.os.Bundle?): Builder { state.extrasValue = extras; return this }
        fun addCustomAction(action: String?, name: String?, icon: Int): Builder { return this }
        fun addCustomAction(action: Any?): Builder { return this }
        fun build(): PlaybackState = state
    }
}
