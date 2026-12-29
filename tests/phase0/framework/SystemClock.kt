package android.os

import kotlin.jvm.JvmStatic

object SystemClock {
    external fun nativeUptimeMillis(): Long
    external fun nativeElapsedRealtimeNanos(): Long
    @JvmStatic fun uptimeMillis(): Long = nativeUptimeMillis()
    @JvmStatic fun elapsedRealtime(): Long = nativeUptimeMillis()
    @JvmStatic fun elapsedRealtimeNanos(): Long = nativeElapsedRealtimeNanos()
    @JvmStatic fun currentThreadTimeMillis(): Long = nativeUptimeMillis()
    @JvmStatic fun currentGnssTimeClock(): Long = nativeUptimeMillis()
    @JvmStatic fun setCurrentTimeMillis(millis: Long): Boolean = true
    @JvmField var sleptMs: Long = 0L
    @JvmStatic fun sleep(ms: Long) { if (ms > 0) sleptMs += ms }
}
