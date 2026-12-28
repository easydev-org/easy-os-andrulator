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
        const val INSTALL_REPLACE_EXISTING = 0x00000002
        const val INSTALL_ALLOW_TEST = 0x00000004
        const val INSTALL_FORWARD_LOCK = 0x00000001
        const val INSTALL_EXTERNAL = 0x00000008
        const val INSTALL_INTERNAL = 0x00000010
        const val INSTALL_FROM_ADB = 0x00000020
        const val INSTALL_ALL_USERS = 0x00000040
        const val INSTALL_ALLOW_DOWNGRADE = 0x00000080
        const val INSTALL_GRANT_RUNTIME_PERMISSIONS = 0x00000100
        const val INSTALL_FORCE_VOLUME_UUID = 0x00000200
        const val INSTALL_FORCE_PERMISSION_PROMPT = 0x00000400
    }
    external fun nativeGetPackageName(): String
    external fun nativeGetActivities(): Array<String>
    external fun nativeGetActivityThemes(): Array<String>
    external fun nativeGetInstalledApps(): Array<String>
    external fun nativeGetActivityMeta(className: String): Array<String>
    external fun nativeGetProviders(): Array<String>
    fun getPackageName(): String {
        val c = context
        if (c != null) return c.packageName
        return nativeGetPackageName()
    }
    fun getActivities(): Array<String> = nativeGetActivities()

    /** Installed-app registry: each native entry is "pkg|label|version|acts|perms". */
    private fun registry(): ArrayList<AppRecord> {
        val out = ArrayList<AppRecord>()
        val raw = nativeGetInstalledApps()
        for (e in raw) {
            val f = e.split("|")
            if (f.size < 5) continue
            out.add(AppRecord(f[0], f[1], f[2], splitList(f[3]), splitList(f[4])))
        }
        if (out.size == 0) {
            out.add(AppRecord(getPackageName(), getPackageName(), "1.0", splitList(joinList(nativeGetActivities())), ArrayList<String>()))
        }
        return out
    }
    private fun splitList(s: String): ArrayList<String> {
        val out = ArrayList<String>()
        if (s.isEmpty()) return out
        // String.split is native; avoids an interpreted per-character loop over
        // the app's full activity/permission list strings.
        for (part in s.split(",")) if (part.isNotEmpty()) out.add(part)
        return out
    }
    private fun joinList(xs: Array<String>): String {
        val b = StringBuilder()
        for (i in 0 until xs.size) { if (i > 0) b.append(','); b.append(xs[i]) }
        return b.toString()
    }
    class AppRecord(val pkg: String, val label: String, val version: String, val activities: ArrayList<String>, val perms: ArrayList<String>)

    private fun recordFor(pkg: String): AppRecord? {
        for (r in registry()) if (r.pkg == pkg) return r
        return null
    }
    fun getApplicationInfo(packageName: String, flags: Int): ApplicationInfo? {
        val r = recordFor(packageName) ?: return null
        val ai = ApplicationInfo(packageName, r.label)
        ai.versionName = r.version
        return ai
    }
    fun getApplicationInfo(packageName: String, flags: Int, userId: Int): ApplicationInfo? = getApplicationInfo(packageName, flags)
    fun getApplicationLabel(info: ApplicationInfo): CharSequence = info.loadLabel(this)
    fun getActivityInfo(component: android.content.ComponentName, flags: Int): ActivityInfo? {
        val pkg = component.getPackageName(); val cls = component.getClassName()
        val ai = getActivityInfo(pkg + "/" + cls, flags)
        if (ai != null) return ai
        val out = ActivityInfo(cls, pkg)
        out.applicationInfo = getApplicationInfo(pkg, 0)
        return out
    }
    private fun metaDataFor(cls: String): android.os.Bundle {
        val b = android.os.Bundle()
        try {
            for (entry in nativeGetActivityMeta(cls)) {
                val eq = entry.indexOf('=')
                if (eq <= 0) continue
                val key = entry.substring(0, eq)
                val raw = entry.substring(eq + 1)
                if (raw.length < 2) continue
                val v = raw.substring(2)
                when (raw[0]) {
                    'S' -> b.putString(key, v)
                    'I' -> b.putInt(key, v.toIntOrNull() ?: 0)
                    'Z' -> b.putBoolean(key, v == "1")
                    'F' -> b.putFloat(key, v.toFloatOrNull() ?: 0f)
                    'R' -> b.putInt(key, v.toIntOrNull() ?: 0)
                }
            }
        } catch (e: Throwable) { }
        return b
    }
    private fun fillMeta(ai: ActivityInfo, cls: String): ActivityInfo {
        ai.metaData = metaDataFor(cls)
        return ai
    }
    private fun parseMetaEntries(raw: String): android.os.Bundle {
        val b = android.os.Bundle()
        if (raw.isEmpty()) return b
        for (entry in raw.split(";")) {
            val eq = entry.indexOf('=')
            if (eq <= 0) continue
            val key = entry.substring(0, eq)
            val enc = entry.substring(eq + 1)
            if (enc.length < 2) continue
            val v = enc.substring(2)
            when (enc[0]) {
                'S' -> b.putString(key, v)
                'I' -> b.putInt(key, v.toIntOrNull() ?: 0)
                'Z' -> b.putBoolean(key, v == "1")
                'F' -> b.putFloat(key, v.toFloatOrNull() ?: 0f)
                'R' -> b.putInt(key, v.toIntOrNull() ?: 0)
            }
        }
        return b
    }
    fun resolveContentProvider(authority: String, flags: Int): ProviderInfo? {
        try {
            for (p in nativeGetProviders()) {
                val parts = p.split("|")
                if (parts.size < 2) continue
                val auths = parts[1].split(";")
                if (auths.contains(authority)) {
                    val full = parts[0]
                    val slash = full.indexOf("/")
                    val pkg = if (slash >= 0) full.substring(0, slash) else getPackageName()
                    val cls = if (slash >= 0) full.substring(slash + 1) else full
                    return getProviderInfo(android.content.ComponentName(pkg, cls), flags)
                }
            }
        } catch (e: Throwable) { }
        return null
    }
    /** Resolve a provider meta-data resource id (e.g. FILE_PROVIDER_PATHS) to an XML parser. */
    fun openMetaDataResource(info: ProviderInfo, key: String): android.content.res.XmlResourceParser? {
        val c = context ?: return null
        val md = info.metaData ?: return null
        val resId = md.getInt(key, 0)
        if (resId == 0) return null
        return try { c.resources.getXml(resId) } catch (e: Throwable) { null }
    }
    fun getProviderInfo(component: android.content.ComponentName, flags: Int): ProviderInfo {
        val pkg = component.getPackageName()
        val cls = component.getClassName()
        val out = ProviderInfo()
        out.name = cls
        out.packageName = pkg
        out.applicationInfo = getApplicationInfo(pkg, 0)
        try {
            for (p in nativeGetProviders()) {
                val parts = p.split("|")
                if (parts.size < 3) continue
                if (parts[0] == pkg + "/" + cls || parts[0] == cls) {
                    out.authority = parts[1]
                    out.metaData = parseMetaEntries(parts[2])
                    if (parts.size >= 4) {
                        out.grantUriPermissions = parts[3].contains("g")
                        out.exported = parts[3].contains("e")
                    }
                    return out
                }
            }
        } catch (e: Throwable) { }
        return out
    }
    private fun activityThemeFor(cls: String): Int {
        try {
            for (e in nativeGetActivityThemes()) {
                val i = e.lastIndexOf('|')
                if (i > 0 && e.substring(0, i) == cls) return e.substring(i + 1).toIntOrNull() ?: 0
            }
        } catch (e: Throwable) { }
        return 0
    }
    fun getActivityInfo(component: String, flags: Int): ActivityInfo? {
        if (component.contains('/')) {
            val pkg = component.substringBefore('/')
            val cls = component.substringAfter('/')
            val r = recordFor(pkg)
            if (r != null && r.activities.contains(cls)) {
                val ai = fillMeta(ActivityInfo(cls, pkg), cls)
                ai.theme = activityThemeFor(cls)
                return ai
            }
            return null
        }
        val r = recordFor(getPackageName())
        val ai = if (r != null && r.activities.contains(component)) fillMeta(ActivityInfo(component, getPackageName()), component) else fillMeta(ActivityInfo(component, getPackageName()), component)
        ai.theme = activityThemeFor(component)
        return ai
    }
    fun getLaunchIntentForPackage(packageName: String): Intent? {
        val r = recordFor(packageName) ?: return null
        val name = if (r.activities.size > 0) r.activities[0] else packageName + ".MainActivity"
        val i = Intent(Intent.ACTION_MAIN).setClassName(packageName, name)
        i.addCategory(Intent.CATEGORY_LAUNCHER)
        return i
    }
    fun getLaunchIntentSenderForPackage(packageName: String): Any? = null
    fun getInstalledPackages(flags: Int): MutableList<PackageInfo> {
        val out = ArrayList<PackageInfo>()
        for (r in registry()) {
            val pi = PackageInfo(r.pkg)
            pi.versionName = r.version
            pi.requestedPermissions = r.perms.toTypedArray() as Array<String>?
            pi.applicationInfo = getApplicationInfo(r.pkg, 0)
            out.add(pi)
        }
        return out
    }
    fun getInstalledApplications(flags: Int): MutableList<ApplicationInfo> {
        val out = ArrayList<ApplicationInfo>()
        for (r in registry()) out.add(getApplicationInfo(r.pkg, 0)!!)
        return out
    }
    fun getPackageInfo(packageName: String, flags: Int): PackageInfo? {
        val r = recordFor(packageName)
        // Apps query sibling packages (e.g. free vs. paid builds) to compare
        // install times; if not in our small registry, return a well-formed
        // PackageInfo instead of null (avoids NPE on firstInstallTime).
        val pi = PackageInfo(r?.pkg ?: packageName)
        if (r != null) {
            pi.versionName = r.version
            pi.requestedPermissions = r.perms.toTypedArray() as Array<String>?
        }
        pi.applicationInfo = getApplicationInfo(packageName, 0)
        return pi
    }
    fun getPackageInfo(packageName: String, flags: Int, userId: Int): PackageInfo? = getPackageInfo(packageName, flags)
    fun resolveActivity(intent: Intent, flags: Int): ResolveInfo? {
        val c = intent.getComponent()?.flattenToString()
        if (c != null) {
            val pkg = intent.getPackage()
            if (pkg != null) {
                val cls = if (c.startsWith(pkg + ".") || c.contains('.')) c else pkg + "." + c
                val r = recordFor(pkg)
                if (r != null && r.activities.contains(cls)) return ResolveInfo(ActivityInfo(cls, pkg), null)
                return null
            }
            val ai = getActivityInfo(c, flags) ?: return null
            return ResolveInfo(ai, null)
        }
        // Implicit: MAIN/LAUNCHER resolves to the first installed app's launcher.
        if (intent.getAction() == Intent.ACTION_MAIN) {
            val list = queryIntentActivities(intent, flags)
            if (list.size > 0) return list[0]
        }
        return null
    }
    fun queryIntentActivities(intent: Intent, flags: Int): MutableList<ResolveInfo> {
        val out = ArrayList<ResolveInfo>()
        val c = intent.getComponent()?.flattenToString()
        if (c != null) {
            val ri = resolveActivity(intent, flags)
            if (ri != null) out.add(ri)
            return out
        }
        val action = intent.getAction()
        for (r in registry()) {
            for (a in r.activities) {
                if (action == null || action == Intent.ACTION_MAIN) out.add(ResolveInfo(ActivityInfo(a, r.pkg), null))
            }
        }
        return out
    }
    fun queryIntentActivities(intent: Intent, flags: Int, userId: Int): MutableList<ResolveInfo> = queryIntentActivities(intent, flags)
    // API 33+ ResolveInfoFlags / PackageInfoFlags overloads (used by androidx + Anki).
    class ResolveInfoFlags internal constructor(private val raw: Long) {
        companion object {
            @JvmStatic fun of(value: Long): ResolveInfoFlags = ResolveInfoFlags(value)
        }
        fun toIntFlags(): Int = raw.toInt()
    }
    class PackageInfoFlags internal constructor(private val raw: Long) {
        companion object {
            @JvmStatic fun of(value: Long): PackageInfoFlags = PackageInfoFlags(value)
        }
        fun toIntFlags(): Int = raw.toInt()
    }
    class ComponentInfoFlags internal constructor(private val raw: Long) {
        companion object {
            @JvmStatic fun of(value: Long): ComponentInfoFlags = ComponentInfoFlags(value)
        }
        fun toIntFlags(): Int = raw.toInt()
    }
    fun getActivityInfo(component: android.content.ComponentName, flags: ComponentInfoFlags): ActivityInfo? = getActivityInfo(component, flags.toIntFlags())
    fun getReceiverInfo(component: android.content.ComponentName, flags: ComponentInfoFlags): ActivityInfo? = getReceiverInfo(component, flags.toIntFlags())
    fun getServiceInfo(component: android.content.ComponentName, flags: ComponentInfoFlags): ServiceInfo = getServiceInfo(component, flags.toIntFlags())
    fun getProviderInfo(component: android.content.ComponentName, flags: ComponentInfoFlags): ProviderInfo = getProviderInfo(component, flags.toIntFlags())
    fun getResourcesForApplication(app: ApplicationInfo): android.content.res.Resources = context?.resources ?: android.content.res.Resources()
    fun getResourcesForApplication(packageName: String): android.content.res.Resources = context?.resources ?: android.content.res.Resources()
    fun isInstantApp(): Boolean = false
    fun isInstantApp(packageName: String?): Boolean = false
    fun queryBroadcastReceivers(intent: Intent, flags: Int): MutableList<ResolveInfo> = ArrayList()
    fun queryBroadcastReceivers(intent: Intent, flags: ResolveInfoFlags): MutableList<ResolveInfo> = ArrayList()
    fun getPackageInfo(packageName: String, flags: PackageInfoFlags): PackageInfo? = getPackageInfo(packageName, flags.toIntFlags())
    fun getPackageInfo(packageName: String, flags: PackageInfoFlags, userId: Int): PackageInfo? = getPackageInfo(packageName, flags.toIntFlags())
    fun queryIntentContentProviders(intent: Intent, flags: Int): MutableList<ResolveInfo> = ArrayList()
    fun queryIntentContentProviders(intent: Intent, flags: PackageInfoFlags): MutableList<ResolveInfo> = ArrayList()
    fun queryIntentServices(intent: Intent, flags: PackageInfoFlags): MutableList<ResolveInfo> = queryIntentServices(intent, flags.toIntFlags())
    fun resolveActivity(intent: Intent, flags: ResolveInfoFlags): ResolveInfo? = resolveActivity(intent, flags.toIntFlags())
    fun queryIntentActivities(intent: Intent, flags: ResolveInfoFlags): MutableList<ResolveInfo> = queryIntentActivities(intent, flags.toIntFlags())
    fun queryIntentServices(intent: Intent, flags: Int): MutableList<ResolveInfo> {
        val out = ArrayList<ResolveInfo>()
        val acts = nativeGetActivities()
        for (a in acts) out.add(ResolveInfo(null, ServiceInfo(a, null)))
        return out
    }
    fun getPackagesForUid(uid: Int): Array<String> = arrayOf(getPackageName())
    fun getNameForUid(uid: Int): String? = getPackageName()
    external fun nativeCheckPermission(pkg: String, perm: String): Int
    fun checkPermission(perm: String, packageName: String): Int = nativeCheckPermission(packageName, perm)
    fun checkPermission(perm: String, packageName: String, userId: Int): Int = checkPermission(perm, packageName)
    fun checkSignatures(pkg1: String, pkg2: String): Int = 0
    fun hasSystemFeature(feature: String): Boolean {
        // Phone/tablet profile: only touchscreen capability is reported (VLC
        // and other players use it to pick the phone UI instead of TV/leanback).
        // Other hardware features stay false: enabling camera/PiP changed
        // Nextcloud's startup path and stalled AuthenticatorActivity onCreate.
        return feature == "android.hardware.touchscreen" ||
            feature == "android.hardware.touchscreen.multitouch" ||
            feature == "android.hardware.touchscreen.multitouch.distinct" ||
            feature == "android.hardware.touchscreen.multitouch.jazzhand" ||
            feature == "android.hardware.faketouch" ||
            feature == "android.hardware.faketouch.multitouch.distinct"
    }
    fun hasSystemFeature(feature: String, version: Int): Boolean = hasSystemFeature(feature)
    fun getSystemFeatureLevel(feature: String): Int = 0
    fun isPermissionRevokedByPolicy(perm: String, packageName: String): Boolean = false
    fun getPermissionInfo(perm: String, flags: Int): PermissionInfo? = null
    fun getApplicationEnabledSetting(packageName: String): Int = COMPONENT_ENABLED_STATE_DEFAULT
    fun setApplicationEnabledSetting(packageName: String, newState: Int, flags: Int) { }
    private val componentStates: HashMap<String, Int> = HashMap()
    fun getComponentEnabledSetting(component: android.content.ComponentName?): Int = componentStates.get(component?.flattenToString() ?: "") ?: COMPONENT_ENABLED_STATE_DEFAULT
    fun setComponentEnabledSetting(component: android.content.ComponentName?, newState: Int, flags: Int) { componentStates.put(component?.flattenToString() ?: "", newState) }
    fun canRequestPackageInstalls(): Boolean = true
    fun getSystemAvailableFeatures(): Array<Any?> = emptyArray()
    fun getReceiverInfo(component: android.content.ComponentName?, flags: Int): android.content.pm.ActivityInfo? {
        val c = component ?: return null
        val out = ActivityInfo(c.getClassName(), c.getPackageName())
        out.applicationInfo = getApplicationInfo(c.getPackageName(), 0)
        return out
    }
    fun getServiceInfo(component: android.content.ComponentName?, flags: Int): android.content.pm.ServiceInfo {
        val c = component
        val out = android.content.pm.ServiceInfo("", "")
        if (c != null) {
            out.name = c.getClassName()
            out.packageName = c.getPackageName()
            out.applicationInfo = getApplicationInfo(c.getPackageName(), 0)
            out.metaData = android.os.Bundle()
        }
        return out
    }
    fun getInstallSourceInfo(packageName: String): android.content.pm.InstallSourceInfo = android.content.pm.InstallSourceInfo(packageName)
    fun getPackageInstaller(): android.content.pm.PackageInstaller = android.content.pm.PackageInstaller()
    fun getSystemAvailableFeatures2(): Array<Any?> = emptyArray()
    fun getApplicationIcon(packageName: String): android.graphics.drawable.Drawable? = null
}

open class ApplicationInfo(packageName: String?, private val label: CharSequence?) {
    var packageName: String? = packageName
    var name: String? = packageName
    var versionName: String? = "1.0"
    var versionCode: Int = 1
    var lastUpdateTime: Long = 0L
    var signatures: Array<android.content.pm.Signature>? = null
    var reqFeatures: Array<Any?>? = null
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

open class PackageItemInfo {
    var name: String? = null
    var packageName: String? = null
    var labelRes: Int = 0
    var icon: Int = 0
    var nonLocalizedLabel: CharSequence? = null
    var metaData: android.os.Bundle? = null
    fun loadLabel(pm: PackageManager): CharSequence = name ?: ""
}

open class ComponentInfo : PackageItemInfo() {
    var applicationInfo: ApplicationInfo? = null
    var exported: Boolean = false
    var enabled: Boolean = true
    var processName: String? = null
    var descriptionRes: Int = 0
    var directBootAware: Boolean = false
}

open class ActivityInfo(className: String?, packageName: String?) : ComponentInfo() {
    init { name = className; this.packageName = packageName; exported = true; enabled = true }
    var theme: Int = 0
    var parentActivityName: String? = null
    var permission: String? = null
    var taskAffinity: String? = null
    var configChanges: Int = 0
    var launchMode: Int = 0
    // Real Android returns a Bundle for GET_META_DATA (possibly empty); apps
    // commonly call getActivityInfo(...).metaData.getInt/getString directly.
    init { metaData = android.os.Bundle() }
}

open class ServiceInfo(className: String?, packageName: String?) : ComponentInfo() {
    init { name = className; this.packageName = packageName }
    var foregroundServiceType: Int = 0
}

open class ResolveInfo(val activityInfo: ActivityInfo?, val serviceInfo: ServiceInfo?) {
    var priority: Int = 0
    var preferredOrder: Int = 0
    var match: Int = 0
    fun loadLabel(pm: PackageManager): CharSequence = activityInfo?.loadLabel(pm) ?: (serviceInfo?.name ?: "")
}

class PackageInfo(packageName: String?) {
    @JvmField var signingInfo: SigningInfo = SigningInfo()
    var packageName: String? = packageName
    var versionName: String? = "1.0"
    var versionCode: Long = 1
    fun getLongVersionCode(): Long = versionCode
    var applicationInfo: ApplicationInfo? = null
    var activities: Array<ActivityInfo>? = null
    var permissions: Array<Any?>? = null
    var requestedPermissions: Array<String>? = null
    var signatures: Array<Signature>? = arrayOf(Signature(byteArrayOf(1, 2, 3, 4)))
    fun getSigningInfo(): SigningInfo = SigningInfo()
    @JvmField var firstInstallTime: Long = 0L
    @JvmField var lastUpdateTime: Long = 0L
    @JvmField var installTime: Long = 0L
    @JvmField var sharedUserId: String? = null
    @JvmField var packageNameField: String? = packageName
}


open class InstallSourceInfo(private val packageNameValue: String?) {
    constructor() : this(null)
    open fun getInitiatingPackageName(): String? = packageNameValue
    open fun getInstallingPackageName(): String? = packageNameValue
    open fun getUpdateOwnerPackageName(): String? = packageNameValue
}

open class PackageInstaller {
    constructor()
    open fun getMySessions(): MutableList<Any?> = ArrayList()
    open fun getAllSessions(): MutableList<Any?> = ArrayList()
    open fun createSession(params: Any?): Int = 0
    open fun openSession(id: Int): Any? = null
    open fun abandonSession(id: Int) { }
    open fun uninstall(packageName: String?, statusReceiver: Any?) { }
    open fun registerSessionCallback(callback: SessionCallback?) { }
    open fun registerSessionCallback(callback: SessionCallback?, handler: android.os.Handler?) { }
    open fun unregisterSessionCallback(callback: SessionCallback?) { }
    open class SessionParams {
        @JvmField var installFlags: Int = 0
        @JvmField var installLocation: Int = 0
        @JvmField var sizeBytes: Long = -1L
        constructor()
        constructor(mode: Int)
        fun setInstallLocation(installLocation: Int) { this.installLocation = installLocation }
        fun setInstallReason(installReason: Int) { }
        fun setInstallScenario(installScenario: Int) { }
        fun setSize(sizeBytes: Long) { this.sizeBytes = sizeBytes }
        fun setAppIcon(icon: android.graphics.Bitmap?) { }
        fun setAppLabel(appLabel: CharSequence?) { }
        fun setAppPackageName(appPackageName: String?) { }
        fun setInstallerPackageName(installerPackageName: String?) { }
        fun setOriginatingUid(originatingUid: Int) { }
        fun setOriginatingUri(originatingUri: android.net.Uri?) { }
        fun setReferrerUri(referrerUri: android.net.Uri?) { }
        fun setPermissionState(permissionName: String?, state: Int): SessionParams = this
        fun setRequireUserAction(requireUserAction: Int) { }
        fun setMultiPackage() { }
        fun setDontKillApp(dontKillApp: Boolean) { }
        fun setAutoRevokePermissionsMode(mode: Boolean) { }
        fun setApplicationEnabledSettingPersistent() { }
        fun setRequestUpdateOwnership(requestUpdateOwnership: Boolean) { }
        fun setPackageSource(packageSource: Int) { }
        fun setUnarchiveId(unarchiveId: Int) { }
        fun setWhitelistedRestrictedPermissions(permissions: MutableSet<String>?) { }
        fun describeContents(): Int = 0
        fun writeToParcel(dest: android.os.Parcel?, flags: Int) { }
        companion object {
            const val MODE_FULL_INSTALL = 1
            const val MODE_INHERIT_EXISTING = 2
            const val PERMISSION_STATE_DEFAULT = 0
            const val PERMISSION_STATE_GRANTED = 1
            const val PERMISSION_STATE_DENIED = 2
            const val USER_ACTION_UNSPECIFIED = 0
            const val USER_ACTION_REQUIRED = 1
            const val USER_ACTION_NOT_REQUIRED = 2
            @JvmField val RESTRICTED_PERMISSIONS_ALL: Set<String> = emptySet()
            @JvmField val CREATOR: android.os.Parcelable.Creator<SessionParams>? = null
        }
    }
    open class SessionCallback {
        constructor()
        open fun onCreated(sessionId: Int) { }
        open fun onBadgingChanged(sessionId: Int) { }
        open fun onActiveChanged(sessionId: Int, active: Boolean) { }
        open fun onProgressChanged(sessionId: Int, progress: Float) { }
        open fun onFinished(sessionId: Int, success: Boolean) { }
    }
}

open class ConfigurationInfo {
    var reqGlEsVersion: Int = 0x00030003
    var reqTouchScreen: Int = 0
    var reqKeyboardType: Int = 0
    var reqNavigation: Int = 0
    var reqInputFeatures: Int = 0
    fun getGlEsVersion(): String = "3.0"
}
