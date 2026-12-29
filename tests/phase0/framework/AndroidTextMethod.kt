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
    override fun getInputType(): Int = android.text.InputType.TYPE_CLASS_TEXT
}

open class DigitsKeyListener : BaseKeyListener {
    constructor()
    constructor(sign: Boolean, decimal: Boolean)
    constructor(locale: java.util.Locale?)
}

open class TextKeyListener : BaseKeyListener {
    private var capitalizeValue: Int = 0
    constructor()
    constructor(cap: Int, autotext: Boolean) { capitalizeValue = cap }
    override fun getInputType(): Int = android.text.InputType.TYPE_CLASS_TEXT or (if (capitalizeValue != 0) android.text.InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS else 0)
    companion object {
        private var clearedCount: Int = 0
        @JvmStatic fun getInstance(): TextKeyListener = TextKeyListener()
        @JvmStatic fun getInstance(cap: Int, autotext: Boolean): TextKeyListener = TextKeyListener(cap, autotext)
        @JvmStatic fun clearAll() { clearedCount++ }
        fun getClearedCount(): Int = clearedCount
        @JvmStatic fun shouldCap(cap: Int, text: CharSequence?, off: Int): Boolean = (cap and android.text.InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS) != 0 || off == 0
    }
}

open class MetaKeyKeyListener {
    constructor()
    companion object {
        private const val META_MASK = 0x70000
        private var lastMetaState: Int = 0
        @JvmStatic fun clearMetaKeyState(state: android.text.Editable?, which: Int) {
            // which: 1 = META_SHIFT, 2 = META_ALT, 4 = META_SYM, 0x1000 = META_CTRL, 0x10000 = META_META
            lastMetaState = lastMetaState and which.inv()
        }
        @JvmStatic fun clearMetaKeyState(state: Long, which: Int): Long {
            lastMetaState = lastMetaState and which.inv()
            return lastMetaState.toLong()
        }
        @JvmStatic fun getMetaState(state: Long): Int = lastMetaState
        @JvmStatic fun getMetaState(state: Long, meta: Int): Int = lastMetaState and meta
        @JvmStatic fun getMetaState(text: CharSequence?): Int = lastMetaState
        @JvmStatic fun getMetaState(text: CharSequence?, meta: Int): Int = lastMetaState and meta
        @JvmStatic fun resetMetaState(text: android.text.Spannable?) { lastMetaState = 0 }
        @JvmStatic fun setMetaState(state: Int) { lastMetaState = state }
    }
}
