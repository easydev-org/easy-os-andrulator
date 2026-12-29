// ABI client: android.net real state through the public SDK surface
// (TrafficStats thread tag/op count/socket tagging, ConnectivityManager
// active network/network active listeners/restrict background/NetworkCallback
// delivery, WifiManager locks/connection/DHCP/throttle, NetworkInfo).
fun main() {
    // TrafficStats thread tag + operation count
    android.net.TrafficStats.clearThreadStatsTag()
    println("ts.clear=" + android.net.TrafficStats.getThreadStatsTag())
    android.net.TrafficStats.setThreadStatsTag(0x42)
    println("ts.tag=" + android.net.TrafficStats.getThreadStatsTag())
    android.net.TrafficStats.incrementOperationCount(3)
    android.net.TrafficStats.incrementOperationCount(0x42, 2)
    println("ts.tag2=" + android.net.TrafficStats.getThreadStatsTag())
    android.net.TrafficStats.clearThreadStatsTag()
    println("ts.cleared=" + android.net.TrafficStats.getThreadStatsTag())

    // ConnectivityManager
    val cm = android.app.Application().getSystemService(android.content.Context.CONNECTIVITY_SERVICE) as android.net.ConnectivityManager
    println("cm.metered=" + cm.isActiveNetworkMetered() + " restrict=" + cm.getRestrictBackgroundStatus())
    val activeListener = object : android.net.ConnectivityManager.OnNetworkActiveListener {
        override fun onNetworkActive() { }
    }
    cm.addDefaultNetworkActiveListener(activeListener)
    cm.removeDefaultNetworkActiveListener(activeListener)
    println("cm.activeListener=ok")

    var available = 0; var capsChanged = 0; var blocked = 0
    val cb = object : android.net.ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: android.net.Network) { available++ }
        override fun onCapabilitiesChanged(network: android.net.Network, caps: android.net.NetworkCapabilities) { capsChanged++ }
        override fun onBlockedStatusChanged(network: android.net.Network, isBlocked: Boolean) { blocked++ }
    }
    val req = android.net.NetworkRequest.Builder()
        .addCapability(android.net.NetworkCapabilities.NET_CAPABILITY_INTERNET)
        .addTransportType(android.net.NetworkCapabilities.TRANSPORT_WIFI)
        .build()
    cm.registerNetworkCallback(req, cb)
    println("cm.cb=" + available + "," + capsChanged + "," + blocked)
    cm.unregisterNetworkCallback(cb)

    // NetworkInfo
    val ni = android.net.NetworkInfo(1, 13, "MOBILE", "LTE")
    println("ni=" + ni.getType() + "," + ni.getSubtype() + "," + ni.getSubtypeName() + "," + ni.isRoaming() + "," + ni.isConnected() + "," + ni.getState())

    // WifiManager
    val wm = android.app.Application().getSystemService(android.content.Context.WIFI_SERVICE) as android.net.wifi.WifiManager
    println("wifi=" + wm.isWifiEnabled() + "," + wm.getWifiState() + " throttle=" + wm.isScanThrottleEnabled())
    wm.setWifiEnabled(false)
    println("wifi.off=" + wm.isWifiEnabled() + "," + wm.getWifiState())
    wm.setWifiEnabled(true)
    val lock = wm.createWifiLock(android.net.wifi.WifiManager.WIFI_MODE_FULL_HIGH_PERF, "tag")
    lock.acquire()
    println("wifi.lock=" + lock.isHeld() + " " + lock)
    lock.release()
    println("wifi.lockReleased=" + lock.isHeld() + " conn=" + (wm.getConnectionInfo() != null) + " dhcp=" + (wm.getDhcpInfo() != null))

    println("END")
}
