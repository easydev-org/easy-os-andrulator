package android.view

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.os.IBinder

interface Renderer {
    fun draw(c: Canvas, p: Paint)
}

open class ContextMenu {
    interface ContextMenuInfo
}

open class AbsSavedState : android.os.Parcelable {
    @JvmField protected var superStateValue: android.os.Parcelable? = null
    constructor() { superStateValue = EMPTY_STATE }
    constructor(source: android.os.Parcel?) { superStateValue = EMPTY_STATE }
    constructor(superState: android.os.Parcelable?) {
        if (superState == null) throw IllegalArgumentException("superState must not be null")
        this.superStateValue = if (superState === EMPTY_STATE) null else superState
    }
    open fun getSuperState(): android.os.Parcelable? = superStateValue
    override fun describeContents(): Int = 0
    override fun writeToParcel(dest: android.os.Parcel, flags: Int) {
        dest.writeValue(superStateValue)
    }
    companion object {
        @JvmField val CREATOR: android.os.Parcelable.Creator<AbsSavedState>? = null
        @JvmField val EMPTY_STATE: android.os.Parcelable = object : android.os.Parcelable {
            override fun describeContents(): Int = 0
            override fun writeToParcel(dest: android.os.Parcel, flags: Int) { dest.writeValue(null) }
        }
    }
}

open class View {
    // fixedWidth/fixedHeight: explicit constructor dimensions used by onMeasure
    // (0 = none). getWidth()/getHeight() report the laid-out size for framework
    // and androidx views (RecyclerView/LinearLayoutManager depend on it); app
    // defined views keep the legacy fixed-dimension semantics so Compose's
    // layout state machine is unaffected.
    var fixedWidth: Int = 0
    var fixedHeight: Int = 0
    internal var laidWidth: Int = 0
    internal var laidHeight: Int = 0
    // Only RecyclerView-dependent views need laid-out dimensions here;
    // other android/androidx views (Compose, AppCompat, widgets) keep the
    // legacy semantics or their existing baselines regress.
    private fun reportLaidOutSize(): Boolean {
        val n = this.javaClass.name
        return n.startsWith("androidx.recyclerview.") || n.contains("RecyclerView")
    }
    open fun getWidth(): Int = if (laidWidth > 0 && reportLaidOutSize()) laidWidth else fixedWidth
    open fun getHeight(): Int = if (laidHeight > 0 && reportLaidOutSize()) laidHeight else fixedHeight
    var content: Renderer? = null
    var handle: Long = 0
    var x: Int = 0
    var y: Int = 0
    var translationXValue: Float = 0f
    var translationYValue: Float = 0f
    var scaleXValue: Float = 1f
    var scaleYValue: Float = 1f
    var rotationValue: Float = 0f
    var rotationXValue: Float = 0f
    var rotationYValue: Float = 0f
    var pivotXValue: Float = 0f
    var pivotYValue: Float = 0f
    var tooltipTextValue: CharSequence? = null
    private var tooltipTextValueAny: Any? = null
    private var importantForAccessibilityValue: Int = 0
    private var layoutDirectionValue: Int = 0
    private var defaultFocusHighlightEnabledValue: Boolean = true
    private var baselineValue: Int = -1
    private var editModeValue: Boolean = false
    private var stateList: IntArray = IntArray(0)
    private var cameraDistanceValue: Float = 0f
    private var textAlignmentValueStored: Int = 0
    var clipToOutlineValue: Boolean = false
    var screenReaderFocusableValue: Boolean = false
    var forceDarkAllowedValue: Boolean = true
    var backgroundValue: android.graphics.drawable.Drawable? = null
    var contentDescriptionValue: CharSequence? = null
    var stateDescriptionValue: CharSequence? = null
    var accessibilityDelegateValue: AccessibilityDelegate? = null
    var elevationValue: Float = 0f
    private var fitsSystemWindowsValue: Boolean = false
    private var activatedValue: Boolean = false
    private var overScrollModeValue: Int = 1
    private var systemUiVisibilityValue: Int = 0
    private var importantForAutofillValue: Int = 0
    private var foregroundValue: android.graphics.drawable.Drawable? = null
    private var saveEnabledValue: Boolean = true
    private var clipBoundsValue: android.graphics.Rect? = null
    private var pointerIconValue: android.view.PointerIcon? = null
    private var onApplyWindowInsetsListener: OnApplyWindowInsetsListener? = null
    private var layoutTimeValue: Long = 0L
    private var outlineProviderValue: ViewOutlineProvider? = ViewOutlineProvider.BACKGROUND
    private var willNotDrawValue: Boolean = false
    private var dragListenerValue: OnDragListener? = null
    private var insetsAnimCallback: android.view.WindowInsetsAnimation.Callback? = null
    private var accessibilityPaneTitleValue: CharSequence? = null
    private var accessibilityHeadingValue: Boolean = false
    private var accessibilityLiveRegionValue: Int = 0
    private var accessibilityDelegate2Value: Any? = null
    private var translationCallbackValue: android.view.translation.ViewTranslationCallback? = null
    private var contentCaptureSessionValue: android.view.contentcapture.ContentCaptureSession? = null
    private var windowInsetsControllerValue: WindowInsetsController? = null
    private var windowRecomposerValue: Any? = null
    private var animationMatrixValue: android.graphics.Matrix? = null
    private var nestedScrollingEnabledValue: Boolean = false
    private var contextClickableValue: Boolean = false
    private var opaqueValue: Boolean = false
    private var clipChildrenValue: Boolean = true
    private var childrenDrawingOrderEnabledValue: Boolean = false
    private var drawingCacheEnabledValue: Boolean = false
    private var layerTypeValue: Int = 0
    private var backgroundTintModeValue: android.graphics.PorterDuff.Mode? = null
    private var scrollIndicatorsValue: Int = 0
    private var autofillHintsValue: Array<String?>? = null
    private var keyboardNavigationClusterValue: Boolean = false
    private var textDirectionValue: Int = 0
    private var hapticFeedbackEnabledValue: Boolean = true
    private var soundEffectsEnabledValue: Boolean = true
    private var verticalScrollBarEnabledValue: Boolean = true
    private var horizontalScrollBarEnabledValue: Boolean = true
    private var scrollBarShownValue: Boolean = false
    private var scrollBarShownDelay: Int = -1
    private var scrollBarShownInvalidate: Boolean = false
    private var layoutBoundsShown: Boolean = false
    private var structurePopulated: Boolean = false
    private var autofillStructurePopulated: Boolean = false
    private var contextMenuCreated: Boolean = false
    private var animationRunning: Boolean = false
    private var animationStartCalled: Boolean = false
    private var animationEndCalled: Boolean = false
    private var visibilityAggregatedValue: Boolean = false
    private var scrollContainerValue: Boolean = false
    private var genericMotionListener: Any? = null
    private var hoverListener: Any? = null
    private var scrollChangeListener: Any? = null
    private var systemGestureExclusionRectsValue: MutableList<android.graphics.Rect> = ArrayList()
    private var autoHandwritingEnabledValue: Boolean = true
    private var handwritingBoundsOffsetsValue: FloatArray = floatArrayOf(0f, 0f, 0f, 0f)
    private var handwritingDelegateFlagsValue: Int = 0
    private var importantForContentCaptureValue: Int = 0
    private var scrollbarFadingEnabledValue: Boolean = true
    private var fadingEdgeLengthValue: Int = 0
    private var verticalFadingEdgeEnabledValue: Boolean = false
    private var horizontalFadingEdgeEnabledValue: Boolean = false
    private var outlineAmbientShadowColorValue: Int = 0
    private var outlineSpotShadowColorValue: Int = 0
    private var requestedFrameRateValue: Float = 0f
    private var unhandledKeyListeners = ArrayList<View.OnUnhandledKeyEventListener?>()
    private var defaultFocusHighlightEnabled2Value: Boolean = true
    private var renderEffectValue: android.graphics.RenderEffect? = null
    private var windowInsetsAnimationCallback2Value: Any? = null
    private var scrollBarDefaultDelayValue: Int = 0
    private var scrollBarFadingValue: Boolean = false
    private var scrollBarSizeValue: Int = 0
    private var scrollBarStyleValue: Int = 0
    private var windowIdValue: Int = 0
    private var accessibilityNodeProviderValue: android.view.accessibility.AccessibilityNodeProvider? = null
    private var outlineInvalidated: Boolean = false
    private var hardwareAcceleratedValue: Boolean = false
    private var lastFocusDirection: Int = 0
    private var lastFocusRect: android.graphics.Rect? = null
    private var lastKeyDownCode: Int = -1
    private var lastKeyUpCode: Int = -1
    private var lastVisibilityChangedView: View? = null
    private var lastVisibilityChangedValue: Int = 0
    private var lastWindowVisibility: Int = 0
    private var lastWindowFocus: Boolean = false
    private var lastConfiguration: android.content.res.Configuration? = null
    private var lastInsets: android.view.WindowInsets? = null
    private var disallowIntercept: Boolean = false
    private var savedAttributeDataCount: Int = 0
    private var lastAccessibilityEventType: Int = -1
    private var accessibilityEventCount: Int = 0
    private var lastAccessibilityAction: Int = -1
    private var scrollBarHandler: Runnable? = null
    private var scrollBarShown: Boolean = false
    private var scrollBarFadingEnabledValue2: Boolean = true
    private var stateListAnimatorTyped: android.animation.StateListAnimator? = null
    internal var disappearingViewsLast: Boolean = false
    var lastTouchEvent: android.view.MotionEvent? = null
    fun getElevation(): Float = elevationValue
    fun setElevation(v: Float) { elevationValue = v; invalidate() }
    fun getTranslationZ(): Float = elevationValue
    fun setTranslationZ(v: Float) { elevationValue = v }
    fun setTranslationX(v: Float) { translationXValue = v; invalidate() }
    fun setTranslationY(v: Float) { translationYValue = v; invalidate() }
    fun getTranslationX(): Float = translationXValue
    fun getTranslationY(): Float = translationYValue
    fun getFitsSystemWindows(): Boolean = fitsSystemWindowsValue
    fun setFitsSystemWindows(b: Boolean) { fitsSystemWindowsValue = b }
    fun setActivated(b: Boolean) { activatedValue = b; refreshDrawableState(); invalidate() }
    fun isActivated(): Boolean = activatedValue
    fun getOverScrollMode(): Int = overScrollModeValue
    fun getSystemUiVisibility(): Int = systemUiVisibilityValue
    fun getImportantForAutofill(): Int = importantForAutofillValue
    fun setImportantForAutofill(mode: Int) { importantForAutofillValue = mode }
    open fun getBaseline(): Int = baselineValue
    fun getMeasuredState(): Int = (measuredWidth and 0xFF000000.toInt()) shr 16 or (measuredHeight and 0xFF000000.toInt())
    fun isLaidOut(): Boolean = layoutTimeValue != 0L || right > left || bottom > top
    fun isShowingLayoutBounds(): Boolean = layoutBoundsShown
    fun setShowingLayoutBounds(b: Boolean) { layoutBoundsShown = b }
    // Our renderer draws into a software framebuffer: report no hardware
    // acceleration so views take the software draw path (matches Canvas).
    fun isHardwareAccelerated(): Boolean = hardwareAcceleratedValue
    fun setHardwareAccelerated(b: Boolean) { hardwareAcceleratedValue = b }
    fun getAccessibilityDelegate(): AccessibilityDelegate? = accessibilityDelegateValue
    fun getForeground(): android.graphics.drawable.Drawable? = foregroundValue
    fun getStateListAnimator(): android.animation.StateListAnimator? = stateListAnimatorTyped
    fun setSaveEnabled(b: Boolean) { saveEnabledValue = b }
    fun isSaveEnabled(): Boolean = saveEnabledValue
    fun setClipBounds(r: android.graphics.Rect?) { clipBoundsValue = if (r != null) android.graphics.Rect(r) else null }
    fun getClipBounds(): android.graphics.Rect? = clipBoundsValue?.let { android.graphics.Rect(it) }
    fun setPointerIcon(icon: android.view.PointerIcon?) { pointerIconValue = icon }
    fun getPointerIcon(): android.view.PointerIcon? = pointerIconValue
    fun postInvalidateOnAnimation() { invalidate() }
    fun getX(): Float = left.toFloat() + translationXValue
    fun getY(): Float = top.toFloat() + translationYValue
    fun getDrawingTime(): Long = android.view.Choreographer.getFrameTimeNanos() / 1000000L
    fun getClipToOutline(): Boolean = clipToOutlineValue
    fun setClipToOutline(v: Boolean) { clipToOutlineValue = v; invalidateOutline() }
    fun isInEditMode(): Boolean = editModeValue
    fun setScreenReaderFocusable(v: Boolean) { screenReaderFocusableValue = v }
    fun isScreenReaderFocusable(): Boolean = screenReaderFocusableValue
    fun setForceDarkAllowed(v: Boolean) { forceDarkAllowedValue = v }
    fun isForceDarkAllowed(): Boolean = forceDarkAllowedValue
    fun setStateDescription(d: CharSequence?) { stateDescriptionValue = d }
    fun getStateDescription(): CharSequence? = stateDescriptionValue
    fun setAccessibilityPaneTitle(t: CharSequence?) { accessibilityPaneTitleValue = t }
    fun getAccessibilityPaneTitle(): CharSequence? = accessibilityPaneTitleValue
    fun isAccessibilityHeading(): Boolean = accessibilityHeadingValue
    fun setAccessibilityHeading(b: Boolean) { accessibilityHeadingValue = b }
    fun getAccessibilityLiveRegion(): Int = accessibilityLiveRegionValue
    fun getImportantForAccessibility(): Int = importantForAccessibilityValue
    fun offsetTopAndBottom(dy: Int) { top += dy; bottom += dy; y = top; if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom) }
    fun offsetLeftAndRight(dx: Int) { left += dx; right += dx; x = left; if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom) }
    fun setViewTranslationCallback(cb: android.view.translation.ViewTranslationCallback?) { translationCallbackValue = cb }
    fun clearViewTranslationCallback() { translationCallbackValue = null }
    fun getContentCaptureSession(): android.view.contentcapture.ContentCaptureSession? = contentCaptureSessionValue
    fun saveAttributeDataForStyleable(context: Context?, styleable: IntArray?, attrs: android.util.AttributeSet?, ta: android.content.res.TypedArray?, defStyleAttr: Int, defStyleRes: Int) { savedAttributeDataCount += 1 }
    fun getWindowInsetsController(): WindowInsetsController? = windowInsetsControllerValue
    fun getDisplay(): android.view.Display = android.view.Display()
    var left: Int = 0
    var top: Int = 0
    var right: Int = 0
    var bottom: Int = 0
    var visibilityValue: Int = 0
    var visible: Boolean
        get() = visibilityValue == 0
        set(v) { visibilityValue = if (v) 0 else 8 }
    var tag: String = ""
    var children = ArrayList<View>()
    var measuredWidth: Int = 0
    var measuredHeight: Int = 0
    internal var mPaddingLeft: Int = 0
    internal var mPaddingTop: Int = 0
    internal var mPaddingRight: Int = 0
    internal var mPaddingBottom: Int = 0
    private var mAlpha: Float = 1.0f
    private var mLayoutParams: ViewGroup.LayoutParams? = null
    var parentRef: ViewParent? = null
    var context: Context? = null
    open fun getResources(): android.content.res.Resources? = context?.resources
    private var handlerValue: android.os.Handler? = null
    private var autofillIdValue: android.view.autofill.AutofillId? = null
    open fun getAutofillId(): android.view.autofill.AutofillId {
        var a = autofillIdValue
        if (a == null) { a = android.view.autofill.AutofillId(); autofillIdValue = a }
        return a
    }
    open fun setAutofillId(id: android.view.autofill.AutofillId?, viewId: Int) { if (id != null) autofillIdValue = id }
    open fun getHandler(): android.os.Handler? {
        var h = handlerValue
        if (h == null) { h = android.os.Handler(android.os.Looper.getMainLooper()); handlerValue = h }
        return h
    }
    open fun getPackageName(): String = context?.packageName ?: "app.hello"
    var attached: Boolean = false
    private var vto: ViewTreeObserver? = null
    private var attachListeners: ArrayList<OnAttachStateChangeListener> = ArrayList()
    private var touchListener: OnTouchListener? = null
    private var onClickListener: OnClickListener? = null
    private var onLongClickListener: OnLongClickListener? = null
    private var keyListener: OnKeyListener? = null
    private var mBackgroundColor: Int = 0
    var mPrivateFlags: Int = 0
    private var clickable: Boolean = false
    private var enabled: Boolean = true
    private var pressed: Boolean = false
    private var selected: Boolean = false
    private var focused: Boolean = false
    private var touchDownX: Float = 0f
    private var touchDownY: Float = 0f
    private var touchSlop: Float = 8f
    private var layoutRequested: Boolean = true
    private var invalidated: Boolean = true
    private var focusChangeListener: OnFocusChangeListener? = null
    private val layoutChangeListeners: ArrayList<OnLayoutChangeListener> = ArrayList()
    private var minWidthValue: Int = 0
    private var minHeightValue: Int = 0
    private var mScrollX: Int = 0
    private var focusableValue: Boolean = false
    private var isFocusableInTouchModeValue: Boolean = false
    private var hoveredValue: Boolean = false
    private var textAlignmentValue: Int = 0
    private var duplicateParentStateValue: Boolean = false
    private var backgroundTintListValue: android.content.res.ColorStateList? = null
    private var keepScreenOnValue: Boolean = false
    private var transitionNameValue: String? = null
    private var onCreateContextMenuListenerValue: View.OnCreateContextMenuListener? = null
    private var startAnimationValue: android.view.animation.Animation? = null
    private var mScrollY: Int = 0

    constructor() {
        initHandle(0, 0)
    }
    constructor(width: Int, height: Int) {
        this.fixedWidth = width
        this.fixedHeight = height
        this.laidWidth = width
        this.laidHeight = height
        initHandle(width, height)
    }
    constructor(context: Context?) : this() {
        this.context = context
    }
    constructor(context: Context?, attrs: android.util.AttributeSet?) : this(context) {
        // Android reads android:id while constructing the View; widgets such as
        // FragmentContainerView inspect getId() inside their own constructor.
        val id = try { attrs?.getIdAttributeResourceValue(-1) ?: -1 } catch (e: Throwable) { -1 }
        if (id != -1) mId = id
    }
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int) : this(context, attrs)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int, defStyleRes: Int) : this(context, attrs, defStyleAttr)

    private fun initHandle(w: Int, h: Int) {
        handle = nativeCreateView(w, h)
    }

    external fun nativeCreateView(width: Int, height: Int): Long
    external fun nativeRenderView(handle: Long): Int
    external fun nativeSetFrame(handle: Long, left: Int, top: Int, right: Int, bottom: Int)
    external fun nativeSetColor(handle: Long, color: Int)

    fun bind(r: Renderer) { content = r }

    open fun onViewAdded(child: View) { }
    open fun onViewRemoved(child: View) { }
    open fun addView(v: View) {
        // Guard against self-add / ancestor cycles (e.g. <merge> inflation
        // returning the parent which the caller then adds to itself): a cycle
        // makes findViewById recurse until the VM call-depth limit.
        if (v === this) return
        var p: ViewParent? = this.parentRef
        while (p != null) {
            if (p === v) return
            p = (p as? View)?.parentRef
        }
        children.add(v)
        v.parentRef = this as? ViewParent
        try { onViewAdded(v) } catch (e: Throwable) { }
        if (attached) v.setAttachedRecursive(true)
    }
    open fun addView(v: View, params: ViewGroup.LayoutParams?) {
        v.setLayoutParams(params)
        addView(v)
    }
    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?): Boolean {
        v.setLayoutParams(params)
        if (index < 0 || index >= children.size) children.add(v) else addAt(index, v)
        v.parentRef = this as? ViewParent
        return true
    }
    private fun addAt(index: Int, v: View) {
        val old = ArrayList<View>()
        for (c in children) old.add(c)
        children.clear()
        for (i in 0..old.size) {
            if (i == index) children.add(v)
            if (i < old.size) children.add(old.get(i))
        }
    }
    open fun removeAllViews() {
        for (c in children) { c.parentRef = null }
        children.clear()
    }
    open fun removeView(v: View) {
        val idx = children.indexOf(v)
        if (idx >= 0) { children.removeAt(idx); v.parentRef = null; try { onViewRemoved(v) } catch (e: Throwable) { }; v.setAttachedRecursive(false) }
    }
    open fun getChildCount(): Int = children.size
    open fun getChildAt(i: Int): View? = if (i >= 0 && i < children.size) children.get(i) else null
    open fun indexOfChild(v: View): Int = children.indexOf(v)
    open fun setParent(p: ViewParent) { parentRef = p }
    open fun requestLayout() {
        layoutRequested = true
        if (parentRef != null) parentRef?.requestLayout()
    }
    open fun isLayoutRequested(): Boolean = layoutRequested
    open fun requestDisallowInterceptTouchEvent(disallowIntercept: Boolean) { this.disallowIntercept = disallowIntercept }
    open fun forceLayout() { layoutRequested = true }
    open fun invalidate() { invalidated = true }
    /** API 29+: map of attribute resource id -> source resource id (never null). */
    open fun getAttributeSourceResourceMap(): Map<Int, Int> = HashMap()
    open fun invalidateOutline() { outlineInvalidated = true }
    open fun requestFocus(): Boolean = requestFocus(0, null)
    open fun requestFocus(direction: Int, previouslyFocusedRect: android.graphics.Rect?): Boolean {
        if (!isFocusable() || !isEnabled()) return false
        val p = parentRef
        if (p is ViewGroup) p.requestChildFocus(this, this)
        focused = true
        lastFocusDirection = direction
        lastFocusRect = previouslyFocusedRect?.let { android.graphics.Rect(it) }
        refreshDrawableState()
        return true
    }
    open fun clearFocus() {
        if (focused) {
            focused = false
            lastFocusDirection = 0
            refreshDrawableState()
            clearFocusInternal()
        }
    }
    /** Overridable hook: subclasses notify parents that focus was cleared. */
    open fun clearFocusInternal() { (parentRef as? ViewGroup)?.clearChildFocus(this) }
    open fun setLayoutParams(p: ViewGroup.LayoutParams?) { mLayoutParams = p }
    open fun getLayoutParams(): ViewGroup.LayoutParams? = mLayoutParams
    open fun getLocationInWindow(outLocation: IntArray) { outLocation[0] = x; outLocation[1] = y }
    open fun transformMatrixToGlobal(matrix: android.graphics.Matrix?) {
        if (matrix == null) return
        // Map this view's local coordinates to window coordinates: apply the
        // accumulated translation of this view and its ancestors.
        var ox = 0f; var oy = 0f
        var v: View? = this
        while (v != null) {
            ox += v.left + v.translationXValue
            oy += v.top + v.translationYValue
            v = v.parentRef as? View
        }
        matrix.postTranslate(ox, oy)
    }
    open fun transformMatrixToLocal(matrix: android.graphics.Matrix?) {
        if (matrix == null) return
        var ox = 0f; var oy = 0f
        var v: View? = this
        while (v != null) {
            ox += v.left + v.translationXValue
            oy += v.top + v.translationYValue
            v = v.parentRef as? View
        }
        matrix.postTranslate(-ox, -oy)
    }
    internal var windowVisibilityValue: Int = 0
    open fun getWindowVisibility(): Int = windowVisibilityValue
    open fun setWindowVisibility(v: Int) { windowVisibilityValue = v }
    open fun getWindowId(): Int = windowIdValue
    open fun getLocationOnScreen(outLocation: IntArray) { outLocation[0] = x; outLocation[1] = y }
    open fun getPaddingLeft(): Int = mPaddingLeft
    open fun getPaddingTop(): Int = mPaddingTop
    open fun getPaddingRight(): Int = mPaddingRight
    open fun getPaddingBottom(): Int = mPaddingBottom
    open fun setPadding(l: Int, t: Int, r: Int, b: Int) {
        mPaddingLeft = l; mPaddingTop = t; mPaddingRight = r; mPaddingBottom = b
    }
    open fun isAttachedToWindow(): Boolean = attached
    // Like Android's View.getWindowToken() (mAttachInfo.mWindowToken), the token
    // is non-null once the view is attached to a window. ViewPager.populate()
    // and other widgets bail out early when it is null.
    private var windowTokenValue: IBinder? = null
    open fun getWindowToken(): IBinder? {
        if (!attached) return null
        var t = windowTokenValue
        if (t == null) { t = android.os.Binder(); windowTokenValue = t }
        return t
    }
    open fun getApplicationWindowToken(): IBinder? = getWindowToken()
    open fun addOnLayoutChangeListener(l: OnLayoutChangeListener?) { if (l != null) layoutChangeListeners.add(l) }
    open fun removeOnLayoutChangeListener(l: OnLayoutChangeListener?) { layoutChangeListeners.remove(l) }
    open fun getSuggestedMinimumWidth(): Int = maxOf(minWidthValue, 0)
    open fun getSuggestedMinimumHeight(): Int = maxOf(minHeightValue, 0)
    open fun addOnAttachStateChangeListener(l: OnAttachStateChangeListener) { attachListeners.add(l) }
    open fun removeOnAttachStateChangeListener(l: OnAttachStateChangeListener) { attachListeners.remove(l) }
    open fun setOnTouchListener(l: OnTouchListener) { touchListener = l }
    open fun getViewTreeObserver(): ViewTreeObserver {
        // Attached views share the root view's ViewTreeObserver (as on Android
        // via View.mAttachInfo.mTreeObserver), so a listener added on a child
        // (e.g. a Fragment's view in onViewCreated) is dispatched by the
        // window traversal's root observer.
        var r: View = this
        var guard = 0
        while (r.parentRef is View && guard < 256) { r = r.parentRef as View; guard++ }
        if (r !== this) return r.getViewTreeObserver()
        if (vto == null) vto = ViewTreeObserver()
        return vto!!
    }
    internal fun consumeLayoutRequest(): Boolean { val r = layoutRequested; layoutRequested = false; return r }
    internal fun consumeInvalidated(): Boolean { val r = invalidated; invalidated = false; return r }
    internal fun clearLayoutRequestedRecursive() {
        layoutRequested = false
        for (c in children) c.clearLayoutRequestedRecursive()
    }
    internal fun clearDirtyRecursive() {
        // layoutRequested is cleared before measure/layout dispatch (see
        // ViewRootImpl.performTraversals); do not clear it here or a
        // requestLayout() issued from a pre-draw listener is lost.
        invalidated = false
        for (c in children) c.clearDirtyRecursive()
    }
    open fun isDirty(): Boolean = invalidated
    open fun markDirty() { invalidated = true }
    open fun getUniqueDrawingId(): Long = handle
    @JvmField var mId: Int = -1
    open fun setId(id: Int) { mId = id }
    open fun getId(): Int = mId
    @Suppress("UNCHECKED_CAST")
    open fun <T : View> findViewById(id: Int): T? {
        if (mId == id) return this as T
        for (c in children) {
            val f = c.findViewById<View>(id)
            if (f != null) return f as T
        }
        return null
    }
    @Suppress("UNCHECKED_CAST")
    open fun <T : View> requireViewById(id: Int): T {
        val v = findViewById<T>(id)
        if (v == null) throw IllegalArgumentException("ID does not reference a View inside this View")
        return v
    }
    open fun findViewWithTag(tag: Any?): View? {
        if (mTag == tag) return this
        for (c in children) { val f = c.findViewWithTag(tag); if (f != null) return f }
        return null
    }
    open fun getWindowRecomposer(): Any? = windowRecomposerValue
    internal fun setAttachedRecursive(v: Boolean) {
        attached = v
        if (v) onAttachedToWindow() else onDetachedFromWindow()
        for (c in children) c.setAttachedRecursive(v)
    }
    private var mTags: HashMap<Int, Any?> = HashMap()
    private var mTag: Any? = null
    open fun hasTransientState(): Boolean = false
    open fun getTag(): Any? = mTag
    open fun setTag(tag: Any?) { mTag = tag }
    open fun getTag(key: Int): Any? = mTags.get(key)
    open fun setTag(key: Int, tag: Any?) { mTags.put(key, tag) }
    open fun getParent(): ViewParent? = parentRef
    open fun getRootView(): View { var v: View = this; while (v.parentRef is View) v = v.parentRef as View; return v }
    // Like Android: a Runnable posted to a detached view is queued until the
    // view is attached; widgets often post after layout so their sibling/child
    // references are assigned (e.g. RecyclerViewFastScroller.b()).
    private var pendingPosts: ArrayList<Runnable>? = null
    open fun post(action: Runnable): Boolean {
        // Like Android, posted Runnables run on the main Looper (next message),
        // not synchronously: widgets post work that assumes the view has been
        // attached and laid out (e.g. CoordinatorLayout resolves child Behavior
        // from LayoutParams during the first measure).
        if (attached) {
            try { return android.os.Handler(android.os.Looper.getMainLooper()).post(action) } catch (e: Throwable) { action.run(); return true }
        }
        var l = pendingPosts
        if (l == null) { l = ArrayList(); pendingPosts = l }
        l.add(action)
        return true
    }
    open fun postDelayed(action: Runnable, delayMillis: Long): Boolean = post(action)
    open fun postOnAnimation(action: Runnable) { post(action) }
    open fun removeCallbacks(action: Runnable): Boolean {
        val posts = pendingPosts ?: return false
        val before = posts.size
        posts.remove(action)
        return posts.size != before
    }
    open fun requestApplyInsets() { }
    open fun getWindowVisibleDisplayFrame(outRect: android.graphics.Rect) { outRect.set(0, 0, android.util.DisplayInfo.width(), android.util.DisplayInfo.height()) }
    open fun getRootWindowInsets(): android.view.WindowInsets = android.view.WindowInsets()
    open fun getWindowInsets(): android.view.WindowInsets = android.view.WindowInsets()
    open fun onApplyWindowInsets(insets: android.view.WindowInsets): android.view.WindowInsets { lastInsets = insets; return insets }
    open fun dispatchApplyWindowInsets(insets: android.view.WindowInsets): android.view.WindowInsets {
        val l = onApplyWindowInsetsListener
        if (l != null) {
            val r = l.onApplyWindowInsets(this, insets)
            if (r is android.view.WindowInsets) return r
        }
        return onApplyWindowInsets(insets)
    }
    open fun getGlobalVisibleRect(outRect: android.graphics.Rect): Boolean { outRect.set(left, top, right, bottom); return true }
    open fun getDrawingRect(outRect: android.graphics.Rect) { outRect.set(left, top, right, bottom) }
    open fun setFocusable(b: Boolean) { focusableValue = b }
    open fun setFocusable(focusable: Int) { focusableValue = focusable != 0 }
    open fun setFocusableInTouchMode(b: Boolean) { focusableValue = b }
    open fun isFocusable(): Boolean = focusableValue
    open fun hasFocusable(): Boolean = focusableValue && (visibilityValue == 0 || isFocusableInTouchModeValue)
    open fun isHovered(): Boolean = hoveredValue
    open fun getWindowSystemUiVisibility(): Int = systemUiVisibilityValue
    open fun getTextAlignment(): Int = textAlignmentValue
    open fun isDuplicateParentStateEnabled(): Boolean = duplicateParentStateValue
    open fun setDuplicateParentStateEnabled(enabled: Boolean) { duplicateParentStateValue = enabled }
    open fun setBackgroundTintList(tint: android.content.res.ColorStateList?) { backgroundTintListValue = tint }
    open fun getBackgroundTintList(): android.content.res.ColorStateList? = backgroundTintListValue
    open fun setBackgroundTintMode(mode: android.graphics.PorterDuff.Mode?) { backgroundTintModeValue = mode }
    open fun setScrollIndicators(indicators: Int) { scrollIndicatorsValue = indicators }
    open fun setScrollIndicators(indicators: Int, mask: Int) { scrollIndicatorsValue = indicators and mask }
    open fun invalidate(dirty: android.graphics.Rect?) { invalidate() }
    open fun setKeepScreenOn(keepScreenOn: Boolean) { keepScreenOnValue = keepScreenOn }
    open fun getKeepScreenOn(): Boolean = keepScreenOnValue
    open fun clearAnimation() { startAnimationValue = null }
    open fun getMeasuredWidthAndState(): Int = measuredWidth
    open fun postInvalidate() { invalidate() }
    open fun requestFocusFromTouch(): Boolean = requestFocus()
    open fun onCheckIsTextEditor(): Boolean = false
    fun wasAnimationStarted(): Boolean = animationStartCalled
    fun wasAnimationEnded(): Boolean = animationEndCalled
    open fun setTransitionName(transitionName: String?) { transitionNameValue = transitionName }
    open fun getTransitionName(): String? = transitionNameValue
    open fun computeSystemWindowInsets(insets: android.view.WindowInsets, outLocalInsets: android.graphics.Rect): android.view.WindowInsets { outLocalInsets.set(0, 0, 0, 0); return insets }
    open fun onAnimationStart() { animationStartCalled = true }
    open fun onAnimationEnd() { animationEndCalled = true }
    open fun onCreateContextMenu(menu: ContextMenu?) { try { onCreateContextMenuListenerValue?.onCreateContextMenu(menu, this, null) } catch (e: Throwable) { } }
    open fun onVisibilityAggregated(isVisible: Boolean) { visibilityAggregatedValue = isVisible }
    fun getVisibilityAggregated(): Boolean = visibilityAggregatedValue
    open fun getMeasuredHeightAndState(): Int = measuredHeight
    open fun setBackgroundResource(resid: Int) { backgroundValue = context?.resources?.getDrawable(resid, context?.getTheme()) }
    open fun setOnCreateContextMenuListener(l: View.OnCreateContextMenuListener?) { onCreateContextMenuListenerValue = l }
    open fun startAnimation(animation: android.view.animation.Animation?) { startAnimationValue = animation }
    open fun sendAccessibilityEvent(eventType: Int) {
        val d = accessibilityDelegateValue
        if (d != null) d.sendAccessibilityEvent(this, eventType) else sendAccessibilityEventInternal(eventType)
    }
    internal fun sendAccessibilityEventInternal(eventType: Int) {
        lastAccessibilityEventType = eventType
        accessibilityEventCount++
    }
    fun getLastAccessibilityEventType(): Int = lastAccessibilityEventType
    fun getAccessibilityEventCount(): Int = accessibilityEventCount
    open fun dispatchPopulateAccessibilityEvent(event: Any?): Boolean {
        val d = accessibilityDelegateValue
        if (d != null) return d.dispatchPopulateAccessibilityEvent(this, event)
        return dispatchPopulateAccessibilityEventInternal(event)
    }
    internal fun dispatchPopulateAccessibilityEventInternal(event: Any?): Boolean {
        onPopulateAccessibilityEvent(event)
        return true
    }
    open fun onPopulateAccessibilityEvent(event: Any?) { }
    open fun onInitializeAccessibilityEvent(event: Any?) { }
    open fun onInitializeAccessibilityNodeInfo(info: Any?) { }
    open fun performAccessibilityAction(action: Int, args: android.os.Bundle?): Boolean {
        val d = accessibilityDelegateValue
        if (d != null) return d.performAccessibilityAction(this, action, args)
        return performAccessibilityActionInternal(action, args)
    }
    internal fun performAccessibilityActionInternal(action: Int, args: android.os.Bundle?): Boolean {
        lastAccessibilityAction = action
        return true
    }
    fun getLastAccessibilityAction(): Int = lastAccessibilityAction
    open fun getAccessibilityNodeProvider(): android.view.accessibility.AccessibilityNodeProvider? = accessibilityNodeProviderValue
    internal fun getAccessibilityNodeProviderInternal(): android.view.accessibility.AccessibilityNodeProvider? = accessibilityNodeProviderValue
    open fun canScrollVertically(direction: Int): Boolean = computeVerticalScrollRange() - computeVerticalScrollExtent() > 0 &&
        ((direction > 0 && mScrollY < computeVerticalScrollRange() - computeVerticalScrollExtent()) ||
         (direction < 0 && mScrollY > 0))
    open fun canScrollHorizontally(direction: Int): Boolean = computeHorizontalScrollRange() - computeHorizontalScrollExtent() > 0 &&
        ((direction > 0 && mScrollX < computeHorizontalScrollRange() - computeHorizontalScrollExtent()) ||
         (direction < 0 && mScrollX > 0))
    open fun setScrollY(v: Int) { mScrollY = v }
    open fun animate(): ViewPropertyAnimator = ViewPropertyAnimator()
    open fun addOnUnhandledKeyEventListener(l: View.OnUnhandledKeyEventListener?) { unhandledKeyListeners.add(l) }
    open fun getOverlay(): ViewOverlay = ViewOverlay()
    open fun isFocused(): Boolean = focused
    open fun findFocus(): View? = if (focused) this else null
    open fun hasFocus(): Boolean = focused
    open fun isFocusedAndSelfOrDescendant(): Boolean = focused
    open fun isInTouchMode(): Boolean = true
    open fun setEnabled(b: Boolean) { enabled = b; refreshDrawableState() }
    open fun isEnabled(): Boolean = enabled
    open fun setSelected(b: Boolean) { selected = b; refreshDrawableState() }
    open fun isSelected(): Boolean = selected
    open fun setPressed(b: Boolean) { pressed = b; refreshDrawableState(); invalidate() }
    open fun isPressed(): Boolean = pressed
    open fun setOnFocusChangeListener(l: OnFocusChangeListener?) { focusChangeListener = l }
    open fun setAccessibilityDelegate(d: AccessibilityDelegate?) { accessibilityDelegateValue = d }
    open fun setImportantForAccessibility(mode: Int) { importantForAccessibilityValue = mode }
    open fun getLayoutDirection(): Int = layoutDirectionValue
    open fun setLayoutDirection(layoutDirection: Int) { layoutDirectionValue = layoutDirection }
    open fun setTooltipText(t: CharSequence?) { tooltipTextValue = t }
    open fun setTooltipText(t: Any?) { tooltipTextValueAny = t }
    open fun setAutofillHints(vararg hints: String?) { autofillHintsValue = arrayOf(*hints) }
    open fun setDefaultFocusHighlightEnabled(b: Boolean) { defaultFocusHighlightEnabledValue = b }
    open fun getDefaultFocusHighlightEnabled(): Boolean = defaultFocusHighlightEnabledValue
    open fun setKeyboardNavigationCluster(b: Boolean) { keyboardNavigationClusterValue = b }
    open fun setTextAlignment(t: Int) { textAlignmentValue = t }
    open fun setTextDirection(d: Int) { textDirectionValue = d }
    open fun setContentDescription(d: CharSequence?) { contentDescriptionValue = d }
    open fun setHapticFeedbackEnabled(b: Boolean) { hapticFeedbackEnabledValue = b }
    open fun setSoundEffectsEnabled(b: Boolean) { soundEffectsEnabledValue = b }
    open fun setVerticalScrollBarEnabled(b: Boolean) { verticalScrollBarEnabledValue = b }
    open fun setHorizontalScrollBarEnabled(b: Boolean) { horizontalScrollBarEnabledValue = b }
    open fun setScrollContainer(b: Boolean) { scrollContainerValue = b }
    open fun setClickable(b: Boolean) { clickable = b }
    open fun isClickable(): Boolean = clickable || onClickListener != null
    private var longClickableValue: Boolean = false
    open fun setLongClickable(b: Boolean) { longClickableValue = b }
    open fun isLongClickable(): Boolean = longClickableValue
    open fun setOnClickListener(l: OnClickListener?) { onClickListener = l; if (l != null) clickable = true }
    open fun hasOnClickListeners(): Boolean = onClickListener != null
    open fun hasOnLongClickListeners(): Boolean = onLongClickListener != null
    open fun setOnLongClickListener(l: OnLongClickListener?) { onLongClickListener = l }
    open fun setOnKeyListener(l: OnKeyListener?) { keyListener = l }
    open fun setOnGenericMotionListener(l: Any?) { genericMotionListener = l }
    open fun setOnDragListener(l: OnDragListener?) { dragListenerValue = l }
    open fun setOnHoverListener(l: Any?) { hoverListener = l }
    open fun setOnScrollChangeListener(l: Any?) { scrollChangeListener = l }
    open fun setAnimationMatrix(m: android.graphics.Matrix?) { animationMatrixValue = m }
    open fun getAnimationMatrix(): android.graphics.Matrix? = animationMatrixValue
    open fun setStateListAnimator(a: android.animation.StateListAnimator?) { stateListAnimatorTyped = a }
    open fun setBackground(bg: android.graphics.drawable.Drawable?) { backgroundValue = bg }
    open fun setBackgroundDrawable(bg: android.graphics.drawable.Drawable?) { backgroundValue = bg }
    open fun getBackground(): android.graphics.drawable.Drawable? = backgroundValue
    open fun setForeground(fg: android.graphics.drawable.Drawable?) { foregroundValue = fg; invalidate() }
    open fun bringToFront() {
        val p = parentRef
        if (p is ViewGroup) p.bringChildToFront(this)
    }
    open fun getHitRect(outRect: android.graphics.Rect) { outRect.set(left, top, right, bottom) }
    open fun getMatrix(): android.graphics.Matrix = android.graphics.Matrix()
    open fun setVisibility(v: Int) {
        val old = visibilityValue
        visibilityValue = v
        onVisibilityChanged(this, v)
        // Android View.setVisibility: a change between VISIBLE and GONE
        // triggers requestLayout() on the view and its ancestors (INVISIBLE
        // only invalidates), so a view that becomes visible after the first
        // measure gets measured/laid out (and can receive touch events).
        if ((old == GONE) != (v == GONE)) {
            requestLayout()
            invalidate()
        }
    }
    open fun onVisibilityChanged(changedView: View?, visibility: Int) { lastVisibilityChangedView = changedView; lastVisibilityChangedValue = visibility }
    open fun getVisibility(): Int = visibilityValue
    open fun isVisibleToUser(): Boolean = isShown()
    open fun setMinimumWidth(w: Int) { minWidthValue = w }
    open fun setMinimumHeight(h: Int) { minHeightValue = h }
    open fun getMinimumWidth(): Int = minWidthValue
    open fun getMinimumHeight(): Int = minHeightValue
    open fun setPaddingRelative(l: Int, t: Int, r: Int, b: Int) { setPadding(l, t, r, b) }
    open fun getPaddingStart(): Int = mPaddingLeft
    open fun getPaddingEnd(): Int = mPaddingRight
    open fun setDrawingCacheEnabled(b: Boolean) { drawingCacheEnabledValue = b }
    private var saveFromParentEnabledValue: Boolean = true
    open fun setSaveFromParentEnabled(b: Boolean) { saveFromParentEnabledValue = b }
    open fun setChildrenDrawingOrderEnabled(b: Boolean) { childrenDrawingOrderEnabledValue = b }
    open fun dispatchWindowFocusChanged(hasFocus: Boolean) { onWindowFocusChanged(hasFocus) }
    open fun dispatchAttachedToWindow(info: Any?) { attached = true; onAttachedToWindow() }
    open fun dispatchDetachedFromWindow() { onDetachedFromWindow() }
    open fun computeScroll() { }
    open fun jumpDrawablesToCurrentState() {
        backgroundValue?.jumpToCurrentState()
        foregroundValue?.jumpToCurrentState()
    }
    open fun refreshDrawableState() {
        val st = ArrayList<Int>()
        if (enabled) st.add(16842910)
        if (focused) st.add(16842908)
        if (pressed) st.add(16842919)
        if (selected) st.add(16842913)
        if (activatedValue) st.add(16843518)
        stateList = IntArray(st.size) { st[it] }
        try { drawableStateChanged() } catch (e: Throwable) { }
    }
    open fun getDrawableState(): IntArray = stateList
    open fun onCreateDrawableState(extraSpace: Int): IntArray = IntArray(0)
    open fun createContextMenu(cb: Any?) {
        contextMenuCreated = true
        if (cb is ContextMenu) onCreateContextMenu(cb)
    }
    fun wasContextMenuCreated(): Boolean = contextMenuCreated
    open fun setSystemGestureExclusionRects(rects: MutableList<android.graphics.Rect>) { systemGestureExclusionRectsValue = ArrayList(rects) }
    open fun setWindowInsetsAnimationCallback(cb: android.view.WindowInsetsAnimation.Callback?) { insetsAnimCallback = cb }
    open fun setAutoHandwritingEnabled(b: Boolean) { autoHandwritingEnabledValue = b }
    open fun setHandwritingBoundsOffsets(a: Float, b: Float, c: Float, d: Float) { handwritingBoundsOffsetsValue = floatArrayOf(a, b, c, d) }
    open fun setHandwritingDelegateFlags(f: Int) { handwritingDelegateFlagsValue = f }
    open fun setImportantForContentCapture(mode: Int) { importantForContentCaptureValue = mode }
    open fun dispatchProvideStructure(structure: Any?) {
        structurePopulated = structure != null
        onProvideStructure(structure)
    }
    open fun onProvideStructure(structure: Any?) { }
    fun wasStructurePopulated(): Boolean = structurePopulated
    open fun dispatchProvideAutofillStructure(structure: Any?, flags: Int) {
        autofillStructurePopulated = structure != null
        onProvideAutofillStructure(structure, flags)
    }
    open fun onProvideAutofillStructure(structure: Any?, flags: Int) { }
    fun wasAutofillStructurePopulated(): Boolean = autofillStructurePopulated
    open fun getContentDescription(): CharSequence? = contentDescriptionValue
    open fun setRotation(r: Float) { rotationValue = r; invalidate() }
    open fun setRotationX(r: Float) { rotationXValue = r; invalidate() }
    open fun setRotationY(r: Float) { rotationYValue = r; invalidate() }
    open fun getRotation(): Float = rotationValue
    open fun getRotationX(): Float = rotationXValue
    open fun getRotationY(): Float = rotationYValue
    open fun getScaleX(): Float = scaleXValue
    open fun getScaleY(): Float = scaleYValue
    open fun getPivotX(): Float = if (pivotXValue == 0f && pivotYValue == 0f && scaleXValue != 1f) (left + right) * 0.5f else pivotXValue
    open fun getPivotY(): Float = if (pivotXValue == 0f && pivotYValue == 0f && scaleYValue != 1f) (top + bottom) * 0.5f else pivotYValue
    open fun getTooltipText(): Any? = tooltipTextValueAny ?: tooltipTextValue
    open fun setCameraDistance(d: Float) { cameraDistanceValue = d }
    open fun getCameraDistance(): Float = cameraDistanceValue
    open fun setOpaque(b: Boolean) { opaqueValue = b }
    open fun setContextClickable(b: Boolean) { contextClickableValue = b }
    open fun setDefaultFocusHighlightEnabled2(b: Boolean) { defaultFocusHighlightEnabled2Value = b }
    open fun setAccessibilityLiveRegion(mode: Int) { accessibilityLiveRegionValue = mode }
    open fun setAccessibilityDelegate2(d: Any?) { accessibilityDelegate2Value = d }
    open fun isAttachedToWindow2(): Boolean = attached
    open fun setOnApplyWindowInsetsListener(l: OnApplyWindowInsetsListener?) { onApplyWindowInsetsListener = l }
    open fun setWindowInsetsAnimationCallback2(cb: Any?) { windowInsetsAnimationCallback2Value = cb }
    open fun setNestedScrollingEnabled(b: Boolean) { nestedScrollingEnabledValue = b }
    open fun isNestedScrollingEnabled(): Boolean = nestedScrollingEnabledValue
    open fun setScrollbarFadingEnabled(b: Boolean) { scrollbarFadingEnabledValue = b }
    open fun setFadingEdgeLength(l: Int) { fadingEdgeLengthValue = l }
    open fun setVerticalFadingEdgeEnabled(b: Boolean) { verticalFadingEdgeEnabledValue = b }
    open fun setHorizontalFadingEdgeEnabled(b: Boolean) { horizontalFadingEdgeEnabledValue = b }
    open fun setOverScrollMode(m: Int) { overScrollModeValue = m }
    open fun setLeftTopRightBottom(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b; invalidate() }
    open fun getLeftOffset(): Int = left
    open fun setBackgroundColor(color: Int) { mBackgroundColor = color; backgroundValue = android.graphics.drawable.ColorDrawable(color); if (handle != 0L) nativeSetColor(handle, color) }
    open fun getBackgroundColor(): Int = mBackgroundColor
    open fun setClipChildren(b: Boolean) { clipChildrenValue = b }
    open fun setWillNotDraw(b: Boolean) { willNotDrawValue = b }
    open fun willNotDraw(): Boolean = willNotDrawValue
    open fun setLayerType(layerType: Int, paint: android.graphics.Paint?) { layerTypeValue = layerType }
    open fun setSystemUiVisibility(v: Int) { systemUiVisibilityValue = v; requestLayout(); invalidate() }
    open fun setAlpha(a: Float) { mAlpha = a }
    open fun getAlpha(): Float = mAlpha
    open fun setScaleX(v: Float) { scaleXValue = v; invalidate() }
    open fun setScaleY(v: Float) { scaleYValue = v; invalidate() }
    open fun setPivotX(v: Float) { pivotXValue = v; invalidate() }
    open fun setPivotY(v: Float) { pivotYValue = v; invalidate() }
    open fun setOutlineProvider(p: ViewOutlineProvider?) { outlineProviderValue = p }
    open fun getOutlineProvider(): ViewOutlineProvider = outlineProviderValue ?: ViewOutlineProvider.BACKGROUND
    open fun setRenderEffect(e: android.graphics.RenderEffect?) { renderEffectValue = e }
    open fun resetPivot() { pivotXValue = 0f; pivotYValue = 0f; invalidate() }
    open fun setOutlineAmbientShadowColor(c: Int) { outlineAmbientShadowColorValue = c }
    open fun setOutlineSpotShadowColor(c: Int) { outlineSpotShadowColorValue = c }

    // Called by LayoutInflater once a view and its children have been inflated
    // (Android View.onFinishInflate); androidx/material widgets initialize their
    // child references here.
    open fun onFinishInflate() { }

    open fun onAttachedToWindow() {
        attached = true
        val posts = pendingPosts
        if (posts != null && posts.isNotEmpty()) {
            pendingPosts = null
            for (p in posts) {
                try { android.os.Handler(android.os.Looper.getMainLooper()).post(p) } catch (e: Throwable) { p.run() }
            }
        }
        for (l in attachListeners) l.onViewAttachedToWindow(this)
    }
    open fun onDetachedFromWindow() {
        attached = false
        for (l in attachListeners) l.onViewDetachedFromWindow(this)
    }
    open fun onWindowFocusChanged(hasWindowFocus: Boolean) { lastWindowFocus = hasWindowFocus }
    private var windowFocusValue: Boolean = false
    open fun hasWindowFocus(): Boolean = windowFocusValue
    open fun setWindowFocus(hasFocus: Boolean) { windowFocusValue = hasFocus }
    open fun isShown(): Boolean { var v: View? = this; while (v != null) { if (!v.visible) return false; v = v.parentRef as? View }; return true }
    open fun setRequestedFrameRate(frameRate: Float) { requestedFrameRateValue = frameRate }
    open fun onConfigurationChanged(newConfig: android.content.res.Configuration?) { lastConfiguration = newConfig }
    open fun onFocusChanged(gainFocus: Boolean, direction: Int, previouslyFocusedRect: android.graphics.Rect?) { lastFocusDirection = direction; lastFocusRect = previouslyFocusedRect?.let { android.graphics.Rect(it) } }

    open fun setMeasuredDimension(w: Int, h: Int) {
        measuredWidth = w
        measuredHeight = h
    }

    open fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = View.MeasureSpec.getSize(widthMeasureSpec)
        val h = View.MeasureSpec.getSize(heightMeasureSpec)
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }

    internal var lastMeasureGen: Long = -1
    open fun measure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        lastMeasureGen = measureGen
        onMeasure(widthMeasureSpec, heightMeasureSpec)
        // Respect explicit measured dimensions (e.g. ViewStubCompat sets 0x0);
        // only an EXACTLY spec overrides what the view chose.
        if (View.MeasureSpec.getMode(widthMeasureSpec) == View.MeasureSpec.EXACTLY) measuredWidth = View.MeasureSpec.getSize(widthMeasureSpec)
        if (View.MeasureSpec.getMode(heightMeasureSpec) == View.MeasureSpec.EXACTLY) measuredHeight = View.MeasureSpec.getSize(heightMeasureSpec)
    }

    open fun layout(left: Int, top: Int, right: Int, bottom: Int) {
        val changed = left != this.left || top != this.top || right != this.right || bottom != this.bottom
        val oldw = right - left; val oldh = bottom - top
        val prevw = this.right - this.left; val prevh = this.bottom - this.top
        this.left = left; this.top = top; this.right = right; this.bottom = bottom
        this.laidWidth = right - left; this.laidHeight = bottom - top
        this.x = left; this.y = top
        layoutRequested = false
        layoutTimeValue = System.nanoTime() / 1000000L
        if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom)
        if (prevw != oldw || prevh != oldh) onSizeChanged(oldw, oldh, prevw, prevh)
        onLayout(changed, left, top, right, bottom)
        if (changed && layoutChangeListeners.size > 0) {
            val l0 = this.left; val t0 = this.top; val r0 = this.right; val b0 = this.bottom
            for (l in ArrayList(layoutChangeListeners)) l.onLayoutChange(this, l0, t0, r0, b0, l0 - oldw, t0 - oldh, l0, t0)
        }
    }
    open fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) { }

    open fun draw(canvas: Canvas) {
        if (!visible) return
        if (mBackgroundColor != 0) {
            val p = Paint()
            p.setColor(mBackgroundColor)
            canvas.drawRect(left, top, right, bottom, p)
        }
        val bg = backgroundValue
        if (bg is android.graphics.drawable.BitmapDrawable) {
            bg.setBounds(left, top, right, bottom)
            try { bg.draw(canvas) } catch (e: Throwable) { }
        }
        onDraw(canvas)
        dispatchDraw(canvas)
    }
    open fun onDraw(canvas: Canvas) {
        val p = Paint()
        content?.draw(canvas, p)
    }
    open fun drawableStateChanged() { }
    open fun saveHierarchyState(container: android.util.SparseArray<android.os.Parcelable?>?) { dispatchSaveInstanceState(container) }
    open fun restoreHierarchyState(container: android.util.SparseArray<android.os.Parcelable?>?) { dispatchRestoreInstanceState(container) }
    open fun dispatchSaveInstanceState(container: android.util.SparseArray<android.os.Parcelable?>?) {
        if (!saveEnabledValue || container == null) return
        val id = getId()
        if (id != -1) {
            val st = onSaveInstanceState()
            if (st != null) container.put(id, st)
        }
    }
    open fun onSaveInstanceState(): android.os.Parcelable? = AbsSavedState.EMPTY_STATE
    open fun onRestoreInstanceState(state: android.os.Parcelable?) { }
    open fun dispatchRestoreInstanceState(container: android.util.SparseArray<android.os.Parcelable?>?) {
        if (container == null) return
        val id = getId()
        if (id != -1) {
            val st = container.get(id)
            if (st != null) onRestoreInstanceState(st)
        }
    }
    open fun dispatchHoverEvent(event: MotionEvent?): Boolean {
        if (event == null) return false
        hoveredValue = event.getActionMasked() != MotionEvent.ACTION_HOVER_EXIT
        return onHoverEvent(event)
    }
    open fun onHoverEvent(event: MotionEvent?): Boolean = hoveredValue
    open fun fitSystemWindows(insets: android.graphics.Rect?): Boolean {
        if (insets == null) return false
        val changed = (mPaddingLeft != insets.left || mPaddingTop != insets.top || mPaddingRight != insets.right || mPaddingBottom != insets.bottom)
        if (changed) setPadding(insets.left, insets.top, insets.right, insets.bottom)
        return changed
    }
    open fun onScrollChanged(l: Int, t: Int, oldl: Int, oldt: Int) { }
    open fun onWindowVisibilityChanged(visibility: Int) { lastWindowVisibility = visibility }
    open fun verifyDrawable(who: android.graphics.drawable.Drawable?): Boolean = true
    open fun awakenScrollBars(): Boolean = awakenScrollBars(0, true)
    open fun awakenScrollBars(startDelay: Int): Boolean = awakenScrollBars(startDelay, true)
    open fun awakenScrollBars(startDelay: Int, invalidate: Boolean): Boolean {
        if (verticalScrollBarEnabledValue || horizontalScrollBarEnabledValue) {
            scrollBarShownValue = true
            scrollBarShownDelay = startDelay
            scrollBarShownInvalidate = invalidate
            return true
        }
        return false
    }
    fun isScrollBarShown(): Boolean = scrollBarShownValue
    open fun computeHorizontalScrollRange(): Int = getWidth()
    open fun computeHorizontalScrollOffset(): Int = getScrollX()
    open fun computeHorizontalScrollExtent(): Int = getWidth()
    open fun computeVerticalScrollRange(): Int = getHeight()
    open fun computeVerticalScrollOffset(): Int = getScrollY()
    open fun computeVerticalScrollExtent(): Int = getHeight()
    open fun dispatchDraw(canvas: Canvas) {
        for (v in children) v.draw(canvas)
    }
    open fun drawChild(canvas: Canvas, child: View, drawingTime: Long): Boolean {
        child.draw(canvas)
        return true
    }

    open fun dispatchTouchEvent(event: MotionEvent): Boolean {
        if (!enabled) return false
        val l = touchListener
        if (l != null && l.onTouch(this, event)) return true
        return onTouchEvent(event)
    }
    open fun onTouchEvent(event: MotionEvent): Boolean {
        if (!isClickable()) return false
        when (event.getActionMasked()) {
            MotionEvent.ACTION_DOWN -> {
                pressed = true; touchDownX = event.getX(); touchDownY = event.getY(); invalidate(); return true
            }
            MotionEvent.ACTION_MOVE -> {
                if (pressed) {
                    val dx = event.getX() - touchDownX; val dy = event.getY() - touchDownY
                    if (dx * dx + dy * dy > touchSlop * touchSlop) { pressed = false; invalidate() }
                }
                return true
            }
            MotionEvent.ACTION_UP -> {
                val wasPressed = pressed
                pressed = false; invalidate()
                if (wasPressed) { performClick(); return true }
                return false
            }
            MotionEvent.ACTION_CANCEL -> { pressed = false; invalidate(); return true }
        }
        return false
    }
    open fun performClick(): Boolean {
        val l = onClickListener
        if (l != null) { l.onClick(this); return true }
        return false
    }
    open fun callOnClick(): Boolean = performClick()
    open fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (!enabled) return false
        val l = keyListener
        if (l != null && l.onKey(this, event.getKeyCode(), event)) return true
        return false
    }
    open fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean { lastKeyDownCode = keyCode; return false }
    open fun onKeyUp(keyCode: Int, event: KeyEvent?): Boolean { lastKeyUpCode = keyCode; return false }
    open fun scrollTo(x: Int, y: Int) { mScrollX = x; mScrollY = y; invalidate() }
    open fun scrollBy(x: Int, y: Int) { scrollTo(mScrollX + x, mScrollY + y) }
    open fun getScrollX(): Int = mScrollX
    open fun getScrollY(): Int = mScrollY
    open fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) { }

    fun render(): Boolean {
        val c = Canvas()
        c.handle = handle
        c.canvasWidth = fixedWidth
        c.canvasHeight = fixedHeight
        val p = Paint()
        val child = content
        if (child != null) {
            child.draw(c, p)
        } else {
            draw(c)
        }
        return nativeRenderView(handle) != 0
    }

    interface OnAttachStateChangeListener {
        fun onViewAttachedToWindow(v: View)
        fun onViewDetachedFromWindow(v: View)
    }
    interface OnTouchListener {
        fun onTouch(v: View, event: MotionEvent): Boolean
    }
    interface OnDragListener { fun onDrag(v: View, event: DragEvent): Boolean }
    interface OnHoverListener { fun onHover(v: View, event: MotionEvent): Boolean }
    interface OnGenericMotionListener { fun onGenericMotion(v: View, event: MotionEvent): Boolean }
    interface OnKeyListener { fun onKey(v: View, keyCode: Int, event: KeyEvent): Boolean }
    interface OnScrollChangeListener { fun onScrollChange(v: View, scrollX: Int, scrollY: Int, oldScrollX: Int, oldScrollY: Int) }
    interface OnLayoutChangeListener { fun onLayoutChange(v: View, l: Int, t: Int, r: Int, b: Int, ol: Int, ot: Int, or: Int, ob: Int) }
    interface OnClickListener { fun onClick(v: View) }
    interface OnLongClickListener { fun onLongClick(v: View): Boolean }
    interface OnApplyWindowInsetsListener { fun onApplyWindowInsets(v: View, insets: Any?): Any? }
    interface OnFocusChangeListener { fun onFocusChange(v: View, hasFocus: Boolean) }
    interface OnCapturedPointerListener { fun onCapturedPointer(v: View, event: MotionEvent): Boolean }
    interface OnContextClickListener { fun onContextClick(v: View): Boolean }
    interface OnHoverListener2

    object MeasureSpec {
        const val UNSPECIFIED: Int = 0
        const val EXACTLY: Int = 1073741824
        const val AT_MOST: Int = -2147483648
        @JvmStatic fun makeMeasureSpec(size: Int, mode: Int): Int {
            return (size and 0x3fffffff) or (mode and -1073741824)
        }
        @JvmStatic fun getMode(measureSpec: Int): Int = measureSpec and -1073741824
        @JvmStatic fun getSize(measureSpec: Int): Int = measureSpec and 0x3fffffff
    }

    open class AccessibilityDelegate {
        open fun sendAccessibilityEvent(host: View, eventType: Int) { host.sendAccessibilityEventInternal(eventType) }
        open fun sendAccessibilityEventUnchecked(host: View, event: Any?) { host.sendAccessibilityEventInternal((event as? Int) ?: 0) }
        open fun dispatchPopulateAccessibilityEvent(host: View, event: Any?): Boolean { return host.dispatchPopulateAccessibilityEventInternal(event) }
        open fun onPopulateAccessibilityEvent(host: View, event: Any?) { }
        open fun onInitializeAccessibilityEvent(host: View, event: Any?) { }
        open fun onInitializeAccessibilityNodeInfo(host: View, info: Any?) { }
        open fun onRequestSendAccessibilityEvent(host: ViewGroup, child: View, event: Any?): Boolean = true
        open fun performAccessibilityAction(host: View, action: Int, args: Any?): Boolean = host.performAccessibilityActionInternal(action, args as? android.os.Bundle)
        open fun getAccessibilityNodeProvider(host: View): Any? = host.getAccessibilityNodeProviderInternal()
    }

    interface OnCreateContextMenuListener {
        fun onCreateContextMenu(menu: ContextMenu?, v: View?, menuInfo: ContextMenu.ContextMenuInfo?)
    }
    interface OnUnhandledKeyEventListener {
        fun onUnhandledKeyEvent(v: View?, event: KeyEvent?): Boolean
    }
    companion object {
        const val VISIBLE = 0
        const val INVISIBLE = 4
        const val GONE = 8
        const val FOCUS_LEFT = 17
        const val FOCUS_UP = 33
        const val FOCUS_RIGHT = 66
        const val FOCUS_DOWN = 130
        @JvmField val EMPTY_STATE_SET: IntArray = IntArray(0)
        @JvmField val ENABLED_STATE_SET: IntArray = intArrayOf(16842910)
        @JvmField val FOCUSED_STATE_SET: IntArray = intArrayOf(16842908)
        @JvmField val PRESSED_STATE_SET: IntArray = intArrayOf(16842919)
        @JvmField val PRESSED_ENABLED_STATE_SET: IntArray = intArrayOf(16842919, 16842910)
        @JvmField val SELECTED_STATE_SET: IntArray = intArrayOf(16842913)
        @JvmStatic fun mergeDrawableStates(baseState: IntArray, additionalState: IntArray): IntArray {
            var n = baseState.size
            val total = n + additionalState.size
            val out = IntArray(total)
            System.arraycopy(baseState, 0, out, 0, n)
            for (i in additionalState.indices) out[n + i] = additionalState[i]
            return out
        }
        internal var measureGen: Long = 0
        private var nextId = 1
        @JvmStatic fun inflate(context: Context?, resource: Int, root: ViewGroup?): View? =
            LayoutInflater(context).inflate(resource, root, true)
        @JvmStatic fun inflate(context: Context?, resource: Int, root: ViewGroup?, attachToRoot: Boolean): View? =
            LayoutInflater(context).inflate(resource, root, attachToRoot)
        @JvmStatic fun generateViewId(): Int { nextId += 1; return nextId }
        @JvmStatic fun combineMeasuredStates(curState: Int, newState: Int): Int = curState or newState
        @JvmStatic fun getDefaultSize(size: Int, measureSpec: Int): Int {
            var result = size
            val specMode = MeasureSpec.getMode(measureSpec)
            val specSize = MeasureSpec.getSize(measureSpec)
            if (specMode == MeasureSpec.AT_MOST || specMode == MeasureSpec.EXACTLY) result = specSize
            return result
        }
        @JvmStatic fun resolveSize(size: Int, measureSpec: Int): Int = resolveSizeAndState(size, measureSpec, 0) and 0x00ffffff
        @JvmStatic fun resolveSizeAndState(size: Int, measureSpec: Int, childMeasuredState: Int): Int {
            var result = size
            val specMode = MeasureSpec.getMode(measureSpec)
            val specSize = MeasureSpec.getSize(measureSpec)
            when (specMode) {
                MeasureSpec.AT_MOST -> if (specSize < size) result = specSize or 0x01000000
                MeasureSpec.EXACTLY -> result = specSize
            }
            return result or (childMeasuredState and 0xff000000.toInt())
        }
    }
}

open class ViewGroup : View, ViewParent, ViewManager {
    private var mClipChildren: Boolean = true
    private var mClipToPadding: Boolean = true
    private var layoutTransitionValue: Any? = null
    private var touchscreenBlocksFocusValue: Boolean = false
    private var transitionGroupValue: Boolean = false
    private var addStatesFromChildrenValue: Boolean = false
    private var baselineAlignedValue: Boolean = true
    private var childrenDrawingCacheEnabledValue: Boolean = false
    private var motionEventSplittingEnabledValue: Boolean = true
    private var hierarchyChangeListenerValue: ViewGroup.OnHierarchyChangeListener? = null
    private var layoutSuppressedValue: Boolean = false
    private var lastAddedChild: View? = null
    private var lastRemovedChild: View? = null
    private var lastFocusedChild: View? = null
    private var lastRequestedFocusChild: View? = null
    private var lastInterceptedTouch: MotionEvent? = null
    private var lastHoverEvent: MotionEvent? = null
    private var lastFitInsets: android.graphics.Rect? = null
    private var viewTransitionRunning: Boolean = false
    private var vgChildrenDrawingOrderEnabled: Boolean = false
    fun getClipChildren(): Boolean = mClipChildren
    fun getClipToPadding(): Boolean = mClipToPadding
    fun setClipToPadding(b: Boolean) { mClipToPadding = b }
    fun isTransitionGroup(): Boolean = transitionGroupValue
    fun setTransitionGroup(b: Boolean) { transitionGroupValue = b }
    fun getTouchscreenBlocksFocus(): Boolean = touchscreenBlocksFocusValue
    fun setTouchscreenBlocksFocus(b: Boolean) { touchscreenBlocksFocusValue = b }
    fun shouldDelayChildPressedState(): Boolean = true
    fun getDescendantFocusability(): Int = descendentFocusability
    fun getLayoutTransition(): Any? = layoutTransitionValue
    fun setLayoutTransition(t: Any?) { layoutTransitionValue = t }
    override fun getOverlay(): ViewGroupOverlay = ViewGroupOverlay()
    fun suppressLayout(b: Boolean) { layoutSuppressedValue = b }
    fun setChildrenDrawingCacheEnabled(b: Boolean) { childrenDrawingCacheEnabledValue = b }
    fun setAddStatesFromChildren(b: Boolean) { addStatesFromChildrenValue = b }
    fun setBaselineAligned(b: Boolean) { baselineAlignedValue = b }
    fun setDrawDisappearingViewsLast(b: Boolean) { disappearingViewsLast = b }
    fun cancelPendingInputEvents() { for (c in children) { if (c is ViewGroup) { try { c.cancelPendingInputEvents() } catch (e: Throwable) { } } } }
    fun startViewTransition(v: View) { viewTransitionRunning = true }
    fun endViewTransition(v: View) { viewTransitionRunning = false }
    fun bringChildToFront(v: View) { children.remove(v); children.add(v) }
    fun getChildDrawingOrder(i: Int): Int = getChildDrawingOrder(getChildCount(), i)
    fun isChildrenDrawingOrderEnabled(): Boolean = vgChildrenDrawingOrderEnabled
    fun clearChildFocus(c: View?) { if (lastFocusedChild === c) lastFocusedChild = null }
    fun requestChildFocus(c: View?, focused: View?) { lastRequestedFocusChild = focused }
    var descendentFocusability: Int = 0
    constructor() : super()
    constructor(width: Int, height: Int) : super(width, height)
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: android.util.AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int, defStyleRes: Int) : super(context, attrs, defStyleAttr, defStyleRes)

    override fun requestLayout() { super.requestLayout() }
    override fun isLayoutRequested(): Boolean = super.isLayoutRequested()
    override fun requestDisallowInterceptTouchEvent(disallowIntercept: Boolean) { super.requestDisallowInterceptTouchEvent(disallowIntercept) }
    override fun getParent(): ViewParent? = super.getParent()
    override fun addView(v: View, params: ViewGroup.LayoutParams?) { addView(v, -1, params) }
    override fun removeView(v: View) { super.removeView(v) }
    override fun addView(v: View) {
        ensureLayoutParams(v)
        // Like Android, addView(View) dispatches through the virtual
        // addView(View, int) -> addView(View, int, LayoutParams) chain so
        // subclasses (e.g. MaterialButtonToggleGroup) can track children.
        addView(v, -1)
    }
    private fun ensureLayoutParams(v: View) {
        var lp = v.getLayoutParams()
        if (lp == null) lp = generateDefaultLayoutParams()
        if (!checkLayoutParams(lp)) lp = generateLayoutParams(lp)
        v.setLayoutParams(lp)
    }
    open fun onDescendantInvalidated(child: View?, target: View?) { invalidate() }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        setMeasuredDimension(if (fixedWidth > 0) fixedWidth else w, if (fixedHeight > 0) fixedHeight else h)
    }

    override fun measure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        View.measureGen += 1
        val gen = View.measureGen
        // Record this generation on ourselves too: parents' fallback loop checks
        // child.lastMeasureGen to skip views that onMeasure already measured.
        lastMeasureGen = gen
        onMeasure(widthMeasureSpec, heightMeasureSpec)
        if (View.MeasureSpec.getMode(widthMeasureSpec) == View.MeasureSpec.EXACTLY) measuredWidth = View.MeasureSpec.getSize(widthMeasureSpec)
        if (View.MeasureSpec.getMode(heightMeasureSpec) == View.MeasureSpec.EXACTLY) measuredHeight = View.MeasureSpec.getSize(heightMeasureSpec)
        // Fallback for children that onMeasure did not measure (plain
        // ViewGroup): size them to fill the parent bounds.
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            if (c.getVisibility() == GONE) continue
            // Nested ViewGroup.measure() advances the global generation, so a
            // child measured during onMeasure can have lastMeasureGen > gen.
            if (c.lastMeasureGen < gen) {
                val lw = c.measuredWidth
                val lh = c.measuredHeight
                c.measure(
                    MeasureSpec.makeMeasureSpec(if (lw > 0) lw else measuredWidth, MeasureSpec.EXACTLY),
                    MeasureSpec.makeMeasureSpec(if (lh > 0) lh else measuredHeight, MeasureSpec.EXACTLY)
                )
            }
        }
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        var cursor = t
        for (i in 0 until getChildCount()) {
            val v = getChildAt(i) ?: continue
            if (v.getVisibility() == GONE) continue
            val cw = v.measuredWidth
            val ch = v.measuredHeight
            v.layout(l, cursor, l + cw, cursor + ch)
            cursor += ch
        }
    }

    override fun layout(left: Int, top: Int, right: Int, bottom: Int) {
        super.layout(left, top, right, bottom)
    }

    override fun drawChild(canvas: Canvas, child: View, drawingTime: Long): Boolean {
        child.draw(canvas)
        return true
    }

    override fun dispatchDraw(canvas: Canvas) {
        val n = getChildCount()
        for (i in 0 until n) {
            val idx = if (isChildrenDrawingOrderEnabled()) getChildDrawingOrder(n, i) else i
            val child = getChildAt(idx) ?: continue
            child.draw(canvas)
        }
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        // Hit-test children in reverse drawing order (topmost first).
        for (i in getChildCount() - 1 downTo 0) {
            val child = getChildAt(i) ?: continue
            if (event.getX() >= child.left && event.getX() < child.right && event.getY() >= child.top && event.getY() < child.bottom) {
                if (child.dispatchTouchEvent(event)) return true
            }
        }
        return super.dispatchTouchEvent(event)
    }

    open fun onInterceptTouchEvent(ev: MotionEvent): Boolean { lastInterceptedTouch = ev; return false }
    override fun dispatchHoverEvent(ev: MotionEvent?): Boolean {
        if (ev == null) return false
        // Send the hover event to the child under the pointer first, then to self.
        val x = ev.getX().toInt(); val y = ev.getY().toInt()
        for (i in children.indices.reversed()) {
            val c = children[i]
            if (c.getVisibility() != GONE && x >= c.left && x < c.right && y >= c.top && y < c.bottom) {
                if (c.dispatchHoverEvent(ev)) return true
            }
        }
        return super.dispatchHoverEvent(ev)
    }
    open fun onRequestFocusInDescendants(direction: Int, previouslyFocusedRect: android.graphics.Rect?): Boolean {
        val start = if (direction >= 0) 0 else children.size - 1
        val step = if (direction >= 0) 1 else -1
        var i = start
        while (i in children.indices) {
            val c = children[i]
            if (c.getVisibility() == VISIBLE && c.requestFocus(direction, previouslyFocusedRect)) return true
            i += step
        }
        return false
    }
    open fun measureChildren(widthMeasureSpec: Int, heightMeasureSpec: Int) { measureChildren(widthMeasureSpec, heightMeasureSpec, 0) }
    open fun measureChildren(widthMeasureSpec: Int, heightMeasureSpec: Int, ignored: Int) { for (c in children) if (c.getVisibility() != GONE) measureChild(c, widthMeasureSpec, heightMeasureSpec) }
    open fun dispatchFreezeSelfOnly(container: android.util.SparseArray<android.os.Parcelable?>?) {
        if (container != null) super.dispatchSaveInstanceState(container)
    }
    open fun dispatchThawSelfOnly(container: android.util.SparseArray<android.os.Parcelable?>?) {
        if (container != null) super.dispatchRestoreInstanceState(container)
    }
    override fun dispatchRestoreInstanceState(container: android.util.SparseArray<android.os.Parcelable?>?) {
        super.dispatchRestoreInstanceState(container)
        if (container == null) return
        for (c in children) c.dispatchRestoreInstanceState(container)
    }
    override fun dispatchSaveInstanceState(container: android.util.SparseArray<android.os.Parcelable?>?) {
        super.dispatchSaveInstanceState(container)
        if (container == null) return
        for (c in children) c.dispatchSaveInstanceState(container)
    }
    override fun drawableStateChanged() { super.drawableStateChanged() }
    override fun fitSystemWindows(insets: android.graphics.Rect?): Boolean {
        if (insets == null) return false
        var changed = super.fitSystemWindows(insets)
        // Dispatch the remaining insets to children that fit system windows.
        val childInsets = android.graphics.Rect(insets)
        for (c in children) {
            if (c.getVisibility() == GONE) continue
            val ci = android.graphics.Rect(childInsets)
            if (c.fitSystemWindows(ci)) changed = true
        }
        return changed
    }
    override fun onSaveInstanceState(): android.os.Parcelable? = super.onSaveInstanceState()
    override fun onRestoreInstanceState(state: android.os.Parcelable?) { }
    override fun onWindowVisibilityChanged(visibility: Int) { super.onWindowVisibilityChanged(visibility) }
    open fun cleanupLayoutState(child: View?) {
        if (child != null) child.forceLayout()
    }
    override fun onScrollChanged(l: Int, t: Int, oldl: Int, oldt: Int) { super.onScrollChanged(l, t, oldl, oldt) }
    override fun verifyDrawable(who: android.graphics.drawable.Drawable?): Boolean = true
    override fun computeHorizontalScrollExtent(): Int = getWidth()
    override fun computeHorizontalScrollOffset(): Int = getScrollX()
    override fun computeHorizontalScrollRange(): Int = getWidth()
    override fun computeVerticalScrollExtent(): Int = getHeight()
    override fun computeVerticalScrollOffset(): Int = getScrollY()
    override fun computeVerticalScrollRange(): Int = getHeight()
    open fun setDescendantFocusability(focusability: Int) { descendentFocusability = focusability }
    open fun getChildDrawingOrder(childCount: Int, i: Int): Int = i
    // Android ViewGroup.getFocusedChild(): null unless a child has focus.
    open fun getFocusedChild(): View? {
        for (c in children) { if (c.isFocused()) return c }
        return null
    }
    override fun findFocus(): View? {
        for (c in children) { val f = c.findFocus(); if (f != null) return f }
        return if (isFocused()) this else null
    }
    open fun checkLayoutParams(p: LayoutParams?): Boolean = p != null
    open fun generateLayoutParams(attrs: android.util.AttributeSet?): LayoutParams = LayoutParams(LayoutParams.widthOf(attrs), LayoutParams.heightOf(attrs))
    open fun generateLayoutParams(p: LayoutParams?): LayoutParams = p ?: LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT)
    open fun generateDefaultLayoutParams(): LayoutParams = LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT)

    // Android ViewGroup measurement helpers used by custom layouts and AppCompat.
    open fun getChildMeasureSpec(spec: Int, padding: Int, childDimension: Int): Int {
        val specMode = MeasureSpec.getMode(spec)
        val specSize = MeasureSpec.getSize(spec)
        val size = maxOf(0, specSize - padding)
        var resultSize = 0
        var resultMode = MeasureSpec.UNSPECIFIED
        if (childDimension >= 0) {
            resultSize = childDimension
            resultMode = MeasureSpec.EXACTLY
        } else if (childDimension == LayoutParams.MATCH_PARENT) {
            if (specMode == MeasureSpec.EXACTLY) { resultSize = size; resultMode = MeasureSpec.EXACTLY }
            else if (specMode == MeasureSpec.AT_MOST) { resultSize = size; resultMode = MeasureSpec.AT_MOST }
        } else if (childDimension == LayoutParams.WRAP_CONTENT) {
            if (specMode == MeasureSpec.AT_MOST || specMode == MeasureSpec.EXACTLY) {
                resultSize = size; resultMode = MeasureSpec.AT_MOST
            }
        }
        return MeasureSpec.makeMeasureSpec(resultSize, resultMode)
    }
    open fun measureChildWithMargins(child: View, parentWidthMeasureSpec: Int, widthUsed: Int, parentHeightMeasureSpec: Int, heightUsed: Int) {
        val lp = child.getLayoutParams() as? MarginLayoutParams
        val l = lp?.leftMargin ?: 0; val r = lp?.rightMargin ?: 0
        val t = lp?.topMargin ?: 0; val b = lp?.bottomMargin ?: 0
        val cw = getChildMeasureSpec(parentWidthMeasureSpec, mPaddingLeft + mPaddingRight + l + r + widthUsed, lp?.width ?: LayoutParams.WRAP_CONTENT)
        val ch = getChildMeasureSpec(parentHeightMeasureSpec, mPaddingTop + mPaddingBottom + t + b + heightUsed, lp?.height ?: LayoutParams.WRAP_CONTENT)
        child.measure(cw, ch)
    }
    open fun measureChild(child: View, parentWidthMeasureSpec: Int, parentHeightMeasureSpec: Int) {
        val lp = child.getLayoutParams()
        val cw = getChildMeasureSpec(parentWidthMeasureSpec, mPaddingLeft + mPaddingRight, lp?.width ?: LayoutParams.WRAP_CONTENT)
        val ch = getChildMeasureSpec(parentHeightMeasureSpec, mPaddingTop + mPaddingBottom, lp?.height ?: LayoutParams.WRAP_CONTENT)
        child.measure(cw, ch)
    }
    open fun addView(v: View, index: Int) {
        ensureLayoutParams(v)
        addView(v, index, v.getLayoutParams())
    }
    // Android's ViewGroup.addView(child, index, params) inserts directly
    // (addViewInner) instead of dispatching through the virtual addView(View,int),
    // so subclasses like TabLayout that validate children don't reject internal
    // views added by their own constructor via super.addView(...).
    open fun addView(v: View, width: Int, height: Int) { addView(v, -1, LayoutParams(width, height)) }
    open fun setMotionEventSplittingEnabled(b: Boolean) { motionEventSplittingEnabledValue = b }
    open fun addView(v: View, index: Int, params: ViewGroup.LayoutParams?) {
        var lp = params
        if (lp == null) lp = generateDefaultLayoutParams()
        if (!checkLayoutParams(lp)) lp = generateLayoutParams(lp)
        v.setLayoutParams(lp)
        v.parentRef = this
        if (index < 0 || index >= children.size) children.add(v) else children.add(index, v)
        try { onViewAdded(v) } catch (e: Throwable) { }
    }
    // Android ViewGroup internal child management used by RecyclerView/ListView.
    override fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?): Boolean {
        return addViewInLayout(v, index, params, true)
    }
    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?, preventRequestLayout: Boolean): Boolean {
        var lp = params
        if (lp == null) lp = generateDefaultLayoutParams()
        if (!checkLayoutParams(lp)) lp = generateLayoutParams(lp)
        v.setLayoutParams(lp)
        v.parentRef = this
        if (index < 0 || index >= children.size) children.add(v) else children.add(index, v)
        try { onViewAdded(v) } catch (e: Throwable) { }
        if (attached) v.setAttachedRecursive(true)
        return true
    }
    open fun attachViewToParent(v: View, index: Int, params: ViewGroup.LayoutParams?) {
        var lp = params
        if (lp == null) lp = generateDefaultLayoutParams()
        if (!checkLayoutParams(lp)) lp = generateLayoutParams(lp)
        v.setLayoutParams(lp)
        v.parentRef = this
        if (index < 0 || index >= children.size) children.add(v) else children.add(index, v)
        if (attached) v.setAttachedRecursive(true)
    }
    open fun detachViewFromParent(v: View) {
        val i = children.indexOf(v)
        if (i >= 0) { children.removeAt(i); v.parentRef = null }
    }
    open fun detachViewFromParent(index: Int) {
        if (index >= 0 && index < children.size) { val v = children.removeAt(index); v.parentRef = null }
    }
    open fun detachAllViewsFromParent() { children.clear() }
    open fun removeDetachedView(v: View, animate: Boolean) { removeView(v) }
    override fun onViewAdded(child: View) { lastAddedChild = child; try { hierarchyChangeListenerValue?.onChildViewAdded(this, child) } catch (e: Throwable) { } }
    override fun onViewRemoved(child: View) { lastRemovedChild = child; try { hierarchyChangeListenerValue?.onChildViewRemoved(this, child) } catch (e: Throwable) { } }
    open fun removeViewAt(index: Int) {
        if (index >= 0 && index < children.size) {
            val v = children.removeAt(index)
            v.parentRef = null
            try { onViewRemoved(v) } catch (e: Throwable) { }
        }
    }
    open fun removeViewInLayout(v: View) { removeView(v) }
    open fun removeViews(start: Int, count: Int) {
        for (i in 0 until count) removeViewAt(start)
    }
    open fun removeViewsInLayout(start: Int, count: Int) { removeViews(start, count) }
    open fun removeAllViewsInLayout() { removeAllViews() }
    open fun setOnHierarchyChangeListener(l: OnHierarchyChangeListener?) { hierarchyChangeListenerValue = l }
    interface OnHierarchyChangeListener {
        fun onChildViewAdded(parent: View?, child: View?)
        fun onChildViewRemoved(parent: View?, child: View?)
    }
    open fun findOnBackInvokedDispatcher(): android.window.OnBackInvokedDispatcher? {
        var p = parentRef
        while (p is View) { p = p.getParent() }
        return null
    }

    open class LayoutParams(var width: Int, var height: Int) {
        companion object {
            const val MATCH_PARENT: Int = -1
            const val WRAP_CONTENT: Int = -2
            const val FILL_PARENT: Int = -1

            /** Read android:layout_width / android:layout_height from an AttributeSet. */
            @JvmStatic fun widthOf(attrs: android.util.AttributeSet?): Int {
                if (attrs == null) return WRAP_CONTENT
                return attrs.getAttributeIntValue("http://schemas.android.com/apk/res/android", "layout_width", WRAP_CONTENT)
            }
            @JvmStatic fun heightOf(attrs: android.util.AttributeSet?): Int {
                if (attrs == null) return WRAP_CONTENT
                return attrs.getAttributeIntValue("http://schemas.android.com/apk/res/android", "layout_height", WRAP_CONTENT)
            }
        }
        constructor(source: LayoutParams) : this(source.width, source.height)
        constructor(context: Context?, attrs: android.util.AttributeSet?) : this(WRAP_CONTENT, WRAP_CONTENT) {
            if (attrs != null) {
                for (i in 0 until attrs.getAttributeCount()) {
                    val name = attrs.getAttributeName(i)
                    if (name == "layout_width") width = attrs.getAttributeIntValue(i, WRAP_CONTENT)
                    else if (name == "layout_height") height = attrs.getAttributeIntValue(i, WRAP_CONTENT)
                }
            }
        }
    }
    open class MarginLayoutParams(width: Int, height: Int) : LayoutParams(width, height) {
        var leftMargin: Int = 0
        var topMargin: Int = 0
        var rightMargin: Int = 0
        var bottomMargin: Int = 0
        constructor(source: MarginLayoutParams) : this(source.width, source.height) {
            leftMargin = source.leftMargin; topMargin = source.topMargin
            rightMargin = source.rightMargin; bottomMargin = source.bottomMargin
        }
        constructor(source: LayoutParams) : this(source.width, source.height)
        constructor(context: Context?, attrs: android.util.AttributeSet?) : this(WRAP_CONTENT, WRAP_CONTENT) {
            if (attrs != null) {
                for (i in 0 until attrs.getAttributeCount()) {
                    val name = attrs.getAttributeName(i)
                    if (name == "layout_width") width = attrs.getAttributeIntValue(i, WRAP_CONTENT)
                    else if (name == "layout_height") height = attrs.getAttributeIntValue(i, WRAP_CONTENT)
                }
            }
        }
        open fun getMarginStart(): Int = leftMargin
        open fun getMarginEnd(): Int = rightMargin
        open fun setMarginStart(start: Int) { leftMargin = start }
        open fun setMarginEnd(end: Int) { rightMargin = end }
        open fun setMargins(l: Int, t: Int, r: Int, b: Int) { leftMargin = l; topMargin = t; rightMargin = r; bottomMargin = b }
    }
}

interface ViewParent {
    fun requestLayout()
    fun isLayoutRequested(): Boolean
    fun requestDisallowInterceptTouchEvent(disallowIntercept: Boolean)
}

interface ViewManager {
    fun addView(view: View, params: ViewGroup.LayoutParams?)
    fun removeView(view: View)
}

class ViewTreeObserver {
    interface OnGlobalLayoutListener { fun onGlobalLayout() }
    interface OnPreDrawListener { fun onPreDraw(): Boolean }
    interface OnScrollChangedListener { fun onScrollChanged() }
    interface OnTouchModeChangeListener { fun onTouchModeChanged(isInTouchMode: Boolean) }
    interface OnDrawListener { fun onDraw() }
    interface OnWindowFocusChangeListener { fun onWindowFocusChanged(hasFocus: Boolean) }
    interface OnGlobalFocusChangeListener { fun onGlobalFocusChanged(oldFocus: View?, newFocus: View?) }
    interface OnDrawListener2 { fun onDraw() }
    private val globalLayoutListeners = ArrayList<OnGlobalLayoutListener>()
    private val preDrawListeners = ArrayList<OnPreDrawListener>()
    private val scrollListeners = ArrayList<OnScrollChangedListener>()
    private val touchModeListeners = ArrayList<OnTouchModeChangeListener>()
    private val drawListeners = ArrayList<OnDrawListener>()
    private val focusListeners = ArrayList<OnWindowFocusChangeListener>()
    private val globalFocusListeners = ArrayList<OnGlobalFocusChangeListener>()
    fun addOnDrawListener(l: OnDrawListener) { drawListeners.add(l) }
    fun removeOnDrawListener(l: OnDrawListener) { drawListeners.remove(l) }
    fun addOnWindowFocusChangeListener(l: OnWindowFocusChangeListener) { focusListeners.add(l) }
    fun removeOnWindowFocusChangeListener(l: OnWindowFocusChangeListener) { focusListeners.remove(l) }
    fun addOnGlobalFocusChangeListener(l: OnGlobalFocusChangeListener) { globalFocusListeners.add(l) }
    fun removeOnGlobalFocusChangeListener(l: OnGlobalFocusChangeListener) { globalFocusListeners.remove(l) }
    fun dispatchOnDraw() { for (l in ArrayList(drawListeners)) l.onDraw() }
    fun dispatchOnWindowFocusChange(hasFocus: Boolean) { for (l in ArrayList(focusListeners)) l.onWindowFocusChanged(hasFocus) }
    fun addOnGlobalLayoutListener(l: OnGlobalLayoutListener) { globalLayoutListeners.add(l) }
    fun removeOnGlobalLayoutListener(l: OnGlobalLayoutListener) { globalLayoutListeners.remove(l) }
    fun addOnPreDrawListener(l: OnPreDrawListener) { preDrawListeners.add(l) }
    fun removeOnPreDrawListener(l: OnPreDrawListener) { preDrawListeners.remove(l) }
    fun addOnScrollChangedListener(l: OnScrollChangedListener) { scrollListeners.add(l) }
    fun removeOnScrollChangedListener(l: OnScrollChangedListener) { scrollListeners.remove(l) }
    fun addOnTouchModeChangeListener(l: OnTouchModeChangeListener) { touchModeListeners.add(l) }
    fun removeOnTouchModeChangeListener(l: OnTouchModeChangeListener) { touchModeListeners.remove(l) }
    fun dispatchOnGlobalLayout() {
        for (l in ArrayList(globalLayoutListeners)) l.onGlobalLayout()
    }
    fun dispatchOnPreDraw(): Boolean {
        var cancel = false
        for (l in ArrayList(preDrawListeners)) if (!l.onPreDraw()) cancel = true
        return !cancel
    }
    fun dispatchOnScrollChanged() { for (l in ArrayList(scrollListeners)) l.onScrollChanged() }
    fun dispatchOnTouchModeChanged(isInTouchMode: Boolean) { for (l in ArrayList(touchModeListeners)) l.onTouchModeChanged(isInTouchMode) }
    fun isAlive(): Boolean = true
}

open class ViewOverlay {
    private val items = ArrayList<Any?>()
    fun add(d: android.graphics.drawable.Drawable?) { if (d != null) items.add(d) }
    fun remove(d: android.graphics.drawable.Drawable?) { items.remove(d) }
    fun clear() { items.clear() }
}
open class ViewGroupOverlay : ViewOverlay() {
    private val views: ArrayList<View?> = ArrayList()
    fun add(view: View?) { if (view != null) { super.add(null); views.add(view) } }
    fun remove(view: View?) { views.remove(view) }
    fun getViewCount(): Int = views.size
}

class ViewOutlineProvider {
    open fun getOutline(view: View, outline: android.graphics.Outline) { }
    companion object {
        @JvmField val BACKGROUND = ViewOutlineProvider()
        @JvmField val BOUNDS = ViewOutlineProvider()
        @JvmField val PADDED_BOUNDS = ViewOutlineProvider()
    }
}
