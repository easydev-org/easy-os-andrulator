package app.hello

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Recomposer
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.R as ComposeR
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.runtime.R as LifeR
import androidx.savedstate.SavedStateRegistry
import androidx.savedstate.SavedStateRegistryController
import androidx.savedstate.SavedStateRegistryOwner
import androidx.savedstate.R as SavedR

/**
 * Phase 7: exercise the real androidx.compose.ui ComposeView / AndroidComposeView
 * stack (vendored Compose 1.7.5 DEX closure) on our clean-room runtime.
 *
 * The activity acts as LifecycleOwner + SavedStateRegistryOwner like
 * androidx.activity.ComponentActivity does, installs the view-tree owners and a
 * Recomposer on the decor view (as WindowRecomposer does), then sets content
 * with a @Composable graph (Box + BasicText("Hi")). performTraversals() runs
 * AndroidComposeView.onMeasure/onLayout/dispatchDraw -> LayoutNode measure/
 * layout/draw -> android.graphics.Canvas/drawText into the framebuffer.
 */
class MainActivity : Activity(), LifecycleOwner, SavedStateRegistryOwner {
    private val life = LifecycleRegistry(this)
    private val saved = SavedStateRegistryController.create(this)
    override val lifecycle: Lifecycle get() = life
    override val savedStateRegistry: SavedStateRegistry get() = saved.savedStateRegistry

    override fun onCreate(savedInstanceState: Bundle?) {
        saved.performAttach()
        saved.performRestore(null)
        life.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
        life.handleLifecycleEvent(Lifecycle.Event.ON_START)
        life.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)

        val dec = getWindow().getDecorView()
        dec.setTag(LifeR.id.view_tree_lifecycle_owner, this)
        dec.setTag(SavedR.id.view_tree_saved_state_registry_owner, this)
        val rec = Recomposer(kotlin.coroutines.EmptyCoroutineContext)
        dec.setTag(ComposeR.id.androidx_compose_ui_view_composition_context, rec)

        val cv = ComposeView(this)
        setContentView(cv)
        cv.setContent {
            Box(Modifier.fillMaxSize()) {
                BasicText("Hi")
            }
        }
        Log.i("p7", "composeview children=" + cv.getChildCount())

        val ok = rootView?.performTraversals() ?: false
        val child = cv.getChildAt(0)
        Log.i("p7", "traversals=" + ok + " cv=" + cv.measuredWidth + "x" + cv.measuredHeight +
            " child=" + (if (child != null) child.javaClass.name else "none"))

        // verify a real AndroidComposeView child exists and the graph produced output
        if (ok && child != null && child.javaClass.name.contains("AndroidComposeView") &&
            cv.measuredWidth > 0 && cv.measuredHeight > 0) {
            Log.i("p7", "PHASE7_COMPOSE_PASS")
        } else {
            Log.i("p7", "PHASE7_COMPOSE_FAIL")
        }
    }
}
