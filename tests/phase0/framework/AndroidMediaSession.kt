package android.media.session

open class MediaSession(context: android.content.Context?, tag: String?) {
    constructor(context: android.content.Context?, tag: String?, extras: android.os.Bundle?) : this(context, tag)
    private var callbackValue: Callback? = null
    private var activeValue: Boolean = false
    private var playbackStateValue: PlaybackState? = null
    private var flagsValue: Int = 0
    private var tokenValue: Token = Token()
    private var mediaButtonReceiverValue: android.app.PendingIntent? = null
    private var mediaButtonBroadcastReceiverValue: android.content.ComponentName? = null
    private var sessionActivityValue: android.app.PendingIntent? = null
    private var metadataValue: android.media.MediaMetadata? = null
    private var playbackToLocalValue: android.media.AudioAttributes? = null
    private var playbackToRemoteValue: Any? = null
    private var playbackTypeValue: Int = 0
    private var queueValue: MutableList<QueueItem>? = null
    private var queueTitleValue: CharSequence? = null
    private var ratingTypeValue: Int = 0
    private var extrasValue: android.os.Bundle? = null
    private val sessionEvents: ArrayList<String?> = ArrayList()
    private val sessionEventExtras: ArrayList<android.os.Bundle?> = ArrayList()
    private var releaseCount: Int = 0
    init { MediaSessionRegistry.register(this) }
    fun getCallbackForTest(): Callback? = callbackValue
    fun setCallback(callback: Callback?) { callbackValue = callback }
    fun setCallback(callback: Callback?, handler: android.os.Handler?) { callbackValue = callback }
    fun setActive(active: Boolean) { activeValue = active }
    fun isActive(): Boolean = activeValue
    fun setFlags(flags: Int) { flagsValue = flags }
    fun getFlags(): Int = flagsValue
    fun setMediaButtonReceiver(pi: android.app.PendingIntent?) { mediaButtonReceiverValue = pi }
    fun getMediaButtonReceiver(): android.app.PendingIntent? = mediaButtonReceiverValue
    fun setMediaButtonBroadcastReceiver(receiver: android.content.ComponentName?) { mediaButtonBroadcastReceiverValue = receiver }
    fun getMediaButtonBroadcastReceiver(): android.content.ComponentName? = mediaButtonBroadcastReceiverValue
    fun setPlaybackState(state: PlaybackState?) { playbackStateValue = state }
    fun getPlaybackState(): PlaybackState? = playbackStateValue
    fun getSessionToken(): Token = tokenValue
    fun getController(): MediaController = MediaController().also { it.linkSession(this) }
    fun release() { activeValue = false; callbackValue = null; releaseCount++ }
    fun getReleaseCount(): Int = releaseCount
    fun sendSessionEvent(event: String?, extras: android.os.Bundle?) { sessionEvents.add(event); sessionEventExtras.add(extras) }
    fun getSessionEventCount(): Int = sessionEvents.size
    fun getLastSessionEvent(): String? = sessionEvents.lastOrNull()
    fun getLastSessionEventExtras(): android.os.Bundle? = sessionEventExtras.lastOrNull()
    fun setMetadata(metadata: android.media.MediaMetadata?) { metadataValue = metadata }
    fun getMetadata(): android.media.MediaMetadata? = metadataValue
    fun setSessionActivity(pi: android.app.PendingIntent?) { sessionActivityValue = pi }
    fun getSessionActivity(): android.app.PendingIntent? = sessionActivityValue
    fun setPlaybackToLocal(attrs: android.media.AudioAttributes?) { playbackToLocalValue = attrs; playbackTypeValue = 1; playbackToRemoteValue = null }
    fun getPlaybackToLocal(): android.media.AudioAttributes? = playbackToLocalValue
    fun setPlaybackToRemote(volumeProvider: Any?) { playbackToRemoteValue = volumeProvider; playbackTypeValue = 2; playbackToLocalValue = null }
    fun getPlaybackToRemote(): Any? = playbackToRemoteValue
    fun getPlaybackType(): Int = playbackTypeValue
    fun setQueue(queue: MutableList<QueueItem>?) { queueValue = if (queue == null) null else ArrayList(queue) }
    fun getQueue(): MutableList<QueueItem>? = queueValue
    fun setQueueTitle(title: CharSequence?) { queueTitleValue = title }
    fun getQueueTitle(): CharSequence? = queueTitleValue
    fun setRatingType(type: Int) { ratingTypeValue = type }
    fun getRatingType(): Int = ratingTypeValue
    fun setExtras(extras: android.os.Bundle?) { extrasValue = extras }
    fun getExtras(): android.os.Bundle? = extrasValue
    fun getCurrentControllerInfo(): android.media.session.MediaSessionManager.RemoteUserInfo = android.media.session.MediaSessionManager.RemoteUserInfo("app", 0, 0)

    open class Token {
        private val id: Int
        constructor() { id = nextTokenId++ }
        override fun equals(other: Any?): Boolean = other is Token && other.id == id
        override fun hashCode(): Int = id
        fun describeContents(): Int = 0
        fun writeToParcel(dest: android.os.Parcel?, flags: Int) { dest?.writeInt(id) }
        fun getId(): Int = id
        companion object { private var nextTokenId: Int = 1 }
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
        private var descriptionValue: Any? = null
        private var queueIdValue: Long = 0L
        constructor()
        constructor(description: Any?, id: Long) { descriptionValue = description; queueIdValue = id }
        fun getDescription(): Any? = descriptionValue
        fun getQueueId(): Long = queueIdValue
        fun describeContents(): Int = 0
        fun writeToParcel(dest: android.os.Parcel?, flags: Int) { dest?.writeLong(queueIdValue) }
    }
}

open class MediaController {
    private var sessionValue: MediaSession? = null
    private val callbacks: ArrayList<Any?> = ArrayList()
    private var transportControlsValue: Any? = null
    private var pendingState: PlaybackState? = null
    private var pendingMetadata: android.media.MediaMetadata? = null
    constructor()
    internal constructor(token: MediaSession.Token) { sessionValue = MediaSessionRegistry.find(token) }
    internal fun linkSession(s: MediaSession) { sessionValue = s }
    fun getSessionToken(): MediaSession.Token = sessionValue?.getSessionToken() ?: MediaSession.Token()
    fun getPlaybackState(): PlaybackState? = sessionValue?.getPlaybackState() ?: pendingState
    fun getMetadata(): android.media.MediaMetadata? = sessionValue?.getMetadata() ?: pendingMetadata
    fun getTransportControls(): Any? {
        if (transportControlsValue == null) transportControlsValue = TransportControlsProxy(sessionValue)
        return transportControlsValue
    }
    fun registerCallback(cb: Any?) { if (cb != null && !callbacks.contains(cb)) callbacks.add(cb) }
    fun unregisterCallback(cb: Any?) { callbacks.remove(cb) }
    fun getCallbackCount(): Int = callbacks.size
    fun setPlaybackStateForTest(s: PlaybackState?) { pendingState = s }
    fun setMetadataForTest(m: android.media.MediaMetadata?) { pendingMetadata = m }
}

/** TransportControls proxy that forwards to the linked MediaSession.Callback. */
open class TransportControlsProxy(private val session: MediaSession?) {
    fun play() { session?.getCallbackForTest()?.onPlay() }
    fun pause() { session?.getCallbackForTest()?.onPause() }
    fun stop() { session?.getCallbackForTest()?.onStop() }
    fun skipToNext() { session?.getCallbackForTest()?.onSkipToNext() }
    fun skipToPrevious() { session?.getCallbackForTest()?.onSkipToPrevious() }
    fun fastForward() { session?.getCallbackForTest()?.onFastForward() }
    fun rewind() { session?.getCallbackForTest()?.onRewind() }
    fun seekTo(pos: Long) { session?.getCallbackForTest()?.onSeekTo(pos) }
    fun setRating(rating: android.media.Rating?) { session?.getCallbackForTest()?.onSetRating(rating) }
    fun setPlaybackSpeed(speed: Float) { session?.getCallbackForTest()?.onSetPlaybackSpeed(speed) }
    fun sendCustomAction(action: String?, args: android.os.Bundle?) { session?.getCallbackForTest()?.onCustomAction(action, args) }
}

internal object MediaSessionRegistry {
    private val sessions: HashMap<MediaSession.Token, MediaSession> = HashMap()
    fun register(s: MediaSession) { sessions[s.getSessionToken()] = s }
    fun find(t: MediaSession.Token): MediaSession? = sessions[t]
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
    fun writeToParcel(dest: android.os.Parcel?, flags: Int) {
        if (dest == null) return
        dest.writeInt(stateValue); dest.writeLong(positionValue); dest.writeFloat(playbackSpeedValue)
        dest.writeLong(actionsValue); dest.writeLong(bufferedPositionValue); dest.writeLong(activeQueueItemIdValue)
        dest.writeValue(errorMessageValue?.toString())
    }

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
