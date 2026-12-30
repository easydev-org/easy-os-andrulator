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
    private var descriptionValue: android.content.ClipDescription = ClipDescription("", arrayOf())
    private val items: ArrayList<Item> = ArrayList()
    constructor(description: android.content.ClipDescription, item: Item) { descriptionValue = description; items.add(item) }
    constructor(label: CharSequence, mimeTypes: Array<String>, item: Item) { descriptionValue = ClipDescription(label, mimeTypes); items.add(item) }
    open fun addItem(item: Item) { items.add(item) }
    open fun getDescription(): android.content.ClipDescription = descriptionValue
    open fun getItemAt(i: Int): Item? = if (i in items.indices) items[i] else null
    open fun getItemCount(): Int = items.size
    companion object {
        @JvmStatic fun newPlainText(label: CharSequence?, text: CharSequence?): android.content.ClipData {
            val item = Item(text, null, null)
            return ClipData(ClipDescription(label ?: "", arrayOf("text/plain")), item)
        }
        @JvmStatic fun newUri(resolver: android.content.ContentResolver?, label: CharSequence?, uri: android.net.Uri?): android.content.ClipData =
            ClipData(ClipDescription(label ?: "", arrayOf("text/uri-list")), Item(uri))
        @JvmStatic fun newIntent(label: CharSequence?, intent: android.content.Intent?): android.content.ClipData =
            ClipData(ClipDescription(label ?: "", arrayOf("text/plain")), Item(null, intent, null))
        @JvmStatic fun newHtmlText(label: CharSequence?, text: CharSequence?, htmlText: String?): android.content.ClipData =
            ClipData(ClipDescription(label ?: "", arrayOf("text/html")), Item(text, htmlText, null, null))
        @JvmStatic fun newRawUri(label: CharSequence?, uri: android.net.Uri?): android.content.ClipData =
            ClipData(ClipDescription(label ?: "", arrayOf("text/uri-list")), Item(uri))
    }

    open class Item {
        private var textValue: CharSequence? = null
        private var htmlTextValue: String? = null
        private var intentValue: android.content.Intent? = null
        private var uriValue: android.net.Uri? = null
        private var textLinksValue: android.view.textclassifier.TextLinks? = null
        constructor(uri: android.net.Uri?) { uriValue = uri }
        constructor(text: CharSequence?, intent: android.content.Intent?, uri: android.net.Uri?) { textValue = text; intentValue = intent; uriValue = uri }
        constructor(text: CharSequence?, htmlText: String?, intent: android.content.Intent?, uri: android.net.Uri?) { textValue = text; htmlTextValue = htmlText; intentValue = intent; uriValue = uri }
        open fun coerceToStyledText(context: android.content.Context?): CharSequence? = textValue
        open fun coerceToText(context: android.content.Context?): CharSequence? = textValue ?: uriValue?.toString()
        open fun getHtmlText(): String? = htmlTextValue
        open fun getIntent(): android.content.Intent? = intentValue
        open fun getText(): CharSequence? = textValue
        open fun getTextLinks(): android.view.textclassifier.TextLinks? = textLinksValue
        open fun getUri(): android.net.Uri? = uriValue
    }
}

open class ClipDescription {
    private var labelValue: CharSequence = ""
    private var mimeTypes: ArrayList<String> = ArrayList()
    private var extrasValue: android.os.PersistableBundle = android.os.PersistableBundle()
    constructor(label: CharSequence?, mimeTypes: Array<String>?) {
        labelValue = label ?: ""
        if (mimeTypes != null) for (m in mimeTypes) this.mimeTypes.add(m)
    }
    constructor(other: ClipDescription) {
        labelValue = other.labelValue; mimeTypes.addAll(other.mimeTypes); extrasValue = other.extrasValue
    }
    open fun getLabel(): CharSequence = labelValue
    open fun getMimeType(i: Int): String? = if (i in mimeTypes.indices) mimeTypes[i] else null
    open fun getMimeTypeCount(): Int = mimeTypes.size
    open fun hasMimeType(mimeType: String?): Boolean {
        val want = mimeType ?: return false
        for (m in mimeTypes) {
            if (m == want) return true
            val slash = m.indexOf('/')
            if (slash > 0 && m.substring(0, slash) + "/*" == want) return true
            if (m == "*/*") return true
        }
        return false
    }
    open fun getExtras(): android.os.PersistableBundle = extrasValue
    companion object {
        @JvmField val MIMETYPE_TEXT_PLAIN = "text/plain"
        @JvmField val MIMETYPE_TEXT_HTML = "text/html"
        @JvmField val MIMETYPE_TEXT_URILIST = "text/uri-list"
        @JvmField val MIMETYPE_TEXT_INTENT = "text/intent"
        @JvmField val MIMETYPE_URI_LIST = "text/uri-list"
        @JvmStatic fun compareMimeTypes(concreteType: String?, declMimeType: String?): Boolean {
            if (concreteType == null || declMimeType == null) return false
            if (concreteType == declMimeType) return true
            val slash = concreteType.indexOf('/')
            if (slash > 0 && concreteType.substring(0, slash) + "/*" == declMimeType) return true
            return declMimeType == "*/*"
        }
    }
}

open class ClipboardManager {
    private var primaryClip: android.content.ClipData? = null
    private var listener: Any? = null
    private var clipChangedCount: Int = 0
    constructor()
    open fun clearPrimaryClip() { primaryClip = null; clipChangedCount++ }
    open fun getPrimaryClip(): android.content.ClipData? = primaryClip
    open fun getPrimaryClipDescription(): android.content.ClipDescription? = primaryClip?.getDescription()
    open fun setPrimaryClip(clip: android.content.ClipData?) { primaryClip = clip; clipChangedCount++ }
    open fun hasPrimaryClip(): Boolean = primaryClip != null
    open fun addPrimaryClipChangedListener(l: Any?) { listener = l }
    open fun removePrimaryClipChangedListener(l: Any?) { if (listener === l) listener = null }
    fun getClipChangedCount(): Int = clipChangedCount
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
    open fun clone(): ComponentName = ComponentName(pkg, cls)
    override fun equals(other: Any?): Boolean = other is ComponentName && other.pkg == pkg && other.cls == cls
    override fun hashCode(): Int = pkg.hashCode() * 31 + cls.hashCode()
    override fun toString(): String = "ComponentInfo{" + pkg + "/" + cls + "}"
    companion object {
        @JvmStatic fun createRelative(packageName: String?, cls: String?): ComponentName? = if (packageName == null || cls == null) null else ComponentName(packageName, if (cls.startsWith(".")) packageName + cls else cls)
        @JvmStatic fun unflattenFromString(str: String?): ComponentName? {
            if (str == null) return null
            val slash = str.indexOf('/')
            if (slash < 0) return null
            val pkg = str.substring(0, slash)
            var cls = str.substring(slash + 1)
            if (cls.startsWith(".")) cls = pkg + cls
            return ComponentName(pkg, cls)
        }
        @JvmStatic fun writeToParcel(obj: ComponentName?, dest: android.os.Parcel?) { if (dest != null) { dest.writeString(obj?.pkg ?: ""); dest.writeString(obj?.cls ?: "") } }
        @JvmStatic fun readFromParcel(inParcel: android.os.Parcel?): ComponentName? = if (inParcel == null) null else ComponentName(inParcel.readString(), inParcel.readString())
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
    internal var callingPackageValue: String? = null
    internal var shutdownCalled: Boolean = false
    internal var createdValue: Boolean = false
    open fun getCallingPackage(): String? = callingPackageValue ?: contextValue?.packageName
    open fun onCreate(): Boolean { createdValue = true; return true }
    open fun shutdown() { shutdownCalled = true }
    open fun query(uri: android.net.Uri, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): android.database.Cursor? = null
    open fun getType(uri: android.net.Uri): String? = null
    open fun insert(uri: android.net.Uri, values: android.content.ContentValues?): android.net.Uri? = null
    open fun delete(uri: android.net.Uri, selection: String?, selectionArgs: Array<String>?): Int = 0
    open fun update(uri: android.net.Uri, values: android.content.ContentValues?, selection: String?, selectionArgs: Array<String>?): Int = 0
}

open class ContentProviderClient {
    private var released: Boolean = false
    private var closeCount: Int = 0
    constructor()
    open fun close() { released = true; closeCount++ }
    open fun query(landroidneturi: android.net.Uri, ljavalangstring: Array<Any?>, ljavalangstring2: String, ljavalangstring3: Array<Any?>, ljavalangstring4: String, landroidoscancellationsignal: android.os.CancellationSignal): android.database.Cursor = Stub.make("Landroid/database/Cursor;", 2) as android.database.Cursor
    open fun release(): Boolean { if (released) return false; released = true; return true }
    fun isReleased(): Boolean = released
    fun getCloseCount(): Int = closeCount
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
    private var lastContext: android.content.Context? = null
    private var lastCode: Int = 0
    private var lastIntent: android.content.Intent? = null
    private var lastOnFinished: OnFinished? = null
    private var lastHandler: android.os.Handler? = null
    private var sendCount: Int = 0
    constructor()
    open fun sendIntent(context: android.content.Context?, code: Int, intent: android.content.Intent?, onFinished: OnFinished?, handler: android.os.Handler?) {
        lastContext = context; lastCode = code; lastIntent = intent; lastOnFinished = onFinished; lastHandler = handler
        sendCount++
        try { onFinished?.onSendFinished(this, intent, 0, null, null) } catch (e: Throwable) { }
    }
    fun getLastCode(): Int = lastCode
    fun getLastIntent(): android.content.Intent? = lastIntent
    fun getLastOnFinished(): OnFinished? = lastOnFinished
    fun getLastHandler(): android.os.Handler? = lastHandler
    fun getSendCount(): Int = sendCount

    open class OnFinished {
        private var finishedCount: Int = 0
        private var lastCode: Int = -1
        private var lastIntent: android.content.Intent? = null
        constructor()
        open fun onSendFinished(sender: android.content.IntentSender?, intent: android.content.Intent?, resultCode: Int, resultData: String?, resultExtras: android.os.Bundle?) {
            finishedCount++; lastCode = resultCode; lastIntent = intent
        }
        fun getFinishedCount(): Int = finishedCount
        fun getLastCode(): Int = lastCode
        fun getLastIntent(): android.content.Intent? = lastIntent
    }

    open class SendIntentException : Exception {
        constructor() : super()
        constructor(msg: String?) : super(msg)
    }
}

open class LocusId {
    constructor(ljavalangstring: String)
    open fun getId(): String = ""
}

open class RestrictionsManager {
    private var restrictions: android.os.Bundle = android.os.Bundle()
    constructor()
    constructor(b: android.os.Bundle?) { if (b != null) restrictions = b }
    open fun getApplicationRestrictions(): android.os.Bundle = restrictions
    open fun hasRestrictions(): Boolean = restrictions.size() > 0
}

open class ServiceConnection {
    private var connectedCount: Int = 0
    private var disconnectedCount: Int = 0
    private var bindingDiedCount: Int = 0
    private var nullBindingCount: Int = 0
    private var lastConnectedName: android.content.ComponentName? = null
    private var lastConnectedBinder: android.os.IBinder? = null
    constructor()
    open fun onServiceConnected(name: android.content.ComponentName?, binder: android.os.IBinder?) { connectedCount++; lastConnectedName = name; lastConnectedBinder = binder }
    open fun onServiceDisconnected(name: android.content.ComponentName?) { disconnectedCount++ }
    open fun onBindingDied(name: android.content.ComponentName?) { bindingDiedCount++ }
    open fun onNullBinding(name: android.content.ComponentName?) { nullBindingCount++ }
    fun getConnectedCount(): Int = connectedCount
    fun getDisconnectedCount(): Int = disconnectedCount
    fun getBindingDiedCount(): Int = bindingDiedCount
    fun getNullBindingCount(): Int = nullBindingCount
    fun getLastConnectedName(): android.content.ComponentName? = lastConnectedName
    fun getLastConnectedBinder(): android.os.IBinder? = lastConnectedBinder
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
            // Java's String.split("/") drops trailing empty strings, so
            // "<authority>/capabilities/" matches path "/capabilities"
            // (Kotlin's split keeps a trailing ""). Nextcloud's
            // FileContentProvider registers paths like "capabilities/" and
            // "file/", so without this every URI lookup fails with
            // "Unknown uri id: content://org.nextcloud/...".
            val parts = p.split('/').dropLastWhile { it.isEmpty() }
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
