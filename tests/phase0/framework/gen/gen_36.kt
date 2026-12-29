package android.nfc

import andru.stub.Stub

open class NfcManager {
    private var adapterValue: android.nfc.NfcAdapter? = null
    constructor()
    open fun getDefaultAdapter(): android.nfc.NfcAdapter? {
        if (adapterValue == null) adapterValue = android.nfc.NfcAdapter()
        return adapterValue
    }
}
