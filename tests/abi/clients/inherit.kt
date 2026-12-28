// ABI client: subclassing framework classes/interfaces from an SDK-compiled
// client, override dispatch, default interface methods, casts and instanceof.
fun main() {
    // 1) Implement a framework interface (TextWatcher has default no-op methods in AOSP).
    class W : android.text.TextWatcher {
        var last = ""
        override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) { last = "before" }
        override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) { last = "on" }
        override fun afterTextChanged(s: android.text.Editable?) { last = "after:" + s }
    }
    val w = W()
    val tw: android.text.TextWatcher = w
    tw.beforeTextChanged("x", 0, 1, 1)
    println("textwatch.before=" + w.last)
    tw.onTextChanged("x", 0, 1, 1)
    println("textwatch.on=" + w.last)
    val ed = android.text.SpannableStringBuilder("hi")
    tw.afterTextChanged(ed)
    println("textwatch.after=" + w.last)
    println("textwatch.isTextWatcher=" + (tw is android.text.TextWatcher))
    println("textwatch.isRunnable=" + (tw is Runnable))

    // 2) Subclass a framework class and override methods; call via base type.
    open class MyView(ctx: android.content.Context?) : android.view.View(ctx) {
        var clicks = 0
        override fun getVisibility(): Int {
            clicks += 1
            return super.getVisibility()
        }
    }
    val mv = MyView(null)
    val asView: android.view.View = mv
    println("sub.visibility=" + asView.getVisibility())
    println("sub.clicks=" + mv.clicks)
    println("sub.isView=" + (mv is android.view.View))
    println("sub.isViewGroup=" + (mv is android.view.ViewGroup))

    // 3) Interface default method from Java 8 framework interface (OnClickListener has none;
    // use java.util.Comparator which has default reversed()).
    val cmp = object : java.util.Comparator<Int> {
        override fun compare(a: Int, b: Int): Int = a.compareTo(b)
    }
    println("cmp.compare=" + cmp.compare(1, 2))
    println("cmp.reversed=" + cmp.reversed().compare(1, 2))

    // 4) Abstract adapter subclass (BaseAdapter has abstract getCount/getItem/getItemId/getView).
    class Adapter : android.widget.BaseAdapter() {
        override fun getCount(): Int = 3
        override fun getItem(position: Int): Any? = "item$position"
        override fun getItemId(position: Int): Long = position.toLong() * 10
        override fun getView(position: Int, convertView: android.view.View?, parent: android.view.ViewGroup?): android.view.View = android.view.View(null)
    }
    val ad: android.widget.Adapter = Adapter()
    println("adapter.count=" + ad.getCount())
    println("adapter.item=" + ad.getItem(2))
    println("adapter.id=" + ad.getItemId(2))
    println("adapter.hasStableIds=" + ad.hasStableIds())

    // 5) Exception subclassing and catching.
    open class MyErr(msg: String) : java.io.IOException(msg)
    try {
        throw MyErr("boom")
    } catch (e: java.io.IOException) {
        println("catch=" + e.message)
    }
    val ex: java.lang.Exception = (try { throw MyErr("b2") } catch (e: java.io.IOException) { e })
    println("catch.isIOException=" + (ex is java.io.IOException))
    println("END")
}
