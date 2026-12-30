package app.mediatest

import android.app.Activity
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaCodec
import android.media.MediaFormat
import android.media.MediaPlayer
import android.os.Bundle
import android.util.Log

/** A10 media probe: AudioTrack software PCM sink (write/play/stop/head position), AudioRecord
 *  silent PCM source, and MediaPlayer state machine. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // ---- AudioTrack: 44.1kHz stereo 16-bit, stream mode ----
        val minBuf = AudioTrack.getMinBufferSize(44100, AudioTrack.CHANNEL_OUT_STEREO, AudioTrack.ENCODING_PCM_16BIT)
        val track = AudioTrack.Builder()
            .setAudioAttributes(null)
            .setTransferMode(AudioTrack.MODE_STREAM)
            .setBufferSizeInBytes(minBuf * 2)
            .build()
        track.play()
        val playing = track.getPlayState() == AudioTrack.PLAYSTATE_PLAYING
        val pcm = ShortArray(4410) { i -> (kotlin.math.sin(i * 0.1) * 8000).toInt().toShort() }
        val w1 = track.write(pcm, 0, pcm.size)
        val w2 = track.write(pcm, 0, pcm.size)
        val head = track.getPlaybackHeadPosition()
        val state = track.getState()
        track.pause()
        val paused = track.getPlayState() == AudioTrack.PLAYSTATE_PAUSED
        track.stop()
        val stopped = track.getPlayState() == AudioTrack.PLAYSTATE_STOPPED
        track.release()
        val trackOk = (minBuf > 0 && playing && w1 == 4410 && w2 == 4410 && head == 4410 && state == AudioTrack.STATE_INITIALIZED &&
                       paused && stopped && track.probeSamplesWritten() == 8820 && track.probeReleased())
        Log.i("a10", "AudioTrack minBuf=" + minBuf + " w1=" + w1 + " w2=" + w2 + " head=" + head + " state=" + state + " ok=" + trackOk)

        // ---- AudioRecord: silent source ----
        val rec = AudioRecord(1, 8000, AudioRecord.CHANNEL_IN_MONO, AudioRecord.ENCODING_PCM_16BIT, 320) as AudioRecord
        rec.startRecording()
        val recording = rec.getRecordingState() == AudioRecord.RECORDSTATE_RECORDING
        val buf = ShortArray(160)
        val r1 = rec.read(buf, 0, buf.size)
        val r2 = rec.read(buf, 0, buf.size)
        val silent = buf.all { it == 0.toShort() }
        rec.stop(); rec.release()
        val recOk = (recording && r1 == 160 && r2 == 160 && silent && rec.probeReadCount() == 2)
        Log.i("a10", "AudioRecord r1=" + r1 + " r2=" + r2 + " silent=" + silent + " ok=" + recOk)

        // ---- MediaPlayer state machine (already covered by framework probe; quick re-check) ----
        val mp = MediaPlayer()
        var prepared = false
        mp.setOnPreparedListener(object : MediaPlayer.OnPreparedListener { override fun onPrepared(m: MediaPlayer?) { prepared = true } })
        mp.setDataSource("file:///tmp/a10.mp3")
        mp.prepare(); mp.start(); mp.seekTo(500)
        val mpOk = prepared && mp.isPlaying() && mp.getCurrentPosition() == 500
        mp.stop(); mp.release()
        Log.i("a10", "MediaPlayer ok=" + mpOk)

        // ---- A10 real decode: write a 8000Hz mono 16-bit WAV (40 samples) and decode via MediaPlayer ----
        val samples = ShortArray(40) { i -> ((i * 1000) - 20000).toShort() }
        val wav = makeWav(samples, 8000, 1)
        val file = java.io.File(getFilesDirPath(), "probe.wav")
        file.parentFile?.mkdirs()
        val fos = java.io.FileOutputStream(file)
        fos.write(wav); fos.close()
        val mp2 = MediaPlayer()
        var prepared2 = false
        mp2.setOnPreparedListener(object : MediaPlayer.OnPreparedListener { override fun onPrepared(m: MediaPlayer?) { prepared2 = true } })
        mp2.setDataSource("file://" + file.getAbsolutePath())
        mp2.prepare()
        val pcmDec = mp2.probeDecodedPcm()
        var decodeOk = false
        var mismatches = 0
        if (pcmDec != null && pcmDec.size == samples.size * 2) {
            for (i in samples.indices) {
                val lo = pcmDec[i * 2].toInt() and 0xFF
                val hi = pcmDec[i * 2 + 1].toInt()
                val v = ((hi shl 8) or lo).toShort()
                if (v != samples[i]) mismatches++
            }
            decodeOk = mismatches == 0 && mp2.probeDecodedSampleRate() == 8000 && mp2.probeDecodedChannels() == 1 && mp2.probeDurationMs() > 0
        }
        Log.i("a10", "Decode prepared=" + prepared2 + " pcmSize=" + (pcmDec?.size ?: -1) + " rate=" + mp2.probeDecodedSampleRate() + " ch=" + mp2.probeDecodedChannels() + " durMs=" + mp2.probeDurationMs() + " mismatches=" + mismatches + " ok=" + decodeOk)
        mp2.stop(); mp2.release()

        // ---- A10 MediaCodec Java API on the libvpx VP8 backend (multi-frame stream) ----
        var codecOk = false
        var codecSummary = "skipped"
        val ivf = java.io.File(getFilesDirPath(), "probe.ivf")
        if (ivf.exists()) {
            val fmt = MediaFormat.createVideoFormat("video/x-vnd.on2.vp8", 32, 32)
            fmt.setDataSourcePath(ivf.getAbsolutePath())
            val codec = MediaCodec.createDecoderByType("video/x-vnd.on2.vp8")
            codec.configure(fmt, null, null, 0)
            codec.start()
            val info = Any()
            val r1 = codec.dequeueOutputBuffer(info, 0)   // INFO_OUTPUT_FORMAT_CHANGED
            val r2 = codec.dequeueOutputBuffer(info, 0)   // frame 0
            val r3 = codec.dequeueOutputBuffer(info, 0)   // frame 1
            val r4 = codec.dequeueOutputBuffer(info, 0)   // frame 2 (EOS)
            val means = ArrayList<String>()
            var framesOk = codec.probeFrameCount() == 3 && r1 == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED && r2 == 0 && r3 == 0 && r4 == 0
            val expR = intArrayOf(199, 18, 255); val expG = intArrayOf(30, 242, 161); val expB = intArrayOf(39, 18, 132)
            for (fi in 0 until codec.probeFrameCount()) {
                val rgba = codec.getOutputBuffer(fi)
                var mr = 0; var mg = 0; var mb = 0; var n = 0
                if (rgba != null && rgba.size == 32 * 32 * 4) {
                    for (i in 0 until rgba.size / 4) { mr += rgba[i * 4].toInt() and 0xFF; mg += rgba[i * 4 + 1].toInt() and 0xFF; mb += rgba[i * 4 + 2].toInt() and 0xFF; n++ }
                }
                val mR = if (n > 0) mr / n else -1; val mG = if (n > 0) mg / n else -1; val mB = if (n > 0) mb / n else -1
                means.add(mR.toString() + "," + mG + "," + mB)
                if (!(mR in expR[fi] - 3..expR[fi] + 3 && mG in expG[fi] - 3..expG[fi] + 3 && mB in expB[fi] - 3..expB[fi] + 3)) framesOk = false
                val flag = codec.getOutputFlags(fi)
                if (fi == codec.probeFrameCount() - 1) { if (flag != MediaCodec.BUFFER_FLAG_END_OF_STREAM) framesOk = false } else if (flag != 0) framesOk = false
            }
            codecOk = framesOk && codec.probeWidth() == 32 && codec.probeHeight() == 32
            codecSummary = "r1=" + r1 + " r2=" + r2 + " r3=" + r3 + " r4=" + r4 + " w=" + codec.probeWidth() + " h=" + codec.probeHeight() + " frames=" + codec.probeFrameCount() + " means=" + means + " ok=" + codecOk
            codec.release()
        }
        Log.i("a10", "MediaCodec " + codecSummary)

        // ---- A10 MediaExtractor on the real IVF container (nativeSamples -> samples) ----
        var extOk = false
        var extSummary = "skipped"
        if (ivf.exists()) {
            val ex = android.media.MediaExtractor()
            ex.setDataSource(ivf.getAbsolutePath())
            val count = ex.getTrackCount()
            val fmt = ex.getTrackFormat(0)
            val mime = fmt.getString(MediaFormat.KEY_MIME) ?: ""
            val buf = ByteArray(4096)
            var samples = 0; var total = 0; var keys = 0; var lastPts = -1L
            var firstKey = false
            while (ex.advance()) {
                val n = ex.readSampleData(buf, 0)
                if (n > 0) { samples++; total += n; if (ex.getSampleFlags() and 1 != 0) keys++; lastPts = ex.getSampleTime() }
                if (samples == 1) firstKey = (ex.getSampleFlags() and 1) != 0
            }
            extOk = count == 1 && mime.startsWith("video/") && samples == 3 && keys >= 1 && firstKey && lastPts == 2L && total == 142
            extSummary = "count=" + count + " mime=" + mime + " samples=" + samples + " keys=" + keys + " total=" + total + " lastPts=" + lastPts + " ok=" + extOk
            ex.release()
        }
        Log.i("a10", "MediaExtractor " + extSummary)

        val all = trackOk && recOk && mpOk && decodeOk && codecOk && extOk
        if (all) Log.i("a10", "A10_MEDIA_BACKEND_PASS") else Log.i("a10", "A10_MEDIA_BACKEND_FAIL")
    }

    /** 16-bit PCM mono/stereo RIFF WAV. */
    private fun makeWav(samples: ShortArray, rate: Int, channels: Int): ByteArray {
        val dataSize = samples.size * 2
        val o = java.io.ByteArrayOutputStream()
        fun le32(v: Int) { o.write(v and 0xFF); o.write((v ushr 8) and 0xFF); o.write((v ushr 16) and 0xFF); o.write((v ushr 24) and 0xFF) }
        fun le16(v: Int) { o.write(v and 0xFF); o.write((v ushr 8) and 0xFF) }
        o.write("RIFF".toByteArray()); le32(36 + dataSize); o.write("WAVE".toByteArray())
        o.write("fmt ".toByteArray()); le32(16); le16(1); le16(channels); le32(rate)
        le32(rate * channels * 2); le16(channels * 2); le16(16)
        o.write("data".toByteArray()); le32(dataSize)
        for (s in samples) le16(s.toInt())
        return o.toByteArray()
    }
}
