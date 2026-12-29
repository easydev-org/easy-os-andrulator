package android.app

import android.content.Context
import android.content.Intent
import android.os.Binder
import android.os.IBinder

open class Service : Context() {
    private var baseContext: Context? = null
    private var intentValue: Intent? = null
    private var created: Boolean = false
    private var destroyed: Boolean = false
    private var binderValue: IBinder? = null
    fun attachBaseContext(c: Context) { baseContext = c; packageName = c.packageName; applicationContext = c.applicationContext }
    fun getBaseContext(): Context? = baseContext
    /** android.app.Service.getApplication(): the process-wide Application
     *  instance (Dagger's AndroidInjection.inject(Service) casts it to
     *  HasAndroidInjector). */
    open fun getApplication(): Application = ActivityThread.currentApplication()
    open fun onCreate() { created = true }
    open fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int { intentValue = intent; return START_STICKY }
    private var foregroundId: Int = 0
    private var foregroundNotification: Notification? = null
    private var foregroundActive: Boolean = false
    private var foregroundFlags: Int = 0
    private var lastUnbound: Boolean = false
    private var rebindCount: Int = 0
    private var taskRemovedIntent: Intent? = null
    private var dumpCount: Int = 0
    open fun onBind(intent: Intent?): IBinder? = null
    open fun onRebind(intent: Intent?) { rebindCount += 1 }
    open fun onUnbind(intent: Intent?): Boolean { lastUnbound = true; return false }
    open fun onDestroy() { destroyed = true; foregroundActive = false }
    open fun onTaskRemoved(rootIntent: Intent?) { taskRemovedIntent = rootIntent }
    open fun dump(fd: java.io.FileDescriptor?, writer: java.io.PrintWriter?, args: Array<String>?) { dumpCount += 1 }
    open fun startForeground(id: Int, notification: Notification?) { foregroundId = id; foregroundNotification = notification; foregroundActive = true }
    open fun startForeground(id: Int, notification: Notification?, type: Int) { foregroundId = id; foregroundNotification = notification; foregroundActive = true }
    open fun stopForeground(flags: Int) { foregroundFlags = flags; foregroundActive = false }
    open fun stopForeground(remove: Boolean) { stopForeground(if (remove) 1 else 0) }
    fun stopSelf() { destroyed = true }
    fun stopSelf(startId: Int) { destroyed = true }
    fun getIntent(): Intent? = intentValue
    fun isCreated(): Boolean = created
    fun isDestroyed(): Boolean = destroyed
    internal fun runCreate() { onCreate() }
    internal fun runStart(intent: Intent?, flags: Int, startId: Int): Int = onStartCommand(intent, flags, startId)
    internal fun runBind(intent: Intent?): IBinder? { binderValue = onBind(intent); return binderValue }
    internal fun runUnbind(intent: Intent?): Boolean = onUnbind(intent)
    internal fun runDestroy() { onDestroy() }
    companion object {
        @JvmField val START_STICKY = 1
        @JvmField val START_NOT_STICKY = 2
        @JvmField val START_REDELIVER_INTENT = 3
        @JvmField val START_STICKY_COMPATIBILITY = 0
        @JvmField val STOP_FOREGROUND_REMOVE = 1
    }
}

open class IntentService(private val workerName: String) : Service() {
    open fun onHandleIntent(intent: Intent?) { }
    override fun onCreate() { super.onCreate() }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        onHandleIntent(intent)
        return START_NOT_STICKY
    }
}

/** Local binder carrying a service endpoint description. */
class LocalBinder(private val owner: Service) : Binder() {
    fun getService(): Service = owner
    override fun toString(): String = "LocalBinder(" + owner.javaClass.name + ")"
}

