package app.hello

import android.app.Activity
import android.content.Context
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 12: persistent, disk-backed SharedPreferences on easyos.
 * The harness boots easyos twice with the same virtio-blk disk image:
 *  - boot 1: store is blank; the app writes boots=1 and the server persists it
 *    to the disk through the ring-3 virtio-blk driver.
 *  - boot 2: the server loads the store from disk before running the app, so
 *    the app sees boots=1 and writes boots=2 -> PHASE12_STORAGE_PASS.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val sp = getSharedPreferences("boot", Context.MODE_PRIVATE)
        val before = sp.getInt("boots", 0)
        val n = before + 1
        sp.edit().putInt("boots", n).putString("last", "boot" + n).apply()
        // read back through a fresh handle to exercise load-from-store too
        val sp2 = getSharedPreferences("boot", Context.MODE_PRIVATE)
        val after = sp2.getInt("boots", -1)
        val last = sp2.getString("last", "")
        Log.i("p12", "before=" + before + " after=" + after + " last=" + last + " file=" + getFilesDirPath())
        if (n >= 2 && after == n && last == "boot" + n) {
            Log.i("p12", "PHASE12_STORAGE_PASS")
        } else if (n == 1) {
            Log.i("p12", "PHASE12_FIRST_BOOT")
        } else {
            Log.i("p12", "PHASE12_STORAGE_FAIL")
        }
        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF448844.toInt())
        root.addView(v)
        setContentView(root)
    }
}
