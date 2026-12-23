package app.hello

import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.util.Log
import android.view.Renderer
import android.view.View
import android.view.ViewGroup
import android.view.ViewRootImpl
import androidx.compose.runtime.Applier
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Composition
import androidx.compose.runtime.ComposeNode
import androidx.compose.runtime.Recomposer
import android.app.Activity

/** Applier that materialises Compose nodes as android.view.View children. */
class ViewApplier(val root: ViewGroup) : Applier<View> {
    override val current: View get() = root
    var inserted = 0

    override fun down(node: View) { }
    override fun up() { }
    override fun insertTopDown(index: Int, instance: View) { }
    override fun insertBottomUp(index: Int, instance: View) {
        root.addView(instance)
        inserted++
        Log.i("ui", "insert view " + instance.width + "x" + instance.height + " color=" + instance.getBackgroundColor())
    }
    override fun remove(index: Int, count: Int) { }
    override fun move(from: Int, to: Int, count: Int) { }
    override fun clear() { root.removeAllViews() }
}

@Composable
fun RectNode(w: Int, h: Int, color: Int) {
    ComposeNode<View, ViewApplier>(
        factory = {
            val v = View(w, h)
            v.setBackgroundColor(color)
            v
        },
        update = { }
    )
}

@Composable
fun App() {
    RectNode(60, 20, 0xFF336699.toInt())
    RectNode(30, 12, 0xFFCC3300.toInt())
}

fun runComposeUi(root: ViewGroup): Pair<ViewApplier, Composition> {
    val applier = ViewApplier(root)
    val rec = Recomposer(kotlin.coroutines.EmptyCoroutineContext)
    val comp = Composition(applier, rec)
    comp.setContent { App() }
    return Pair(applier, comp)
}

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val root = ViewGroup(96, 52)
        val (applier, comp) = runComposeUi(root)
        val rootImpl = ViewRootImpl(96, 52)
        rootImpl.setView(root)
        val ok = rootImpl.performTraversals()
        Log.i("ui", "root children=" + root.children.size + " inserted=" + applier.inserted + " traversed=" + ok)
        comp.dispose()
        if (ok && root.children.size == 0 && applier.inserted == 2) Log.i("ui", "PHASE6_RENDER_PASS") else Log.i("ui", "PHASE6_RENDER_FAIL")
    }
}
