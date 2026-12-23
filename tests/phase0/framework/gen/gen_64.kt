package android.widget

import andru.stub.Stub

open class CheckedTextView {
    constructor()
    open fun getCheckMarkDrawable(): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getCheckMarkTintList(): android.content.res.ColorStateList = Stub.make("Landroid/content/res/ColorStateList;", 2) as android.content.res.ColorStateList
    open fun getCheckMarkTintMode(): android.graphics.PorterDuff.Mode = Stub.make("Landroid/graphics/PorterDuff\$Mode;", 2) as android.graphics.PorterDuff.Mode
    open fun setCheckMarkTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): Unit { }
    open fun setCheckMarkTintMode(landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode): Unit { }
}

open class CompoundButton {
    constructor()
    open fun getButtonDrawable(): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getButtonTintList(): android.content.res.ColorStateList = Stub.make("Landroid/content/res/ColorStateList;", 2) as android.content.res.ColorStateList
    open fun getButtonTintMode(): android.graphics.PorterDuff.Mode = Stub.make("Landroid/graphics/PorterDuff\$Mode;", 2) as android.graphics.PorterDuff.Mode
    open fun setButtonTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): Unit { }
    open fun setButtonTintMode(landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode): Unit { }
}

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

open class FrameLayout {
    constructor(landroidcontentcontext: android.content.Context, landroidutilattributeset: android.util.AttributeSet, i: Int)
    open fun addView(landroidviewview: android.view.View): Unit { }
    open fun addView(landroidviewview: android.view.View, i: Int): Unit { }
    open fun addView(landroidviewview: android.view.View, i: Int, landroidviewviewgrouplayoutparams: android.view.ViewGroup.LayoutParams): Unit { }
    open fun computeHorizontalScrollExtent(): Int = 0
    open fun computeHorizontalScrollOffset(): Int = 0
    open fun computeHorizontalScrollRange(): Int = 0
    open fun computeVerticalScrollExtent(): Int = 0
    open fun computeVerticalScrollOffset(): Int = 0
    open fun dispatchKeyEvent(landroidviewkeyevent: android.view.KeyEvent): Boolean = false
    open fun draw(landroidgraphicscanvas: android.graphics.Canvas): Unit { }
    open fun onAttachedToWindow(): Unit { }
    open fun onLayout(z: Boolean, i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun onMeasure(i: Int, i2: Int): Unit { }
    open fun onRestoreInstanceState(landroidosparcelable: android.os.Parcelable): Unit { }
    open fun onSaveInstanceState(): android.os.Parcelable = Stub.make("Landroid/os/Parcelable;", 2) as android.os.Parcelable
    open fun onScrollChanged(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun onSizeChanged(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun requestChildFocus(landroidviewview: android.view.View, landroidviewview2: android.view.View): Unit { }
    open fun requestDisallowInterceptTouchEvent(z: Boolean): Unit { }
    open fun requestLayout(): Unit { }
    open fun scrollTo(i: Int, i2: Int): Unit { }

    open class LayoutParams {
        constructor()
        @JvmField var bottomMargin: Int = 0
        @JvmField var leftMargin: Int = 0
        @JvmField var rightMargin: Int = 0
        @JvmField var topMargin: Int = 0
        @JvmField var width: Int = 0
    }
}

open class ImageView {
    constructor(landroidcontentcontext: android.content.Context)
    open fun getBackground(): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getDrawable(): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getImageMatrix(): android.graphics.Matrix = Stub.make("Landroid/graphics/Matrix;", 2) as android.graphics.Matrix
    open fun getImageTintList(): android.content.res.ColorStateList = Stub.make("Landroid/content/res/ColorStateList;", 2) as android.content.res.ColorStateList
    open fun getImageTintMode(): android.graphics.PorterDuff.Mode = Stub.make("Landroid/graphics/PorterDuff\$Mode;", 2) as android.graphics.PorterDuff.Mode
    open fun getScaleType(): android.widget.ImageView.ScaleType = Stub.make("Landroid/widget/ImageView\$ScaleType;", 2) as android.widget.ImageView.ScaleType
    open fun setImageBitmap(landroidgraphicsbitmap: android.graphics.Bitmap): Unit { }
    open fun setImageMatrix(landroidgraphicsmatrix: android.graphics.Matrix): Unit { }
    open fun setImageTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): Unit { }
    open fun setImageTintMode(landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode): Unit { }
    open fun setScaleType(landroidwidgetimageviewscaletype: android.widget.ImageView.ScaleType): Unit { }

    open class ScaleType {
        constructor()
        @JvmField var MATRIX: android.widget.ImageView.ScaleType = Stub.make("Landroid/widget/ImageView\$ScaleType;", 1) as android.widget.ImageView.ScaleType
        companion object {
            @JvmStatic fun valueOf(ljavalangstring: String): android.widget.ImageView.ScaleType = Stub.make("Landroid/widget/ImageView\$ScaleType;", 3) as android.widget.ImageView.ScaleType
        }
    }
}

open class ListPopupWindow {
    constructor()
    open fun createDragToOpenListener(landroidviewview: android.view.View): android.view.View.OnTouchListener = Stub.make("Landroid/view/View\$OnTouchListener;", 2) as android.view.View.OnTouchListener
}

open class ListView {
    constructor()
    open fun canScrollList(i: Int): Boolean = false
    open fun getChildAt(i: Int): android.view.View = Stub.make("Landroid/view/View;", 2) as android.view.View
    open fun getChildCount(): Int = 0
    open fun getCount(): Int = 0
    open fun getFirstVisiblePosition(): Int = 0
    open fun getHeight(): Int = 0
    open fun scrollListBy(i: Int): Unit { }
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
    constructor()
    open fun getOverlapAnchor(): Boolean = false
    open fun getWindowLayoutType(): Int = 0
    open fun setOverlapAnchor(z: Boolean): Unit { }
    open fun setWindowLayoutType(i: Int): Unit { }
    open fun showAsDropDown(landroidviewview: android.view.View, i: Int, i2: Int, i3: Int): Unit { }
}

open class ProgressBar {
    constructor(landroidcontentcontext: android.content.Context, landroidutilattributeset: android.util.AttributeSet, i: Int)
    open fun onAttachedToWindow(): Unit { }
    open fun onDetachedFromWindow(): Unit { }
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

open class ScrollView {
    constructor()
}

open class ShareActionProvider {
    constructor(landroidcontentcontext: android.content.Context)
    open fun setShareHistoryFileName(ljavalangstring: String): Unit { }
    open fun setShareIntent(landroidcontentintent: android.content.Intent): Unit { }
}

open class TextView {
    constructor()
    open fun getAutoSizeMaxTextSize(): Int = 0
    open fun getAutoSizeMinTextSize(): Int = 0
    open fun getAutoSizeStepGranularity(): Int = 0
    open fun getAutoSizeTextAvailableSizes(): IntArray = Stub.make("[I", 2) as IntArray
    open fun getAutoSizeTextType(): Int = 0
    open fun getBreakStrategy(): Int = 0
    open fun getCompoundDrawableTintList(): android.content.res.ColorStateList = Stub.make("Landroid/content/res/ColorStateList;", 2) as android.content.res.ColorStateList
    open fun getCompoundDrawableTintMode(): android.graphics.PorterDuff.Mode = Stub.make("Landroid/graphics/PorterDuff\$Mode;", 2) as android.graphics.PorterDuff.Mode
    open fun getCompoundDrawablesRelative(): Array<Any?> = Stub.make("[Landroid/graphics/drawable/Drawable;", 2) as Array<Any?>
    open fun getContext(): android.content.Context = Stub.make("Landroid/content/Context;", 2) as android.content.Context
    open fun getHyphenationFrequency(): Int = 0
    open fun getIncludeFontPadding(): Boolean = false
    open fun getInputType(): Int = 0
    open fun getLayout(): android.text.Layout = Stub.make("Landroid/text/Layout;", 2) as android.text.Layout
    open fun getLayoutDirection(): Int = 0
    open fun getLinksClickable(): Boolean = false
    open fun getMaxLines(): Int = 0
    open fun getMinLines(): Int = 0
    open fun getMovementMethod(): android.text.method.MovementMethod = Stub.make("Landroid/text/method/MovementMethod;", 2) as android.text.method.MovementMethod
    open fun getPaddingBottom(): Int = 0
    open fun getPaddingLeft(): Int = 0
    open fun getPaddingRight(): Int = 0
    open fun getPaddingTop(): Int = 0
    open fun getPaint(): android.text.TextPaint = Stub.make("Landroid/text/TextPaint;", 2) as android.text.TextPaint
    open fun getScrollX(): Int = 0
    open fun getScrollY(): Int = 0
    open fun getText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getTextDirection(): Int = 0
    open fun getTextLocale(): Any? = null
    open fun getTextMetricsParams(): android.text.PrecomputedText.Params = Stub.make("Landroid/text/PrecomputedText\$Params;", 2) as android.text.PrecomputedText.Params
    open fun getTotalPaddingLeft(): Int = 0
    open fun getTotalPaddingTop(): Int = 0
    open fun getTransformationMethod(): android.text.method.TransformationMethod = Stub.make("Landroid/text/method/TransformationMethod;", 2) as android.text.method.TransformationMethod
    open fun isEnabled(): Boolean = false
    open fun onCheckIsTextEditor(): Boolean = false
    open fun setAutoSizeTextTypeUniformWithConfiguration(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun setAutoSizeTextTypeUniformWithPresetSizes(i: IntArray, i2: Int): Unit { }
    open fun setAutoSizeTextTypeWithDefaults(i: Int): Unit { }
    open fun setBreakStrategy(i: Int): Unit { }
    open fun setCompoundDrawableTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): Unit { }
    open fun setCompoundDrawableTintMode(landroidgraphicsporterduffmode: android.graphics.PorterDuff.Mode): Unit { }
    open fun setCompoundDrawablesRelative(landroidgraphicsdrawabledrawable: android.graphics.drawable.Drawable, landroidgraphicsdrawabledrawable2: android.graphics.drawable.Drawable, landroidgraphicsdrawabledrawable3: android.graphics.drawable.Drawable, landroidgraphicsdrawabledrawable4: android.graphics.drawable.Drawable): Unit { }
    open fun setCompoundDrawablesRelativeWithIntrinsicBounds(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun setCustomSelectionActionModeCallback(landroidviewactionmodecallback: Any?): Unit { }
    open fun setFirstBaselineToTopHeight(i: Int): Unit { }
    open fun setHyphenationFrequency(i: Int): Unit { }
    open fun setLineHeight(i: Int, f: Float): Unit { }
    open fun setLineSpacing(f: Float, f2: Float): Unit { }
    open fun setMovementMethod(landroidtextmethodmovementmethod: android.text.method.MovementMethod): Unit { }
    open fun setPadding(i: Int, i2: Int, i3: Int, i4: Int): Unit { }
    open fun setText(ljavalangcharsequence: CharSequence): Unit { }
    open fun setTextAppearance(i: Int): Unit { }
    open fun setTextDirection(i: Int): Unit { }
}
