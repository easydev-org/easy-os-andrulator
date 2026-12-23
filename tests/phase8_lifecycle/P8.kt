package app.hello

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.Choreographer
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup

/**
 * Phase 8: full Activity lifecycle + Window/ViewRootImpl scheduling + real
 * Choreographer frame clock + Looper delayed messages + touch/key input +
 * PackageManager / SharedPreferences / Bundle / Intent.
 */
class MainActivity : Activity(), View.OnClickListener, Choreographer.FrameCallback {
    private val events = StringBuilder()
    private var frames = 0
    private var clicked = 0
    private var keyed = 0
    private var delayedFired = false
    private var resumedAt = 0L
    private var savedState = false
    private var button: View? = null
    private val handler = Handler(Looper.getMainLooper())

    private fun record(s: String) { events.append(s).append(',') }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        record("create")
        val pm = getPackageManager()
        val pkg = pm.getPackageName()
        val appInfo = pm.getApplicationInfo(pkg, 0)
        val acts = pm.getActivities()
        Log.i("p8", "pm pkg=$pkg label=" + (appInfo != null) + " acts=" + acts.size)
        val intent = Intent("test.action").putExtra("n", 42).putExtra("s", "hi")
        Log.i("p8", "intent n=" + intent.getIntExtra("n", -1) + " s=" + intent.getStringExtra("s"))
        val b = Bundle()
        b.putInt("a", 7); b.putString("b", "x")
        Log.i("p8", "bundle a=" + b.getInt("a") + " b=" + b.getString("b") + " has=" + b.containsKey("a"))
        val sp = getSharedPreferences("p8", 0)
        sp.edit().putInt("count", 3).apply()
        Log.i("p8", "prefs count=" + sp.getInt("count", 0))

        val root = ViewGroup(96, 52)
        root.setBackgroundColor(0xFF101010.toInt())
        val v = View(96, 52)
        v.setBackgroundColor(0xFF224466.toInt())
        v.setClickable(true)
        v.setOnClickListener(this)
        v.setOnKeyListener(object : View.OnKeyListener {
            override fun onKey(view: View, keyCode: Int, event: KeyEvent): Boolean {
                if (keyCode == KeyEvent.KEYCODE_ENTER) { keyed++; record("key"); return true }
                return false
            }
        })
        button = v
        root.addView(v)
        setContentView(root)
        Log.i("p8", "content root children=" + root.getChildCount())
    }

    override fun onStart() { super.onStart(); record("start") }
    override fun onResume() {
        super.onResume(); record("resume"); resumedAt = SystemClock.uptimeMillis()
        Choreographer.getInstance().postFrameCallback(this)
        handler.postDelayed({ delayedFired = true; record("delayed") }, 30)
        handler.post { record("posted") }
    }
    override fun onPause() { super.onPause(); record("pause") }
    override fun onStop() { super.onStop(); record("stop") }
    override fun onDestroy() { super.onDestroy(); record("destroy"); validate() }
    override fun onSaveInstanceState(outState: Bundle?) { super.onSaveInstanceState(outState!!); savedState = true }
    override fun onWindowFocusChanged(hasFocus: Boolean) { super.onWindowFocusChanged(hasFocus); record("focus=" + hasFocus) }
    override fun onClick(v: View) { clicked++; record("click") }

    override fun doFrame(frameTimeNanos: Long) {
        frames++
        record("frame" + frames)
        if (frames == 2) {
            val now = SystemClock.uptimeMillis()
            val down = MotionEvent.obtain(0L, now, MotionEvent.ACTION_DOWN, 10f, 10f, 0)
            val up = MotionEvent.obtain(0L, now + 30, MotionEvent.ACTION_UP, 10f, 10f, 0)
            val a = dispatchTouchEvent(down)
            val b = dispatchTouchEvent(up)
            Log.i("p8", "tap dispatched=" + (a || b) + " action=" + down.getAction() + "," + up.getAction())
            val kd = KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER)
            val handled = button?.dispatchKeyEvent(kd) ?: false
            Log.i("p8", "key handled=" + handled)
            button?.invalidate()
        }
        if (frames == 3) {
            button?.setBackgroundColor(0xFFCC3300.toInt())
            button?.invalidate()
        }
        if (frames >= 4) { finish(); return }
        Choreographer.getInstance().postFrameCallback(this)
    }

    private fun validate() {
        val chain = events.toString()
        Log.i("p8", "events=" + chain)
        val hasLifecycle = chain.contains("create") && chain.contains("start") && chain.contains("resume") &&
            chain.contains("pause") && chain.contains("stop") && chain.contains("destroy")
        val ok = hasLifecycle && clicked >= 1 && keyed >= 1 && frames >= 3 && delayedFired &&
            savedState && resumedAt >= 0
        Log.i("p8", "frames=" + frames + " clicked=" + clicked + " keyed=" + keyed + " delayed=" + delayedFired + " saved=" + savedState)
        if (ok) Log.i("p8", "PHASE8_LIFECYCLE_PASS") else Log.i("p8", "PHASE8_LIFECYCLE_FAIL")
    }
}
