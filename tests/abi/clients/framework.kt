fun main() {
    // Enums: values/ordinal/name/valueOf
    val modes = android.graphics.PorterDuff.Mode.values()
    println("modes=" + modes.map { it.name + ":" + it.ordinal }.joinToString(","))
    println("modeOf=" + android.graphics.PorterDuff.Mode.valueOf("SRC_OVER"))
    println("modeEq=" + (android.graphics.PorterDuff.Mode.SRC_OVER === android.graphics.PorterDuff.Mode.valueOf("SRC_OVER")))
    println("modeCmp=" + android.graphics.PorterDuff.Mode.SRC.ordinal + " " + android.graphics.PorterDuff.Mode.DST.ordinal)
    val timeUnit = java.util.concurrent.TimeUnit.SECONDS
    println("timeUnit=" + timeUnit.name + " " + timeUnit.ordinal + " " + timeUnit.toMillis(2))
    val vis = android.view.View.VISIBLE
    println("vis=" + vis)

    // Log (no exception; deterministic tag/level)
    android.util.Log.d("Tag", "debug msg")
    android.util.Log.i("Tag", "info msg")
    android.util.Log.w("Tag", "warn msg")
    android.util.Log.e("Tag", "err msg")
    println("log.d=" + android.util.Log.isLoggable("Tag", android.util.Log.DEBUG))
    println("log.priority=" + android.util.Log.getStackTraceString(null))

    // SystemClock / Looper
    println("uptime>=0=" + (android.os.SystemClock.uptimeMillis() >= 0))
    println("elapsed>=0=" + (android.os.SystemClock.elapsedRealtime() >= 0))
    println("looper.main=" + (android.os.Looper.getMainLooper() != null))
    println("looper.my=" + (android.os.Looper.myLooper() != null))
    println("thread.main=" + (Thread.currentThread() != null))

    // Handler / Message
    val h = android.os.Handler(android.os.Looper.getMainLooper())
    println("handler.looper=" + (h.looper != null))
    var ran = false
    val ok = h.post(object : Runnable { override fun run() { ran = true } })
    println("handler.post=" + ok)
    println("handler.hasMessages=" + h.hasMessages(0))

    // Configuration / DisplayMetrics / TypedValue
    val dm = android.util.DisplayMetrics()
    println("dm.default=" + dm.density + " " + dm.densityDpi + " " + dm.scaledDensity)
    val tv = android.util.TypedValue()
    tv.type = android.util.TypedValue.TYPE_DIMENSION
    tv.data = android.util.TypedValue.COMPLEX_UNIT_DIP shl android.util.TypedValue.COMPLEX_UNIT_SHIFT
    println("typed.complex=" + android.util.TypedValue.complexToFloat(android.util.TypedValue.COMPLEX_UNIT_DIP shl 8 or (10 shl 8)))
    println("typed.apply=" + android.util.TypedValue.applyDimension(android.util.TypedValue.COMPLEX_UNIT_DIP, 10f, dm))
    println("typed.coerce=" + tv.coerceToString())

    // Regex / Pattern / Matcher
    val p = java.util.regex.Pattern.compile("([a-z]+)([0-9]+)")
    val m = p.matcher("abc123")
    println("regex.find=" + m.find() + " g1=" + m.group(1) + " g2=" + m.group(2))
    println("regex.matches=" + java.util.regex.Pattern.matches("[0-9]+", "12345"))
    println("regex.replace=" + "a1b2".replace(Regex("[0-9]"), "#"))
    println("regex.split=" + "x,y;z".split(Regex("[,;]")))

    // Base64 / Hex
    val raw = "hello".toByteArray()
    val enc = android.util.Base64.encodeToString(raw, android.util.Base64.NO_WRAP)
    println("b64=" + enc + " dec=" + String(android.util.Base64.decode(enc, android.util.Base64.NO_WRAP)))

    // Text/format
    println("format=" + String.format("%s=%d %.2f", "x", 7, 1.5))
    println("numberFormat=" + java.text.NumberFormat.getInstance(java.util.Locale.US).format(1234567))

    println("END")
}
