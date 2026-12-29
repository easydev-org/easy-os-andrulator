package android.app

import andru.stub.Stub

open class ActionBar {
    constructor()
}

open class ActivityOptions {
    constructor()
    open fun getLaunchBounds(): android.graphics.Rect? = launchBoundsValue
    private var usageTimeReport: android.app.PendingIntent? = null
    private var launchBoundsValue: android.graphics.Rect? = null
    open fun requestUsageTimeReport(pendingIntent: android.app.PendingIntent?) { usageTimeReport = pendingIntent }
    fun getUsageTimeReport(): android.app.PendingIntent? = usageTimeReport
    private var shareIdentity: Boolean = true
    private var bundleValue: android.os.Bundle = android.os.Bundle()
    open fun setLaunchBounds(rect: android.graphics.Rect?): android.app.ActivityOptions { launchBoundsValue = rect; return this }
    open fun setShareIdentityEnabled(z: Boolean): android.app.ActivityOptions { shareIdentity = z; return this }
    open fun toBundle(): android.os.Bundle = bundleValue
    open fun update(other: android.app.ActivityOptions?) { if (other != null) { launchBoundsValue = other.launchBoundsValue; shareIdentity = other.shareIdentity; usageTimeReport = other.usageTimeReport } }
    companion object {
        @JvmStatic fun makeBasic(): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeClipRevealAnimation(view: android.view.View?, i: Int, i2: Int, i3: Int, i4: Int): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeCustomAnimation(context: android.content.Context?, i: Int, i2: Int): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeScaleUpAnimation(view: android.view.View?, i: Int, i2: Int, i3: Int, i4: Int): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeSceneTransitionAnimation(activity: android.app.Activity?, view: android.view.View?, name: String?): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeSceneTransitionAnimation(activity: android.app.Activity?, pairs: Array<Any?>?): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeTaskLaunchBehind(): android.app.ActivityOptions = ActivityOptions()
        @JvmStatic fun makeThumbnailScaleUpAnimation(view: android.view.View?, bitmap: android.graphics.Bitmap?, i: Int, i2: Int): android.app.ActivityOptions = ActivityOptions()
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
    private var genderValue: Int = 0
    private var requestedGender: Int = 0
    constructor()
    open fun getApplicationGrammaticalGender(): Int = genderValue
    open fun setRequestedApplicationGrammaticalGender(i: Int) { requestedGender = i }
    fun getRequestedApplicationGrammaticalGender(): Int = requestedGender
    fun setApplicationGrammaticalGender(g: Int) { genderValue = g }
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
    private var idValue: String = ""
    private var nameValue: CharSequence = ""
    private var descriptionValue: String? = null
    private var blockedValue: Boolean = false
    private val channels: MutableList<Any?> = ArrayList()
    constructor(id: String, name: CharSequence) { idValue = id; nameValue = name }
    open fun getChannels(): MutableList<Any?> = channels
    open fun getDescription(): String? = descriptionValue
    open fun getId(): String = idValue
    open fun getName(): CharSequence = nameValue
    open fun isBlocked(): Boolean = blockedValue
    open fun setBlocked(b: Boolean) { blockedValue = b }
    open fun setDescription(description: String?) { descriptionValue = description }
}

open class PendingIntent {
    private var canceled: Boolean = false
    private var intentValue: android.content.Intent? = null
    private var requestCode: Int = 0
    private var flagsValue: Int = 0
    private var senderValue: android.content.IntentSender? = null
    private var sendCount: Int = 0
    private var lastSendCode: Int = 0
    private var lastSendIntent: android.content.Intent? = null
    private var lastOnFinished: OnFinished? = null
    private var lastHandler: android.os.Handler? = null
    private var lastResultData: String? = null
    private var lastResultExtras: android.os.Bundle? = null
    constructor()
    internal constructor(intent: android.content.Intent?, requestCode: Int, flags: Int) {
        intentValue = intent; this.requestCode = requestCode; flagsValue = flags
    }
    open fun cancel() { canceled = true }
    fun isCanceled(): Boolean = canceled
    open fun getIntentSender(): android.content.IntentSender { var s = senderValue; if (s == null) { s = android.content.IntentSender(); senderValue = s }; return s }
    open fun getIntent(): android.content.Intent? = intentValue
    fun getRequestCode(): Int = requestCode
    open fun send(code: Int, onFinished: OnFinished?, handler: android.os.Handler?) {
        sendCount++; lastSendCode = code; lastOnFinished = onFinished; lastHandler = handler
        if (!canceled) { try { onFinished?.onSendFinished(this, intentValue, 0, null, null) } catch (e: Throwable) { } }
    }
    open fun send(context: android.content.Context?, code: Int, intent: android.content.Intent?, onFinished: OnFinished?, handler: android.os.Handler?, requiredPermission: String?, options: android.os.Bundle?) {
        sendCount++; lastSendCode = code; lastSendIntent = intent; lastOnFinished = onFinished; lastHandler = handler
        lastResultExtras = options
        if (!canceled) { try { onFinished?.onSendFinished(this, intent, 0, null, options) } catch (e: Throwable) { } }
    }
    fun getSendCount(): Int = sendCount
    fun getLastSendCode(): Int = lastSendCode
    fun getLastSendIntent(): android.content.Intent? = lastSendIntent
    fun getLastOnFinished(): OnFinished? = lastOnFinished
    fun getLastHandler(): android.os.Handler? = lastHandler
    companion object {
        @JvmStatic fun getActivities(context: android.content.Context?, requestCode: Int, intents: Array<android.content.Intent>?, flags: Int): android.app.PendingIntent = PendingIntent(intents?.firstOrNull(), requestCode, flags)
        @JvmStatic fun getActivities(context: android.content.Context?, requestCode: Int, intents: Array<android.content.Intent>?, flags: Int, options: android.os.Bundle?): android.app.PendingIntent = PendingIntent(intents?.firstOrNull(), requestCode, flags)
        @JvmStatic fun getActivity(context: android.content.Context?, requestCode: Int, intent: android.content.Intent?, flags: Int): android.app.PendingIntent = PendingIntent(intent, requestCode, flags)
        @JvmStatic fun getActivity(context: android.content.Context?, requestCode: Int, intent: android.content.Intent?, flags: Int, options: android.os.Bundle?): android.app.PendingIntent = PendingIntent(intent, requestCode, flags)
        @JvmStatic fun getBroadcast(context: android.content.Context?, requestCode: Int, intent: android.content.Intent?, flags: Int): android.app.PendingIntent = PendingIntent(intent, requestCode, flags)
        @JvmStatic fun getForegroundService(context: android.content.Context?, requestCode: Int, intent: android.content.Intent?, flags: Int): android.app.PendingIntent = PendingIntent(intent, requestCode, flags)
        @JvmStatic fun getService(context: android.content.Context?, requestCode: Int, intent: android.content.Intent?, flags: Int): android.app.PendingIntent = PendingIntent(intent, requestCode, flags)
    }

    open class OnFinished {
        private var finishedCount: Int = 0
        private var lastCode: Int = -1
        private var lastIntent: android.content.Intent? = null
        private var lastData: String? = null
        private var lastExtras: android.os.Bundle? = null
        constructor()
        open fun onSendFinished(pendingIntent: PendingIntent?, intent: android.content.Intent?, resultCode: Int, resultData: String?, resultExtras: android.os.Bundle?) {
            finishedCount++; lastCode = resultCode; lastIntent = intent; lastData = resultData; lastExtras = resultExtras
        }
        fun getFinishedCount(): Int = finishedCount
        fun getLastCode(): Int = lastCode
        fun getLastIntent(): android.content.Intent? = lastIntent
        fun getLastData(): String? = lastData
        fun getLastExtras(): android.os.Bundle? = lastExtras
    }
}

open class Person {
    private var iconValue: android.graphics.drawable.Icon? = null
    private var keyValue: String? = null
    private var nameValue: CharSequence? = null
    private var uriValue: String? = null
    private var botValue: Boolean = false
    private var importantValue: Boolean = false
    constructor()
    open fun getIcon(): android.graphics.drawable.Icon? = iconValue
    open fun getKey(): String? = keyValue
    open fun getName(): CharSequence? = nameValue
    open fun getUri(): String? = uriValue
    open fun isBot(): Boolean = botValue
    open fun isImportant(): Boolean = importantValue

    open class Builder {
        private val p: Person = Person()
        constructor()
        open fun build(): android.app.Person = p
        open fun setBot(z: Boolean): android.app.Person.Builder { p.botValue = z; return this }
        open fun setIcon(icon: android.graphics.drawable.Icon?): android.app.Person.Builder { p.iconValue = icon; return this }
        open fun setImportant(z: Boolean): android.app.Person.Builder { p.importantValue = z; return this }
        open fun setKey(key: String?): android.app.Person.Builder { p.keyValue = key; return this }
        open fun setName(name: CharSequence?): android.app.Person.Builder { p.nameValue = name; return this }
        open fun setUri(uri: String?): android.app.Person.Builder { p.uriValue = uri; return this }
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
    private var iconValue: android.graphics.drawable.Icon? = null
    private var titleValue: CharSequence? = null
    private var descriptionValue: CharSequence? = null
    private var intentValue: android.app.PendingIntent? = null
    private var enabledValue: Boolean = true
    private var showIconValue: Boolean = true
    constructor(icon: android.graphics.drawable.Icon?, title: CharSequence?, contentDescription: CharSequence?, intent: android.app.PendingIntent?) {
        iconValue = icon; titleValue = title; descriptionValue = contentDescription; intentValue = intent
    }
    open fun getActionIntent(): android.app.PendingIntent? = intentValue
    open fun getContentDescription(): CharSequence? = descriptionValue
    open fun getIcon(): android.graphics.drawable.Icon? = iconValue
    open fun getTitle(): CharSequence? = titleValue
    open fun isEnabled(): Boolean = enabledValue
    open fun setEnabled(z: Boolean) { enabledValue = z }
    open fun setShouldShowIcon(z: Boolean) { showIconValue = z }
    open fun shouldShowIcon(): Boolean = showIconValue
}

open class RemoteInput {
    private var allowFreeForm: Boolean = true
    private var allowedDataTypes: MutableSet<String> = HashSet()
    private var choices: Array<CharSequence?> = emptyArray()
    private var editChoicesBeforeSending: Int = 0
    private var extrasValue: android.os.Bundle = android.os.Bundle()
    private var labelValue: CharSequence? = null
    private var resultKey: String = ""
    constructor()
    internal constructor(resultKey: String) { this.resultKey = resultKey }
    open fun getAllowFreeFormInput(): Boolean = allowFreeForm
    open fun getAllowedDataTypes(): MutableSet<String> = allowedDataTypes
    open fun getChoices(): Array<CharSequence?> = choices
    open fun getEditChoicesBeforeSending(): Int = editChoicesBeforeSending
    open fun getExtras(): android.os.Bundle = extrasValue
    open fun getLabel(): CharSequence? = labelValue
    open fun getResultKey(): String = resultKey
    companion object {
        @JvmStatic fun addDataResultToIntent(remoteInput: android.app.RemoteInput?, intent: android.content.Intent?, results: MutableMap<String, android.net.Uri>?) {
            if (remoteInput == null || intent == null || results == null) return
            val b = android.os.Bundle()
            for ((k, v) in results) b.putString(k, v.toString())
            intent.putExtra(remoteInput.resultKey, b)
        }
        @JvmStatic fun addResultsToIntent(remoteInputs: Array<android.app.RemoteInput?>?, intent: android.content.Intent?, results: android.os.Bundle?) {
            if (remoteInputs == null || intent == null || results == null) return
            for (ri in remoteInputs) if (ri != null) {
                val b = android.os.Bundle()
                for (k in results.keySet()) { val v = results.get(k); if (v is CharSequence) b.putString(k, v.toString()) }
                intent.putExtra(ri.resultKey, b)
            }
        }
        @JvmStatic fun getDataResultsFromIntent(intent: android.content.Intent?, remoteInputResultKey: String?): MutableMap<String, android.net.Uri>? {
            if (intent == null || remoteInputResultKey == null) return null
            val b = intent.getBundleExtra(remoteInputResultKey) ?: return null
            val out = HashMap<String, android.net.Uri>()
            for (k in b.keySet()) {
                val s = b.getString(k) ?: continue
                out[k] = android.net.Uri.parse(s)
            }
            return out
        }
        @JvmStatic fun getResultsFromIntent(intent: android.content.Intent?): android.os.Bundle? {
            if (intent == null) return null
            val keys = intent.getExtras()?.keySet() ?: return null
            for (k in keys) {
                val b = intent.getBundleExtra(k)
                if (b != null) return b
            }
            return null
        }
        @JvmStatic fun getResultsSource(intent: android.content.Intent?): Int = (intent?.getIntExtra("android.remoteinput.resultsSource", 0) ?: 0)
        @JvmStatic fun setResultsSource(intent: android.content.Intent?, source: Int) { intent?.putExtra("android.remoteinput.resultsSource", source) }
    }

    open class Builder {
        private val input: RemoteInput
        constructor(resultKey: String) { input = RemoteInput(resultKey) }
        open fun addExtras(extras: android.os.Bundle?): android.app.RemoteInput.Builder { if (extras != null) input.extrasValue.putAll(extras); return this }
        open fun build(): android.app.RemoteInput = input
        open fun setAllowDataType(mimeType: String?, allow: Boolean): android.app.RemoteInput.Builder { if (mimeType != null) { if (allow) input.allowedDataTypes.add(mimeType) else input.allowedDataTypes.remove(mimeType) }; return this }
        open fun setAllowFreeFormInput(z: Boolean): android.app.RemoteInput.Builder { input.allowFreeForm = z; return this }
        open fun setChoices(choices: Array<CharSequence?>?): android.app.RemoteInput.Builder { if (choices != null) input.choices = choices; return this }
        open fun setEditChoicesBeforeSending(i: Int): android.app.RemoteInput.Builder { input.editChoicesBeforeSending = i; return this }
        open fun setLabel(label: CharSequence?): android.app.RemoteInput.Builder { input.labelValue = label; return this }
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
    private var modeType: Int = 1
    private var nightMode: Int = 1
    constructor()
    open fun getCurrentModeType(): Int = modeType
    open fun setCurrentModeType(t: Int) { modeType = t }
    open fun getNightMode(): Int = nightMode
    open fun setNightMode(m: Int) { nightMode = m }
}

open class WallpaperManager {
    constructor()
}

open class ComponentCaller {
    private var uidValue: Int = 0
    private var packageValue: String = ""
    private var uriPermissions: HashMap<String, Int> = HashMap()
    constructor()
    constructor(uid: Int, pkg: String) { uidValue = uid; packageValue = pkg }
    open fun getUid(): Int = uidValue
    open fun getPackage(): String = packageValue
    fun grantContentUriPermission(uri: android.net.Uri?, modeFlags: Int) { if (uri != null) uriPermissions[uri.toString()] = modeFlags }
    open fun checkContentUriPermission(uri: android.net.Uri?, modeFlags: Int): Int {
        val granted = uriPermissions[uri?.toString() ?: ""] ?: 0
        return if ((granted and modeFlags) == modeFlags) 0 else -1
    }
    override fun equals(other: Any?): Boolean = other is ComponentCaller && other.uidValue == uidValue && other.packageValue == packageValue
    override fun hashCode(): Int = uidValue * 31 + packageValue.hashCode()
    override fun toString(): String = "ComponentCaller{uid=" + uidValue + ", package=" + packageValue + "}"
}

