package app.hello

import android.app.Activity
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import app.hello.R
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Renderer
import android.view.View

class MainActivity : Activity(), Renderer {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val name = getString(R.string.greeting)
        val nums = listOf(1, 2, 3, 4)
        val total = nums.sum()
        val joined = nums.joinToString(",")
        Log.i("andrulator", "name=$name total=$total joined=$joined len=${joined.length}")
        val v = View(96, 52)
        v.bind(this)
        val looper = Looper.getMainLooper()
        val handler = object : Handler(looper) {
            override fun handleMessage(msg: Looper.Message) {
                if (msg.what == 1 && total == 10 && v.render()) Log.i("andrulator", "PHASE1_STDLIB_PASS")
            }
        }
        handler.sendMessage(Looper.Message(1, null))
        looper.loop(handler)
    }
    override fun draw(c: Canvas, p: Paint) { c.drawRect(4, 8, 92, 44, p) }
}
