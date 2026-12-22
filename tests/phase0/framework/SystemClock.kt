package android.os

object SystemClock {
    external fun nativeUptimeMillis(): Long
    fun uptimeMillis(): Long = nativeUptimeMillis()
}
