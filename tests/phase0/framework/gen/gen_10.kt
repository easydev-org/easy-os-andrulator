package android.content.pm

import andru.stub.Stub

open class ActivityInfo {
    constructor()
    @JvmField var applicationInfo: android.content.pm.ApplicationInfo = Stub.make("Landroid/content/pm/ApplicationInfo;", 1) as android.content.pm.ApplicationInfo
    @JvmField var exported: Boolean = false
    @JvmField var metaData: android.os.Bundle = Stub.make("Landroid/os/Bundle;", 1) as android.os.Bundle
    @JvmField var name: String = ""
    @JvmField var packageName: String = ""
    @JvmField var parentActivityName: String = ""
    @JvmField var permission: String = ""
    open fun loadXmlMetaData(landroidcontentpmpackagemanager: android.content.pm.PackageManager, ljavalangstring: String): android.content.res.XmlResourceParser = Stub.make("Landroid/content/res/XmlResourceParser;", 2) as android.content.res.XmlResourceParser
}

open class ApplicationInfo {
    constructor()
    @JvmField var packageName: String = ""
    @JvmField var targetSdkVersion: Int = 0
    open fun loadIcon(landroidcontentpmpackagemanager: android.content.pm.PackageManager): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
}

open class LauncherApps {
    constructor()
}

open class PackageInfo {
    constructor()
    @JvmField var signatures: Array<Any?> = Stub.make("[Landroid/content/pm/Signature;", 1) as Array<Any?>
    @JvmField var signingInfo: android.content.pm.SigningInfo = Stub.make("Landroid/content/pm/SigningInfo;", 1) as android.content.pm.SigningInfo
    open fun getLongVersionCode(): Long = 0L
}

open class PackageManager {
    constructor()
    open fun checkPermission(ljavalangstring: String, ljavalangstring2: String): Int = 0
    open fun getActivityIcon(landroidcontentcomponentname: android.content.ComponentName): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getActivityInfo(landroidcontentcomponentname: android.content.ComponentName, i: Int): android.content.pm.ActivityInfo = Stub.make("Landroid/content/pm/ActivityInfo;", 2) as android.content.pm.ActivityInfo
    open fun getApplicationIcon(ljavalangstring: String): android.graphics.drawable.Drawable = Stub.make("Landroid/graphics/drawable/Drawable;", 2) as android.graphics.drawable.Drawable
    open fun getApplicationInfo(ljavalangstring: String, i: Int): android.content.pm.ApplicationInfo = Stub.make("Landroid/content/pm/ApplicationInfo;", 2) as android.content.pm.ApplicationInfo
    open fun getApplicationLabel(landroidcontentpmapplicationinfo: android.content.pm.ApplicationInfo): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getPackageInfo(ljavalangstring: String, i: Int): android.content.pm.PackageInfo = Stub.make("Landroid/content/pm/PackageInfo;", 2) as android.content.pm.PackageInfo
    open fun getPackagesForUid(i: Int): Array<Any?> = Stub.make("[Ljava/lang/String;", 2) as Array<Any?>
    open fun getResourcesForApplication(landroidcontentpmapplicationinfo: android.content.pm.ApplicationInfo): android.content.res.Resources = Stub.make("Landroid/content/res/Resources;", 2) as android.content.res.Resources
    open fun hasSigningCertificate(ljavalangstring: String, b: ByteArray, i: Int): Boolean = false
    open fun hasSystemFeature(ljavalangstring: String): Boolean = false
    open fun isAutoRevokeWhitelisted(): Boolean = false
    open fun queryIntentActivities(landroidcontentintent: android.content.Intent, i: Int): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun queryIntentServices(landroidcontentintent: android.content.Intent, i: Int): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun resolveActivity(landroidcontentintent: android.content.Intent, i: Int): android.content.pm.ResolveInfo = Stub.make("Landroid/content/pm/ResolveInfo;", 2) as android.content.pm.ResolveInfo
    open fun resolveContentProvider(ljavalangstring: String, i: Int): android.content.pm.ProviderInfo = Stub.make("Landroid/content/pm/ProviderInfo;", 2) as android.content.pm.ProviderInfo

    open class NameNotFoundException {
        constructor(ljavalangstring: String)
    }
}

open class PermissionInfo {
    constructor()
    open fun getProtection(): Int = 0
    open fun getProtectionFlags(): Int = 0
}

open class ProviderInfo {
    constructor()
    @JvmField var authority: String = ""
    @JvmField var exported: Boolean = false
    @JvmField var grantUriPermissions: Boolean = false
    @JvmField var metaData: android.os.Bundle = Stub.make("Landroid/os/Bundle;", 1) as android.os.Bundle
    @JvmField var packageName: String = ""
    open fun loadXmlMetaData(landroidcontentpmpackagemanager: android.content.pm.PackageManager, ljavalangstring: String): android.content.res.XmlResourceParser = Stub.make("Landroid/content/res/XmlResourceParser;", 2) as android.content.res.XmlResourceParser
}

open class ResolveInfo {
    constructor()
    @JvmField var activityInfo: android.content.pm.ActivityInfo = Stub.make("Landroid/content/pm/ActivityInfo;", 1) as android.content.pm.ActivityInfo
    @JvmField var serviceInfo: android.content.pm.ServiceInfo = Stub.make("Landroid/content/pm/ServiceInfo;", 1) as android.content.pm.ServiceInfo
    open fun loadLabel(landroidcontentpmpackagemanager: android.content.pm.PackageManager): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
}

open class ServiceInfo {
    constructor()
    @JvmField var name: String = ""
    @JvmField var packageName: String = ""
    @JvmField var permission: String = ""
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

open class Signature {
    constructor(b: ByteArray)
    open fun toByteArray(): ByteArray = Stub.make("[B", 2) as ByteArray
}

open class SigningInfo {
    constructor()
    open fun getApkContentsSigners(): Array<Any?> = Stub.make("[Landroid/content/pm/Signature;", 2) as Array<Any?>
    open fun getSigningCertificateHistory(): Array<Any?> = Stub.make("[Landroid/content/pm/Signature;", 2) as Array<Any?>
    open fun hasMultipleSigners(): Boolean = false
}
