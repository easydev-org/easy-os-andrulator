package android.view.contentcapture

import andru.stub.Stub

open class ContentCaptureSession {
    private var nextId: Long = 1L
    private var appearedCount: Int = 0
    private var disappearedCount: Int = 0
    private var textChangedCount: Int = 0
    private var lastText: CharSequence? = null
    private var lastAutofillId: Any? = null
    private var lastTextAutofillId: Any? = null
    private var lastStructure: android.view.ViewStructure? = null
    constructor()
    open fun newAutofillId(parent: Any?, virtualId: Long): Any? {
        val id = android.view.autofill.AutofillId()
        lastAutofillId = id
        return id
    }
    open fun newViewStructure(view: android.view.View?): android.view.ViewStructure {
        val s = android.view.ViewStructure(); lastStructure = s; return s
    }
    open fun newVirtualViewStructure(parent: Any?, virtualId: Long): android.view.ViewStructure {
        val s = android.view.ViewStructure(); lastStructure = s; return s
    }
    open fun notifyViewAppeared(structure: android.view.ViewStructure?) { appearedCount++; lastStructure = structure }
    open fun notifyViewDisappeared(id: Any?) { disappearedCount++ }
    open fun notifyViewTextChanged(id: Any?, text: CharSequence?) { textChangedCount++; lastText = text; lastTextAutofillId = id }
    open fun notifyViewsAppeared(structures: MutableList<android.view.ViewStructure>?) { if (structures != null) appearedCount += structures.size }
    open fun notifyViewsDisappeared(id: Any?, virtualIds: LongArray?) { disappearedCount += (virtualIds?.size ?: 1) }
    private var lastInsets: android.graphics.Insets? = null
    private var insetsChangedCount: Int = 0
    open fun notifyViewInsetsChanged(insets: android.graphics.Insets?) { lastInsets = insets; insetsChangedCount++ }
    fun getLastInsets(): android.graphics.Insets? = lastInsets
    fun getInsetsChangedCount(): Int = insetsChangedCount
    fun getAppearedCount(): Int = appearedCount
    fun getDisappearedCount(): Int = disappearedCount
    fun getTextChangedCount(): Int = textChangedCount
    fun getLastText(): CharSequence? = lastText
    fun getLastStructure(): android.view.ViewStructure? = lastStructure
}
