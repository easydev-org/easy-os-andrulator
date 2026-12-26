package android.media

import android.content.Context
import android.net.Uri

/** android.media.Ringtone: no audio device in the sandbox; state is tracked only. */
open class Ringtone {
    private var title: String = ""
    private var looping: Boolean = false
    private var volume: Float = 1f
    private var playing: Boolean = false
    private var streamType: Int = 2
    private var uri: Uri? = null
    constructor()
    internal constructor(uri: Uri?) { this.uri = uri }
    open fun setStreamType(t: Int) { streamType = t }
    open fun getStreamType(): Int = streamType
    open fun setLooping(b: Boolean) { looping = b }
    open fun isLooping(): Boolean = looping
    open fun setVolume(v: Float) { volume = v }
    open fun getVolume(): Float = volume
    open fun getTitle(context: Context?): String = title
    open fun play() { playing = true }
    open fun stop() { playing = false }
    open fun isPlaying(): Boolean = playing
}

/** android.media.RingtoneManager: default ringtone URIs (no system media store). */
open class RingtoneManager(private val context: Context?) {
    private var typeValue: Int = TYPE_RINGTONE
    constructor(context: Context?, uri: Uri?) : this(context) { }
    open fun setType(t: Int) { typeValue = t }
    open fun getRingtoneUri(position: Int): Uri = defaultUriFor(typeValue)
    open fun getRingtone(position: Int): Ringtone = Ringtone(defaultUriFor(typeValue))
    companion object {
        const val TYPE_RINGTONE: Int = 1
        const val TYPE_NOTIFICATION: Int = 2
        const val TYPE_ALARM: Int = 4
        const val TYPE_ALL: Int = 7
        @JvmStatic fun getDefaultUri(type: Int): Uri = defaultUriFor(type)
        private fun defaultUriFor(type: Int): Uri = when (type) {
            TYPE_NOTIFICATION -> Uri.parse("content://settings/system/notification_sound")
            TYPE_ALARM -> Uri.parse("content://settings/system/alarm_alert")
            else -> Uri.parse("content://settings/system/ringtone")
        }
        @JvmStatic fun getRingtone(context: Context?, ringtoneUri: Uri?): Ringtone = Ringtone(ringtoneUri)
        @JvmStatic fun getActualDefaultRingtoneUri(context: Context?, type: Int): Uri? = defaultUriFor(type)
        @JvmStatic fun setActualDefaultRingtoneUri(context: Context?, type: Int, ringtoneUri: Uri?) { }
        @JvmStatic fun isDefault(ringtoneUri: Uri?): Boolean = false
        @JvmStatic fun getDefaultType(ringtoneUri: Uri?): Int = TYPE_RINGTONE
        @JvmStatic fun hasHapticChannels(ringtoneUri: Uri?): Boolean = false
        @JvmStatic fun getValidRingtoneUri(context: Context?): Uri? = null
    }
}

/** Minimal SoundPool: loads/plays are accepted but produce no audio. */
open class SoundPool {
    private var nextId: Int = 1
    constructor()
    constructor(maxStreams: Int, streamType: Int, srcQuality: Int)
    fun load(path: String, priority: Int): Int { val id = nextId; nextId += 1; return id }
    fun load(context: Context?, resId: Int, priority: Int): Int { val id = nextId; nextId += 1; return id }
    fun load(afd: android.content.res.AssetFileDescriptor, priority: Int): Int { val id = nextId; nextId += 1; return id }
    fun load(fd: java.io.FileDescriptor, offset: Long, length: Long, priority: Int): Int { val id = nextId; nextId += 1; return id }
    fun play(soundID: Int, leftVolume: Float, rightVolume: Float, priority: Int, loop: Int, rate: Float): Int = 1
    fun stop(streamID: Int) { }
    fun pause(streamID: Int) { }
    fun resume(streamID: Int) { }
    fun release() { }
    fun unload(soundID: Int): Boolean = true
    fun setVolume(streamID: Int, leftVolume: Float, rightVolume: Float) { }
    fun setLoop(streamID: Int, loop: Int) { }
    fun setRate(streamID: Int, rate: Float) { }
    fun setPriority(streamID: Int, priority: Int) { }
    fun setOnLoadCompleteListener(l: OnLoadCompleteListener?) { }
    interface OnLoadCompleteListener { fun onLoadComplete(soundPool: SoundPool?, sampleId: Int, status: Int) }
    open class Builder {
        private var maxStreams: Int = 1
        constructor()
        fun setMaxStreams(maxStreams: Int): Builder { this.maxStreams = maxStreams; return this }
        fun setAudioAttributes(attributes: AudioAttributes?): Builder = this
        fun build(): SoundPool = SoundPool(maxStreams, 3, 0)
    }
}
