package app.alpha

import android.app.Activity
import android.app.LocalBinder
import android.app.Service
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.Bundle
import android.os.IBinder
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager

/** Local same-process service (lifecycle + binding test). */
class EchoService : Service() {
    var starts: Int = 0
    override fun onCreate() {
        super.onCreate()
        Log.i("p14", "echo service created pkg=" + packageName)
    }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        starts++
        Log.i("p14", "echo service start#" + starts + " id=" + startId)
        return START_STICKY
    }
    override fun onBind(intent: Intent?): IBinder? = LocalBinder(this)
    override fun onDestroy() {
        super.onDestroy()
        Log.i("p14", "echo service destroyed")
    }
}

/**
 * Phase 14: Service and WindowManager process separation.
 *  - same-process startService/bindService/stopService lifecycle
 *  - cross-process startService to app.beta/.WorkerService -> host schedules it
 *    in its own easyos task (own address space + VM)
 *  - WindowManager singleton shared by getSystemService(WINDOW_SERVICE),
 *    getWindowManager() and the Activity's decor view registration
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // WindowManager: one system instance shared across contexts/activities
        val wm1 = getSystemService(Context.WINDOW_SERVICE) as WindowManager
        val wm2 = getWindowManager()
        val wmSame = wm1 === wm2
        val focused = wm1.getCurrentFocus()
        val attached = wm1.getAttachedViews().size
        Log.i("p14", "wm same=" + wmSame + " attached=" + attached + " focus=" + (focused != null) +
            " display=" + wm1.getDisplayWidth() + "x" + wm1.getDisplayHeight())

        // same-process service lifecycle. As on Android, bindService delivers
        // onServiceConnected asynchronously on the main Looper, so the bind
        // result is checked from the callback (delivered by the frame pump)
        // rather than synchronously in onCreate.
        val svcIntent = Intent().setComponent("app.alpha/.EchoService")
        val svc = startService(svcIntent) as? EchoService
        var connected = ""
        bindService(svcIntent, object : ServiceConnection() {
            override fun onServiceConnected(name: ComponentName?, binder: IBinder?) {
                val lb = binder as? LocalBinder
                connected = if (lb != null) "binder:" + lb.getService().javaClass.name else "none"
                val svcOk = svc != null && svc.isCreated() && svc.starts == 1 && connected.contains("EchoService")
                val stopped = stopService(svcIntent)
                val destroyOk = svc != null && svc.isDestroyed() && stopped
                Log.i("p14", "svcOk=" + svcOk + " stopped=" + stopped + " destroyOk=" + destroyOk + " connected=" + connected)
                val ok = wmSame && attached >= 1 && focused != null && svcOk && destroyOk
                if (ok) Log.i("p14", "PHASE14_SERVICES_PASS") else Log.i("p14", "PHASE14_SERVICES_FAIL")
            }
            override fun onServiceDisconnected(name: ComponentName?) { }
        }, 0)

        // cross-process service: hosted in its own task on easyos
        val cross = startService(Intent().setComponent("app.beta/.WorkerService").putExtra("job", "sync"))
        Log.i("p14", "cross service result=" + (cross?.toString() ?: "none"))

        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF334466.toInt())
        root.addView(v)
        setContentView(root)
    }
}
