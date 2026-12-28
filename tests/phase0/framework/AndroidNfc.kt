package android.nfc

open class NfcAdapter {
    constructor()
    private var enabledValue: Boolean = false
    fun isEnabled(): Boolean = enabledValue
    fun enableForegroundDispatch(activity: android.app.Activity?, intent: android.app.PendingIntent?, filters: Array<Any?>?, techLists: Array<Array<String>>?) { }
    fun disableForegroundDispatch(activity: android.app.Activity?) { }
    fun enableReaderMode(activity: android.app.Activity?, callback: Any?, flags: Int, extras: android.os.Bundle?) { }
    fun disableReaderMode(activity: android.app.Activity?) { }
    companion object {
        @JvmStatic fun getDefaultAdapter(context: android.content.Context?): NfcAdapter? = NfcAdapter()
        const val FLAG_READER_NFC_A = 1
        const val FLAG_READER_NFC_B = 2
        const val FLAG_READER_NFC_F = 4
        const val FLAG_READER_NFC_V = 8
        const val FLAG_READER_NFC_BARCODE = 16
        const val FLAG_READER_SKIP_NDEF_CHECK = 128
        const val FLAG_READER_NO_PLATFORM_SOUNDS = 256
        const val EXTRA_READER_PRESENCE_CHECK_DELAY = "presence"
        const val EXTRA_TAG = "android.nfc.extra.TAG"
    }
}

open class Tag {
    constructor()
    fun getId(): ByteArray = ByteArray(0)
    fun getTechList(): Array<String> = emptyArray()
}
