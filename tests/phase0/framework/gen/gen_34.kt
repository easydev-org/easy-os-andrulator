package android.net.wifi

import andru.stub.Stub

open class WifiManager {
    constructor()
    open fun isWifiEnabled(): Boolean = true
    open fun setWifiEnabled(enabled: Boolean): Boolean = true
    open fun isScanThrottleEnabled(): Boolean = false
    open fun getWifiState(): Int = 3
    open fun startScan(): Boolean = true
    open fun getScanResults(): MutableList<Any?> = ArrayList()
    open fun getConnectionInfo(): Any? = null
    open fun createWifiLock(lockType: Int, tag: String?): Any? = null
    open fun getDhcpInfo(): Any? = null
    companion object {
        const val WIFI_STATE_DISABLED = 1
        const val WIFI_STATE_ENABLED = 3
    }
}
