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
        private val defaultUris: HashMap<Int, Uri?> = HashMap()
        private val hapticUris: HashSet<String> = HashSet()
        @JvmStatic fun setActualDefaultRingtoneUri(context: Context?, type: Int, ringtoneUri: Uri?) { defaultUris[type] = ringtoneUri }
        @JvmStatic fun isDefault(ringtoneUri: Uri?): Boolean {
            if (ringtoneUri == null) return false
            val s = ringtoneUri.toString()
            if (s.startsWith("content://settings/system/")) return true
            for (v in defaultUris.values) if (v?.toString() == s) return true
            return false
        }
        @JvmStatic fun getDefaultType(ringtoneUri: Uri?): Int = TYPE_RINGTONE
        @JvmStatic fun hasHapticChannels(ringtoneUri: Uri?): Boolean = ringtoneUri != null && hapticUris.contains(ringtoneUri.toString())
        fun setHapticChannelsForTest(uri: Uri?, has: Boolean) { if (uri != null) { if (has) hapticUris.add(uri.toString()) else hapticUris.remove(uri.toString()) } }
        @JvmStatic fun getValidRingtoneUri(context: Context?): Uri? = defaultUriFor(TYPE_RINGTONE)
    }
}

/** Minimal SoundPool: loads/plays are accepted but produce no audio. */
open class SoundPool {
    private var nextId: Int = 1
    private var nextStreamId: Int = 1
    private var loadCompleteListener: OnLoadCompleteListener? = null
    private var released: Boolean = false
    private val streamState = java.util.HashMap<Int, Int>()
    private val streamVolume = java.util.HashMap<Int, Float>()
    private val streamLoop = java.util.HashMap<Int, Int>()
    private val streamRate = java.util.HashMap<Int, Float>()
    private val streamPriority = java.util.HashMap<Int, Int>()
    constructor()
    constructor(maxStreams: Int, streamType: Int, srcQuality: Int)
    fun load(path: String, priority: Int): Int { val id = nextId; nextId += 1; try { loadCompleteListener?.onLoadComplete(this, id, 0) } catch (e: Throwable) { }; return id }
    fun load(context: Context?, resId: Int, priority: Int): Int { val id = nextId; nextId += 1; try { loadCompleteListener?.onLoadComplete(this, id, 0) } catch (e: Throwable) { }; return id }
    fun load(afd: android.content.res.AssetFileDescriptor, priority: Int): Int { val id = nextId; nextId += 1; try { loadCompleteListener?.onLoadComplete(this, id, 0) } catch (e: Throwable) { }; return id }
    fun load(fd: java.io.FileDescriptor, offset: Long, length: Long, priority: Int): Int { val id = nextId; nextId += 1; try { loadCompleteListener?.onLoadComplete(this, id, 0) } catch (e: Throwable) { }; return id }
    fun play(soundID: Int, leftVolume: Float, rightVolume: Float, priority: Int, loop: Int, rate: Float): Int {
        if (released) return 0
        val sid = nextStreamId; nextStreamId += 1
        streamState[sid] = 1; streamVolume[sid] = leftVolume; streamLoop[sid] = loop; streamRate[sid] = rate; streamPriority[sid] = priority
        return sid
    }
    fun stop(streamID: Int) { streamState[streamID] = 0 }
    fun pause(streamID: Int) { if (streamState[streamID] == 1) streamState[streamID] = 2 }
    fun resume(streamID: Int) { if (streamState[streamID] == 2) streamState[streamID] = 1 }
    fun release() { released = true; streamState.clear() }
    fun unload(soundID: Int): Boolean = true
    fun setVolume(streamID: Int, leftVolume: Float, rightVolume: Float) { streamVolume[streamID] = leftVolume }
    fun setLoop(streamID: Int, loop: Int) { streamLoop[streamID] = loop }
    fun setRate(streamID: Int, rate: Float) { streamRate[streamID] = rate }
    fun setPriority(streamID: Int, priority: Int) { streamPriority[streamID] = priority }
    fun setOnLoadCompleteListener(l: OnLoadCompleteListener?) { loadCompleteListener = l }
    interface OnLoadCompleteListener { fun onLoadComplete(soundPool: SoundPool?, sampleId: Int, status: Int) }
    open class Builder {
        private var maxStreams: Int = 1
        constructor()
        fun setMaxStreams(maxStreams: Int): Builder { this.maxStreams = maxStreams; return this }
        fun setAudioAttributes(attributes: AudioAttributes?): Builder = this
        fun build(): SoundPool = SoundPool(maxStreams, 3, 0)
    }
}


open class MediaPlayer {
    private var prepared: Boolean = false
    private var playing: Boolean = false
    private var dataSource: String? = null
    private var loop: Boolean = false
    private var volumeLeft: Float = 1f
    private var volumeRight: Float = 1f
    private var audioAttributes: android.media.AudioAttributes? = null
    private var audioStreamType: Int = 3
    private var wakeMode: Int = 0
    private var durationMs: Int = 0
    private var positionMs: Int = 0
    private var videoWidth: Int = 0
    private var videoHeight: Int = 0
    private var surface: android.view.Surface? = null
    private var display: android.view.SurfaceHolder? = null
    private var timedText: ArrayList<Pair<String, String>> = ArrayList()
    private var onPreparedListener: OnPreparedListener? = null
    private var onCompletionListener: OnCompletionListener? = null
    private var onErrorListener: OnErrorListener? = null
    private var onInfoListener: OnInfoListener? = null
    private var onBufferingUpdateListener: OnBufferingUpdateListener? = null
    private var onSeekCompleteListener: OnSeekCompleteListener? = null
    private var onVideoSizeChangedListener: OnVideoSizeChangedListener? = null
    private var decodedPcm: ByteArray? = null
    private var decodedRate: Int = 0
    private var decodedChannels: Int = 0
    external fun nativeDecodeAudio(path: String): ByteArray?
    external fun nativeDecodeAudioRate(path: String): Int
    external fun nativeDecodeAudioChannels(path: String): Int
    constructor()
    open fun setDataSource(path: String?) { dataSource = path }
    open fun setDataSource(context: android.content.Context?, uri: android.net.Uri?) { dataSource = uri?.toString() }
    open fun setDataSource(fd: java.io.FileDescriptor?, offset: Long, length: Long) { dataSource = "fd" }
    open fun prepare() {
        val p = dataSource
        if (p != null && p.startsWith("file://")) {
            val path = p.removePrefix("file://")
            try {
                val pcm = nativeDecodeAudio(path)
                if (pcm != null) {
                    decodedPcm = pcm; decodedRate = nativeDecodeAudioRate(path); decodedChannels = nativeDecodeAudioChannels(path)
                    val rate = if (decodedRate > 0) decodedRate else 44100
                    durationMs = if (decodedChannels > 0) ((pcm.size / (2 * decodedChannels)).toLong() * 1000 / rate).toInt() else 0
                }
            } catch (e: Throwable) { }
        }
        prepared = true; try { onPreparedListener?.onPrepared(this) } catch (e: Throwable) { }
    }
    /** Probe: decoded PCM (16-bit LE) from prepare() of a local audio file, or null. */
    fun probeDecodedPcm(): ByteArray? = decodedPcm
    fun probeDecodedSampleRate(): Int = decodedRate
    fun probeDecodedChannels(): Int = decodedChannels
    fun probeDurationMs(): Int = durationMs
    open fun prepareAsync() { prepare() }
    open fun start() { playing = true }
    open fun pause() { playing = false }
    open fun stop() { playing = false; prepared = false; positionMs = 0 }
    open fun reset() { playing = false; prepared = false; dataSource = null; positionMs = 0; loop = false }
    open fun release() { playing = false; prepared = false; dataSource = null; surface = null; display = null }
    open fun isPlaying(): Boolean = playing
    open fun seekTo(msec: Int) { positionMs = msec.coerceAtLeast(0); try { onSeekCompleteListener?.onSeekComplete(this) } catch (e: Throwable) { } }
    open fun setLooping(looping: Boolean) { loop = looping }
    open fun isLooping(): Boolean = loop
    open fun setVolume(left: Float, right: Float) { volumeLeft = left; volumeRight = right }
    open fun setAudioAttributes(attributes: android.media.AudioAttributes?) { audioAttributes = attributes }
    open fun setAudioStreamType(streamType: Int) { audioStreamType = streamType }
    open fun setWakeMode(context: android.content.Context?, mode: Int) { wakeMode = mode }
    open fun setOnPreparedListener(listener: OnPreparedListener?) { onPreparedListener = listener }
    open fun setOnCompletionListener(listener: OnCompletionListener?) { onCompletionListener = listener }
    open fun setOnErrorListener(listener: OnErrorListener?) { onErrorListener = listener }
    open fun setOnInfoListener(listener: OnInfoListener?) { onInfoListener = listener }
    open fun setOnBufferingUpdateListener(listener: OnBufferingUpdateListener?) { onBufferingUpdateListener = listener }
    open fun setOnSeekCompleteListener(listener: OnSeekCompleteListener?) { onSeekCompleteListener = listener }
    open fun setOnVideoSizeChangedListener(listener: OnVideoSizeChangedListener?) { onVideoSizeChangedListener = listener }
    open fun getDuration(): Int = durationMs
    open fun getCurrentPosition(): Int = positionMs
    open fun getVideoWidth(): Int = videoWidth
    open fun getVideoHeight(): Int = videoHeight
    open fun setVideoSurface(surface: android.view.Surface?) { this.surface = surface }
    open fun setDisplay(holder: android.view.SurfaceHolder?) { display = holder }
    open fun addTimedTextSource(path: String?, mimeType: String?) { timedText.add((path ?: "") to (mimeType ?: "")) }
    interface OnPreparedListener { fun onPrepared(mp: MediaPlayer?) }
    interface OnCompletionListener { fun onCompletion(mp: MediaPlayer?) }
    interface OnErrorListener { fun onError(mp: MediaPlayer?, what: Int, extra: Int): Boolean }
    interface OnInfoListener { fun onInfo(mp: MediaPlayer?, what: Int, extra: Int): Boolean }
    interface OnBufferingUpdateListener { fun onBufferingUpdate(mp: MediaPlayer?, percent: Int) }
    interface OnSeekCompleteListener { fun onSeekComplete(mp: MediaPlayer?) }
    interface OnVideoSizeChangedListener { fun onVideoSizeChanged(mp: MediaPlayer?, width: Int, height: Int) }
    companion object {
        @JvmStatic fun create(context: android.content.Context?, resid: Int): MediaPlayer = MediaPlayer()
        @JvmStatic fun create(context: android.content.Context?, uri: android.net.Uri?): MediaPlayer = MediaPlayer()
        @JvmStatic fun create(context: android.content.Context?, uri: android.net.Uri?, holder: android.view.SurfaceHolder?): MediaPlayer = MediaPlayer()
    }
}
