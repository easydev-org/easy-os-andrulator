package android.telephony

import andru.stub.Stub

open class SubscriptionManager {
    constructor()
    companion object {
        @JvmStatic fun getSlotIndex(i: Int): Int = 0
    }
}

open class TelephonyManager {
    constructor()
    open fun getDeviceId(i: Int): String = ""
    open fun getImei(): String = ""
    open fun getSubscriptionId(): Int = 0
}
