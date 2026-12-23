package android.text.method

import andru.stub.Stub

open class LinkMovementMethod {
    constructor()
    open fun onTouchEvent(landroidwidgettextview: android.widget.TextView, landroidtextspannable: android.text.Spannable, landroidviewmotionevent: android.view.MotionEvent): Boolean = false
    companion object {
        @JvmStatic fun getInstance(): android.text.method.MovementMethod = Stub.make("Landroid/text/method/MovementMethod;", 3) as android.text.method.MovementMethod
    }
}

open class MovementMethod {
    constructor()
}

open class PasswordTransformationMethod {
    constructor()
}

open class Touch {
    constructor()
    companion object {
        @JvmStatic fun onTouchEvent(landroidwidgettextview: android.widget.TextView, landroidtextspannable: android.text.Spannable, landroidviewmotionevent: android.view.MotionEvent): Boolean = false
    }
}

open class TransformationMethod {
    constructor()
}
