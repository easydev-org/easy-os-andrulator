package android.app

import android.content.Context
import android.os.Bundle
import android.view.View

open class Activity : Context() {
    open fun onCreate(savedInstanceState: Bundle?) { }
    fun setContentView(v: View) { }
    fun getString(id: Int): String = resources.getString(id)
}
