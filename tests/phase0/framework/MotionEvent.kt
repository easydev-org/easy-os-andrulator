package android.view

import android.graphics.Matrix

open class MotionEvent {
    private var actionValueStore: Int = 0
    var xValue: Float = 0f
    var yValue: Float = 0f
    var rawXValue: Float = 0f
    var rawYValue: Float = 0f
    var downTimeValue: Long = 0
    var eventTimeValue: Long = 0
    var sourceValue: Int = 0
    var metaStateValue: Int = 0
    var buttonStateValue: Int = 0
    var deviceIdValue: Int = 0
    var flagsValue: Int = 0
    var edgeFlagsValue: Int = 0
    var xPrecisionValue: Float = 1f
    var yPrecisionValue: Float = 1f
    var pointerCountValue: Int = 1
    var actionIndexValue: Int = 0
    var toolTypeValue: Int = 0
    var pressureValue: Float = 1f
    var historySizeValue: Int = 0
    val pointerIds: IntArray = intArrayOf(0)
    val pointerXs: FloatArray = floatArrayOf(0f)
    val pointerYs: FloatArray = floatArrayOf(0f)

    fun getAction(): Int = actionValueStore
    fun getClassification(): Int = 0
    fun getActionMasked(): Int = actionValueStore and 0xff
    fun getActionIndex(): Int = (actionValueStore shr 8) and 0xff
    fun getX(): Float = xValue
    fun getY(): Float = yValue
    fun getX(index: Int): Float = pointerXs[index]
    fun getY(index: Int): Float = pointerYs[index]
    fun getRawX(): Float = rawXValue
    fun getRawY(): Float = rawYValue
    fun getPointerCount(): Int = pointerCountValue
    fun getPointerId(index: Int): Int = pointerIds[index]
    fun getToolType(index: Int): Int = toolTypeValue
    fun getPressure(index: Int): Float = pressureValue
    fun getDownTime(): Long = downTimeValue
    fun getEventTime(): Long = eventTimeValue
    fun getSource(): Int = sourceValue
    fun getMetaState(): Int = metaStateValue
    fun getButtonState(): Int = buttonStateValue
    fun getDeviceId(): Int = deviceIdValue
    fun getFlags(): Int = flagsValue
    fun getEdgeFlags(): Int = edgeFlagsValue
    fun getXPrecision(): Float = xPrecisionValue
    fun getYPrecision(): Float = yPrecisionValue
    fun getHistorySize(): Int = historySizeValue
    fun getPressure(): Float = pressureValue
    fun getAxisValue(axis: Int): Float = if (axis == 0) xValue else yValue
    fun getHistoricalX(index: Int, pos: Int): Float = xValue
    fun getHistoricalY(index: Int, pos: Int): Float = yValue
    fun getHistoricalEventTime(pos: Int): Long = eventTimeValue
    fun isFromSource(source: Int): Boolean = (sourceValue and source) == source
    fun setAction(a: Int) { actionValueStore = a }
    fun setSource(s: Int) { sourceValue = s }
    fun offsetLocation(dx: Float, dy: Float) { xValue += dx; yValue += dy }
    fun recycle() { }
    fun getPointerProperties(index: Int, out: PointerProperties) {
        out.id = pointerIds[index]
        out.toolType = toolTypeValue
    }
    fun getPointerCoords(index: Int, out: PointerCoords) {
        out.x = pointerXs[index]
        out.y = pointerYs[index]
        out.pressure = pressureValue
    }

    class PointerProperties {
        var id: Int = 0
        var toolType: Int = 0
        fun set(other: PointerProperties) { id = other.id; toolType = other.toolType }
    }
    class PointerCoords {
        var x: Float = 0f
        var y: Float = 0f
        var pressure: Float = 1f
        var size: Float = 1f
        var toolMajor: Float = 0f
        var toolMinor: Float = 0f
        var touchMajor: Float = 0f
        var touchMinor: Float = 0f
        var orientation: Float = 0f
        fun set(other: PointerCoords) {
            x = other.x; y = other.y; pressure = other.pressure; size = other.size
            toolMajor = other.toolMajor; toolMinor = other.toolMinor
            touchMajor = other.touchMajor; touchMinor = other.touchMinor; orientation = other.orientation
        }
    }

    companion object {
        const val ACTION_DOWN = 0
        const val ACTION_UP = 1
        const val ACTION_MOVE = 2
        const val ACTION_CANCEL = 3
        const val ACTION_OUTSIDE = 4
        const val ACTION_POINTER_DOWN = 5
        const val ACTION_POINTER_UP = 6
        const val ACTION_HOVER_MOVE = 7
        const val ACTION_SCROLL = 8
        const val ACTION_HOVER_ENTER = 9
        const val ACTION_HOVER_EXIT = 10
        const val ACTION_BUTTON_PRESS = 11
        const val ACTION_BUTTON_RELEASE = 12

        const val TOOL_TYPE_UNKNOWN = 0
        const val TOOL_TYPE_FINGER = 1
        const val TOOL_TYPE_STYLUS = 2
        const val TOOL_TYPE_MOUSE = 3
        const val TOOL_TYPE_ERASER = 4

        const val AXIS_X = 0
        const val AXIS_Y = 1

        @JvmStatic fun obtain(downTime: Long, eventTime: Long, action: Int, x: Float, y: Float, metaState: Int): MotionEvent {
            val e = MotionEvent()
            e.downTimeValue = downTime; e.eventTimeValue = eventTime; e.actionValueStore = action
            e.xValue = x; e.yValue = y; e.rawXValue = x; e.rawYValue = y
            e.metaStateValue = metaState
            e.pointerXs[0] = x; e.pointerYs[0] = y
            return e
        }
        @JvmStatic fun obtain(e: MotionEvent): MotionEvent {
            val n = MotionEvent()
            n.actionValueStore = e.actionValueStore; n.xValue = e.xValue; n.yValue = e.yValue
            n.rawXValue = e.rawXValue; n.rawYValue = e.rawYValue
            n.downTimeValue = e.downTimeValue; n.eventTimeValue = e.eventTimeValue
            n.sourceValue = e.sourceValue; n.metaStateValue = e.metaStateValue
            n.pointerXs[0] = e.pointerXs[0]; n.pointerYs[0] = e.pointerYs[0]
            return n
        }
        @JvmStatic fun obtainNoHistory(e: MotionEvent): MotionEvent = obtain(e)
        @JvmStatic fun obtain(m: Any?): MotionEvent = MotionEvent()
    }
}

open class KeyEvent {
    var actionValue: Int = 0
    var keyCodeValue: Int = 0
    var repeatCountValue: Int = 0
    var metaStateValue: Int = 0
    var unicodeCharValue: Int = 0
    var sourceValue: Int = 0
    var canceled: Boolean = false

    constructor(action: Int, code: Int) { actionValue = action; keyCodeValue = code }
    constructor(downTime: Long, eventTime: Long, action: Int, code: Int, repeat: Int) {
        actionValue = action; keyCodeValue = code; repeatCountValue = repeat
    }
    fun getAction(): Int = actionValue
    fun getKeyCode(): Int = keyCodeValue
    fun getRepeatCount(): Int = repeatCountValue
    fun getMetaState(): Int = metaStateValue
    fun getUnicodeChar(): Int = unicodeCharValue
    fun getSource(): Int = sourceValue
    fun getDevice(): InputDevice? = null
    fun getFlags(): Int = 0
    fun isFromSource(s: Int): Boolean = (sourceValue and s) == s
    fun isCanceled(): Boolean = canceled
    fun isAltPressed(): Boolean = (metaStateValue and META_ALT_ON) != 0
    fun isCtrlPressed(): Boolean = (metaStateValue and META_CTRL_ON) != 0
    fun isMetaPressed(): Boolean = (metaStateValue and META_META_ON) != 0
    fun isShiftPressed(): Boolean = (metaStateValue and META_SHIFT_ON) != 0
    override fun hashCode(): Int = keyCodeValue * 31 + actionValue
    override fun toString(): String = "KeyEvent { action=" + actionValue + ", keyCode=" + keyCodeValue + " }"

    class DispatcherState {
        private var tracking: Boolean = false
        fun startTracking(event: KeyEvent?) { tracking = true }
        fun isTracking(event: KeyEvent): Boolean = tracking
    }
    companion object {
        const val ACTION_DOWN = 0
        const val ACTION_UP = 1
        const val ACTION_MULTIPLE = 2
        const val KEYCODE_BACK = 4
        const val KEYCODE_HOME = 3
        const val KEYCODE_DPAD_UP = 19
        const val KEYCODE_DPAD_DOWN = 20
        const val KEYCODE_DPAD_LEFT = 21
        const val KEYCODE_DPAD_RIGHT = 22
        const val KEYCODE_DPAD_CENTER = 23
        const val KEYCODE_ENTER = 66
        const val KEYCODE_DEL = 67
        const val KEYCODE_TAB = 61
        const val KEYCODE_SPACE = 62
        const val KEYCODE_ESCAPE = 111
        const val META_SHIFT_ON = 1
        const val META_ALT_ON = 2
        const val META_SYM_ON = 4
        const val META_CTRL_ON = 4096
        const val META_META_ON = 65536
        @JvmStatic fun normalizeMetaState(metaState: Int): Int = metaState and (META_SHIFT_ON or META_ALT_ON or META_SYM_ON or META_CTRL_ON or META_META_ON)
    }
}

open class InputDevice {
    open fun supportsSource(s: Int): Boolean = false
    open fun isVirtual(): Boolean = false
    companion object {
        const val SOURCE_TOUCHSCREEN = 4098
        const val SOURCE_MOUSE = 8194
        const val SOURCE_KEYBOARD = 257
    }
}

class FocusFinder {
    fun findNextFocus(root: ViewGroup?, focused: View?, direction: Int): View? = null
    fun findNextFocusFromRect(root: ViewGroup?, focusedRect: android.graphics.Rect?, direction: Int): View? = null
    companion object {
        @JvmStatic fun getInstance(): FocusFinder = FocusFinder()
    }
}

class ViewConfiguration {
    fun getScaledTouchSlop(): Int = 8
    fun getScaledWindowTouchSlop(): Int = 8
    fun getScaledPagingTouchSlop(): Int = 16
    fun getScaledDoubleTapSlop(): Int = 100
    fun getScaledMinimumFlingVelocity(): Int = 50
    fun getScaledMaximumFlingVelocity(): Int = 8000
    fun hasPermanentMenuKey(): Boolean = false
    fun getScaledHorizontalScrollFactor(): Float = 8f
    fun getScaledVerticalScrollFactor(): Float = 8f
    fun getScrollFriction(): Float = 0.015f
    fun getScaledHoverSlop(): Int = 8
    fun getScaledHandwritingSlop(): Int = 8
    fun shouldShowMenuShortcutsWhenKeyboardPresent(): Boolean = false
    companion object {
        @JvmStatic fun get(context: android.content.Context?): ViewConfiguration = ViewConfiguration()
        @JvmStatic fun getDoubleTapTimeout(): Int = 300
        @JvmStatic fun getKeyRepeatDelay(): Int = 50
        @JvmStatic fun getKeyRepeatTimeout(): Int = 500
        @JvmStatic fun getPressedStateDuration(): Int = 64
        @JvmStatic fun getLongPressTimeout(): Int = 400
        @JvmStatic fun getTapTimeout(): Int = 100
    }
}

class DisplayListCanvas(canvas: Any? = null) {
    fun drawRenderNode(node: android.graphics.RenderNode) { }
    fun drawRenderNode(node: android.view.RenderNode?) { }
    fun end(canvas: Any?) { }
}

open class HardwareCanvas {
    fun drawRenderNode(node: android.graphics.RenderNode) { }
}

class KeyCharacterMap {
    fun getKeyboardType(): Int = 1
    companion object {
        @JvmStatic fun getDeadChar(accent: Int, base: Int): Int = 0
        @JvmStatic fun load(deviceId: Int): KeyCharacterMap = KeyCharacterMap()
        @JvmStatic fun getInstance(): KeyCharacterMap = KeyCharacterMap()
    }
}

class DragEvent {
    fun getAction(): Int = 0
    fun getX(): Float = 0f
    fun getY(): Float = 0f
    fun getClipData(): Any? = null
    fun getClipDescription(): Any? = null
}

class PointerIcon {
    companion object {
        @JvmStatic fun getSystemIcon(context: android.content.Context?, type: Int): PointerIcon = PointerIcon()
        @JvmField val TYPE_NULL = 0
        @JvmField val TYPE_ARROW = 1000
        @JvmField val TYPE_TEXT = 1008
        @JvmField val TYPE_HAND = 1002
        @JvmField val TYPE_DEFAULT = 1000
        @JvmField val TYPE_CONTEXT_MENU = 1001
        @JvmField val TYPE_HELP = 1003
        @JvmField val TYPE_WAIT = 1004
        @JvmField val TYPE_CELL = 1006
        @JvmField val TYPE_CROSSHAIR = 1007
        @JvmField val TYPE_VERTICAL_TEXT = 1009
        @JvmField val TYPE_ALIAS = 1010
        @JvmField val TYPE_COPY = 1011
        @JvmField val TYPE_NO_DROP = 1012
        @JvmField val TYPE_ALL_SCROLL = 1013
        @JvmField val TYPE_HORIZONTAL_DOUBLE_ARROW = 1014
        @JvmField val TYPE_VERTICAL_DOUBLE_ARROW = 1015
        @JvmField val TYPE_TOP_RIGHT_DIAGONAL_DOUBLE_ARROW = 1016
        @JvmField val TYPE_TOP_LEFT_DIAGONAL_DOUBLE_ARROW = 1017
        @JvmField val TYPE_ZOOM_IN = 1018
        @JvmField val TYPE_ZOOM_OUT = 1019
        @JvmField val TYPE_GRAB = 1020
        @JvmField val TYPE_GRABBING = 1021
        @JvmField val TYPE_HANDWRITING = 1022
    }
    override fun hashCode(): Int = 1
}

class ActionMode {
    interface Callback {
        fun onCreateActionMode(mode: ActionMode?, menu: Menu?): Boolean = false
        fun onPrepareActionMode(mode: ActionMode?, menu: Menu?): Boolean = false
        fun onActionItemClicked(mode: ActionMode?, item: MenuItem?): Boolean = false
        fun onDestroyActionMode(mode: ActionMode?) { }
    }
    abstract class Callback2 : Callback {
        open fun onGetContentRect(mode: ActionMode?, view: android.view.View?, outRect: android.graphics.Rect?) { }
    }
    fun finish() { }
    fun invalidate() { }
    fun invalidateContentRect() { }
}
interface Menu { fun findItem(id: Int): MenuItem?; fun removeItem(id: Int); fun add(title: CharSequence?): MenuItem }
interface MenuItem { fun setShowAsAction(action: Int); fun getItemId(): Int }
open class ContextThemeWrapper : android.content.ContextWrapper {
    open fun applyOverrideConfiguration(overrideConfiguration: android.content.res.Configuration?) { }
    private var mTheme: android.content.res.Resources.Theme? = null
    private var mThemeResource: Int = 0
    private var mManifestThemeResource: Int = 0
    private var mOwnTheme: Boolean = false
    constructor() : super(null)
    constructor(context: android.content.Context?) : super(context)
    constructor(context: android.content.Context?, themeResId: Int) : super(context) {
        if (themeResId != 0) { mThemeResource = themeResId; mOwnTheme = true }
    }
    private fun initializeTheme() {
        val first = mTheme == null
        if (first) {
            val t = resources.newTheme()
            val base = getBaseContext()
            val bt = if (base != null && base !== this) try { base.getTheme() } catch (e: Throwable) { null } else null
            if (mThemeResource != 0) {
                t.applyStyle(mThemeResource)
                if (bt != null) t.applyThemeIfMissing(bt)
                if (mManifestThemeResource != 0 && mManifestThemeResource != mThemeResource) {
                    t.applyStyleIfMissing(mManifestThemeResource)
                }
            } else if (bt != null) {
                t.setTo(bt)
            }
            mTheme = t
        }
        if (mThemeResource != 0) onApplyThemeResource(mTheme!!, mThemeResource, first)
    }
    protected open fun onApplyThemeResource(theme: android.content.res.Resources.Theme, resid: Int, first: Boolean) {
        if (resid != 0) theme.applyStyle(resid, true)
    }
    override fun getTheme(): android.content.res.Resources.Theme {
        var t = mTheme
        if (t == null) {
            if (!mOwnTheme && mThemeResource == 0) {
                return super.getTheme()
            }
            initializeTheme()
            t = mTheme
        }
        return t!!
    }
    override fun setTheme(resid: Int) {
        if (mThemeResource != resid || !mOwnTheme) {
            mOwnTheme = true
            mThemeResource = resid
            if (mTheme == null) {
                initializeTheme()
            } else {
                val nt = resources.newTheme()
                nt.applyStyle(mThemeResource)
                val base = getBaseContext()
                if (base != null && base !== this) {
                    val bt = try { base.getTheme() } catch (e: Throwable) { null }
                    if (bt != null) nt.applyThemeIfMissing(bt)
                }
                if (mManifestThemeResource != 0 && mManifestThemeResource != mThemeResource) {
                    nt.applyStyleIfMissing(mManifestThemeResource)
                }
                mTheme = nt
            }
        }
    }
    override fun setThemeFromManifest(id: Int) {
        if (id != 0) { mThemeResource = id; mManifestThemeResource = id; mOwnTheme = true; mTheme = null }
    }
    override fun setThemeFromManifest() {
        val id = try { resources.nativeGetThemeResId() } catch (e: Throwable) { 0 }
        if (id != 0) { mThemeResource = id; mManifestThemeResource = id; mOwnTheme = true; mTheme = null }
    }
}
class Surface {
    // Bind the Surface's software canvas to the host framebuffer handle so
    // apps that draw from a SurfaceView render thread (Canvas lockCanvas /
    // unlockCanvasAndPost) show up on screen.
    fun lockCanvas(frame: android.graphics.Rect?): android.graphics.Canvas {
        val c = android.graphics.Canvas()
        c.handle = 1L
        c.canvasWidth = android.util.DisplayInfo.width()
        c.canvasHeight = android.util.DisplayInfo.height()
        return c
    }
    fun lockHardwareCanvas(): android.graphics.Canvas = lockCanvas(null)
    fun unlockCanvasAndPost(canvas: android.graphics.Canvas?) { }
    fun isValid(): Boolean = true
}
interface SurfaceHolder {
    fun getSurface(): Surface
    fun addCallback(cb: Any?)
    fun removeCallback(cb: Any?) { }
    fun setFixedSize(w: Int, h: Int)
    fun setSizeFromLayout()
    fun setFormat(f: Int)
    fun getSurfaceFrame(): android.graphics.Rect
    fun lockCanvas(frame: android.graphics.Rect?): android.graphics.Canvas? = null
    fun lockCanvas(x: Int, y: Int, w: Int, h: Int): android.graphics.Canvas? = null
    fun unlockCanvasAndPost(canvas: android.graphics.Canvas?) { }
    fun lockHardwareCanvas(): android.graphics.Canvas? = null
    fun isCreating(): Boolean = false
    /** SurfaceHolder.Callback lives inside the interface in Android. */
    interface Callback {
        fun surfaceCreated(holder: SurfaceHolder?) { }
        fun surfaceChanged(holder: SurfaceHolder?, format: Int, width: Int, height: Int) { }
        fun surfaceDestroyed(holder: SurfaceHolder?) { }
    }
}
class Display {
    fun getRefreshRate(): Float = 60f
    fun getRotation(): Int = 0
    fun getMode(): Mode = Mode(android.util.DisplayInfo.width(), android.util.DisplayInfo.height(), 60f)
    fun getWidth(): Int = android.util.DisplayInfo.width()
    fun getHeight(): Int = android.util.DisplayInfo.height()
    fun getRealSize(size: android.graphics.Point) { size.x = android.util.DisplayInfo.width(); size.y = android.util.DisplayInfo.height() }
    fun getSize(size: android.graphics.Point) { size.x = android.util.DisplayInfo.width(); size.y = android.util.DisplayInfo.height() }
    fun getRealMetrics2(outMetrics: android.util.DisplayMetrics) { fill(outMetrics) }
    fun getDisplayId(): Int = 0
    fun getSupportedModes(): Array<Mode> = arrayOf(getMode())
    fun getState(): Int = 2
    fun isValid(): Boolean = true
    fun getRealMetrics(outMetrics: android.util.DisplayMetrics) { fill(outMetrics) }
    fun getMetrics(outMetrics: android.util.DisplayMetrics) { fill(outMetrics) }
    private fun fill(m: android.util.DisplayMetrics) {
        m.densityDpi = android.util.DisplayInfo.densityDpi()
        m.density = m.densityDpi / 160.0f
        m.scaledDensity = m.density
        m.widthPixels = android.util.DisplayInfo.width()
        m.heightPixels = android.util.DisplayInfo.height()
    }
    class Mode(val physicalWidth: Int, val physicalHeight: Int, private val rate: Float) {
        fun getRefreshRate(): Float = rate
    }
}
