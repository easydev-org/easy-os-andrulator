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
    open fun onBind(intent: Intent?): IBinder? = null
    open fun onRebind(intent: Intent?) { }
    open fun onUnbind(intent: Intent?): Boolean = false
    open fun onDestroy() { destroyed = true }
    open fun onTaskRemoved(rootIntent: Intent?) { }
    open fun dump(fd: java.io.FileDescriptor?, writer: java.io.PrintWriter?, args: Array<String>?) { }
    open fun startForeground(id: Int, notification: Notification?) { }
    open fun startForeground(id: Int, notification: Notification?, type: Int) { }
    open fun stopForeground(flags: Int) { }
    open fun stopForeground(remove: Boolean) { }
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

