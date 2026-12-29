package android.widget

open class Toast {
    private var textValue: CharSequence? = null
    private var durationValue: Int = 0
    private var shown: Boolean = false
    constructor()
    open fun setText(text: CharSequence?) { textValue = text }
    open fun setDuration(duration: Int) { durationValue = duration }
    open fun show() { shown = true }
    open fun cancel() { shown = false }
    private var viewValue: android.view.View? = null
    open fun getView(): android.view.View? = viewValue
    open fun setView(view: android.view.View?) { viewValue = view }
    open fun getDuration(): Int = durationValue
    open fun isShown(): Boolean = shown
    companion object {
        const val LENGTH_SHORT = 0
        const val LENGTH_LONG = 1
        @JvmStatic fun makeText(context: android.content.Context?, text: CharSequence?, duration: Int): Toast {
            val t = Toast(); t.textValue = text; t.durationValue = duration; return t
        }
        @JvmStatic fun makeText(context: android.content.Context?, resId: Int, duration: Int): Toast {
            val t = Toast(); t.durationValue = duration; return t
        }
    }
}
