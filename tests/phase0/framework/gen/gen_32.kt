package android.net

import andru.stub.Stub

open class ConnectivityManager {
    private val callbacks: ArrayList<Pair<android.net.NetworkRequest?, android.net.ConnectivityManager.NetworkCallback>> = ArrayList()
    private val defaultCallbacks: ArrayList<android.net.ConnectivityManager.NetworkCallback> = ArrayList()
    constructor()
    private fun activeNetwork(): android.net.Network = android.net.Network(1)
    open fun getActiveNetwork(): android.net.Network = activeNetwork()
    open fun getActiveNetworkInfo(): android.net.NetworkInfo = android.net.NetworkInfo(1)
    open fun getNetworkInfo(i: Int): android.net.NetworkInfo = android.net.NetworkInfo(i)
    open fun getNetworkInfo(network: android.net.Network?): android.net.NetworkInfo = android.net.NetworkInfo(1)
    open fun requestNetwork(request: android.net.NetworkRequest?, callback: android.net.ConnectivityManager.NetworkCallback?) {
        if (callback != null) { val net = activeNetwork(); try { callback.onAvailable(net) } catch (e: Throwable) { }; try { callback.onCapabilitiesChanged(net, getNetworkCapabilities(net)!!) } catch (e: Throwable) { } }
    }
    open fun getNetworkCapabilities(network: android.net.Network?): android.net.NetworkCapabilities {
        if (network == null) return android.net.NetworkCapabilities()
        val caps = android.net.NetworkCapabilities()
        caps.internet = true
        caps.validated = true
        caps.notMetered = true
        return caps
    }
    open fun isActiveNetworkMetered(): Boolean = activeNetworkMeteredValue
    open fun registerNetworkCallback(request: android.net.NetworkRequest, callback: android.net.ConnectivityManager.NetworkCallback) {
        callbacks.add(Pair(request, callback))
        val net = activeNetwork()
        try { callback.onAvailable(net) } catch (e: Throwable) { }
        try { callback.onCapabilitiesChanged(net, getNetworkCapabilities(net)!!) } catch (e: Throwable) { }
        try { callback.onBlockedStatusChanged(net, false) } catch (e: Throwable) { }
    }
    open fun registerDefaultNetworkCallback(callback: android.net.ConnectivityManager.NetworkCallback) {
        defaultCallbacks.add(callback)
        val net = activeNetwork()
        try { callback.onAvailable(net) } catch (e: Throwable) { }
        try { callback.onCapabilitiesChanged(net, getNetworkCapabilities(net)!!) } catch (e: Throwable) { }
        try { callback.onBlockedStatusChanged(net, false) } catch (e: Throwable) { }
    }
    open fun unregisterNetworkCallback(callback: android.net.ConnectivityManager.NetworkCallback) {
        callbacks.removeAll { it.second === callback }
        defaultCallbacks.remove(callback)
    }
    private val defaultNetworkActiveListeners: ArrayList<Any?> = ArrayList()
    private var activeNetworkMeteredValue: Boolean = false
    private var restrictBackgroundStatusValue: Int = 0
    fun setActiveNetworkMetered(b: Boolean) { activeNetworkMeteredValue = b }
    fun setRestrictBackgroundStatus(s: Int) { restrictBackgroundStatusValue = s }
    open fun addDefaultNetworkActiveListener(l: Any?) { if (l != null && !defaultNetworkActiveListeners.contains(l)) defaultNetworkActiveListeners.add(l) }
    open fun removeDefaultNetworkActiveListener(l: Any?) { defaultNetworkActiveListeners.remove(l) }
    fun getDefaultNetworkActiveListenerCount(): Int = defaultNetworkActiveListeners.size
    open fun getRestrictBackgroundStatus(): Int = restrictBackgroundStatusValue

    open class NetworkCallback {
        private var availableCount: Int = 0
        private var lostCount: Int = 0
        private var capabilitiesCount: Int = 0
        private var linkPropertiesCount: Int = 0
        private var unavailableCount: Int = 0
        private var blockedCount: Int = 0
        private var lastBlocked: Boolean = false
        private var lastNetwork: android.net.Network? = null
        private var lastCapabilities: android.net.NetworkCapabilities? = null
        private var lastLinkProperties: Any? = null
        constructor()
        open fun onAvailable(network: android.net.Network) { availableCount++; lastNetwork = network }
        open fun onLost(network: android.net.Network) { lostCount++; lastNetwork = network }
        open fun onCapabilitiesChanged(network: android.net.Network, networkCapabilities: android.net.NetworkCapabilities) { capabilitiesCount++; lastCapabilities = networkCapabilities }
        open fun onLinkPropertiesChanged(network: android.net.Network, linkProperties: Any?) { linkPropertiesCount++; lastLinkProperties = linkProperties }
        open fun onUnavailable() { unavailableCount++ }
        open fun onBlockedStatusChanged(network: android.net.Network, blocked: Boolean) { blockedCount++; lastBlocked = blocked }
        fun getAvailableCount(): Int = availableCount
        fun getLostCount(): Int = lostCount
        fun getCapabilitiesChangedCount(): Int = capabilitiesCount
        fun getLinkPropertiesChangedCount(): Int = linkPropertiesCount
        fun getUnavailableCount(): Int = unavailableCount
        fun getBlockedStatusChangedCount(): Int = blockedCount
        fun isLastBlocked(): Boolean = lastBlocked
        fun getLastNetwork(): android.net.Network? = lastNetwork
        fun getLastCapabilities(): android.net.NetworkCapabilities? = lastCapabilities
        fun getLastLinkProperties(): Any? = lastLinkProperties
    }
}

open class Network {
    private val netId: Int
    constructor() { netId = 1 }
    constructor(id: Int) { netId = id }
    fun getNetworkHandle(): Long = netId.toLong()
    override fun hashCode(): Int = netId
    override fun equals(other: Any?): Boolean = other is android.net.Network && other.netId == netId
    override fun toString(): String = "Network(" + netId + ")"
}

open class NetworkCapabilities {
    var internet: Boolean = false
    var validated: Boolean = false
    var notMetered: Boolean = false
    var metered: Boolean = true
    var transportWifi: Boolean = true
    var transportCellular: Boolean = false
    var transportEthernet: Boolean = false
    var transportVpn: Boolean = false
    constructor()
    open fun hasCapability(c: Int): Boolean = when (c) {
        12, 13, 14, 15, 16 -> internet
        NET_CAPABILITY_NOT_METERED -> notMetered
        NET_CAPABILITY_NOT_RESTRICTED, NET_CAPABILITY_NOT_VPN -> true
        NET_CAPABILITY_NOT_ROAMING -> true
        else -> false
    }
    open fun hasTransport(t: Int): Boolean = when (t) {
        TRANSPORT_WIFI -> transportWifi
        TRANSPORT_CELLULAR -> transportCellular
        TRANSPORT_ETHERNET -> transportEthernet
        TRANSPORT_VPN -> transportVpn
        TRANSPORT_BLUETOOTH -> false
        else -> false
    }
    companion object {
        const val NET_CAPABILITY_INTERNET = 12
        const val NET_CAPABILITY_NOT_METERED = 11
        const val NET_CAPABILITY_NOT_RESTRICTED = 13
        const val NET_CAPABILITY_NOT_VPN = 15
        const val NET_CAPABILITY_VALIDATED = 16
        const val NET_CAPABILITY_NOT_ROAMING = 18
        const val TRANSPORT_CELLULAR = 0
        const val TRANSPORT_WIFI = 1
        const val TRANSPORT_BLUETOOTH = 2
        const val TRANSPORT_ETHERNET = 3
        const val TRANSPORT_VPN = 4
    }
}

open class NetworkRequest {
    private var capsValue: IntArray = IntArray(0)
    private var transportValues: IntArray = IntArray(0)
    constructor()
    internal constructor(caps: IntArray, transports: IntArray) { capsValue = caps; transportValues = transports }
    open fun hasCapability(c: Int): Boolean = capsValue.contains(c)
    open fun hasTransport(t: Int): Boolean = transportValues.contains(t)
    open fun getCapabilities(): IntArray = capsValue
    open fun getTransportTypes(): IntArray = transportValues
    open fun canBeSatisfiedBy(caps: android.net.NetworkCapabilities?): Boolean {
        if (caps == null) return false
        for (c in capsValue) { if (!caps.hasCapability(c)) return false }
        if (transportValues.isNotEmpty()) {
            var any = false
            for (t in transportValues) { if (caps.hasTransport(t)) { any = true; break } }
            if (!any) return false
        }
        return true
    }
    class Builder {
        private val caps = ArrayList<Int>()
        private val transports = ArrayList<Int>()
        fun addCapability(c: Int): Builder { if (!caps.contains(c)) caps.add(c); return this }
        fun removeCapability(c: Int): Builder { caps.remove(c); return this }
        fun addTransportType(t: Int): Builder { if (!transports.contains(t)) transports.add(t); return this }
        fun removeTransportType(t: Int): Builder { transports.remove(t); return this }
        fun setUsesForcedMetered(b: Boolean): Builder { return this }
        fun build(): NetworkRequest = NetworkRequest(caps.toIntArray(), transports.toIntArray())
    }
    companion object {
        const val NET_CAPABILITY_INTERNET = 12
        const val NET_CAPABILITY_NOT_METERED = 11
        const val NET_CAPABILITY_VALIDATED = 16
    }
}

open class NetworkInfo {
    private val typeValue: Int
    private var subtypeValue: Int = 0
    private var typeNameValue: String = "WIFI"
    private var subtypeNameValue: String = ""
    private var roamingValue: Boolean = false
    private var connectedValue: Boolean = true
    private var availableValue: Boolean = true
    private var failoverValue: Boolean = false
    private var stateValue: NetworkInfo.State = NetworkInfo.State.CONNECTED
    private var detailedStateValue: NetworkInfo.DetailedState = NetworkInfo.DetailedState.CONNECTED
    private var reasonValue: String? = null
    constructor() { typeValue = 0 }
    constructor(type: Int) { typeValue = type }
    constructor(type: Int, subtype: Int, typeName: String?, subtypeName: String?) {
        typeValue = type; subtypeValue = subtype
        if (typeName != null) typeNameValue = typeName
        if (subtypeName != null) subtypeNameValue = subtypeName
    }
    internal constructor(type: Int, subtype: Int, roaming: Boolean, connected: Boolean) {
        typeValue = type; subtypeValue = subtype; roamingValue = roaming; connectedValue = connected
        stateValue = if (connected) NetworkInfo.State.CONNECTED else NetworkInfo.State.DISCONNECTED
        detailedStateValue = if (connected) NetworkInfo.DetailedState.CONNECTED else NetworkInfo.DetailedState.DISCONNECTED
    }
    open fun getType(): Int = typeValue
    open fun isConnected(): Boolean = connectedValue
    open fun isConnectedOrConnecting(): Boolean = connectedValue || stateValue == NetworkInfo.State.CONNECTING
    open fun isAvailable(): Boolean = availableValue
    open fun isFailover(): Boolean = failoverValue
    open fun isRoaming(): Boolean = roamingValue
    open fun getState(): NetworkInfo.State = stateValue
    open fun getDetailedState(): NetworkInfo.DetailedState = detailedStateValue
    open fun getReason(): String? = reasonValue
    open fun getSubtype(): Int = subtypeValue
    fun getSubtypeName(): String = if (subtypeNameValue.isNotEmpty()) subtypeNameValue else when (subtypeValue) { 1 -> "GPRS"; 2 -> "EDGE"; 3 -> "UMTS"; 13 -> "LTE"; 20 -> "NR"; else -> "" }
    fun setSubtype(s: Int) { subtypeValue = s }
    fun setRoaming(b: Boolean) { roamingValue = b }
    fun setConnected(b: Boolean) { connectedValue = b; stateValue = if (b) NetworkInfo.State.CONNECTED else NetworkInfo.State.DISCONNECTED }
    open fun getTypeName(): String = typeNameValue
    enum class State { CONNECTING, CONNECTED, DISCONNECTING, DISCONNECTED, SUSPENDED, UNKNOWN }
    enum class DetailedState { IDLE, SCANNING, CONNECTING, AUTHENTICATING, OBTAINING_IPADDR, CONNECTED, SUSPENDED, DISCONNECTING, DISCONNECTED, FAILED, BLOCKED, VERIFYING_POOR_LINK, CAPTIVE_PORTAL_CHECK }
}

open class TrafficStats {
    constructor()
    companion object {
        private var threadStatsTag: Int = 0
        private var operationCount: Int = 0
        private val taggedSockets: ArrayList<Any?> = ArrayList()
        private val taggedDatagramSockets: ArrayList<Any?> = ArrayList()
        @JvmStatic fun clearThreadStatsTag() { threadStatsTag = 0 }
        @JvmStatic fun getThreadStatsTag(): Int = threadStatsTag
        @JvmStatic fun incrementOperationCount(operationCount: Int) { TrafficStats.operationCount += operationCount }
        @JvmStatic fun incrementOperationCount(tag: Int, operationCount: Int) { threadStatsTag = tag; TrafficStats.operationCount += operationCount }
        @JvmStatic fun setThreadStatsTag(tag: Int) { threadStatsTag = tag }
        @JvmStatic fun tagDatagramSocket(socket: Any?) { if (socket != null && !taggedDatagramSockets.contains(socket)) taggedDatagramSockets.add(socket) }
        @JvmStatic fun tagSocket(socket: Any?) { if (socket != null && !taggedSockets.contains(socket)) taggedSockets.add(socket) }
        @JvmStatic fun untagDatagramSocket(socket: Any?) { taggedDatagramSockets.remove(socket) }
        @JvmStatic fun untagSocket(socket: Any?) { taggedSockets.remove(socket) }
        fun getOperationCount(): Int = operationCount
        fun getTaggedSocketCount(): Int = taggedSockets.size
        fun getTaggedDatagramSocketCount(): Int = taggedDatagramSockets.size
    }
}

open class Uri {
    private var raw: String = ""
    private var schemeValue: String? = null
    private var sspValue: String = ""
    private var authorityValue: String? = null
    private var pathValue: String? = null
    private var queryValue: String? = null
    private var fragmentValue: String? = null
    private var hostValue: String? = null
    private var portValue: Int = -1
    constructor() { }
    internal constructor(raw: String) {
        this.raw = raw
        parseRaw(raw)
    }
    private fun parseRaw(u: String) {
        var rest = u
        val colon = rest.indexOf(':')
        if (colon > 0) {
            val sc = rest.substring(0, colon)
            if (sc.all { it.isLetterOrDigit() || it == '+' || it == '-' || it == '.' }) {
                schemeValue = sc
                rest = rest.substring(colon + 1)
            }
        }
        val hash = rest.indexOf('#')
        if (hash >= 0) { fragmentValue = rest.substring(hash + 1); rest = rest.substring(0, hash) }
        val q = rest.indexOf('?')
        if (q >= 0) { queryValue = rest.substring(q + 1); rest = rest.substring(0, q) }
        sspValue = rest
        if (rest.startsWith("//")) {
            val after = rest.substring(2)
            val slash = after.indexOf('/')
            val auth = if (slash >= 0) after.substring(0, slash) else after
            authorityValue = auth
            pathValue = if (slash >= 0) after.substring(slash) else ""
            parseAuthority(auth)
        } else {
            pathValue = rest
        }
    }
    private fun parseAuthority(auth: String) {
        var hostPart = auth
        val at = hostPart.lastIndexOf('@')
        if (at >= 0) hostPart = hostPart.substring(at + 1)
        val colon = hostPart.lastIndexOf(':')
        if (colon >= 0 && hostPart.indexOf(']') < colon) {
            hostValue = hostPart.substring(0, colon)
            portValue = hostPart.substring(colon + 1).toIntOrNull() ?: -1
        } else {
            hostValue = hostPart
        }
    }
    open fun buildUpon(): android.net.Uri.Builder = android.net.Uri.Builder().also { it.initFrom(this) }
    open fun getAuthority(): String? = authorityValue
    open fun getEncodedAuthority(): String? = authorityValue
    open fun getEncodedPath(): String? = pathValue
    open fun getPath(): String? = pathValue?.let { dec(it) }
    private fun dec(s: String): String = decode(s) ?: s
    open fun getEncodedSchemeSpecificPart(): String = sspValue
    open fun getSchemeSpecificPart(): String = dec(sspValue)
    open fun getHost(): String? = hostValue
    open fun getPort(): Int = portValue
    open fun getScheme(): String? = schemeValue
    open fun getQuery(): String? = queryValue
    open fun getEncodedQuery(): String? = queryValue
    open fun getFragment(): String? = fragmentValue
    open fun getEncodedFragment(): String? = fragmentValue
    open fun getLastPathSegment(): String? {
        val p = getPath() ?: return null
        val segs = p.split('/').filter { it.isNotEmpty() }
        return segs.lastOrNull()
    }
    open fun getPathSegments(): List<String> {
        val p = getPath() ?: ""
        val out = ArrayList<String>()
        for (seg in p.split('/')) { if (seg.isNotEmpty()) out.add(seg) }
        return out
    }
    open fun getQueryParameter(key: String): String? {
        val q = queryValue ?: return null
        for (pair in q.split('&')) {
            val eq = pair.indexOf('=')
            val k = if (eq >= 0) pair.substring(0, eq) else pair
            if (dec(k) == key) return if (eq >= 0) dec(pair.substring(eq + 1)) else ""
        }
        return null
    }
    open fun getQueryParameterNames(): Set<String> {
        val out = LinkedHashSet<String>()
        val q = queryValue ?: return out
        for (pair in q.split('&')) {
            val eq = pair.indexOf('=')
            out.add(dec(if (eq >= 0) pair.substring(0, eq) else pair))
        }
        return out
    }
    open fun getQueryParameters(key: String): List<String> {
        val out = ArrayList<String>()
        val q = queryValue ?: return out
        for (pair in q.split('&')) {
            val eq = pair.indexOf('=')
            val k = if (eq >= 0) pair.substring(0, eq) else pair
            if (dec(k) == key) { val v = if (eq >= 0) dec(pair.substring(eq + 1)) else ""; out.add(v) }
        }
        return out
    }
    open fun isHierarchical(): Boolean = schemeValue != null && sspValue.startsWith("//")
    open fun isRelative(): Boolean = schemeValue == null
    open fun isAbsolute(): Boolean = schemeValue != null
    override fun toString(): String = raw.ifEmpty { buildString() }
    private fun buildString(): String {
        val b = StringBuilder()
        if (schemeValue != null) { b.append(schemeValue); b.append(':') }
        if (authorityValue != null) { b.append("//"); b.append(authorityValue) }
        if (pathValue != null) b.append(pathValue)
        if (queryValue != null) { b.append('?'); b.append(queryValue) }
        if (fragmentValue != null) { b.append('#'); b.append(fragmentValue) }
        return b.toString()
    }
    override fun equals(other: Any?): Boolean = other is Uri && other.toString() == toString()
    override fun hashCode(): Int = toString().hashCode()
    companion object {
        @JvmStatic fun parse(uriString: String?): android.net.Uri = if (uriString == null) Uri("") else Uri(uriString)
        @JvmStatic fun fromFile(file: java.io.File?): android.net.Uri {
            if (file == null) return Uri("file://")
            val path = file.getAbsolutePath()
            val sb = StringBuilder("file://")
            for (c in path) {
                if (c.isLetterOrDigit() || c == '/' || c == '_' || c == '-' || c == '.' || c == '~') sb.append(c)
                else sb.append(String.format("%%%02X", c.code))
            }
            return Uri(sb.toString())
        }
        @JvmStatic fun fromParts(scheme: String?, ssp: String?, fragment: String?): android.net.Uri {
            val b = StringBuilder()
            if (scheme != null) { b.append(scheme); b.append(':') }
            if (ssp != null) b.append(ssp)
            if (fragment != null) { b.append('#'); b.append(fragment) }
            return Uri(b.toString())
        }
        @JvmStatic fun encode(s: String?): String? = s?.replace("%", "%25")?.replace(" ", "%20")?.replace("#", "%23")
        @JvmStatic fun encode(s: String?, allow: String?): String? = encode(s)
        @JvmStatic fun decode(s: String?): String? {
            if (s == null) return null
            if (s.indexOf('%') < 0) return s
            val out = StringBuilder()
            var i = 0
            while (i < s.length) {
                val c = s[i]
                if (c == '%' && i + 2 < s.length) {
                    val v = s.substring(i + 1, i + 3).toIntOrNull(16)
                    if (v != null) { out.append(v.toChar()); i += 3; continue }
                }
                out.append(c); i++
            }
            return out.toString()
        }
        @JvmStatic fun withAppendedPath(baseUri: android.net.Uri, pathSegment: String): android.net.Uri = baseUri.buildUpon().appendPath(pathSegment).build()
        @JvmField val EMPTY: android.net.Uri = Uri("")
    }

    open class Builder {
        private var schemeValue: String? = null
        private var authorityValue: String? = null
        private var pathValue: String = ""
        private val query = LinkedHashMap<String, String>()
        private var fragmentValue: String? = null
        constructor()
        internal fun initFrom(u: Uri) {
            schemeValue = u.getScheme(); authorityValue = u.getAuthority(); pathValue = u.getPath() ?: ""
            val q = u.getEncodedQuery(); if (q != null) { for (p in q.split('&')) { val eq = p.indexOf('='); if (eq >= 0) query.put(p.substring(0, eq), p.substring(eq + 1)) else query.put(p, "") } }
            fragmentValue = u.getFragment()
        }
        open fun scheme(s: String?): android.net.Uri.Builder { schemeValue = s; return this }
        open fun authority(a: String?): android.net.Uri.Builder { authorityValue = a; return this }
        open fun encodedAuthority(a: String?): android.net.Uri.Builder { authorityValue = a; return this }
        open fun path(p: String?): android.net.Uri.Builder { pathValue = p ?: ""; return this }
        open fun encodedPath(p: String?): android.net.Uri.Builder { pathValue = p ?: ""; return this }
        open fun appendPath(segment: String?): android.net.Uri.Builder {
            val seg = segment ?: return this
            if (!pathValue.endsWith("/")) pathValue += "/"
            pathValue += android.net.Uri.encode(seg)
            return this
        }
        open fun appendEncodedPath(segment: String?): android.net.Uri.Builder {
            val seg = segment ?: return this
            if (!pathValue.endsWith("/")) pathValue += "/"
            pathValue += seg
            return this
        }
        open fun appendQueryParameter(key: String?, value: String?): android.net.Uri.Builder {
            if (key != null) query.put(android.net.Uri.encode(key) ?: key, android.net.Uri.encode(value ?: "") ?: "")
            return this
        }
        open fun clearQuery(): android.net.Uri.Builder { query.clear(); return this }
        open fun fragment(f: String?): android.net.Uri.Builder { fragmentValue = f; return this }
        open fun build(): android.net.Uri {
            val b = StringBuilder()
            if (schemeValue != null) { b.append(schemeValue); b.append(':') }
            if (authorityValue != null) { b.append("//"); b.append(authorityValue) }
            b.append(pathValue)
            if (query.isNotEmpty()) {
                b.append('?')
                var first = true
                for ((k, v) in query) { if (!first) b.append('&'); first = false; b.append(k); b.append('='); b.append(v) }
            }
            if (fragmentValue != null) { b.append('#'); b.append(fragmentValue) }
            return Uri(b.toString())
        }
    }
}

