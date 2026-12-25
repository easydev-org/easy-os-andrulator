package android.net

import andru.stub.Stub

open class ConnectivityManager {
    constructor()
    open fun getNetworkInfo(i: Int): android.net.NetworkInfo = Stub.make("Landroid/net/NetworkInfo;", 2) as android.net.NetworkInfo
    open fun getRestrictBackgroundStatus(): Int = 0
    open fun isActiveNetworkMetered(): Boolean = false
}

open class NetworkRequest {
    class Builder {
        private val caps: ArrayList<Int> = ArrayList()
        private val transports: ArrayList<Int> = ArrayList()
        fun addCapability(c: Int): Builder { if (!caps.contains(c)) caps.add(c); return this }
        fun removeCapability(c: Int): Builder { caps.remove(c); return this }
        fun addTransportType(t: Int): Builder { if (!transports.contains(t)) transports.add(t); return this }
        fun removeTransportType(t: Int): Builder { transports.remove(t); return this }
        fun setUsesForcedMetered(b: Boolean): Builder { return this }
        fun build(): NetworkRequest = NetworkRequest()
    }
    companion object {
        const val NET_CAPABILITY_INTERNET = 12
        const val NET_CAPABILITY_NOT_METERED = 11
        const val NET_CAPABILITY_VALIDATED = 16
    }
}

open class NetworkInfo {
    constructor()
    open fun getType(): Int = 0
}

open class TrafficStats {
    constructor()
    companion object {
        @JvmStatic fun clearThreadStatsTag(): Unit { }
        @JvmStatic fun getThreadStatsTag(): Int = 0
        @JvmStatic fun incrementOperationCount(i: Int): Unit { }
        @JvmStatic fun incrementOperationCount(i: Int, i2: Int): Unit { }
        @JvmStatic fun setThreadStatsTag(i: Int): Unit { }
        @JvmStatic fun tagDatagramSocket(ljavanetdatagramsocket: Any?): Unit { }
        @JvmStatic fun tagSocket(ljavanetsocket: Any?): Unit { }
        @JvmStatic fun untagDatagramSocket(ljavanetdatagramsocket: Any?): Unit { }
        @JvmStatic fun untagSocket(ljavanetsocket: Any?): Unit { }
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
            pathValue += seg
            return this
        }
        open fun appendEncodedPath(segment: String?): android.net.Uri.Builder {
            val seg = segment ?: return this
            if (!pathValue.endsWith("/")) pathValue += "/"
            pathValue += seg
            return this
        }
        open fun appendQueryParameter(key: String?, value: String?): android.net.Uri.Builder {
            if (key != null) query.put(key, value ?: "")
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

