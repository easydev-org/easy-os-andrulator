package android.view.autofill

import andru.stub.Stub

open class AutofillId {
    constructor()
}

open class AutofillManager {
    private val callbacks: ArrayList<Any?> = ArrayList()
    private var lastEnteredView: android.view.View? = null
    private var lastExitedView: android.view.View? = null
    private var lastEnteredId: Int = -1
    private var lastExitedId: Int = -1
    private var lastEnteredRect: android.graphics.Rect? = null
    private var notifiedCount: Int = 0
    constructor()
    open fun notifyViewEntered(view: android.view.View?, virtualId: Int, absRect: android.graphics.Rect?) {
        lastEnteredView = view; lastEnteredId = virtualId; lastEnteredRect = absRect?.let { android.graphics.Rect(it) }; notifiedCount++
    }
    open fun notifyViewEntered(view: android.view.View?) { notifyViewEntered(view, -1, null) }
    open fun notifyViewExited(view: android.view.View?, virtualId: Int) { lastExitedView = view; lastExitedId = virtualId; notifiedCount++ }
    open fun notifyViewExited(view: android.view.View?) { notifyViewExited(view, -1) }
    open fun notifyViewClicked(view: android.view.View?) { notifiedCount++ }
    open fun notifyViewVisibilityChanged(view: android.view.View?, isVisible: Boolean) { notifiedCount++ }
    open fun notifyViewVisibilityChanged(view: android.view.View?, virtualId: Int, isVisible: Boolean) { notifiedCount++ }
    open fun registerCallback(cb: Any?) { if (cb != null && !callbacks.contains(cb)) callbacks.add(cb) }
    open fun unregisterCallback(cb: Any?) { callbacks.remove(cb) }
    open fun cancel() { notifiedCount++ }
    fun getCallbackCount(): Int = callbacks.size
    fun getLastEnteredView(): android.view.View? = lastEnteredView
    fun getLastExitedView(): android.view.View? = lastExitedView
    fun getLastEnteredId(): Int = lastEnteredId
    fun getLastExitedId(): Int = lastExitedId
    fun getLastEnteredRect(): android.graphics.Rect? = lastEnteredRect
    fun getNotifiedCount(): Int = notifiedCount

    open class AutofillCallback {
        private var lastEventView: android.view.View? = null
        private var lastEventId: Int = -1
        private var lastEventStatus: Int = 0
        private var eventCount: Int = 0
        constructor()
        open fun onAutofillEvent(view: android.view.View?, virtualId: Int, event: Int) {
            lastEventView = view; lastEventId = virtualId; lastEventStatus = event; eventCount++
        }
        fun getLastEventView(): android.view.View? = lastEventView
        fun getLastEventId(): Int = lastEventId
        fun getLastEventStatus(): Int = lastEventStatus
        fun getEventCount(): Int = eventCount
    }
}

open class AutofillValue {
    private var textValue: CharSequence? = null
    private var toggleValue: Boolean = false
    private var listIndex: Int = 0
    private var dateValue: Long = 0L
    private var kind: Int = 0 // 0 none, 1 text, 2 toggle, 3 list, 4 date
    constructor()
    constructor(text: CharSequence?) { textValue = text; kind = 1 }
    constructor(toggle: Boolean) { toggleValue = toggle; kind = 2 }
    constructor(listIndex: Int) { this.listIndex = listIndex; kind = 3 }
    open fun getTextValue(): CharSequence? = textValue
    open fun getToggleValue(): Boolean = toggleValue
    open fun getListValue(): Int = listIndex
    open fun getDateValue(): Long = dateValue
    open fun isDate(): Boolean = kind == 4
    open fun isList(): Boolean = kind == 3
    open fun isText(): Boolean = kind == 1
    open fun isToggle(): Boolean = kind == 2
    companion object {
        @JvmStatic fun forText(v: CharSequence?): AutofillValue = AutofillValue(v)
        @JvmStatic fun forToggle(v: Boolean): AutofillValue = AutofillValue(v)
        @JvmStatic fun forList(v: Int): AutofillValue = AutofillValue(v)
    }
}
