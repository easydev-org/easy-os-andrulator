package android.content.res

import android.util.DisplayMetrics

class Resources {
    private val metrics: DisplayMetrics = DisplayMetrics()
    private val config: Configuration = Configuration()
    external fun nativeGetString(id: Int): String
    external fun nativeGetColor(id: Int): Int
    fun getString(id: Int): String = nativeGetString(id)
    fun getColor(id: Int): Int = nativeGetColor(id)
    fun getString(id: Int, vararg args: Any?): String = nativeGetString(id)
    fun getDisplayMetrics(): DisplayMetrics = metrics
    fun getConfiguration(): Configuration = config
    fun getColor(id: Int, theme: Theme?): Int = nativeGetColor(id)
    fun getDimension(id: Int): Float = 0f
    fun getDimensionPixelSize(id: Int): Int = 0
    fun getBoolean(id: Int): Boolean = false
    fun getInteger(id: Int): Int = 0
    fun getText(id: Int): CharSequence = nativeGetString(id)
    fun getQuantityString(id: Int, quantity: Int): String = nativeGetString(id)
    fun getQuantityText(id: Int, quantity: Int): CharSequence = nativeGetString(id)
    fun getIdentifier(name: String, defType: String?, defPackage: String?): Int = 0
    fun getResourceName(resid: Int): String = ""
    fun getResourcePackageName(resid: Int): String = "app.hello"
    fun getResourceTypeName(resid: Int): String = ""
    fun getResourceEntryName(resid: Int): String = ""
    fun obtainTypedArray(id: Int): TypedArray = TypedArray()
    fun openRawResource(id: Int): java.io.InputStream? = null
    fun newTheme(): Theme = Theme()
    fun getValue(id: Int, outValue: android.util.TypedValue, resolveRefs: Boolean): Unit { }
    fun getValue(id: Int, outValue: android.util.TypedValue): Unit { }

    class Theme {
        fun applyStyle(style: Int, force: Boolean) { }
        fun setTo(other: Theme) { }
        fun resolveAttribute(id: Int, outValue: android.util.TypedValue, resolveRefs: Boolean): Boolean = false
        fun obtainStyledAttributes(attrs: IntArray): TypedArray = TypedArray()
    }
}

class Configuration {
    constructor() { }
    constructor(other: Configuration) {
        densityDpi = other.densityDpi; screenWidthDp = other.screenWidthDp; screenHeightDp = other.screenHeightDp
        smallestScreenWidthDp = other.smallestScreenWidthDp; fontScale = other.fontScale
        fontWeightAdjustment = other.fontWeightAdjustment; orientation = other.orientation
        uiMode = other.uiMode; screenLayout = other.screenLayout; keyboardHidden = other.keyboardHidden
        hardKeyboardHidden = other.hardKeyboardHidden; locales = other.locales
    }
    var densityDpi: Int = 160
    var screenWidthDp: Int = 1080
    var screenHeightDp: Int = 1920
    var smallestScreenWidthDp: Int = 1080
    var fontScale: Float = 1.0f
    var fontWeightAdjustment: Int = 0
    var orientation: Int = 1
    var uiMode: Int = 0
    var screenLayout: Int = 0
    var keyboardHidden: Int = 0
    var hardKeyboardHidden: Int = 0
    var locales: Any? = null
    fun getLayoutDirection(): Int = 0
    companion object {
        const val ORIENTATION_PORTRAIT: Int = 1
        const val ORIENTATION_LANDSCAPE: Int = 2
    }
}

class TypedArray {
    var length: Int = 0
    var changingConfigurations: Int = 0
    fun getIndexCount(): Int = 0
    fun getIndex(i: Int): Int = 0
    fun hasValue(i: Int): Boolean = true
    fun getValue(i: Int, outValue: android.util.TypedValue?): Boolean = false
    fun getString(i: Int): String? = null
    fun getText(i: Int): CharSequence? = null
    fun getInt(i: Int, defValue: Int): Int = defValue
    fun getInteger(i: Int, defValue: Int): Int = defValue
    fun getBoolean(i: Int, defValue: Boolean): Boolean = defValue
    fun getFloat(i: Int, defValue: Float): Float = defValue
    fun getDimension(i: Int, defValue: Float): Float = defValue
    fun getDimensionPixelSize(i: Int, defValue: Int): Int = defValue
    fun getDimensionPixelOffset(i: Int, defValue: Int): Int = defValue
    fun getColor(i: Int, defValue: Int): Int = defValue
    fun getColorStateList(i: Int): ColorStateList? = null
    fun getDrawable(i: Int): Any? = null
    fun getResourceId(i: Int, defValue: Int): Int = defValue
    fun getLayoutDimension(i: Int, name: String?): Int = 0
    fun getLayoutDimension(i: Int, defValue: Int): Int = defValue
    fun getNonConfigurationString(i: Int, allowed: Int): String? = null
    fun getTextArray(i: Int): Array<CharSequence>? = null
    fun getStringArray(i: Int): Array<String>? = null
    fun peekValue(i: Int): android.util.TypedValue? = null
    fun recycle() { }
    fun close() { }
}

open class ColorStateList
class XmlResourceParser
