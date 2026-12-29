// ABI client: android.telephony + android.nfc real state through the public
// SDK surface (TelephonyManager subscription/roaming/data/call/sim state +
// operators, SubscriptionManager.getSlotIndex, NfcAdapter foreground dispatch
// + reader-mode with a ReaderCallback).
fun main() {
    val ctx = android.app.Application()
    val tm = ctx.getSystemService(android.content.Context.TELEPHONY_SERVICE) as android.telephony.TelephonyManager
    val forSub = tm.createForSubscriptionId(3)
    println("tm.sub=" + forSub.getSubscriptionId() + " phoneType=" + tm.getPhoneType() + " roaming=" + tm.isNetworkRoaming())
    println("tm.data=" + tm.getDataState() + " call=" + tm.getCallState() + " sim=" + tm.getSimState())
    println("tm.ops=" + tm.getNetworkOperatorName() + "," + tm.getSimOperatorName() + " iso=" + tm.getNetworkCountryIso() + "," + tm.getSimCountryIso())

    println("sm.slot=" + android.telephony.SubscriptionManager.getSlotIndex(1))

    // NfcAdapter
    val nfc = (ctx.getSystemService(android.content.Context.NFC_SERVICE) as android.nfc.NfcManager).getDefaultAdapter()!!
    val act = android.app.Activity()
    val pi = android.app.PendingIntent.getActivity(ctx, 1, android.content.Intent("x"), 0)
    nfc.enableForegroundDispatch(act, pi, null, null)
    nfc.disableForegroundDispatch(act)
    val rc = object : android.nfc.NfcAdapter.ReaderCallback {
        override fun onTagDiscovered(tag: android.nfc.Tag?) { }
    }
    nfc.enableReaderMode(act, rc, android.nfc.NfcAdapter.FLAG_READER_NFC_A or android.nfc.NfcAdapter.FLAG_READER_SKIP_NDEF_CHECK, null)
    nfc.disableReaderMode(act)
    println("nfc.dispatch=ok reader=ok")

    println("END")
}
