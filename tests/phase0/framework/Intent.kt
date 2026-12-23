package android.content

import android.os.Bundle

class Intent {
    private var actionValue: String? = null
    private var componentValue: String? = null
    private var flagsValue: Int = 0
    private val extras = java.util.LinkedHashMap<String, Any?>()
    private var dataValue: String? = null
    private var typeValue: String? = null
    private var packageValue: String? = null
    private val categories: ArrayList<String> = ArrayList()

    constructor()
    constructor(action: String?) { actionValue = action }
    constructor(action: String?, component: String?) { actionValue = action; componentValue = component }
    constructor(context: Context, cls: Class<*>) {
        componentValue = cls.name
    }
    fun setAction(a: String?): Intent { actionValue = a; return this }
    fun getAction(): String? = actionValue
    fun setComponent(c: String?): Intent { componentValue = c; return this }
    fun getComponent(): String? = componentValue
    fun setClassName(pkg: String, cls: String): Intent { componentValue = cls; packageValue = pkg; return this }
    fun setClassName(context: Context, cls: String): Intent { componentValue = cls; packageValue = context.packageName; return this }
    fun setClass(context: Context, cls: Class<*>): Intent { componentValue = cls.name; packageValue = context.packageName; return this }
    fun getPackage(): String? = packageValue
    fun setPackage(p: String?): Intent { packageValue = p; return this }
    fun addFlags(flags: Int): Intent { flagsValue = flagsValue or flags; return this }
    fun setFlags(flags: Int): Intent { flagsValue = flags; return this }
    fun getFlags(): Int = flagsValue
    fun setData(d: String?): Intent { dataValue = d; return this }
    fun getData(): String? = dataValue
    fun setType(t: String?): Intent { typeValue = t; return this }
    fun getType(): String? = typeValue
    fun addCategory(category: String?): Intent { if (category != null) categories.add(category); return this }
    fun getCategories(): Array<String>? = if (categories.size == 0) null else categories.toTypedArray()
    fun hasCategory(category: String?): Boolean = categories.contains(category)
    fun putExtra(name: String, value: Boolean): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Byte): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Char): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Short): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Int): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Long): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Float): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Double): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: String?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Any?): Intent { extras.put(name, value); return this }
    fun putExtras(b: Bundle?): Intent { if (b != null) { for (k in b.keySet()) extras.put(k, b.get(k)) }; return this }
    fun putExtras(other: Intent): Intent { for (k in other.extras.keys) extras.put(k, other.extras.get(k)); return this }
    fun getExtras(): Bundle? {
        if (extras.size == 0) return null
        val b = Bundle()
        for (k in extras.keys) b.put(k, extras.get(k))
        return b
    }
    fun hasExtra(name: String): Boolean = extras.containsKey(name)
    fun getBooleanExtra(name: String, defValue: Boolean): Boolean = (extras.get(name) as? Boolean) ?: defValue
    fun getByteExtra(name: String, defValue: Byte): Byte = (extras.get(name) as? Byte) ?: defValue
    fun getCharExtra(name: String, defValue: Char): Char = (extras.get(name) as? Char) ?: defValue
    fun getShortExtra(name: String, defValue: Short): Short = (extras.get(name) as? Short) ?: defValue
    fun getIntExtra(name: String, defValue: Int): Int = (extras.get(name) as? Int) ?: defValue
    fun getLongExtra(name: String, defValue: Long): Long = (extras.get(name) as? Long) ?: defValue
    fun getFloatExtra(name: String, defValue: Float): Float = (extras.get(name) as? Float) ?: defValue
    fun getDoubleExtra(name: String, defValue: Double): Double = (extras.get(name) as? Double) ?: defValue
    fun getStringExtra(name: String): String? = extras.get(name) as? String
    fun getStringArrayListExtra(name: String): ArrayList<String>? = extras.get(name) as? ArrayList<String>
    fun getCharSequenceExtra(name: String): CharSequence? = extras.get(name) as? CharSequence
    fun removeExtra(name: String) { extras.remove(name) }
    override fun toString(): String = "Intent { action=" + actionValue + " component=" + componentValue + " }"
    companion object {
        const val ACTION_MAIN = "android.intent.action.MAIN"
        const val ACTION_VIEW = "android.intent.action.VIEW"
        const val ACTION_SEND = "android.intent.action.SEND"
        const val ACTION_DIAL = "android.intent.action.DIAL"
        const val ACTION_SENDTO = "android.intent.action.SENDTO"
        const val CATEGORY_LAUNCHER = "android.intent.category.LAUNCHER"
        const val CATEGORY_DEFAULT = "android.intent.category.DEFAULT"
        const val FLAG_ACTIVITY_NEW_TASK = 0x10000000
        const val FLAG_ACTIVITY_CLEAR_TOP = 0x04000000
        const val FLAG_ACTIVITY_SINGLE_TOP = 0x20000000
        const val FLAG_ACTIVITY_CLEAR_TASK = 0x00008000
        const val FLAG_ACTIVITY_NO_USER_ACTION = 0x00040000
        @JvmStatic fun makeMainActivity(component: String?): Intent = Intent(ACTION_MAIN, component)
        @JvmStatic fun parseUri(uri: String, flags: Int): Intent = Intent(ACTION_VIEW).setData(uri).setFlags(flags)
    }
}
