package android.content.pm

import andru.stub.Stub

open class LauncherApps {
    constructor()
    open fun getActivityList(packageName: String?, user: android.os.UserHandle?): MutableList<LauncherActivityInfo> = ArrayList()
    open fun getProfiles(): MutableList<android.os.UserHandle> = ArrayList(listOf(android.os.UserHandle()))
    open fun hasShortcutHostPermission(): Boolean = true
    open fun registerCallback(callback: Callback?) { }
    open fun registerCallback(callback: Callback?, handler: android.os.Handler?) { }
    open fun unregisterCallback(callback: Callback?) { }
    open fun startMainActivity(component: android.content.ComponentName?, user: android.os.UserHandle?, sourceBounds: android.graphics.Rect?, opts: android.os.Bundle?) { }
    open fun isPackageEnabled(packageName: String?, user: android.os.UserHandle?): Boolean = true
    open fun isActivityEnabled(component: android.content.ComponentName?, user: android.os.UserHandle?): Boolean = true
    open fun getApplicationInfo(packageName: String?, flags: Int, user: android.os.UserHandle?): android.content.pm.ApplicationInfo? = null
    open fun getShortcuts(params: Any?): MutableList<Any?> = ArrayList()
    open fun pinShortcuts(packageName: String?, shortcutIds: MutableList<String>?, user: android.os.UserHandle?) { }
    open class Callback {
        constructor()
        open fun onPackageAdded(packageName: String?, user: android.os.UserHandle?) { }
        open fun onPackageRemoved(packageName: String?, user: android.os.UserHandle?) { }
        open fun onPackageChanged(packageName: String?, user: android.os.UserHandle?) { }
        open fun onPackagesAvailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { }
        open fun onPackagesUnavailable(packageNames: Array<String>?, user: android.os.UserHandle?, replacing: Boolean) { }
        open fun onShortcutsChanged(packageName: String?, shortcuts: MutableList<Any?>?, user: android.os.UserHandle?) { }
    }
}

open class LauncherActivityInfo {
    private var componentValue: android.content.ComponentName? = null
    private var userValue: android.os.UserHandle? = null
    constructor()
    constructor(context: android.content.Context?, component: android.content.ComponentName?, user: android.os.UserHandle?) { componentValue = component; userValue = user }
    open fun getComponentName(): android.content.ComponentName? = componentValue
    open fun getApplicationInfo(): android.content.pm.ApplicationInfo? = null
    open fun getActivityInfo(): android.content.pm.ActivityInfo? = null
    open fun getUser(): android.os.UserHandle? = userValue
    open fun getLabel(): CharSequence = ""
    open fun getIcon(density: Int): android.graphics.drawable.Drawable? = null
    open fun getFirstInstallTime(): Long = 0L
    open fun getName(): String = componentValue?.getClassName() ?: ""
}

open class PermissionInfo {
    constructor()
    open fun getProtection(): Int = 0
    open fun getProtectionFlags(): Int = 0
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
    constructor()
    open fun getActivity(): android.content.ComponentName = Stub.make("Landroid/content/ComponentName;", 2) as android.content.ComponentName
    open fun getCategories(): MutableSet<Any?> = Stub.make("Ljava/util/Set;", 2) as MutableSet<Any?>
    open fun getDisabledMessage(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getDisabledReason(): Int = 0
    open fun getExtras(): android.os.PersistableBundle = Stub.make("Landroid/os/PersistableBundle;", 2) as android.os.PersistableBundle
    open fun getId(): String = ""
    open fun getIntents(): Array<Any?> = Stub.make("[Landroid/content/Intent;", 2) as Array<Any?>
    open fun getLastChangedTimestamp(): Long = 0L
    open fun getLocusId(): android.content.LocusId = Stub.make("Landroid/content/LocusId;", 2) as android.content.LocusId
    open fun getLongLabel(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getPackage(): String = ""
    open fun getRank(): Int = 0
    open fun getShortLabel(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getUserHandle(): android.os.UserHandle = Stub.make("Landroid/os/UserHandle;", 2) as android.os.UserHandle
    open fun hasKeyFieldsOnly(): Boolean = false
    open fun isCached(): Boolean = false
    open fun isDeclaredInManifest(): Boolean = false
    open fun isDynamic(): Boolean = false
    open fun isEnabled(): Boolean = false
    open fun isImmutable(): Boolean = false
    open fun isPinned(): Boolean = false

    open class Builder {
        constructor(landroidcontentcontext: android.content.Context, ljavalangstring: String)
        open fun build(): android.content.pm.ShortcutInfo = Stub.make("Landroid/content/pm/ShortcutInfo;", 2) as android.content.pm.ShortcutInfo
        open fun setActivity(landroidcontentcomponentname: android.content.ComponentName): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setCategories(ljavautilset: MutableSet<Any?>): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setDisabledMessage(ljavalangcharsequence: CharSequence): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setExcludedFromSurfaces(i: Int): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setExtras(landroidospersistablebundle: android.os.PersistableBundle): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setIntents(landroidcontentintent: Array<Any?>): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setIntent(intent: android.content.Intent?): android.content.pm.ShortcutInfo.Builder = this
        open fun setLocusId(landroidcontentlocusid: android.content.LocusId): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setLongLabel(ljavalangcharsequence: CharSequence): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setLongLived(z: Boolean): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setPersons(landroidappperson: Array<Any?>): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setRank(i: Int): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
        open fun setShortLabel(ljavalangcharsequence: CharSequence): android.content.pm.ShortcutInfo.Builder = Stub.make("Landroid/content/pm/ShortcutInfo\$Builder;", 2) as android.content.pm.ShortcutInfo.Builder
    }
}

open class ShortcutManager {
    constructor()
    open fun addDynamicShortcuts(ljavautillist: MutableList<Any?>): Boolean = false
    open fun createShortcutResultIntent(landroidcontentpmshortcutinfo: android.content.pm.ShortcutInfo): android.content.Intent = Stub.make("Landroid/content/Intent;", 2) as android.content.Intent
    open fun disableShortcuts(ljavautillist: MutableList<Any?>, ljavalangcharsequence: CharSequence): Unit { }
    open fun enableShortcuts(ljavautillist: MutableList<Any?>): Unit { }
    open fun getDynamicShortcuts(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getManifestShortcuts(): MutableList<Any?> = ArrayList()
    open fun getPinnedShortcuts(): MutableList<Any?> = ArrayList()
    open fun getIconMaxHeight(): Int = 0
    open fun getIconMaxWidth(): Int = 0
    open fun getMaxShortcutCountPerActivity(): Int = 0
    open fun getShortcuts(i: Int): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun isRateLimitingActive(): Boolean = false
    open fun isRequestPinShortcutSupported(): Boolean = false
    open fun pushDynamicShortcut(landroidcontentpmshortcutinfo: android.content.pm.ShortcutInfo): Unit { }
    open fun removeAllDynamicShortcuts(): Unit { }
    open fun removeDynamicShortcuts(ljavautillist: MutableList<Any?>): Unit { }
    open fun removeLongLivedShortcuts(ljavautillist: MutableList<Any?>): Unit { }
    open fun reportShortcutUsed(ljavalangstring: String): Unit { }
    open fun requestPinShortcut(landroidcontentpmshortcutinfo: android.content.pm.ShortcutInfo, landroidcontentintentsender: android.content.IntentSender): Boolean = false
    open fun setDynamicShortcuts(ljavautillist: MutableList<Any?>): Boolean = false
    open fun updateShortcuts(ljavautillist: MutableList<Any?>): Boolean = false
}

open class Signature(b: ByteArray?) {
    private val data: ByteArray = b ?: ByteArray(0)
    open fun toByteArray(): ByteArray = data
    override fun hashCode(): Int = data.contentHashCode()
    override fun equals(other: Any?): Boolean = other is Signature && data.contentEquals(other.data)
    open fun toCharsString(): String = data.joinToString("") { (it.toInt() and 0xff).toString(16).padStart(2, '0') }
}

open class SigningInfo {
    constructor()
    open fun getApkContentsSigners(): Array<Any?> = arrayOf(Signature(byteArrayOf(1, 2, 3, 4)) as Any?)
    open fun getSigningCertificateHistory(): Array<Any?> = getApkContentsSigners()
    open fun hasMultipleSigners(): Boolean = false
}

open class LauncherUserInfo {
    constructor()
    open fun getUserType(): String = ""
    open fun getUserSerialNumber(): Int = 0
}
