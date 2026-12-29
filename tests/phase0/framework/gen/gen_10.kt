package android.content.pm

import andru.stub.Stub

open class LauncherApps {
    private val callbacks: ArrayList<Callback?> = ArrayList()
    private val pinned: HashMap<String, MutableList<String?>> = HashMap()
    private var lastStarted: android.content.ComponentName? = null
    private var lastStartedBounds: android.graphics.Rect? = null
    private var lastStartedOpts: android.os.Bundle? = null
    constructor()
    open fun getActivityList(packageName: String?, user: android.os.UserHandle?): MutableList<LauncherActivityInfo> = ArrayList()
    open fun getProfiles(): MutableList<android.os.UserHandle> = ArrayList(listOf(android.os.UserHandle()))
    open fun hasShortcutHostPermission(): Boolean = true
    open fun registerCallback(callback: Callback?) { if (callback != null && !callbacks.contains(callback)) callbacks.add(callback) }
    open fun registerCallback(callback: Callback?, handler: android.os.Handler?) { registerCallback(callback) }
    open fun unregisterCallback(callback: Callback?) { callbacks.remove(callback) }
    fun getCallbackCount(): Int = callbacks.size
    open fun startMainActivity(component: android.content.ComponentName?, user: android.os.UserHandle?, sourceBounds: android.graphics.Rect?, opts: android.os.Bundle?) {
        lastStarted = component; lastStartedBounds = sourceBounds?.let { android.graphics.Rect(it) }; lastStartedOpts = opts
    }
    fun getLastStartedComponent(): android.content.ComponentName? = lastStarted
    fun getLastStartedBounds(): android.graphics.Rect? = lastStartedBounds
    fun getLastStartedOptions(): android.os.Bundle? = lastStartedOpts
    open fun isPackageEnabled(packageName: String?, user: android.os.UserHandle?): Boolean = true
    open fun isActivityEnabled(component: android.content.ComponentName?, user: android.os.UserHandle?): Boolean = true
    open fun getApplicationInfo(packageName: String?, flags: Int, user: android.os.UserHandle?): android.content.pm.ApplicationInfo? {
        if (packageName == null) return null
        return ApplicationInfo(packageName, null)
    }
    open fun getShortcuts(params: Any?): MutableList<Any?> = ArrayList()
    open fun pinShortcuts(packageName: String?, shortcutIds: MutableList<String>?, user: android.os.UserHandle?) {
        if (packageName != null && shortcutIds != null) pinned[packageName] = ArrayList(shortcutIds)
    }
    fun getPinnedShortcutIds(packageName: String): MutableList<String?>? = pinned[packageName]
    fun notifyPackageAdded(packageName: String?, user: android.os.UserHandle?) { for (cb in callbacks) { try { cb?.onPackageAdded(packageName, user) } catch (e: Throwable) { } } }
    fun notifyPackageChanged(packageName: String?, user: android.os.UserHandle?) { for (cb in callbacks) { try { cb?.onPackageChanged(packageName, user) } catch (e: Throwable) { } } }
    fun notifyPackageRemoved(packageName: String?, user: android.os.UserHandle?) { for (cb in callbacks) { try { cb?.onPackageRemoved(packageName, user) } catch (e: Throwable) { } } }
    fun notifyPackagesAvailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { for (cb in callbacks) { try { cb?.onPackagesAvailable(packageNames, user, replacing) } catch (e: Throwable) { } } }
    fun notifyPackagesUnavailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { for (cb in callbacks) { try { cb?.onPackagesUnavailable(packageNames, user, replacing) } catch (e: Throwable) { } } }
    fun notifyShortcutsChanged(packageName: String?, shortcuts: MutableList<Any?>?, user: android.os.UserHandle?) { for (cb in callbacks) { try { cb?.onShortcutsChanged(packageName, shortcuts, user) } catch (e: Throwable) { } } }
    open class Callback {
        private var addedCount: Int = 0
        private var changedCount: Int = 0
        private var removedCount: Int = 0
        private var availableCount: Int = 0
        private var unavailableCount: Int = 0
        private var shortcutsChangedCount: Int = 0
        private var lastPackage: String? = null
        constructor()
        open fun onPackageAdded(packageName: String?, user: android.os.UserHandle?) { addedCount++; lastPackage = packageName }
        open fun onPackageRemoved(packageName: String?, user: android.os.UserHandle?) { removedCount++; lastPackage = packageName }
        open fun onPackageChanged(packageName: String?, user: android.os.UserHandle?) { changedCount++; lastPackage = packageName }
        open fun onPackagesAvailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { availableCount++ }
        open fun onPackagesUnavailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { unavailableCount++ }
        open fun onShortcutsChanged(packageName: String?, shortcuts: MutableList<Any?>?, user: android.os.UserHandle?) { shortcutsChangedCount++; lastPackage = packageName }
        fun getAddedCount(): Int = addedCount
        fun getChangedCount(): Int = changedCount
        fun getRemovedCount(): Int = removedCount
        fun getAvailableCount(): Int = availableCount
        fun getUnavailableCount(): Int = unavailableCount
        fun getShortcutsChangedCount(): Int = shortcutsChangedCount
        fun getLastPackage(): String? = lastPackage
    }
}

open class LauncherActivityInfo {
    private var componentValue: android.content.ComponentName? = null
    private var userValue: android.os.UserHandle? = null
    private var applicationInfoValue: android.content.pm.ApplicationInfo? = null
    private var activityInfoValue: android.content.pm.ActivityInfo? = null
    private var labelValue: CharSequence = ""
    private var iconValue: android.graphics.drawable.Drawable? = null
    private var firstInstallTime: Long = 0L
    constructor()
    constructor(context: android.content.Context?, component: android.content.ComponentName?, user: android.os.UserHandle?) { componentValue = component; userValue = user }
    open fun getComponentName(): android.content.ComponentName? = componentValue
    open fun getApplicationInfo(): android.content.pm.ApplicationInfo? = applicationInfoValue ?: componentValue?.getPackageName()?.let { ApplicationInfo(it, labelValue) }
    open fun getActivityInfo(): android.content.pm.ActivityInfo? = activityInfoValue ?: componentValue?.let { ActivityInfo(it.getClassName(), it.getPackageName()) }
    open fun getUser(): android.os.UserHandle? = userValue
    open fun getLabel(): CharSequence = labelValue
    open fun getIcon(density: Int): android.graphics.drawable.Drawable? = iconValue
    open fun getFirstInstallTime(): Long = firstInstallTime
    open fun getName(): String = componentValue?.getClassName() ?: ""
}

open class PermissionInfo {
    @JvmField var protectionLevel: Int = 0
    @JvmField var protectionFlags: Int = 0
    @JvmField var group: String? = null
    @JvmField var packageName: String? = null
    @JvmField var name: String? = null
    @JvmField var labelRes: Int = 0
    @JvmField var descriptionRes: Int = 0
    constructor()
    constructor(protectionLevel: Int) { this.protectionLevel = protectionLevel }
    open fun getProtection(): Int = protectionLevel
    open fun getProtectionFlags(): Int = protectionFlags
    open fun loadLabel(pm: android.content.pm.PackageManager?): CharSequence = name ?: ""
    companion object {
        const val PROTECTION_NORMAL = 0
        const val PROTECTION_DANGEROUS = 1
        const val PROTECTION_SIGNATURE = 2
        const val PROTECTION_FLAG_PRIVILEGED = 0x10
        const val PROTECTION_FLAG_INSTANT = 0x1000
    }
}

open class ProviderInfo : ComponentInfo() {
    var authority: String = ""
    var grantUriPermissions: Boolean = false
    var readPermission: String? = null
    var writePermission: String? = null
    var multiprocess: Boolean = false
    var initOrder: Int = 0
    var isSyncable: Boolean = false
    open fun loadXmlMetaData(pm: android.content.pm.PackageManager, name: String): android.content.res.XmlResourceParser? = pm.openMetaDataResource(this, name)
}

open class ShortcutInfo {
    private var idValue: String = ""
    private var packageValue: String = ""
    private var activityValue: android.content.ComponentName? = null
    private var shortLabelValue: CharSequence? = null
    private var longLabelValue: CharSequence? = null
    private var disabledMessageValue: CharSequence? = null
    private var categoriesValue: MutableSet<String> = HashSet()
    private var intentsValue: Array<android.content.Intent> = emptyArray()
    private var rankValue: Int = 0
    private var disabledReasonValue: Int = 0
    private var enabledValue: Boolean = true
    private var immutableValue: Boolean = false
    private var dynamicValue: Boolean = false
    private var pinnedValue: Boolean = false
    private var cachedValue: Boolean = false
    private var declaredInManifestValue: Boolean = false
    private var keyFieldsOnlyValue: Boolean = false
    private var lastChangedTimestampValue: Long = 0L
    private var extrasValue: android.os.PersistableBundle = android.os.PersistableBundle()
    private var locusIdValue: android.content.LocusId? = null
    private var userHandleValue: android.os.UserHandle = android.os.UserHandle()
    constructor()
    internal constructor(id: String, pkg: String) { idValue = id; packageValue = pkg }
    open fun getActivity(): android.content.ComponentName? = activityValue
    open fun getCategories(): MutableSet<String> = categoriesValue
    open fun getDisabledMessage(): CharSequence? = disabledMessageValue
    open fun getDisabledReason(): Int = disabledReasonValue
    open fun getExtras(): android.os.PersistableBundle = extrasValue
    open fun getId(): String = idValue
    open fun getIntents(): Array<android.content.Intent> = intentsValue
    open fun getLastChangedTimestamp(): Long = lastChangedTimestampValue
    open fun getLocusId(): android.content.LocusId? = locusIdValue
    open fun getLongLabel(): CharSequence? = longLabelValue
    open fun getPackage(): String = packageValue
    open fun getRank(): Int = rankValue
    open fun getShortLabel(): CharSequence? = shortLabelValue
    open fun getUserHandle(): android.os.UserHandle = userHandleValue
    open fun hasKeyFieldsOnly(): Boolean = keyFieldsOnlyValue
    open fun isCached(): Boolean = cachedValue
    open fun isDeclaredInManifest(): Boolean = declaredInManifestValue
    open fun isDynamic(): Boolean = dynamicValue
    open fun isEnabled(): Boolean = enabledValue
    open fun isImmutable(): Boolean = immutableValue
    open fun isPinned(): Boolean = pinnedValue
    internal fun setEnabled(b: Boolean) { enabledValue = b }
    internal fun setDisabledReason(r: Int) { disabledReasonValue = r }
    internal fun setDynamic(b: Boolean) { dynamicValue = b }
    internal fun setPinned(b: Boolean) { pinnedValue = b }
    internal fun setCached(b: Boolean) { cachedValue = b }
    internal fun setDeclaredInManifest(b: Boolean) { declaredInManifestValue = b }
    internal fun setKeyFieldsOnly(b: Boolean) { keyFieldsOnlyValue = b }
    internal fun setLastChangedTimestamp(t: Long) { lastChangedTimestampValue = t }
    internal fun setRank(r: Int) { rankValue = r }
    internal fun setImmutable(b: Boolean) { immutableValue = b }

    open class Builder {
        private val info: ShortcutInfo
        constructor(context: android.content.Context?, shortcutId: String) {
            info = ShortcutInfo(shortcutId, context?.packageName ?: "")
        }
        open fun build(): android.content.pm.ShortcutInfo = info
        open fun setActivity(activity: android.content.ComponentName?): android.content.pm.ShortcutInfo.Builder { info.activityValue = activity; return this }
        open fun setCategories(categories: MutableSet<String>?): android.content.pm.ShortcutInfo.Builder { if (categories != null) info.categoriesValue = categories; return this }
        open fun setDisabledMessage(m: CharSequence?): android.content.pm.ShortcutInfo.Builder { info.disabledMessageValue = m; return this }
        private var excludedSurfaces: Int = 0
        open fun setExcludedFromSurfaces(surfaces: Int): android.content.pm.ShortcutInfo.Builder { excludedSurfaces = surfaces; return this }
        open fun setExtras(extras: android.os.PersistableBundle?): android.content.pm.ShortcutInfo.Builder { if (extras != null) info.extrasValue = extras; return this }
        private var iconValue: android.graphics.drawable.Icon? = null
        open fun setIcon(icon: android.graphics.drawable.Icon?): android.content.pm.ShortcutInfo.Builder { iconValue = icon; return this }
        open fun setIntents(intents: Array<android.content.Intent>?): android.content.pm.ShortcutInfo.Builder { if (intents != null) info.intentsValue = intents; return this }
        open fun setIntent(intent: android.content.Intent?): android.content.pm.ShortcutInfo.Builder { if (intent != null) info.intentsValue = arrayOf(intent); return this }
        open fun setLocusId(locusId: android.content.LocusId?): android.content.pm.ShortcutInfo.Builder { info.locusIdValue = locusId; return this }
        open fun setLongLabel(l: CharSequence?): android.content.pm.ShortcutInfo.Builder { info.longLabelValue = l; return this }
        private var longLived: Boolean = false
        open fun setLongLived(z: Boolean): android.content.pm.ShortcutInfo.Builder { longLived = z; return this }
        private var personsValue: Array<Any?>? = null
        open fun setPersons(persons: Array<Any?>?): android.content.pm.ShortcutInfo.Builder { personsValue = persons; return this }
        open fun setRank(rank: Int): android.content.pm.ShortcutInfo.Builder { info.rankValue = rank; return this }
        open fun setShortLabel(l: CharSequence?): android.content.pm.ShortcutInfo.Builder { info.shortLabelValue = l; return this }
    }
}

open class ShortcutManager {
    private var dynamicShortcuts: ArrayList<ShortcutInfo> = ArrayList()
    private val manifestShortcuts: ArrayList<ShortcutInfo> = ArrayList()
    private val pinnedShortcuts: ArrayList<ShortcutInfo> = ArrayList()
    private val disabledIds: HashSet<String> = HashSet()
    private val reportedUses: ArrayList<String> = ArrayList()
    private val longLivedIds: HashSet<String> = HashSet()
    private var iconMaxWidthValue: Int = 96
    private var iconMaxHeightValue: Int = 96
    private var maxShortcutCountValue: Int = 5
    private var rateLimitingActive: Boolean = false
    private var requestPinSupported: Boolean = true
    constructor()
    open fun addDynamicShortcuts(shortcuts: MutableList<ShortcutInfo?>?): Boolean {
        if (shortcuts == null) return false
        for (s in shortcuts) if (s != null) {
            s.setDynamic(true)
            dynamicShortcuts.removeAll { it.getId() == s.getId() }
            dynamicShortcuts.add(s)
        }
        return true
    }
    open fun setDynamicShortcuts(shortcuts: MutableList<ShortcutInfo?>?): Boolean {
        if (shortcuts == null) return false
        dynamicShortcuts = ArrayList()
        for (s in shortcuts) if (s != null) { s.setDynamic(true); dynamicShortcuts.add(s) }
        return true
    }
    open fun updateShortcuts(shortcuts: MutableList<ShortcutInfo?>?): Boolean {
        if (shortcuts == null) return false
        for (s in shortcuts) if (s != null) {
            for (i in dynamicShortcuts.indices) if (dynamicShortcuts[i].getId() == s.getId()) { dynamicShortcuts[i] = s; s.setDynamic(true) }
        }
        return true
    }
    open fun pushDynamicShortcut(shortcut: ShortcutInfo?) {
        if (shortcut == null) return
        shortcut.setDynamic(true)
        dynamicShortcuts.removeAll { it.getId() == shortcut.getId() }
        dynamicShortcuts.add(shortcut)
    }
    open fun removeDynamicShortcuts(shortcutIds: MutableList<String?>?) {
        if (shortcutIds == null) return
        dynamicShortcuts.removeAll { shortcutIds.contains(it.getId()) }
    }
    open fun removeAllDynamicShortcuts() { dynamicShortcuts.clear() }
    open fun removeLongLivedShortcuts(shortcutIds: MutableList<String?>?) {
        if (shortcutIds == null) return
        for (id in shortcutIds) if (id != null) longLivedIds.remove(id)
    }
    open fun disableShortcuts(shortcutIds: MutableList<String?>?, disabledMessage: CharSequence?) {
        if (shortcutIds == null) return
        for (id in shortcutIds) if (id != null) {
            disabledIds.add(id)
            for (s in dynamicShortcuts) if (s.getId() == id) { s.setEnabled(false); s.setDisabledReason(1) }
        }
    }
    open fun enableShortcuts(shortcutIds: MutableList<String?>?) {
        if (shortcutIds == null) return
        for (id in shortcutIds) if (id != null) {
            disabledIds.remove(id)
            for (s in dynamicShortcuts) if (s.getId() == id) { s.setEnabled(true); s.setDisabledReason(0) }
        }
    }
    open fun getDynamicShortcuts(): MutableList<ShortcutInfo> = ArrayList(dynamicShortcuts)
    open fun getManifestShortcuts(): MutableList<ShortcutInfo> = ArrayList(manifestShortcuts)
    open fun getPinnedShortcuts(): MutableList<ShortcutInfo> = ArrayList(pinnedShortcuts)
    open fun getShortcuts(flags: Int): MutableList<ShortcutInfo> = ArrayList(dynamicShortcuts)
    open fun getIconMaxWidth(): Int = iconMaxWidthValue
    open fun getIconMaxHeight(): Int = iconMaxHeightValue
    open fun getMaxShortcutCountPerActivity(): Int = maxShortcutCountValue
    open fun isRateLimitingActive(): Boolean = rateLimitingActive
    open fun isRequestPinShortcutSupported(): Boolean = requestPinSupported
    open fun reportShortcutUsed(shortcutId: String?) { if (shortcutId != null) reportedUses.add(shortcutId) }
    open fun requestPinShortcut(shortcut: ShortcutInfo?, resultCallback: android.content.IntentSender?): Boolean {
        if (shortcut == null) return false
        shortcut.setPinned(true)
        pinnedShortcuts.add(shortcut)
        return true
    }
    open fun createShortcutResultIntent(shortcut: ShortcutInfo?): android.content.Intent = android.content.Intent().putExtra("android.intent.extra.shortcut.ID", shortcut?.getId())
    fun getReportedUses(): ArrayList<String> = reportedUses
    fun getDisabledShortcutIds(): HashSet<String> = disabledIds
}

open class Signature(b: ByteArray?) {
    private val data: ByteArray = b ?: ByteArray(0)
    open fun toByteArray(): ByteArray = data
    override fun hashCode(): Int = data.contentHashCode()
    override fun equals(other: Any?): Boolean = other is Signature && data.contentEquals(other.data)
    open fun toCharsString(): String = data.joinToString("") { (it.toInt() and 0xff).toString(16).padStart(2, '0') }
}

open class SigningInfo {
    private var multipleSigners: Boolean = false
    private var signers: Array<Any?> = arrayOf(Signature(byteArrayOf(1, 2, 3, 4)) as Any?)
    constructor()
    open fun getApkContentsSigners(): Array<Any?> = signers
    open fun getSigningCertificateHistory(): Array<Any?> = signers
    open fun hasMultipleSigners(): Boolean = multipleSigners
    fun setMultipleSigners(b: Boolean) { multipleSigners = b }
    fun setSigners(s: Array<Any?>) { signers = s }
}

open class LauncherUserInfo {
    private var userTypeValue: String = ""
    private var userSerialValue: Int = 0
    constructor()
    constructor(type: String, serial: Int) { userTypeValue = type; userSerialValue = serial }
    open fun getUserType(): String = userTypeValue
    open fun getUserSerialNumber(): Int = userSerialValue
}
