package android.graphics.drawable

import andru.stub.Stub

open class AdaptiveIconDrawable {
    constructor(landroidgraphicsdrawabledrawable: android.graphics.drawable.Drawable, landroidgraphicsdrawabledrawable2: android.graphics.drawable.Drawable)
}

open class BitmapDrawable(bitmap: android.graphics.Bitmap? = null) : Drawable() {
    private var bitmapValue: android.graphics.Bitmap? = bitmap
    private var bLeft: Int = 0
    private var bTop: Int = 0
    private var bRight: Int = 0
    private var bBottom: Int = 0
    constructor(res: android.content.res.Resources?, bitmap: android.graphics.Bitmap?) : this(bitmap)
    open fun getBitmap(): android.graphics.Bitmap? = bitmapValue
    override fun getBounds(): android.graphics.Rect = android.graphics.Rect(bLeft, bTop, bRight, bBottom)
    override fun setBounds(l: Int, t: Int, r: Int, b: Int) { bLeft = l; bTop = t; bRight = r; bBottom = b }
    override fun setBounds(rect: android.graphics.Rect) { bLeft = rect.left; bTop = rect.top; bRight = rect.right; bBottom = rect.bottom }
    override fun getIntrinsicWidth(): Int = bitmapValue?.getWidth() ?: -1
    override fun getIntrinsicHeight(): Int = bitmapValue?.getHeight() ?: -1
    override fun draw(canvas: android.graphics.Canvas) {
        val b = bitmapValue ?: return
        if (bRight <= bLeft || bBottom <= bTop) return
        canvas.drawBitmapScaled(b, bLeft.toFloat(), bTop.toFloat(), bRight.toFloat(), bBottom.toFloat())
    }
    override fun getConstantState(): Drawable.ConstantState = Stub.make("Landroid/graphics/drawable/Drawable\$ConstantState;", 2) as Drawable.ConstantState
}

open class Drawable {
    private var boundsValue: android.graphics.Rect = android.graphics.Rect()
    private var alphaValue: Int = 255
    private var stateValue: IntArray = IntArray(0)
    private var visibleValue: Boolean = true
    private var levelValue: Int = 0
    private var layoutDirValue: Int = 0
    private var callbackValue: android.graphics.drawable.Drawable.Callback? = null
    private var tintValue: Int = 0
    private var colorFilterValue: android.graphics.ColorFilter? = null
    private var tintListValue: android.content.res.ColorStateList? = null
    private var tintModeValue: android.graphics.PorterDuff.Mode = android.graphics.PorterDuff.Mode.SRC_IN
    private var changingConfigs: Int = 0
    private var autoMirrored: Boolean = false
    private var ditherValue: Boolean = false
    private var filterBitmapValue: Boolean = false
    private var hotspotX: Float = 0f
    private var hotspotY: Float = 0f
    private var hotspotBounds: android.graphics.Rect = android.graphics.Rect()
    private var themeValue: android.content.res.Resources.Theme? = null
    private var colorFilterColor: Int = 0
    private var colorFilterMode: android.graphics.PorterDuff.Mode? = null
    private var paddingValue: android.graphics.Rect = android.graphics.Rect()
    constructor()
    open fun invalidateSelf(): Unit { try { callbackValue?.invalidateDrawable(this) } catch (e: Throwable) { } }
    open fun setColorFilter(color: Int, mode: android.graphics.PorterDuff.Mode?) { colorFilterColor = color; colorFilterMode = mode; colorFilterValue = android.graphics.PorterDuffColorFilter(color, mode) }
    open fun setColorFilter(f: android.graphics.ColorFilter?) { colorFilterValue = f }
    open fun getColorFilterMode(): android.graphics.PorterDuff.Mode? = colorFilterMode
    open fun applyTheme(t: android.content.res.Resources.Theme) { themeValue = t }
    open fun canApplyTheme(): Boolean = themeValue != null
    open fun clearColorFilter(): Unit { colorFilterValue = null }
    open fun draw(landroidgraphicscanvas: android.graphics.Canvas): Unit { }
    open fun getAlpha(): Int = alphaValue
    open fun getBounds(): android.graphics.Rect = boundsValue
    open fun getChangingConfigurations(): Int = changingConfigs
    open fun getColorFilter(): android.graphics.ColorFilter? = colorFilterValue
    open fun getConstantState(): android.graphics.drawable.Drawable.ConstantState = Stub.make("Landroid/graphics/drawable/Drawable\$ConstantState;", 2) as android.graphics.drawable.Drawable.ConstantState
    open fun getCurrent(): android.graphics.drawable.Drawable = this
    open fun getDirtyBounds(): android.graphics.Rect = Stub.make("Landroid/graphics/Rect;", 2) as android.graphics.Rect
    open fun getIntrinsicHeight(): Int = -1
    open fun getIntrinsicWidth(): Int = -1
    open fun getLayoutDirection(): Int = layoutDirValue
    open fun getLevel(): Int = levelValue
    open fun getMinimumHeight(): Int { val ih = getIntrinsicHeight(); return if (ih > 0) ih else boundsValue.height() }
    open fun getMinimumWidth(): Int { val iw = getIntrinsicWidth(); return if (iw > 0) iw else boundsValue.width() }
    open fun getOpacity(): Int = -3
    open fun getOutline(landroidgraphicsoutline: android.graphics.Outline): Unit { }
    open fun getOpticalInsets(): android.graphics.Insets = android.graphics.Insets.NONE
    open fun getPadding(r: android.graphics.Rect): Boolean { r.set(paddingValue); return paddingValue.left != 0 || paddingValue.top != 0 || paddingValue.right != 0 || paddingValue.bottom != 0 }
    open fun getState(): IntArray = stateValue
    open fun getTransparentRegion(): android.graphics.Region = Stub.make("Landroid/graphics/Region;", 2) as android.graphics.Region
    open fun inflate(landroidcontentresresources: android.content.res.Resources, lorgxmlpullv1xmlpullparser: Any?, landroidutilattributeset: android.util.AttributeSet, landroidcontentresresourcestheme: android.content.res.Resources.Theme): Unit { }
    open fun isAutoMirrored(): Boolean = autoMirrored
    open fun isStateful(): Boolean = false
    open fun isVisible(): Boolean = visibleValue
    open fun jumpToCurrentState() { }
    open fun mutate(): android.graphics.drawable.Drawable = this
    open fun onBoundsChange(r: android.graphics.Rect) { }
    open fun onStateChange(state: IntArray): Boolean = false
    open fun onLevelChange(level: Int): Boolean = false
    open fun setAlpha(i: Int): Unit { alphaValue = i }
    open fun setAutoMirrored(z: Boolean) { autoMirrored = z }
    open fun setBounds(i: Int, i2: Int, i3: Int, i4: Int): Unit { boundsValue.set(i, i2, i3, i4) }
    open fun setBounds(landroidgraphicsrect: android.graphics.Rect): Unit { boundsValue.set(landroidgraphicsrect.left, landroidgraphicsrect.top, landroidgraphicsrect.right, landroidgraphicsrect.bottom) }
    open fun setCallback(landroidgraphicsdrawabledrawablecallback: android.graphics.drawable.Drawable.Callback): Unit { callbackValue = landroidgraphicsdrawabledrawablecallback }
    open fun setChangingConfigurations(i: Int) { changingConfigs = i }
    open fun setDither(z: Boolean) { ditherValue = z }
    open fun isDither(): Boolean = ditherValue
    open fun setFilterBitmap(z: Boolean) { filterBitmapValue = z }
    open fun isFilterBitmap(): Boolean = filterBitmapValue
    open fun setHotspot(x: Float, y: Float) { hotspotX = x; hotspotY = y }
    open fun getHotspotX(): Float = hotspotX
    open fun getHotspotY(): Float = hotspotY
    open fun setHotspotBounds(l: Int, t: Int, r: Int, b: Int) { hotspotBounds.set(l, t, r, b) }
    open fun getHotspotBounds(out: android.graphics.Rect) { out.set(hotspotBounds) }
    open fun setLayoutDirection(i: Int): Boolean { val ch = layoutDirValue != i; layoutDirValue = i; return ch }
    open fun setLevel(i: Int): Boolean { val ch = levelValue != i; levelValue = i; return ch }
    open fun setState(i: IntArray): Boolean { stateValue = i; return false }
    open fun setTint(i: Int) { tintValue = i }
    open fun getTint(): Int = tintValue
    open fun getTintList(): android.content.res.ColorStateList? = tintListValue
    open fun setTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): Unit { tintListValue = landroidcontentrescolorstatelist }
    open fun setTintMode(m: android.graphics.PorterDuff.Mode) { tintModeValue = m }
    open fun getTintMode(): android.graphics.PorterDuff.Mode? = tintModeValue
    open fun setVisible(z: Boolean, z2: Boolean): Boolean { val ch = visibleValue != z; visibleValue = z; return ch }

    companion object {
        @JvmField val EMPTY_STATE_SET: IntArray = IntArray(0)
        @JvmField val ENABLED_STATE_SET: IntArray = intArrayOf(16842910)
        @JvmField val FOCUSED_STATE_SET: IntArray = intArrayOf(16842908)
        @JvmField val PRESSED_STATE_SET: IntArray = intArrayOf(16842919)
        @JvmField val SELECTED_STATE_SET: IntArray = intArrayOf(16842913)
    }

    open class Callback {
        constructor()
        open fun invalidateDrawable(who: android.graphics.drawable.Drawable) { }
        open fun scheduleDrawable(who: android.graphics.drawable.Drawable, what: Runnable, whenMs: Long) { }
        open fun unscheduleDrawable(who: android.graphics.drawable.Drawable, what: Runnable) { }
    }

    open class ConstantState {
        constructor()
        private var changingConfigurationsValue: Int = 0
        open fun getChangingConfigurations(): Int = changingConfigurationsValue
        fun setChangingConfigurations(c: Int) { changingConfigurationsValue = c }
        open fun newDrawable(landroidcontentresresources: android.content.res.Resources): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
        open fun newDrawable(): android.graphics.drawable.Drawable = newDrawable(android.content.res.Resources())
    }
}

open class Icon {
    private var resIdValue: Int = 0
    private var resPkgValue: String = ""
    private var typeValue: Int = 0
    private var uriValue: android.net.Uri? = null
    constructor()
    constructor(type: Int) { typeValue = type }
    open fun getResId(): Int = resIdValue
    open fun getResPackage(): String = resPkgValue
    open fun getType(): Int = typeValue
    private var tintValue: Int = 0
    private var tintModeValue: android.graphics.PorterDuff.Mode = android.graphics.PorterDuff.Mode.SRC_IN
    open fun setTint(i: Int): android.graphics.drawable.Icon { tintValue = i; return this }
    open fun getTint(): Int = tintValue
    open fun setTintMode(m: android.graphics.PorterDuff.Mode): android.graphics.drawable.Icon { tintModeValue = m; return this }
    open fun setTintBlendMode(m: android.graphics.BlendMode): android.graphics.drawable.Icon { return this }
    open fun getUri(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    open fun loadDrawable(landroidcontentcontext: android.content.Context): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun setTintList(landroidcontentrescolorstatelist: android.content.res.ColorStateList): android.graphics.drawable.Icon = this
    companion object {
        @JvmStatic fun createWithAdaptiveBitmap(landroidgraphicsbitmap: android.graphics.Bitmap): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 3) as android.graphics.drawable.Icon
        @JvmStatic fun createWithAdaptiveBitmapContentUri(landroidneturi: android.net.Uri): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 3) as android.graphics.drawable.Icon
        @JvmStatic fun createWithBitmap(landroidgraphicsbitmap: android.graphics.Bitmap): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 3) as android.graphics.drawable.Icon
        @JvmStatic fun createWithContentUri(ljavalangstring: String): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 3) as android.graphics.drawable.Icon
        @JvmStatic fun createWithData(b: ByteArray, i: Int, i2: Int): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 3) as android.graphics.drawable.Icon
        @JvmStatic fun createWithResource(ljavalangstring: String, i: Int): android.graphics.drawable.Icon { val ic = Icon(2); ic.resPkgValue = ljavalangstring; ic.resIdValue = i; return ic }
        @JvmStatic fun createWithResource(context: android.content.Context?, resId: Int): android.graphics.drawable.Icon { val ic = Icon(2); ic.resPkgValue = context?.packageName ?: ""; ic.resIdValue = resId; return ic }
    }
}
