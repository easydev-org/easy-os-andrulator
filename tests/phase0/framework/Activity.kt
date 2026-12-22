package android.app

import android.os.Bundle
import android.view.View

open class Activity {
    open fun onCreate(savedInstanceState: Bundle?) { }
    fun setContentView(v: View) { }
}
