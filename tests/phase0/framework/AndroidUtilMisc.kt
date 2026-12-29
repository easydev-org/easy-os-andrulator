package android.util

open class CloseGuard {
    private var closer: String = ""
    private var open: Boolean = false
    private var warned: Boolean = false
    constructor()
    fun open(closer: String?) { this.closer = closer ?: ""; open = true }
    fun close() { open = false }
    fun warnIfOpen() { if (open) warned = true }
    fun isOpen(): Boolean = open
    fun wasWarned(): Boolean = warned
    companion object {
        @JvmStatic fun get(): CloseGuard = CloseGuard()
    }
}

open class TimingLogger {
    private var tagValue: String = ""
    private var labelValue: String = ""
    private val splits: ArrayList<kotlin.Pair<String, Long>> = ArrayList()
    private var startNanos: Long = 0L
    private var dumpedCount: Int = 0
    private var lastDump: String = ""
    constructor(tag: String?, label: String?) {
        tagValue = tag ?: ""; labelValue = label ?: ""; startNanos = android.os.SystemClock.elapsedRealtimeNanos()
    }
    fun addSplit(splitLabel: String?) {
        val now = android.os.SystemClock.elapsedRealtimeNanos()
        splits.add(kotlin.Pair(splitLabel ?: "", now - startNanos))
    }
    fun reset(tag: String?, label: String?) {
        tagValue = tag ?: ""; labelValue = label ?: ""; splits.clear(); startNanos = android.os.SystemClock.elapsedRealtimeNanos()
    }
    fun dumpToLog() {
        dumpedCount++
        val sb = StringBuilder()
        sb.append(labelValue).append(":")
        var prev = 0L
        for ((name, t) in splits) { sb.append(" ").append(name).append("=").append((t - prev) / 1_000_000L).append("ms"); prev = t }
        lastDump = sb.toString()
    }
    fun getTag(): String = tagValue
    fun getLabel(): String = labelValue
    fun getSplitCount(): Int = splits.size
    fun getSplitName(i: Int): String? = splits.getOrNull(i)?.first
    fun getDumpCount(): Int = dumpedCount
    fun getLastDump(): String = lastDump
}
