package app.beta

import android.app.Activity
import android.app.Service
import android.content.Intent
import android.os.Bundle
import android.util.Log

/** Service hosted in app.beta's own process/task (separate from app.alpha). */
class WorkerService : Service() {
    override fun onCreate() {
        super.onCreate()
        Log.i("p14", "worker service created pkg=" + packageName)
    }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val job = intent?.getStringExtra("job") ?: "none"
        Log.i("p14", "worker service start job=" + job + " id=" + startId + " pkg=" + packageName)
        Log.i("p14", "SVC_OK")
        return START_NOT_STICKY
    }
}

