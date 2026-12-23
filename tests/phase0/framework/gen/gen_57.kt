package android.view.autofill

import andru.stub.Stub

open class AutofillId {
    constructor()
}

open class AutofillManager {
    constructor()
    open fun notifyViewEntered(landroidviewview: android.view.View, i: Int, landroidgraphicsrect: android.graphics.Rect): Unit { }
    open fun notifyViewExited(landroidviewview: android.view.View, i: Int): Unit { }
    open fun registerCallback(landroidviewautofillautofillmanagerautofillcallback: Any?): Unit { }
    open fun unregisterCallback(landroidviewautofillautofillmanagerautofillcallback: Any?): Unit { }

    open class AutofillCallback {
        constructor()
        open fun onAutofillEvent(landroidviewview: android.view.View, i: Int, i2: Int): Unit { }
    }
}

open class AutofillValue {
    constructor()
    open fun getTextValue(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun isDate(): Boolean = false
    open fun isList(): Boolean = false
    open fun isText(): Boolean = false
    open fun isToggle(): Boolean = false
}
