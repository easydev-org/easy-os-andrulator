package app.hello

import android.app.Activity
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Renderer
import android.view.View
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.snapshots.SnapshotStateList

class MainActivity : Activity(), Renderer {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val st: MutableState<String> = mutableStateOf("hello")
        st.value = "compose-runtime"
        val list: SnapshotStateList<Int> = mutableStateListOf()
        list.add(1)
        list.add(2)
        Log.i("compose", st.value + ":" + list.size)

        val v = View(96, 52)
        v.bind(this)
        val looper = Looper.getMainLooper()
        val handler = object : Handler(looper) {
            override fun handleMessage(msg: Looper.Message) {
                if (msg.what == 1 && v.render()) {
                    Log.i("compose", "PHASE3_COMPOSE_PASS")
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
