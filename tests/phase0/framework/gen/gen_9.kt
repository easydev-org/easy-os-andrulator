package android.content

import andru.stub.Stub

open class BroadcastReceiver {
    private var lastLifecycleEvent: String = ""
    private var lastLifecycleActivity: android.app.Activity? = null
    constructor()
    open fun onActivityPreCreated(activity: android.app.Activity?, savedInstanceState: android.os.Bundle?) { lastLifecycleEvent = "preCreated"; lastLifecycleActivity = activity }
    open fun onActivityPostCreated(activity: android.app.Activity?, savedInstanceState: android.os.Bundle?) { lastLifecycleEvent = "postCreated"; lastLifecycleActivity = activity }
    open fun onActivityPreStarted(activity: android.app.Activity?) { lastLifecycleEvent = "preStarted"; lastLifecycleActivity = activity }
    open fun onActivityPostStarted(activity: android.app.Activity?) { lastLifecycleEvent = "postStarted"; lastLifecycleActivity = activity }
    open fun onActivityPreResumed(activity: android.app.Activity?) { lastLifecycleEvent = "preResumed"; lastLifecycleActivity = activity }
    open fun onActivityPostResumed(activity: android.app.Activity?) { lastLifecycleEvent = "postResumed"; lastLifecycleActivity = activity }
    open fun onActivityPrePaused(activity: android.app.Activity?) { lastLifecycleEvent = "prePaused"; lastLifecycleActivity = activity }
    open fun onActivityPostPaused(activity: android.app.Activity?) { lastLifecycleEvent = "postPaused"; lastLifecycleActivity = activity }
    open fun onActivityPreStopped(activity: android.app.Activity?) { lastLifecycleEvent = "preStopped"; lastLifecycleActivity = activity }
    open fun onActivityPostStopped(activity: android.app.Activity?) { lastLifecycleEvent = "postStopped"; lastLifecycleActivity = activity }
    open fun onActivityPreSaveInstanceState(activity: android.app.Activity?, outState: android.os.Bundle?) { lastLifecycleEvent = "preSave"; lastLifecycleActivity = activity }
    open fun onActivityPostSaveInstanceState(activity: android.app.Activity?, outState: android.os.Bundle?) { lastLifecycleEvent = "postSave"; lastLifecycleActivity = activity }
    open fun onActivityPreDestroyed(activity: android.app.Activity?) { lastLifecycleEvent = "preDestroyed"; lastLifecycleActivity = activity }
    open fun onActivityPostDestroyed(activity: android.app.Activity?) { lastLifecycleEvent = "postDestroyed"; lastLifecycleActivity = activity }
    internal fun getLastLifecycleEvent(): String = lastLifecycleEvent
}

open class ClipData {
    constructor(landroidcontentclipdescription: android.content.ClipDescription, landroidcontentclipdataitem: android.content.ClipData.Item)
    constructor(ljavalangcharsequence: CharSequence, ljavalangstring: Array<Any?>, landroidcontentclipdataitem: android.content.ClipData.Item)
    open fun addItem(landroidcontentclipdataitem: android.content.ClipData.Item): Unit { }
    open fun getDescription(): android.content.ClipDescription = Stub.make("Landroid/content/ClipDescription;", 2) as android.content.ClipDescription
    open fun getItemAt(i: Int): android.content.ClipData.Item = Stub.make("Landroid/content/ClipData\$Item;", 2) as android.content.ClipData.Item
    open fun getItemCount(): Int = 0
    companion object {
        @JvmStatic fun newPlainText(ljavalangcharsequence: CharSequence, ljavalangcharsequence2: CharSequence): android.content.ClipData = Stub.make("Landroid/content/ClipData;", 3) as android.content.ClipData
    }

    open class Item {
        constructor(landroidneturi: android.net.Uri)
        constructor(ljavalangcharsequence: CharSequence, landroidcontentintent: android.content.Intent, landroidneturi: android.net.Uri)
        constructor(ljavalangcharsequence: CharSequence, ljavalangstring: String, landroidcontentintent: android.content.Intent, landroidneturi: android.net.Uri)
        open fun coerceToStyledText(landroidcontentcontext: android.content.Context): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
        open fun coerceToText(landroidcontentcontext: android.content.Context): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
        open fun getHtmlText(): String = ""
        open fun getIntent(): android.content.Intent = Stub.make("Landroid/content/Intent;", 2) as android.content.Intent
        open fun getText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
        open fun getTextLinks(): android.view.textclassifier.TextLinks = Stub.make("Landroid/view/textclassifier/TextLinks;", 2) as android.view.textclassifier.TextLinks
        open fun getUri(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    }
}

open class ClipDescription {
    constructor(landroidcontentclipdescription: android.content.ClipDescription)
    open fun getLabel(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getMimeType(i: Int): String = ""
    open fun getMimeTypeCount(): Int = 0
    open fun hasMimeType(ljavalangstring: String): Boolean = false
}

open class ClipboardManager {
    constructor()
    open fun clearPrimaryClip(): Unit { }
    open fun getPrimaryClip(): android.content.ClipData = Stub.make("Landroid/content/ClipData;", 2) as android.content.ClipData
    open fun getPrimaryClipDescription(): android.content.ClipDescription = Stub.make("Landroid/content/ClipDescription;", 2) as android.content.ClipDescription
    open fun setPrimaryClip(landroidcontentclipdata: android.content.ClipData): Unit { }
}

open class ComponentName {
    private var pkg: String = ""
    private var cls: String = ""
    constructor() { }
    constructor(context: android.content.Context?, cls: Class<*>) { pkg = context?.packageName ?: ""; this.cls = cls.name }
    constructor(pkg: String?, cls: String?) { this.pkg = pkg ?: ""; this.cls = cls ?: "" }
    constructor(context: android.content.Context?, cls: String?) : this(context?.packageName ?: "", cls)
    open fun getClassName(): String = cls
    open fun getPackageName(): String = pkg
    open fun getShortClassName(): String = if (cls.startsWith(pkg + ".")) cls.substring(pkg.length) else cls
    open fun flattenToString(): String = pkg + "/" + cls
    open fun flattenToShortString(): String = pkg + "/" + getShortClassName()
    open fun toShortString(): String = "ComponentInfo{" + pkg + "/" + cls + "}"
    override fun toString(): String = "ComponentInfo{" + pkg + "/" + cls + "}"
    override fun equals(other: Any?): Boolean = other is ComponentName && other.pkg == pkg && other.cls == cls
    override fun hashCode(): Int = pkg.hashCode() * 31 + cls.hashCode()
    companion object {
        @JvmStatic fun unflattenFromString(s: String?): android.content.ComponentName? {
            if (s == null) return null
            val i = s.indexOf('/')
            if (i <= 0) return null
            val pkg = s.substring(0, i)
            var cls = s.substring(i + 1)
            if (cls.startsWith(".")) cls = pkg + cls
            return ComponentName(pkg, cls)
        }
        @JvmStatic fun createRelative(pkg: String?, cls: String?): android.content.ComponentName? {
            if (pkg == null || cls == null) return null
            return ComponentName(pkg, if (cls.startsWith(".")) pkg + cls else cls)
        }
    }
}

open class ContentProvider {
    internal var contextValue: android.content.Context? = null
    internal var infoValue: android.content.pm.ProviderInfo? = null
    constructor()
    open fun attachInfo(context: android.content.Context, providerInfo: android.content.pm.ProviderInfo) {
        contextValue = context
        infoValue = providerInfo
    }
    companion object {
        /** Installed provider instances keyed by authority (registered at app startup). */
        internal val registry: ArrayList<ContentProvider> = ArrayList()
        internal val authorityList: ArrayList<String> = ArrayList()
        @JvmStatic internal fun register(authority: String, p: ContentProvider) {
            val as_ = authority.split(';')
            for (a in as_) {
                if (a.isEmpty()) continue
                for (i in authorityList.indices) if (authorityList[i] == a) { registry[i] = p; return }
                authorityList.add(a); registry.add(p)
            }
        }
        @JvmStatic internal fun lookup(uri: android.net.Uri?): ContentProvider? {
            val auth = uri?.getAuthority() ?: return null
            for (i in authorityList.indices) {
                val a = authorityList[i]
                if (auth == a || auth.startsWith(a + ".")) return registry[i]
            }
            return null
        }
        @JvmStatic internal fun clearRegistry() { registry.clear(); authorityList.clear() }
    }
    open fun getContext(): android.content.Context? = contextValue
    open fun getCallingPackage(): String? = null
    open fun onCreate(): Boolean = false
    open fun shutdown() { }
    open fun query(uri: android.net.Uri, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): android.database.Cursor? = null
    open fun getType(uri: android.net.Uri): String? = null
    open fun insert(uri: android.net.Uri, values: android.content.ContentValues?): android.net.Uri? = null
    open fun delete(uri: android.net.Uri, selection: String?, selectionArgs: Array<String>?): Int = 0
    open fun update(uri: android.net.Uri, values: android.content.ContentValues?, selection: String?, selectionArgs: Array<String>?): Int = 0
}

open class ContentProviderClient {
    constructor()
    open fun close(): Unit { }
    open fun query(landroidneturi: android.net.Uri, ljavalangstring: Array<Any?>, ljavalangstring2: String, ljavalangstring3: Array<Any?>, ljavalangstring4: String, landroidoscancellationsignal: android.os.CancellationSignal): android.database.Cursor = Stub.make("Landroid/database/Cursor;", 2) as android.database.Cursor
    open fun release(): Boolean = false
}

open class ContentUris {
    constructor()
    companion object {
        @JvmStatic fun withAppendedId(contentUri: android.net.Uri, id: Long): android.net.Uri = contentUri.buildUpon().appendPath(id.toString()).build()
        @JvmStatic fun appendId(builder: android.net.Uri.Builder, id: Long): android.net.Uri.Builder { builder.appendPath(id.toString()); return builder }
        @JvmStatic fun parseId(contentUri: android.net.Uri): Long {
            val path = contentUri.getLastPathSegment() ?: throw IllegalArgumentException("No last path segment")
            return try { path.toLong() } catch (e: NumberFormatException) { throw IllegalArgumentException("Last path segment is not a long") }
        }
        @JvmStatic fun removeId(contentUri: android.net.Uri): android.net.Uri {
            val segs = contentUri.getPathSegments()
            if (segs.isEmpty()) return contentUri
            val b = contentUri.buildUpon()
            b.path("/" + segs.dropLast(1).joinToString(separator = "/"))
            return b.build()
        }
    }
}


interface DialogInterface {
    fun cancel()
    fun dismiss()
    interface OnCancelListener { fun onCancel(dialog: DialogInterface?) }
    interface OnDismissListener { fun onDismiss(dialog: DialogInterface?) }
    interface OnShowListener { fun onShow(dialog: DialogInterface?) }
    interface OnClickListener { fun onClick(dialog: DialogInterface?, which: Int) }
    interface OnMultiChoiceClickListener { fun onClick(dialog: DialogInterface?, which: Int, isChecked: Boolean) }
    interface OnKeyListener { fun onKey(dialog: DialogInterface?, keyCode: Int, event: android.view.KeyEvent?): Boolean }
    companion object {
        const val BUTTON_POSITIVE = -1
        const val BUTTON_NEGATIVE = -2
        const val BUTTON_NEUTRAL = -3
        const val BUTTON1 = -1
        const val BUTTON2 = -2
        const val BUTTON3 = -3
    }
}

open class IntentFilter {
    private val actions: ArrayList<String> = ArrayList()
    private val categories: ArrayList<String> = ArrayList()
    private val dataSchemes: ArrayList<String> = ArrayList()
    private val dataAuthorities: ArrayList<Pair<String, String?>> = ArrayList()
    private val dataPaths: ArrayList<String> = ArrayList()
    private val dataTypes: ArrayList<String> = ArrayList()
    private val dataSchemeSpecificParts: ArrayList<String> = ArrayList()
    private var priority: Int = 0
    constructor()
    constructor(action: String?) { if (action != null) actions.add(action) }
    open fun addAction(action: String?): Unit { if (action != null) actions.add(action) }
    open fun addCategory(category: String?): Unit { if (category != null) categories.add(category) }
    open fun addDataScheme(scheme: String?): Unit { if (scheme != null) dataSchemes.add(scheme) }
    open fun addDataAuthority(host: String?, port: String?) { if (host != null) dataAuthorities.add(host to port) }
    open fun addDataPath(path: String?, type: Int) { if (path != null) dataPaths.add(path) }
    open fun addDataType(type: String?) { if (type != null) dataTypes.add(type) }
    open fun addDataSchemeSpecificPart(ssp: String?, type: Int) { if (ssp != null) dataSchemeSpecificParts.add(ssp) }
    open fun countActions(): Int = actions.size
    open fun getAction(i: Int): String = if (i in actions.indices) actions[i] else ""
    open fun hasAction(action: String?): Boolean = actions.contains(action)
    open fun countCategories(): Int = categories.size
    open fun getCategory(i: Int): String = if (i in categories.indices) categories[i] else ""
    open fun hasCategory(category: String?): Boolean = categories.contains(category)
    open fun countDataSchemes(): Int = dataSchemes.size
    open fun getDataScheme(i: Int): String? = if (i in dataSchemes.indices) dataSchemes[i] else null
    open fun hasDataScheme(scheme: String?): Boolean = dataSchemes.contains(scheme)
    open fun countDataAuthorities(): Int = dataAuthorities.size
    open fun countDataPaths(): Int = dataPaths.size
    open fun countDataTypes(): Int = dataTypes.size
    open fun countDataSchemeSpecificParts(): Int = dataSchemeSpecificParts.size
    open fun getPriority(): Int = priority
    open fun setPriority(p: Int) { priority = p }
    open fun matchAction(action: String?): Boolean = actions.contains(action)
    open fun match(action: String?, type: String?, scheme: String?, data: android.net.Uri?, categories2: Set<String?>?, logTag: String?): Int {
        if (action != null && !actions.contains(action)) return -3
        if (type != null) {
            var ok = false
            for (t in dataTypes) if (t == type || t == "*/*" || (t.endsWith("/*") && type.startsWith(t.dropLast(1)))) ok = true
            if (!ok) return -2
        }
        if (scheme != null && dataSchemes.isNotEmpty() && !dataSchemes.contains(scheme)) return -1
        if (categories2 != null && categories2.isNotEmpty()) { for (c in categories2) if (!categories.contains(c)) return -4 }
        return -1 + 0x10000000 + 0x8000
    }
    open fun matchCategories(categories2: Set<String?>?): String? {
        if (categories2 == null || categories2.isEmpty()) return null
        for (c in categories2) if (!categories.contains(c)) return c
        return null
    }
}

open class IntentSender {
    constructor()
    open fun sendIntent(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, landroidcontentintentsenderonfinished: android.content.IntentSender.OnFinished, landroidoshandler: android.os.Handler): Unit { }

    open class OnFinished {
        constructor()
    }

    open class SendIntentException {
        constructor()
    }
}

open class LocusId {
    constructor(ljavalangstring: String)
    open fun getId(): String = ""
}

open class RestrictionsManager {
    constructor()
    open fun getApplicationRestrictions(): android.os.Bundle = android.os.Bundle()
    open fun hasRestrictions(): Boolean = false
}

open class ServiceConnection {
    constructor()
    open fun onServiceConnected(name: android.content.ComponentName?, binder: android.os.IBinder?) { }
    open fun onServiceDisconnected(name: android.content.ComponentName?) { }
    open fun onBindingDied(name: android.content.ComponentName?) { }
    open fun onNullBinding(name: android.content.ComponentName?) { }
}

open class UriMatcher(var rootCode: Int = -1) {
    private val authorities: ArrayList<String> = ArrayList()
    private val paths: ArrayList<String> = ArrayList()
    private val codes: ArrayList<Int> = ArrayList()
    constructor() : this(-1)
    fun addURI(authority: String?, path: String?, code: Int) {
        if (authority == null || path == null) return
        authorities.add(authority); paths.add(path); codes.add(code)
    }
    open fun match(uri: android.net.Uri?): Int {
        if (uri == null) return -1
        val auth = uri.getAuthority() ?: return -1
        val segs = uri.getPathSegments()
        for (i in authorities.indices) {
            if (authorities[i] != auth) continue
            val p = paths[i]
            if (p == null || p.isEmpty()) { if (segs.isEmpty()) return codes[i]; continue }
            val parts = p.split('/')
            if (parts.size != segs.size) continue
            var ok = true
            for (j in parts.indices) {
                val pat = parts[j]
                if (pat == "*") continue
                if (pat == "#") { if (segs[j].toLongOrNull() == null) { ok = false; break }; continue }
                if (pat != segs[j]) { ok = false; break }
            }
            if (ok) return codes[i]
        }
        return -1
    }
    companion object {
        const val NO_MATCH: Int = -1
    }
}
