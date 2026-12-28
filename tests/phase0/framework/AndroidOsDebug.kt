package android.os

open class Debug {
    constructor()
    open class MemoryInfo {
        @JvmField var dalvikPss: Int = 0
        @JvmField var nativePss: Int = 0
        @JvmField var otherPss: Int = 0
        @JvmField var totalPss: Int = 0
        @JvmField var dalvikPrivateDirty: Int = 0
        @JvmField var nativePrivateDirty: Int = 0
        @JvmField var totalPrivateDirty: Int = 0
        @JvmField var dalvikSharedDirty: Int = 0
        @JvmField var nativeSharedDirty: Int = 0
        @JvmField var totalSharedDirty: Int = 0
        @JvmField var dalvikPssSwappable: Int = 0
        @JvmField var nativePssSwappable: Int = 0
        @JvmField var totalPssSwappable: Int = 0
        @JvmField var dalvikRss: Int = 0
        @JvmField var nativeRss: Int = 0
        @JvmField var totalRss: Int = 0
        fun getTotalPrivateClean(): Int = 0
        fun getTotalSharedClean(): Int = 0
        fun getMemoryStat(statName: String?): String? = "0"
        fun getMemoryStats(): MutableMap<String, String> = HashMap()
    }
    companion object {
        @JvmStatic fun isDebuggerConnected(): Boolean = false
        @JvmStatic fun waitingForDebugger(): Boolean = false
        @JvmStatic fun waitForDebugger() { }
        @JvmStatic fun getMemoryInfo(memoryInfo: MemoryInfo?) { }
        @JvmStatic fun getPss(): Long = 0L
        @JvmStatic fun getRss(): Long = 0L
        @JvmStatic fun getNativeHeapSize(): Long = 0L
        @JvmStatic fun getNativeHeapAllocatedSize(): Long = 0L
        @JvmStatic fun getNativeHeapFreeSize(): Long = 0L
        @JvmStatic fun getLoadedClassCount(): Int = 0
        @JvmStatic fun getGlobalAllocCount(): Int = 0
        @JvmStatic fun getGlobalAllocSize(): Int = 0
        @JvmStatic fun getGlobalFreedCount(): Int = 0
        @JvmStatic fun getGlobalFreedSize(): Int = 0
        @JvmStatic fun getGlobalClassInitCount(): Int = 0
        @JvmStatic fun getGlobalClassInitTime(): Int = 0
        @JvmStatic fun getGlobalGcInvocationCount(): Int = 0
        @JvmStatic fun getThreadAllocCount(): Int = 0
        @JvmStatic fun getThreadAllocSize(): Int = 0
        @JvmStatic fun getThreadGcInvocationCount(): Int = 0
        @JvmStatic fun resetAllCounts() { }
        @JvmStatic fun resetGlobalAllocCount() { }
        @JvmStatic fun resetGlobalAllocSize() { }
        @JvmStatic fun resetGlobalClassInitCount() { }
        @JvmStatic fun resetGlobalClassInitTime() { }
        @JvmStatic fun resetGlobalGcInvocationCount() { }
        @JvmStatic fun resetThreadAllocCount() { }
        @JvmStatic fun resetThreadAllocSize() { }
        @JvmStatic fun resetThreadGcInvocationCount() { }
        @JvmStatic fun startAllocCounting() { }
        @JvmStatic fun stopAllocCounting() { }
        @JvmStatic fun startMethodTracing() { }
        @JvmStatic fun startMethodTracing(tracePath: String?) { }
        @JvmStatic fun startMethodTracing(tracePath: String?, bufferSize: Int) { }
        @JvmStatic fun startMethodTracing(tracePath: String?, bufferSize: Int, flags: Int) { }
        @JvmStatic fun startMethodTracingSampling(tracePath: String?, bufferSize: Int, intervalUs: Int) { }
        @JvmStatic fun stopMethodTracing() { }
        @JvmStatic fun startNativeTracing() { }
        @JvmStatic fun stopNativeTracing() { }
        @JvmStatic fun attachJvmtiAgent(agent: String?, options: String?, classLoader: ClassLoader?) { }
        @JvmStatic fun changeDebugPort(port: Int) { }
        @JvmStatic fun dumpHprofData(filePath: String?) { }
        @JvmStatic fun dumpService(name: String?, fd: java.io.FileDescriptor?, args: Array<String>?): Boolean = false
        @JvmStatic fun enableEmulatorTraceOutput() { }
        @JvmStatic fun getBinderDeathObjectCount(): Int = 0
        @JvmStatic fun getBinderLocalObjectCount(): Int = 0
        @JvmStatic fun getBinderProxyObjectCount(): Int = 0
        @JvmStatic fun getBinderReceivedTransactions(): Int = 0
        @JvmStatic fun getBinderSentTransactions(): Int = 0
        @JvmStatic fun getRuntimeStat(statName: String?): String = ""
        @JvmStatic fun getRuntimeStats(): MutableMap<String, String> = HashMap()
        @JvmStatic fun printLoadedClasses(flags: Int) { }
        @JvmStatic fun setAllocationLimit(limit: Int): Int = 0
        @JvmStatic fun setGlobalAllocationLimit(limit: Int): Int = 0
        @JvmStatic fun threadCpuTimeNanos(): Long = 0L
    }
}
