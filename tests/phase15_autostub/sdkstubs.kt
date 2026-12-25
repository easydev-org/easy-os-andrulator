// Compile-time-only declaration of an AOSP class our runtime framework does
// not implement (android.view.WindowMetrics, API 30). P15.kt is compiled
// against this; the DEX then exercises the VM's auto-stub fallback for
// unknown classes/methods/static fields.
package android.view

open class WindowMetricsEx {
    open fun getBounds(): android.graphics.Rect = android.graphics.Rect()
    open fun getDensity(): Int = 0
    companion object {
        @JvmField val MAX_BOUNDS: Int = 1
    }
}
