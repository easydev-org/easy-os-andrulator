package android.widget

import andru.stub.Stub

open class EdgeEffect {
    constructor(landroidcontentcontext: android.content.Context)
    constructor(landroidcontentcontext: android.content.Context, landroidutilattributeset: android.util.AttributeSet)
    open fun draw(landroidgraphicscanvas: android.graphics.Canvas): Boolean = false
    open fun finish(): Unit { }
    open fun getDistance(): Float = 0f
    open fun isFinished(): Boolean = false
    open fun onAbsorb(i: Int): Unit { }
    open fun onPull(f: Float): Unit { }
    open fun onPull(f: Float, f2: Float): Unit { }
    open fun onPullDistance(f: Float, f2: Float): Float = 0f
    open fun onRelease(): Unit { }
    open fun setColor(i: Int): Unit { }
    open fun setSize(i: Int, i2: Int): Unit { }
}

open class ListPopupWindow {
    constructor()
    open fun createDragToOpenListener(landroidviewview: android.view.View): android.view.View.OnTouchListener = Stub.make("Landroid/view/View\$OnTouchListener;", 2) as android.view.View.OnTouchListener
}

open class Magnifier {
    constructor(landroidviewview: android.view.View)
    open fun dismiss(): Unit { }
    open fun getHeight(): Int = 0
    open fun getWidth(): Int = 0
    open fun setZoom(f: Float): Unit { }
    open fun show(f: Float, f2: Float): Unit { }
    open fun show(f: Float, f2: Float, f3: Float, f4: Float): Unit { }
    open fun update(): Unit { }

    open class Builder {
        constructor(landroidviewview: android.view.View)
        open fun build(): android.widget.Magnifier = Stub.make("Landroid/widget/Magnifier;", 2) as android.widget.Magnifier
        open fun setClippingEnabled(z: Boolean): android.widget.Magnifier.Builder = Stub.make("Landroid/widget/Magnifier\$Builder;", 2) as android.widget.Magnifier.Builder
        open fun setCornerRadius(f: Float): android.widget.Magnifier.Builder = Stub.make("Landroid/widget/Magnifier\$Builder;", 2) as android.widget.Magnifier.Builder
        open fun setElevation(f: Float): android.widget.Magnifier.Builder = Stub.make("Landroid/widget/Magnifier\$Builder;", 2) as android.widget.Magnifier.Builder
        open fun setInitialZoom(f: Float): android.widget.Magnifier.Builder = Stub.make("Landroid/widget/Magnifier\$Builder;", 2) as android.widget.Magnifier.Builder
        open fun setSize(i: Int, i2: Int): android.widget.Magnifier.Builder = Stub.make("Landroid/widget/Magnifier\$Builder;", 2) as android.widget.Magnifier.Builder
    }
}

open class OverScroller {
    constructor(landroidcontentcontext: android.content.Context)
    constructor(landroidcontentcontext: android.content.Context, landroidviewanimationinterpolator: android.view.animation.Interpolator)
    open fun abortAnimation(): Unit { }
    open fun computeScrollOffset(): Boolean = false
    open fun fling(i: Int, i2: Int, i3: Int, i4: Int, i5: Int, i6: Int, i7: Int, i8: Int): Unit { }
    open fun fling(i: Int, i2: Int, i3: Int, i4: Int, i5: Int, i6: Int, i7: Int, i8: Int, i9: Int, i10: Int): Unit { }
    open fun getCurrVelocity(): Float = 0f
    open fun getCurrX(): Int = 0
    open fun getCurrY(): Int = 0
    open fun getFinalX(): Int = 0
    open fun getFinalY(): Int = 0
    open fun isFinished(): Boolean = false
    open fun isOverScrolled(): Boolean = false
    open fun notifyHorizontalEdgeReached(i: Int, i2: Int, i3: Int): Unit { }
    open fun notifyVerticalEdgeReached(i: Int, i2: Int, i3: Int): Unit { }
    open fun springBack(i: Int, i2: Int, i3: Int, i4: Int, i5: Int, i6: Int): Boolean = false
    open fun startScroll(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun startScroll(i: Int, i2: Int, i3: Int, i4: Int, i5: Int): Unit { }
}

open class PopupMenu {
    constructor()
    open fun getDragToOpenListener(): android.view.View.OnTouchListener = Stub.make("Landroid/view/View\$OnTouchListener;", 2) as android.view.View.OnTouchListener
}

open class PopupWindow {
    private var backgroundDrawable: android.graphics.drawable.Drawable? = null
    private var focusableValue: Boolean = false
    private var inputMethodModeValue: Int = 0
    constructor()
    constructor(contentView: android.view.View?) : this()
    constructor(contentView: android.view.View?, width: Int, height: Int) : this(contentView)
    open fun getOverlapAnchor(): Boolean = false
    open fun getWindowLayoutType(): Int = 0
    open fun setOverlapAnchor(z: Boolean): Unit { }
    open fun setWindowLayoutType(i: Int): Unit { }
    open fun setBackgroundDrawable(background: android.graphics.drawable.Drawable?) { backgroundDrawable = background }
    open fun getBackground(): android.graphics.drawable.Drawable? = backgroundDrawable
    open fun setFocusable(focusable: Boolean) { focusableValue = focusable }
    open fun isFocusable(): Boolean = focusableValue
    open fun setInputMethodMode(mode: Int) { inputMethodModeValue = mode }
    open fun getInputMethodMode(): Int = inputMethodModeValue
    open fun showAsDropDown(landroidviewview: android.view.View, i: Int, i2: Int, i3: Int): Unit { }
    open fun showAsDropDown(anchor: android.view.View?) { }
    open fun dismiss() { }
    open fun isShowing(): Boolean = false
    private var onDismissListenerValue: OnDismissListener? = null
    open fun setOnDismissListener(listener: OnDismissListener?) { onDismissListenerValue = listener }
    open interface OnDismissListener { fun onDismiss() }
}

open class RemoteViews {
    constructor(ljavalangstring: String, i: Int)
    open fun addView(i: Int, landroidwidgetremoteviews: android.widget.RemoteViews): Unit { }
    open fun clone(): android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 2) as android.widget.RemoteViews
    open fun removeAllViews(i: Int): Unit { }
    open fun setBoolean(i: Int, ljavalangstring: String, z: Boolean): Unit { }
    open fun setChronometerCountDown(i: Int, z: Boolean): Unit { }
    open fun setContentDescription(i: Int, ljavalangcharsequence: CharSequence): Unit { }
    open fun setImageViewBitmap(i: Int, landroidgraphicsbitmap: android.graphics.Bitmap): Unit { }
    open fun setLong(i: Int, ljavalangstring: String, j: Long): Unit { }
    open fun setOnClickPendingIntent(i: Int, landroidapppendingintent: android.app.PendingIntent): Unit { }
    open fun setTextViewText(i: Int, ljavalangcharsequence: CharSequence): Unit { }
    open fun setTextViewTextSize(i: Int, i2: Int, f: Float): Unit { }
    open fun setViewPadding(i: Int, i2: Int, i3: Int, i4: Int, i5: Int): Unit { }
    open fun setViewVisibility(i: Int, i2: Int): Unit { }
}

open class ShareActionProvider {
    constructor(landroidcontentcontext: android.content.Context)
    open fun setShareHistoryFileName(ljavalangstring: String): Unit { }
    open fun setShareIntent(landroidcontentintent: android.content.Intent): Unit { }
}

