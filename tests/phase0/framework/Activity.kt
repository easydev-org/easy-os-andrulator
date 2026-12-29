package android.app

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.View
import android.view.ViewRootImpl
import android.view.Window

open class Activity : android.view.ContextThemeWrapper(), Window.Callback, android.view.LayoutInflater.Factory2 {
    private var callingPackageValue: String? = null
    private var callingActivityValue: android.content.ComponentName? = null
    private var lastNonConfigurationInstanceValue: Any? = null
    private var changingConfigurationsValue: Boolean = false
    private var multiWindowModeValue: Boolean = false
    private var pictureInPictureModeValue: Boolean = false
    private var voiceInteractionValue: Boolean = false
    private var voiceInteractionRootValue: Boolean = false
    private var optionsMenuCreated: Boolean = false
    private var lastOptionsMenuItem: Any? = null
    private var lastPanelMenu: Any? = null
    private var lastPanelView: View? = null
    private var lastActivityResult: IntArray? = null
    private var contentChangedCount: Int = 0
    private var lastKeyDownCode: Int = -1
    private var lastKeyUpCode: Int = -1
    private var lastBackPressed: Boolean = false
    private var lastNewIntent: Intent? = null
    private var actionBarValue: android.app.ActionBar? = null
    private var parentActivityIntentValue: Intent? = null
    private var attachedToWindow: Boolean = false
    private var destroyedFlag: Boolean = false
    private var contentViewValue: View? = null
    private var windowValue: Window = Window()
    var rootView: ViewRootImpl? = null
    private var requestedOrientationValue: Int = 0
    private var titleValue: CharSequence = ""
    private var volumeControlStreamValue: Int = -1
    private var taskDescriptionValue: android.app.ActivityManager.TaskDescription? = null
    private var finished: Boolean = false
    private var destroyed: Boolean = false
    private var started: Boolean = false
    private var resumed: Boolean = false
    private var childValue: Boolean = false
    private var embeddedValue: Boolean = false
    private var showWhenLockedValue: Boolean = false
    private var turnScreenOnValue: Boolean = false
    private var recreateCount: Int = 0
    private var restartCount: Int = 0
    private var postCreateCount: Int = 0
    private var postResumeCount: Int = 0
    private var userLeaveHintCount: Int = 0
    private var prepareDialogCalls: Int = 0
    private var preparePanelCalls: Int = 0
    private var registerForContextMenuCalls: Int = 0
    private var pendingTransitionCount: Int = 0
    private var lastPendingTransition: IntArray? = null
    private var activityTransitionCount: Int = 0
    private var lastActivityTransition: IntArray? = null
    private var pictureInPictureParamsValue: android.app.PictureInPictureParams? = null
    private var titleColorValue: Int = 0
    private var titleResourceValue: Int = 0
    private var titleTextColorValue: Int = 0
    private var rationalePermission: String? = null
    private var titleChangedCount: Int = 0
    // Real Android launches the launcher activity with an ACTION_MAIN intent;
    // code that inspects getIntent().getAction() (e.g. initIntent()) expects a
    // non-null action rather than a bare Intent().
    private var intentValue: Intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
    var resultCode: Int = 0
    var resultData: Intent? = null
    var onBackPressedCallback: Runnable? = null
    var contentViewId: Int = -1
    private var decorAttached: Boolean = false
    init {
        val n = this.javaClass.name
        val i = n.lastIndexOf('.')
        if (i > 0) packageName = n.substring(0, i)
        // The Activity is the Window callback (as in real Android attach()).
        windowValue.setCallback(this)
        windowValue.attachContext(this)
        applicationContext = ActivityThread.currentApplication()
    }

    open fun onCreate(savedInstanceState: Bundle?) {
        // On Android, Activity.onCreate (the framework base called via
        // super.onCreate) dispatches Application.ActivityLifecycleCallbacks
        // .onActivityCreated at this point — before the subclass's onCreate
        // continues. Libraries like Dagger's AndroidInjection inject
        // dependencies there, and app code right after super.onCreate (e.g.
        // launching a coroutine on Dispatchers.Main.immediate) relies on them.
        try { getApplication().dispatchActivityCreated(this, savedInstanceState) } catch (e: Throwable) { }
    }
    open fun onStart() { }
    open fun onResume() { }
    open fun onPause() { }
    open fun onStop() { }
    open fun onDestroy() { destroyed = true; destroyedFlag = true }
    open fun onRestart() { restartCount++ }
    open fun onPostCreate(savedInstanceState: Bundle?) { postCreateCount++ }
    open fun onPostResume() { postResumeCount++ }
    open fun onAttachedToWindow() { attachedToWindow = true }
    open fun onDetachedFromWindow() { attachedToWindow = false }
    open fun onSaveInstanceState(outState: Bundle?) {
        if (outState == null) return
        try {
            val sparse = android.util.SparseArray<android.os.Parcelable?>()
            val decor = getDecorView()
            decor.saveHierarchyState(sparse)
            outState.putSparseParcelableArray(VIEW_STATE_KEY, sparse)
        } catch (e: Throwable) { }
    }
    open fun onNewIntent(intent: Intent) { lastNewIntent = intent; setIntent(intent) }
    open fun onBackPressed() {
        val cb = onBackPressedCallback
        if (cb != null) { cb.run(); return }
        finish()
    }
    open fun setShowWhenLocked(show: Boolean) { showWhenLockedValue = show }
    open fun setTurnScreenOn(turnOn: Boolean) { turnScreenOnValue = turnOn }
    fun isShowWhenLocked(): Boolean = showWhenLockedValue
    fun isTurnScreenOn(): Boolean = turnScreenOnValue
    open fun setTaskDescription(taskDescription: android.app.ActivityManager.TaskDescription?) { taskDescriptionValue = taskDescription }
    open fun getTaskDescription(): android.app.ActivityManager.TaskDescription? = taskDescriptionValue
    open fun recreate() { recreateCount++; destroyed = false; finished = false }
    open fun isInPictureInPictureMode(): Boolean = pictureInPictureModeValue
    open fun isInMultiWindowMode(): Boolean = multiWindowModeValue
    open fun registerForContextMenu(view: View?) { registerForContextMenuCalls++; view?.setOnCreateContextMenuListener(null) }
    open fun getPreferences(mode: Int): android.content.SharedPreferences = getSharedPreferences(javaClass.name, mode)
    open fun setPictureInPictureParams(params: android.app.PictureInPictureParams?) { pictureInPictureParamsValue = params }
    fun getPictureInPictureParams(): android.app.PictureInPictureParams? = pictureInPictureParamsValue
    open fun onUserLeaveHint() { userLeaveHintCount++ }
    open fun onTitleChanged(title: CharSequence?, color: Int) { titleValue = title ?: ""; titleChangedCount++; if (color != 0) titleColorValue = color }
    open fun invalidateOptionsMenu() { optionsMenuCreated = false }
    open fun onCreatePanelMenu(featureId: Int, menu: android.view.Menu?): Boolean { lastPanelMenu = menu; return false }
    open fun onCreatePanelView(featureId: Int): View? { lastPanelView = null; return null }
    open fun onPreparePanel(featureId: Int, view: View?, menu: android.view.Menu?): Boolean { preparePanelCalls++; lastPanelView = view; lastPanelMenu = menu; return true }
    open fun overrideActivityTransition(overrideType: Int, enterAnim: Int, exitAnim: Int) { activityTransitionCount++; lastActivityTransition = intArrayOf(overrideType, enterAnim, exitAnim, 0) }
    open fun overrideActivityTransition(overrideType: Int, enterAnim: Int, exitAnim: Int, backgroundColor: Int) { activityTransitionCount++; lastActivityTransition = intArrayOf(overrideType, enterAnim, exitAnim, backgroundColor) }
    fun setVolumeControlStream(streamType: Int) { volumeControlStreamValue = streamType }
    fun getVolumeControlStream(): Int = volumeControlStreamValue
    open fun onContentChanged() { contentChangedCount += 1 }
    open fun onRestoreInstanceState(savedInstanceState: Bundle?) {
        if (savedInstanceState == null) return
        try {
            @Suppress("UNCHECKED_CAST")
            val sparse = savedInstanceState.get(VIEW_STATE_KEY) as? android.util.SparseArray<android.os.Parcelable?>
            if (sparse != null) getDecorView().restoreHierarchyState(sparse)
        } catch (e: Throwable) { }
    }
    open fun onSaveInstanceState2(outState: Bundle?) { }
    open fun onCreateDialog(id: Int): android.app.Dialog = android.app.Dialog(this)
    open fun onPrepareDialog(id: Int, dialog: android.app.Dialog?) { prepareDialogCalls++ }
    open fun onCreateOptionsMenu(menu: Any?): Boolean { optionsMenuCreated = true; lastPanelMenu = menu; return false }
    open fun onOptionsItemSelected(item: Any?): Boolean { lastOptionsMenuItem = item; return false }
    open fun onTouchEvent(event: android.view.MotionEvent): Boolean = false
    open fun onKeyDown(keyCode: Int, event: android.view.KeyEvent?): Boolean { lastKeyDownCode = keyCode; return false }
    open fun dispatchTouchEvent(event: android.view.MotionEvent): Boolean {
        val v = contentViewValue
        if (v != null) return v.dispatchTouchEvent(event)
        return onTouchEvent(event)
    }

    private var contentRoot: android.view.FrameLayout? = null
    private fun ensureContentRoot(): android.view.FrameLayout {
        var root = contentRoot
        if (root == null) {
            val decor = windowValue.getDecorView()
            applyThemeWindowBackground(decor)
            val along = windowValue.prepareContentRoot()
            contentRoot = along
            root = along
        }
        return root!!
    }
    override fun setTheme(resid: Int) {
        super.setTheme(resid)
        // Keep the decor window background in sync when the activity switches
        // theme after the window was created (splash screen -> postSplashScreenTheme).
        try { if (windowValueCreated()) applyThemeWindowBackground(windowValue.getDecorView()) } catch (e: Throwable) { }
    }
    private fun windowValueCreated(): Boolean = true
    private fun applyThemeWindowBackground(decor: android.view.View) {
        try {
            val theme = getTheme()
            val tv = android.util.TypedValue()
            // android:windowBackground / android:colorBackground
            var c = 0
            if (theme.resolveAttribute(0x01010054, tv, true)) {
                c = colorFromTyped(tv)
            }
            if (c == 0 && theme.resolveAttribute(0x01010031, tv, true)) {
                c = colorFromTyped(tv)
            }
            if (c != 0) decor.setBackgroundColor(c)
        } catch (e: Throwable) { }
    }
    private fun colorFromTyped(tv: android.util.TypedValue): Int {
        if (tv.type in 0x1c..0x1f) return tv.data
        if (tv.type == 2) {
            val inner = try { getTheme().resolveAttrValue(tv.data) } catch (e: Throwable) { null }
            if (inner != null && inner.type != 2) return colorFromTyped(inner)
        }
        if (tv.type == 1) {
            val id = if (tv.resourceId != 0) tv.resourceId else tv.data
            if (id != 0) {
                val c = try { resources.resolveColor(id, getTheme()) } catch (e: Throwable) { 0 }
                if (c != 0) return c
                val t = try { resources.nativeResolveType(id) } catch (e: Throwable) { 0 }
                if (t in 0x1c..0x1f) return try { resources.nativeResolveData(id) } catch (e: Throwable) { 0 }
            }
        }
        return 0
    }
    open fun setContentView(v: View) {
        contentViewValue = v
        val root = ensureContentRoot()
        if (v.getParent() != null) (v.getParent() as android.view.ViewGroup).removeView(v)
        root.addView(v)
        if (rootView == null) {
            val vr = ViewRootImpl(android.util.DisplayInfo.width(), android.util.DisplayInfo.height())
            vr.setView(windowValue.getDecorView())
            rootView = vr
        } else {
            rootView?.requestLayout()
        }
        onContentChanged()
    }
    fun setContentView(v: View, params: android.view.ViewGroup.LayoutParams?) { v.setLayoutParams(params); setContentView(v) }
    fun getDecorView(): View = windowValue.getDecorView()
    fun getContentViewRoot(): android.view.View = windowValue.getDecorView()
    fun setContentView(resId: Int) {
        val inflater = getLayoutInflater()
        val v = inflater.inflate(resId, null)
        if (v != null) setContentView(v)
    }
    fun getContentView(): View? = contentViewValue

    fun setTitle(t: CharSequence) { titleValue = t; titleChangedCount++; onTitleChanged(t, titleColorValue) }
    fun setTitle(resId: Int) { titleResourceValue = resId; titleChangedCount++; onTitleChanged(titleValue, titleColorValue) }
    fun setTitleTextColor(color: Int) { titleTextColorValue = color }
    fun getTitleTextColor(): Int = titleTextColorValue
    fun getTitleResource(): Int = titleResourceValue
    fun finish() {
        if (!finished) {
            finished = true
            // The ActivityThread / window manager observes isFinishing() and
            // drives onPause -> onStop -> onDestroy.
        }
    }
    fun isFinishing(): Boolean = finished
    // A launcher activity in a fresh task is always the task root; our
    // single-activity sandbox has no back stack of prior tasks.
    fun isTaskRoot(): Boolean = true
    fun isChild(): Boolean = childValue
    fun setChild(b: Boolean) { childValue = b }
    fun isVoiceInteraction(): Boolean = voiceInteractionValue
    fun isVoiceInteractionRoot(): Boolean = voiceInteractionRootValue
    fun isEmbedded(): Boolean = embeddedValue
    fun setEmbedded(b: Boolean) { embeddedValue = b }
    fun isDestroyed(): Boolean = destroyed
    internal fun setDestroyed(v: Boolean) { destroyed = v }
    fun getLifecycleStarted(): Boolean = started
    fun getRecreateCount(): Int = recreateCount
    fun getRestartCount(): Int = restartCount
    fun getPostCreateCount(): Int = postCreateCount
    fun getPostResumeCount(): Int = postResumeCount
    fun getUserLeaveHintCount(): Int = userLeaveHintCount
    fun getPrepareDialogCalls(): Int = prepareDialogCalls
    fun getPreparePanelCalls(): Int = preparePanelCalls
    fun getRegisterForContextMenuCalls(): Int = registerForContextMenuCalls
    fun getPendingTransitionCount(): Int = pendingTransitionCount
    fun getLastPendingTransition(): IntArray? = lastPendingTransition
    fun getActivityTransitionCount(): Int = activityTransitionCount
    fun getLastActivityTransition(): IntArray? = lastActivityTransition
    fun getTitleChangedCount(): Int = titleChangedCount
    fun getTitleValue(): CharSequence = titleValue
    fun getLifecycleResumed(): Boolean = resumed
    internal var createdDone: Boolean = false
    internal val pendingFragmentStarts: ArrayList<() -> Unit> = ArrayList()
    /** Like Android's FragmentController.dispatchActivityCreated(), runs after
     *  Activity.onCreate returns so lifecycle observers (ReportFragment) see
     *  the INITIALIZED state during onCreate (SavedStateRegistry restore). */
    internal fun flushPendingFragments() {
        val l = ArrayList(pendingFragmentStarts)
        pendingFragmentStarts.clear()
        for (f in l) { try { f() } catch (e: Throwable) { } }
    }
    internal fun markLifecycle(event: String) {
        when (event) {
            "create" -> { }
            "start" -> started = true
            "resume" -> resumed = true
            "pause" -> resumed = false
            "stop" -> started = false
            "destroy" -> { destroyed = true; resumed = false; started = false }
        }
    }
    fun getIntent(): Intent = intentValue
    fun getComponentName(): android.content.ComponentName = android.content.ComponentName(packageName, javaClass.name)
    fun getTitle(): CharSequence = titleValue
    fun getLastNonConfigurationInstance(): Any? = lastNonConfigurationInstanceValue
    fun getCurrentFocus(): View? = windowValue.getCurrentFocus()
    fun getParentActivityIntent(): Intent? = parentActivityIntentValue
    fun getCallingActivity(): android.content.ComponentName? = callingActivityValue
    fun getCallingPackage(): String? = callingPackageValue
    fun setIntent(i: Intent) { intentValue = i }
    fun getWindow(): Window = windowValue
    fun getWindowManager(): android.view.WindowManager = windowManagerInstance()
    fun registerWithWindowManager() {
        val wm = windowManagerInstance()
        ensureContentRoot()
        var root = rootView
        if (root == null) {
            // WindowManager.addView creates the ViewRootImpl before the activity
            // is resumed, so frame traversal starts as soon as there is content.
            root = ViewRootImpl(android.util.DisplayInfo.width(), android.util.DisplayInfo.height())
            root.setView(windowValue.getDecorView())
            rootView = root
        }
        wm.setFocusedRoot(root)
        wm.addView(getWindow().getDecorView())
    }
    fun runOnUiThread(r: Runnable) {
        if (android.os.Looper.myLooper() == android.os.Looper.getMainLooper()) r.run()
        else android.os.Handler(android.os.Looper.getMainLooper()).post(r)
    }
    fun getLayoutInflater(): android.view.LayoutInflater {
        val li = getSystemService(LAYOUT_INFLATER_SERVICE) as android.view.LayoutInflater
        if (li.getPrivateFactory() == null) li.setPrivateFactory(this)
        return li
    }
    override fun onCreateView(name: String, context: Context, attrs: android.util.AttributeSet?): View? = null
    override fun onCreateView(parent: View?, name: String, context: Context, attrs: android.util.AttributeSet?): View? = null
    var lastStartResult: String? = null
    fun startActivityForResult(intent: Intent, requestCode: Int) {
        startActivityForResult(intent, requestCode, null)
    }
    fun startActivityForResult(intent: Intent, requestCode: Int, options: Bundle?) {
        if (intent == null) return
        val compObj = intent.getComponent()
        val comp = compObj?.getClassName()
        val declared = try { android.content.pm.PackageManager(this).getActivities() } catch (e: Throwable) { emptyArray<String>() }
        val sameApp = comp != null && (comp.startsWith(packageName + ".") || declared.contains(comp))
        // Same-app sub-activities started for a result are launched immediately
        // (Android semantics; e.g. Wikipedia's MainActivity launches
        // InitialOnboardingActivity from onCreate via registerForActivityResult,
        // and VLC's StartActivity launches OnboardingActivity then finishes).
        if (sameApp) {
            if (comp != this.javaClass.name) startActivity(intent)
            return
        }
        // External target (e.g. browser/Auth Tab): the current activity leaves
        // the foreground and returns when the external UI finishes. Simulate
        // that lifecycle so ProcessLifecycleOwner dispatches ON_START again
        // (Nextcloud's Login flow v2 starts polling on ON_START).
        android.app.ActivityThread.currentActivityThread().simulateExternalResult(this, requestCode)
    }
    fun startActivityIfNeeded(intent: Intent, requestCode: Int): Boolean {
        if (intent == null) return false
        startActivity(intent)
        return lastStartResult != null
    }
    fun startActivityIfNeeded(intent: Intent, requestCode: Int, options: Bundle?): Boolean = startActivityIfNeeded(intent, requestCode)
    override fun startActivity(intent: Intent) {
        if (intent == null) return
        val compObj = intent.getComponent()
        if (compObj == null) return
        val comp = compObj.getClassName()
        // Same-package (including other packages/classes declared in this APK's
        // manifest, e.g. org.videolan.television.ui.OnboardingActivity in
        // org.videolan.vlc): instantiate a new instance and push it onto the
        // ActivityThread stack (previous top is paused, resumed on finish()).
        val declared = try { android.content.pm.PackageManager(this).getActivities() } catch (e: Throwable) { emptyArray<String>() }
        val sameApp = comp.startsWith(packageName + ".") || declared.contains(comp)
        if (sameApp && comp != this.javaClass.name) {
            // Activity instantiation and its constructor run on the main thread
            // in Android (ActivityThread.performLaunchActivity), even when
            // startActivity() is called from a background Thread.
            val prevThread = android.os.Looper.nativeEnterMainThread()
            val target = try { Class.forName(comp).newInstance() as? Activity } catch (e: Throwable) { null } finally {
                android.os.Looper.nativeRestoreThread(prevThread)
            }
            if (target != null) {
                ActivityThread.currentActivityThread().startActivityWith(this, intent, target)
                lastStartResult = "same-app:" + comp
                return
            }
        }
        // Cross-app launch: ask the host to run the other installed app in its
        // own package context (isolated data dir / permissions).
        val res = ActivityThread.nativeStartActivity(comp, intent.toString())
        lastStartResult = res
    }
    fun setRequestedOrientation(o: Int) { requestedOrientationValue = o }
    fun getRequestedOrientation(): Int = requestedOrientationValue
    open fun onWindowFocusChanged(hasFocus: Boolean) { contentViewValue?.onWindowFocusChanged(hasFocus) }
    override fun getSystemService(name: String): Any? = when (name) {
        "window" -> windowManagerInstance()
        "layout_inflater" -> super.getSystemService(name)
        else -> super.getSystemService(name)
    }
    @Suppress("UNCHECKED_CAST")
    fun <T : View> requireViewById(id: Int): T {
        val v = findViewById<T>(id)
        if (v == null) throw IllegalArgumentException("ID does not reference a View inside this Activity")
        return v
    }
    @Suppress("UNCHECKED_CAST")
    fun <T : View> findViewById(id: Int): T? {
        val root = windowValue.getDecorView()
        return (if (root.getId() == id) root else findViewByld(root, id)) as? T
    }
    private fun findViewByld(v: View, id: Int): View? {
        for (i in 0 until v.getChildCount()) {
            val c = v.getChildAt(i) ?: continue
            if (c.getId() == id) return c
            val r = findViewByld(c, id)
            if (r != null) return r
        }
        return null
    }
    fun managedQuery(uri: android.net.Uri?, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?): android.database.Cursor? {
        return try { getContentResolver().query(uri, projection, selection, selectionArgs, sortOrder) } catch (e: Throwable) { null }
    }
    fun managedQuery(uri: android.net.Uri?, projection: Array<String>?, selection: String?, selectionArgs: Array<String>?, sortOrder: String?, cancellationSignal: android.os.CancellationSignal?): android.database.Cursor? =
        managedQuery(uri, projection, selection, selectionArgs, sortOrder)
    fun getActionBar(): android.app.ActionBar? = actionBarValue
    fun requestWindowFeature(feature: Int): Boolean = true
    fun overridePendingTransition(a: Int, b: Int) { pendingTransitionCount++; lastPendingTransition = intArrayOf(a, b) }
    fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) { lastActivityResult = intArrayOf(requestCode, resultCode) }
    fun requestPermissions(permissions: Array<String>, requestCode: Int) {
        val results = IntArray(permissions.size)
        for (i in 0 until permissions.size) {
            results[i] = if (requestPermission(permissions[i])) 0 else -1
        }
        onRequestPermissionsResult(requestCode, permissions, results)
    }
    open fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) { }
    fun shouldShowRequestPermissionRationale(permission: String): Boolean = permission == rationalePermission
    fun setRequestPermissionRationale(permission: String?) { rationalePermission = permission }
    fun getApplication(): Application = ActivityThread.currentApplication()
    fun registerActivityLifecycleCallbacks(cb: Application.ActivityLifecycleCallbacks?) {
        if (cb != null) getApplication().registerActivityLifecycleCallbacks(cb)
    }
    fun unregisterActivityLifecycleCallbacks(cb: Application.ActivityLifecycleCallbacks?) {
        if (cb != null) getApplication().unregisterActivityLifecycleCallbacks(cb)
    }
    fun isChangingConfigurations(): Boolean = changingConfigurationsValue
    private var fragmentManagerValue: android.app.FragmentManager? = null
    fun getFragmentManager(): android.app.FragmentManager {
        var fm = fragmentManagerValue
        if (fm == null) { fm = android.app.FragmentManager(this); fragmentManagerValue = fm }
        return fm
    }
    private var fragmentContainer: android.view.FrameLayout? = null
    /** Detached container for fragments added without an explicit container id:
     *  it hosts the fragment's view (so onCreateView runs) but is not attached to
     *  the activity's content view (the app may setContentView() it itself). */
    internal fun detachedFragmentContainer(): android.view.FrameLayout {
        val c = android.view.FrameLayout()
        c.context = this
        c.setLayoutParams(android.view.ViewGroup.LayoutParams(
            android.view.ViewGroup.LayoutParams.MATCH_PARENT,
            android.view.ViewGroup.LayoutParams.MATCH_PARENT))
        return c
    }
    /** Container used for fragments added without an explicit container id. */
    internal fun ensureFragmentContainer(): android.view.FrameLayout {
        var fc = fragmentContainer
        if (fc == null) {
            val c = android.view.FrameLayout()
            c.setId(0x01020002) // android.R.id.content
            c.setLayoutParams(android.view.ViewGroup.LayoutParams(
                android.view.ViewGroup.LayoutParams.MATCH_PARENT,
                android.view.ViewGroup.LayoutParams.MATCH_PARENT))
            setContentView(c)
            fragmentContainer = c
            fc = c
        }
        return fc
    }
    fun getSupportFragmentManager(): Any? = getFragmentManager()
    fun getOnBackInvokedDispatcher(): android.window.OnBackInvokedDispatcher = android.window.OnBackInvokedDispatcher()

    companion object {
        private const val VIEW_STATE_KEY = "android:viewHierarchyState"
        const val RESULT_OK = -1
        const val RESULT_CANCELED = 0
        const val RESULT_FIRST_USER = 1
    }
}

open class ComponentActivity : Activity()
open class FragmentActivity : ComponentActivity()
open class AppCompatActivity : FragmentActivity()

open class Application : android.content.ContextWrapper {
    constructor() : super(null)
    constructor(base: Context?) : super(base)
    override var applicationContext: Context
        get() = this
        set(value) { }
    override fun checkPermission(perm: String?, pid: Int, uid: Int): Int = if (perm == null) 0 else checkSelfPermission(perm)
    open fun checkCallingPermission(perm: String?): Int = if (perm == null) 0 else checkSelfPermission(perm)
    interface ActivityLifecycleCallbacks {
        fun onActivityPreCreated(activity: Activity, savedInstanceState: Bundle?) { }
        fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) { }
        fun onActivityPostCreated(activity: Activity, savedInstanceState: Bundle?) { }
        fun onActivityPreStarted(activity: Activity) { }
        fun onActivityStarted(activity: Activity) { }
        fun onActivityPostStarted(activity: Activity) { }
        fun onActivityPreResumed(activity: Activity) { }
        fun onActivityResumed(activity: Activity) { }
        fun onActivityPostResumed(activity: Activity) { }
        fun onActivityPrePaused(activity: Activity) { }
        fun onActivityPaused(activity: Activity) { }
        fun onActivityPostPaused(activity: Activity) { }
        fun onActivityPreStopped(activity: Activity) { }
        fun onActivityStopped(activity: Activity) { }
        fun onActivityPostStopped(activity: Activity) { }
        fun onActivityPreSaveInstanceState(activity: Activity, outState: Bundle) { }
        fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) { }
        fun onActivityPostSaveInstanceState(activity: Activity, outState: Bundle) { }
        fun onActivityPreDestroyed(activity: Activity) { }
        fun onActivityDestroyed(activity: Activity) { }
        fun onActivityPostDestroyed(activity: Activity) { }
    }
    private val activityLifecycleCallbacks: ArrayList<ActivityLifecycleCallbacks> = ArrayList()
    private var terminatedValue: Boolean = false
    open fun onCreate() { }
    open fun onTerminate() { terminatedValue = true }
    fun isTerminated(): Boolean = terminatedValue
    companion object {
        @JvmStatic fun getProcessName(): String? {
            return try { android.content.pm.PackageManager(null).nativeGetPackageName() } catch (e: Throwable) { null }
        }
    }
    fun registerActivityLifecycleCallbacks(cb: ActivityLifecycleCallbacks?) { if (cb != null && !activityLifecycleCallbacks.contains(cb)) activityLifecycleCallbacks.add(cb) }
    fun unregisterActivityLifecycleCallbacks(cb: ActivityLifecycleCallbacks?) { activityLifecycleCallbacks.remove(cb) }
    // Android dispatches Pre* before Activity.onCreate/onStart/..., then the
    // *Created/*Started/... callbacks, then Post*. Splitting them matters:
    // LifecycleCallbacks-based lifecycle (ReportFragment API 29+) consumes
    // saved state in onActivityPostCreated, which must run after onCreate.
    internal fun dispatchActivityPreCreated(a: Activity, b: Bundle?) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreCreated(a, b)
    }
    internal fun dispatchActivityCreated(a: Activity, b: Bundle?) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityCreated(a, b)
    }
    internal fun dispatchActivityPostCreated(a: Activity, b: Bundle?) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostCreated(a, b)
    }
    internal fun dispatchActivityPreStarted(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreStarted(a)
    }
    internal fun dispatchActivityStarted(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityStarted(a)
    }
    internal fun dispatchActivityPostStarted(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostStarted(a)
    }
    internal fun dispatchActivityPreResumed(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreResumed(a)
    }
    internal fun dispatchActivityResumed(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityResumed(a)
    }
    internal fun dispatchActivityPostResumed(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostResumed(a)
    }
    internal fun dispatchActivityPrePaused(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPrePaused(a)
    }
    internal fun dispatchActivityPaused(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPaused(a)
    }
    internal fun dispatchActivityPostPaused(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostPaused(a)
    }
    internal fun dispatchActivityPreStopped(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreStopped(a)
    }
    internal fun dispatchActivityStopped(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityStopped(a)
    }
    internal fun dispatchActivityPostStopped(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostStopped(a)
    }
    internal fun dispatchActivitySaveInstanceState(a: Activity, b: Bundle) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreSaveInstanceState(a, b)
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivitySaveInstanceState(a, b)
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostSaveInstanceState(a, b)
    }
    internal fun dispatchActivityDestroyed(a: Activity) {
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPreDestroyed(a)
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityDestroyed(a)
        for (cb in ArrayList(activityLifecycleCallbacks)) cb.onActivityPostDestroyed(a)
    }
}
