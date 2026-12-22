package app.hello
import android.app.Activity
import android.os.Bundle
import android.util.Log
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        val m: Modifier = Modifier
        val c = Constraints.fixed(10, 20)
        Log.i("ui", "modifier=" + m + " c=" + c + " d=" + 8.dp)
        if (c.maxWidth == 10 && c.maxHeight == 20) Log.i("ui", "PHASE5_UI_PASS") else Log.i("ui", "PHASE5_UI_FAIL")
    }
}
