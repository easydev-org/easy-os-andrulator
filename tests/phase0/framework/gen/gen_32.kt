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
    constructor()
    open fun buildUpon(): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
    open fun getAuthority(): String = ""
    open fun getEncodedPath(): String = ""
    open fun getHost(): String = ""
    open fun getPort(): Int = 0
    open fun getQueryParameter(ljavalangstring: String): String = ""
    open fun getScheme(): String = ""
    open fun getSchemeSpecificPart(): String = ""
    companion object {
        @JvmStatic fun decode(ljavalangstring: String): String = ""
        @JvmStatic fun encode(ljavalangstring: String): String = ""
        @JvmStatic fun encode(ljavalangstring: String, ljavalangstring2: String): String = ""
        @JvmStatic fun fromParts(ljavalangstring: String, ljavalangstring2: String, ljavalangstring3: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
        @JvmStatic fun parse(ljavalangstring: String): android.net.Uri = Stub.make("Landroid/net/Uri;", 3) as android.net.Uri
    }

    open class Builder {
        constructor()
        open fun appendPath(ljavalangstring: String): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
        open fun appendQueryParameter(ljavalangstring: String, ljavalangstring2: String): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
        open fun authority(ljavalangstring: String): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
        open fun build(): android.net.Uri = Stub.make("Landroid/net/Uri;", 2) as android.net.Uri
        open fun encodedPath(ljavalangstring: String): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
        open fun scheme(ljavalangstring: String): android.net.Uri.Builder = Stub.make("Landroid/net/Uri\$Builder;", 2) as android.net.Uri.Builder
    }
}
