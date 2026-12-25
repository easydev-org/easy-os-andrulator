package app.hello

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 15: auto-stub fallback for missing Android/AndroidX APIs.
 * Compiled against an SDK-only declaration (sdkstubs.kt) that is NOT part of
 * our runtime framework, so the DEX references an unknown class, its methods
 * and static fields; the VM must synthesize stubs instead of failing.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // 1) unknown android.* class instantiated by the app -> auto-stub class
        val metrics = android.view.WindowMetricsEx()
        // 2) unknown methods on it -> generic stub defaults
        val bounds = metrics.getBounds()
        val density = metrics.getDensity()
        // 3) missing static field on the unknown class -> dynamic static field
        val maxBounds = android.view.WindowMetricsEx.MAX_BOUNDS
        // 4) an app subclass of the unknown class: overrides dispatch normally
        val sub = object : android.view.WindowMetricsEx() {
            override fun getDensity(): Int = 42
        }
        Log.i("p15", "density=" + density + " max=" + maxBounds + " bounds=" + (bounds != null) + " sub=" + sub.getDensity())
        if (density == 0 && bounds != null && sub.getDensity() == 42) Log.i("p15", "PHASE15_STUB_PASS")
        else Log.i("p15", "PHASE15_STUB_FAIL")

        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF225522.toInt())
        root.addView(v)
        setContentView(root)
    }
}
