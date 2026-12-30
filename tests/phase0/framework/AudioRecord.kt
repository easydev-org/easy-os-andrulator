package android.media

/** Minimal AudioRecord: a software PCM source that hands back silence (silent input device). */
open class AudioRecord(private val audioSource: Int, private val sampleRate: Int, private val channelConfig: Int, private val audioFormat: Int, private val bufferSizeInBytes: Int) {
    private var state: Int = STATE_INITIALIZED
    private var recording: Boolean = false
    private var pos: Int = 0
    private var readCount: Int = 0
    open fun startRecording() { recording = true }
    open fun stop() { recording = false }
    open fun release() { recording = false; state = STATE_UNINITIALIZED }
    open fun getState(): Int = state
    open fun getRecordingState(): Int = if (recording) RECORDSTATE_RECORDING else RECORDSTATE_STOPPED
    open fun getSampleRate(): Int = sampleRate
    open fun getChannelCount(): Int = if (channelConfig == CHANNEL_IN_MONO) 1 else 2
    open fun read(audioData: ShortArray?, offsetInShorts: Int, sizeInShorts: Int): Int {
        if (audioData == null) return -1
        val n = sizeInShorts.coerceAtMost(audioData.size - offsetInShorts)
        for (i in 0 until n) audioData[offsetInShorts + i] = 0
        pos += n; readCount++
        return n
    }
    open fun read(audioData: ByteArray?, offsetInBytes: Int, sizeInBytes: Int): Int {
        if (audioData == null) return -1
        val n = sizeInBytes.coerceAtMost(audioData.size - offsetInBytes)
        for (i in 0 until n) audioData[offsetInBytes + i] = 0
        pos += n; readCount++
        return n
    }
    open fun getAudioSessionId(): Int = 1
    fun probeReadCount(): Int = readCount
    companion object {
        const val STATE_UNINITIALIZED = 0
        const val STATE_INITIALIZED = 1
        const val RECORDSTATE_STOPPED = 1
        const val RECORDSTATE_RECORDING = 3
        const val CHANNEL_IN_MONO = 0x10
        const val CHANNEL_IN_STEREO = 0xC
        const val ENCODING_PCM_16BIT = 2
        const val ENCODING_PCM_8BIT = 3
        @JvmStatic fun getMinBufferSize(sampleRateInHz: Int, channelConfig: Int, audioFormat: Int): Int = sampleRateInHz.coerceAtLeast(1) * 2 * 20 / 1000
    }
}
