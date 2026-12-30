package android.app

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Looper
import android.util.Log
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewRootImpl
import android.view.Choreographer

/**
 * ActivityThread: process-level main loop driver. It owns the Activity stack
 * and runs the frame pump:
 *   1. attach activity -> create -> start -> resume -> onWindowFocusChanged(true)
 *   2. per-frame loop (until finish): drain due messages from the main Looper,
 *      run due Choreographer frame callbacks, and perform traversals when the
 *      ViewRootImpl has a scheduled one or dirty view tree.
 */
open class ActivityThread {
    private val activities = ArrayList<Activity>()
    private val pendingIntents = ArrayList<Intent>()
    private var frameTimeNanos: Long = 0
    private var frameCount: Int = 0

    private val lifecycleLog = ArrayList<String>()
    private fun recordLifecycle(a: Activity, event: String) {
        if (lifecycleLog.size < 4000) lifecycleLog.add(a.javaClass.name.substringAfterLast('.') + ":" + event)
    }
    fun getLifecycleLog(): ArrayList<String> = lifecycleLog
    private val pendingResultStarts = HashMap<Activity, KeyedIntent>()
    class KeyedIntent(val intent: Intent, val key: String)
    fun deferResultStart(caller: Activity, intent: Intent) {
        val comp = intent.getComponent()?.getClassName() ?: ""
        pendingResultStarts[caller] = KeyedIntent(intent, comp)
    }
    private val taskStack = ArrayList<String>()
    private val startedBy: ArrayList<Intent> = ArrayList()
    private fun application(): Application? = ActivityThread.currentApplication()
    fun getActivities(): ArrayList<Activity> = activities
    fun getTopActivity(): Activity? = if (activities.isEmpty()) null else activities.get(activities.size - 1)
    fun getTaskStack(): ArrayList<String> = taskStack
    fun getTaskCount(): Int = taskStack.size

    fun attach(activity: Activity, intent: Intent?) {
        try { val p = android.content.pm.PackageManager(activity).nativeGetPackageName(); if (p.isNotEmpty()) activity.packageName = p } catch (e: Throwable) { }
        applicationBaseContext = activity
        // Launcher starts the activity with ACTION_MAIN; a null intent or one
        // with a null action (ActivityThread.main passes an empty Intent)
        // must not leave getIntent().getAction() null (apps call
        // getIntent().getAction().equals(...)).
        val launchIntent = if (intent == null || intent.getAction() == null)
            Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER).also {
                // Android's launcher intent carries the target component; apps
                // (e.g. K-9's UpgradeDatabaseActivity) re-use getIntent() as
                // mStartIntent and startActivity() it after finishing.
                try {
                    val pkg = android.content.pm.PackageManager(activity).nativeGetPackageName()
                    val cn = activity.javaClass.name
                    if (pkg.isNotEmpty()) it.setClassName(pkg, cn) else it.setClassName(activity.packageName, cn)
                } catch (e: Throwable) { }
            }
        else intent
        activity.setIntent(launchIntent)
        // Real Android calls Activity.attachBaseContext() before onCreate; apps
        // cache per-configuration state there (e.g. current language). Set the
        // base context first so that a throwing override still leaves the
        // activity with a usable base (getBaseContext() != null).
        // Per-activity manifest android:theme overrides the application theme.
        // As on Android, the theme must already be on the base context before
        // Activity.attachBaseContext() runs: AppCompat reads the base theme in
        // attachBaseContext2() and copies it into its ContextThemeWrapper.
        var actTheme = 0
        try {
            val info = android.content.pm.PackageManager(activity).getActivityInfo(activity.javaClass.name, 0)
            if (info != null && info.theme != 0) actTheme = info.theme
        } catch (e: Throwable) { }
        if (actTheme != 0) activity.setThemeFromManifest(actTheme) else activity.setThemeFromManifest()
        val baseCtx = android.content.ActivityBaseContext(activity)
        try { activity.setBaseContext(baseCtx) } catch (e: Throwable) { }
        try { activity.attachBaseContext(baseCtx) } catch (e: Throwable) { }
        activities.add(activity)
        taskStack.add(activity.javaClass.name)
        if (intent != null) startedBy.add(intent)
        // WindowManager attaches the decor view to the display before the
        // activity is created (like WindowManagerGlobal.addView in real Android).
        activity.registerWithWindowManager()
        deliverCreate(activity)
        deliverStart(activity)
        deliverResume(activity)
        // WindowManager attaches the decor view to the display and gives the
        // window focus.
        val root = activity.rootView
        if (root != null) {
            root.dispatchWindowFocusChanged(true)
        }
        activity.onWindowFocusChanged(true)
        activity.onAttachedToWindow()
    }

    /** Start a new activity (same process) that the caller already constructed. */
    fun startActivityWith(caller: Activity?, intent: Intent, target: Activity): Boolean {
        // Activity lifecycle always runs on the main thread, even when
        // startActivity() was invoked from a background Thread (e.g. a splash
        // screen spawning a worker that starts MainActivity).
        val prevThread = Looper.nativeEnterMainThread()
        try {
            val prev = getTopActivity()
            if (prev != null && prev !== target) { deliverPause(prev) }
            // The new activity's window/decor is attached before onCreate, just like attach().
            target.setThemeFromManifest()
            target.registerWithWindowManager()
            target.setIntent(intent)
            val baseCtx = android.content.ActivityBaseContext(target)
            try { target.setBaseContext(baseCtx) } catch (e: Throwable) { }
            try { target.attachBaseContext(baseCtx) } catch (e: Throwable) { }
            activities.add(target)
            taskStack.add(target.javaClass.name)
            startedBy.add(intent)
            deliverCreate(target)
            deliverStart(target)
            deliverResume(target)
            // On Android the previous activity is stopped once the new one is
            // resumed (it is no longer visible). Keep Application lifecycle
            // counters (ProcessLifecycleOwner) consistent with that.
            if (prev != null && prev !== target && !prev.isDestroyed()) {
                try { prev.onSaveInstanceState(Bundle()) } catch (e: Throwable) { }
                deliverStop(prev)
            }
            val root = target.rootView
            if (root != null) root.dispatchWindowFocusChanged(true)
            target.onWindowFocusChanged(true)
            target.onAttachedToWindow()
            return true
        } finally {
            Looper.nativeRestoreThread(prevThread)
        }
    }

    /** Simulate launching an external activity (browser/Auth Tab) from `a`:
     *  pause+stop then return to foreground on the next main-looper turn. */
    fun simulateExternalResult(a: Activity, requestCode: Int) {
        if (getTopActivity() !== a) return
        deliverPause(a)
        deliverStop(a)
        val r: Runnable = Runnable {
            if (!a.isDestroyed() && !a.isFinishing() && getTopActivity() === a) {
                deliverStart(a)
                deliverResume(a)
            }
            a.onActivityResult(requestCode, Activity.RESULT_CANCELED, null)
        }
        // Delay the return past lifecycle-process's 700ms pause/stop timeout so
        // ProcessLifecycleOwner observes ON_STOP then ON_START on return.
        android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(r, 1000)
    }
    fun deliverCreate(a: Activity) {
        recordLifecycle(a, "create")
        a.markLifecycle("create")
        val app = ActivityThread.currentActivityThread().application()
        app?.dispatchActivityPreCreated(a, null)
        a.onCreate(null)
        a.createdDone = true
        a.flushPendingFragments()
        // dispatchActivityCreated is invoked from Activity.onCreate (base), as on Android.
        app?.dispatchActivityPostCreated(a, null)
    }
    fun deliverStart(a: Activity) {
        recordLifecycle(a, "start")
        // An activity that is no longer on top (e.g. it started another
        // activity from onCreate) must not proceed to onStart/onPostCreate:
        // its content may never have been set and its UI is not visible.
        if (a.isFinishing() || getTopActivity() !== a) return
        a.markLifecycle("start")
        val app = ActivityThread.currentActivityThread().application()
        app?.dispatchActivityPreStarted(a)
        a.onStart(); a.onPostCreate(null)
        app?.dispatchActivityStarted(a)
        app?.dispatchActivityPostStarted(a)
    }
    fun deliverResume(a: Activity) {
        recordLifecycle(a, "resume")
        if (a.isFinishing() || getTopActivity() !== a) return
        a.markLifecycle("resume")
        val app = ActivityThread.currentActivityThread().application()
        app?.dispatchActivityPreResumed(a)
        a.onResume(); a.onPostResume()
        app?.dispatchActivityResumed(a)
        app?.dispatchActivityPostResumed(a)
    }
    fun deliverPause(a: Activity) {
        recordLifecycle(a, "pause")
        a.markLifecycle("pause")
        val app = ActivityThread.currentActivityThread().application()
        app?.dispatchActivityPrePaused(a)
        a.onPause()
        app?.dispatchActivityPaused(a)
        app?.dispatchActivityPostPaused(a)
    }
    fun deliverStop(a: Activity) {
        recordLifecycle(a, "stop")
        a.markLifecycle("stop")
        val app = ActivityThread.currentActivityThread().application()
        app?.dispatchActivityPreStopped(a)
        a.onStop()
        app?.dispatchActivityStopped(a)
        app?.dispatchActivityPostStopped(a)
    }
    fun deliverDestroy(a: Activity) {
        recordLifecycle(a, "destroy")
        a.markLifecycle("destroy")
        ActivityThread.currentActivityThread().application()?.dispatchActivityDestroyed(a)
        a.onDestroy()
        val r = a.rootView
        if (r != null) {
            val v = r.getView()
            if (v != null) v.setAttachedRecursive(false)
        }
        activities.remove(a)
    }
    fun finish(a: Activity) {
        // Android does not call onSaveInstanceState when an activity is
        // finishing (docs: "If the activity is finishing, this method will not
        // be called"); state is only saved when moved to the background.
        deliverPause(a)
        deliverStop(a)
        deliverDestroy(a)
        if (taskStack.size > 0) taskStack.removeAt(taskStack.size - 1)
        // Resume the previous activity on the stack if any remains.
        val prev = getTopActivity()
        if (prev != null && !prev.isDestroyed()) {
            prev.markLifecycle("resume"); prev.onResume(); prev.onPostResume()
            prev.onWindowFocusChanged(true)
        }
    }

    /** Process pending startActivity requests on the stack (simple single-activity). */
    fun flushPendingStarts() {
        while (pendingIntents.size > 0) {
            val i = pendingIntents.removeAt(0)
            Log.i("ActivityThread", "startActivity " + i.toString())
        }
    }

    fun handleIntent(intent: Intent) {
        val top = getTopActivity()
        if (top != null) {
            top.onNewIntent(intent)
        } else {
            pendingIntents.add(intent)
        }
    }

    /**
     * Execute one frame: deliver due Looper messages, run Choreographer frame
     * callbacks, then traverse any ViewRootImpl that needs layout or draw.
     * Returns true if work was done.
     */
    fun doFrame(frameTimeNanos: Long): Boolean {
        this.frameTimeNanos = frameTimeNanos
        frameCount++
        var worked = false
        val nowMs = Looper.nativeNowMillis()
        // Like Android's Choreographer sync barrier, a scheduled traversal
        // (posted as a frame callback at attach) runs before ordinary messages
        // posted to the main Looper during onCreate; app code that reads
        // state resolved during the first measure (e.g. CoordinatorLayout
        // resolving child Behaviors) must see it.
        if (Choreographer.hasCallbacks()) {
            Choreographer.doFrame(frameTimeNanos)
            worked = true
        }
        val delivered = Looper.drainMain(nowMs, 64)
        if (delivered > 0) worked = true
        if (Looper.drainAll(nowMs, 64) > 0) worked = true
        // Run queued kotlinx.coroutines background tasks (Dispatchers.Default / IO):
        // the VM is single-threaded, so the daemon worker threads never run on their own.
        if (nativePumpBackgroundTasks(8) > 0) worked = true
        // Pump the host Android ALooper for this (main) thread: Flutter's platform/UI
        // fml::MessageLoopAndroid runs on the main thread and needs its timerfd callbacks
        // dispatched so UI tasks (AwaitVSync/…） execute.
        if (nativePumpPlatformLooper() >= 0) worked = true
        val top = getTopActivity()
        if (top != null) {
            val root = top.rootView
            if (root != null) {
                val v = root.getView()
                if (root.traversalScheduled || (v != null && (v.isLayoutRequested() || v.isDirty()))) {
                    root.performTraversals()
                    worked = true
                }
            }
        }
        // Synthetic input taps scheduled by the host (ANDR_TAPS="frame:x,y;...").
        var tappedThisFrame = false
        while (true) {
            val tap = nativeTakeTap(frameCount) ?: break
            val comma = tap.indexOf(',')
            if (comma > 0) {
                val x = tap.substring(0, comma).toFloat()
                val y = tap.substring(comma + 1).toFloat()
                val now = Looper.nativeNowMillis()
                if (top != null && top.rootView != null) {
                    InputDispatcher.dispatchTap(top.rootView, x, y, now, now)
                    worked = true
                    tappedThisFrame = true
                }
            }
        }
        // Synthetic text injection (ANDR_TEXTS="frame:id:text;..."): set text on
        // the view with that id, firing its text-watcher listeners.
        while (true) {
            val spec = nativeTakeText(frameCount) ?: break
            val comma = spec.indexOf(',')
            if (comma > 0) {
                val id = spec.substring(0, comma).toIntOrNull() ?: 0
                val text = spec.substring(comma + 1)
                val rv: android.view.View? = top?.rootView?.getView()
                val v: android.view.View? = rv?.findViewById(id)
                if (v == null) {
                    // View not present yet (activity still starting): retry next frame.
                    nativeScheduleText(frameCount + 1, id, text)
                } else if (v is android.widget.EditText) {
                    v.setText(text)
                    // Simulate the IME action (e.g. pressing Enter/Next on the
                    // soft keyboard) so server-check / login listeners fire.
                    if (System.getProperty("andr.noime") == null) {
                        try { v.fireEditorAction() } catch (e: Throwable) { }
                    }
                    worked = true
                    tappedThisFrame = true
                } else if (v is android.widget.TextView) {
                    v.setText(text)
                    worked = true
                }
            }
        }
        // Synthetic BACK presses (ANDR_BACKS="frame;..."): deliver KEYCODE_BACK
        // to the top activity (BackPressedDispatcher / Activity.onBackPressed).
        while (true) {
            if (!nativeTakeBack(frameCount)) break
            if (top != null) {
                try {
                    val key = android.view.KeyEvent(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.KEYCODE_BACK)
                    val handled = top.rootView?.dispatchKeyEvent(key) ?: false
                    if (!handled) top.onBackPressed()
                } catch (e: Throwable) { }
                worked = true
                tappedThisFrame = true
            }
        }
        // Headless WebView text tap (ANDR_WEBTAP="frame:label;..."): click the
        // element with that visible text in any WebView under the top activity.
        val webTapSpec = System.getProperty("andr.webtap")
        if (webTapSpec != null && webTapSpec.isNotEmpty() && top != null) {
            for (part in webTapSpec.split(';')) {
                val c = part.indexOf(':')
                if (c <= 0) continue
                val fr = part.substring(0, c).toIntOrNull() ?: continue
                if (fr > frameCount) continue
                val label = part.substring(c + 1)
                val rv = top.rootView?.getView() ?: continue
                fun findWebViews(v: android.view.View, out: MutableList<android.webkit.WebView>) {
                    if (v is android.webkit.WebView) out.add(v)
                    if (v is android.view.ViewGroup) {
                        for (i in 0 until v.getChildCount()) { val ch = v.getChildAt(i); if (ch != null) findWebViews(ch, out) }
                    }
                }
                val wvs = ArrayList<android.webkit.WebView>()
                findWebViews(rv, wvs)
                for (wv in wvs) {
                    try { if (wv.tapText(label)) { worked = true; tappedThisFrame = true } } catch (e: Throwable) { }
                }
            }
        }
        // A synthetic tap usually starts a click handler coroutine that schedules
        // more work (WorkManager workers, DB transactions) on the main Handler and
        // Dispatchers.Default/IO. Drain those chains without waiting for another
        // rendered frame; only after a tap so startup frames are unaffected.
        if (tappedThisFrame) pumpWork(80)
        flushPendingStarts()
        while (top != null && top.isFinishing() && !top.isDestroyed()) {
            val pending = pendingResultStarts.remove(top)
            val wasRoot = activities.size > 0 && activities.get(0) === top
            finish(top)
            if (pending != null && wasRoot) {
                try {
                    val target = Class.forName(pending.key).newInstance() as? Activity
                    if (target != null) startActivityWith(null, pending.intent, target)
                } catch (e: Throwable) { }
            }
            worked = true
            break
        }
        return worked
    }

    /**
     * Deliver ready main-Looper messages and drain kotlinx.coroutines background
     * queues without rendering a frame. Many app operations (WorkManager workers,
     * Room transactions, click-handler coroutines) are chains of coroutines that
     * bounce between the main Handler and Dispatchers.Default/IO; each hop needs
     * only message/queue pumping, not a full traversal. Returns the number of
     * rounds that made progress.
     */
    fun pumpWork(maxRounds: Int): Int {
        var rounds = 0
        while (rounds < maxRounds) {
            var worked = false
            // Deliver messages whose due time is within a short lookahead window
            // by passing a virtual "now" to the queue: the deterministic main
            // loop's clock only advances via sleepMillis(), so delayed
            // continuations (WorkManager executor postings / postDelayed chains)
            // would otherwise never become deliverable. Bounded so periodic /
            // daily timers cannot spin the loop.
            val nextWhen = Looper.nextAllWhen()
            val now0 = Looper.nativeNowMillis()
            var effNow = now0
            if (nextWhen != Long.MAX_VALUE && nextWhen > now0 && nextWhen - now0 <= 300000) effNow = nextWhen
            if (Looper.drainMain(effNow, 8) > 0) worked = true
            if (Looper.drainAll(effNow, 16) > 0) worked = true
            if (nativePumpBackgroundTasks(16) > 0) worked = true
            if (!worked) break
            rounds++
        }
        return rounds
    }

    /** Pump frames until the activity finishes, the looper is empty and no frames remain. */
    fun runMainLoop(maxFrames: Int, maxEmptyRounds: Int): Int {
        var frames = 0
        var emptyRounds = 0
        val frameNanos = 16666666L
        var nextFrameMs = Looper.nativeNowMillis()
        while (frames < maxFrames) {
            val nextWhen = Looper.nextAllWhen()
            val nowMs = Looper.nativeNowMillis()
            // Pace frames at ~60 Hz when a frame callback is pending, and wake
            // for the next due Looper message (postDelayed) whichever is first.
            var wakeAt = Long.MAX_VALUE
            if (Choreographer.hasCallbacks() || nativeHasPendingTaps()) wakeAt = nextFrameMs
            if (nextWhen < wakeAt) wakeAt = nextWhen
            // Pending java.util.Timer tasks (e.g. a splash-screen redirect timer):
            // jump the clock to the earliest due time so it fires promptly.
            val nextTimer = nativeNextTimerMs()
            if (nextTimer >= 0 && nextTimer < wakeAt) wakeAt = nextTimer
            // Never block the deterministic main loop for a far-future delayed
            // message (WorkManager/JobScheduler post minutes/hours ahead): cap
            // the wait to one frame interval and let the frame budget advance.
            if (wakeAt != Long.MAX_VALUE && wakeAt > nowMs) {
                val wait = wakeAt - nowMs
                sleepMillis(if (wait > 16) 16 else wait)
            }
            val nowNanos = Looper.nativeNowMillis() * 1000000L
            nextFrameMs = Looper.nativeNowMillis() + frameNanos / 1000000L
            val worked = doFrame(nowNanos)
            frames++
            if (worked) emptyRounds = 0 else emptyRounds++
            val top = getTopActivity()
            if (top == null) break
            val root = top.rootView
            val v = root?.getView()
            val pendingTraversal = root != null && (root.traversalScheduled || (v != null && (v.isLayoutRequested() || v.isDirty())))
            val hasDelayed = Looper.hasMainMessages() || Looper.nextAllWhen() != Long.MAX_VALUE
            val hasTimer = nativeNextTimerMs() >= 0
            if (!Choreographer.hasCallbacks() && !nativeHasPendingTaps() && !hasDelayed && !pendingTraversal && hasTimer) {
                // Nothing else to do: fast-forward the pending Timer so it fires now.
                nativeFireNextTimerNow()
            } else if (!Choreographer.hasCallbacks() && !nativeHasPendingTaps() && !hasDelayed && !pendingTraversal && !hasTimer && emptyRounds >= 2) break
        }
        pumpWork(4)
        logSnapshot("end")
        return frames
    }

    /** Structured state snapshot for scenario regression testing. */
    fun logSnapshot(tag: String) {
        val top = getTopActivity()
        val sb = StringBuilder()
        sb.append("SNAP ").append(tag).append(" frame=").append(frameCount)
        sb.append(" top=").append(top?.javaClass?.name ?: "none")
        sb.append(" stack=").append(activities.joinToString(",") { it.javaClass.name + (if (it.isFinishing()) "!" else "") + (if (it.isDestroyed()) "#" else "") })
        sb.append(" life=").append(getLifecycleLog().joinToString(","))
        val texts = ArrayList<String>()
        fun walk(v: View, depth: Int) {
            if (depth > 24) return
            if (v.getVisibility() != View.VISIBLE) return
            if (v is android.widget.TextView) {
                val t = v.getText()?.toString() ?: ""
                if (t.isNotEmpty()) texts.add((if (v.getId() != -1) v.getId().toString() else "-") + "=" + t.replace("\n", "\\n"))
            }
            if (v is android.view.ViewGroup) {
                for (i in 0 until v.getChildCount()) { val c = v.getChildAt(i); if (c != null) walk(c, depth + 1) }
            }
        }
        // Walk the top activity's rendered window (decor view), falling back to
        // the last activity that has a root view.
        var target: View? = top?.rootView?.getView() ?: top?.getDecorView()
        if (target == null) target = top?.getContentView()
        // Prefer an attached root that actually has child views (the top
        // activity may have finished content setup on a later frame).
        if (target != null && target is ViewGroup && target.getChildCount() == 0) {
            val r2 = top?.rootView?.getView()
            if (r2 != null && r2 is ViewGroup && r2.getChildCount() > 0) target = r2
        }
        if (target != null) walk(target, 0)
        sb.append(" texts=").append(texts.joinToString("|"))
        // SharedPreferences snapshot for persistence scenarios: dump the
        // process-wide store for this package (apps use named pref files).
        try {
            val ctx = top
            if (ctx != null) {
                val names = android.content.SharedPreferences.snapshotNames(ctx.packageName)
                val parts = ArrayList<String>()
                for (nm in names) {
                    val sp = ctx.getSharedPreferences(nm, 0)
                    val all: MutableMap<String, Any?>? = sp.getAll()
                    if (all != null) for (k in all.keys) parts.add(nm + ":" + k + "=" + all[k])
                }
                parts.sort()
                if (parts.isNotEmpty()) {
                    val pj = StringBuilder()
                    for (i in 0 until parts.size) { if (i > 0) pj.append(","); pj.append(parts[i]) }
                    sb.append(" prefs=").append(pj.toString())
                }
            }
        } catch (e: Throwable) { }
        sb.append(" finishing=").append(top?.isFinishing() == true)
        android.util.Log.i("SNAP", sb.toString())
    }

    fun getFrameCount(): Int = frameCount
    fun getFrameTimeNanos(): Long = frameTimeNanos
    external fun sleepMillis(ms: Long)
    external fun nativePumpBackgroundTasks(max: Int): Int
    external fun nativePumpPlatformLooper(): Int
    external fun nativeTakeTap(frame: Int): String?
    external fun nativeHasPendingTaps(): Boolean
    external fun nativeTakeText(frame: Int): String?
    external fun nativeScheduleText(frame: Int, id: Int, text: String)
    external fun nativeHasPendingTexts(): Boolean
    external fun nativeTakeBack(frame: Int): Boolean
    external fun nativeHasPendingBacks(): Boolean
    external fun nativeNextTimerMs(): Long
    external fun nativeFireNextTimerNow(): Boolean

    companion object {
        private var current: ActivityThread? = null
        /** Host hook for cross-app intents: maps an Intent to a new Activity instance. */
        var crossAppResolver: ((Intent) -> Activity?)? = null
        @JvmStatic fun setResolver(r: ((Intent) -> Activity?)?) { crossAppResolver = r }
        @JvmStatic fun reset() { current = null; applicationInstance = null; providersInstalled = false; android.content.ContentProvider.clearRegistry() }
        private var applicationInstance: Application? = null
        private var applicationBaseContext: Context? = null
        private var providersInstalled: Boolean = false
        @JvmStatic fun setApplicationBaseContext(c: Context?) { applicationBaseContext = c }
        @JvmStatic external fun nativeGetApplicationClass(): String

        /** Instantiate declared manifest <provider> classes and call attachInfo/onCreate. */
        @JvmStatic fun installProviders(app: Application) {
            if (providersInstalled) return
            providersInstalled = true
            val raw = try { android.content.pm.PackageManager(app).nativeGetProviders() } catch (e: Throwable) { return }
            for (entry in raw) {
                val parts = entry.split("|")
                if (parts.size < 2) continue
                // androidx.startup.InitializationProvider dispatches all declared
                // initializers through its own metadata. Run it when it declares
                // WorkManager (WorkManager setup) or ProcessLifecycleInitializer
                // (androidx.lifecycle ProcessLifecycleOwner, which apps such as
                // Nextcloud use for ON_START polling). Skip when neither is
                // declared to avoid running heavy unrelated startup code.
                if (parts[0].contains("androidx.startup.InitializationProvider")) {
                    val meta = if (parts.size >= 3) parts[2] else ""
                    if (!meta.contains("androidx.work.WorkManagerInitializer") && !meta.contains("androidx.lifecycle.ProcessLifecycleInitializer")) continue
                }
                val full = parts[0]
                val slash = full.indexOf("/")
                val clsName = if (slash >= 0) full.substring(slash + 1) else full
                try {
                    val cls = Class.forName(clsName)
                    val obj = cls.newInstance()
                    if (obj is android.content.ContentProvider) {
                        val info = android.content.pm.PackageManager(app).getProviderInfo(
                            android.content.ComponentName(app.packageName, clsName), 0)
                        obj.attachInfo(app, info)
                        val authorities = if (parts.size >= 2) parts[1] else info.authority
                        if (authorities.isNotEmpty()) android.content.ContentProvider.register(authorities, obj)
                        obj.onCreate()
                    }
                } catch (e: Throwable) { }
            }
        }
        @JvmStatic fun currentApplication(): Application {
            var a = applicationInstance
            if (a != null) return a
            val cls = try { nativeGetApplicationClass() } catch (e: Throwable) { "" }
            if (cls.isNotEmpty()) {
                try {
                    val obj = Class.forName(cls).newInstance()
                    if (obj is Application) { a = obj }
                } catch (e: Throwable) { }
            }
            if (a == null) a = Application()
            try {
                val realPkg = android.content.pm.PackageManager(null).nativeGetPackageName()
                if (realPkg.isNotEmpty()) a.packageName = realPkg
            } catch (e: Throwable) { }
            val top = current?.let { it.getTopActivity() }
            if (top != null && a.packageName.isEmpty()) a.packageName = top.packageName
            applicationInstance = a
            try { a.attachBaseContext(applicationBaseContext ?: android.content.Context(a)) } catch (e: Throwable) { }
            try { a.onCreate() } catch (e: Throwable) { }
            try { installProviders(a) } catch (e: Throwable) { }
            return a
        }
        @JvmStatic external fun nativeStartActivity(component: String, intent: String): String?
        @JvmStatic external fun nativeStartService(component: String, intent: String): String?
        @JvmStatic external fun nativeStopService(component: String): String?
        @JvmStatic fun currentActivityThread(): ActivityThread {
            var c = current
            if (c == null) { c = ActivityThread(); current = c }
            return c
        }
        @JvmStatic fun main(activity: Activity, intent: Intent?, maxFrames: Int): Int {
            val t = currentActivityThread()
            t.attach(activity, intent)
            return t.runMainLoop(maxFrames, 2)
        }
    }
}

/** Input dispatcher used by the runtime to feed touches/keys into the window. */
object InputDispatcher {
    @JvmStatic fun dispatchTouch(root: ViewRootImpl?, event: MotionEvent): Boolean {
        if (root == null) return false
        return root.dispatchTouchEvent(event)
    }
    @JvmStatic fun dispatchKey(root: ViewRootImpl?, keyCode: Int, action: Int): Boolean {
        if (root == null) return false
        val ev = android.view.KeyEvent(action, keyCode)
        return root.dispatchKeyEvent(ev)
    }
    @JvmStatic fun dispatchTap(root: ViewRootImpl?, x: Float, y: Float, downTime: Long, eventTime: Long): Boolean {
        val down = MotionEvent.obtain(downTime, eventTime, MotionEvent.ACTION_DOWN, x, y, 0)
        val up = MotionEvent.obtain(downTime, eventTime + 40, MotionEvent.ACTION_UP, x, y, 0)
        val a = dispatchTouch(root, down)
        val b = dispatchTouch(root, up)
        return a || b
    }
}
