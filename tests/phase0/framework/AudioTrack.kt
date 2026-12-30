package android.media

/**
 * A minimal AudioTrack: a software PCM sink that records what an app writes (no real device).
 * Apps use getMinBufferSize(), new AudioTrack(...), play(), write(short[], ...), stop(), release().
 */
open class AudioTrack private constructor(private val streamType: Int, private val sampleRate: Int, private val channelConfig: Int, private val audioFormat: Int, private val bufferSizeBytes: Int, private val mode: Int) {
    private var playState: Int = PLAYSTATE_STOPPED
    private var samples: Int = 0
    private var bytesWritten: Long = 0
    private var released: Boolean = false
    private var volume: Float = 1f
    private var markerPos: Int = 0
    private var lastHeadPos: Int = 0

    open fun play() { playState = PLAYSTATE_PLAYING }
    open fun pause() { playState = PLAYSTATE_PAUSED }
    open fun stop() { playState = PLAYSTATE_STOPPED }
    open fun flush() { }
    open fun release() { released = true; playState = PLAYSTATE_STOPPED }
    open fun getPlayState(): Int = playState
    open fun getState(): Int = if (released) STATE_UNINITIALIZED else STATE_INITIALIZED
    open fun getSampleRate(): Int = sampleRate
    open fun getChannelCount(): Int = if (channelConfig == CHANNEL_OUT_MONO) 1 else 2
    open fun getMinBufferSize(): Int = bufferSizeBytes
    open fun setVolume(v: Float): Int { volume = v; return 0 }
    open fun setStereoVolume(l: Float, r: Float): Int { volume = l; return 0 }
    open fun getPlaybackParams(): Any? = null
    open fun setPlaybackParams(p: Any?): Unit = Unit
    open fun setPositionNotificationPeriod(p: Int) { markerPos = p }
    open fun getPlaybackHeadPosition(): Int = lastHeadPos
    open fun getTimestamp(ts: Any?): Int = 0
    open fun write(buffer: ShortArray?, offsetInShorts: Int, sizeInShorts: Int): Int {
        if (buffer == null) return -1
        val n = sizeInShorts.coerceAtMost(buffer.size - offsetInShorts)
        if (n <= 0) return 0
        samples += n
        bytesWritten += n * 2L
        lastHeadPos = (samples / getChannelCount()).toInt()
        return n
    }
    open fun write(buffer: ShortArray?, offsetInShorts: Int, sizeInShorts: Int, writeMode: Int): Int = write(buffer, offsetInShorts, sizeInShorts)
    open fun write(buffer: ByteArray?, offsetInBytes: Int, sizeInBytes: Int): Int {
        if (buffer == null) return -1
        val n = sizeInBytes.coerceAtMost(buffer.size - offsetInBytes)
        if (n <= 0) return 0
        samples += n / 2
        bytesWritten += n.toLong()
        lastHeadPos = (samples / getChannelCount()).toInt()
        return n
    }
    open fun write(buffer: ByteArray?, offsetInBytes: Int, sizeInBytes: Int, writeMode: Int): Int = write(buffer, offsetInBytes, sizeInBytes)

    // ---- probe helpers (not part of the Android API; used by tests) ----
    fun probeSamplesWritten(): Int = samples
    fun probeBytesWritten(): Long = bytesWritten
    fun probeReleased(): Boolean = released
    fun probeBufferSizeBytes(): Int = bufferSizeBytes

    companion object {
        const val PLAYSTATE_STOPPED = 1
        const val PLAYSTATE_PAUSED = 2
        const val PLAYSTATE_PLAYING = 3
        const val STATE_UNINITIALIZED = 0
        const val STATE_INITIALIZED = 1
        const val STATE_NO_STATIC_DATA = 2
        const val CHANNEL_OUT_MONO = 0x4
        const val CHANNEL_OUT_STEREO = 0xC
        const val CHANNEL_OUT_LEFT = 0x8
        const val CHANNEL_OUT_RIGHT = 0x10
        const val ENCODING_PCM_16BIT = 2
        const val ENCODING_PCM_8BIT = 3
        const val ENCODING_PCM_FLOAT = 4
        const val MODE_STATIC = 0
        const val MODE_STREAM = 1
        const val AUDIO_SESSION_ID_GENERATE = 0
        const val WRITE_BLOCKING = 0
        const val WRITE_NON_BLOCKING = 1
        @JvmStatic fun getMinBufferSize(sampleRateInHz: Int, channelConfig: Int, audioFormat: Int): Int {
            val ch = if (channelConfig == CHANNEL_OUT_MONO) 1 else 2
            val bytesPerSample = when (audioFormat) { ENCODING_PCM_8BIT -> 1; ENCODING_PCM_FLOAT -> 4; else -> 2 }
            return sampleRateInHz.coerceAtLeast(1) * ch * bytesPerSample * 20 / 1000
        }
    }

    open class Builder {
        private var streamType: Int = 3
        private var sampleRate: Int = 44100
        private var channelConfig: Int = CHANNEL_OUT_STEREO
        private var format: Int = ENCODING_PCM_16BIT
        private var bufferSize: Int = 0
        private var mode: Int = MODE_STREAM
        private var sessionId: Int = 0
        constructor()
        open fun setAudioAttributes(attrs: Any?): Builder = this
        open fun setAudioFormat(fmt: Any?): Builder = this
        open fun setBufferSizeInBytes(b: Int): Builder { bufferSize = b; return this }
        open fun setTransferMode(m: Int): Builder { mode = m; return this }
        open fun setSessionId(id: Int): Builder { sessionId = id; return this }
        open fun build(): AudioTrack = AudioTrack(streamType, sampleRate, channelConfig, format, bufferSize, mode)
    }
}
