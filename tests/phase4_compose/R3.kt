package app.hello
import android.app.Activity
import android.os.Bundle
import android.util.Log
import app.MyApplier
import app.runCompose

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val a = MyApplier()
        runCompose(a)
        if (a.inserted >= 2) Log.i("compose", "PHASE4_COMPOSE_PASS") else Log.i("compose", "PHASE4_COMPOSE_FAIL")
    }
}
