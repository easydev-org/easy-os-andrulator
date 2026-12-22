package app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Composition
import androidx.compose.runtime.Applier
import androidx.compose.runtime.Recomposer
import android.util.Log

class MyApplier : Applier<Any> {
    override val current: Any get() = "root"
    var count = 0
    override fun down(node: Any) { count++ }
    override fun up() { }
    override fun insertTopDown(index: Int, instance: Any) { }
    override fun insertBottomUp(index: Int, instance: Any) {
        count++
        Log.i("compose", "insert " + instance)
    }
    override fun remove(index: Int, count: Int) { }
    override fun move(from: Int, to: Int, count: Int) { }
    override fun clear() { }
}

@Composable
fun Hello() {
    Log.i("compose", "hello @Composable")
}

fun runCompose(applier: MyApplier): Boolean {
    val rec = Recomposer(kotlin.coroutines.EmptyCoroutineContext)
    val comp = Composition(applier, rec)
    comp.setContent { Hello() }
    comp.dispose()
    return true
}
