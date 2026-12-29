package android.content

import android.os.Bundle

class Intent : android.os.Parcelable {
    override fun describeContents(): Int = 0
    override fun writeToParcel(dest: android.os.Parcel, flags: Int) {
        dest.writeString(actionValue)
        dest.writeString(componentValue?.flattenToString())
        dest.writeInt(flagsValue)
        dest.writeValue(dataValue?.toString())
        dest.writeString(typeValue)
        dest.writeString(packageValue)
        dest.writeInt(categories.size)
        for (c in categories) dest.writeString(c)
        dest.writeInt(extras.size)
        for (k in extras.keys) { dest.writeString(k); dest.writeValue(extras[k]) }
    }
    private var actionValue: String? = null
    private var componentValue: ComponentName? = null
    private var flagsValue: Int = 0
    private val extras = java.util.LinkedHashMap<String, Any?>()
    private var dataValue: android.net.Uri? = null
    private var typeValue: String? = null
    private var packageValue: String? = null
    private val categories: ArrayList<String> = ArrayList()

    constructor()
    constructor(action: String?) { actionValue = action }
    constructor(action: String?, component: String?) { actionValue = action; componentValue = ComponentName.unflattenFromString(component) }
    constructor(context: Context, cls: Class<*>) {
        componentValue = ComponentName(context.packageName, cls.name)
    }
    constructor(other: Intent) {
        actionValue = other.actionValue; componentValue = other.componentValue; flagsValue = other.flagsValue
        dataValue = other.dataValue; typeValue = other.typeValue; packageValue = other.packageValue
        extras.putAll(other.extras); categories.addAll(other.categories)
    }
    constructor(action: String?, uri: android.net.Uri?) : this(action) { dataValue = uri }
    constructor(action: String?, uri: android.net.Uri?, context: Context, cls: Class<*>) : this(action, uri) {
        packageValue = context.packageName; componentValue = ComponentName(context.packageName, cls.name)
    }
    fun setAction(a: String?): Intent { actionValue = a; return this }
    fun getAction(): String? = actionValue
    fun setComponent(c: String?): Intent { componentValue = ComponentName.unflattenFromString(c); return this }
    fun setComponent(c: ComponentName?): Intent { componentValue = c; return this }
    fun getComponent(): ComponentName? = componentValue
    fun setClassName(pkg: String, cls: String): Intent { componentValue = ComponentName(pkg, cls); packageValue = pkg; return this }
    fun setClassName(context: Context, cls: String): Intent { componentValue = ComponentName(context.packageName, cls); packageValue = context.packageName; return this }
    fun setClass(context: Context, cls: Class<*>): Intent { componentValue = ComponentName(context.packageName, cls.name); packageValue = context.packageName; return this }
    fun getPackage(): String? = packageValue
    fun setPackage(p: String?): Intent { packageValue = p; return this }
    fun addFlags(flags: Int): Intent { flagsValue = flagsValue or flags; return this }
    fun setFlags(flags: Int): Intent { flagsValue = flags; return this }
    fun getFlags(): Int = flagsValue
    fun setData(d: android.net.Uri?): Intent { dataValue = d; return this }
    fun setDataAndType(d: android.net.Uri?, t: String?): Intent { dataValue = d; typeValue = t; return this }
    fun getData(): android.net.Uri? = dataValue
    fun getScheme(): String? = dataValue?.getScheme()
    fun resolveTypeIfNeeded(resolver: ContentResolver?): String? = typeValue
    private var extrasClassLoader: ClassLoader? = null
    fun setExtrasClassLoader(loader: ClassLoader?) { extrasClassLoader = loader }
    fun getExtrasClassLoader(): ClassLoader? = extrasClassLoader
    fun getDataString(): String? = dataValue?.toString()
    fun setType(t: String?): Intent { typeValue = t; return this }
    fun getType(): String? = typeValue
    fun addCategory(category: String?): Intent { if (category != null) categories.add(category); return this }
    fun getCategories(): MutableSet<String>? = if (categories.size == 0) null else java.util.LinkedHashSet(categories)
    fun getStringArrayExtra(name: String): Array<String>? = extras.get(name) as? Array<String>
    fun getBundleExtra(name: String): Bundle? = extras.get(name) as? Bundle
    fun putStringArrayListExtra(name: String, value: ArrayList<String>?): Intent { extras.put(name, value); return this }
    fun putIntegerArrayListExtra(name: String, value: ArrayList<Int>?): Intent { extras.put(name, value); return this }
    fun putParcelableArrayListExtra(name: String, value: ArrayList<Any?>?): Intent { extras.put(name, value); return this }
    fun getIntArrayExtra(name: String): IntArray? = extras.get(name) as? IntArray
    fun getByteArrayExtra(name: String): ByteArray? = extras.get(name) as? ByteArray
    fun getIntegerArrayListExtra(name: String): ArrayList<Int>? { val v = extras.get(name); if (v is ArrayList<*>) return v as ArrayList<Int>; return null }
    fun filterEquals(other: Intent?): Boolean = other != null && actionValue == other.actionValue && componentValue == other.componentValue && dataValue == other.dataValue && typeValue == other.typeValue
    fun filterHashCode(): Int = (actionValue ?: "").hashCode()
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
    fun getBooleanArrayExtra(name: String): BooleanArray? = extras.get(name) as? BooleanArray
    fun getLongArrayExtra(name: String): LongArray? = extras.get(name) as? LongArray
    fun getFloatArrayExtra(name: String): FloatArray? = extras.get(name) as? FloatArray
    fun getDoubleArrayExtra(name: String): DoubleArray? = extras.get(name) as? DoubleArray
    fun getCharSequenceArrayExtra(name: String): Array<CharSequence?>? = extras.get(name) as? Array<CharSequence?>
    fun getParcelableExtra(name: String): Any? = extras.get(name)
    @Suppress("UNCHECKED_CAST") fun <T> getParcelableExtra(name: String, clazz: Class<T>?): T? {
        val v = extras.get(name) ?: return null
        if (clazz != null && clazz.isInstance(v)) return v as T
        return null
    }
    fun getSerializableExtra(name: String): java.io.Serializable? = extras.get(name) as? java.io.Serializable
    fun putExtra(name: String, value: android.os.Bundle?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Array<String>?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: IntArray?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: LongArray?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: ByteArray?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: android.os.Parcelable?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: Array<CharSequence?>?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: BooleanArray?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: FloatArray?): Intent { extras.put(name, value); return this }
    fun putExtra(name: String, value: DoubleArray?): Intent { extras.put(name, value); return this }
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
        @JvmStatic fun parseUri(uri: String, flags: Int): Intent = Intent(ACTION_VIEW).setData(android.net.Uri.parse(uri)).setFlags(flags)
        @JvmStatic fun createChooser(target: Intent, title: CharSequence?): Intent = Intent(ACTION_CHOOSER).putExtra(EXTRA_INTENT, target).putExtra(EXTRA_TITLE, title)
        const val ACTION_CHOOSER = "android.intent.action.CHOOSER"
        const val EXTRA_INTENT = "android.intent.extra.INTENT"
        const val EXTRA_TITLE = "android.intent.extra.TITLE"
    }
}
