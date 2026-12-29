package android.view

import android.content.Context
import android.graphics.Rect
import android.os.Looper

open class Window {
    private var contentViewValue: View? = null
    private var decorViewValue: ViewGroup = FrameLayout()
    private var callbackValue: Callback? = null
    var layoutWidth: Int = android.util.DisplayInfo.width()
    var layoutHeight: Int = android.util.DisplayInfo.height()
    private var statusBarColorValue: Int = 0
    private var navigationBarColorValue: Int = 0

    /** PhoneWindow has a content root (android.R.id.content) inside the decor
     *  from the start; AppCompat/FrameLayout subdecor code looks it up and
     *  relocates it. Create/reuse one when needed. */
    fun prepareContentRoot(): FrameLayout {
        var r = findRootWithId(decorViewValue, 0x01020002)
        if (r != null) return r
        // android.R.id.content is an android.widget.FrameLayout on Android;
        // app code casts its children's LayoutParams to
        // android.widget.FrameLayout$LayoutParams.
        val f = android.widget.FrameLayout()
        f.setId(0x01020002)
        f.context = contextValue
        f.setLayoutParams(ViewGroup.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT))
        decorViewValue.addView(f)
        return f
    }
    private fun findRootWithId(v: View, id: Int): FrameLayout? {
        if (v.getId() == id && v is FrameLayout) return v
        if (v is ViewGroup) {
            for (i in 0 until v.getChildCount()) {
                val c = v.getChildAt(i) ?: continue
                val f = findRootWithId(c, id)
                if (f != null) return f
            }
        }
        return null
    }
    fun setContentView(view: View) {
        contentViewValue = view
        val root = prepareContentRoot()
        if (view.getParent() != null) (view.getParent() as ViewGroup).removeView(view)
        root.addView(view)
    }
    fun setContentView(view: View, params: ViewGroup.LayoutParams?) { setContentView(view) }
    fun attachContext(c: Context?) { decorViewValue.context = c; contextValue = c }
    fun getDecorViewGroup(): ViewGroup = decorViewValue
    fun setDecorView(d: ViewGroup) { decorViewValue = d }
    fun getDecorView(): View = decorViewValue
    fun getContentView(): View? = contentViewValue
    fun setStatusBarColor(color: Int) { statusBarColorValue = color }
    fun setNavigationBarColor(color: Int) { navigationBarColorValue = color }
    private var flagsValue: Int = 0
    private var softInputModeValue: Int = 0
    private var backgroundDrawableValue: android.graphics.drawable.Drawable? = null
    private var backgroundBlurRadiusValue: Int = 0
    private var titleValue: CharSequence? = null
    private var titleColorValue: Int = 0
    private var formatValue: Int = 0
    private var gravityValue: Int = 0
    private var dimAmountValue: Float = 1f
    private var decorFitsSystemWindowsValue: Boolean = true
    private var navigationBarContrastEnforcedValue: Boolean = true
    private var statusBarContrastEnforcedValue: Boolean = true
    private var windowAnimationsValue: Int = 0
    private var decorCaptionShadeValue: Int = 0
    private var activeValue: Boolean = false
    fun addFlags(flags: Int) { flagsValue = flagsValue or flags }
    fun clearFlags(flags: Int) { flagsValue = flagsValue and flags.inv() }
    fun setFlags(flags: Int, mask: Int) { flagsValue = (flagsValue and mask.inv()) or (flags and mask) }
    fun getFlags(): Int = flagsValue
    fun setSoftInputMode(mode: Int) { softInputModeValue = mode }
    fun getSoftInputMode(): Int = softInputModeValue
    fun setLayout(w: Int, h: Int) { layoutWidth = w; layoutHeight = h }
    fun setBackgroundDrawable(d: android.graphics.drawable.Drawable?) { backgroundDrawableValue = d }
    fun getBackgroundDrawable(): android.graphics.drawable.Drawable? = backgroundDrawableValue
    fun setBackgroundDrawableResource(resId: Int) { backgroundDrawableValue = contextValue?.resources?.getDrawable(resId, contextValue?.getTheme()) }
    fun setBackgroundBlurRadius(radius: Int) { backgroundBlurRadiusValue = radius }
    fun setTitle(t: CharSequence?) { titleValue = t }
    fun getTitle(): CharSequence? = titleValue
    fun setTitleColor(color: Int) { titleColorValue = color }
    fun setFormat(format: Int) { formatValue = format }
    fun setGravity(gravity: Int) { gravityValue = gravity }
    fun setDimAmount(amount: Float) { dimAmountValue = amount }
    fun setDecorFitsSystemWindows(b: Boolean) { decorFitsSystemWindowsValue = b }
    fun setNavigationBarContrastEnforced(b: Boolean) { navigationBarContrastEnforcedValue = b }
    fun setStatusBarContrastEnforced(b: Boolean) { statusBarContrastEnforcedValue = b }
    fun setWindowAnimations(resId: Int) { windowAnimationsValue = resId }
    fun setDecorCaptionShade(shade: Int) { decorCaptionShadeValue = shade }
    fun isFloating(): Boolean = (flagsValue and 0x00001000) != 0
    fun makeActive() { activeValue = true }
    private var surfaceCallback: Any? = null
    fun takeSurface(callback: Any?) { surfaceCallback = callback }
    fun getSurfaceCallback(): Any? = surfaceCallback
    fun requestFeature(feature: Int): Boolean = true
    // Android Window.findViewById returns null when the id is not present.
    // Returning the decor view here made apps' check-cast(null, Toolbar) into
    // a FrameLayout->Toolbar ClassCastException.
    fun findViewById(id: Int): View? {
        if (decorViewValue.getId() == id) return decorViewValue
        return decorViewValue.findViewById<View>(id)
    }
    fun setStatusBarColor(color: Int, a: Int) { statusBarColorValue = color }
    private var insetsControllerValue: android.view.WindowInsetsController? = null
    private var attributesValue: WindowManager.LayoutParams = WindowManager.LayoutParams()
    private var contextValue: Context? = null
    fun getInsetsController(): android.view.WindowInsetsController { var c = insetsControllerValue; if (c == null) { c = android.view.WindowInsetsController(); insetsControllerValue = c }; return c }
    fun getAttributes(): WindowManager.LayoutParams = attributesValue
    fun getStatusBarColor(): Int = statusBarColorValue
    fun getLayoutInflater(): android.view.LayoutInflater = android.view.LayoutInflater(contextValue)
    fun setAttributes(attrs: WindowManager.LayoutParams) { attributesValue = attrs }
    fun getContext(): Context? = contextValue
    fun peekDecorView(): View? = decorViewValue
    fun getCurrentFocus(): View? { val d = decorViewValue; val f = d.findFocus(); return f ?: d }
    fun getWindowManager(): WindowManager = android.content.Context.windowManagerInstance()
    fun hasFeature(f: Int): Boolean = true
    fun setCallback(cb: Callback?) { callbackValue = cb }
    fun getCallback(): Callback? = callbackValue

    interface Callback
    class LayoutParams {
        var width: Int = -1
        var height: Int = -1
    }
    companion object {
        const val FEATURE_NO_TITLE = 1
        const val FEATURE_ACTION_BAR = 8
        const val FEATURE_ACTION_BAR_OVERLAY = 9
        const val FEATURE_CONTENT_TRANSITIONS = 12
    }
}


open class FrameLayout : ViewGroup {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: android.util.AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int, defStyleRes: Int) : super(context, attrs, defStyleAttr, defStyleRes)
    class LayoutParams : ViewGroup.MarginLayoutParams {
        var gravity: Int = -1
        constructor(w: Int, h: Int) : super(w, h)
        constructor(source: ViewGroup.LayoutParams) : super(source.width, source.height)
    }
    override fun generateLayoutParams(attrs: android.util.AttributeSet?): ViewGroup.LayoutParams = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        var maxW = 0; var maxH = 0
        val wMode = MeasureSpec.getMode(widthMeasureSpec)
        val hMode = MeasureSpec.getMode(heightMeasureSpec)
        // A parent that has not resolved its own size yet gives children
        // AT_MOST with size 0; treat that as UNSPECIFIED so wrap-content
        // children (RecyclerView etc.) can measure at their natural size.
        val wUnspec = wMode == MeasureSpec.UNSPECIFIED || (wMode == MeasureSpec.AT_MOST && w == 0)
        val hUnspec = hMode == MeasureSpec.UNSPECIFIED || (hMode == MeasureSpec.AT_MOST && h == 0)
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            if (c.getVisibility() == View.GONE) continue
            if (wUnspec || hUnspec) {
                // Wrap-content parent: let the child measure itself naturally
                // (Android FrameLayout gives UNSPECIFIED children a 0-size or
                // UNSPECIFIED spec rather than forcing EXACTLY 0).
                val cw = if (wUnspec) MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED) else MeasureSpec.makeMeasureSpec(w, MeasureSpec.AT_MOST)
                val ch = if (hUnspec) MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED) else MeasureSpec.makeMeasureSpec(h, MeasureSpec.AT_MOST)
                c.measure(cw, ch)
            } else if (isAppCompatActionBarLayout()) {
                // AppCompat ActionBarContainer/ContentFrameLayout rely on
                // Android FrameLayout.measureChildWithMargins semantics: a
                // wrap_content child (e.g. Toolbar) must not be stretched to
                // fill the parent (which would push the content area to 0).
                val lp = c.getLayoutParams()
                val cw = getChildMeasureSpec(widthMeasureSpec, mPaddingLeft + mPaddingRight, lp?.width ?: ViewGroup.LayoutParams.WRAP_CONTENT)
                val ch = getChildMeasureSpec(heightMeasureSpec, mPaddingTop + mPaddingBottom, lp?.height ?: ViewGroup.LayoutParams.WRAP_CONTENT)
                c.measure(cw, ch)
            } else if (c.measuredWidth > 0) {
                c.measure(MeasureSpec.makeMeasureSpec(c.measuredWidth, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(c.measuredHeight, MeasureSpec.EXACTLY))
            } else {
                c.measure(MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY))
            }
            maxW = maxOf(maxW, c.measuredWidth); maxH = maxOf(maxH, c.measuredHeight)
        }
        if (isAppCompatActionBarLayout() && (wMode == MeasureSpec.AT_MOST || hMode == MeasureSpec.AT_MOST)) {
            // Wrap-content AppCompat container: use the children's measured
            // extent (clamped to the AT_MOST size) rather than falling back to
            // the parent's spec size (which made ActionBarContainer claim the
            // full window height and pushed the content area to 0).
            val rw = if (wMode == MeasureSpec.AT_MOST) minOf(maxW, w) else if (maxW > 0) maxW else w
            val rh = if (hMode == MeasureSpec.AT_MOST) minOf(maxH, h) else if (maxH > 0) maxH else h
            setMeasuredDimension(rw, rh)
        } else {
            setMeasuredDimension(if (wUnspec) maxW else if (maxW > 0) maxW else w, if (hUnspec) maxH else if (maxH > 0) maxH else h)
        }
    }
    private fun isAppCompatActionBarLayout(): Boolean {
        val n = this.javaClass.name
        return n.contains("ActionBarContainer") || n.contains("ContentFrameLayout") || n.contains("ActionBarOverlayLayout")
    }
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            if (c.getVisibility() == View.GONE) continue
            c.layout(l, t, l + c.measuredWidth, t + c.measuredHeight)
        }
    }
}

open class LinearLayout : ViewGroup {
    var orientationValue: Int = VERTICAL
    private var gravityValue: Int = -1
    private var weightSumValue: Float = 0f
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: android.util.AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    fun setOrientation(o: Int) { orientationValue = o }
    fun getOrientation(): Int = orientationValue
    fun setGravity(g: Int) { gravityValue = g }
    fun getGravity(): Int = gravityValue
    fun setWeightSum(w: Float) { weightSumValue = w }
    fun getWeightSum(): Float = weightSumValue
    open class LayoutParams : ViewGroup.MarginLayoutParams {
        open var weight: Float = 0f
        var gravity: Int = -1
        constructor(w: Int, h: Int) : super(w, h)
        constructor(source: ViewGroup.LayoutParams) : super(source.width, source.height)
        constructor(source: ViewGroup.MarginLayoutParams) : super(source.width, source.height) {
            if (source is LayoutParams) { weight = source.weight; gravity = source.gravity }
        }
    }
    override fun generateLayoutParams(attrs: android.util.AttributeSet?): ViewGroup.LayoutParams {
        val lp = LayoutParams(android.view.ViewGroup.LayoutParams.widthOf(attrs), android.view.ViewGroup.LayoutParams.heightOf(attrs))
        if (attrs != null) {
            for (i in 0 until attrs.getAttributeCount()) {
                val name = attrs.getAttributeName(i)
                if (name == "layout_weight") {
                    val raw = attrs.getAttributeValue(i)
                    lp.weight = raw?.toFloatOrNull() ?: 0f
                } else if (name == "layout_gravity") {
                    val raw = attrs.getAttributeValue(i)
                    lp.gravity = raw?.toIntOrNull() ?: -1
                }
            }
        }
        return lp
    }
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val h = MeasureSpec.getSize(heightMeasureSpec)
        val wMode = MeasureSpec.getMode(widthMeasureSpec)
        val hMode = MeasureSpec.getMode(heightMeasureSpec)
        val vertical = orientationValue == VERTICAL
        val weightMainExact = if (vertical) hMode == MeasureSpec.EXACTLY else wMode == MeasureSpec.EXACTLY
        var totalW = 0; var totalH = 0; var maxW = 0; var maxH = 0
        // First pass: measure non-weighted children; collect weighted ones so
        // they share the remaining main-axis space (Android LinearLayout
        // weight semantics: weight children get remaining = size - sum(other)).
        val weighted = ArrayList<View>()
        val weightValues = ArrayList<Float>()
        var weightSum = 0f
        for (i in 0 until getChildCount()) {
            val c = getChildAt(i) ?: continue
            if (c.getVisibility() == View.GONE) continue
            val lpAny = c.getLayoutParams()
            val lpW = lpAny?.width ?: ViewGroup.LayoutParams.WRAP_CONTENT
            val lpH = lpAny?.height ?: ViewGroup.LayoutParams.WRAP_CONTENT
            val lpWeight = (lpAny as? LayoutParams)?.weight ?: 0f
            val isDrawer = c.javaClass.name.contains("DrawerLayout")
            // Weight shares the remaining main-axis space. Defer children whose
            // main-axis layout size is WRAP_CONTENT / unset; children requesting
            // MATCH_PARENT keep the legacy EXACTLY(full parent) measurement
            // (DrawerLayout requires EXACTLY and must not be measured UNSPECIFIED).
            val mainWrap = if (vertical) lpH == ViewGroup.LayoutParams.WRAP_CONTENT else lpW == ViewGroup.LayoutParams.WRAP_CONTENT
            val mainFixedPos = if (vertical) lpH > 0 else lpW > 0
            if (lpWeight > 0f && weightMainExact && !isDrawer && !mainFixedPos && (mainWrap || (vertical && lpH == 0) || (!vertical && lpW == 0))) {
                weighted.add(c); weightValues.add(lpWeight); weightSum += lpWeight
                // Natural first pass: UNSPECIFIED on the main axis.
                val crossWSpec = if (lpW == ViewGroup.LayoutParams.MATCH_PARENT) MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY)
                    else MeasureSpec.makeMeasureSpec(if (lpW > 0) lpW else w, MeasureSpec.AT_MOST)
                val crossHSpec = if (lpH == ViewGroup.LayoutParams.MATCH_PARENT) MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY)
                    else MeasureSpec.makeMeasureSpec(if (lpH > 0) lpH else h, MeasureSpec.AT_MOST)
                if (vertical) c.measure(crossWSpec, MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED))
                else c.measure(MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED), crossHSpec)
                totalW += c.measuredWidth; totalH += c.measuredHeight
                if (c.measuredWidth > maxW) maxW = c.measuredWidth
                if (c.measuredHeight > maxH) maxH = c.measuredHeight
                continue
            }
            val cw = if (lpW > 0) lpW else w
            val ch = if (lpH > 0) lpH else h
            // Android getChildMeasureSpec: a child under an UNSPECIFIED parent
            // axis is measured with UNSPECIFIED too (e.g. ScrollView measuring
            // its content vertically), not AT_MOST 0.
            // A DrawerLayout child always wants an EXACTLY parent (it throws
            // "DrawerLayout must be measured with MeasureSpec.EXACTLY" otherwise);
            // when the parent is UNSPECIFIED (e.g. inside a ScrollView), fall
            // back to the parent's current measured size.
            val wBase = if (wMode == MeasureSpec.UNSPECIFIED) if (measuredWidth > 0) measuredWidth else 0 else w
            val hBase = if (hMode == MeasureSpec.UNSPECIFIED) if (measuredHeight > 0) measuredHeight else 0 else h
            val wSpec = if (isDrawer) MeasureSpec.makeMeasureSpec(if (wMode == MeasureSpec.EXACTLY) w else maxOf(wBase, if (lpW > 0) lpW else 360), MeasureSpec.EXACTLY)
            else if (lpW == ViewGroup.LayoutParams.MATCH_PARENT && wMode == MeasureSpec.EXACTLY) MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY)
            else if (wMode == MeasureSpec.UNSPECIFIED) MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED)
            else MeasureSpec.makeMeasureSpec(cw, MeasureSpec.AT_MOST)
            val hSpec = if (isDrawer) MeasureSpec.makeMeasureSpec(if (hMode == MeasureSpec.EXACTLY) h else maxOf(hBase, 640), MeasureSpec.EXACTLY)
            else if (lpH == ViewGroup.LayoutParams.MATCH_PARENT && hMode == MeasureSpec.EXACTLY) MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY)
            else if (hMode == MeasureSpec.UNSPECIFIED) MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED)
            else MeasureSpec.makeMeasureSpec(ch, MeasureSpec.AT_MOST)
            c.measure(wSpec, hSpec)
            totalW += c.measuredWidth; totalH += c.measuredHeight
            if (c.measuredWidth > maxW) maxW = c.measuredWidth
            if (c.measuredHeight > maxH) maxH = c.measuredHeight
        }
        if (weighted.isNotEmpty() && weightSum > 0f) {
            val parentMain = if (vertical) h else w
            var used = 0
            for (i in 0 until getChildCount()) {
                val c = getChildAt(i) ?: continue
                if (c.getVisibility() == View.GONE) continue
                if (weighted.contains(c)) continue
                used += if (vertical) c.measuredHeight else c.measuredWidth
            }
            val remaining = (parentMain - used).coerceAtLeast(0)
            val denom = if (weightSumValue > 0f) weightSumValue else weightSum
            for (k in weighted.indices) {
                val c = weighted[k]
                val share = (remaining * weightValues[k] / denom).toInt()
                if (vertical) {
                    val lp = c.getLayoutParams()
                    val lpW = lp?.width ?: ViewGroup.LayoutParams.WRAP_CONTENT
                    val wSpec = if (lpW == ViewGroup.LayoutParams.MATCH_PARENT && wMode == MeasureSpec.EXACTLY)
                        MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY)
                    else MeasureSpec.makeMeasureSpec(if (lpW > 0) lpW else w, MeasureSpec.AT_MOST)
                    c.measure(wSpec, MeasureSpec.makeMeasureSpec(share, MeasureSpec.EXACTLY))
                } else {
                    val lp = c.getLayoutParams()
                    val lpH = lp?.height ?: ViewGroup.LayoutParams.WRAP_CONTENT
                    val hSpec = if (lpH == ViewGroup.LayoutParams.MATCH_PARENT && hMode == MeasureSpec.EXACTLY)
                        MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY)
                    else MeasureSpec.makeMeasureSpec(if (lpH > 0) lpH else h, MeasureSpec.AT_MOST)
                    c.measure(MeasureSpec.makeMeasureSpec(share, MeasureSpec.EXACTLY), hSpec)
                }
            }
            totalW = 0; totalH = 0; maxW = 0; maxH = 0
            for (i in 0 until getChildCount()) {
                val c = getChildAt(i) ?: continue
                if (c.getVisibility() == View.GONE) continue
                totalW += c.measuredWidth; totalH += c.measuredHeight
                if (c.measuredWidth > maxW) maxW = c.measuredWidth
                if (c.measuredHeight > maxH) maxH = c.measuredHeight
            }
        }
        if (vertical) setMeasuredDimension(if (fixedWidth > 0) fixedWidth else maxW, if (fixedHeight > 0) fixedHeight else totalH)
        else setMeasuredDimension(if (fixedWidth > 0) fixedWidth else totalW, if (fixedHeight > 0) fixedHeight else maxH)
    }
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        if (orientationValue == VERTICAL) {
            var cursor = t
            for (i in 0 until getChildCount()) {
                val c = getChildAt(i) ?: continue
                if (c.getVisibility() == View.GONE) continue
                c.layout(l, cursor, l + c.measuredWidth, cursor + c.measuredHeight)
                cursor += c.measuredHeight
            }
        } else {
            var cursor = l
            for (i in 0 until getChildCount()) {
                val c = getChildAt(i) ?: continue
                if (c.getVisibility() == View.GONE) continue
                c.layout(cursor, t, cursor + c.measuredWidth, t + c.measuredHeight)
                cursor += c.measuredWidth
            }
        }
    }
    companion object {
        const val VERTICAL = 1
        const val HORIZONTAL = 0
    }
}

open class ViewRootImpl {
    var rootWidth: Int = android.util.DisplayInfo.width()
    var rootHeight: Int = android.util.DisplayInfo.height()
    var root: View? = null
    var viewRootImpl: View? = null
    var traversalScheduled: Boolean = false
    var lastTraversalTime: Long = 0
    var traversalCount: Int = 0
    private val pendingFrameCallbacks = ArrayList<Any?>()
    var windowFocus: Boolean = false
    private var attachDispatched: Boolean = false
    private val traversalCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            if (traversalScheduled) performTraversals()
        }
    }

    constructor(width: Int, height: Int) { rootWidth = width; rootHeight = height }
    constructor() { }

    fun setView(v: View) {
        root = v
        // As on Android, setView() only schedules a traversal. The window attach
        // (dispatchAttachedToWindow -> onAttachedToWindow) is dispatched inside the
        // first performTraversals(), immediately before measure. This ordering is
        // observable: Compose creates its initial composition during attach, so it
        // must run in the same traversal as the first measure, before any frame
        // callback (Recomposer) can recompose state ahead of that first measure.
        requestLayout()
    }
    fun getView(): View? = root
    fun getWidth(): Int = rootWidth
    fun getHeight(): Int = rootHeight

    fun scheduleTraversals() {
        if (root == null) return
        if (traversalScheduled) return
        traversalScheduled = true
        // Post the traversal as a Choreographer frame callback, as Android does.
        // Callbacks run in FIFO order within a frame, so a traversal scheduled at
        // attach time runs before frame callbacks posted later (e.g. Recomposer).
        Choreographer.postFrameCallback(traversalCallback)
    }
    fun requestLayout() {
        val v = root
        if (v != null) v.requestLayout()
        scheduleTraversals()
    }
    fun invalidate() { scheduleTraversals() }

    /** Run one full traversal (measure -> layout -> draw -> render). */
    fun performTraversals(): Boolean {
        val v = root ?: return false
        traversalScheduled = false
        Choreographer.removeFrameCallback(traversalCallback)
        if (!attachDispatched) {
            attachDispatched = true
            v.setAttachedRecursive(true)
        }
        val wspec = View.MeasureSpec.makeMeasureSpec(rootWidth, View.MeasureSpec.EXACTLY)
        val hspec = View.MeasureSpec.makeMeasureSpec(rootHeight, View.MeasureSpec.EXACTLY)
        v.measure(wspec, hspec)
        v.layout(0, 0, rootWidth, rootHeight)
        // Android clears the layout-requested flag during measure/layout;
        // requestLayout() calls made afterwards (e.g. from a pre-draw listener
        // that makes a GONE view visible) must survive to schedule the next
        // traversal.
        v.clearLayoutRequestedRecursive()
        traversalCount++
        lastTraversalTime = Looper.now()
        // dispatch pre-draw / global layout observers
        val vto = v.getViewTreeObserver()
        vto.dispatchOnGlobalLayout()
        vto.dispatchOnPreDraw()
        if (System.getProperty("andr.dump.tree") != null && traversalCount <= 4) {
            val sb = StringBuilder()
            sb.append("TREE traversal=").append(traversalCount).append(" root=").append(v.javaClass.name).append("#").append(System.identityHashCode(v)).append("\n")
            fun dump(x: View, depth: Int) {
                if (depth > 14) return
                sb.append("  ".repeat(depth)).append(x.javaClass.name).append(" [").append(x.left).append(",").append(x.top).append(",").append(x.right).append(",").append(x.bottom).append("] m=").append(x.measuredWidth).append("x").append(x.measuredHeight).append(" vis=").append(x.getVisibility()).append(" id=").append(x.getId()).append(" kids=").append(x.children.size).append("\n")
                for (c in x.children) dump(c, depth + 1)
            }
            dump(v, 0)
            android.util.Log.i("TREE", sb.toString())
        }
        var ok = false
        if (v.handle != 0L) {
            val c = android.graphics.Canvas()
            c.handle = v.handle
            c.canvasWidth = rootWidth
            c.canvasHeight = rootHeight
            v.draw(c)
            ok = v.nativeRenderView(v.handle) != 0
        }
        v.clearDirtyRecursive()
        return ok
    }

    /** Dispatch a touch event through the view tree. */
    fun dispatchTouchEvent(event: android.view.MotionEvent): Boolean {
        val v = root ?: return false
        return v.dispatchTouchEvent(event)
    }
    fun dispatchKeyEvent(event: android.view.KeyEvent): Boolean {
        val v = root ?: return false
        return v.dispatchKeyEvent(event)
    }
    fun dispatchWindowFocusChanged(hasFocus: Boolean) {
        windowFocus = hasFocus
        root?.onWindowFocusChanged(hasFocus)
    }
    fun getChoreographer(): Choreographer = Choreographer.getInstance()
}

/**
 * Frame clock for the single-threaded VM. Frame callbacks are queued and
 * dispatched by the runtime frame pump (android.app.ActivityThread / host
 * main loop) using the real monotonic clock; Choreographer.getInstance() is a
 * process-wide singleton, matching Android.
 */
object Choreographer {
    interface FrameCallback {
        fun doFrame(frameTimeNanos: Long)
    }
    private var frameTimeNanos: Long = 0L
    private val callbacks = ArrayList<FrameCallback>()
    private val pendingCallbacks = ArrayList<FrameCallback>()
    private var frameScheduled: Boolean = false
    const val DEFAULT_FRAME_DELAY_NANOS: Long = 16666666L
    private var lastFrameNanos: Long = 0L

    fun postFrameCallback(cb: FrameCallback) { callbacks.add(cb); scheduleFrame() }
    fun postFrameCallbackDelayed(cb: FrameCallback, delayMillis: Long) { callbacks.add(cb); scheduleFrame() }
    fun postCallback(cb: Runnable) { pendingCallbacks.add(object : FrameCallback { override fun doFrame(frameTimeNanos: Long) { cb.run() } }); scheduleFrame() }
    fun removeFrameCallback(cb: FrameCallback) { callbacks.remove(cb) }
    fun hasCallbacks(): Boolean = callbacks.size > 0
    fun isFrameScheduled(): Boolean = frameScheduled
    private fun scheduleFrame() { frameScheduled = true }

    fun doFrame(frameTimeNanos: Long) {
        this.frameTimeNanos = frameTimeNanos
        lastFrameNanos = frameTimeNanos
        frameScheduled = false
        pendingCallbacks.addAll(callbacks)
        callbacks.clear()
        val pending = ArrayList(pendingCallbacks)
        pendingCallbacks.clear()
        for (cb in pending) cb.doFrame(frameTimeNanos)
    }
    fun getFrameTimeNanos(): Long = frameTimeNanos
    fun getFrameDelay(): Long = DEFAULT_FRAME_DELAY_NANOS
    @JvmStatic fun getInstance(): Choreographer = Choreographer
}

open class ViewStub : View() {
    var layoutResource: Int = 0
    var inflatedId: Int = -1
    fun inflate(): View? = null
}
open class TextureView : View {
    private var surfaceTextureListener: Any? = null
    constructor() : super()
    constructor(context: Context?) : super(context)
    fun setSurfaceTextureListener(l: Any?) { surfaceTextureListener = l }
    fun getSurfaceTextureListener(): Any? = surfaceTextureListener
    fun isAvailable(): Boolean = surfaceTextureListener != null
    interface SurfaceTextureListener {
        fun onSurfaceTextureAvailable(surface: android.graphics.SurfaceTexture?, width: Int, height: Int) { }
        fun onSurfaceTextureSizeChanged(surface: android.graphics.SurfaceTexture?, width: Int, height: Int) { }
        fun onSurfaceTextureDestroyed(surface: android.graphics.SurfaceTexture?): Boolean = true
        fun onSurfaceTextureUpdated(surface: android.graphics.SurfaceTexture?) { }
    }
}
open class SurfaceView : View {
    constructor() : super()
    constructor(context: Context?) : super(context)
    constructor(context: Context?, attrs: android.util.AttributeSet?) : super(context, attrs)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)
    constructor(context: Context?, attrs: android.util.AttributeSet?, defStyleAttr: Int, defStyleRes: Int) : super(context, attrs, defStyleAttr)
    private val holderCallbacks: ArrayList<Any?> = ArrayList()
    private val surfaceObj: Surface = Surface()
    private var holderW: Int = android.util.DisplayInfo.width()
    private var holderH: Int = android.util.DisplayInfo.height()
    private var holderFormat: Int = 1
    private var surfaceLifecycle: Int = 0
    private var holderCreating: Boolean = true
    private val holderValue: SurfaceHolder = object : SurfaceHolder {
        override fun getSurface(): Surface = surfaceObj
        override fun addCallback(cb: Any?) {
            if (cb != null && !holderCallbacks.contains(cb)) holderCallbacks.add(cb)
            // Notify immediately that the surface exists (like a window whose
            // surface is already created when the view attaches).
            try {
                cb?.javaClass?.getMethod("surfaceCreated", SurfaceHolder::class.java)?.invoke(cb, this)
                cb?.javaClass?.getMethod("surfaceChanged", SurfaceHolder::class.java, Int::class.javaPrimitiveType, Int::class.javaPrimitiveType, Int::class.javaPrimitiveType)?.invoke(cb, this, holderFormat, holderW, holderH)
            } catch (e: Throwable) { }
        }
        override fun removeCallback(cb: Any?) { holderCallbacks.remove(cb) }
        override fun setFixedSize(w: Int, h: Int) { holderW = w; holderH = h }
        override fun setSizeFromLayout() { holderW = android.util.DisplayInfo.width(); holderH = android.util.DisplayInfo.height() }
        override fun setFormat(f: Int) { holderFormat = f }
        override fun getSurfaceFrame(): Rect = Rect(0, 0, holderW, holderH)
        override fun lockCanvas(frame: android.graphics.Rect?): android.graphics.Canvas = surfaceObj.lockCanvas(frame)
        override fun lockCanvas(x: Int, y: Int, w: Int, h: Int): android.graphics.Canvas = surfaceObj.lockCanvas(null)
        override fun lockHardwareCanvas(): android.graphics.Canvas = surfaceObj.lockHardwareCanvas()
        override fun unlockCanvasAndPost(canvas: android.graphics.Canvas?) { surfaceObj.unlockCanvasAndPost(canvas) }
        override fun isCreating(): Boolean = holderCreating
    }
    private var holderCreated: Boolean = false
    fun setSurfaceLifecycle(strategy: Int) { surfaceLifecycle = strategy; holderCreating = strategy != 0 }
    fun getSurfaceLifecycle(): Int = surfaceLifecycle
    fun isHolderCreating(): Boolean = holderCreating
    fun getHolder(): SurfaceHolder {
        if (!holderCreated) {
            holderCreated = true
            // Deliver surfaceCreated/surfaceChanged on first access (the view is
            // usually attached by the time a render thread is started).
            val cbs = ArrayList(holderCallbacks)
            for (cb in cbs) {
                try {
                    cb?.javaClass?.getMethod("surfaceCreated", SurfaceHolder::class.java)?.invoke(cb, holderValue)
                    cb?.javaClass?.getMethod("surfaceChanged", SurfaceHolder::class.java, Int::class.javaPrimitiveType, Int::class.javaPrimitiveType, Int::class.javaPrimitiveType)?.invoke(cb, holderValue, 1, holderW, holderH)
                } catch (e: Throwable) { }
            }
        }
        return holderValue
    }
}
