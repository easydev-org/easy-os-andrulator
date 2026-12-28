package android.telephony

import andru.stub.Stub

open class SubscriptionManager {
    constructor()
    open fun getDefaultDataSubscriptionId(): Int = 1
    open fun getDefaultVoiceSubscriptionId(): Int = 1
    open fun getDefaultSmsSubscriptionId(): Int = 1
    open fun getActiveSubscriptionInfoCount(): Int = 1
    companion object {
        @JvmStatic fun getSlotIndex(i: Int): Int = 0
    }
}

open class TelephonyManager {
    constructor()
    open fun getDeviceId(i: Int): String = ""
    open fun getImei(): String = ""
    open fun getSubscriptionId(): Int = 0
    open fun getPhoneType(): Int = 0
    open fun getNetworkOperatorName(): String = ""
    open fun getSimOperatorName(): String = ""
    open fun getNetworkCountryIso(): String = ""
    open fun getSimCountryIso(): String = ""
    open fun getNetworkOperator(): String = ""
    open fun getSimOperator(): String = ""
    open fun isNetworkRoaming(): Boolean = false
    open fun getDataState(): Int = 0
    open fun getCallState(): Int = 0
    open fun getSimState(): Int = 5
    open fun createForSubscriptionId(subscriptionId: Int): TelephonyManager = TelephonyManager()
}
