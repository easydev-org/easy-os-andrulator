package android.net.wifi

import andru.stub.Stub

open class WifiManager {
    private var wifiEnabledValue: Boolean = true
    private var scanThrottleEnabledValue: Boolean = false
    private var wifiStateValue: Int = 3
    private var connectionInfoValue: Any? = null
    private var dhcpInfoValue: Any? = null
    private val wifiLocks: ArrayList<WifiManager.WifiLock> = ArrayList()
    constructor()
    open fun isWifiEnabled(): Boolean = wifiEnabledValue
    open fun setWifiEnabled(enabled: Boolean): Boolean { wifiEnabledValue = enabled; wifiStateValue = if (enabled) 3 else 1; return true }
    open fun isScanThrottleEnabled(): Boolean = scanThrottleEnabledValue
    fun setScanThrottleEnabled(b: Boolean) { scanThrottleEnabledValue = b }
    open fun getWifiState(): Int = wifiStateValue
    open fun startScan(): Boolean = true
    open fun getScanResults(): MutableList<Any?> = ArrayList()
    open fun getConnectionInfo(): Any? {
        if (connectionInfoValue == null) {
            // WifiInfo-like object: SSID "", BSSID, networkId, linkSpeed, rssi, ipAddress
            val wi = object : Any() {
                @JvmField val ssid: String = ""
                @JvmField val bssid: String = "00:00:00:00:00:00"
                @JvmField val networkId: Int = -1
                @JvmField val linkSpeed: Int = -1
                @JvmField val rssi: Int = -55
                @JvmField val ipAddress: Int = 0
                override fun toString(): String = "WifiInfo{ssid=$ssid, rssi=$rssi}"
            }
            connectionInfoValue = wi
        }
        return connectionInfoValue
    }
    fun setConnectionInfo(info: Any?) { connectionInfoValue = info }
    open fun createWifiLock(lockType: Int, tag: String?): Any? {
        val wl = WifiManager.WifiLock(lockType, tag ?: ""); wifiLocks.add(wl); return wl
    }
    fun getWifiLockCount(): Int = wifiLocks.size
    open fun getDhcpInfo(): Any? {
        if (dhcpInfoValue == null) dhcpInfoValue = WifiManager.DhcpInfo()
        return dhcpInfoValue
    }
    fun setDhcpInfo(info: Any?) { dhcpInfoValue = info }
    open class WifiLock internal constructor(internal val lockType: Int, internal val tag: String) {
        private var held: Boolean = false
        private var referenceCounted: Boolean = true
        private var refCount: Int = 0
        private var workSource: Any? = null
        open fun acquire() { if (!held) { held = true; refCount = 1 } else if (referenceCounted) refCount++ }
        open fun release() { if (held) { refCount--; if (refCount <= 0) { held = false; refCount = 0 } } }
        open fun setReferenceCounted(b: Boolean) { referenceCounted = b }
        open fun isHeld(): Boolean = held
        open fun setWorkSource(ws: Any?) { workSource = ws }
        fun getLockType(): Int = lockType
        fun getTag(): String = tag
        fun getRefCount(): Int = refCount
        override fun toString(): String = "WifiLock{type=$lockType, tag=$tag, held=$held}"
    }
    open class DhcpInfo {
        @JvmField var dns1: Int = 0
        @JvmField var dns2: Int = 0
        @JvmField var gateway: Int = 0
        @JvmField var ipAddress: Int = 0
        @JvmField var leaseDuration: Int = 0
        @JvmField var netmask: Int = 0
        @JvmField var serverAddress: Int = 0
        constructor()
        override fun toString(): String = "DhcpInfo{ip=$ipAddress, gateway=$gateway}"
    }
    companion object {
        const val WIFI_STATE_DISABLED = 1
        const val WIFI_STATE_ENABLED = 3
        const val WIFI_MODE_FULL = 1
        const val WIFI_MODE_FULL_HIGH_PERF = 3
        const val WIFI_MODE_FULL_LOW_LATENCY = 4
    }
}
