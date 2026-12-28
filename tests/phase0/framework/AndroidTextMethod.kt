package android.text.method

interface KeyListener {
    fun getInputType(): Int = 0
    fun onKeyDown(view: android.view.View?, text: android.text.Editable?, keyCode: Int, event: android.view.KeyEvent?): Boolean = false
    fun onKeyUp(view: android.view.View?, text: android.text.Editable?, keyCode: Int, event: android.view.KeyEvent?): Boolean = false
    fun onKeyOther(view: android.view.View?, text: android.text.Editable?, event: android.view.KeyEvent?): Boolean = false
    fun clearMetaKeyState(view: android.view.View?, content: android.text.Editable?, states: Int) { }
}

open class BaseKeyListener : KeyListener {
    constructor()
    override fun getInputType(): Int = 0
}

open class DigitsKeyListener : BaseKeyListener {
    constructor()
    constructor(sign: Boolean, decimal: Boolean)
    constructor(locale: java.util.Locale?)
}

open class TextKeyListener : BaseKeyListener {
    constructor()
    companion object {
        @JvmStatic fun getInstance(): TextKeyListener = TextKeyListener()
        @JvmStatic fun clearAll() { }
    }
}

open class MetaKeyKeyListener {
    constructor()
    companion object {
        @JvmStatic fun clearMetaKeyState(state: android.text.Editable?, which: Int): Int = 0
        @JvmStatic fun getMetaState(text: CharSequence?): Int = 0
    }
}
