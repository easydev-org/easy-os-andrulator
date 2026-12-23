package android.app

import andru.stub.Stub

open class ActionBar {
    constructor()
}

open class ActivityManager {
    constructor()
    open fun getLauncherLargeIconSize(): Int = 0
    open fun isLowRamDevice(): Boolean = false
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

open class Dialog {
    constructor(landroidcontentcontext: android.content.Context, i: Int)
    open fun addContentView(landroidviewview: android.view.View, landroidviewviewgrouplayoutparams: android.view.ViewGroup.LayoutParams): Unit { }
    open fun getWindow(): android.view.Window = Stub.make("Landroid/view/Window;", 2) as android.view.Window
    open fun onBackPressed(): Unit { }
    open fun onCreate(landroidosbundle: android.os.Bundle): Unit { }
    open fun onSaveInstanceState(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun onStart(): Unit { }
    open fun onStop(): Unit { }
    open fun requireViewById(i: Int): android.view.View = Stub.make("Landroid/view/View;", 2) as android.view.View
    open fun setContentView(i: Int): Unit { }
    open fun setContentView(landroidviewview: android.view.View, landroidviewviewgrouplayoutparams: android.view.ViewGroup.LayoutParams): Unit { }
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

open class Notification {
    constructor()
    @JvmField var AUDIO_ATTRIBUTES_DEFAULT: android.media.AudioAttributes = Stub.make("Landroid/media/AudioAttributes;", 1) as android.media.AudioAttributes
    @JvmField var CREATOR: Any? = null
    @JvmField var actions: Array<Any?> = Stub.make("[Landroid/app/Notification\$Action;", 1) as Array<Any?>
    @JvmField var audioAttributes: android.media.AudioAttributes = Stub.make("Landroid/media/AudioAttributes;", 1) as android.media.AudioAttributes
    @JvmField var audioStreamType: Int = 0
    @JvmField var bigContentView: android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 1) as android.widget.RemoteViews
    @JvmField var category: String = ""
    @JvmField var color: Int = 0
    @JvmField var contentIntent: android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 1) as android.app.PendingIntent
    @JvmField var contentView: android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 1) as android.widget.RemoteViews
    @JvmField var defaults: Int = 0
    @JvmField var deleteIntent: android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 1) as android.app.PendingIntent
    @JvmField var extras: android.os.Bundle = Stub.make("Landroid/os/Bundle;", 1) as android.os.Bundle
    @JvmField var flags: Int = 0
    @JvmField var fullScreenIntent: android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 1) as android.app.PendingIntent
    @JvmField var headsUpContentView: android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 1) as android.widget.RemoteViews
    @JvmField var icon: Int = 0
    @JvmField var iconLevel: Int = 0
    @JvmField var largeIcon: android.graphics.Bitmap = Stub.make("Landroid/graphics/Bitmap;", 1) as android.graphics.Bitmap
    @JvmField var ledARGB: Int = 0
    @JvmField var ledOffMS: Int = 0
    @JvmField var ledOnMS: Int = 0
    @JvmField var number: Int = 0
    @JvmField var priority: Int = 0
    @JvmField var publicVersion: android.app.Notification = Stub.make("Landroid/app/Notification;", 1) as android.app.Notification
    @JvmField var sound: android.net.Uri = Stub.make("Landroid/net/Uri;", 1) as android.net.Uri
    @JvmField var tickerText: CharSequence = Stub.make("Ljava/lang/CharSequence;", 1) as CharSequence
    @JvmField var vibrate: LongArray = Stub.make("[J", 1) as LongArray
    @JvmField var visibility: Int = 0
    @JvmField var `when`: Long = 0L
    open fun getAllowSystemGeneratedContextualActions(): Boolean = false
    open fun getBadgeIconType(): Int = 0
    open fun getBubbleMetadata(): android.app.Notification.BubbleMetadata = Stub.make("Landroid/app/Notification\$BubbleMetadata;", 2) as android.app.Notification.BubbleMetadata
    open fun getChannelId(): String = ""
    open fun getGroup(): String = ""
    open fun getGroupAlertBehavior(): Int = 0
    open fun getLargeIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
    open fun getLocusId(): android.content.LocusId = Stub.make("Landroid/content/LocusId;", 2) as android.content.LocusId
    open fun getSettingsText(): CharSequence = Stub.make("Ljava/lang/CharSequence;", 2) as CharSequence
    open fun getShortcutId(): String = ""
    open fun getSmallIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
    open fun getSortKey(): String = ""
    open fun getTimeoutAfter(): Long = 0L

    open class Action {
        constructor()
        @JvmField var actionIntent: android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 1) as android.app.PendingIntent
        @JvmField var icon: Int = 0
        @JvmField var title: CharSequence = Stub.make("Ljava/lang/CharSequence;", 1) as CharSequence
        open fun getAllowGeneratedReplies(): Boolean = false
        open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
        open fun getIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
        open fun getRemoteInputs(): Array<Any?> = Stub.make("[Landroid/app/RemoteInput;", 2) as Array<Any?>
        open fun getSemanticAction(): Int = 0
        open fun isAuthenticationRequired(): Boolean = false
        open fun isContextual(): Boolean = false

        open class Builder {
            constructor(i: Int, ljavalangcharsequence: CharSequence, landroidapppendingintent: android.app.PendingIntent)
            open fun addExtras(landroidosbundle: android.os.Bundle): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
            open fun addRemoteInput(landroidappremoteinput: android.app.RemoteInput): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
            open fun build(): android.app.Notification.Action = Stub.make("Landroid/app/Notification\$Action;", 2) as android.app.Notification.Action
            open fun setAllowGeneratedReplies(z: Boolean): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
            open fun setAuthenticationRequired(z: Boolean): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
            open fun setContextual(z: Boolean): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
            open fun setSemanticAction(i: Int): android.app.Notification.Action.Builder = Stub.make("Landroid/app/Notification\$Action\$Builder;", 2) as android.app.Notification.Action.Builder
        }
    }

    open class BigPictureStyle {
        constructor(landroidappnotificationbuilder: android.app.Notification.Builder)
        open fun bigLargeIcon(landroidgraphicsbitmap: android.graphics.Bitmap): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
        open fun bigPicture(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
        open fun setBigContentTitle(ljavalangcharsequence: CharSequence): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
        open fun setContentDescription(ljavalangcharsequence: CharSequence): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
        open fun setSummaryText(ljavalangcharsequence: CharSequence): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
        open fun showBigPictureWhenCollapsed(z: Boolean): android.app.Notification.BigPictureStyle = Stub.make("Landroid/app/Notification\$BigPictureStyle;", 2) as android.app.Notification.BigPictureStyle
    }

    open class BigTextStyle {
        constructor(landroidappnotificationbuilder: android.app.Notification.Builder)
        open fun bigText(ljavalangcharsequence: CharSequence): android.app.Notification.BigTextStyle = Stub.make("Landroid/app/Notification\$BigTextStyle;", 2) as android.app.Notification.BigTextStyle
        open fun setBigContentTitle(ljavalangcharsequence: CharSequence): android.app.Notification.BigTextStyle = Stub.make("Landroid/app/Notification\$BigTextStyle;", 2) as android.app.Notification.BigTextStyle
        open fun setSummaryText(ljavalangcharsequence: CharSequence): android.app.Notification.BigTextStyle = Stub.make("Landroid/app/Notification\$BigTextStyle;", 2) as android.app.Notification.BigTextStyle
    }

    open class BubbleMetadata {
        constructor()
        open fun getAutoExpandBubble(): Boolean = false
        open fun getDeleteIntent(): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 2) as android.app.PendingIntent
        open fun getDesiredHeight(): Int = 0
        open fun getDesiredHeightResId(): Int = 0
        open fun getIcon(): android.graphics.drawable.Icon = Stub.make("Landroid/graphics/drawable/Icon;", 2) as android.graphics.drawable.Icon
        open fun getIntent(): android.app.PendingIntent = Stub.make("Landroid/app/PendingIntent;", 2) as android.app.PendingIntent
        open fun getShortcutId(): String = ""
        open fun isNotificationSuppressed(): Boolean = false

        open class Builder {
            constructor()
            constructor(landroidapppendingintent: android.app.PendingIntent, landroidgraphicsdrawableicon: android.graphics.drawable.Icon)
            constructor(ljavalangstring: String)
            open fun build(): android.app.Notification.BubbleMetadata = Stub.make("Landroid/app/Notification\$BubbleMetadata;", 2) as android.app.Notification.BubbleMetadata
            open fun setAutoExpandBubble(z: Boolean): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setDeleteIntent(landroidapppendingintent: android.app.PendingIntent): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setDesiredHeight(i: Int): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setDesiredHeightResId(i: Int): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setIntent(landroidapppendingintent: android.app.PendingIntent): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
            open fun setSuppressNotification(z: Boolean): android.app.Notification.BubbleMetadata.Builder = Stub.make("Landroid/app/Notification\$BubbleMetadata\$Builder;", 2) as android.app.Notification.BubbleMetadata.Builder
        }
    }

    open class Builder {
        constructor(landroidcontentcontext: android.content.Context, ljavalangstring: String)
        open fun addAction(i: Int, ljavalangcharsequence: CharSequence, landroidapppendingintent: android.app.PendingIntent): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun addAction(landroidappnotificationaction: android.app.Notification.Action): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun addPerson(landroidappperson: android.app.Person): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun build(): android.app.Notification = Stub.make("Landroid/app/Notification;", 2) as android.app.Notification
        open fun createContentView(): android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 2) as android.widget.RemoteViews
        open fun createHeadsUpContentView(): android.widget.RemoteViews = Stub.make("Landroid/widget/RemoteViews;", 2) as android.widget.RemoteViews
        open fun setAllowSystemGeneratedContextualActions(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setAutoCancel(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setBadgeIconType(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setBubbleMetadata(landroidappnotificationbubblemetadata: android.app.Notification.BubbleMetadata): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setCategory(ljavalangstring: String): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setColor(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setColorized(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setContent(landroidwidgetremoteviews: android.widget.RemoteViews): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setContentInfo(ljavalangcharsequence: CharSequence): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setContentIntent(landroidapppendingintent: android.app.PendingIntent): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setContentText(ljavalangcharsequence: CharSequence): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setContentTitle(ljavalangcharsequence: CharSequence): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setCustomBigContentView(landroidwidgetremoteviews: android.widget.RemoteViews): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setCustomContentView(landroidwidgetremoteviews: android.widget.RemoteViews): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setCustomHeadsUpContentView(landroidwidgetremoteviews: android.widget.RemoteViews): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setDefaults(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setDeleteIntent(landroidapppendingintent: android.app.PendingIntent): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setExtras(landroidosbundle: android.os.Bundle): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setForegroundServiceBehavior(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setFullScreenIntent(landroidapppendingintent: android.app.PendingIntent, z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setGroup(ljavalangstring: String): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setGroupAlertBehavior(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setGroupSummary(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setLargeIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setLights(i: Int, i2: Int, i3: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setLocalOnly(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setLocusId(landroidcontentlocusid: android.content.LocusId): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setNumber(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setOngoing(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setOnlyAlertOnce(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setPriority(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setProgress(i: Int, i2: Int, z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setPublicVersion(landroidappnotification: android.app.Notification): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setRemoteInputHistory(ljavalangcharsequence: Array<Any?>): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSettingsText(ljavalangcharsequence: CharSequence): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setShortcutId(ljavalangstring: String): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setShowWhen(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSmallIcon(i: Int, i2: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSmallIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSortKey(ljavalangstring: String): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSound(landroidneturi: android.net.Uri): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSound(landroidneturi: android.net.Uri, landroidmediaaudioattributes: android.media.AudioAttributes): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setStyle(landroidappnotificationstyle: android.app.Notification.Style): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setSubText(ljavalangcharsequence: CharSequence): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setTicker(ljavalangcharsequence: CharSequence, landroidwidgetremoteviews: android.widget.RemoteViews): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setTimeoutAfter(j: Long): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setUsesChronometer(z: Boolean): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setVibrate(j: LongArray): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setVisibility(i: Int): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        open fun setWhen(j: Long): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 2) as android.app.Notification.Builder
        companion object {
            @JvmStatic fun recoverBuilder(landroidcontentcontext: android.content.Context, landroidappnotification: android.app.Notification): android.app.Notification.Builder = Stub.make("Landroid/app/Notification\$Builder;", 3) as android.app.Notification.Builder
        }
    }

    open class CallStyle {
        constructor()
        open fun setAnswerButtonColorHint(i: Int): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 2) as android.app.Notification.CallStyle
        open fun setBuilder(landroidappnotificationbuilder: android.app.Notification.Builder): Unit { }
        open fun setDeclineButtonColorHint(i: Int): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 2) as android.app.Notification.CallStyle
        open fun setIsVideo(z: Boolean): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 2) as android.app.Notification.CallStyle
        open fun setVerificationIcon(landroidgraphicsdrawableicon: android.graphics.drawable.Icon): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 2) as android.app.Notification.CallStyle
        open fun setVerificationText(ljavalangcharsequence: CharSequence): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 2) as android.app.Notification.CallStyle
        companion object {
            @JvmStatic fun forIncomingCall(landroidappperson: android.app.Person, landroidapppendingintent: android.app.PendingIntent, landroidapppendingintent2: android.app.PendingIntent): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 3) as android.app.Notification.CallStyle
            @JvmStatic fun forOngoingCall(landroidappperson: android.app.Person, landroidapppendingintent: android.app.PendingIntent): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 3) as android.app.Notification.CallStyle
            @JvmStatic fun forScreeningCall(landroidappperson: android.app.Person, landroidapppendingintent: android.app.PendingIntent, landroidapppendingintent2: android.app.PendingIntent): android.app.Notification.CallStyle = Stub.make("Landroid/app/Notification\$CallStyle;", 3) as android.app.Notification.CallStyle
        }
    }

    open class DecoratedCustomViewStyle {
        constructor()
    }

    open class InboxStyle {
        constructor(landroidappnotificationbuilder: android.app.Notification.Builder)
        open fun addLine(ljavalangcharsequence: CharSequence): android.app.Notification.InboxStyle = Stub.make("Landroid/app/Notification\$InboxStyle;", 2) as android.app.Notification.InboxStyle
        open fun setBigContentTitle(ljavalangcharsequence: CharSequence): android.app.Notification.InboxStyle = Stub.make("Landroid/app/Notification\$InboxStyle;", 2) as android.app.Notification.InboxStyle
        open fun setSummaryText(ljavalangcharsequence: CharSequence): android.app.Notification.InboxStyle = Stub.make("Landroid/app/Notification\$InboxStyle;", 2) as android.app.Notification.InboxStyle
    }

    open class MessagingStyle {
        constructor(landroidappperson: android.app.Person)
        open fun addHistoricMessage(landroidappnotificationmessagingstylemessage: android.app.Notification.MessagingStyle.Message): android.app.Notification.MessagingStyle = Stub.make("Landroid/app/Notification\$MessagingStyle;", 2) as android.app.Notification.MessagingStyle
        open fun addMessage(landroidappnotificationmessagingstylemessage: android.app.Notification.MessagingStyle.Message): android.app.Notification.MessagingStyle = Stub.make("Landroid/app/Notification\$MessagingStyle;", 2) as android.app.Notification.MessagingStyle
        open fun setConversationTitle(ljavalangcharsequence: CharSequence): android.app.Notification.MessagingStyle = Stub.make("Landroid/app/Notification\$MessagingStyle;", 2) as android.app.Notification.MessagingStyle
        open fun setGroupConversation(z: Boolean): android.app.Notification.MessagingStyle = Stub.make("Landroid/app/Notification\$MessagingStyle;", 2) as android.app.Notification.MessagingStyle

        open class Message {
            constructor(ljavalangcharsequence: CharSequence, j: Long, landroidappperson: android.app.Person)
            open fun setData(ljavalangstring: String, landroidneturi: android.net.Uri): android.app.Notification.MessagingStyle.Message = Stub.make("Landroid/app/Notification\$MessagingStyle\$Message;", 2) as android.app.Notification.MessagingStyle.Message
        }
    }

    open class Style {
        constructor()
        open fun setBuilder(landroidappnotificationbuilder: android.app.Notification.Builder): Unit { }
    }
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

open class NotificationManager {
    constructor()
    open fun areNotificationsEnabled(): Boolean = false
    open fun canUseFullScreenIntent(): Boolean = false
    open fun cancel(ljavalangstring: String, i: Int): Unit { }
    open fun cancelAll(): Unit { }
    open fun createNotificationChannel(landroidappnotificationchannel: android.app.NotificationChannel): Unit { }
    open fun createNotificationChannelGroup(landroidappnotificationchannelgroup: android.app.NotificationChannelGroup): Unit { }
    open fun createNotificationChannelGroups(ljavautillist: MutableList<Any?>): Unit { }
    open fun createNotificationChannels(ljavautillist: MutableList<Any?>): Unit { }
    open fun deleteNotificationChannel(ljavalangstring: String): Unit { }
    open fun deleteNotificationChannelGroup(ljavalangstring: String): Unit { }
    open fun getActiveNotifications(): Array<Any?> = Stub.make("[Landroid/service/notification/StatusBarNotification;", 2) as Array<Any?>
    open fun getCurrentInterruptionFilter(): Int = 0
    open fun getImportance(): Int = 0
    open fun getNotificationChannel(ljavalangstring: String): android.app.NotificationChannel = Stub.make("Landroid/app/NotificationChannel;", 2) as android.app.NotificationChannel
    open fun getNotificationChannel(ljavalangstring: String, ljavalangstring2: String): android.app.NotificationChannel = Stub.make("Landroid/app/NotificationChannel;", 2) as android.app.NotificationChannel
    open fun getNotificationChannelGroup(ljavalangstring: String): android.app.NotificationChannelGroup = Stub.make("Landroid/app/NotificationChannelGroup;", 2) as android.app.NotificationChannelGroup
    open fun getNotificationChannelGroups(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun getNotificationChannels(): MutableList<Any?> = Stub.make("Ljava/util/List;", 2) as MutableList<Any?>
    open fun notify(ljavalangstring: String, i: Int, landroidappnotification: android.app.Notification): Unit { }
}

open class PendingIntent {
    constructor()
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

open class Service {
    constructor()
    open fun onCreate(): Unit { }
    open fun onDestroy(): Unit { }
    open fun startForeground(i: Int, landroidappnotification: android.app.Notification, i2: Int): Unit { }
    open fun stopForeground(i: Int): Unit { }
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
