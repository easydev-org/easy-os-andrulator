package android.content

import andru.stub.Stub

open class BroadcastReceiver {
    constructor()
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
    constructor(landroidcontentcontext: android.content.Context, ljavalangclass: Class<*>)
    open fun getClassName(): String = ""
    open fun getPackageName(): String = ""
    companion object {
        @JvmStatic fun unflattenFromString(ljavalangstring: String): android.content.ComponentName = Stub.make("Landroid/content/ComponentName;", 3) as android.content.ComponentName
    }
}

open class ContentProvider {
    constructor()
    open fun attachInfo(landroidcontentcontext: android.content.Context, landroidcontentpmproviderinfo: android.content.pm.ProviderInfo): Unit { }
    open fun getContext(): android.content.Context = Stub.make("Landroid/content/Context;", 2) as android.content.Context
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
        @JvmStatic fun withAppendedId(landroidneturi: android.net.Uri, j: Long): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
    }
}

open class ContentValues {
    constructor()
}

open class DialogInterface {
    constructor()

    open class OnKeyListener {
        constructor()
        open fun onKey(landroidcontentdialoginterface: android.content.DialogInterface, i: Int, landroidviewkeyevent: android.view.KeyEvent): Boolean = false
    }
}

open class IntentFilter {
    constructor()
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
}

open class ServiceConnection {
    constructor()
}

open class SharedPreferences {
    constructor()
    open fun edit(): android.content.SharedPreferences.Editor = Stub.make("Landroid/content/SharedPreferences\$Editor;", 2) as android.content.SharedPreferences.Editor
    open fun getBoolean(ljavalangstring: String, z: Boolean): Boolean = false

    open class Editor {
        constructor()
        open fun apply(): Unit { }
        open fun commit(): Boolean = false
        open fun putBoolean(ljavalangstring: String, z: Boolean): android.content.SharedPreferences.Editor = Stub.make("Landroid/content/SharedPreferences\$Editor;", 2) as android.content.SharedPreferences.Editor
    }
}

open class UriMatcher {
    constructor()
    open fun match(landroidneturi: android.net.Uri): Int = 0
}
