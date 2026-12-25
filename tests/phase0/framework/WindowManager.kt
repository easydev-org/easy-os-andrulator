package android.view

import android.content.Context

/** System WindowManager: tracks the focused window and the attached view tree. */
class WindowManager(private val context: Context?) {
    constructor() : this(null)
    class LayoutParams(var width: Int = 0, var height: Int = 0, var x: Int = 0, var y: Int = 0) {
        var flags: Int = 0
        var type: Int = 0
        var format: Int = 0
        var gravity: Int = 0
        var token: Any? = null
        var softInputMode: Int = 0
        fun setTitle(t: CharSequence?) { }
        companion object {
            @JvmField val MATCH_PARENT = -1
            @JvmField val WRAP_CONTENT = -2
            @JvmField val FLAG_FULLSCREEN = 1024
            @JvmField val FLAG_NOT_FOCUSABLE = 8
            @JvmField val FLAG_NOT_TOUCHABLE = 16
            @JvmField val FLAG_LAYOUT_NO_LIMITS = 512
        }
    }
    class BadTokenException(msg: String?) : RuntimeException(msg)
    private var focused: View? = null
    private var focusedRoot: ViewRootImpl? = null
    private val added: ArrayList<View> = ArrayList()
    private var displayWidth: Int = android.util.DisplayInfo.width()
    private var displayHeight: Int = android.util.DisplayInfo.height()

    fun getDisplayWidth(): Int = displayWidth
    fun getDisplayHeight(): Int = displayHeight
    fun getCurrentWindowMetrics(): WindowMetrics = WindowMetrics(android.graphics.Rect(0, 0, displayWidth, displayHeight), android.util.DisplayInfo.densityDpi())
    fun getMaximumWindowMetrics(): WindowMetrics = getCurrentWindowMetrics()
    fun getCurrentFocus(): View? = focused
    fun getFocusedWindow(): Any? = focusedRoot
    fun addView(view: View, params: LayoutParams?) {
        if (!added.contains(view)) added.add(view)
        focused = view
        view.onAttachedToWindow()
    }
    fun addView(view: View, params: Any?) { addView(view, params as? LayoutParams) }
    fun addView(view: View) { addView(view, null as LayoutParams?) }
    fun updateViewLayout(view: View, params: LayoutParams?) { }
    fun removeView(view: View) { added.remove(view); if (focused === view) focused = null }
    fun removeViewImmediate(view: View) { removeView(view) }
    fun setFocusedRoot(root: ViewRootImpl?) { focusedRoot = root }
    fun getAttachedViews(): ArrayList<View> = added
}

open class WindowMetrics(private val boundsValue: android.graphics.Rect, private val densityDpiValue: Int) {
    constructor() : this(android.graphics.Rect(0, 0, android.util.DisplayInfo.width(), android.util.DisplayInfo.height()), android.util.DisplayInfo.densityDpi())
    open fun getBounds(): android.graphics.Rect = boundsValue
    open fun getDensity(): Int = densityDpiValue
    open fun getWindowInsets(): Any? = null
}
