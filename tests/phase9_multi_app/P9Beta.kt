package app.beta

import android.app.Activity
import android.content.Context
import android.os.Bundle
import android.util.Log

/** Second app package ("app.beta") used to test the multi-app registry. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val sp = getSharedPreferences("state", Context.MODE_PRIVATE)
        Log.i("p9b", "pkg=" + packageName + " launch=" + sp.getInt("launch", 0) + " who=" + sp.getString("who", ""))
        Log.i("p9b", "PHASE9_BETA_RUN")
    }
}
