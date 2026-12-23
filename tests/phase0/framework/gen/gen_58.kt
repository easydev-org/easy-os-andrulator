package android.view.contentcapture

import andru.stub.Stub

open class ContentCaptureSession {
    constructor()
    open fun newAutofillId(landroidviewautofillautofillid: Any?, j: Long): Any? = null
    open fun newViewStructure(landroidviewview: android.view.View): android.view.ViewStructure = Stub.make("Landroid/view/ViewStructure;", 2) as android.view.ViewStructure
    open fun newVirtualViewStructure(landroidviewautofillautofillid: Any?, j: Long): android.view.ViewStructure = Stub.make("Landroid/view/ViewStructure;", 2) as android.view.ViewStructure
    open fun notifyViewAppeared(landroidviewviewstructure: android.view.ViewStructure): Unit { }
    open fun notifyViewTextChanged(landroidviewautofillautofillid: Any?, ljavalangcharsequence: CharSequence): Unit { }
    open fun notifyViewsAppeared(ljavautillist: MutableList<Any?>): Unit { }
    open fun notifyViewsDisappeared(landroidviewautofillautofillid: Any?, j: LongArray): Unit { }
}
