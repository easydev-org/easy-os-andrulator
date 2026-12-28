// ABI client: Animator/Bitmap PNG compress+decode/Drawable+StateListDrawable/Handler+Message/Choreographer/Activity/IntentFilter.
fun main() {
    val ctx = android.app.Application()
    // Animators
    val anim = android.animation.ValueAnimator.ofFloat(0f, 10f)
    anim.duration = 100
    anim.setInterpolator(android.view.animation.LinearInterpolator())
    var updates = 0
    val listener = object : android.animation.AnimatorListenerAdapter() {
        override fun onAnimationStart(a: android.animation.Animator) { updates += 100 }
        override fun onAnimationEnd(a: android.animation.Animator) { updates += 1 }
    }
    anim.addListener(listener)
    anim.start()
    println("anim=" + anim.isRunning + " updates=" + updates + " dur=" + anim.duration)
    val set = android.animation.AnimatorSet()
    set.playTogether(anim)
    println("animset=" + (set != null))
    val objAnim = android.animation.ObjectAnimator.ofFloat(android.view.View(ctx), "alpha", 0f, 1f)
    println("objAnim=" + (objAnim != null))

    // BitmapFactory PNG round-trip
    val bmp = android.graphics.Bitmap.createBitmap(8, 6, android.graphics.Bitmap.Config.ARGB_8888)
    bmp.eraseColor(0xFF336699.toInt())
    bmp.setPixel(1, 1, 0xFFFF0000.toInt())
    val bos = java.io.ByteArrayOutputStream()
    println("compress=" + bmp.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, bos) + " size=" + bos.size())
    val bytes = bos.toByteArray()
    val opts = android.graphics.BitmapFactory.Options()
    opts.inJustDecodeBounds = true
    android.graphics.BitmapFactory.decodeByteArray(bytes, 0, bytes.size, opts)
    println("bounds=" + opts.outWidth + "x" + opts.outHeight + " mime=" + opts.outMimeType)
    val dec = android.graphics.BitmapFactory.decodeByteArray(bytes, 0, bytes.size)
    println("decoded=" + dec?.width + "x" + dec?.height + " pixel=" + Integer.toHexString(dec?.getPixel(1, 1) ?: 0))
    val scaled = android.graphics.Bitmap.createScaledBitmap(dec!!, 4, 3, false)
    println("scaled=" + scaled.width + "x" + scaled.height)

    // Drawable
    val cd = android.graphics.drawable.ColorDrawable(0xFF00FF00.toInt())
    println("color.drawable=" + Integer.toHexString(cd.color) + " boundsInitial=" + cd.bounds.isEmpty)
    cd.setBounds(0, 0, 10, 10)
    println("color.bounds=" + cd.bounds.width() + "x" + cd.bounds.height())
    val gd = android.graphics.drawable.GradientDrawable()
    gd.setColor(0xFF0000FF.toInt())
    gd.setCornerRadius(4f)
    gd.setStroke(2, 0xFF000000.toInt())
    gd.setBounds(0, 0, 20, 20)
    println("gradient=" + (gd != null) + " alpha=" + gd.alpha)
    val sd = android.graphics.drawable.StateListDrawable()
    sd.addState(intArrayOf(android.R.attr.state_pressed), cd)
    sd.addState(intArrayOf(), gd)
    sd.setState(intArrayOf())
    println("statelist=" + (sd.current != null) + " count=" + sd.stateCount)
    val shape = android.graphics.drawable.ShapeDrawable()
    println("shape=" + (shape != null))
    val layer = android.graphics.drawable.LayerDrawable(arrayOf(cd, gd))
    println("layer.count=" + layer.numberOfLayers)
    val inset = android.graphics.drawable.InsetDrawable(cd, 2)
    println("inset=" + (inset != null))

    // Handler / Looper message handling
    val looper = android.os.Looper.getMainLooper()
    val h = android.os.Handler(looper)
    val ran = ArrayList<String>()
    val r1 = Runnable { ran.add("r1") }
    h.post(r1)
    h.removeCallbacks(r1)
    var delayed = false
    h.postDelayed(Runnable { delayed = true }, 50)
    println("handler.post=" + h.postAtTime(Runnable { ran.add("r2") }, android.os.SystemClock.uptimeMillis()))

    // Message with Bundle data
    val m = android.os.Message.obtain()
    m.what = 3
    val data = android.os.Bundle(); data.putString("k", "v")
    m.data = data
    println("msg.data=" + m.data.getString("k") + " peek=" + (m.peekData() != null))

    // Choreographer callbacks
    val choreo = android.view.Choreographer.getInstance()
    var frame = false
    choreo.postFrameCallback(object : android.view.Choreographer.FrameCallback { override fun doFrame(frameTimeNanos: Long) { frame = true } })
    println("choreo=" + (choreo != null))

    // Activity lifecycle via a subclass
    class Act : android.app.Activity() {
        var created = false; var started = false; var resumed = false; var paused = false; var stopped = false; var destroyed = false
        override fun onCreate(savedInstanceState: android.os.Bundle?) { super.onCreate(savedInstanceState); created = true }
        override fun onStart() { super.onStart(); started = true }
        override fun onResume() { super.onResume(); resumed = true }
        override fun onPause() { super.onPause(); paused = true }
        override fun onStop() { super.onStop(); stopped = true }
        override fun onDestroy() { super.onDestroy(); destroyed = true }
    }
    val act = Act()
    println("act.created=" + act.created + " window=" + (act.window != null))

    // IntentFilter match + Intent helpers
    val inf = android.content.IntentFilter(android.content.Intent.ACTION_SEND)
    inf.addCategory(android.content.Intent.CATEGORY_DEFAULT)
    inf.addDataType("text/plain")
    println("filter.matchAction=" + inf.matchAction(android.content.Intent.ACTION_SEND) + " matchCat=" + inf.matchCategories(setOf(android.content.Intent.CATEGORY_DEFAULT)))
    val i = android.content.Intent(android.content.Intent.ACTION_SEND)
    i.type = "text/plain"
    i.putExtra(android.content.Intent.EXTRA_TEXT, "hello")
    println("intent.type=" + i.type + " text=" + i.getStringExtra(android.content.Intent.EXTRA_TEXT))
    println("intent.hasCategory=" + i.hasCategory(android.content.Intent.CATEGORY_DEFAULT))
    println("intent.flagsAdd=" + (i.addFlags(1) === i))
    i.setFlags(i.flags or 2)
    println("intent.flags=" + i.flags)

    println("END")
}
