package android.widget

import andru.stub.Stub

open class EdgeEffect {
    private var distance: Float = 0f
    private var finished: Boolean = true
    private var colorValue: Int = 0
    private var widthValue: Int = 0
    private var heightValue: Int = 0
    private var absorbedVelocity: Int = 0
    private var released: Boolean = false
    constructor(context: android.content.Context?)
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?)
    open fun draw(canvas: android.graphics.Canvas?): Boolean = false
    open fun finish() { finished = true; distance = 0f; released = false }
    open fun getDistance(): Float = distance
    open fun isFinished(): Boolean = finished
    open fun onAbsorb(velocity: Int) { absorbedVelocity = velocity; finished = false; distance = 0f }
    open fun onPull(deltaDistance: Float) { onPull(deltaDistance, 0.5f) }
    open fun onPull(deltaDistance: Float, displacement: Float) { distance = (distance + deltaDistance).coerceIn(0f, 1f); finished = distance == 0f; released = false }
    open fun onPullDistance(deltaDistance: Float, displacement: Float): Float { val old = distance; onPull(deltaDistance, displacement); return distance - old }
    open fun onRelease() { released = true; finished = distance == 0f }
    open fun setColor(color: Int) { colorValue = color }
    open fun setSize(width: Int, height: Int) { widthValue = width; heightValue = height }
}

open class ListPopupWindow {
    constructor()
    open fun createDragToOpenListener(landroidviewview: android.view.View): android.view.View.OnTouchListener = Stub.make("Landroid/view/View\$OnTouchListener;", 2) as android.view.View.OnTouchListener
}

open class Magnifier {
    private var widthValue: Int = 100
    private var heightValue: Int = 100
    private var zoomValue: Float = 1.5f
    private var shown: Boolean = false
    private var xValue: Float = 0f
    private var yValue: Float = 0f
    private var clippingEnabled: Boolean = true
    private var cornerRadius: Float = 0f
    private var elevation: Float = 0f
    constructor(view: android.view.View)
    open fun dismiss() { shown = false }
    open fun getHeight(): Int = heightValue
    open fun getWidth(): Int = widthValue
    open fun setZoom(f: Float) { zoomValue = f }
    open fun getZoom(): Float = zoomValue
    open fun show(x: Float, y: Float) { shown = true; xValue = x; yValue = y }
    open fun show(x: Float, y: Float, sourceCenterX: Float, sourceCenterY: Float) { shown = true; xValue = x; yValue = y }
    open fun update() { }
    fun isShown(): Boolean = shown
    fun getX(): Float = xValue
    fun getY(): Float = yValue

    open class Builder {
        private val m: Magnifier
        constructor(view: android.view.View) { m = Magnifier(view) }
        open fun build(): android.widget.Magnifier = m
        open fun setClippingEnabled(z: Boolean): android.widget.Magnifier.Builder { m.clippingEnabled = z; return this }
        open fun setCornerRadius(f: Float): android.widget.Magnifier.Builder { m.cornerRadius = f; return this }
        open fun setElevation(f: Float): android.widget.Magnifier.Builder { m.elevation = f; return this }
        open fun setInitialZoom(f: Float): android.widget.Magnifier.Builder { m.zoomValue = f; return this }
        open fun setSize(i: Int, i2: Int): android.widget.Magnifier.Builder { m.widthValue = i; m.heightValue = i2; return this }
    }
}

open class OverScroller {
    private var startX: Int = 0; private var startY: Int = 0
    private var finalX: Int = 0; private var finalY: Int = 0
    private var currX: Int = 0; private var currY: Int = 0
    private var duration: Int = 0; private var startTime: Long = 0L
    private var finished: Boolean = true
    private var overScrolled: Boolean = false
    private var velocity: Float = 0f
    private var scrollMode: Int = 0
    constructor(context: android.content.Context?)
    constructor(context: android.content.Context?, interpolator: android.view.animation.Interpolator?)
    open fun abortAnimation() { finished = true; currX = finalX; currY = finalY; duration = 0 }
    open fun computeScrollOffset(): Boolean {
        if (finished) return false
        val elapsed = android.os.SystemClock.uptimeMillis() - startTime
        if (duration <= 0 || elapsed >= duration) { currX = finalX; currY = finalY; finished = true; return true }
        val t = elapsed.toFloat() / duration
        currX = (startX + ((finalX - startX) * t)).toInt()
        currY = (startY + ((finalY - startY) * t)).toInt()
        velocity = ((finalX - startX) / (duration / 1000f))
        return true
    }
    open fun fling(startX: Int, startY: Int, velocityX: Int, velocityY: Int, minX: Int, maxX: Int, minY: Int, maxY: Int) {
        this.startX = startX; this.startY = startY; currX = startX; currY = startY
        finalX = (startX + velocityX / 2).coerceIn(minX, maxX); finalY = (startY + velocityY / 2).coerceIn(minY, maxY)
        duration = 400; startTime = android.os.SystemClock.uptimeMillis(); finished = false; scrollMode = 2
    }
    open fun fling(startX: Int, startY: Int, velocityX: Int, velocityY: Int, minX: Int, maxX: Int, minY: Int, maxY: Int, overX: Int, overY: Int) = fling(startX, startY, velocityX, velocityY, minX, maxX, minY, maxY)
    open fun getCurrVelocity(): Float = velocity
    open fun getCurrX(): Int = currX
    open fun getCurrY(): Int = currY
    open fun getFinalX(): Int = finalX
    open fun getFinalY(): Int = finalY
    open fun isFinished(): Boolean = finished
    open fun isOverScrolled(): Boolean = overScrolled
    open fun notifyHorizontalEdgeReached(startX: Int, finalX: Int, overX: Int) { overScrolled = true; currX = startX; this.finalX = finalX; finished = false }
    open fun notifyVerticalEdgeReached(startY: Int, finalY: Int, overY: Int) { overScrolled = true; currY = startY; this.finalY = finalY; finished = false }
    open fun springBack(startX: Int, startY: Int, minX: Int, maxX: Int, minY: Int, maxY: Int): Boolean { overScrolled = false; finished = true; currX = finalX.coerceIn(minX, maxX); currY = finalY.coerceIn(minY, maxY); return true }
    open fun startScroll(startX: Int, startY: Int, dx: Int, dy: Int) { startScroll(startX, startY, dx, dy, 250) }
    open fun startScroll(startX: Int, startY: Int, dx: Int, dy: Int, duration: Int) {
        this.startX = startX; this.startY = startY; this.finalX = startX + dx; this.finalY = startY + dy
        currX = startX; currY = startY; this.duration = duration; startTime = android.os.SystemClock.uptimeMillis(); finished = false; scrollMode = 1
    }
}

open class PopupMenu {
    constructor()
    open fun getDragToOpenListener(): android.view.View.OnTouchListener = Stub.make("Landroid/view/View\$OnTouchListener;", 2) as android.view.View.OnTouchListener
}

open class PopupWindow {
    private var backgroundDrawable: android.graphics.drawable.Drawable? = null
    private var focusableValue: Boolean = false
    private var inputMethodModeValue: Int = 0
    private var overlapAnchorValue: Boolean = false
    private var windowLayoutTypeValue: Int = 0
    private var showing: Boolean = false
    private var anchorView: android.view.View? = null
    private var contentViewValue: android.view.View? = null
    private var widthValue: Int = 0
    private var heightValue: Int = 0
    constructor()
    constructor(contentView: android.view.View?) : this() { contentViewValue = contentView }
    constructor(contentView: android.view.View?, width: Int, height: Int) : this(contentView) { widthValue = width; heightValue = height }
    open fun getOverlapAnchor(): Boolean = overlapAnchorValue
    open fun getWindowLayoutType(): Int = windowLayoutTypeValue
    open fun setOverlapAnchor(z: Boolean) { overlapAnchorValue = z }
    open fun setWindowLayoutType(i: Int) { windowLayoutTypeValue = i }
    open fun setBackgroundDrawable(background: android.graphics.drawable.Drawable?) { backgroundDrawable = background }
    open fun getBackground(): android.graphics.drawable.Drawable? = backgroundDrawable
    open fun setFocusable(focusable: Boolean) { focusableValue = focusable }
    open fun isFocusable(): Boolean = focusableValue
    open fun setInputMethodMode(mode: Int) { inputMethodModeValue = mode }
    open fun getInputMethodMode(): Int = inputMethodModeValue
    open fun showAsDropDown(anchor: android.view.View, xoff: Int, yoff: Int, gravity: Int) { anchorView = anchor; showing = true }
    open fun showAsDropDown(anchor: android.view.View?) { anchorView = anchor; showing = true }
    open fun dismiss() { showing = false; try { onDismissListenerValue?.onDismiss() } catch (e: Throwable) { } }
    open fun isShowing(): Boolean = showing
    private var onDismissListenerValue: OnDismissListener? = null
    open fun setOnDismissListener(listener: OnDismissListener?) { onDismissListenerValue = listener }
    open interface OnDismissListener { fun onDismiss() }
}

open class RemoteViews {
    private var packageName: String = ""
    private var layoutId: Int = 0
    internal val actions = ArrayList<String>()
    constructor(packageName: String?, layoutId: Int) { this.packageName = packageName ?: ""; this.layoutId = layoutId }
    open fun addView(viewId: Int, nested: android.widget.RemoteViews?) { actions.add("addView:" + viewId) }
    open fun clone(): android.widget.RemoteViews { val r = RemoteViews(packageName, layoutId); r.actions.addAll(actions); return r }
    open fun removeAllViews(viewId: Int) { actions.add("removeAllViews:" + viewId) }
    open fun setBoolean(viewId: Int, methodName: String?, value: Boolean) { actions.add("setBoolean:" + viewId + ":" + methodName + ":" + value) }
    open fun setChronometerCountDown(viewId: Int, countDown: Boolean) { actions.add("setChronometerCountDown:" + viewId + ":" + countDown) }
    open fun setContentDescription(viewId: Int, contentDescription: CharSequence?) { actions.add("setContentDescription:" + viewId + ":" + contentDescription) }
    open fun setImageViewBitmap(viewId: Int, bitmap: android.graphics.Bitmap?) { actions.add("setImageViewBitmap:" + viewId) }
    open fun setLong(viewId: Int, methodName: String?, value: Long) { actions.add("setLong:" + viewId + ":" + methodName + ":" + value) }
    open fun setOnClickPendingIntent(viewId: Int, pendingIntent: android.app.PendingIntent?) { actions.add("setOnClickPendingIntent:" + viewId) }
    open fun setTextViewText(viewId: Int, text: CharSequence?) { actions.add("setTextViewText:" + viewId + ":" + text) }
    open fun setTextViewTextSize(viewId: Int, units: Int, size: Float) { actions.add("setTextViewTextSize:" + viewId + ":" + units + ":" + size) }
    open fun setViewPadding(viewId: Int, left: Int, top: Int, right: Int, bottom: Int) { actions.add("setViewPadding:" + viewId) }
    open fun setViewVisibility(viewId: Int, visibility: Int) { actions.add("setViewVisibility:" + viewId + ":" + visibility) }
}

open class ShareActionProvider {
    private var historyFileName: String? = null
    private var shareIntentValue: android.content.Intent? = null
    constructor(context: android.content.Context?)
    open fun setShareHistoryFileName(name: String?) { historyFileName = name }
    open fun getShareHistoryFileName(): String? = historyFileName
    open fun setShareIntent(intent: android.content.Intent?) { shareIntentValue = intent }
    open fun getShareIntent(): android.content.Intent? = shareIntentValue
}

