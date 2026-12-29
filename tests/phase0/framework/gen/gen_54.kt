package android.view

import andru.stub.Stub

open class ActionProvider {
    constructor()
}

open class ContentInfo {
    constructor()
    open fun getClip(): android.content.ClipData = Stub.make("Landroid/content/ClipData;", 2) as android.content.ClipData
    open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun getFlags(): Int = 0
    open fun getLinkUri(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    open fun getSource(): Int = 0

    open class Builder {
        constructor(landroidcontentclipdata: android.content.ClipData, i: Int)
        constructor(landroidviewcontentinfo: android.view.ContentInfo)
        open fun build(): android.view.ContentInfo = Stub.make("Landroid/view/ContentInfo;", 2) as android.view.ContentInfo
        open fun setClip(landroidcontentclipdata: android.content.ClipData): android.view.ContentInfo.Builder = Stub.make("Landroid/view/ContentInfo\$Builder;", 2) as android.view.ContentInfo.Builder
        open fun setExtras(landroidosbundle: android.os.Bundle): android.view.ContentInfo.Builder = Stub.make("Landroid/view/ContentInfo\$Builder;", 2) as android.view.ContentInfo.Builder
        open fun setFlags(i: Int): android.view.ContentInfo.Builder = Stub.make("Landroid/view/ContentInfo\$Builder;", 2) as android.view.ContentInfo.Builder
        open fun setLinkUri(landroidneturi: android.net.Uri): android.view.ContentInfo.Builder = Stub.make("Landroid/view/ContentInfo\$Builder;", 2) as android.view.ContentInfo.Builder
        open fun setSource(i: Int): android.view.ContentInfo.Builder = Stub.make("Landroid/view/ContentInfo\$Builder;", 2) as android.view.ContentInfo.Builder
    }
}

open class DisplayCutout {
    constructor(landroidgraphicsinsets: android.graphics.Insets, landroidgraphicsrect: android.graphics.Rect, landroidgraphicsrect2: android.graphics.Rect, landroidgraphicsrect3: android.graphics.Rect, landroidgraphicsrect4: android.graphics.Rect)
    constructor(landroidgraphicsinsets: android.graphics.Insets, landroidgraphicsrect: android.graphics.Rect, landroidgraphicsrect2: android.graphics.Rect, landroidgraphicsrect3: android.graphics.Rect, landroidgraphicsrect4: android.graphics.Rect, landroidgraphicsinsets2: android.graphics.Insets)
    constructor(landroidgraphicsrect: android.graphics.Rect, ljavautillist: MutableList<Any?>)
    open fun getBoundingRects(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getSafeInsetBottom(): Int = 0
    open fun getSafeInsetLeft(): Int = 0
    open fun getSafeInsetRight(): Int = 0
    open fun getSafeInsetTop(): Int = 0
    open fun getWaterfallInsets(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
}

open class DragAndDropPermissions {
    constructor()
    open fun release(): Unit { }
}

open class FrameMetrics {
    constructor()
    open fun getMetric(i: Int): Long = 0L
}

open class GestureDetector {
    constructor(landroidcontentcontext: android.content.Context, landroidviewgesturedetectorongesturelistener: android.view.GestureDetector.OnGestureListener, landroidoshandler: android.os.Handler)
    open fun isLongpressEnabled(): Boolean = false
    open fun onTouchEvent(landroidviewmotionevent: android.view.MotionEvent): Boolean = false
    open fun setIsLongpressEnabled(z: Boolean): Unit { }
    open fun setOnDoubleTapListener(landroidviewgesturedetectorondoubletaplistener: android.view.GestureDetector.OnDoubleTapListener): Unit { }

    open class OnDoubleTapListener {
        constructor()
    }

    open class OnGestureListener {
        constructor()
    }
}


open class OnReceiveContentListener {
    constructor()
}

open class ScaleGestureDetector {
    constructor()
    open fun isQuickScaleEnabled(): Boolean = false
    open fun setQuickScaleEnabled(z: Boolean): Unit { }
}

open class ScrollCaptureCallback {
    constructor()
}

open class ScrollCaptureSession {
    constructor()
    open fun getSurface(): android.view.Surface = Stub.make("Landroid/view/Surface;", 2) as android.view.Surface
}

open class ScrollCaptureTarget {
    constructor(landroidviewview: android.view.View, landroidgraphicsrect: android.graphics.Rect, landroidgraphicspoint: android.graphics.Point, landroidviewscrollcapturecallback: android.view.ScrollCaptureCallback)
    open fun setScrollBounds(landroidgraphicsrect: android.graphics.Rect): Unit { }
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
    constructor()
    open fun alpha(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun alphaBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun cancel(): Unit { }
    open fun getDuration(): Long = 0L
    open fun getInterpolator(): android.animation.TimeInterpolator = Stub.make("Landroid/animation/TimeInterpolator;", 2) as android.animation.TimeInterpolator
    open fun getStartDelay(): Long = 0L
    open fun rotation(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun rotationBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun rotationX(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun rotationXBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun rotationY(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun rotationYBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun scaleX(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun scaleXBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun scaleY(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun scaleYBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun setDuration(j: Long): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun setInterpolator(landroidanimationtimeinterpolator: android.animation.TimeInterpolator): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun setListener(landroidanimationanimatoranimatorlistener: android.animation.Animator.AnimatorListener): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun setStartDelay(j: Long): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun setUpdateListener(landroidanimationvalueanimatoranimatorupdatelistener: android.animation.ValueAnimator.AnimatorUpdateListener): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun start(): Unit { }
    open fun translationX(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun translationXBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun translationY(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun translationYBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun translationZ(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun translationZBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun withEndAction(ljavalangrunnable: Runnable): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun withLayer(): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun withStartAction(ljavalangrunnable: Runnable): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun x(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun xBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun y(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun yBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun z(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
    open fun zBy(f: Float): android.view.ViewPropertyAnimator = Stub.make("Landroid/view/ViewPropertyAnimator;", 2) as android.view.ViewPropertyAnimator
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
    constructor(i: Int, landroidviewanimationinterpolator: android.view.animation.Interpolator, j: Long)
    open fun getDurationMillis(): Long = 0L
    open fun getFraction(): Float = 0f
    open fun getInterpolatedFraction(): Float = 0f
    open fun getInterpolator(): android.view.animation.Interpolator = Stub.make("Landroid/view/animation/Interpolator;", 2) as android.view.animation.Interpolator
    open fun getTypeMask(): Int = 0
    open fun setFraction(f: Float): Unit { }

    open class Bounds {
        constructor(landroidgraphicsinsets: android.graphics.Insets, landroidgraphicsinsets2: android.graphics.Insets)
        open fun getLowerBound(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
        open fun getUpperBound(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
    }

    open class Callback {
        constructor(i: Int)
    }
}

open class WindowInsetsAnimationControlListener {
    constructor()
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
    constructor()
    open fun addOnControllableInsetsChangedListener(landroidviewwindowinsetscontrolleroncontrollableinsetschangedlistener: android.view.WindowInsetsController.OnControllableInsetsChangedListener): Unit { }
    open fun controlWindowInsetsAnimation(i: Int, j: Long, landroidviewanimationinterpolator: android.view.animation.Interpolator, landroidoscancellationsignal: android.os.CancellationSignal, landroidviewwindowinsetsanimationcontrollistener: android.view.WindowInsetsAnimationControlListener): Unit { }
    open fun hide(i: Int): Unit { }
    open fun removeOnControllableInsetsChangedListener(landroidviewwindowinsetscontrolleroncontrollableinsetschangedlistener: android.view.WindowInsetsController.OnControllableInsetsChangedListener): Unit { }
    private var appearanceValue: Int = 0
    private var behaviorValue: Int = 0
    open fun setSystemBarsAppearance(i: Int, i2: Int): Unit { appearanceValue = (appearanceValue and i2.inv()) or (i and i2) }
    open fun getSystemBarsAppearance(): Int = appearanceValue
    open fun setSystemBarsBehavior(behavior: Int): Unit { behaviorValue = behavior }
    open fun getSystemBarsBehavior(): Int = behaviorValue
    open fun show(i: Int): Unit { }

    open class OnControllableInsetsChangedListener {
        constructor()
    }
}
