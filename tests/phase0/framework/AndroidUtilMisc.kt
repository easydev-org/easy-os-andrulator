package android.util

open class CloseGuard {
    constructor()
    fun open(closer: String?) { }
    fun close() { }
    fun warnIfOpen() { }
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
