package android.os

import kotlin.jvm.JvmStatic

object SystemClock {
    external fun nativeUptimeMillis(): Long
    @JvmStatic fun uptimeMillis(): Long = nativeUptimeMillis()
}
