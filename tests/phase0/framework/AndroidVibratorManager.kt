package android.os

open class VibratorManager {
    constructor()
    fun getDefaultVibrator(): Vibrator = Vibrator()
    fun getVibratorIds(): IntArray = intArrayOf(0)
    @JvmField var cancelled: Boolean = false
    fun cancel() { cancelled = true }
}
