package android.app

import andru.stub.Stub

open class ActionBar {
    constructor()
}

open class ActivityOptions {
    constructor()
    open fun getLaunchBounds(): android.graphics.Rect = Stub.make("Landroid/graphics/Rect;", 2) as android.graphics.Rect
    open fun requestUsageTimeReport(landroidapppendingintent: android.app.PendingIntent): Unit { }
    open fun setLaunchBounds(landroidgraphicsrect: android.graphics.Rect): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 2) as android.app.ActivityOptions
    open fun setShareIdentityEnabled(z: Boolean): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 2) as android.app.ActivityOptions
    open fun toBundle(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun update(landroidappactivityoptions: android.app.ActivityOptions): Unit { }
    companion object {
        @JvmStatic fun makeBasic(): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeClipRevealAnimation(landroidviewview: android.view.View, i: Int, i2: Int, i3: Int, i4: Int): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeCustomAnimation(landroidcontentcontext: android.content.Context, i: Int, i2: Int): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeScaleUpAnimation(landroidviewview: android.view.View, i: Int, i2: Int, i3: Int, i4: Int): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeSceneTransitionAnimation(landroidappactivity: android.app.Activity, landroidviewview: android.view.View, ljavalangstring: String): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeSceneTransitionAnimation(landroidappactivity: android.app.Activity, landroidutilpair: Array<Any?>): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeTaskLaunchBehind(): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
        @JvmStatic fun makeThumbnailScaleUpAnimation(landroidviewview: android.view.View, landroidgraphicsbitmap: android.graphics.Bitmap, i: Int, i2: Int): android.app.ActivityOptions = Stub.make("Landroid/app/ActivityOptions;", 3) as android.app.ActivityOptions
    }
}

open class AlarmManager {
    constructor()
    open fun canScheduleExactAlarms(): Boolean = false
    open fun setAlarmClock(landroidappalarmmanageralarmclockinfo: android.app.AlarmManager.AlarmClockInfo, landroidapppendingintent: android.app.PendingIntent): Unit { }
    open fun setAndAllowWhileIdle(i: Int, j: Long, landroidapppendingintent: android.app.PendingIntent): Unit { }
    open fun setExact(i: Int, j: Long, landroidapppendingintent: android.app.PendingIntent): Unit { }
    open fun setExactAndAllowWhileIdle(i: Int, j: Long, landroidapppendingintent: android.app.PendingIntent): Unit { }

    open class AlarmClockInfo {
        constructor(j: Long, landroidapppendingintent: android.app.PendingIntent)
    }
}

open class AppComponentFactory {
    constructor()
    open fun instantiateActivity(ljavalangclassloader: Any?, ljavalangstring: String, landroidcontentintent: android.content.Intent): android.app.Activity = Stub.make("Landroid/app/Activity;", 2) as android.app.Activity
    open fun instantiateApplication(ljavalangclassloader: Any?, ljavalangstring: String): android.app.Application = Stub.make("Landroid/app/Application;", 2) as android.app.Application
    open fun instantiateProvider(ljavalangclassloader: Any?, ljavalangstring: String): android.content.ContentProvider = Stub.make("Landroid/content/ContentProvider;", 2) as android.content.ContentProvider
    open fun instantiateReceiver(ljavalangclassloader: Any?, ljavalangstring: String, landroidcontentintent: android.content.Intent): android.content.BroadcastReceiver = Stub.make("Landroid/content/BroadcastReceiver;", 2) as android.content.BroadcastReceiver
    open fun instantiateService(ljavalangclassloader: Any?, ljavalangstring: String, landroidcontentintent: android.content.Intent): android.app.Service = Stub.make("Landroid/app/Service;", 2) as android.app.Service
}

open class AppOpsManager {
    constructor()
    open fun checkOpNoThrow(ljavalangstring: String, i: Int, ljavalangstring2: String): Int = 0
    open fun noteOp(ljavalangstring: String, i: Int, ljavalangstring2: String): Int = 0
    open fun noteOpNoThrow(ljavalangstring: String, i: Int, ljavalangstring2: String): Int = 0
    open fun noteProxyOp(ljavalangstring: String, ljavalangstring2: String): Int = 0
    open fun noteProxyOpNoThrow(ljavalangstring: String, ljavalangstring2: String): Int = 0
    companion object {
        @JvmStatic fun permissionToOp(ljavalangstring: String): String = ""
    }
}

open class Dialog : android.view.Window.Callback {
    private var contextValue: android.content.Context? = null
    private var windowValue: android.view.Window = android.view.Window()
    private var contentView: android.view.View? = null
    private var showing: Boolean = false
    constructor() { windowValue.setCallback(this) }
    constructor(context: android.content.Context?, themeResId: Int) { contextValue = context; windowValue.setCallback(this) }
    constructor(context: android.content.Context?) { contextValue = context; windowValue.setCallback(this) }
    open fun addContentView(view: android.view.View?, params: android.view.ViewGroup.LayoutParams?) { }
    open fun getWindow(): android.view.Window = windowValue
    open fun getContext(): android.content.Context? = contextValue
    open fun onBackPressed(): Unit { }
    open fun onCreate(savedInstanceState: android.os.Bundle?) { }
    open fun onSaveInstanceState(): android.os.Bundle = android.os.Bundle()
    open fun onStart(): Unit { }
    open fun onStop(): Unit { }
    open fun requireViewById(i: Int): android.view.View? = contentView?.findViewById<android.view.View>(i)
    open fun setContentView(i: Int): Unit { }
    open fun setContentView(view: android.view.View?) { contentView = view }
    open fun setContentView(view: android.view.View?, params: android.view.ViewGroup.LayoutParams?) { contentView = view }
    open fun show() { if (!showing) { showing = true; onCreate(null); onStart() } }
    open fun hide() { showing = false; onStop() }
    open fun dismiss() { if (showing) { showing = false; onStop() } }
    open fun isShowing(): Boolean = showing
    open fun getOnBackInvokedDispatcher(): android.window.OnBackInvokedDispatcher = android.window.OnBackInvokedDispatcher()
    open fun setCancelable(b: Boolean) { }
    open fun setCanceledOnTouchOutside(b: Boolean) { }
    open fun setTitle(t: CharSequence?) { }
    open fun setTitle(i: Int) { }
}

open class DownloadManager {
    constructor()
}

open class Fragment {
    constructor()
    open fun onActivityCreated(landroidosbundle: android.os.Bundle): Unit { }
    open fun onDestroy(): Unit { }
    open fun onPause(): Unit { }
    open fun onResume(): Unit { }
    open fun onStart(): Unit { }
    open fun onStop(): Unit { }
}

open class FragmentManager {
    constructor()
    open fun beginTransaction(): android.app.FragmentTransaction = Stub.make("Landroid/app/FragmentTransaction;", 2) as android.app.FragmentTransaction
    open fun executePendingTransactions(): Boolean = false
    open fun findFragmentByTag(ljavalangstring: String): android.app.Fragment = Stub.make("Landroid/app/Fragment;", 2) as android.app.Fragment
}

open class FragmentTransaction {
    constructor()
    open fun add(landroidappfragment: android.app.Fragment, ljavalangstring: String): android.app.FragmentTransaction = Stub.make("Landroid/app/FragmentTransaction;", 2) as android.app.FragmentTransaction
    open fun commit(): Int = 0
}

open class GrammaticalInflectionManager {
    constructor()
    open fun getApplicationGrammaticalGender(): Int = 0
    open fun setRequestedApplicationGrammaticalGender(i: Int): Unit { }
}

open class KeyguardManager {
    constructor()
}

open class LocaleManager {
    constructor()
    open fun getApplicationLocales(): android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 2) as android.os.LocaleList
    open fun getSystemLocales(): android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 2) as android.os.LocaleList
}

open class NotificationChannel {
    constructor(ljavalangstring: String, ljavalangcharsequence: CharSequence, i: Int)
    open fun canBubble(): Boolean = false
    open fun canBypassDnd(): Boolean = false
    open fun canShowBadge(): Boolean = false
    open fun enableLights(z: Boolean): Unit { }
    open fun enableVibration(z: Boolean): Unit { }
    open fun getAudioAttributes(): android.media.AudioAttributes = Stub.make("Landroid/media/AudioAttributes;", 2) as android.media.AudioAttributes
    open fun getConversationId(): String = ""
    open fun getDescription(): String = ""
    open fun getGroup(): String = ""
    open fun getId(): String = ""
    open fun getImportance(): Int = 0
    open fun getLightColor(): Int = 0
    open fun getLockscreenVisibility(): Int = 0
    open fun getName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getParentChannelId(): String = ""
    open fun getSound(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
    open fun getVibrationPattern(): LongArray = Stub.make("[J", 2) as LongArray
    open fun isImportantConversation(): Boolean = false
    open fun setConversationId(ljavalangstring: String, ljavalangstring2: String): Unit { }
    open fun setDescription(ljavalangstring: String): Unit { }
    open fun setGroup(ljavalangstring: String): Unit { }
    open fun setLightColor(i: Int): Unit { }
    open fun setShowBadge(z: Boolean): Unit { }
    open fun setSound(landroidneturi: android.net.Uri, landroidmediaaudioattributes: android.media.AudioAttributes): Unit { }
    open fun setVibrationPattern(j: LongArray): Unit { }
    open fun shouldShowLights(): Boolean = false
    open fun shouldVibrate(): Boolean = false
}

open class NotificationChannelGroup {
    constructor(ljavalangstring: String, ljavalangcharsequence: CharSequence)
    open fun getChannels(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getDescription(): String = ""
    open fun getId(): String = ""
    open fun getName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun isBlocked(): Boolean = false
    open fun setDescription(ljavalangstring: String): Unit { }
}

open class PendingIntent {
    private var canceled: Boolean = false
    constructor()
    open fun cancel() { canceled = true }
    open fun getIntentSender(): android.content.IntentSender = Stub.make("Landroid/content/IntentSender;", 2) as android.content.IntentSender
    open fun send(i: Int, landroidapppendingintentonfinished: android.app.PendingIntent.OnFinished, landroidoshandler: android.os.Handler): Unit { }
    open fun send(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, landroidapppendingintentonfinished: android.app.PendingIntent.OnFinished, landroidoshandler: android.os.Handler, ljavalangstring: String, landroidosbundle: android.os.Bundle): Unit { }
    companion object {
        @JvmStatic fun getActivities(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: Array<Any?>, i2: Int): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getActivities(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: Array<Any?>, i2: Int, landroidosbundle: android.os.Bundle): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getActivity(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, i2: Int): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getActivity(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, i2: Int, landroidosbundle: android.os.Bundle): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getBroadcast(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, i2: Int): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getForegroundService(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, i2: Int): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
        @JvmStatic fun getService(landroidcontentcontext: android.content.Context, i: Int, landroidcontentintent: android.content.Intent, i2: Int): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 3) as android.app.PendingIntent
    }

    open class OnFinished {
        constructor()
        open fun onSendFinished(landroidapppendingintent: android.app.PendingIntent, landroidcontentintent: android.content.Intent, i: Int, ljavalangstring: String, landroidosbundle: android.os.Bundle): Unit { }
    }
}

open class Person {
    constructor()
    open fun getIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
    open fun getKey(): String = ""
    open fun getName(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getUri(): String = ""
    open fun isBot(): Boolean = false
    open fun isImportant(): Boolean = false

    open class Builder {
        constructor()
        open fun build(): android.app.Person = Stub.make("Landroid/app/Person;", 2) as android.app.Person
        open fun setBot(z: Boolean): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
        open fun setIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
        open fun setImportant(z: Boolean): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
        open fun setKey(ljavalangstring: String): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
        open fun setName(ljavalangcharsequence: CharSequence): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
        open fun setUri(ljavalangstring: String): android.app.Person.Builder = Stub.make("Landroid/app/Person\$Builder;", 2) as android.app.Person.Builder
    }
}

open class PictureInPictureParams {
    constructor()

    open class Builder {
        constructor()
        open fun build(): android.app.PictureInPictureParams = Stub.make("Landroid/app/PictureInPictureParams;", 2) as android.app.PictureInPictureParams
        open fun setSourceRectHint(landroidgraphicsrect: android.graphics.Rect): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
    }
}

open class RemoteAction {
    constructor(landroidgraphicsdrawableicon: android.graphics.drawable.Icon, ljavalangcharsequence: CharSequence, ljavalangcharsequence2: CharSequence, landroidapppendingintent: android.app.PendingIntent)
    open fun getActionIntent(): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 2) as android.app.PendingIntent
    open fun getContentDescription(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
    open fun getTitle(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun isEnabled(): Boolean = false
    open fun setEnabled(z: Boolean): Unit { }
    open fun setShouldShowIcon(z: Boolean): Unit { }
    open fun shouldShowIcon(): Boolean = false
}

open class RemoteInput {
    constructor()
    open fun getAllowFreeFormInput(): Boolean = false
    open fun getAllowedDataTypes(): MutableSet<Any?> = Stub.make("Ljava/util/Set;", 2) as MutableSet<Any?>
    open fun getChoices(): Array<Any?> = Stub.make("[Ljava/lang/CharSequence;", 2) as Array<Any?>
    open fun getEditChoicesBeforeSending(): Int = 0
    open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun getLabel(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getResultKey(): String = ""
    companion object {
        @JvmStatic fun addDataResultToIntent(landroidappremoteinput: android.app.RemoteInput, landroidcontentintent: android.content.Intent, ljavautilmap: MutableMap<Any?, Any?>): Unit { }
        @JvmStatic fun addResultsToIntent(landroidappremoteinput: Array<Any?>, landroidcontentintent: android.content.Intent, landroidosbundle: android.os.Bundle): Unit { }
        @JvmStatic fun getDataResultsFromIntent(landroidcontentintent: android.content.Intent, ljavalangstring: String): MutableMap<Any?, Any?> = Stub.make("Ljava/util/Map;", 3) as MutableMap<Any?, Any?>
        @JvmStatic fun getResultsFromIntent(landroidcontentintent: android.content.Intent): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 3) as android.os.Bundle
        @JvmStatic fun getResultsSource(landroidcontentintent: android.content.Intent): Int = 0
        @JvmStatic fun setResultsSource(landroidcontentintent: android.content.Intent, i: Int): Unit { }
    }

    open class Builder {
        constructor(ljavalangstring: String)
        open fun addExtras(landroidosbundle: android.os.Bundle): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
        open fun build(): android.app.RemoteInput = Stub.make("Landroid/app/RemoteInput;", 2) as android.app.RemoteInput
        open fun setAllowDataType(ljavalangstring: String, z: Boolean): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
        open fun setAllowFreeFormInput(z: Boolean): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
        open fun setChoices(ljavalangcharsequence: Array<Any?>): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
        open fun setEditChoicesBeforeSending(i: Int): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
        open fun setLabel(ljavalangcharsequence: CharSequence): android.app.RemoteInput.Builder = Stub.make("Landroid/app/RemoteInput\$Builder;", 2) as android.app.RemoteInput.Builder
    }
}

open class SearchManager {
    constructor()
}



open class SharedElementCallback {
    constructor()

    open class OnSharedElementsReadyListener {
        constructor()
        open fun onSharedElementsReady(): Unit { }
    }
}

open class UiModeManager {
    constructor()
    open fun getCurrentModeType(): Int = 0
}

open class WallpaperManager {
    constructor()
}
