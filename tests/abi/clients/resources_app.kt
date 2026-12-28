// ABI client: SharedPreferences/PackageManager/Resources/Theme/TypedArray/Activity via framework-res.
fun main() {
    // SharedPreferences through an Application context (host-backed)
    val ctx = android.app.Application()
    val prefs = ctx.getSharedPreferences("abi_test_prefs", android.content.Context.MODE_PRIVATE)
    prefs.edit().clear().commit()
    prefs.edit().putString("s", "hello").putInt("i", 7).putLong("l", 123L).putFloat("f", 1.5f)
        .putBoolean("b", true).putStringSet("set", setOf("x", "y")).commit()
    println("pref.s=" + prefs.getString("s", "def") + " i=" + prefs.getInt("i", 0) + " l=" + prefs.getLong("l", 0L))
    println("pref.f=" + prefs.getFloat("f", 0f) + " b=" + prefs.getBoolean("b", false) + " set=" + prefs.getStringSet("set", null)?.sorted())
    println("pref.all=" + prefs.getAll().keys.sorted() + " contains=" + prefs.contains("s") + " " + prefs.contains("no"))
    prefs.edit().remove("s").apply()
    println("pref.afterRemove=" + prefs.contains("s"))
    // persistence across a second handle
    val prefs2 = ctx.getSharedPreferences("abi_test_prefs", android.content.Context.MODE_PRIVATE)
    println("pref.reload=" + prefs2.getInt("i", -1) + " " + prefs2.getString("s", "gone"))

    // PackageManager / package info
    val pm = ctx.packageManager
    println("pm=" + (pm != null))
    val pi = ctx.packageManager.getPackageInfo(ctx.packageName, 0)
    println("pm.pkg=" + pi.packageName)
    println("pm.version=" + (pi.versionName != null))

    // Resources: system + base display metrics
    val res = ctx.resources
    println("res=" + (res != null))
    val dm = res!!.displayMetrics
    println("res.dm=" + (dm.widthPixels > 0) + " " + (dm.heightPixels > 0) + " density=" + (dm.density > 0f))
    println("res.config=" + (res.configuration != null))
    println("res.color=" + Integer.toHexString(res.getColor(android.R.color.black)))
    println("res.str=" + res.getString(android.R.string.ok))
    println("res.dim=" + (res.getDimension(android.R.dimen.app_icon_size) > 0f))
    println("res.dimenPx=" + (res.getDimensionPixelSize(android.R.dimen.app_icon_size) > 0))
    val id = res.getIdentifier("ok", "string", "android")
    val id2 = res.getIdentifier("ok", "string", null)
    val id3 = res.getIdentifier("android:string/ok", null, null)
    println("res.id=" + id + " id2=" + id2 + " id3=" + id3 + " okId=" + android.R.string.ok)
    println("res.arr=" + (res.getStringArray(android.R.array.emailAddressTypes)?.size ?: -1))

    // Theme / TypedArray
    val theme = res.newTheme()
    theme.applyStyle(android.R.style.Theme_Material_Light, true)
    val ta = theme.obtainStyledAttributes(intArrayOf(android.R.attr.colorAccent, android.R.attr.textColorPrimary))
    println("ta.count=" + ta.length())
    println("ta.hasValue=" + ta.hasValue(0))
    println("ta.color=" + Integer.toHexString(ta.getColor(0, 0)))
    ta.recycle()
    println("theme=" + (theme != null))

    // Intent resolution basics via PackageManager
    val intent = android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse("https://example.com"))
    val resolved = ctx.packageManager.resolveActivity(intent, 0)
    println("pm.resolve=" + (resolved != null))
    val queried = ctx.packageManager.queryIntentActivities(intent, 0)
    println("pm.query=" + (queried.size >= 0))
    println("pm.feature.touch=" + ctx.packageManager.hasSystemFeature(android.content.pm.PackageManager.FEATURE_TOUCHSCREEN))
    println("pm.permission=" + ctx.checkSelfPermission(android.Manifest.permission.INTERNET))

    // Activity basics
    class MyAct : android.app.Activity()
    val act = MyAct()
    println("act=" + (act != null))
    act.setContentView(android.widget.TextView(ctx).apply { text = "hi" })
    println("act.window2=" + (act.window != null))
    println("act.window=" + (act.window != null))
    println("act.finishing=" + act.isFinishing)
    act.setResult(android.app.Activity.RESULT_OK, android.content.Intent().putExtra("r", 1))
    println("act.intent=" + (act.intent == null))

    // Notification basics
    val nm = ctx.getSystemService(android.content.Context.NOTIFICATION_SERVICE)
    println("nm=" + (nm != null))
    println("END")
}
