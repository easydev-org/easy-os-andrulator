// ABI client: android.content real state through the public SDK surface
// (ClipData/ClipDescription/ClipboardManager, PackageInstaller.SessionParams,
// ShortcutManager/ShortcutInfo.Builder, PackageManager, Intent extras,
// ContentProvider, PermissionInfo, SigningInfo, ContentResolver, ComponentName).
fun main() {
    val ctx = android.app.Application()

    // ClipData / ClipDescription / ClipboardManager
    val clip = android.content.ClipData.newPlainText("label", "hello")
    clip.addItem(android.content.ClipData.Item(android.net.Uri.parse("content://x/y")))
    val desc = clip.getDescription()
    println("clip.count=" + clip.getItemCount() + " text=" + clip.getItemAt(0)?.getText() + " uri=" + clip.getItemAt(1)?.getUri())
    println("desc=" + desc.getLabel() + " n=" + desc.getMimeTypeCount() + " plain=" + desc.hasMimeType("text/plain") + " html=" + desc.hasMimeType("text/html"))
    val cm = ctx.getSystemService(android.content.Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager
    println("clipboard.empty=" + (cm.getPrimaryClip() == null) + " has=" + cm.hasPrimaryClip())
    cm.setPrimaryClip(clip)
    println("clipboard.set=" + (cm.getPrimaryClip() === clip) + " has=" + cm.hasPrimaryClip() + " label=" + cm.getPrimaryClipDescription()?.getLabel())
    cm.clearPrimaryClip()
    println("clipboard.cleared=" + (cm.getPrimaryClip() == null) + " has=" + cm.hasPrimaryClip())

    // PackageInstaller / SessionParams
    val pi = ctx.getPackageManager().getPackageInstaller()
    val sp = android.content.pm.PackageInstaller.SessionParams(android.content.pm.PackageInstaller.SessionParams.MODE_FULL_INSTALL)
    sp.setAppPackageName("com.example.app")
    sp.setAppLabel("Example")
    sp.setInstallerPackageName("com.store")
    sp.setInstallReason(4)
    sp.setInstallScenario(2)
    sp.setOriginatingUid(10123)
    sp.setRequireUserAction(1)
    sp.setDontKillApp(true)
    sp.setAutoRevokePermissionsMode(false)
    sp.setRequestUpdateOwnership(true)
    sp.setPackageSource(3)
    sp.setUnarchiveId(7)
    sp.setMultiPackage()
    sp.setApplicationEnabledSettingPersistent()
    sp.setOriginatingUri(android.net.Uri.parse("https://example.org"))
    sp.setReferrerUri(android.net.Uri.parse("https://ref.example"))
    sp.setWhitelistedRestrictedPermissions(HashSet(listOf("android.permission.CAMERA")))
    sp.setSize(123456L)
    val sp2 = sp.setPermissionState("android.permission.CAMERA", 1)
    println("params=" + (sp2 === sp) + " desc=" + sp.describeContents())
    var createdId = -1
    val scb = object : android.content.pm.PackageInstaller.SessionCallback() {
        override fun onCreated(sessionId: Int) { createdId = sessionId }
        override fun onBadgingChanged(sessionId: Int) { }
        override fun onActiveChanged(sessionId: Int, active: Boolean) { }
        override fun onProgressChanged(sessionId: Int, progress: Float) { }
        override fun onFinished(sessionId: Int, success: Boolean) { }
    }
    pi.registerSessionCallback(scb)
    val sid = pi.createSession(sp)
    println("session=" + (sid > 0) + " created=" + createdId)
    pi.abandonSession(sid)

    // ShortcutManager / ShortcutInfo.Builder
    val sm = ctx.getSystemService(android.content.Context.SHORTCUT_SERVICE) as android.content.pm.ShortcutManager
    val s1 = android.content.pm.ShortcutInfo.Builder(ctx, "id1").setShortLabel("One").setLongLabel("First").setRank(2).build()
    val s2 = android.content.pm.ShortcutInfo.Builder(ctx, "id2").setShortLabel("Two").build()
    println("shortcut=" + s1.getId() + "," + s1.getPackage() + "," + s1.getShortLabel() + "," + s1.getLongLabel() + "," + s1.getRank() + " dyn=" + s1.isDynamic() + " en=" + s1.isEnabled())
    println("sm.add=" + sm.addDynamicShortcuts(listOf(s1, s2)) + " n=" + sm.getDynamicShortcuts().size + " max=" + sm.getMaxShortcutCountPerActivity() + " iconMax=" + sm.getIconMaxWidth() + "x" + sm.getIconMaxHeight() + " rate=" + sm.isRateLimitingActive() + " pin=" + sm.isRequestPinShortcutSupported())
    sm.disableShortcuts(listOf("id1"), "disabled")
    println("sm.disabled=" + sm.getDynamicShortcuts().first { it.getId() == "id1" }.isEnabled() + " reason=" + sm.getDynamicShortcuts().first { it.getId() == "id1" }.getDisabledReason())
    sm.enableShortcuts(listOf("id1"))
    println("sm.enabled=" + sm.getDynamicShortcuts().first { it.getId() == "id1" }.isEnabled())
    sm.removeDynamicShortcuts(listOf("id2"))
    println("sm.afterRemove=" + sm.getDynamicShortcuts().size)
    sm.reportShortcutUsed("id1")
    sm.removeAllDynamicShortcuts()
    println("sm.afterClear=" + sm.getDynamicShortcuts().size)
    println("sm.pin=" + sm.requestPinShortcut(android.content.pm.ShortcutInfo.Builder(ctx, "pin1").setShortLabel("P").build(), null) + " pinned=" + sm.getPinnedShortcuts().size)

    // PackageManager
    val pm = ctx.getPackageManager()
    pm.setApplicationEnabledSetting("com.example", android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DISABLED, android.content.pm.PackageManager.DONT_KILL_APP)
    println("pm.enabled=" + pm.getApplicationEnabledSetting("com.example") + " default=" + pm.getApplicationEnabledSetting("other"))
    println("pm.instant=" + pm.isInstantApp() + "," + pm.isInstantApp("com.example"))
    println("pm.sig=" + pm.checkSignatures("p1", "p2"))
    println("pm.revoked=" + pm.isPermissionRevokedByPolicy("android.permission.CAMERA", "com.example"))
    println("pm.perm=" + (pm.getPermissionInfo("android.permission.CAMERA", 0) == null))

    // Intent extras
    val intent = android.content.Intent("android.intent.action.VIEW")
    intent.putExtra("arr", arrayOf("a", "b"))
    intent.putExtra("carr", arrayOf<CharSequence>("x", "y"))
    intent.putExtra("n", 7)
    println("intent.arr=" + intent.getStringArrayExtra("arr")?.joinToString(",") + " carr=" + intent.getCharSequenceArrayExtra("carr")?.joinToString(",") + " n=" + intent.getIntExtra("n", 0))
    println("intent.missing=" + (intent.getStringArrayExtra("none") == null))

    // ContentProvider
    val provider = object : android.content.ContentProvider() {
        override fun onCreate(): Boolean = true
        override fun query(uri: android.net.Uri, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): android.database.Cursor? = null
        override fun getType(uri: android.net.Uri): String? = null
        override fun insert(uri: android.net.Uri, values: android.content.ContentValues?): android.net.Uri? = null
        override fun delete(uri: android.net.Uri, selection: String?, selectionArgs: Array<String>?): Int = 0
        override fun update(uri: android.net.Uri, values: android.content.ContentValues?, selection: String?, selectionArgs: Array<String>?): Int = 0
    }
    provider.attachInfo(ctx, android.content.pm.ProviderInfo())
    val uri = android.net.Uri.parse("content://a/b")
    println("provider.calling=" + provider.getCallingPackage() + " create=" + provider.onCreate() + " type=" + provider.getType(uri) + " insert=" + provider.insert(uri, null) + " delete=" + provider.delete(uri, null, null) + " update=" + provider.update(uri, null, null, null))
    provider.shutdown()

    // ComponentName
    val cn = android.content.ComponentName("com.example", "com.example.MainActivity")
    println("cn=" + cn.flattenToString() + " short=" + cn.flattenToShortString() + " eq=" + (android.content.ComponentName.unflattenFromString(cn.flattenToString()) == cn))

    // SigningInfo / PermissionInfo
    val si = android.content.pm.SigningInfo()
    println("signing=" + si.hasMultipleSigners() + " signers=" + si.getApkContentsSigners().size)
    val pinfo = android.content.pm.PermissionInfo()
    println("permInfo=" + pinfo.getProtection() + "," + pinfo.getProtectionFlags())

    // ContentResolver notifyChange / call
    val resolver = ctx.getContentResolver()
    resolver.notifyChange(uri, null, true)
    println("resolver.call=" + (resolver.call("authority", "method", "arg", null) == null))

    println("END")
}
