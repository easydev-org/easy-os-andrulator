package android.view

import andru.stub.Stub

open class ActionProvider {
    constructor()
}

open class ContentInfo {
    private var clipValue: android.content.ClipData? = null
    private var extrasValue: android.os.Bundle = android.os.Bundle()
    private var flagsValue: Int = 0
    private var linkUriValue: android.net.Uri? = null
    private var sourceValue: Int = 0
    constructor() { }
    internal constructor(clip: android.content.ClipData?, source: Int, flags: Int) { clipValue = clip; sourceValue = source; flagsValue = flags }
    open fun getClip(): android.content.ClipData? = clipValue
    open fun getExtras(): android.os.Bundle = extrasValue
    open fun getFlags(): Int = flagsValue
    open fun getLinkUri(): android.net.Uri? = linkUriValue
    open fun getSource(): Int = sourceValue
    open class Builder {
        private val info: ContentInfo
        constructor(clip: android.content.ClipData?, source: Int) { info = ContentInfo(clip, source, 0) }
        constructor(other: android.view.ContentInfo) { info = other }
        open fun setClip(clip: android.content.ClipData?): android.view.ContentInfo.Builder { info.clipValue = clip; return this }
        open fun setExtras(extras: android.os.Bundle?): android.view.ContentInfo.Builder { if (extras != null) info.extrasValue = extras; return this }
        open fun setFlags(flags: Int): android.view.ContentInfo.Builder { info.flagsValue = flags; return this }
        open fun setLinkUri(uri: android.net.Uri?): android.view.ContentInfo.Builder { info.linkUriValue = uri; return this }
        open fun setSource(source: Int): android.view.ContentInfo.Builder { info.sourceValue = source; return this }
        open fun build(): android.view.ContentInfo = info
    }
}

open class DisplayCutout {
    private var safeLeft: Int = 0
    private var safeTop: Int = 0
    private var safeRight: Int = 0
    private var safeBottom: Int = 0
    private var waterfall: android.graphics.Insets = android.graphics.Insets.NONE
    private var boundingRects: MutableList<android.graphics.Rect> = ArrayList()
    constructor()
    constructor(safeInsets: android.graphics.Insets?, boundLeft: android.graphics.Rect?, boundTop: android.graphics.Rect?, boundRight: android.graphics.Rect?, boundBottom: android.graphics.Rect?) {
        if (safeInsets != null) { safeLeft = safeInsets.left; safeTop = safeInsets.top; safeRight = safeInsets.right; safeBottom = safeInsets.bottom }
        for (r in listOf(boundLeft, boundTop, boundRight, boundBottom)) if (r != null && !r.isEmpty()) boundingRects.add(android.graphics.Rect(r))
    }
    constructor(safeInsets: android.graphics.Insets?, boundLeft: android.graphics.Rect?, boundTop: android.graphics.Rect?, boundRight: android.graphics.Rect?, boundBottom: android.graphics.Rect?, waterfallInsets: android.graphics.Insets?) : this(safeInsets, boundLeft, boundTop, boundRight, boundBottom) {
        if (waterfallInsets != null) waterfall = waterfallInsets
    }
    constructor(safeInsets: android.graphics.Rect?, boundingRects: MutableList<Any?>?) {
        if (safeInsets != null) { safeLeft = safeInsets.left; safeTop = safeInsets.top; safeRight = safeInsets.right; safeBottom = safeInsets.bottom }
        if (boundingRects != null) for (r in boundingRects) if (r is android.graphics.Rect) this.boundingRects.add(android.graphics.Rect(r))
    }
    open fun getBoundingRects(): MutableList<android.graphics.Rect> = boundingRects
    open fun getSafeInsetBottom(): Int = safeBottom
    open fun getSafeInsetLeft(): Int = safeLeft
    open fun getSafeInsetRight(): Int = safeRight
    open fun getSafeInsetTop(): Int = safeTop
    open fun getWaterfallInsets(): android.graphics.Insets = waterfall
    companion object {
        @JvmField val NO_CUTOUT: android.view.DisplayCutout = DisplayCutout()
    }
}

open class DragAndDropPermissions {
    private var released: Boolean = false
    constructor()
    open fun release() { released = true }
    fun isReleased(): Boolean = released
}

open class FrameMetrics {
    constructor()
    open fun getMetric(i: Int): Long = 0L
}

open class GestureDetector {
    private var listener: OnGestureListener? = null
    private var doubleTapListener: OnDoubleTapListener? = null
    private var longpressEnabled: Boolean = true
    private var lastDownTime: Long = -1L
    private var lastX: Float = 0f
    private var lastY: Float = 0f
    private var downX: Float = 0f
    private var downY: Float = 0f
    private var lastAction: Int = -1
    constructor(context: android.content.Context?, listener: OnGestureListener?) { this.listener = listener }
    constructor(context: android.content.Context?, listener: OnGestureListener?, handler: android.os.Handler?) { this.listener = listener }
    constructor(listener: OnGestureListener?) { this.listener = listener }
    open fun isLongpressEnabled(): Boolean = longpressEnabled
    open fun setIsLongpressEnabled(z: Boolean) { longpressEnabled = z }
    open fun setOnDoubleTapListener(l: OnDoubleTapListener?) { doubleTapListener = l }
    open fun onTouchEvent(ev: android.view.MotionEvent): Boolean {
        val action = ev.getActionMasked()
        val x = ev.getX(); val y = ev.getY()
        lastAction = action; lastX = x; lastY = y
        when (action) {
            android.view.MotionEvent.ACTION_DOWN -> {
                downX = x; downY = y
                val now = ev.getEventTime()
                if (lastDownTime >= 0L && now - lastDownTime <= 300L && doubleTapListener != null) doubleTapListener?.onDoubleTap(ev)
                lastDownTime = now
                listener?.onDown(ev)
            }
            android.view.MotionEvent.ACTION_MOVE -> {
                val dx = x - downX; val dy = y - downY
                if (kotlin.math.abs(dx) > 8f || kotlin.math.abs(dy) > 8f) {
                    listener?.onScroll(ev, ev, downX - x, downY - y)
                }
            }
            android.view.MotionEvent.ACTION_UP -> {
                if (kotlin.math.abs(x - downX) <= 8f && kotlin.math.abs(y - downY) <= 8f) listener?.onSingleTapUp(ev)
            }
        }
        return true
    }
    fun getLastAction(): Int = lastAction
    fun getLastX(): Float = lastX
    fun getLastY(): Float = lastY
    fun getLastDownTime(): Long = lastDownTime

    open class OnDoubleTapListener {
        constructor()
        open fun onSingleTapConfirmed(e: android.view.MotionEvent?): Boolean = false
        open fun onDoubleTap(e: android.view.MotionEvent?): Boolean = false
        open fun onDoubleTapEvent(e: android.view.MotionEvent?): Boolean = false
    }

    open class OnGestureListener {
        constructor()
        open fun onDown(e: android.view.MotionEvent?): Boolean = false
        open fun onFling(e1: android.view.MotionEvent?, e2: android.view.MotionEvent?, velocityX: Float, velocityY: Float): Boolean = false
        open fun onScroll(e1: android.view.MotionEvent?, e2: android.view.MotionEvent?, distanceX: Float, distanceY: Float): Boolean = false
        open fun onLongPress(e: android.view.MotionEvent?) { }
        open fun onShowPress(e: android.view.MotionEvent?) { }
        open fun onSingleTapUp(e: android.view.MotionEvent?): Boolean = false
    }
}


open class OnReceiveContentListener {
    constructor()
}

open class ScaleGestureDetector {
    private var quickScaleEnabled: Boolean = true
    private var scaleFactorValue: Float = 1f
    private var inProgress: Boolean = false
    private var focusXValue: Float = 0f
    private var focusYValue: Float = 0f
    constructor()
    open fun isQuickScaleEnabled(): Boolean = quickScaleEnabled
    open fun setQuickScaleEnabled(z: Boolean) { quickScaleEnabled = z }
    open fun onTouchEvent(ev: android.view.MotionEvent): Boolean {
        if (ev.getPointerCount() >= 2) {
            inProgress = true
            focusXValue = (ev.getX(0) + ev.getX(1)) * 0.5f
            focusYValue = (ev.getY(0) + ev.getY(1)) * 0.5f
            if (ev.getActionMasked() == android.view.MotionEvent.ACTION_UP) inProgress = false
        } else if (ev.getActionMasked() == android.view.MotionEvent.ACTION_UP) inProgress = false
        return inProgress
    }
    open fun isInProgress(): Boolean = inProgress
    open fun getScaleFactor(): Float = scaleFactorValue
    open fun setScaleFactor(f: Float) { scaleFactorValue = f }
    open fun getFocusX(): Float = focusXValue
    open fun getFocusY(): Float = focusYValue
}

open class ScrollCaptureCallback {
    constructor()
}

open class ScrollCaptureSession {
    constructor()
    open fun getSurface(): android.view.Surface = Stub.make("Landroid/view/Surface;", 2) as android.view.Surface
}

open class ScrollCaptureTarget {
    private var scrollBoundsValue: android.graphics.Rect = android.graphics.Rect()
    private var viewValue: android.view.View? = null
    private var positionInScrollerValue: android.graphics.Point? = null
    private var callbackValue: android.view.ScrollCaptureCallback? = null
    constructor()
    constructor(view: android.view.View?, bounds: android.graphics.Rect?, positionInScroller: android.graphics.Point?, callback: android.view.ScrollCaptureCallback?) {
        viewValue = view; positionInScrollerValue = positionInScroller; callbackValue = callback
        if (bounds != null) scrollBoundsValue = android.graphics.Rect(bounds)
    }
    open fun setScrollBounds(rect: android.graphics.Rect?) { if (rect != null) scrollBoundsValue = android.graphics.Rect(rect) }
    open fun getScrollBounds(): android.graphics.Rect = android.graphics.Rect(scrollBoundsValue)
    open fun getContainingView(): android.view.View? = viewValue
    open fun getPositionInScroller(): android.graphics.Point? = positionInScrollerValue
    open fun getCallback(): android.view.ScrollCaptureCallback? = callbackValue
}

open class SubMenu {
    constructor()
}

open class VelocityTracker {
    private val samples = ArrayList<android.view.MotionEvent>()
    private var lastXVelocity: Float = 0f
    private var lastYVelocity: Float = 0f
    private var lastAxisVelocity: Float = 0f
    private var computed: Boolean = false
    constructor()
    open fun addMovement(ev: android.view.MotionEvent) { samples.add(ev) }
    open fun clear() { samples.clear(); computed = false; lastXVelocity = 0f; lastYVelocity = 0f }
    open fun computeCurrentVelocity(units: Int, maxVelocity: Float) {
        if (samples.size >= 2) {
            val a = samples[samples.size - 2]; val b = samples[samples.size - 1]
            val dt = ((b.getEventTime() - a.getEventTime()).toFloat() / 1000f).coerceAtLeast(0.001f)
            lastXVelocity = (b.getX() - a.getX()) / dt; lastYVelocity = (b.getY() - a.getY()) / dt
            if (maxVelocity > 0f) {
                if (lastXVelocity > maxVelocity) lastXVelocity = maxVelocity
                if (lastXVelocity < -maxVelocity) lastXVelocity = -maxVelocity
                if (lastYVelocity > maxVelocity) lastYVelocity = maxVelocity
                if (lastYVelocity < -maxVelocity) lastYVelocity = -maxVelocity
            }
            lastAxisVelocity = lastXVelocity
        } else { lastXVelocity = 0f; lastYVelocity = 0f; lastAxisVelocity = 0f }
        computed = true
    }
    open fun getAxisVelocity(axis: Int): Float = if (axis == android.view.MotionEvent.AXIS_X) lastXVelocity else if (axis == android.view.MotionEvent.AXIS_Y) lastYVelocity else lastAxisVelocity
    open fun getAxisVelocity(axis: Int, pointerId: Int): Float = getAxisVelocity(axis)
    open fun getXVelocity(pointerId: Int): Float = lastXVelocity
    open fun getYVelocity(pointerId: Int): Float = lastYVelocity
    open fun isAxisSupported(axis: Int): Boolean = axis == android.view.MotionEvent.AXIS_X || axis == android.view.MotionEvent.AXIS_Y
    open fun recycle() { samples.clear(); computed = false }
    companion object {
        private val pool = ArrayList<VelocityTracker>()
        @JvmStatic fun obtain(): android.view.VelocityTracker = VelocityTracker()
    }
}

open class ViewPropertyAnimator {
    private var startedValue: Boolean = false
    private var cancelledValue: Boolean = false
    private var startCount: Int = 0
    private var cancelCount: Int = 0
    private var durationValue: Long = 0L
    private var startDelayValue: Long = 0L
    private var interpolatorValue: android.animation.TimeInterpolator? = null
    private var listenerValue: android.animation.Animator.AnimatorListener? = null
    private var updateListenerValue: android.animation.ValueAnimator.AnimatorUpdateListener? = null
    private var endActionValue: Runnable? = null
    private var startActionValue: Runnable? = null
    private var alphaValue: Float = 0f
    private var rotationValue: Float = 0f
    private var rotationXValue: Float = 0f
    private var rotationYValue: Float = 0f
    private var scaleXValue: Float = 0f
    private var scaleYValue: Float = 0f
    private var translationXValue: Float = 0f
    private var translationYValue: Float = 0f
    private var translationZValue: Float = 0f
    private var xValue: Float = 0f
    private var yValue: Float = 0f
    private var zValue: Float = 0f
    constructor()
    open fun isStarted(): Boolean = startedValue
    open fun isCancelled(): Boolean = cancelledValue
    fun getStartCount(): Int = startCount
    fun getCancelCount(): Int = cancelCount
    open fun getAlphaValue(): Float = alphaValue
    open fun getRotationValue(): Float = rotationValue
    open fun getRotationXValue(): Float = rotationXValue
    open fun getRotationYValue(): Float = rotationYValue
    open fun getScaleXValue(): Float = scaleXValue
    open fun getScaleYValue(): Float = scaleYValue
    open fun getTranslationXValue(): Float = translationXValue
    open fun getTranslationYValue(): Float = translationYValue
    open fun getTranslationZValue(): Float = translationZValue
    open fun getXValue(): Float = xValue
    open fun getYValue(): Float = yValue
    open fun getZValue(): Float = zValue
    open fun alpha(f: Float): android.view.ViewPropertyAnimator { alphaValue = f; return this }
    open fun alphaBy(f: Float): android.view.ViewPropertyAnimator { alphaValue += f; return this }
    open fun rotation(f: Float): android.view.ViewPropertyAnimator { rotationValue = f; return this }
    open fun rotationBy(f: Float): android.view.ViewPropertyAnimator { rotationValue += f; return this }
    open fun rotationX(f: Float): android.view.ViewPropertyAnimator { rotationXValue = f; return this }
    open fun rotationXBy(f: Float): android.view.ViewPropertyAnimator { rotationXValue += f; return this }
    open fun rotationY(f: Float): android.view.ViewPropertyAnimator { rotationYValue = f; return this }
    open fun rotationYBy(f: Float): android.view.ViewPropertyAnimator { rotationYValue += f; return this }
    open fun scaleX(f: Float): android.view.ViewPropertyAnimator { scaleXValue = f; return this }
    open fun scaleXBy(f: Float): android.view.ViewPropertyAnimator { scaleXValue += f; return this }
    open fun scaleY(f: Float): android.view.ViewPropertyAnimator { scaleYValue = f; return this }
    open fun scaleYBy(f: Float): android.view.ViewPropertyAnimator { scaleYValue += f; return this }
    open fun translationX(f: Float): android.view.ViewPropertyAnimator { translationXValue = f; return this }
    open fun translationXBy(f: Float): android.view.ViewPropertyAnimator { translationXValue += f; return this }
    open fun translationY(f: Float): android.view.ViewPropertyAnimator { translationYValue = f; return this }
    open fun translationYBy(f: Float): android.view.ViewPropertyAnimator { translationYValue += f; return this }
    open fun translationZ(f: Float): android.view.ViewPropertyAnimator { translationZValue = f; return this }
    open fun translationZBy(f: Float): android.view.ViewPropertyAnimator { translationZValue += f; return this }
    open fun x(f: Float): android.view.ViewPropertyAnimator { xValue = f; return this }
    open fun xBy(f: Float): android.view.ViewPropertyAnimator { xValue += f; return this }
    open fun y(f: Float): android.view.ViewPropertyAnimator { yValue = f; return this }
    open fun yBy(f: Float): android.view.ViewPropertyAnimator { yValue += f; return this }
    open fun z(f: Float): android.view.ViewPropertyAnimator { zValue = f; return this }
    open fun zBy(f: Float): android.view.ViewPropertyAnimator { zValue += f; return this }
    open fun setDuration(j: Long): android.view.ViewPropertyAnimator { durationValue = j; return this }
    open fun getDuration(): Long = durationValue
    open fun setInterpolator(i: android.animation.TimeInterpolator?): android.view.ViewPropertyAnimator { interpolatorValue = i; return this }
    open fun getInterpolator(): android.animation.TimeInterpolator? = interpolatorValue
    open fun setListener(l: android.animation.Animator.AnimatorListener?): android.view.ViewPropertyAnimator { listenerValue = l; return this }
    open fun getListener(): android.animation.Animator.AnimatorListener? = listenerValue
    open fun setStartDelay(j: Long): android.view.ViewPropertyAnimator { startDelayValue = j; return this }
    open fun getStartDelay(): Long = startDelayValue
    open fun setUpdateListener(l: android.animation.ValueAnimator.AnimatorUpdateListener?): android.view.ViewPropertyAnimator { updateListenerValue = l; return this }
    open fun getUpdateListener(): android.animation.ValueAnimator.AnimatorUpdateListener? = updateListenerValue
    open fun withEndAction(r: Runnable?): android.view.ViewPropertyAnimator { endActionValue = r; return this }
    open fun withLayer(): android.view.ViewPropertyAnimator = this
    open fun withStartAction(r: Runnable?): android.view.ViewPropertyAnimator { startActionValue = r; return this }
    open fun cancel() { cancelledValue = true; startedValue = false; cancelCount++ }
    private val animatorValue: android.animation.Animator = android.animation.Animator()
    open fun start() {
        startedValue = true; cancelledValue = false; startCount++
        val l = listenerValue
        l?.onAnimationStart(animatorValue)
        startActionValue?.run()
        l?.onAnimationEnd(animatorValue)
        endActionValue?.run()
    }
}

open class ViewStructure {
    private var childCount: Int = 0
    private var autofillId: Any? = null
    private var autofillTypeValue: Int = 0
    private var classNameValue: String? = null
    private var contentDescriptionValue: CharSequence? = null
    private var textValue: CharSequence? = null
    private var dimensions: IntArray? = null
    private var textStyle: FloatArray? = null
    private var extrasValue: android.os.Bundle = android.os.Bundle()
    private var autofillHintsValue: Array<Any?>? = null
    private var idValue: Int = 0
    constructor()
    open fun addChildCount(i: Int): Int { childCount += i; return childCount }
    open fun getChildCount(): Int = childCount
    open fun getAutofillId(): Any? = autofillId
    open fun getExtras(): android.os.Bundle = extrasValue
    open fun newChild(i: Int): android.view.ViewStructure = ViewStructure()
    open fun setAutofillHints(hints: Array<Any?>) { autofillHintsValue = hints }
    open fun setAutofillId(id: Any?, virtualId: Int) { autofillId = id }
    open fun setAutofillType(type: Int) { autofillTypeValue = type }
    open fun setClassName(name: String) { classNameValue = name }
    open fun setContentDescription(d: CharSequence?) { contentDescriptionValue = d }
    open fun setDimens(left: Int, top: Int, scrollX: Int, scrollY: Int, width: Int, height: Int) { dimensions = intArrayOf(left, top, scrollX, scrollY, width, height) }
    open fun setId(id: Int, packageName: String?, typeName: String?, entryName: String?) { idValue = id }
    open fun setText(t: CharSequence?) { textValue = t }
    open fun setTextStyle(size: Float, fgColor: Int, bgColor: Int, style: Int) { textStyle = floatArrayOf(size, fgColor.toFloat(), bgColor.toFloat(), style.toFloat()) }
}

open class WindowInsets {
    protected var sysLeft: Int = 0
    protected var sysTop: Int = 0
    protected var sysRight: Int = 0
    protected var sysBottom: Int = 0
    protected var consumedFlag: Boolean = false
    protected var displayCutoutValue: android.view.DisplayCutout? = null
    protected var stableLeft: Int = 0
    protected var stableTop: Int = 0
    protected var stableRight: Int = 0
    protected var stableBottom: Int = 0
    protected var roundValue: Boolean = false
    protected var visibleTypes: Int = 0
    constructor() { }
    constructor(landroidviewwindowinsets: android.view.WindowInsets) {
        sysLeft = landroidviewwindowinsets.sysLeft; sysTop = landroidviewwindowinsets.sysTop
        sysRight = landroidviewwindowinsets.sysRight; sysBottom = landroidviewwindowinsets.sysBottom
        consumedFlag = landroidviewwindowinsets.consumedFlag
        displayCutoutValue = landroidviewwindowinsets.displayCutoutValue
        stableLeft = landroidviewwindowinsets.stableLeft; stableTop = landroidviewwindowinsets.stableTop
        stableRight = landroidviewwindowinsets.stableRight; stableBottom = landroidviewwindowinsets.stableBottom
        roundValue = landroidviewwindowinsets.roundValue; visibleTypes = landroidviewwindowinsets.visibleTypes
    }
    open fun consumeDisplayCutout(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun consumeStableInsets(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun consumeSystemWindowInsets(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun getDisplayCutout(): android.view.DisplayCutout? = displayCutoutValue
    open fun getInsets(i: Int): android.graphics.Insets = android.graphics.Insets.of(sysLeft, sysTop, sysRight, sysBottom)
    open fun getInsetsIgnoringVisibility(i: Int): android.graphics.Insets = getInsets(i)
    open fun getMandatorySystemGestureInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getStableInsetBottom(): Int = stableBottom
    open fun getStableInsetLeft(): Int = stableLeft
    open fun getStableInsetRight(): Int = stableRight
    open fun getStableInsetTop(): Int = stableTop
    open fun getSystemGestureInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getSystemWindowInsetBottom(): Int = sysBottom
    open fun getSystemWindowInsetLeft(): Int = sysLeft
    open fun getSystemWindowInsetRight(): Int = sysRight
    open fun getSystemWindowInsetTop(): Int = sysTop
    open fun getSystemWindowInsets(): android.graphics.Rect = android.graphics.Rect(sysLeft, sysTop, sysRight, sysBottom)
    open fun getStableInsets(): android.graphics.Rect = android.graphics.Rect(stableLeft, stableTop, stableRight, stableBottom)
    open fun getTappableElementInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getBoundingRects(i: Int): MutableList<android.graphics.Rect> = java.util.ArrayList<android.graphics.Rect>()
    open fun getBoundingRectsIgnoringVisibility(i: Int): MutableList<android.graphics.Rect> = java.util.ArrayList<android.graphics.Rect>()
    open fun inset(i: Int, i2: Int, i3: Int, i4: Int): android.view.WindowInsets {
        val c = WindowInsets(this)
        c.sysLeft -= i; c.sysTop -= i2; c.sysRight -= i3; c.sysBottom -= i4
        return c
    }
    open fun isConsumed(): Boolean = consumedFlag
    open fun isRound(): Boolean = roundValue
    open fun isVisible(type: Int): Boolean = (visibleTypes and type) != 0
    open fun replaceSystemWindowInsets(i: Int, i2: Int, i3: Int, i4: Int): android.view.WindowInsets {
        val c = WindowInsets(this)
        c.sysLeft = i; c.sysTop = i2; c.sysRight = i3; c.sysBottom = i4
        return c
    }
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is WindowInsets) return false
        return sysLeft == other.sysLeft && sysTop == other.sysTop && sysRight == other.sysRight && sysBottom == other.sysBottom
    }
    override fun hashCode(): Int = ((sysLeft * 31 + sysTop) * 31 + sysRight) * 31 + sysBottom

    companion object {
        @JvmField val CONSUMED: android.view.WindowInsets = WindowInsets().apply { consumedFlag = true }
    }

    open class Builder {
        private val w = WindowInsets()
        constructor()
        constructor(landroidviewwindowinsets: android.view.WindowInsets) { w.sysLeft = landroidviewwindowinsets.sysLeft; w.sysTop = landroidviewwindowinsets.sysTop; w.sysRight = landroidviewwindowinsets.sysRight; w.sysBottom = landroidviewwindowinsets.sysBottom }
        open fun build(): android.view.WindowInsets = w
        open fun setDisplayCutout(landroidviewdisplaycutout: android.view.DisplayCutout?): android.view.WindowInsets.Builder { w.displayCutoutValue = landroidviewdisplaycutout; return this }
        open fun setInsets(type: Int, insets: android.graphics.Insets): android.view.WindowInsets.Builder { if (type == 1) { w.sysLeft = insets.left; w.sysTop = insets.top; w.sysRight = insets.right; w.sysBottom = insets.bottom }; return this }
        open fun setInsetsIgnoringVisibility(type: Int, insets: android.graphics.Insets): android.view.WindowInsets.Builder = setInsets(type, insets)
        open fun setMandatorySystemGestureInsets(insets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setStableInsets(insets: android.graphics.Insets): android.view.WindowInsets.Builder { w.stableLeft = insets.left; w.stableTop = insets.top; w.stableRight = insets.right; w.stableBottom = insets.bottom; return this }
        open fun setSystemGestureInsets(insets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setSystemWindowInsets(insets: android.graphics.Insets): android.view.WindowInsets.Builder { w.sysLeft = insets.left; w.sysTop = insets.top; w.sysRight = insets.right; w.sysBottom = insets.bottom; return this }
        open fun setTappableElementInsets(insets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setVisible(type: Int, visible: Boolean): android.view.WindowInsets.Builder { if (visible) w.visibleTypes = w.visibleTypes or type else w.visibleTypes = w.visibleTypes and type.inv(); return this }
    }

    open class Type {
        constructor()
        companion object {
            @JvmStatic fun captionBar(): Int = 4
            @JvmStatic fun displayCutout(): Int = 128
            @JvmStatic fun ime(): Int = 8
            @JvmStatic fun mandatorySystemGestures(): Int = 32
            @JvmStatic fun navigationBars(): Int = 2
            @JvmStatic fun statusBars(): Int = 1
            @JvmStatic fun systemGestures(): Int = 16
            @JvmStatic fun systemBars(): Int = 3
            @JvmStatic fun systemOverlays(): Int = 256
            @JvmStatic fun tappableElement(): Int = 64
        }
    }
}

open class WindowInsetsAnimation {
    private var typeMaskValue: Int = 0
    private var durationValue: Long = 0L
    private var interpolatorValue: android.view.animation.Interpolator? = null
    private var fractionValue: Float = 0f
    private var interpolatedFractionValue: Float = 0f
    constructor(typeMask: Int, interpolator: android.view.animation.Interpolator?, durationMillis: Long) {
        typeMaskValue = typeMask; interpolatorValue = interpolator; durationValue = durationMillis
    }
    constructor(typeMask: Int, durationMillis: Long) { typeMaskValue = typeMask; durationValue = durationMillis }
    open fun getDurationMillis(): Long = durationValue
    open fun getFraction(): Float = fractionValue
    open fun getInterpolatedFraction(): Float = interpolatedFractionValue
    open fun getInterpolator(): android.view.animation.Interpolator? = interpolatorValue
    open fun getTypeMask(): Int = typeMaskValue
    open fun setFraction(f: Float) {
        fractionValue = f
        val i = interpolatorValue
        interpolatedFractionValue = if (i != null) i.getInterpolation(f) else f
    }

    open class Bounds {
        private var lower: android.graphics.Insets = android.graphics.Insets.NONE
        private var upper: android.graphics.Insets = android.graphics.Insets.NONE
        constructor()
        constructor(lower: android.graphics.Insets?, upper: android.graphics.Insets?) {
            if (lower != null) this.lower = lower
            if (upper != null) this.upper = upper
        }
        open fun getLowerBound(): android.graphics.Insets = lower
        open fun getUpperBound(): android.graphics.Insets = upper
    }

    open class Callback {
        private var dispatchMode: Int = 0
        private var lastAnimation: WindowInsetsAnimation? = null
        private var progressValue: Float = 0f
        constructor(mode: Int) { dispatchMode = mode }
        constructor() { }
        open fun getDispatchMode(): Int = dispatchMode
        open fun onPrepare(animation: WindowInsetsAnimation) { lastAnimation = animation }
        open fun onStart(animation: WindowInsetsAnimation, bounds: Bounds) { lastAnimation = animation }
        open fun onProgress(insets: android.view.WindowInsets, runningAnimations: MutableList<WindowInsetsAnimation>) {
            progressValue = runningAnimations.size.toFloat()
        }
        open fun onEnd(animation: WindowInsetsAnimation) { lastAnimation = animation }
        fun getLastAnimation(): WindowInsetsAnimation? = lastAnimation
        fun getProgressValue(): Float = progressValue
    }
}

open class WindowInsetsAnimationControlListener {
    constructor()
    open fun onReady(controller: WindowInsetsAnimationController?, types: Int) { }
    open fun onFinished(controller: WindowInsetsAnimationController?) { }
    open fun onCancelled(controller: WindowInsetsAnimationController?) { }
}

open class WindowInsetsAnimationController {
    private var currentInsets: android.graphics.Insets = android.graphics.Insets.NONE
    private var hiddenInsets: android.graphics.Insets = android.graphics.Insets.NONE
    private var shownInsets: android.graphics.Insets = android.graphics.Insets.NONE
    private var currentAlpha: Float = 0f
    private var currentFraction: Float = 0f
    private var typesValue: Int = 0
    private var finishedValue: Boolean = false
    private var cancelledValue: Boolean = false
    private var readyValue: Boolean = true
    constructor()
    open fun finish(z: Boolean) { finishedValue = true; if (!z) cancelledValue = true }
    open fun getCurrentAlpha(): Float = currentAlpha
    open fun getCurrentFraction(): Float = currentFraction
    open fun getCurrentInsets(): android.graphics.Insets = currentInsets
    open fun getHiddenStateInsets(): android.graphics.Insets = hiddenInsets
    open fun getShownStateInsets(): android.graphics.Insets = shownInsets
    open fun getTypes(): Int = typesValue
    open fun isCancelled(): Boolean = cancelledValue
    open fun isFinished(): Boolean = finishedValue
    open fun isReady(): Boolean = readyValue
    open fun setInsetsAndAlpha(insets: android.graphics.Insets, alpha: Float, fraction: Float) { currentInsets = insets; currentAlpha = alpha; currentFraction = fraction }
}

open class WindowInsetsController {
    private var appearanceValue: Int = 0
    private var behaviorValue: Int = 0
    private var shownTypes: Int = 0
    private var hiddenTypes: Int = 0
    private var controllableListeners: ArrayList<OnControllableInsetsChangedListener> = ArrayList()
    private var lastAnimationTypes: Int = 0
    private var lastAnimationDuration: Long = 0L
    private var lastAnimationInterpolator: android.view.animation.Interpolator? = null
    private var lastAnimationCancellation: android.os.CancellationSignal? = null
    private var lastAnimationListener: WindowInsetsAnimationControlListener? = null
    constructor()
    open fun addOnControllableInsetsChangedListener(l: OnControllableInsetsChangedListener) { if (!controllableListeners.contains(l)) controllableListeners.add(l) }
    open fun removeOnControllableInsetsChangedListener(l: OnControllableInsetsChangedListener) { controllableListeners.remove(l) }
    open fun getControllableInsetsListeners(): Int = controllableListeners.size
    open fun controlWindowInsetsAnimation(types: Int, durationMillis: Long, interpolator: android.view.animation.Interpolator?, cancellationSignal: android.os.CancellationSignal?, listener: WindowInsetsAnimationControlListener?) {
        lastAnimationTypes = types; lastAnimationDuration = durationMillis; lastAnimationInterpolator = interpolator
        lastAnimationCancellation = cancellationSignal; lastAnimationListener = listener
        if (cancellationSignal != null && cancellationSignal.isCanceled()) listener?.onCancelled(null)
    }
    fun getLastAnimationTypes(): Int = lastAnimationTypes
    fun getLastAnimationDuration(): Long = lastAnimationDuration
    fun getLastAnimationInterpolator(): android.view.animation.Interpolator? = lastAnimationInterpolator
    fun getLastAnimationListener(): WindowInsetsAnimationControlListener? = lastAnimationListener
    open fun hide(types: Int) { hiddenTypes = hiddenTypes or types; shownTypes = shownTypes and types.inv() }
    open fun show(types: Int) { shownTypes = shownTypes or types; hiddenTypes = hiddenTypes and types.inv() }
    fun getShownTypes(): Int = shownTypes
    fun getHiddenTypes(): Int = hiddenTypes
    open fun setSystemBarsAppearance(i: Int, i2: Int): Unit { appearanceValue = (appearanceValue and i2.inv()) or (i and i2) }
    open fun getSystemBarsAppearance(): Int = appearanceValue
    open fun setSystemBarsBehavior(behavior: Int): Unit { behaviorValue = behavior }
    open fun getSystemBarsBehavior(): Int = behaviorValue

    open class OnControllableInsetsChangedListener {
        constructor()
        open fun onControllableInsetsChanged(controller: WindowInsetsController, typeMask: Int) { }
    }
}
