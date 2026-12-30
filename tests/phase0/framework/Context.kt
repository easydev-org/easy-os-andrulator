package android.content

import android.content.res.Resources
import android.os.Bundle

open class Context {
    companion object {
        private var wmInstance: android.view.WindowManager? = null
        @JvmStatic fun windowManagerInstance(): android.view.WindowManager {
            var w = wmInstance
            if (w == null) { w = android.view.WindowManager(); wmInstance = w }
            return w
        }
        internal val serviceRegistry: ArrayList<android.app.Service> = ArrayList()
        internal val serviceIdRegistry: ArrayList<String> = ArrayList()
        @JvmField val MODE_PRIVATE = 0
        @JvmField val MODE_APPEND = 32768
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
        @JvmField val USER_SERVICE = "user"
    }

    // Kotlin properties compile to the Java-style getters (getResources, getPackageName,
    // getApplicationContext) that Android DEX code calls directly.
    open val resources: Resources = Resources()
    private var assetsValue: android.content.res.AssetManager? = null
    open fun getAssets(): android.content.res.AssetManager {
        var a = assetsValue
        if (a == null) { a = android.content.res.AssetManager(); assetsValue = a }
        return a
    }
    var packageName: String = "app.hello"
    open var applicationContext: Context = this
    private val serviceCache: MutableMap<String, Any?> = java.util.HashMap()
    private var layoutInflaterValue: android.view.LayoutInflater? = null

    constructor() { }
    constructor(base: Context?) { adoptBase(base) }
    /** Copy identity from a base context without touching its theme (used by
     *  createConfigurationContext, where the base's getTheme may itself call
     *  createConfigurationContext and would recurse). */
    internal constructor(base: Context?, adoptTheme: Boolean) {
        if (base != null) {
            packageName = base.packageName
            applicationContext = base.applicationContext
            if (adoptTheme) themeValue = base.getTheme()
        }
    }
    private fun adoptBase(base: Context?) {
        if (base != null) {
            packageName = base.packageName
            applicationContext = base.applicationContext
            themeValue = base.getTheme()
        }
    }

    open fun getMainLooper(): android.os.Looper = android.os.Looper.getMainLooper()
    open fun createWindowContext(type: Int, options: android.os.Bundle?): Context = Context(this)
    open fun createWindowContext(display: android.view.Display?, type: Int, options: android.os.Bundle?): Context = Context(this)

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
            simple.endsWith("UserManager") -> USER_SERVICE
            simple.endsWith("JobScheduler") -> "jobscheduler"
            simple.endsWith("FingerprintManager") -> "fingerprint"
            simple.endsWith("PowerManager") -> POWER_SERVICE
            simple.endsWith("SensorManager") -> SENSOR_SERVICE
            simple.endsWith("CameraManager") -> "camera"
            simple.endsWith("AlarmManager") -> ALARM_SERVICE
            simple.endsWith("KeyguardManager") -> KEYGUARD_SERVICE
            simple.endsWith("NotificationManager") -> NOTIFICATION_SERVICE
            simple.endsWith("ConnectivityManager") -> CONNECTIVITY_SERVICE
            simple.endsWith("AudioManager") -> "audio"
            simple.endsWith("TelephonyManager") -> "telephony"
            simple.endsWith("ClipboardManager") -> CLIPBOARD_SERVICE
            simple.endsWith("ShortcutManager") -> "shortcut"
            simple.endsWith("PackageManager") -> "package"
            simple.endsWith("AppOpsManager") -> "appops"
            simple.endsWith("DownloadManager") -> "download"
            simple.endsWith("DevicePolicyManager") -> "device_policy"
            simple.endsWith("UiModeManager") -> "uimode"
            simple.endsWith("LocationManager") -> "location"
            simple.endsWith("WifiManager") -> "wifi"
            simple.endsWith("MediaSessionManager") -> "media_session"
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
        WINDOW_SERVICE -> windowManagerInstance()
        LAYOUT_INFLATER_SERVICE -> {
            var li = layoutInflaterValue
            if (li == null) {
                li = android.view.LayoutInflater(this)
                // Like Android, the Activity is the inflater's private factory
                // (FragmentActivity overrides Activity.onCreateView to handle
                // <fragment> tags), even when the inflater is obtained through
                // LayoutInflater.from(context) before getLayoutInflater().
                val self = this
                if (self is android.view.LayoutInflater.Factory2) {
                    try { li.setPrivateFactory(self) } catch (e: Throwable) { }
                }
                layoutInflaterValue = li
            }
            li
        }
        INPUT_METHOD_SERVICE -> ensureService("Landroid/view/inputmethod/InputMethodManager;")
        DISPLAY_SERVICE -> ensureService("Landroid/hardware/display/DisplayManager;")
        CLIPBOARD_SERVICE -> ensureService("Landroid/content/ClipboardManager;")
        ACTIVITY_SERVICE -> android.app.ActivityManager(this)
        NOTIFICATION_SERVICE -> android.app.NotificationManager(this)
        "audio" -> ensureService("Landroid/media/AudioManager;")
        POWER_SERVICE -> ensureService("Landroid/os/PowerManager;")
        SENSOR_SERVICE -> ensureService("Landroid/hardware/SensorManager;")
        "camera" -> ensureService("Landroid/hardware/camera2/CameraManager;")
        USER_SERVICE -> ensureService("Landroid/os/UserManager;")
        "jobscheduler" -> ensureService("Landroid/app/job/JobScheduler;")
        "connectivity" -> ensureService("Landroid/net/ConnectivityManager;")
        "storage" -> ensureService("Landroid/os/storage/StorageManager;")
        "account" -> android.accounts.AccountManager.get(this)
        ALARM_SERVICE -> ensureService("Landroid/app/AlarmManager;")
        KEYGUARD_SERVICE -> ensureService("Landroid/app/KeyguardManager;")
        "locale" -> ensureService("Landroid/app/LocaleManager;")
        "restrictions" -> ensureService("Landroid/content/RestrictionsManager;")
        "package" -> getPackageManager()
        "shortcut" -> ensureService("Landroid/content/pm/ShortcutManager;")
        "appops" -> ensureService("Landroid/app/AppOpsManager;")
        "launcher_apps" -> ensureService("Landroid/content/pm/LauncherApps;")
        "permission_controller" -> ensureService("Landroid/permission/PermissionControllerManager;")
        "telephony" -> ensureService("Landroid/telephony/TelephonyManager;")
        "vibrator" -> ensureService("Landroid/os/Vibrator;")
        "location" -> ensureService("Landroid/location/LocationManager;")
        "wifi" -> ensureService("Landroid/net/wifi/WifiManager;")
        "download" -> ensureService("Landroid/app/DownloadManager;")
        "device_policy" -> ensureService("Landroid/app/admin/DevicePolicyManager;")
        "uimode" -> ensureService("Landroid/app/UiModeManager;")
        "media_session" -> ensureService("Landroid/media/session/MediaSessionManager;")
        "captioning" -> ensureService("Landroid/view/accessibility/CaptioningManager;")
        "phone" -> ensureService("Landroid/telephony/TelephonyManager;")
        "vibrator_manager" -> ensureService("Landroid/os/VibratorManager;")
        "role" -> ensureService("Landroid/app/role/RoleManager;")
        "bluetooth" -> ensureService("Landroid/bluetooth/BluetoothManager;")
        "nfc" -> ensureService("Landroid/nfc/NfcManager;")
        "fingerprint" -> ensureService("Landroid/hardware/fingerprint/FingerprintManager;")
        "input" -> ensureService("Landroid/hardware/input/InputManager;")
        "usb" -> ensureService("Landroid/hardware/usb/UsbManager;")
        "batteryproperties" -> ensureService("Landroid/os/BatteryPropertiesRegistrar;")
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
    private val componentCallbacksList = ArrayList<ComponentCallbacks>()
    fun registerComponentCallbacks(cb: ComponentCallbacks) { if (!componentCallbacksList.contains(cb)) componentCallbacksList.add(cb) }
    fun unregisterComponentCallbacks(cb: ComponentCallbacks) { componentCallbacksList.remove(cb) }
    internal fun dispatchLowMemory() { for (cb in ArrayList(componentCallbacksList)) { try { cb.onLowMemory() } catch (e: Throwable) { } } }
    internal fun dispatchTrimMemory(level: Int) { for (cb in ArrayList(componentCallbacksList)) { try { (cb as? ComponentCallbacks2)?.onTrimMemory(level) } catch (e: Throwable) { } } }
    internal fun dispatchConfigurationChanged(config: android.content.res.Configuration) { for (cb in ArrayList(componentCallbacksList)) { try { cb.onConfigurationChanged(config) } catch (e: Throwable) { } } }
    fun getContentResolver(): ContentResolver = ContentResolver()
    open fun getDisplay(): android.view.Display = android.view.Display()
    private var classLoaderValue: ClassLoader? = null
    fun getClassLoader(): ClassLoader? {
        var c = classLoaderValue
        if (c == null) { c = ClassLoader.getSystemClassLoader(); classLoaderValue = c }
        return c
    }
    external fun nativeCheckPermission(pkg: String, perm: String): Int
    external fun nativeRequestPermission(pkg: String, perm: String): Boolean
    open fun checkSelfPermission(p: String): Int = nativeCheckPermission(packageName, p)
    // Context.checkPermission(perm, pid, uid): our sandbox runs a single app
    // process, so a permission check for our own pid/uid is granted (matches the
    // previous Activity.checkPermission default; checkSelfPermission remains the
    // API for runtime permission state).
    open fun checkPermission(perm: String?, pid: Int, uid: Int): Int = if (perm == null || nativeCheckPermission(packageName, perm) == 0) 0 else -1
    open fun isUiContext(): Boolean = true
    private val receivers = ArrayList<Any?>()
    open fun registerReceiver(receiver: Any?, filter: Any?): android.content.Intent? { if (receiver != null) receivers.add(receiver); return null }
    open fun registerReceiver(receiver: Any?, filter: Any?, flags: Int): android.content.Intent? = registerReceiver(receiver, filter)
    open fun registerReceiver(receiver: Any?, filter: Any?, broadcastPermission: String?, scheduler: android.os.Handler?): android.content.Intent? = registerReceiver(receiver, filter)
    open fun registerReceiver(receiver: Any?, filter: Any?, broadcastPermission: String?, scheduler: android.os.Handler?, flags: Int): android.content.Intent? = registerReceiver(receiver, filter)
    open fun unregisterReceiver(receiver: Any?) { receivers.remove(receiver) }
    fun requestPermission(p: String): Boolean = nativeRequestPermission(packageName, p)
    fun getDataDirPath(): String = "/data/user/0/" + packageName
    fun getFilesDirPath(): String = getDataDirPath() + "/files"
    fun getCacheDirPath(): String = getDataDirPath() + "/cache"
    fun getDatabasePathPath(name: String): String = getDataDirPath() + "/databases/" + name
    private var packageManagerValue: android.content.pm.PackageManager? = null
    fun getApplicationInfo(): android.content.pm.ApplicationInfo {
        val ai = android.content.pm.ApplicationInfo(packageName, packageName)
        ai.processName = packageName
        return ai
    }
    fun getApplicationInfo(flags: Int): android.content.pm.ApplicationInfo = getApplicationInfo()
    fun getPackageManager(): android.content.pm.PackageManager {
        var pm = packageManagerValue
        if (pm == null) { pm = android.content.pm.PackageManager(this); packageManagerValue = pm }
        return pm
    }
    internal var startedActivities: ArrayList<Intent> = ArrayList()
    open fun startActivity(intent: Intent) { startedActivities.add(intent) }
    open fun startActivity(intent: Intent, options: Bundle?) { startedActivities.add(intent) }
    internal val sentBroadcasts = ArrayList<Intent>()
    fun sendBroadcast(intent: Intent) { sentBroadcasts.add(intent) }
    fun sendBroadcast(intent: Intent, receiverPermission: String?) { sentBroadcasts.add(intent) }
    fun getMainExecutor(): java.util.concurrent.Executor = java.util.concurrent.Executors.newSingleThreadExecutor()
    fun getSystemServiceName(serviceClass: Class<*>): String? = when (serviceClass.name) {
        "android.view.WindowManager" -> "window"
        "android.view.LayoutInflater" -> "layout_inflater"
        "android.app.ActivityManager" -> "activity"
        "android.app.NotificationManager" -> "notification"
        "android.app.AlarmManager" -> "alarm"
        "android.app.KeyguardManager" -> "keyguard"
        "android.app.AppOpsManager" -> "appops"
        "android.content.ClipboardManager" -> "clipboard"
        "android.content.pm.PackageManager" -> "package"
        "android.content.pm.ShortcutManager" -> "shortcut"
        "android.content.pm.LauncherApps" -> "launcherapps"
        "android.hardware.input.InputManager" -> "input"
        "android.hardware.SensorManager" -> "sensor"
        "android.hardware.Camera" -> "camera"
        "android.location.LocationManager" -> "location"
        "android.telephony.TelephonyManager" -> "phone"
        "android.view.inputmethod.InputMethodManager" -> "input_method"
        "android.view.accessibility.AccessibilityManager" -> "accessibility"
        "android.net.ConnectivityManager" -> "connectivity"
        "android.net.wifi.WifiManager" -> "wifi"
        "android.os.VibratorManager" -> "vibrator_manager"
        "android.os.PowerManager" -> "power"
        "android.media.AudioManager" -> "audio"
        "android.media.session.MediaSessionManager" -> "media_session"
        "android.app.UiModeManager" -> "uimode"
        "android.os.UserManager" -> "user"
        "android.os.StorageManager" -> "storage"
        "android.content.RestrictionsManager" -> "restrictions"
        "android.app.role.RoleManager" -> "role"
        "android.nfc.NfcManager" -> "nfc"
        "android.bluetooth.BluetoothManager" -> "bluetooth"
        "android.net.NetworkStatsManager" -> "netstats"
        "android.app.job.JobScheduler" -> "jobscheduler"
        "android.view.DisplayManager" -> "display"
        else -> null
    }
    open fun getDatabasePath(name: String): java.io.File = java.io.File(getDatabasePathPath(name))
    open fun openOrCreateDatabase(name: String, mode: Int, factory: Any?): Any =
        android.database.sqlite.SQLiteDatabase.openOrCreateDatabase(getDatabasePathPath(name), null)
    open fun openOrCreateDatabase(name: String, mode: Int, factory: Any?, errorHandler: Any?): Any =
        android.database.sqlite.SQLiteDatabase.openOrCreateDatabase(getDatabasePathPath(name), null)
    open fun openFileOutput(name: String, mode: Int): java.io.FileOutputStream {
        val dir = java.io.File(getFilesDirPath())
        if (!dir.exists()) dir.mkdirs()
        val f = java.io.File(dir, name)
        return if ((mode and MODE_APPEND) != 0) java.io.FileOutputStream(f, true) else java.io.FileOutputStream(f, false)
    }
    open fun openFileInput(name: String): java.io.FileInputStream = java.io.FileInputStream(java.io.File(getFilesDirPath(), name))
    open fun deleteDatabase(name: String): Boolean {
        val p = getDatabasePathPath(name)
        java.io.File(p).delete()
        java.io.File(p + "-journal").delete()
        java.io.File(p + "-wal").delete()
        java.io.File(p + "-shm").delete()
        return true
    }
    open fun getFilesDir(): java.io.File = java.io.File(getFilesDirPath())
    open fun getCacheDir(): java.io.File = java.io.File(getCacheDirPath())
    fun getExternalFilesDir(type: String?): java.io.File? = java.io.File(getFilesDirPath())
    fun getExternalFilesDirs(type: String?): Array<java.io.File?> = arrayOf(getExternalFilesDir(type))
    fun getExternalCacheDir(): java.io.File? = java.io.File(getCacheDirPath())
    fun getExternalCacheDirs(): Array<java.io.File?> = arrayOf(getExternalCacheDir())
    fun getExternalMediaDirs(): Array<java.io.File?> = arrayOf(getExternalFilesDir(null))
    open fun getCodeCacheDir(): java.io.File = java.io.File(getCacheDirPath())
    open fun getNoBackupFilesDir(): java.io.File = java.io.File(getFilesDirPath())
    open fun getSharedPreferences(name: String, mode: Int): SharedPreferences = SharedPreferences.forName(packageName, name)

    // ---- services ---------------------------------------------------------
    // Android services live in the app process, not on a single Context
    // instance: an Activity, an Application and a Service all share the same
    // running-service table (otherwise a Service calling startService() would
    // not see itself and would instantiate recursively).
    private val services: ArrayList<android.app.Service> get() = serviceRegistry
    private val serviceIds: ArrayList<String> get() = serviceIdRegistry

    /** Internal startService implementation (same-process lifecycle + host request). */
    open fun startServiceImpl(service: Intent): Any? {
        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return null
        val cls = componentClass(comp)
        // 1) same-process service class in the DEX: instantiate + run lifecycle.
        //    A component in another package is a different process -> host.
        // A class present in the app's own DEX is same-process even when its
        // package differs from applicationId (e.g. Nextcloud app id is
        // com.nextcloud.client but its services are under
        // com.owncloud.android.services). Only fall through to the host for
        // classes that cannot be loaded locally.
        if (cls != null) {
            val existing = findService(cls)
            if (existing != null) {
                existing.runStart(service, 0, serviceIds.size + 1)
                return existing
            }
            val svc = try { Class.forName(cls).newInstance() as? android.app.Service } catch (e: Throwable) { null }
            if (svc != null) {
                svc.attachBaseContext(this)
                services.add(svc); serviceIds.add(cls)
                svc.runCreate()
                svc.runStart(service, 0, serviceIds.size)
                return svc
            }
        }
        // 2) cross-process / cross-app service: ask the host to schedule it in
        //    its own package process (isolated VM/data dir).
        return android.app.ActivityThread.nativeStartService(comp, service.toString())
    }
    /**
     * Starts a service and returns the started Service instance (same-process)
     * or the host's "started:<pkg>" result (cross-process). The Android SDK
     * declares a ComponentName return; callers compiled against the SDK route
     * here through the overlay compatible-signature fallback and get the
     * returned value as-is, while in-sandbox tests can use the instance.
     */
    open fun startService(service: Intent): Any? = startServiceImpl(service)
    open fun startForegroundService(service: Intent): Any? = startService(service)
    open fun stopService(service: Intent): Boolean {
        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return false
        val cls = componentClass(comp)
        if (cls != null && (cls.startsWith(packageName + ".") || cls == packageName)) {
            val svc = findService(cls)
            if (svc != null) { svc.runDestroy(); services.remove(svc); serviceIds.remove(cls); return true }
        }
        val r = android.app.ActivityThread.nativeStopService(comp)
        return r != null
    }
    open fun bindService(service: Intent, conn: android.content.ServiceConnection, flags: Int): Boolean {
        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return false
        val cls = componentClass(comp)
        val existing = if (cls != null) findService(cls) else null
        val started = if (existing == null) startServiceImpl(service) else null
        val svc = existing ?: (started as? android.app.Service) ?: return false
        val binder = svc.runBind(service) ?: android.app.LocalBinder(svc)
        // As on Android, onServiceConnected receives the ComponentName of the
        // bound service (apps compare it with Intent.getComponent()).
        val cn = service.getComponent() ?: android.content.ComponentName(packageName, svc.javaClass.name)
        // Android delivers onServiceConnected asynchronously on the main
        // looper (apps bind in a constructor before their fields are
        // initialized and rely on the callback arriving later).
        val cb: Runnable = Runnable { conn.onServiceConnected(cn, binder) }
        android.os.Handler(android.os.Looper.getMainLooper()).post(cb)
        return true
    }
    open fun unbindService(conn: android.content.ServiceConnection) { conn.onServiceDisconnected(null) }
    open fun getRunningServices(): ArrayList<android.app.Service> = services
    private fun findService(cls: String): android.app.Service? {
        for (i in services.indices) if (serviceIds[i] == cls) return services[i]
        return null
    }
    private fun componentClass(comp: String): String? {
        // Manual scan: avoid kotlin.text StringsKt indexOf/contains paths
        // (trimmed stdlib recursion) and keep this hot path in plain chars.
        var slash = -1
        var dot = -1
        var i = 0
        val n = comp.length
        while (i < n) {
            val c = comp.get(i)
            if (c == '/' && slash < 0) slash = i
            if (c == '.' && dot < 0) dot = i
            i++
        }
        if (slash >= 0) {
            val pkg = comp.substring(0, slash)
            val rel = comp.substring(slash + 1)
            if (rel.length > 0 && rel.get(0) == '.') return pkg + rel
            return rel
        }
        if (dot >= 0) return comp
        return null
    }
    fun getObbDir(): java.io.File = java.io.File("/data/user/0/" + packageName + "/Android/obb")
    fun createDeviceProtectedStorageContext(): Context = this
    fun createConfigurationContext(overrideConfiguration: android.content.res.Configuration): Context {
        // Android returns a distinct context with resources for the override
        // configuration; returning `this` makes apps that call
        // createConfigurationContext(cfg).getResources() recurse forever
        // (e.g. Notally's ContextThemeWrapper subclass).
        return Context(this, false)
    }
    fun createDisplayContext(display: android.view.Display): Context = this
    private var deviceProtectedStorageValue: Boolean = false
    fun isDeviceProtectedStorage(): Boolean = deviceProtectedStorageValue
    private var themeValue: android.content.res.Resources.Theme? = null
    private var themeResId: Int = 0
    private var manifestThemeId: Int = 0
    open fun getString(id: Int): String = resources.getString(id)
    open fun getString(id: Int, vararg args: Any?): String = resources.getString(id, *args)
    open fun getText(id: Int): CharSequence = resources.getString(id)
    open fun getDrawable(resid: Int): android.graphics.drawable.Drawable? = resources.getDrawable(resid, getTheme())
    open fun getColor(resid: Int): Int = resources.getColor(resid, getTheme())
    open fun getColorStateList(resid: Int): android.content.res.ColorStateList? = resources.getColorStateList(resid, getTheme())
    open fun getTheme(): android.content.res.Resources.Theme {
        var t = themeValue
        if (t == null) {
            t = resources.newTheme()
            val id = if (themeResId != 0) themeResId else resources.nativeGetThemeResId()
            if (id != 0) t.applyStyle(id)
            themeValue = t
        }
        return t
    }
    open fun setTheme(resid: Int) {
        // Android applies the style onto the current theme (which already
        // carries the inherited manifest/context theme) rather than replacing
        // it: app themes can be overlays (ThemeOverlay.*, postSplashScreenTheme)
        // that rely on attributes inherited from the base theme.
        val base = themeValue
        val t = if (base != null) {
            val nt = resources.newTheme(); nt.setTo(base); nt
        } else {
            resources.newTheme()
        }
        val cur = if (manifestThemeId != 0) manifestThemeId else try { resources.nativeGetThemeResId() } catch (e: Throwable) { 0 }
        if (resid != 0) t.applyStyle(resid)
        if (cur != 0 && cur != resid) t.applyStyleIfMissing(cur)
        themeValue = t
        if (resid != 0) themeResId = resid
    }
    fun getThemeResId(): Int = if (themeResId != 0) themeResId else try { resources.nativeGetThemeResId() } catch (e: Throwable) { 0 }
    fun obtainStyledAttributes(attrs: IntArray): android.content.res.TypedArray = getTheme().obtainStyledAttributes(attrs)
    fun obtainStyledAttributes(set: android.util.AttributeSet?, attrs: IntArray): android.content.res.TypedArray = getTheme().obtainStyledAttributes(set, attrs)
    fun obtainStyledAttributes(set: android.util.AttributeSet?, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): android.content.res.TypedArray = getTheme().obtainStyledAttributes(set, attrs, defStyleAttr, defStyleRes)
    fun obtainStyledAttributes(attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): android.content.res.TypedArray = getTheme().obtainStyledAttributes(null, attrs, defStyleAttr, defStyleRes)
    fun obtainStyledAttributes(style: Int, attrs: IntArray): android.content.res.TypedArray = getTheme().obtainStyledAttributes(style, attrs)
    fun applyTheme(resid: Int) { if (resid != 0) getTheme().applyStyle(resid) }
    open fun setThemeFromManifest() { manifestThemeId = try { resources.nativeGetThemeResId() } catch (e: Throwable) { 0 }; if (themeValue == null) getTheme() }
    open fun setThemeFromManifest(id: Int) {
        if (id != 0) manifestThemeId = id
        val t = resources.newTheme()
        if (id != 0) t.applyStyle(id)
        themeValue = t
        themeResId = id
    }
}

interface ComponentCallbacks {
    fun onConfigurationChanged(newConfig: android.content.res.Configuration)
    fun onLowMemory() { }
}
interface ComponentCallbacks2 : ComponentCallbacks {
    fun onTrimMemory(level: Int) { }
}

/** Non-self-referential base context for an Activity: delegating theme and
 *  resources back to the activity keeps its applied theme while avoiding a
 *  `getBaseContext()` cycle (apps walk the ContextWrapper chain). */
internal class ActivityBaseContext(val activity: android.app.Activity) : Context(activity) {
    // The Activity itself owns the theme/resources; this base only needs to be a
    // non-self-referential Context for apps walking getBaseContext(). Do not
    // delegate back into the activity (would recurse through ContextWrapper).
}

open class ContextWrapper(base: Context?) : Context(base) {
    private var baseValue: Context? = base
    open fun createPackageContext(packageName: String, flags: Int): Context = Context(this)
    open fun getDir(name: String, mode: Int): java.io.File {
        val d = java.io.File(getDataDirPath(), name)
        if (!d.exists()) d.mkdirs()
        return d
    }
    private var restrictedValue: Boolean = false
    open fun isRestricted(): Boolean = restrictedValue
    open fun checkCallingOrSelfPermission(permission: String?): Int = checkSelfPermission(permission ?: "")
    open fun getBaseContext(): Context? = baseValue
    fun setBaseContext(base: Context?) { baseValue = base; if (base != null) { packageName = base.packageName; applicationContext = base.applicationContext } }
    open fun moveDatabaseFrom(sourceContext: Context?, name: String?): Boolean {
        val src = sourceContext ?: return false
        val nm = name ?: return false
        return try {
            val from = java.io.File(src.getDatabasePath(nm).getAbsolutePath())
            val to = getDatabasePath(nm)
            if (!from.exists()) return false
            to.getParentFile()?.mkdirs()
            from.copyTo(to, overwrite = true)
            true
        } catch (e: Throwable) { false }
    }
    open fun moveSharedPreferencesFrom(sourceContext: Context?, name: String?): Boolean {
        val src = sourceContext ?: return false
        val nm = name ?: return false
        return try {
            val from = java.io.File(src.getDataDirPath() + "/shared_prefs/" + nm + ".xml")
            val to = java.io.File(getDataDirPath() + "/shared_prefs/" + nm + ".xml")
            if (!from.exists()) return false
            to.getParentFile()?.mkdirs()
            from.copyTo(to, overwrite = true)
            true
        } catch (e: Throwable) { false }
    }
    open fun attachBaseContext(base: Context?) { setBaseContext(base) }
    override fun getTheme(): android.content.res.Resources.Theme {
        val b = baseValue
        if (b != null && b !== this && b !is ActivityBaseContext) return b.getTheme()
        return super.getTheme()
    }
    override val resources: Resources get() {
        val b = baseValue
        if (b != null && b !== this && b !is ActivityBaseContext) return b.resources
        return super.resources
    }
}

open class ContentResolver {
    private val observers = ArrayList<android.database.ContentObserver>()
    fun getPersistedUriPermissions(): MutableList<Any?> = ArrayList<Any?>()
    private var notifyChangeCount: Int = 0
    private var lastNotifiedUri: android.net.Uri? = null
    fun notifyChange(uri: android.net.Uri?, observer: android.database.ContentObserver?) { notifyChangeCount++; lastNotifiedUri = uri }
    fun notifyChange(uri: android.net.Uri?, observer: android.database.ContentObserver?, syncToNetwork: Boolean) { notifyChangeCount++; lastNotifiedUri = uri }
    fun getNotifyChangeCount(): Int = notifyChangeCount
    fun getLastNotifiedUri(): android.net.Uri? = lastNotifiedUri
    fun applyBatch(authority: String?, operations: ArrayList<android.content.ContentProviderOperation>?): Array<android.content.ContentProviderResult> {
        val ops = operations ?: return emptyArray()
        val out = Array<android.content.ContentProviderResult>(ops.size) { android.content.ContentProviderResult() }
        return out
    }
    private var settingsValues: HashMap<String, Any?>? = null
    fun registerContentObserver(uri: android.net.Uri?, notifyForDescendants: Boolean, observer: android.database.ContentObserver?) { if (observer != null && !observers.contains(observer)) observers.add(observer) }
    fun unregisterContentObserver(observer: android.database.ContentObserver?) { observers.remove(observer) }
    fun getType(uri: android.net.Uri?): String? {
        val p = android.content.ContentProvider.lookup(uri) ?: return null
        return try { p.getType(uri!!) } catch (e: Throwable) { null }
    }
    fun query(uri: android.net.Uri?, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): android.database.Cursor {
        val p = android.content.ContentProvider.lookup(uri)
        if (p == null) return emptyCursor(uri, projection)
        return try { p.query(uri!!, projection, selection, selectionArgs, sortOrder) ?: emptyCursor(uri, projection) } catch (e: Throwable) { emptyCursor(uri, projection) }
    }
    /** A zero-row cursor that still exposes the requested projection columns
     *  (apps call getColumnIndexOrThrow on MediaStore / provider results). */
    private fun emptyCursor(uri: android.net.Uri?, projection: Array<String>?): android.database.Cursor {
        val c = android.database.Cursor()
        if (projection != null && projection.isNotEmpty()) c.setColumnNamesForRuntime(projection)
        else {
            val auth = uri?.getAuthority() ?: ""
            if (auth.startsWith("media")) {
                c.setColumnNamesForRuntime(arrayOf("_id", "_data", "title", "artist", "album", "album_id", "artist_id", "duration", "track", "is_music", "title_key", "date_added", "mime_type", "size", "_display_name"))
            }
        }
        return c
    }
    fun query(uri: android.net.Uri?, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?, cancellationSignal: android.os.CancellationSignal?): android.database.Cursor = query(uri, projection, selection, selectionArgs, sortOrder)
    fun query(uri: android.net.Uri?, projection: Array<String>?, queryArgs: android.os.Bundle?, cancellationSignal: android.os.CancellationSignal?): android.database.Cursor = query(uri, projection, null, null, null)
    fun insert(uri: android.net.Uri?, values: android.content.ContentValues?): android.net.Uri? {
        val p = android.content.ContentProvider.lookup(uri) ?: return null
        return try { p.insert(uri!!, values) } catch (e: Throwable) { null }
    }
    fun update(uri: android.net.Uri?, values: android.content.ContentValues?, where: String?, selectionArgs: Array<String>?): Int {
        val p = android.content.ContentProvider.lookup(uri) ?: return 0
        return try { p.update(uri!!, values, where, selectionArgs) } catch (e: Throwable) { 0 }
    }
    fun delete(uri: android.net.Uri?, where: String?, selectionArgs: Array<String>?): Int {
        val p = android.content.ContentProvider.lookup(uri) ?: return 0
        return try { p.delete(uri!!, where, selectionArgs) } catch (e: Throwable) { 0 }
    }
    private var lastCallMethod: String? = null
    private var lastCallArg: String? = null
    private var lastCallExtras: android.os.Bundle? = null
    private var callCount: Int = 0
    fun call(uri: android.net.Uri?, method: String?, arg: String?, extras: android.os.Bundle?): android.os.Bundle? { lastCallMethod = method; lastCallArg = arg; lastCallExtras = extras; callCount++; return null }
    fun call(authority: String?, method: String?, arg: String?, extras: android.os.Bundle?): android.os.Bundle? { lastCallMethod = method; lastCallArg = arg; lastCallExtras = extras; callCount++; return null }
    fun getLastCallMethod(): String? = lastCallMethod
    fun getLastCallArg(): String? = lastCallArg
    fun getLastCallExtras(): android.os.Bundle? = lastCallExtras
    fun getCallCount(): Int = callCount
}


/** SharedPreferences backed by the host's persistent per-app preference store. */
class SharedPreferences private constructor(val packageName: String, val name: String, private val storeKey: String) {
    constructor(packageName: String, name: String) : this(packageName, name, packageName + "/" + name)
    companion object {
        // Android guarantees one SharedPreferences instance per (package, name).
        private val stores: MutableMap<String, MutableMap<String, Any?>> = java.util.HashMap()
        private val loadedKeys: MutableSet<String> = java.util.HashSet()
        private val instances: MutableMap<String, SharedPreferences> = java.util.HashMap()
        internal fun forName(pkg: String, name: String): SharedPreferences {
            val k = pkg + "/" + name
            var sp = instances[k]
            if (sp == null) { sp = SharedPreferences(pkg, name, k); instances[k] = sp }
            return sp
        }
        internal fun dataOf(pkg: String, name: String): MutableMap<String, Any?> = dataFor(pkg + "/" + name)
        internal fun dataFor(k: String): MutableMap<String, Any?> {
            var m = stores.get(k)
            if (m == null) { m = java.util.LinkedHashMap(); stores.put(k, m) }
            return m
        }
        internal fun snapshotNames(pkg: String): ArrayList<String> {
            val out = ArrayList<String>()
            for (k in stores.keys) {
                val prefix = pkg + "/"
                if (k.startsWith(prefix)) out.add(k.substring(prefix.length))
            }
            return out
        }
        internal fun isLoaded(pkg: String, name: String): Boolean = loadedKeys.contains(pkg + "/" + name)
        internal fun markLoaded(pkg: String, name: String) { loadedKeys.add(pkg + "/" + name) }
    }
    private val data: MutableMap<String, Any?> get() = dataFor(storeKey)
    private var loaded: Boolean
        get() = loadedKeys.contains(storeKey)
        set(v) { if (v) loadedKeys.add(storeKey) }
    interface OnSharedPreferenceChangeListener { fun onSharedPreferenceChanged(sp: SharedPreferences?, key: String?) }
    external fun nativeLoad(pkg: String, name: String): String?
    external fun nativeSave(pkg: String, name: String, data: String): Boolean

    private fun ensureLoaded() {
        if (loaded) return
        loaded = true
        val raw = nativeLoad(packageName, name)
        if (raw == null || raw.length == 0) return
        // serialised as lines "type:key=value" with \n separators and escaped values
        var i = 0
        while (i < raw.length) {
            var j = i
            while (j < raw.length && raw[j] != '\n') j++
            val line = raw.substring(i, j)
            i = j + 1
            val c = line.indexOf(':')
            val e = line.indexOf('=', c + 1)
            if (c <= 0 || e < 0) continue
            val t = line.substring(0, c)
            val k = unescape(line.substring(c + 1, e))
            val v = unescape(line.substring(e + 1))
            when (t) {
                "S" -> data.put(k, v)
                "I" -> data.put(k, parseInt(v))
                "L" -> data.put(k, parseLong(v))
                "F" -> data.put(k, v.toFloatOrNull() ?: 0f)
                "B" -> data.put(k, v == "1")
                "Z" -> {
                    val set = java.util.HashSet<String>()
                    var start = 0
                    while (start <= v.length) {
                        var end = start
                        while (end < v.length && v[end] != '\u001f') end++
                        if (end > start || start < v.length) set.add(unescape(v.substring(start, end)))
                        if (end >= v.length) break
                        start = end + 1
                    }
                    data.put(k, set)
                }
            }
        }
    }
    internal fun unescape(s: String): String {
        if (s.indexOf('\\') < 0) return s
        val b = StringBuilder()
        var i = 0
        while (i < s.length) {
            val c = s[i]
            if (c == '\\' && i + 1 < s.length) {
                val n = s[i + 1]
                when (n) {
                    'n' -> b.append('\n')
                    'r' -> b.append('\r')
                    '\\' -> b.append('\\')
                    'e' -> b.append('=')
                    'c' -> b.append(':')
                    else -> b.append(n)
                }
                i += 2
            } else { b.append(c); i++ }
        }
        return b.toString()
    }
    internal fun escape(s: String): String {
        val b = StringBuilder()
        for (ch in s) {
            when (ch) {
                '\\' -> b.append("\\\\")
                '\n' -> b.append("\\n")
                '\r' -> b.append("\\r")
                '=' -> b.append("\\e")
                ':' -> b.append("\\c")
                else -> b.append(ch)
            }
        }
        return b.toString()
    }
    private fun parseInt(s: String): Int {
        var neg = false; var i = 0
        if (s.length > 0 && s[0] == '-') { neg = true; i = 1 }
        var v = 0
        while (i < s.length) {
            val c = s[i]
            if (c < '0' || c > '9') return 0
            v = v * 10 + (c - '0')
            i++
        }
        return if (neg) -v else v
    }
    private fun parseLong(s: String): Long {
        var neg = false; var i = 0
        if (s.length > 0 && s[0] == '-') { neg = true; i = 1 }
        var v = 0L
        while (i < s.length) {
            val c = s[i]
            if (c < '0' || c > '9') return 0L
            v = v * 10L + (c - '0').toLong()
            i++
        }
        return if (neg) -v else v
    }
    fun getString(key: String, defValue: String?): String? { ensureLoaded(); return (data.get(key) as? String) ?: defValue }
    fun getInt(key: String, defValue: Int): Int { ensureLoaded(); return (data.get(key) as? Int) ?: defValue }
    fun getLong(key: String, defValue: Long): Long { ensureLoaded(); return (data.get(key) as? Long) ?: defValue }
    fun getFloat(key: String, defValue: Float): Float { ensureLoaded(); return (data.get(key) as? Float) ?: defValue }
    fun getBoolean(key: String, defValue: Boolean): Boolean { ensureLoaded(); return (data.get(key) as? Boolean) ?: defValue }
    @Suppress("UNCHECKED_CAST")
    fun getStringSet(key: String, defValues: Set<String>?): Set<String>? {
        ensureLoaded()
        val stored = data.get(key)
        if (stored is Set<*>) {
            val out = java.util.HashSet<String>()
            val raw: Set<Any?> = stored as Set<Any?>
            for (e in raw) if (e is String) out.add(e)
            return out
        }
        // Default value sets are filtered to Strings as well: callers (and
        // SharedPreferences itself) assume the returned set only has String
        // entries even when a caller passes a live map keySet as default.
        if (defValues == null) return null
        val out = java.util.HashSet<String>()
        val rawDef: Set<Any?> = defValues as Set<Any?>
        for (e in rawDef) if (e is String) out.add(e)
        return out
    }
    fun contains(key: String): Boolean { ensureLoaded(); return data.containsKey(key) }
    fun getAll(): MutableMap<String, Any?> { ensureLoaded(); return data }
    fun edit(): Editor = Editor(this)
    private val listeners: ArrayList<OnSharedPreferenceChangeListener> = ArrayList()
    fun registerOnSharedPreferenceChangeListener(l: OnSharedPreferenceChangeListener?) { if (l != null && !listeners.contains(l)) listeners.add(l) }
    fun unregisterOnSharedPreferenceChangeListener(l: OnSharedPreferenceChangeListener?) { listeners.remove(l) }
    internal fun fireListeners(keys: Collection<String>) {
        for (l in ArrayList(listeners)) for (k in keys) { try { l.onSharedPreferenceChanged(this, k) } catch (e: Throwable) { } }
    }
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
        fun commit(): Boolean {
            sp.getAll()
            if (clear) sp.getAll().clear()
            for (k in pending.keys) {
                val v = pending.get(k)
                if (v == null) sp.getAll().remove(k) else sp.getAll().put(k, v)
            }
            sp.writeBack()
            sp.fireListeners(pending.keys)
            return true
        }
        fun apply() { commit() }
    }
    internal fun writeBack() {
        val b = StringBuilder()
        val d = data
        for (k in d.keys) {
            val v = d.get(k)
            if (v is Int) b.append("I:").append(escape(k)).append('=').append(v).append('\n')
            else if (v is Long) b.append("L:").append(escape(k)).append('=').append(v).append('\n')
            else if (v is Float) b.append("F:").append(escape(k)).append('=').append(v).append('\n')
            else if (v is Boolean) b.append("B:").append(escape(k)).append('=').append(if (v) "1" else "0").append('\n')
            else if (v is Set<*>) {
                b.append("Z:").append(escape(k)).append('=')
                var first = true
                for (e in v) {
                    if (!first) b.append('\u001f')
                    b.append(escape(e?.toString() ?: ""))
                    first = false
                }
                b.append('\n')
            }
            else b.append("S:").append(escape(k)).append('=').append(escape(v?.toString() ?: "")).append('\n')
        }
        nativeSave(packageName, name, b.toString())
    }
}
