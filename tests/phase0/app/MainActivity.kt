package app

import android.app.Activity
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.util.Log
import android.view.Renderer
import android.view.View

class MainActivity : Activity(), Renderer {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val v = View(96, 52)
        v.bind(this)
        val ok = v.render()
        if (ok) Log.i("andrulator", "PHASE0_ANDROID_PASS") else Log.i("andrulator", "PHASE0_ANDROID_FAIL")
    }

    override fun draw(c: Canvas, p: Paint) {
        val w = 96
        val h = 52
        c.drawRect(4, 8, w - 4, h - 8, p)
    }
}
