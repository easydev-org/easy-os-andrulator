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
    constructor(tag: String?, label: String?)
    fun addSplit(splitLabel: String?) { }
    fun reset(tag: String?, label: String?) { }
    fun dumpToLog() { }
}
