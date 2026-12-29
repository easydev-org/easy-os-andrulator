package android.telephony

import andru.stub.Stub

open class SubscriptionManager {
    private var defaultDataId: Int = 1
    private var defaultVoiceId: Int = 1
    private var defaultSmsId: Int = 1
    private var activeCount: Int = 1
    private var slotMapping: HashMap<Int, Int> = HashMap()
    constructor()
    open fun getDefaultDataSubscriptionId(): Int = defaultDataId
    open fun getDefaultVoiceSubscriptionId(): Int = defaultVoiceId
    open fun getDefaultSmsSubscriptionId(): Int = defaultSmsId
    open fun getActiveSubscriptionInfoCount(): Int = activeCount
    fun setDefaultDataSubscriptionId(id: Int) { defaultDataId = id }
    fun setActiveSubscriptionInfoCount(n: Int) { activeCount = n }
    companion object {
        private val defaultSlots: HashMap<Int, Int> = HashMap()
        fun setSlotIndexForTest(subId: Int, slot: Int) { defaultSlots[subId] = slot }
        @JvmStatic fun getSlotIndex(i: Int): Int = defaultSlots[i] ?: (if (i <= 0) -1 else 0)
    }
}

open class TelephonyManager {
    private var subscriptionIdValue: Int = 0
    private var phoneTypeValue: Int = 1
    private var networkRoamingValue: Boolean = false
    private var dataStateValue: Int = 0
    private var callStateValue: Int = 0
    private var simStateValue: Int = 5
    private var networkOperatorName: String = ""
    private var simOperatorName: String = ""
    private var networkCountryIso: String = ""
    private var simCountryIso: String = ""
    private var networkOperator: String = ""
    private var simOperator: String = ""
    constructor()
    internal constructor(subId: Int) { subscriptionIdValue = subId }
    open fun getDeviceId(i: Int): String = ""
    open fun getImei(): String = ""
    open fun getSubscriptionId(): Int = subscriptionIdValue
    open fun getPhoneType(): Int = phoneTypeValue
    open fun getNetworkOperatorName(): String = networkOperatorName
    open fun getSimOperatorName(): String = simOperatorName
    open fun getNetworkCountryIso(): String = networkCountryIso
    open fun getSimCountryIso(): String = simCountryIso
    open fun getNetworkOperator(): String = networkOperator
    open fun getSimOperator(): String = simOperator
    open fun isNetworkRoaming(): Boolean = networkRoamingValue
    open fun getDataState(): Int = dataStateValue
    open fun getCallState(): Int = callStateValue
    open fun getSimState(): Int = simStateValue
    fun setSubscriptionId(id: Int) { subscriptionIdValue = id }
    fun setPhoneType(t: Int) { phoneTypeValue = t }
    fun setNetworkRoaming(b: Boolean) { networkRoamingValue = b }
    fun setDataState(s: Int) { dataStateValue = s }
    fun setCallState(s: Int) { callStateValue = s }
    fun setSimState(s: Int) { simStateValue = s }
    fun setOperatorNames(netName: String, simName: String) { networkOperatorName = netName; simOperatorName = simName }
    fun setCountryIsos(netIso: String, simIso: String) { networkCountryIso = netIso; simCountryIso = simIso }
    fun setOperators(netOp: String, simOp: String) { networkOperator = netOp; simOperator = simOp }
    open fun createForSubscriptionId(subscriptionId: Int): TelephonyManager = TelephonyManager(subscriptionId)
}
