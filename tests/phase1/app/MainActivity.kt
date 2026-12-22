package app.hello

import android.app.Activity
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.Renderer
import android.view.View

class MainActivity : Activity(), Renderer {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val greeting = getString(R.string.greeting)
        val accent = resources.getColor(R.color.accent)
        val label = packageName + ":" + greeting
        Log.i("andrulator", label)
        if (accent != 0xFF884400.toInt()) Log.i("andrulator", "bad color")

        val v = View(96, 52)
        v.bind(this)
        val clock = SystemClock.uptimeMillis()
        val looper = Looper.getMainLooper()
        val handler = object : Handler(looper) {
            override fun handleMessage(msg: Looper.Message) {
                Log.i("andrulator", "handler what=" + msg.what)
                if (msg.what == 1 && v.render() && clock >= 0) {
                    Log.i("andrulator", "PHASE1_ANDROID_PASS")
                }
            }
        }
        handler.sendMessage(Looper.Message(1, null))
        looper.loop(handler)
    }

    override fun draw(c: Canvas, p: Paint) {
        c.drawRect(4, 8, 92, 44, p)
    }
}
