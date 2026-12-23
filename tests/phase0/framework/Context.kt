package android.content

import android.content.res.Resources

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
    fun getPackageManager(): Any? = null
    open fun startActivity(intent: Intent) { }
    fun sendBroadcast(intent: Intent) { }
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
