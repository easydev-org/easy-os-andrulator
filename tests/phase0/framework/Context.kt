package android.content

import android.content.res.Resources

open class Context {
    val resources: Resources = Resources()
    var packageName: String = ""
}
