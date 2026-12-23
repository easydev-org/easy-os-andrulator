package app.alpha

import android.app.Activity
import android.app.Notification
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 9 multi-app sample, app A ("app.alpha"). Run twice by the harness:
 *  - pass 1: inspect PackageManager registry (2 apps), check/request runtime
 *    permissions, write SharedPreferences, post a notification, start app B
 *    through a cross-app Intent.
 *  - pass 2 (fresh VM, same persistent prefs store): verify prefs persisted,
 *    prefs of app B are invisible, cross-app request was scheduled, then PASS.
 */
class MainActivity : Activity() {
    private val sp get() = getSharedPreferences("state", Context.MODE_PRIVATE)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pm = getPackageManager()
        val me = packageName
        val apps = pm.getInstalledPackages(0)
        var names = ""
        for (p in apps) names += p.packageName + ","
        Log.i("p9a", "pkg=$me installed=" + apps.size + " names=" + names)

        // permissions
        val cam = "android.permission.CAMERA"
        val net = "android.permission.INTERNET"
        val rec = "android.permission.RECORD_AUDIO"
        Log.i("p9a", "perm before camera=" + checkSelfPermission(cam) + " internet=" + checkSelfPermission(net) + " audio=" + checkSelfPermission(rec))
        requestPermissions(arrayOf(cam), 7)
        Log.i("p9a", "perm after camera=" + checkSelfPermission(cam) + " audio=" + checkSelfPermission(rec))

        val launch = sp.getInt("launch", 0) + 1
        sp.edit().putInt("launch", launch).putString("who", me).apply()
        Log.i("p9a", "prefs launch=" + launch + " who=" + sp.getString("who", ""))
        if (launch == 1) {
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val n = Notification.Builder(this).setContentTitle("alpha").setContentText("hello").build()
            nm.notify(1, n)
            Log.i("p9a", "notified=" + nm.getPosted().size)
            val i = Intent(Intent.ACTION_VIEW).setComponent("app.beta/.MainActivity").putExtra("from", "alpha")
            startActivity(i)
            // record the cross-app outcome so pass 2 can validate it
            sp.edit().putString("cross", lastStartResult ?: "none").apply()
            val cr = lastStartResult ?: "none"
            sp.edit().putString("cross", cr).apply()
            Log.i("p9a", "cross result=" + cr)
        } else {
            // pass 2: check isolation and persisted data
            val cross = sp.getString("cross", "")
            val seen = HashSet<String>()
            val p2 = pm.getInstalledPackages(0)
            var betaLabel = ""
            for (p in p2) if (p.packageName == "app.beta") betaLabel = p.applicationInfo?.loadLabel(pm)?.toString() ?: ""
            val ok = apps.size == 2 && names.contains("app.alpha") && names.contains("app.beta") &&
                sp.getInt("launch", 0) == 2 && sp.getString("who", "") == "app.alpha" &&
                (cross ?: "").contains("scheduled:") && (cross ?: "").contains("app.beta") && betaLabel.length > 0 &&
                checkSelfPermission("android.permission.RECORD_AUDIO") == -1
            Log.i("p9a", "pass2 ok=" + ok + " cross=" + cross + " beta=" + betaLabel)
            if (ok) Log.i("p9", "PHASE9_MULTI_APP_PASS") else Log.i("p9", "PHASE9_MULTI_APP_FAIL")
        }

        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF226622.toInt())
        root.addView(v)
        setContentView(root)
    }
}
