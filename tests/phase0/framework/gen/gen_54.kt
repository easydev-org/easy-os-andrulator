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
    constructor()
    open fun addMovement(landroidviewmotionevent: android.view.MotionEvent): Unit { }
    open fun clear(): Unit { }
    open fun computeCurrentVelocity(i: Int, f: Float): Unit { }
    open fun getAxisVelocity(i: Int): Float = 0f
    open fun getAxisVelocity(i: Int, i2: Int): Float = 0f
    open fun getXVelocity(i: Int): Float = 0f
    open fun getYVelocity(i: Int): Float = 0f
    open fun isAxisSupported(i: Int): Boolean = false
    open fun recycle(): Unit { }
    companion object {
        @JvmStatic fun obtain(): android.view.VelocityTracker = Stub.make("Landroid/view/VelocityTracker;", 3) as android.view.VelocityTracker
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
    constructor()
    open fun addChildCount(i: Int): Int = 0
    open fun getAutofillId(): Any? = null
    open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun newChild(i: Int): android.view.ViewStructure = Stub.make("Landroid/view/ViewStructure;", 2) as android.view.ViewStructure
    open fun setAutofillHints(ljavalangstring: Array<Any?>): Unit { }
    open fun setAutofillId(landroidviewautofillautofillid: Any?, i: Int): Unit { }
    open fun setAutofillType(i: Int): Unit { }
    open fun setClassName(ljavalangstring: String): Unit { }
    open fun setContentDescription(ljavalangcharsequence: CharSequence): Unit { }
    open fun setDimens(i: Int, i2: Int, i3: Int, i4: Int, i5: Int, i6: Int): Unit { }
    open fun setId(i: Int, ljavalangstring: String, ljavalangstring2: String, ljavalangstring3: String): Unit { }
    open fun setText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setTextStyle(f: Float, i: Int, i2: Int, i3: Int): Unit { }
}

open class WindowInsets {
    protected var sysLeft: Int = 0
    protected var sysTop: Int = 0
    protected var sysRight: Int = 0
    protected var sysBottom: Int = 0
    protected var consumedFlag: Boolean = false
    constructor() { }
    constructor(landroidviewwindowinsets: android.view.WindowInsets) {
        sysLeft = landroidviewwindowinsets.sysLeft; sysTop = landroidviewwindowinsets.sysTop
        sysRight = landroidviewwindowinsets.sysRight; sysBottom = landroidviewwindowinsets.sysBottom
        consumedFlag = landroidviewwindowinsets.consumedFlag
    }
    open fun consumeDisplayCutout(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun consumeStableInsets(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun consumeSystemWindowInsets(): android.view.WindowInsets { consumedFlag = true; return this }
    open fun getDisplayCutout(): android.view.DisplayCutout? = null
    open fun getInsets(i: Int): android.graphics.Insets = android.graphics.Insets.of(sysLeft, sysTop, sysRight, sysBottom)
    open fun getInsetsIgnoringVisibility(i: Int): android.graphics.Insets = getInsets(i)
    open fun getMandatorySystemGestureInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getStableInsetBottom(): Int = 0
    open fun getStableInsetLeft(): Int = 0
    open fun getStableInsetRight(): Int = 0
    open fun getStableInsetTop(): Int = 0
    open fun getSystemGestureInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getSystemWindowInsetBottom(): Int = sysBottom
    open fun getSystemWindowInsetLeft(): Int = sysLeft
    open fun getSystemWindowInsetRight(): Int = sysRight
    open fun getSystemWindowInsetTop(): Int = sysTop
    open fun getSystemWindowInsets(): android.graphics.Rect = android.graphics.Rect(sysLeft, sysTop, sysRight, sysBottom)
    open fun getStableInsets(): android.graphics.Rect = android.graphics.Rect(0, 0, 0, 0)
    open fun getTappableElementInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getBoundingRects(i: Int): MutableList<android.graphics.Rect> = java.util.ArrayList<android.graphics.Rect>()
    open fun getBoundingRectsIgnoringVisibility(i: Int): MutableList<android.graphics.Rect> = java.util.ArrayList<android.graphics.Rect>()
    open fun inset(i: Int, i2: Int, i3: Int, i4: Int): android.view.WindowInsets {
        val c = WindowInsets(this)
        c.sysLeft -= i; c.sysTop -= i2; c.sysRight -= i3; c.sysBottom -= i4
        return c
    }
    open fun isConsumed(): Boolean = consumedFlag
    open fun isRound(): Boolean = false
    open fun isVisible(i: Int): Boolean = false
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
        open fun setDisplayCutout(landroidviewdisplaycutout: android.view.DisplayCutout?): android.view.WindowInsets.Builder = this
        open fun setInsets(i: Int, landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setInsetsIgnoringVisibility(i: Int, landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setMandatorySystemGestureInsets(landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setStableInsets(landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setSystemGestureInsets(landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setSystemWindowInsets(landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setTappableElementInsets(landroidgraphicsinsets: android.graphics.Insets): android.view.WindowInsets.Builder = this
        open fun setVisible(i: Int, z: Boolean): android.view.WindowInsets.Builder = this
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
    constructor()
    open fun finish(z: Boolean): Unit { }
    open fun getCurrentAlpha(): Float = 0f
    open fun getCurrentFraction(): Float = 0f
    open fun getCurrentInsets(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
    open fun getHiddenStateInsets(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
    open fun getShownStateInsets(): android.graphics.Insets = Stub.make("Landroid/graphics/Insets;", 2) as android.graphics.Insets
    open fun getTypes(): Int = 0
    open fun isCancelled(): Boolean = false
    open fun isFinished(): Boolean = false
    open fun isReady(): Boolean = false
    open fun setInsetsAndAlpha(landroidgraphicsinsets: android.graphics.Insets, f: Float, f2: Float): Unit { }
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
