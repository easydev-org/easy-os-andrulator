package app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Composition
import androidx.compose.runtime.Applier
import androidx.compose.runtime.Recomposer
import androidx.compose.runtime.ComposeNode
import android.util.Log

class MyApplier : Applier<Any> {
    override val current: Any get() = "root"
    var inserted = 0
    override fun down(node: Any) { }
    override fun up() { }
    override fun insertTopDown(index: Int, instance: Any) { inserted++ }
    override fun insertBottomUp(index: Int, instance: Any) { inserted++; Log.i("compose", "insert " + instance) }
    override fun remove(index: Int, count: Int) { }
    override fun move(from: Int, to: Int, count: Int) { }
    override fun clear() { }
}

@Composable
fun Hello() {
    Log.i("compose", "hello @Composable")
    ComposeNode<Any, MyApplier>(
        factory = { "my-node" },
        update = { }
    )
}

fun runCompose(applier: MyApplier): Boolean {
    val rec = Recomposer(kotlin.coroutines.EmptyCoroutineContext)
    val comp = Composition(applier, rec)
    comp.setContent { Hello() }
    comp.dispose()
    return true
}
