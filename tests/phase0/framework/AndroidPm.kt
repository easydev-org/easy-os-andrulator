package android.content.pm

import android.content.Context
import android.content.Intent

class PackageManager(private val context: Context?) {
    companion object {
        const val PERMISSION_GRANTED = 0
        const val PERMISSION_DENIED = -1
        const val GET_ACTIVITIES = 1
        const val GET_SERVICES = 4
        const val GET_PROVIDERS = 8
        const val GET_RECEIVERS = 2
        const val GET_META_DATA = 128
        const val MATCH_DEFAULT_ONLY = 0x00010000
        const val COMPONENT_ENABLED_STATE_DEFAULT = 0
        const val COMPONENT_ENABLED_STATE_ENABLED = 1
        const val COMPONENT_ENABLED_STATE_DISABLED = 2
        const val FEATURE_BLUETOOTH = "android.hardware.bluetooth"
        const val FEATURE_CAMERA = "android.hardware.camera"
        const val FEATURE_WIFI = "android.hardware.wifi"
    }
    external fun nativeGetPackageName(): String
    external fun nativeGetActivities(): Array<String>
    fun getPackageName(): String = nativeGetPackageName()
    fun getActivities(): Array<String> = nativeGetActivities()
    fun getApplicationInfo(packageName: String, flags: Int): ApplicationInfo? {
        if (packageName == getPackageName()) return ApplicationInfo(packageName, null)
        return null
    }
    fun getApplicationInfo(packageName: String, flags: Int, userId: Int): ApplicationInfo? = getApplicationInfo(packageName, flags)
    fun getApplicationLabel(info: ApplicationInfo): CharSequence = info.loadLabel(this)
    fun getActivityInfo(component: String, flags: Int): ActivityInfo? = ActivityInfo(component, null)
    fun getLaunchIntentForPackage(packageName: String): Intent? {
        if (packageName != getPackageName()) return null
        val acts = nativeGetActivities()
        val name = if (acts.size > 0) acts[0] else "app.hello.MainActivity"
        return Intent(Intent.ACTION_MAIN).setClassName(packageName, name)
    }
    fun getLaunchIntentSenderForPackage(packageName: String): Any? = null
    fun getInstalledPackages(flags: Int): MutableList<PackageInfo> {
        val out = ArrayList<PackageInfo>()
        out.add(PackageInfo(getPackageName()))
        return out
    }
    fun getInstalledApplications(flags: Int): MutableList<ApplicationInfo> {
        val out = ArrayList<ApplicationInfo>()
        out.add(ApplicationInfo(getPackageName(), null))
        return out
    }
    fun getPackageInfo(packageName: String, flags: Int): PackageInfo? {
        if (packageName == getPackageName()) return PackageInfo(packageName)
        return null
    }
    fun getPackageInfo(packageName: String, flags: Int, userId: Int): PackageInfo? = getPackageInfo(packageName, flags)
    fun resolveActivity(intent: Intent, flags: Int): ResolveInfo? {
        val c = intent.getComponent()
        if (c != null) return ResolveInfo(ActivityInfo(c, null), null)
        return null
    }
    fun queryIntentActivities(intent: Intent, flags: Int): MutableList<ResolveInfo> {
        val out = ArrayList<ResolveInfo>()
        val acts = nativeGetActivities()
        for (a in acts) out.add(ResolveInfo(ActivityInfo(a, null), null))
        return out
    }
    fun queryIntentActivities(intent: Intent, flags: Int, userId: Int): MutableList<ResolveInfo> = queryIntentActivities(intent, flags)
    fun queryIntentServices(intent: Intent, flags: Int): MutableList<ResolveInfo> {
        val out = ArrayList<ResolveInfo>()
        val acts = nativeGetActivities()
        for (a in acts) out.add(ResolveInfo(null, ServiceInfo(a, null)))
        return out
    }
    fun getPackagesForUid(uid: Int): Array<String> = arrayOf(getPackageName())
    fun getNameForUid(uid: Int): String? = getPackageName()
    fun checkPermission(perm: String, packageName: String): Int = PERMISSION_GRANTED
    fun checkPermission(perm: String, packageName: String, userId: Int): Int = PERMISSION_GRANTED
    fun checkSignatures(pkg1: String, pkg2: String): Int = 0
    fun hasSystemFeature(feature: String): Boolean = false
    fun hasSystemFeature(feature: String, version: Int): Boolean = false
    fun getSystemFeatureLevel(feature: String): Int = 0
    fun isPermissionRevokedByPolicy(perm: String, packageName: String): Boolean = false
    fun getPermissionInfo(perm: String, flags: Int): Any? = null
    fun getApplicationEnabledSetting(packageName: String): Int = COMPONENT_ENABLED_STATE_DEFAULT
    fun setApplicationEnabledSetting(packageName: String, newState: Int, flags: Int) { }
    fun getComponentEnabledSetting(component: Any?): Int = COMPONENT_ENABLED_STATE_DEFAULT
    fun setComponentEnabledSetting(component: Any?, newState: Int, flags: Int) { }
    fun getApplicationIcon(packageName: String): Any? = null
}

open class ApplicationInfo(packageName: String?, private val label: CharSequence?) {
    var packageName: String? = packageName
    var name: String? = packageName
    var versionName: String? = "1.0"
    var versionCode: Long = 1
    var minSdkVersion: Int = 34
    var targetSdkVersion: Int = 34
    var flags: Int = 0
    var uid: Int = 10000
    var enabled: Boolean = true
    var className: String? = packageName
    var dataDir: String = ""
    var processName: String? = packageName
    fun loadLabel(pm: PackageManager): CharSequence = label ?: (packageName ?: "")
    fun loadIcon(pm: PackageManager): Any? = null
    fun loadLogo(pm: PackageManager): Any? = null
}

open class ActivityInfo(className: String?, packageName: String?) {
    var name: String? = className
    var packageName: String? = packageName
    var exported: Boolean = true
    var enabled: Boolean = true
    var labelRes: Int = 0
    var theme: Int = 0
    fun loadLabel(pm: PackageManager): CharSequence = name ?: ""
}

open class ServiceInfo(className: String?, packageName: String?) {
    var name: String? = className
    var packageName: String? = packageName
    var exported: Boolean = false
    var enabled: Boolean = true
}

open class ResolveInfo(val activityInfo: ActivityInfo?, val serviceInfo: ServiceInfo?) {
    var priority: Int = 0
    var preferredOrder: Int = 0
    var match: Int = 0
    fun loadLabel(pm: PackageManager): CharSequence = activityInfo?.loadLabel(pm) ?: (serviceInfo?.name ?: "")
}

class PackageInfo(packageName: String?) {
    var packageName: String? = packageName
    var versionName: String? = "1.0"
    var versionCode: Long = 1
    var applicationInfo: ApplicationInfo? = null
    var activities: Array<ActivityInfo>? = null
    var permissions: Array<Any?>? = null
    var requestedPermissions: Array<String>? = null
}
