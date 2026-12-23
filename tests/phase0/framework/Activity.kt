package android.app

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.View
import android.view.ViewRootImpl
import android.view.Window

open class Activity : Context() {
    private var contentViewValue: View? = null
    private var windowValue: Window = Window()
    var rootView: ViewRootImpl? = null
    private var requestedOrientationValue: Int = 0
    private var titleValue: CharSequence = ""

    open fun onCreate(savedInstanceState: Bundle?) { }
    open fun onStart() { }
    open fun onResume() { }
    open fun onPause() { }
    open fun onStop() { }
    open fun onDestroy() { }
    open fun onRestart() { }
    open fun onSaveInstanceState(outState: Bundle) { }
    open fun onBackPressed() { }
    open fun onContentChanged() { }
    open fun onCreateOptionsMenu(menu: Any?): Boolean = false
    open fun onOptionsItemSelected(item: Any?): Boolean = false
    open fun onTouchEvent(event: android.view.MotionEvent): Boolean = false
    open fun onKeyDown(keyCode: Int, event: android.view.KeyEvent?): Boolean = false
    open fun dispatchTouchEvent(event: android.view.MotionEvent): Boolean {
        val v = contentViewValue
        if (v != null) return v.dispatchTouchEvent(event)
        return onTouchEvent(event)
    }

    private var contentRoot: android.view.FrameLayout? = null
    open fun setContentView(v: View) {
        contentViewValue = v
        val along = android.view.FrameLayout()
        along.setId(0x01020002) // android.R.id.content
        along.addView(v)
        (windowValue.getDecorView() as android.view.ViewGroup).addView(along)
        contentRoot = along
        val root = ViewRootImpl(96, 52)
        root.setView(windowValue.getDecorView() as View)
        rootView = root
        onContentChanged()
    }
    fun getContentViewRoot(): android.view.View = windowValue.getDecorView()
    fun setContentView(resId: Int) { }
    fun setContentView(v: View, params: android.view.ViewGroup.LayoutParams?) { setContentView(v) }
    fun getContentView(): View? = contentViewValue

    fun getString(id: Int): String = resources.getString(id)
    fun getString(id: Int, vararg args: Any?): String = resources.getString(id, *args)
    fun setTitle(t: CharSequence) { titleValue = t }
    fun setTitle(resId: Int) { }
    fun setTitleTextColor(color: Int) { }
    fun finish() { }
    fun isFinishing(): Boolean = false
    fun isDestroyed(): Boolean = false
    fun getWindow(): Window = windowValue
    fun getWindowManager(): android.view.WindowManager = android.view.WindowManager()
    fun runOnUiThread(r: Runnable) { r.run() }
    fun getLayoutInflater(): android.view.LayoutInflater = android.view.LayoutInflater()
    override fun startActivity(intent: Intent) { }
    fun setRequestedOrientation(o: Int) { requestedOrientationValue = o }
    fun getRequestedOrientation(): Int = requestedOrientationValue
    fun onWindowFocusChanged(hasFocus: Boolean) { contentViewValue?.onWindowFocusChanged(hasFocus) }
    override fun getSystemService(name: String): Any? = when (name) {
        "window" -> windowValue
        "layout_inflater" -> android.view.LayoutInflater()
        else -> super.getSystemService(name)
    }
    fun <T : View> findViewById(id: Int): T? = contentViewValue as? T
    fun getActionBar(): Any? = null
    fun requestWindowFeature(feature: Int): Boolean = true
    fun getIntent(): Intent = Intent()
    fun overridePendingTransition(a: Int, b: Int) { }
    fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) { }

    companion object {
        const val RESULT_OK = -1
        const val RESULT_CANCELED = 0
        const val RESULT_FIRST_USER = 1
    }
}

open class ComponentActivity : Activity()
open class FragmentActivity : ComponentActivity()
open class AppCompatActivity : FragmentActivity()

class Application : Context() {
    open fun onCreate() { }
    open fun onTerminate() { }
    fun registerActivityLifecycleCallbacks(cb: Any?) { }
    fun unregisterActivityLifecycleCallbacks(cb: Any?) { }
}
