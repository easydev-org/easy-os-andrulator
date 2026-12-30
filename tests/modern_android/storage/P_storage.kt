package app.storage

import android.accounts.Account
import android.accounts.AccountManager
import android.app.Activity
import android.os.Bundle
import android.util.Log

/** A3/A9 storage probe: AccountManager accounts + SharedPreferences survive a process restart
 *  (run 1 writes, run 2 with the same ANDR_DATA_DIR reads back). */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val am = AccountManager.get(this)
        val mode = getSharedPreferences("probe", 0).getString("phase", "init") ?: "init"
        if (mode != "written") {
            val acc = Account("alice", "com.nextcloud.client")
            am.addAccountExplicitly(acc, "secret-token", Bundle().apply { putString("user", "alice") })
            am.setUserData(acc, "server", "https://cloud.example.com")
            getSharedPreferences("probe", 0).edit().putString("phase", "written").putInt("count", 7).commit()
            Log.i("storage", "run=write accounts=" + am.getAccounts().size + " phase=" + mode)
        } else {
            val accounts = am.getAccounts()
            val found = accounts.firstOrNull { it.name == "alice" && it.type == "com.nextcloud.client" }
            val pw = am.getPassword(found)
            val srv = am.getUserData(found, "server")
            val count = getSharedPreferences("probe", 0).getInt("count", -1)
            Log.i("storage", "run=read accounts=" + accounts.size + " found=" + (found != null) + " pw=" + pw + " server=" + srv + " count=" + count)
            if (found != null && pw == "secret-token" && srv == "https://cloud.example.com" && count == 7) Log.i("storage", "A3_STORAGE_PASS")
            else Log.i("storage", "A3_STORAGE_FAIL")
        }
    }
}
