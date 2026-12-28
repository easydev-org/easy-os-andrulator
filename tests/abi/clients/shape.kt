// ABI client: class shape (interface/abstract/enum/superclass/interfaces) and
// runtime instanceof/assignability for key SDK types.
fun main() {
    val pairs = listOf(
        "android.content.Context" to "abstract",
        "android.content.ContextWrapper" to "class",
        "android.app.Service" to "abstract",
        "android.app.Activity" to "class",
        "android.app.Application" to "class",
        "android.view.View" to "class",
        "android.view.ViewGroup" to "abstract",
        "android.widget.TextView" to "class",
        "android.widget.LinearLayout" to "class",
        "android.widget.FrameLayout" to "class",
        "android.view.LayoutInflater" to "abstract",
        "android.view.Window" to "abstract",
        "android.view.WindowManager" to "interface",
        "android.view.inputmethod.InputConnection" to "interface",
        "android.os.Parcelable" to "interface",
        "android.os.IInterface" to "interface",
        "android.database.Cursor" to "interface",
        "android.database.DataSetObserver" to "abstract",
        "android.content.SharedPreferences" to "interface",
        "android.content.SharedPreferences\$Editor" to "interface",
        "android.content.ServiceConnection" to "interface",
        "android.graphics.drawable.Drawable" to "abstract",
        "android.graphics.drawable.Drawable\$Callback" to "interface",
        "android.graphics.Bitmap" to "class",
        "android.graphics.Canvas" to "class",
        "android.graphics.Paint" to "class",
        "android.graphics.Rect" to "class",
        "android.net.Uri" to "abstract",
        "android.text.Spannable" to "interface",
        "android.text.Editable" to "interface",
        "android.text.Spanned" to "interface",
        "android.text.TextWatcher" to "interface",
        "android.os.Handler" to "class",
        "android.os.Looper" to "class",
        "android.os.Bundle" to "class",
        "android.content.Intent" to "class",
        "android.view.MotionEvent" to "class",
        "android.view.KeyEvent" to "class",
        "android.animation.Animator" to "abstract",
        "android.animation.AnimatorListenerAdapter" to "abstract"
    )
    var ok = 0
    for ((n, kind) in pairs) {
        val c = Class.forName(n)
        val actual = when {
            c.isInterface -> "interface"
            java.lang.reflect.Modifier.isAbstract(c.modifiers) -> "abstract"
            else -> "class"
        }
        if (actual == kind) ok++ else println("SHAPE_FAIL $n want=$kind got=$actual")
    }
    println("shape_ok=$ok/${pairs.size}")

    // superclass / interface edges from android.jar
    fun superOf(n: String) = Class.forName(n).superclass?.name
    println("Service.super=" + superOf("android.app.Service"))
    println("TextView.super=" + superOf("android.widget.TextView"))
    println("LinearLayout.super=" + (Class.forName("android.widget.LinearLayout").superclass?.name))
    println("ViewGroup.super=" + superOf("android.view.ViewGroup"))
    println("Activity.super=" + superOf("android.app.Activity"))
    println("Application.super=" + superOf("android.app.Application"))
    println("Service is Context=" + android.content.Context::class.java.isAssignableFrom(Class.forName("android.app.Service")))
    println("Activity is Context=" + android.content.Context::class.java.isAssignableFrom(Class.forName("android.app.Activity")))
    println("TextView is View=" + android.view.View::class.java.isAssignableFrom(Class.forName("android.widget.TextView")))
    println("LinearLayout is ViewGroup=" + android.view.ViewGroup::class.java.isAssignableFrom(Class.forName("android.widget.LinearLayout")))
    println("SERVICE_IMPL_INTERFACES=" + Class.forName("android.app.Service").interfaces.map { it.name }.sorted())
    println("VIEW_IFACES_CONTAINS_CALLBACK=" + Class.forName("android.view.View").interfaces.any { it.name == "android.graphics.drawable.Drawable\$Callback" })
    println("TEXTWATCHER_METHODS=" + Class.forName("android.text.TextWatcher").methods.map { it.name }.sorted())
    println("END")
}
