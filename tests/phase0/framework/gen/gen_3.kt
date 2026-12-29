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
    private var exactAlarmsAllowed: Boolean = true
    internal val scheduled = java.util.ArrayList<AlarmEntry>()
    class AlarmEntry(val type: Int, val triggerAtMillis: Long, val intervalMillis: Long, val operation: android.app.PendingIntent?)
    constructor()
    open fun canScheduleExactAlarms(): Boolean = exactAlarmsAllowed
    open fun setAlarmClock(info: android.app.AlarmManager.AlarmClockInfo?, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(0, 0L, 0L, operation)) }
    open fun setAndAllowWhileIdle(type: Int, triggerAtMillis: Long, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(type, triggerAtMillis, 0L, operation)) }
    open fun setExact(type: Int, triggerAtMillis: Long, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(type, triggerAtMillis, 0L, operation)) }
    open fun set(interval: Int, triggerAtMillis: Long, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(interval, triggerAtMillis, 0L, operation)) }
    open fun setExactAndAllowWhileIdle(type: Int, triggerAtMillis: Long, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(type, triggerAtMillis, 0L, operation)) }
    open fun setInexactRepeating(interval: Int, triggerAtMillis: Long, intervalMillis: Long, operation: android.app.PendingIntent?) { scheduled.add(AlarmEntry(interval, triggerAtMillis, intervalMillis, operation)) }
    open fun cancel(operation: android.app.PendingIntent?) { scheduled.removeAll { it.operation === operation } }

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
    private val opResults = java.util.HashMap<String, Int>()
    private val activeOps = java.util.HashSet<String>()
    constructor()
    open fun setOpResult(op: String, result: Int) { opResults[op] = result }
    private fun resultFor(op: String?): Int = opResults[op ?: ""] ?: MODE_ALLOWED
    open fun checkOpNoThrow(op: String, uid: Int, packageName: String): Int = resultFor(op)
    open fun unsafeCheckOpNoThrow(op: String?, uid: Int, packageName: String?): Int = resultFor(op)
    open fun checkOp(op: String?, uid: Int, packageName: String?): Int = resultFor(op)
    open fun startOpNoThrow(op: String?, uid: Int, packageName: String?): Int { if (op != null) activeOps.add(op); return resultFor(op) }
    open fun finishOp(op: String?, uid: Int, packageName: String?) { if (op != null) activeOps.remove(op) }
    open fun isOpAllowed(op: String?): Boolean = resultFor(op) == MODE_ALLOWED
    open fun noteOp(op: String, uid: Int, packageName: String): Int = resultFor(op)
    open fun noteOpNoThrow(op: String, uid: Int, packageName: String): Int = resultFor(op)
    open fun noteProxyOp(op: String, packageName: String?): Int = resultFor(op)
    open fun noteProxyOpNoThrow(op: String, packageName: String?): Int = resultFor(op)
    companion object {
        const val MODE_ALLOWED: Int = 0
        const val MODE_IGNORED: Int = 1
        const val MODE_ERRORED: Int = 2
        const val MODE_DEFAULT: Int = 3
        @JvmStatic fun permissionToOp(permission: String): String = "android:" + permission
    }
}

open class Dialog : android.view.Window.Callback {
    open fun onContentChanged() { contentChangedCount += 1 }
    internal var contextValue: android.content.Context? = null
    internal var windowValue: android.view.Window = android.view.Window()
    internal var contentView: android.view.View? = null
    internal var showing: Boolean = false
    private var cancelableValue: Boolean = true
    private var canceledOnTouchOutsideValue: Boolean = true
    private var titleValue: CharSequence? = null
    private var contentChangedCount: Int = 0
    private var backPressedCount: Int = 0
    private var startCount: Int = 0
    private var stopCount: Int = 0
    constructor() { windowValue.setCallback(this); windowValue.prepareContentRoot() }
    constructor(context: android.content.Context?, themeResId: Int) { contextValue = context; windowValue.setCallback(this); windowValue.attachContext(context); windowValue.prepareContentRoot() }
    constructor(context: android.content.Context?) { contextValue = context; windowValue.setCallback(this); windowValue.attachContext(context); windowValue.prepareContentRoot() }
    constructor(context: android.content.Context?, cancelable: Boolean, cancelListener: android.content.DialogInterface.OnCancelListener?) { contextValue = context; windowValue.setCallback(this); windowValue.attachContext(context); windowValue.prepareContentRoot() }
    open fun addContentView(view: android.view.View?, params: android.view.ViewGroup.LayoutParams?) { if (view != null) { try { windowValue.getDecorViewGroup().addView(view) } catch (e: Throwable) { } } }
    open fun getWindow(): android.view.Window = windowValue
    open fun getContext(): android.content.Context? = contextValue
    open fun onBackPressed(): Unit { backPressedCount += 1 }
    open fun onCreate(savedInstanceState: android.os.Bundle?) { contentChangedCount += 1 }
    open fun onSaveInstanceState(): android.os.Bundle = android.os.Bundle()
    open fun onStart(): Unit { startCount += 1 }
    open fun onStop(): Unit { stopCount += 1 }
    open fun requireViewById(i: Int): android.view.View? = contentView?.findViewById<android.view.View>(i)
    open fun findViewById(i: Int): android.view.View? = contentView?.findViewById<android.view.View>(i) ?: windowValue.findViewById(i)
    open fun setContentView(i: Int) {
        val ctx = contextValue ?: return
        val v = try { android.view.LayoutInflater(ctx).inflate(i, null) } catch (e: Throwable) { null }
        if (v != null) setContentView(v)
    }
    open fun setContentView(view: android.view.View?) {
        contentView = view
        if (view != null) {
            try { windowValue.setContentView(view) } catch (e: Throwable) { }
        }
    }
    open fun setContentView(view: android.view.View?, params: android.view.ViewGroup.LayoutParams?) { setContentView(view) }
    private var onDismissListener: Any? = null
    private var onCancelListener: Any? = null
    private var onShowListener: Any? = null
    open fun show() {
        if (!showing) {
            showing = true; onCreate(null); onStart()
            val l = onShowListener
            if (l != null) { try { l.javaClass.getMethod("onShow", android.content.DialogInterface::class.java).invoke(l, this) } catch (e: Throwable) { } }
        }
    }
    open fun hide() { showing = false; onStop() }
    open fun dismiss() {
        if (showing) {
            showing = false; onStop()
            val l = onDismissListener
            if (l != null) { try { l.javaClass.getMethod("onDismiss", android.content.DialogInterface::class.java).invoke(l, this) } catch (e: Throwable) { } }
        }
    }
    open fun cancel() { val l = onCancelListener; if (l != null) { try { l.javaClass.getMethod("onCancel", android.content.DialogInterface::class.java).invoke(l, this) } catch (e: Throwable) { } }; dismiss() }
    open fun setOnDismissListener(l: Any?) { onDismissListener = l }
    open fun setOnCancelListener(l: Any?) { onCancelListener = l }
    open fun setOnShowListener(l: Any?) { onShowListener = l }
    internal fun getOnShowListener(): Any? = onShowListener
    open fun isShowing(): Boolean = showing
    open fun getOnBackInvokedDispatcher(): android.window.OnBackInvokedDispatcher = android.window.OnBackInvokedDispatcher()
    private var ownerActivityValue: android.app.Activity? = null
    open fun setOwnerActivity(activity: android.app.Activity?) { ownerActivityValue = activity }
    open fun getOwnerActivity(): android.app.Activity? = ownerActivityValue
    open fun setCancelable(b: Boolean) { cancelableValue = b }
    open fun setCanceledOnTouchOutside(b: Boolean) { canceledOnTouchOutsideValue = b }
    open fun setTitle(t: CharSequence?) { titleValue = t; windowValue.setTitle(t) }
    open fun setTitle(i: Int) { titleValue = contextValue?.resources?.getText(i); windowValue.setTitle(titleValue) }
}

open class DownloadManager {
    constructor()
}

open class Fragment {
    private var argumentsValue: android.os.Bundle? = null
    open fun setArguments(args: android.os.Bundle?) { argumentsValue = args }
    open fun getArguments(): android.os.Bundle? = argumentsValue
    internal var activityValue: android.app.Activity? = null
    internal var viewValue: android.view.View? = null
    internal var tagValue: String? = null
    internal var managerValue: android.app.FragmentManager? = null
    internal var visibleValue: Boolean = false
    internal var created: Boolean = false
    internal var started: Boolean = false
    internal var resumed: Boolean = false
    internal var containerId: Int = 0
    constructor()
    internal var lifecycleEvents: ArrayList<String> = ArrayList()
    open fun onAttach(activity: android.app.Activity?) { activityValue = activity; lifecycleEvents.add("attach") }
    open fun onDetach() { lifecycleEvents.add("detach") }
    open fun onCreate(savedInstanceState: android.os.Bundle?) { created = true; lifecycleEvents.add("create") }
    open fun onCreateView(inflater: android.view.LayoutInflater, container: android.view.ViewGroup?, savedInstanceState: android.os.Bundle?): android.view.View? = null
    open fun onViewCreated(view: android.view.View, savedInstanceState: android.os.Bundle?) { lifecycleEvents.add("viewCreated") }
    open fun onActivityCreated(savedInstanceState: android.os.Bundle?) { lifecycleEvents.add("activityCreated") }
    open fun onStart() { started = true; lifecycleEvents.add("start") }
    open fun onResume() { resumed = true; lifecycleEvents.add("resume") }
    open fun onPause() { resumed = false; lifecycleEvents.add("pause") }
    open fun onStop() { started = false; lifecycleEvents.add("stop") }
    open fun onDestroyView() { lifecycleEvents.add("destroyView") }
    open fun onDestroy() { created = false; lifecycleEvents.add("destroy") }
    open fun onSaveInstanceState(outState: android.os.Bundle) { lifecycleEvents.add("saveState") }
    open fun getActivity(): android.app.Activity? = activityValue
    open fun getView(): android.view.View? = viewValue
    open fun getTag(): String? = tagValue
    open fun getFragmentManager(): android.app.FragmentManager? = managerValue
    open fun isVisible(): Boolean = visibleValue
    open fun isAdded(): Boolean = activityValue != null
    open fun getResources(): android.content.res.Resources = activityValue!!.resources
    open fun getString(resId: Int): String = activityValue?.resources?.getString(resId) ?: ""
    open fun getString(resId: Int, vararg args: Any?): String = activityValue?.resources?.getString(resId, *args) ?: ""
    open fun getText(resId: Int): CharSequence = activityValue?.resources?.getText(resId) ?: ""
    open fun startActivity(intent: android.content.Intent) { activityValue?.startActivity(intent) }
    open fun startActivityForResult(intent: android.content.Intent, requestCode: Int) { activityValue?.startActivity(intent) }
    open fun requireActivity(): android.app.Activity = activityValue!!
    open fun requireView(): android.view.View = viewValue!!
    open fun requireContext(): android.content.Context = activityValue!!
}

open class FragmentManager {
    internal var activityValue: android.app.Activity? = null
    internal val fragments: ArrayList<android.app.Fragment> = ArrayList()
    internal val tags: HashMap<String, android.app.Fragment> = HashMap()
    internal val byId: HashMap<Int, android.app.Fragment> = HashMap()
    constructor()
    constructor(activity: android.app.Activity?) { activityValue = activity }
    open fun beginTransaction(): android.app.FragmentTransaction = android.app.FragmentTransaction(this)
    open fun executePendingTransactions(): Boolean = true
    open fun findFragmentByTag(tag: String?): android.app.Fragment? = tags.get(tag)
    open fun findFragmentById(id: Int): android.app.Fragment? = byId.get(id) ?: fragments.firstOrNull { it.viewValue?.getId() == id }
    open fun getFragments(): MutableList<android.app.Fragment> = fragments
    open fun getFragmentCount(): Int = fragments.size
    private val lifecycleCallbacks: ArrayList<Any?> = ArrayList()
    open fun registerFragmentLifecycleCallbacks(cb: FragmentLifecycleCallbacks?, recursive: Boolean) { if (cb != null) lifecycleCallbacks.add(cb) }
    open fun unregisterFragmentLifecycleCallbacks(cb: FragmentLifecycleCallbacks?) { lifecycleCallbacks.remove(cb) }
    private val backStackListeners = java.util.ArrayList<Any?>()
    private var backStackCount: Int = 0
    private var stateSaved: Boolean = false
    private val savedFragmentKeys = java.util.HashMap<String, android.app.Fragment>()
    open fun addOnBackStackChangedListener(l: Any?) { if (l != null && !backStackListeners.contains(l)) backStackListeners.add(l) }
    open fun removeOnBackStackChangedListener(l: Any?) { backStackListeners.remove(l) }
    open fun popBackStack(): Boolean { if (backStackCount <= 0) return false; backStackCount -= 1; return true }
    open fun popBackStackImmediate(): Boolean = popBackStack()
    open fun getBackStackEntryCount(): Int = backStackCount
    open fun isStateSaved(): Boolean = stateSaved
    open fun putFragment(b: android.os.Bundle, key: String, fragment: android.app.Fragment) { savedFragmentKeys[key] = fragment }
    open fun getFragment(b: android.os.Bundle, key: String): android.app.Fragment? = savedFragmentKeys[key]
    internal fun add(f: android.app.Fragment, tag: String?, containerId: Int) {
        f.managerValue = this
        f.activityValue = activityValue
        f.tagValue = tag
        f.containerId = containerId
        if (tag != null) tags.put(tag, f)
        byId.put(containerId, f)
        if (!fragments.contains(f)) fragments.add(f)
    }
    internal fun remove(f: android.app.Fragment) {
        if (f.resumed) { f.resumed = false; f.onPause() }
        if (f.started) { f.started = false; f.onStop() }
        val v = f.viewValue
        if (v != null) {
            val p = v.getParent()
            if (p is android.view.ViewGroup) p.removeView(v)
            f.viewValue = null
            f.onDestroyView()
        }
        if (f.created) { f.created = false; f.onDestroy() }
        f.onDetach()
        fragments.remove(f)
        if (f.tagValue != null) tags.remove(f.tagValue)
    }

    open class FragmentLifecycleCallbacks {
        constructor()
        open fun onFragmentPreAttached(fm: FragmentManager, f: android.app.Fragment, context: android.content.Context?) { }
        open fun onFragmentAttached(fm: FragmentManager, f: android.app.Fragment, context: android.content.Context?) { }
        open fun onFragmentPreCreated(fm: FragmentManager, f: android.app.Fragment, savedInstanceState: android.os.Bundle?) { }
        open fun onFragmentCreated(fm: FragmentManager, f: android.app.Fragment, savedInstanceState: android.os.Bundle?) { }
        open fun onFragmentActivityCreated(fm: FragmentManager, f: android.app.Fragment, savedInstanceState: android.os.Bundle?) { }
        open fun onFragmentViewCreated(fm: FragmentManager, f: android.app.Fragment, v: android.view.View, savedInstanceState: android.os.Bundle?) { }
        open fun onFragmentStarted(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentResumed(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentPaused(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentStopped(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentSaveInstanceState(fm: FragmentManager, f: android.app.Fragment, outState: android.os.Bundle) { }
        open fun onFragmentViewDestroyed(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentDestroyed(fm: FragmentManager, f: android.app.Fragment) { }
        open fun onFragmentDetached(fm: FragmentManager, f: android.app.Fragment) { }
    }
}

open class FragmentTransaction {
    internal val manager: android.app.FragmentManager
    internal val ops: ArrayList<() -> Unit> = ArrayList()
    constructor(manager: android.app.FragmentManager) { this.manager = manager }
    constructor() : this(android.app.FragmentManager())
    open fun add(fragment: android.app.Fragment?, tag: String?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { attachFragment(fragment, tag, 0) }
        return this
    }
    open fun add(containerId: Int, fragment: android.app.Fragment?, tag: String?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { attachFragment(fragment, tag, containerId) }
        return this
    }
    open fun replace(containerId: Int, fragment: android.app.Fragment?, tag: String?): android.app.FragmentTransaction {
        if (fragment != null) ops.add {
            manager.byId.get(containerId)?.let { manager.remove(it) }
            attachFragment(fragment, tag, containerId)
        }
        return this
    }
    open fun replace(containerId: Int, fragment: android.app.Fragment?): android.app.FragmentTransaction = replace(containerId, fragment, null)
    open fun remove(fragment: android.app.Fragment?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { manager.remove(fragment) }
        return this
    }
    open fun hide(fragment: android.app.Fragment?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { fragment.visibleValue = false; fragment.viewValue?.setVisibility(8) }
        return this
    }
    open fun show(fragment: android.app.Fragment?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { fragment.visibleValue = true; fragment.viewValue?.setVisibility(0) }
        return this
    }
    open fun detach(fragment: android.app.Fragment?): android.app.FragmentTransaction = remove(fragment)
    open fun attach(fragment: android.app.Fragment?): android.app.FragmentTransaction {
        if (fragment != null) ops.add { attachFragment(fragment, fragment.tagValue, fragment.containerId) }
        return this
    }
    open fun addToBackStack(name: String?): android.app.FragmentTransaction = this
    open fun setCustomAnimations(a: Int, b: Int): android.app.FragmentTransaction = this
    open fun setTransition(t: Int): android.app.FragmentTransaction = this
    open fun setReorderingAllowed(b: Boolean): android.app.FragmentTransaction = this
    open fun commit(): Int { for (op in ops) op(); ops.clear(); return 0 }
    open fun commitAllowingStateLoss(): Int = commit()
    open fun commitNow() { commit() }
    open fun commitNowAllowingStateLoss() { commit() }
    open fun isEmpty(): Boolean = ops.isEmpty()

    private fun attachFragment(fragment: android.app.Fragment, tag: String?, containerId: Int) {
        val activity = manager.activityValue
        val ctx = activity as? android.content.Context
        val container = resolveContainer(activity, containerId)
        manager.add(fragment, tag, containerId)
        if (!fragment.created) {
            fragment.created = true
            fragment.onAttach(activity)
            fragment.onCreate(null)
        }
        var v = fragment.viewValue
        if (v == null && container != null && ctx != null) {
            val inflater = android.view.LayoutInflater(ctx)
            v = fragment.onCreateView(inflater, container, null)
            if (v != null) {
                fragment.viewValue = v
                if (v.getParent() != null) (v.getParent() as android.view.ViewGroup).removeView(v)
                container.addView(v)
                fragment.onViewCreated(v, null)
            }
        }
        if (activity != null && !activity.createdDone) {
            activity.pendingFragmentStarts.add {
                if (!fragment.started) {
                    fragment.onActivityCreated(null)
                    fragment.started = true
                    fragment.onStart()
                }
                if (!fragment.resumed) {
                    fragment.resumed = true
                    fragment.onResume()
                }
                fragment.visibleValue = true
            }
            return
        }
        if (!fragment.started) {
            fragment.onActivityCreated(null)
            fragment.started = true
            fragment.onStart()
        }
        if (!fragment.resumed) {
            fragment.resumed = true
            fragment.onResume()
        }
        fragment.visibleValue = true
    }

    private fun resolveContainer(activity: android.app.Activity?, containerId: Int): android.view.ViewGroup? {
        if (activity == null) return null
        // A fragment added without a container id hosts its view in a detached
        // container (so onCreateView runs) without replacing the activity's
        // content view; the app decides where the returned view goes.
        if (containerId == 0) return try { activity.detachedFragmentContainer() } catch (e: Throwable) { null }
        val v = try { activity.findViewById<android.view.View>(containerId) } catch (e: Throwable) { null }
        if (v is android.view.ViewGroup) return v
        return try { activity.ensureFragmentContainer() } catch (e: Throwable) { null }
    }
}

open class GrammaticalInflectionManager {
    constructor()
    open fun getApplicationGrammaticalGender(): Int = 0
    open fun setRequestedApplicationGrammaticalGender(i: Int): Unit { }
}

open class KeyguardManager {
    private var lockedValue: Boolean = false
    private var secureValue: Boolean = false
    private var deviceLockedValue: Boolean = false
    private var deviceSecureValue: Boolean = false
    constructor()
    open fun setLocked(v: Boolean) { lockedValue = v; deviceLockedValue = v }
    open fun setSecure(v: Boolean) { secureValue = v; deviceSecureValue = v }
    open fun isKeyguardLocked(): Boolean = lockedValue
    open fun isKeyguardSecure(): Boolean = secureValue
    open fun inKeyguardRestrictedInputMode(): Boolean = lockedValue
    open fun isDeviceLocked(): Boolean = deviceLockedValue
    open fun isDeviceSecure(): Boolean = deviceSecureValue
    open fun newKeyguardLock(tag: String?): Any? = Any()
}

open class LocaleManager {
    constructor()
    open fun getApplicationLocales(): android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 2) as android.os.LocaleList
    open fun getSystemLocales(): android.os.LocaleList = Stub.make("Landroid/os/LocaleList;", 2) as android.os.LocaleList
}

open class NotificationChannel {
    private var idValue: String = ""
    private var nameValue: CharSequence = ""
    private var importanceValue: Int = 0
    private var lockscreenVisibilityValue: Int = 0
    private var allowBubblesValue: Boolean = false
    constructor(id: String?, name: CharSequence?, importance: Int) { idValue = id ?: ""; nameValue = name ?: ""; importanceValue = importance }
    open fun canBubble(): Boolean = allowBubblesValue
    private var bypassDndValue: Boolean = false
    private var conversationIdValue: String = ""
    private var parentChannelIdValue: String = ""
    private var importantConversationValue: Boolean = false
    open fun canBypassDnd(): Boolean = bypassDndValue
    private var lightsValue: Boolean = false
    private var vibrationValue: Boolean = false
    private var showBadgeValue: Boolean = true
    private var lightColorValue: Int = 0
    private var vibrationPatternValue: LongArray? = null
    private var soundValue: android.net.Uri? = null
    open fun enableLights(z: Boolean): Unit { lightsValue = z }
    open fun enableVibration(z: Boolean): Unit { vibrationValue = z }
    open fun shouldShowLights(): Boolean = lightsValue
    open fun shouldVibrate(): Boolean = vibrationValue
    open fun canShowBadge(): Boolean = showBadgeValue
    open fun getLightColor(): Int = lightColorValue
    open fun getSound(): android.net.Uri? = soundValue
    open fun getVibrationPattern(): LongArray? = vibrationPatternValue
    open fun getAudioAttributes(): android.media.AudioAttributes = Stub.make("Landroid/media/AudioAttributes;", 2) as android.media.AudioAttributes
    open fun getConversationId(): String = conversationIdValue
    private var descriptionValue: String = ""
    private var groupValue: String? = null
    open fun getDescription(): String = descriptionValue
    open fun getGroup(): String = groupValue ?: ""
    open fun getId(): String = idValue
    open fun getImportance(): Int = importanceValue
    open fun getLockscreenVisibility(): Int = lockscreenVisibilityValue
    open fun getName(): CharSequence = nameValue
    open fun getParentChannelId(): String = parentChannelIdValue
    open fun isImportantConversation(): Boolean = importantConversationValue
    open fun setConversationId(parentChannelId: String?, conversationId: String?) { parentChannelIdValue = parentChannelId ?: ""; conversationIdValue = conversationId ?: "" }
    open fun setDescription(ljavalangstring: String): Unit { descriptionValue = ljavalangstring ?: "" }
    open fun setGroup(ljavalangstring: String): Unit { groupValue = ljavalangstring }
    open fun setLightColor(i: Int): Unit { lightColorValue = i }
    open fun setShowBadge(z: Boolean): Unit { showBadgeValue = z }
    open fun setAllowBubbles(allow: Boolean): Unit { allowBubblesValue = allow }
    open fun setLockscreenVisibility(visibility: Int): Unit { lockscreenVisibilityValue = visibility }
    open fun setSound(landroidneturi: android.net.Uri, landroidmediaaudioattributes: android.media.AudioAttributes): Unit { soundValue = landroidneturi }
    open fun setVibrationPattern(j: LongArray): Unit { vibrationPatternValue = j }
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
        open fun setActions(actions: MutableList<Any?>?): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
        open fun setAspectRatio(aspectRatio: android.util.Rational?): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
        open fun setAutoEnterEnabled(enabled: Boolean): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
        open fun setSeamlessResizeEnabled(enabled: Boolean): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
        open fun setCloseAction(closeAction: Any?): android.app.PictureInPictureParams.Builder = Stub.make("Landroid/app/PictureInPictureParams\$Builder;", 2) as android.app.PictureInPictureParams.Builder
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

open class ComponentCaller {
    constructor()
    open fun getUid(): Int = 0
    open fun getPackage(): String = ""
    open fun checkContentUriPermission(uri: android.net.Uri?, modeFlags: Int): Int = 0
    override fun equals(other: Any?): Boolean = other is ComponentCaller
    override fun hashCode(): Int = 0
    override fun toString(): String = "ComponentCaller"
}

