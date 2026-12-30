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
        /** Synchronous decode helper shared with MediaCodec (JNI nativeDecodeAudio). */
        @JvmStatic fun decodeAudioSync(path: String): ByteArray? {
            val t = try { MediaPlayer() } catch (e: Throwable) { return null }
            return try { t.nativeDecodeAudio(path) } catch (e: Throwable) { null }
        }
    }
}

/**
 * A10 MediaCodec / MediaFormat / MediaExtractor surface backed by the host decoders
 * (android.media.MediaCodec.nativeDecodeVideo -> videodecode.rs / libvpx; audio -> mediadecode.rs /
 * libsndfile).  The probe path is simplified: configure(format) with a file path, then
 * dequeueOutputBuffer() returns one INFO_OUTPUT_FORMAT_CHANGED and one BUFFER_FLAG_END_OF_STREAM
 * buffer whose `output` holds RGBA pixels (video) or PCM16 (audio).
 */
class MediaFormat() {
    private val values = HashMap<String, Any>()
    constructor(mime: String, width: Int, height: Int) : this() { values["mime"] = mime; values["width"] = width; values["height"] = height }
    fun setString(key: String, v: String?) { if (v != null) values[key] = v }
    fun setInteger(key: String, v: Int) { values[key] = v }
    fun setLong(key: String, v: Long) { values[key] = v }
    fun setFloat(key: String, v: Float) { values[key] = v }
    fun setByteBuffer(key: String, v: Any?) { if (v != null) values[key] = v }
    fun getString(key: String): String? = values[key] as? String
    fun getString(key: String, def: String?): String? = (values[key] as? String) ?: def
    fun getInteger(key: String): Int = (values[key] as? Int) ?: (values[key] as? Long)?.toInt() ?: 0
    fun getInteger(key: String, def: Int): Int = (values[key] as? Int) ?: def
    fun getLong(key: String): Long = (values[key] as? Long) ?: (values[key] as? Int)?.toLong() ?: 0
    fun getFloat(key: String): Float = (values[key] as? Float) ?: 0f
    fun containsKey(key: String): Boolean = values.containsKey(key)
    fun getKeys(): Set<String> = values.keys
    fun setDataSourcePath(p: String) { values["__path"] = p }
    fun dataSourcePath(): String? = values["__path"] as? String
    companion object {
        const val KEY_MIME = "mime"
        const val KEY_WIDTH = "width"
        const val KEY_HEIGHT = "height"
        const val KEY_SAMPLE_RATE = "sample-rate"
        const val KEY_CHANNEL_COUNT = "channel-count"
        const val KEY_MAX_INPUT_SIZE = "max-input-size"
        const val KEY_DURATION = "durationUs"
        @JvmStatic fun createVideoFormat(mime: String, w: Int, h: Int): MediaFormat = MediaFormat(mime, w, h)
        @JvmStatic fun createAudioFormat(mime: String, rate: Int, ch: Int): MediaFormat { val f = MediaFormat(); f.values["mime"] = mime; f.values["sample-rate"] = rate; f.values["channel-count"] = ch; return f }
    }
}

open class MediaCodecInfo {
    private val name: String
    constructor(name: String) { this.name = name }
    open fun getName(): String = name
    open fun isEncoder(): Boolean = false
    open fun getSupportedTypes(): Array<String> = arrayOf("video/x-vnd.on2.vp8", "audio/mpeg", "audio/mp4a-latm", "audio/flac", "audio/raw", "video/avc")
}

class MediaCodec {
    private var configured = false
    private var started = false
    private var format: MediaFormat? = null
    private var width = 0
    private var height = 0
    private var outQueue = ArrayList<ByteArray>()
    private var outFlags = ArrayList<Int>()
    private var outIndex = 0
    private var released = false
    private var decodedRgba: ByteArray? = null
    private var decodedPcm: ByteArray? = null

    external fun nativeDecodeVideo(path: String): ByteArray?
    external fun nativeDecodeVideoWidth(path: String): Int
    external fun nativeDecodeVideoHeight(path: String): Int
    external fun nativeDecodeVideoFrames(path: String): Array<ByteArray?>?

    companion object {
        const val BUFFER_FLAG_KEY_FRAME = 1
        const val BUFFER_FLAG_CODEC_CONFIG = 2
        const val BUFFER_FLAG_END_OF_STREAM = 4
        const val BUFFER_FLAG_PARTIAL_FRAME = 8
        const val INFO_TRY_AGAIN_LATER = -1
        const val INFO_OUTPUT_FORMAT_CHANGED = -2
        const val INFO_OUTPUT_BUFFERS_CHANGED = -3
        const val CONFIGURE_FLAG_ENCODE = 1
        const val CRYPTO_MODE_UNENCRYPTED = 0
        const val VIDEO_SCALING_MODE_SCALE_TO_FIT = 1
        const val PARAMETER_KEY_REQUEST_SYNC_FRAME = "request-sync"
        @JvmStatic fun createDecoderByType(type: String): MediaCodec = MediaCodec()
        @JvmStatic fun createEncoderByType(type: String): MediaCodec = MediaCodec()
        @JvmStatic fun createByCodecName(name: String): MediaCodec = MediaCodec()
    }
    constructor()
    open fun configure(format: MediaFormat?, surface: Any?, crypto: Any?, flags: Int) { this.format = format; this.configured = true; this.width = format?.getInteger(MediaFormat.KEY_WIDTH) ?: 0; this.height = format?.getInteger(MediaFormat.KEY_HEIGHT) ?: 0 }
    open fun configure(format: MediaFormat?, surface: Any?, flags: Int) { configure(format, surface, null, flags) }
    open fun start() { started = true; decode() }
    open fun stop() { started = false }
    open fun flush() { outQueue.clear(); outFlags.clear(); outIndex = 0 }
    open fun release() { released = true; started = false }
    open fun reset() { configured = false; started = false; outQueue.clear(); outFlags.clear(); outIndex = 0; decodedRgba = null; decodedPcm = null }
    open fun getInputBuffer(index: Int): Any? = null
    open fun getOutputBuffer(index: Int): ByteArray? = if (index >= 0 && index < outQueue.size) outQueue[index] else null
    open fun getOutputFormat(): MediaFormat = format ?: MediaFormat()
    open fun getInputBuffer(index: Int, size: Int): Any? = null
    open fun getOutputBuffer(index: Int, size: Int): ByteArray? = getOutputBuffer(index)
    open fun getOutputFormat(index: Int): MediaFormat = getOutputFormat()

    private fun decode() {
        val f = format ?: return
        val mime = f.getString(MediaFormat.KEY_MIME) ?: ""
        val path = f.dataSourcePath() ?: return
        if (mime.startsWith("video/")) {
            // Multi-frame path: decode all frames of the clip (VP8/WebP/H.264/H.265) into the output queue.
            val frames = try { nativeDecodeVideoFrames(path) } catch (e: Throwable) { null }
            if (frames != null && frames.isNotEmpty()) {
                width = nativeDecodeVideoWidth(path); height = nativeDecodeVideoHeight(path)
                for (i in 0 until frames.size) {
                    val rgba = frames[i] ?: continue
                    decodedRgba = rgba
                    outQueue.add(rgba)
                    outFlags.add(if (i == frames.size - 1) BUFFER_FLAG_END_OF_STREAM else 0)
                }
                if (outQueue.isNotEmpty()) return
            }
            val rgba = nativeDecodeVideo(path) ?: return
            decodedRgba = rgba
            width = nativeDecodeVideoWidth(path); height = nativeDecodeVideoHeight(path)
            outQueue.add(rgba); outFlags.add(BUFFER_FLAG_END_OF_STREAM)
        } else {
            val pcm = MediaPlayer.decodeAudioSync(path) ?: return
            decodedPcm = pcm
            outQueue.add(pcm); outFlags.add(BUFFER_FLAG_END_OF_STREAM)
        }
    }
    open fun dequeueInputBuffer(timeoutUs: Long): Int = 0
    open fun queueInputBuffer(index: Int, offset: Int, size: Int, ptsUs: Long, flags: Int) { }
    open fun queueInputBuffer(index: Int, offset: Int, size: Int, ptsUs: Long, flags: Int, cryptoInfo: Any?) { }
    open fun dequeueOutputBuffer(info: Any?, timeoutUs: Long): Int {
        // Simplified: first call reports the output format change, then the decoded buffer(s).
        return if (!formatReported) { formatReported = true; INFO_OUTPUT_FORMAT_CHANGED } else if (outIndex < outQueue.size) { outIndex++; 0 } else INFO_TRY_AGAIN_LATER
    }
    private var formatReported = false
    open fun dequeueOutputBuffer(info: Any?, timeoutUs: Long, x: Int): Int = dequeueOutputBuffer(info, timeoutUs)
    open fun releaseOutputBuffer(index: Int, render: Boolean) { }
    open fun getOutputBuffer(index: Int, x: Any?): Any? = getOutputBuffer(index)
    open fun getOutputFlags(index: Int): Int = if (index >= 0 && index < outFlags.size) outFlags[index] else 0
    open fun getOutputBufferInfo(index: Int): IntArray = intArrayOf(0, 0, 0, 0)
    open fun getOutputBuffers(): Array<ByteArray?> = outQueue.map { it as ByteArray? }.toTypedArray()
    open fun getOutputFormatChanged(): Boolean = formatReported
    open fun getName(): String = "easyos.decoder"
    open fun getCodecInfo(): MediaCodecInfo = MediaCodecInfo("easyos.decoder")
    open fun setVideoScalingMode(mode: Int) { }
    open fun signalEndOfInputStream() { }
    open fun createInputSurface(): Any? = null
    open fun setParameters(params: Any?) { }
    open fun setOutputSurface(surface: Any?) { }
    open fun getInputFormat(): MediaFormat = format ?: MediaFormat()
    // ---- probe helpers (not part of the Android API) ----
    fun probeDecodedRgba(): ByteArray? = decodedRgba
    fun probeDecodedPcm(): ByteArray? = decodedPcm
    fun probeFrameCount(): Int = outQueue.size
    fun probeFrame(index: Int): ByteArray? = if (index in outQueue.indices) outQueue[index] else null
    fun probeWidth(): Int = width
    fun probeHeight(): Int = height
    fun probeReleased(): Boolean = released
}

open class MediaExtractor {
    private var payloads: Array<ByteArray> = emptyArray()
    private var pts: LongArray = LongArray(0)
    private var keys: IntArray = IntArray(0)
    private var sampleIdx: Int = -1
    private var format: MediaFormat? = null
    external fun nativeSamplePts(path: String): LongArray?
    external fun nativeSampleKeys(path: String): IntArray?
    external fun nativeSamplePayloads(path: String): Array<ByteArray?>?
    open fun setDataSource(path: String) {
        val p = try { nativeSamplePayloads(path) } catch (e: Throwable) { null }
        val t = try { nativeSamplePts(path) } catch (e: Throwable) { null }
        val k = try { nativeSampleKeys(path) } catch (e: Throwable) { null }
        val list = ArrayList<ByteArray>()
        if (p != null) for (x in p) { if (x != null) list.add(x) }
        payloads = list.toTypedArray(); pts = t ?: LongArray(0); keys = k ?: IntArray(0); sampleIdx = -1
        val f = MediaFormat(); f.setString(MediaFormat.KEY_MIME, "video/x-vnd.on2.vp8")
        if (payloads.isNotEmpty()) f.setInteger(MediaFormat.KEY_MAX_INPUT_SIZE, payloads[0].size)
        format = f
    }
    open fun setDataSource(context: android.content.Context?, uri: android.net.Uri?, headers: Map<String, String>?) { setDataSource(uri?.getPath() ?: "") }
    open fun setDataSource(fd: java.io.FileDescriptor?) { }
    open fun release() { payloads = emptyArray(); sampleIdx = -1 }
    open fun getTrackCount(): Int = 1
    open fun getTrackFormat(index: Int): MediaFormat = format ?: MediaFormat().also { it.setString(MediaFormat.KEY_MIME, "video/x-vnd.on2.vp8") }
    open fun selectTrack(index: Int) { }
    open fun unselectTrack(index: Int) { }
    open fun seekTo(timeUs: Long, mode: Int) {
        var i = -1
        for (n in pts.indices) if (pts[n] * 1000 <= timeUs) i = n
        sampleIdx = i
    }
    open fun advance(): Boolean { if (sampleIdx + 1 < payloads.size) { sampleIdx++; return true }; return false }
    open fun readSampleData(buf: ByteArray?, offset: Int): Int {
        if (sampleIdx < 0 || sampleIdx >= payloads.size || buf == null) return -1
        val payload = payloads[sampleIdx]
        val n = minOf(payload.size, buf.size - offset)
        if (n <= 0) return -1
        System.arraycopy(payload, 0, buf, offset, n)
        return n
    }
    open fun getSampleTime(): Long = if (sampleIdx in pts.indices) pts[sampleIdx] else 0L
    open fun getSampleFlags(): Int = if (sampleIdx in keys.indices && (keys[sampleIdx] and 1) != 0) 1 else 0
    open fun getSampleSize(): Int = if (sampleIdx in payloads.indices) payloads[sampleIdx].size else 0
    open fun getSampleTrackIndex(): Int = sampleIdx
    companion object { const val SEEK_TO_CLOSEST_SYNC = 2; const val SEEK_TO_PREVIOUS_SYNC = 0; const val SEEK_TO_NEXT_SYNC = 1 }
}
