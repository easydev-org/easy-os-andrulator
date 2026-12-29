// ABI client: android.view real state through the public SDK surface
// (ViewGroup focus, AccessibilityDelegate, Animation, interpolators,
// WindowInsetsAnimation, DisplayCutout, ContentInfo, AutofillValue,
// TextClassification, AccessibilityNodeInfo CollectionInfo/RangeInfo/AccessibilityAction,
// SurfaceView/TextureView, EditorInfo/BaseInputConnection/InputConnectionWrapper,
// InputContentInfo, TextAttribute, CaptioningManager, ViewPropertyAnimator).
fun main() {
    val ctx = android.app.Application()

    // ViewGroup children + focus
    val parent = android.widget.FrameLayout(ctx)
    val v1 = android.view.View(ctx)
    val v2 = android.view.View(ctx)
    parent.addView(v1); parent.addView(v2)
    println("vg.count=" + parent.getChildCount() + " child1=" + (parent.getChildAt(1) === v2))
    v1.setFocusable(true)
    println("view.focus=" + v1.requestFocus() + " focused=" + v1.isFocused())
    v1.clearFocus()
    println("view.focus2=" + v1.isFocused() + " findNull=" + (v1.findFocus() == null))

    // AccessibilityDelegate + events
    var sentType = -1
    val delegate = object : android.view.View.AccessibilityDelegate() {
        override fun sendAccessibilityEvent(host: android.view.View, eventType: Int) { sentType = eventType; super.sendAccessibilityEvent(host, eventType) }
    }
    v1.setAccessibilityDelegate(delegate)
    v1.sendAccessibilityEvent(android.view.accessibility.AccessibilityEvent.TYPE_VIEW_CLICKED)
    println("a11y.event=" + sentType + " delegate=" + (v1.getAccessibilityDelegate() === delegate))
    val ci = android.view.accessibility.AccessibilityNodeInfo.CollectionInfo.obtain(3, 2, true, 1)
    println("collection=" + ci.getRowCount() + "," + ci.getColumnCount() + "," + ci.isHierarchical() + "," + ci.getSelectionMode())
    val ri = android.view.accessibility.AccessibilityNodeInfo.RangeInfo.obtain(1, 0f, 10f, 4f)
    println("range=" + ri.getType() + "," + ri.getMin() + "," + ri.getMax() + "," + ri.getCurrent())
    val action = android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction(42, "go")
    println("action=" + action.getId() + " " + action.getLabel())

    // Animation + interpolators
    var animStart = 0; var animEnd = 0
    val anim = object : android.view.animation.Animation() {
        override fun applyTransformation(interpolatedTime: Float, t: android.view.animation.Transformation?) { t?.setAlpha(interpolatedTime) }
    }
    anim.setDuration(100L)
    anim.setInterpolator(android.view.animation.LinearInterpolator())
    anim.setAnimationListener(object : android.view.animation.Animation.AnimationListener {
        override fun onAnimationStart(a: android.view.animation.Animation?) { animStart++ }
        override fun onAnimationEnd(a: android.view.animation.Animation?) { animEnd++ }
        override fun onAnimationRepeat(a: android.view.animation.Animation?) { }
    })
    anim.start()
    val tr = android.view.animation.Transformation()
    println("anim.more=" + anim.getTransformation(100L, tr) + " alpha=" + tr.getAlpha() + " ended=" + anim.hasEnded() + " cb=" + animStart + "," + animEnd)
    anim.reset()
    println("anim.reset=" + anim.hasStarted() + "," + anim.hasEnded())
    val pi = android.view.animation.PathInterpolator(0.25f, 0.1f, 0.25f, 1f)
    println("interp=" + pi.getInterpolation(0f) + "," + pi.getInterpolation(1f) + " mid=" + (pi.getInterpolation(0.5f) > 0.5f))
    println("linear=" + android.view.animation.LinearInterpolator().getInterpolation(0.5f) + " accel=" + android.view.animation.AccelerateInterpolator().getInterpolation(0.5f))

    // WindowInsetsAnimation / DisplayCutout
    val wia = android.view.WindowInsetsAnimation(3, android.view.animation.LinearInterpolator(), 200L)
    wia.setFraction(0.25f)
    println("wia=" + wia.getTypeMask() + "," + wia.getFraction() + "," + wia.getInterpolatedFraction() + "," + wia.getDurationMillis())
    val dc = android.view.DisplayCutout(android.graphics.Insets.of(1, 2, 3, 4), android.graphics.Rect(0, 0, 10, 5), null, null, null)
    println("cutout=" + dc.getSafeInsetLeft() + "," + dc.getSafeInsetTop() + "," + dc.getSafeInsetRight() + "," + dc.getSafeInsetBottom() + " rects=" + dc.getBoundingRects().size)

    // ContentInfo
    val clip = android.content.ClipData.newPlainText("l", "t")
    val info = android.view.ContentInfo.Builder(clip, 2).setFlags(3).build()
    println("contentInfo=" + info.getSource() + "," + info.getFlags())

    // AutofillValue
    println("autofillValue=" + android.view.autofill.AutofillValue.forText("x").isText() + "," + android.view.autofill.AutofillValue.forToggle(true).isToggle() + "," + android.view.autofill.AutofillValue.forList(2).isList() + "," + android.view.autofill.AutofillValue.forList(2).getListValue())

    // TextClassification via public Builder
    val tc = android.view.textclassifier.TextClassification.Builder().setText("hello").setEntityType("PERSON", 0.9f).setEntityType("URL", 0.5f).setLabel("label").setId("id1").build()
    println("tc=" + tc.getText() + " n=" + tc.getEntityCount() + " e0=" + tc.getEntity(0) + " score=" + tc.getConfidenceScore("PERSON") + " label=" + tc.getLabel() + " id=" + tc.getId())

    // ViewPropertyAnimator via View.animate()
    val va = v1.animate().alpha(0.5f).translationX(3f).setDuration(120L).setStartDelay(10L)
    println("vpa.duration=" + va.getDuration() + " startDelay=" + va.getStartDelay())

    // SurfaceView / TextureView / Surface
    val sv = android.view.SurfaceView(ctx)
    val holder = sv.getHolder()
    holder.setFixedSize(320, 240); holder.setFormat(2)
    val c = holder.lockCanvas(null)
    holder.unlockCanvasAndPost(c)
    println("surface=" + holder.getSurfaceFrame().width() + "x" + holder.getSurfaceFrame().height() + " valid=" + holder.getSurface().isValid())
    val tv = android.view.TextureView(ctx)
    println("texture.available=" + tv.isAvailable())

    // InputMethod: EditorInfo / BaseInputConnection / InputConnectionWrapper / InputContentInfo
    val ei = android.view.inputmethod.EditorInfo()
    ei.initialSelStart = 2; ei.initialSelEnd = 4
    ei.setInitialSurroundingSubText("abcdef", 0)
    println("editorInfo=" + ei.getInitialTextBeforeCursor(2, 0) + "|" + ei.getInitialSelectedText(0) + "|" + ei.getInitialTextAfterCursor(2, 0))
    val bic = android.view.inputmethod.BaseInputConnection(v1, false)
    bic.commitText("abc", 1)
    val kev = android.view.KeyEvent(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.KEYCODE_A)
    println("bic=" + bic.sendKeyEvent(kev) + "," + bic.getTextBeforeCursor(10, 0))
    val wrapper = android.view.inputmethod.InputConnectionWrapper(null, true)
    println("wrapper=" + wrapper.performPrivateCommand("cmd", null))

    // CaptioningManager via system service
    val cm = ctx.getSystemService(android.content.Context.CAPTIONING_SERVICE) as android.view.accessibility.CaptioningManager
    println("captioning=" + cm.isEnabled() + " fontScale=" + cm.getFontScale())

    println("END")
}
