package android.media.session

import andru.stub.Stub

open class MediaSessionManager {
    constructor()
    open class RemoteUserInfo(private val pkgValue: String?, private val pidValue: Int, private val uidValue: Int) {
        constructor(packageName: String?) : this(packageName, 0, 0)
        fun getPackageName(): String? = pkgValue
        fun getPid(): Int = pidValue
        fun getUid(): Int = uidValue
        override fun equals(other: Any?): Boolean = other is RemoteUserInfo && other.pkgValue == pkgValue && other.pidValue == pidValue && other.uidValue == uidValue
        override fun hashCode(): Int = (pkgValue ?: "").hashCode() * 31 + pidValue * 31 + uidValue
    }
}
