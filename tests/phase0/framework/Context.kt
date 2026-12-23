package android.content

import android.content.res.Resources
import android.os.Bundle

open class Context {
    companion object {
        @JvmField val ACCESSIBILITY_SERVICE = "accessibility"
        @JvmField val WINDOW_SERVICE = "window"
        @JvmField val LAYOUT_INFLATER_SERVICE = "layout_inflater"
        @JvmField val INPUT_METHOD_SERVICE = "input_method"
        @JvmField val DISPLAY_SERVICE = "display"
        @JvmField val CLIPBOARD_SERVICE = "clipboard"
        @JvmField val POWER_SERVICE = "power"
        @JvmField val VIBRATOR_SERVICE = "vibrator"
        @JvmField val ALARM_SERVICE = "alarm"
        @JvmField val CONNECTIVITY_SERVICE = "connectivity"
        @JvmField val KEYGUARD_SERVICE = "keyguard"
        @JvmField val NOTIFICATION_SERVICE = "notification"
        @JvmField val AUDIO_SERVICE = "audio"
        @JvmField val ACTIVITY_SERVICE = "activity"
        @JvmField val LOCATION_SERVICE = "location"
        @JvmField val SENSOR_SERVICE = "sensor"
        @JvmField val WIFI_SERVICE = "wifi"
        @JvmField val DOWNLOAD_SERVICE = "download"
        @JvmField val UI_MODE_SERVICE = "uimode"
        @JvmField val DEVICE_POLICY_SERVICE = "device_policy"
        @JvmField val AUTOFILL_SERVICE = "autofill"
    }

    // Kotlin properties compile to the Java-style getters (getResources, getPackageName,
    // getApplicationContext) that Android DEX code calls directly.
    val resources: Resources = Resources()
    var packageName: String = "app.hello"
    var applicationContext: Context = this
    private val serviceCache: MutableMap<String, Any?> = java.util.HashMap()

    constructor() { }
    constructor(base: Context?) {
        if (base != null) {
            packageName = base.packageName
            applicationContext = base.applicationContext
        }
    }

    open fun getMainLooper(): android.os.Looper = android.os.Looper.getMainLooper()

    open fun getSystemService(serviceClass: Class<*>): Any? {
        val n = serviceClass.name
        val simple = n.substringAfterLast('.')
        val mapped = when {
            simple.endsWith("AccessibilityManager") -> ACCESSIBILITY_SERVICE
            simple.endsWith("WindowManager") -> WINDOW_SERVICE
            simple.endsWith("LayoutInflater") -> LAYOUT_INFLATER_SERVICE
            simple.endsWith("InputMethodManager") -> INPUT_METHOD_SERVICE
            simple.endsWith("DisplayManager") -> DISPLAY_SERVICE
            simple.endsWith("AutofillManager") -> AUTOFILL_SERVICE
            else -> null
        }
        if (mapped != null) return getSystemService(mapped)
        val desc = "L" + n.replace('.', '/') + ";"
        val cached = serviceCache[desc]
        if (cached != null) return cached
        val o = createServiceObject(desc)
        if (o != null) { serviceCache[desc] = o; return o }
        return null
    }

    open fun getSystemService(name: String): Any? = when (name) {
        AUTOFILL_SERVICE -> ensureService("Landroid/view/autofill/AutofillManager;")
        ACCESSIBILITY_SERVICE -> ensureService("Landroid/view/accessibility/AccessibilityManager;")
        WINDOW_SERVICE -> ensureService("Landroid/view/WindowManager;")
        LAYOUT_INFLATER_SERVICE -> ensureService("Landroid/view/LayoutInflater;")
        INPUT_METHOD_SERVICE -> ensureService("Landroid/view/inputmethod/InputMethodManager;")
        DISPLAY_SERVICE -> ensureService("Landroid/hardware/display/DisplayManager;")
        CLIPBOARD_SERVICE -> ensureService("Landroid/content/ClipboardManager;")
        ACTIVITY_SERVICE -> ensureService("Landroid/app/ActivityManager;")
        "audio" -> ensureService("Landroid/media/AudioManager;")
        else -> ensureService("Landroid/content/" + name + ";")
    }

    private fun ensureService(desc: String): Any? {
        val cached = serviceCache[desc]
        if (cached != null) return cached
        val o: Any? = createServiceObject(desc)
        if (o == null) return null
        serviceCache[desc] = o
        return o
    }

    external fun createServiceObject(desc: String): Any?
    fun registerComponentCallbacks(cb: ComponentCallbacks) { }
    fun unregisterComponentCallbacks(cb: ComponentCallbacks) { }
    fun getContentResolver(): ContentResolver = ContentResolver()
    fun getClassLoader(): ClassLoader? = null
    fun checkSelfPermission(p: String): Int = 0
    private var packageManagerValue: android.content.pm.PackageManager? = null
    fun getPackageManager(): android.content.pm.PackageManager {
        var pm = packageManagerValue
        if (pm == null) { pm = android.content.pm.PackageManager(this); packageManagerValue = pm }
        return pm
    }
    open fun startActivity(intent: Intent) { }
    open fun startActivity(intent: Intent, options: Bundle?) { startActivity(intent) }
    fun sendBroadcast(intent: Intent) { }
    fun sendBroadcast(intent: Intent, receiverPermission: String?) { }
    fun getMainExecutor(): java.util.concurrent.Executor = java.util.concurrent.Executors.newSingleThreadExecutor()
    fun getSystemServiceName(serviceClass: Class<*>): String? = null
    fun getDatabasePath(name: String): Any? = null
    fun getFilesDir(): Any? = null
    fun getCacheDir(): Any? = null
    fun getExternalFilesDir(type: String?): Any? = null
    fun getSharedPreferences(name: String, mode: Int): SharedPreferences = SharedPreferences(name)
    fun getObbDir(): Any? = null
    fun createDeviceProtectedStorageContext(): Context = this
    fun isDeviceProtectedStorage(): Boolean = false
    fun getTheme(): android.content.res.Resources.Theme = resources.newTheme()
    fun setTheme(resid: Int) { }
}

interface ComponentCallbacks {
    fun onConfigurationChanged(newConfig: android.content.res.Configuration)
    fun onLowMemory() { }
}
interface ComponentCallbacks2 : ComponentCallbacks {
    fun onTrimMemory(level: Int) { }
}

open class ContextWrapper(base: Context?) : Context(base) {
    private var baseValue: Context? = base
    fun getBaseContext(): Context? = baseValue
}

open class ContentResolver {
    fun registerContentObserver(uri: Any?, notifyForDescendants: Boolean, observer: Any?) { }
    fun unregisterContentObserver(observer: Any?) { }
}


/** Minimal SharedPreferences backed by an in-memory map (per name). */
class SharedPreferences(private val name: String) {
    private val data: MutableMap<String, Any?> = java.util.LinkedHashMap()
    interface OnSharedPreferenceChangeListener { fun onSharedPreferenceChanged(sp: SharedPreferences?, key: String?) }
    fun getString(key: String, defValue: String?): String? = (data.get(key) as? String) ?: defValue
    fun getInt(key: String, defValue: Int): Int = (data.get(key) as? Int) ?: defValue
    fun getLong(key: String, defValue: Long): Long = (data.get(key) as? Long) ?: defValue
    fun getFloat(key: String, defValue: Float): Float = (data.get(key) as? Float) ?: defValue
    fun getBoolean(key: String, defValue: Boolean): Boolean = (data.get(key) as? Boolean) ?: defValue
    fun getStringSet(key: String, defValues: Set<String>?): Set<String>? = (data.get(key) as? Set<String>) ?: defValues
    fun contains(key: String): Boolean = data.containsKey(key)
    fun getAll(): MutableMap<String, Any?> = data
    fun edit(): Editor = Editor(this)
    fun registerOnSharedPreferenceChangeListener(l: OnSharedPreferenceChangeListener?) { }
    fun unregisterOnSharedPreferenceChangeListener(l: OnSharedPreferenceChangeListener?) { }
    class Editor(private val sp: SharedPreferences) {
        private val pending: MutableMap<String, Any?> = java.util.LinkedHashMap()
        private var clear: Boolean = false
        fun putString(key: String, value: String?): Editor { pending.put(key, value); return this }
        fun putInt(key: String, value: Int): Editor { pending.put(key, value); return this }
        fun putLong(key: String, value: Long): Editor { pending.put(key, value); return this }
        fun putFloat(key: String, value: Float): Editor { pending.put(key, value); return this }
        fun putBoolean(key: String, value: Boolean): Editor { pending.put(key, value); return this }
        fun putStringSet(key: String, values: Set<String>?): Editor { pending.put(key, values); return this }
        fun remove(key: String): Editor { pending.put(key, null); return this }
        fun clear(): Editor { clear = true; return this }
        fun commit(): Boolean { if (clear) sp.data.clear(); for (k in pending.keys) sp.data.put(k, pending.get(k)); return true }
        fun apply() { commit() }
    }
}
