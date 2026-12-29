package android.nfc

open class NfcAdapter {
    constructor()
    private var enabledValue: Boolean = false
    private val foregroundDispatches: HashMap<android.app.Activity?, Boolean> = HashMap()
    private val readerModes: HashMap<android.app.Activity?, IntArray> = HashMap()
    private var enableDispatchCount: Int = 0
    private var disableDispatchCount: Int = 0
    private var enableReaderCount: Int = 0
    private var disableReaderCount: Int = 0
    private var lastDispatchIntent: android.app.PendingIntent? = null
    private var lastDispatchFilters: Array<Any?>? = null
    private var lastDispatchTechLists: Array<Array<String>>? = null
    private var lastReaderCallback: Any? = null
    private var lastReaderFlags: Int = 0
    private var lastReaderExtras: android.os.Bundle? = null
    fun isEnabled(): Boolean = enabledValue
    fun setEnabledForTest(b: Boolean) { enabledValue = b }
    fun enableForegroundDispatch(activity: android.app.Activity?, intent: android.app.PendingIntent?, filters: Array<Any?>?, techLists: Array<Array<String>>?) {
        enableDispatchCount++
        if (activity != null) foregroundDispatches[activity] = true
        lastDispatchIntent = intent; lastDispatchFilters = filters; lastDispatchTechLists = techLists
    }
    fun disableForegroundDispatch(activity: android.app.Activity?) {
        disableDispatchCount++
        if (activity != null) foregroundDispatches.remove(activity)
    }
    fun enableReaderMode(activity: android.app.Activity?, callback: Any?, flags: Int, extras: android.os.Bundle?) {
        enableReaderCount++
        if (activity != null) readerModes[activity] = intArrayOf(flags)
        lastReaderCallback = callback; lastReaderFlags = flags; lastReaderExtras = extras
    }
    fun disableReaderMode(activity: android.app.Activity?) {
        disableReaderCount++
        if (activity != null) readerModes.remove(activity)
    }
    fun isForegroundDispatchEnabled(activity: android.app.Activity?): Boolean = activity != null && foregroundDispatches.containsKey(activity)
    fun isReaderModeEnabled(activity: android.app.Activity?): Boolean = activity != null && readerModes.containsKey(activity)
    fun getEnableDispatchCount(): Int = enableDispatchCount
    fun getDisableDispatchCount(): Int = disableDispatchCount
    fun getEnableReaderCount(): Int = enableReaderCount
    fun getDisableReaderCount(): Int = disableReaderCount
    fun getLastDispatchIntent(): android.app.PendingIntent? = lastDispatchIntent
    fun getLastDispatchFilters(): Array<Any?>? = lastDispatchFilters
    fun getLastDispatchTechLists(): Array<Array<String>>? = lastDispatchTechLists
    fun getLastReaderCallback(): Any? = lastReaderCallback
    fun getLastReaderFlags(): Int = lastReaderFlags
    fun getLastReaderExtras(): android.os.Bundle? = lastReaderExtras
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
