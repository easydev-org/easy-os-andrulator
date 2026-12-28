// ABI client: View/ViewGroup/TextView/FrameLayout/LinearLayout measure/layout/layout-params/visibility/tags.
fun main() {
    // View constructors, visibility, flags, tags, ids
    val ctx: android.content.Context = android.app.Application()
    val v = android.view.View(ctx)
    println("view.size=" + v.width + "x" + v.height)
    println("view.vis=" + v.visibility + " VISIBLE=" + android.view.View.VISIBLE + " GONE=" + android.view.View.GONE)
    v.visibility = android.view.View.INVISIBLE
    println("view.vis2=" + v.visibility + " shown=" + v.isShown)
    v.visibility = android.view.View.VISIBLE
    println("view.vis3=" + v.visibility + " shown=" + v.isShown)
    v.id = 42
    println("view.id=" + v.id)
    v.tag = "mytag"
    println("view.tag=" + v.tag)
    v.setTag(7, "tag7")
    println("view.tagKey=" + v.getTag(7) + " missing=" + v.getTag(8))
    v.contentDescription = "desc"
    println("view.desc=" + v.contentDescription)
    v.alpha = 0.5f
    println("view.alpha=" + v.alpha + " tx=" + v.translationX)
    v.translationX = 10f; v.translationY = 20f
    println("view.trans=" + v.translationX + "," + v.translationY)
    v.setPadding(1, 2, 3, 4)
    println("view.pad=" + v.paddingLeft + "," + v.paddingTop + "," + v.paddingRight + "," + v.paddingBottom)
    println("view.minW=" + v.minimumWidth + " minH=" + v.minimumHeight)
    println("view.bgDefault=" + (v.background == null))
    v.setBackgroundColor(0xFF00FF00.toInt())
    println("view.bgNonnull=" + (v.background != null))
    println("view.focusable=" + v.isFocusable + " clickable=" + v.isClickable + " enabled=" + v.isEnabled)

    // Measure/layout
    val c = android.view.View(ctx)
    c.measure(android.view.View.MeasureSpec.makeMeasureSpec(100, android.view.View.MeasureSpec.EXACTLY), android.view.View.MeasureSpec.makeMeasureSpec(50, android.view.View.MeasureSpec.EXACTLY))
    println("measure=" + c.measuredWidth + "x" + c.measuredHeight + " mw=" + android.view.View.MeasureSpec.getMode(100) + " sz=" + android.view.View.MeasureSpec.getSize(100))
    c.layout(10, 20, 110, 70)
    println("layout=" + c.left + "," + c.top + "," + c.right + "," + c.bottom + " w=" + c.width + " h=" + c.height)

    // ViewGroup + LayoutParams
    val vg = android.widget.FrameLayout(ctx)
    val child = android.view.View(ctx)
    vg.addView(child)
    println("vg.count=" + vg.childCount + " idx=" + vg.indexOfChild(child) + " parent=" + (child.parent === vg))
    val lp = android.view.ViewGroup.LayoutParams(120, 80)
    val child2 = android.view.View(ctx)
    child2.layoutParams = lp
    vg.addView(child2)
    println("vg.count2=" + vg.childCount + " lp=" + child2.layoutParams?.width + "x" + child2.layoutParams?.height)
    vg.removeView(child)
    println("vg.afterRemove=" + vg.childCount + " parentNull=" + (child.parent == null))
    vg.removeAllViews()
    println("vg.afterClear=" + vg.childCount)

    // FrameLayout margins
    val fl = android.widget.FrameLayout(ctx)
    val mlp = android.widget.FrameLayout.LayoutParams(100, 50)
    mlp.setMargins(1, 2, 3, 4)
    val fchild = android.view.View(ctx)
    fchild.layoutParams = mlp
    fl.addView(fchild)
    println("fl.margins=" + mlp.leftMargin + "," + mlp.topMargin + "," + mlp.rightMargin + "," + mlp.bottomMargin + " gravity=" + mlp.gravity)
    println("fl.count=" + fl.childCount)

    // LinearLayout orientation/weight & measure
    val ll = android.widget.LinearLayout(ctx)
    ll.orientation = android.widget.LinearLayout.VERTICAL
    println("ll.orient=" + ll.orientation + " horizontal=" + android.widget.LinearLayout.HORIZONTAL)
    val tv1 = android.widget.TextView(ctx)
    tv1.text = "Hello"
    tv1.textSize = 20f
    println("tv.text=" + tv1.text + " size=" + tv1.textSize + " len=" + tv1.length())
    tv1.setTextColor(0xFF123456.toInt())
    println("tv.color=" + Integer.toHexString(tv1.currentTextColor))
    tv1.gravity = android.view.Gravity.CENTER
    println("tv.gravity=" + tv1.gravity)
    println("tv.maxLines=" + tv1.maxLines + " lines=" + tv1.lineCount)

    // LayoutParams constants
    println("lp.match=" + android.view.ViewGroup.LayoutParams.MATCH_PARENT + " wrap=" + android.view.ViewGroup.LayoutParams.WRAP_CONTENT)

    // ViewPropertyAnimator basics
    val anim = v.animate()
    anim.alpha(0.2f)
    anim.translationX(5f)
    println("anim=" + (anim != null))

    // Post to main looper
    var posted = false
    val okPost = v.post(object : Runnable { override fun run() { posted = true } })
    println("view.post=" + okPost)

    println("END")
}
