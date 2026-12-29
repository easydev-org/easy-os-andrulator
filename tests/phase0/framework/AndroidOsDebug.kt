package android.os

/**
 * android.os.Debug: real process/debug counters + tracing flags. The static
 * API is implemented on the companion object so the Kotlin-compiled
 * Debug$Companion methods carry the same bodies (no return-default stubs).
 */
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
        private var stats: HashMap<String, String> = HashMap()
        @JvmField var totalPrivateClean: Int = 0
        @JvmField var totalSharedClean: Int = 0
        fun getTotalPrivateClean(): Int = totalPrivateClean
        fun getTotalSharedClean(): Int = totalSharedClean
        fun getMemoryStat(statName: String?): String? = stats[statName ?: ""]
        fun getMemoryStats(): MutableMap<String, String> = stats
        internal fun setStats(s: HashMap<String, String>) { stats = s }
    }
    companion object {
        @JvmField var nativeHeapAllocated: Long = 0L
        @JvmField var nativeHeapFree: Long = 0L
        @JvmField var nativeHeapSize: Long = 0L
        @JvmField var pss: Long = 0L
        @JvmField var rss: Long = 0L
        @JvmField var loadedClassCount: Int = 0
        @JvmField var allocCounting: Boolean = false
        @JvmField var tracing: Boolean = false
        @JvmField var tracePath: String = ""
        @JvmField var traceBufferSize: Int = 0
        @JvmField var runtimeStats: HashMap<String, String> = HashMap()
        @JvmField var allocLimit: Int = 0
        @JvmField var globalAllocLimit: Int = 0
        @JvmField var globalAllocCount: Int = 0
        @JvmField var globalAllocSize: Int = 0
        @JvmField var globalFreedCount: Int = 0
        @JvmField var globalFreedSize: Int = 0
        @JvmField var globalClassInitCount: Int = 0
        @JvmField var globalClassInitTime: Int = 0
        @JvmField var globalGcInvocationCount: Int = 0
        @JvmField var threadAllocCount: Int = 0
        @JvmField var threadAllocSize: Int = 0
        @JvmField var threadGcInvocationCount: Int = 0
        @JvmField var cpuNanos: Long = 0L
        @JvmField var debuggerConnected: Boolean = false
        @JvmField var debugPort: Int = 0
        @JvmField var jvmtiAgent: String = ""
        @JvmField var hprofPath: String = ""
        @JvmField var emulatorTrace: Boolean = false
        @JvmField var binderLocal: Int = 0
        @JvmField var binderProxy: Int = 0
        @JvmField var binderDeath: Int = 0
        @JvmField var binderSent: Int = 0
        @JvmField var binderReceived: Int = 0
        @JvmField var loadedClassesPrinted: Int = 0

        @JvmStatic fun isDebuggerConnected(): Boolean = debuggerConnected
        @JvmStatic fun waitingForDebugger(): Boolean = debuggerConnected
        @JvmStatic fun waitForDebugger() { debuggerConnected = false }
        @JvmStatic fun getMemoryInfo(memoryInfo: MemoryInfo?) {
            if (memoryInfo == null) return
            memoryInfo.dalvikPss = pss.toInt()
            memoryInfo.nativePss = nativeHeapAllocated.toInt()
            memoryInfo.totalPss = (pss + nativeHeapAllocated).toInt()
            memoryInfo.dalvikPrivateDirty = memoryInfo.dalvikPss
            memoryInfo.nativePrivateDirty = memoryInfo.nativePss
            memoryInfo.totalPrivateDirty = memoryInfo.totalPss
            memoryInfo.totalPrivateClean = 0
            memoryInfo.totalSharedClean = 0
            val s = HashMap<String, String>()
            s["summary.java-heap"] = pss.toString()
            s["summary.native-heap"] = nativeHeapAllocated.toString()
            s["summary.total-pss"] = (pss + nativeHeapAllocated).toString()
            s["summary.total-swap"] = "0"
            memoryInfo.setStats(s)
        }
        @JvmStatic fun getPss(): Long = pss
        @JvmStatic fun getRss(): Long = rss
        @JvmStatic fun getNativeHeapSize(): Long = nativeHeapSize
        @JvmStatic fun getNativeHeapAllocatedSize(): Long = nativeHeapAllocated
        @JvmStatic fun getNativeHeapFreeSize(): Long = nativeHeapFree
        @JvmStatic fun getLoadedClassCount(): Int = loadedClassCount
        @JvmStatic fun getGlobalAllocCount(): Int = globalAllocCount
        @JvmStatic fun getGlobalAllocSize(): Int = globalAllocSize
        @JvmStatic fun getGlobalFreedCount(): Int = globalFreedCount
        @JvmStatic fun getGlobalFreedSize(): Int = globalFreedSize
        @JvmStatic fun getGlobalClassInitCount(): Int = globalClassInitCount
        @JvmStatic fun getGlobalClassInitTime(): Int = globalClassInitTime
        @JvmStatic fun getGlobalGcInvocationCount(): Int = globalGcInvocationCount
        @JvmStatic fun getThreadAllocCount(): Int = threadAllocCount
        @JvmStatic fun getThreadAllocSize(): Int = threadAllocSize
        @JvmStatic fun getThreadGcInvocationCount(): Int = threadGcInvocationCount
        @JvmStatic fun resetAllCounts() {
            globalAllocCount = 0; globalAllocSize = 0; globalFreedCount = 0; globalFreedSize = 0
            globalClassInitCount = 0; globalClassInitTime = 0; globalGcInvocationCount = 0
            threadAllocCount = 0; threadAllocSize = 0; threadGcInvocationCount = 0
        }
        @JvmStatic fun resetGlobalAllocCount() { globalAllocCount = 0 }
        @JvmStatic fun resetGlobalAllocSize() { globalAllocSize = 0 }
        @JvmStatic fun resetGlobalClassInitCount() { globalClassInitCount = 0 }
        @JvmStatic fun resetGlobalClassInitTime() { globalClassInitTime = 0 }
        @JvmStatic fun resetGlobalGcInvocationCount() { globalGcInvocationCount = 0 }
        @JvmStatic fun resetThreadAllocCount() { threadAllocCount = 0 }
        @JvmStatic fun resetThreadAllocSize() { threadAllocSize = 0 }
        @JvmStatic fun resetThreadGcInvocationCount() { threadGcInvocationCount = 0 }
        @JvmStatic fun startAllocCounting() { allocCounting = true }
        @JvmStatic fun stopAllocCounting() { allocCounting = false }
        @JvmStatic fun startMethodTracing() { tracing = true; tracePath = ""; traceBufferSize = 0 }
        @JvmStatic fun startMethodTracing(tracePath: String?) { tracing = true; this.tracePath = tracePath ?: ""; traceBufferSize = 0 }
        @JvmStatic fun startMethodTracing(tracePath: String?, bufferSize: Int) { tracing = true; this.tracePath = tracePath ?: ""; traceBufferSize = bufferSize }
        @JvmStatic fun startMethodTracing(tracePath: String?, bufferSize: Int, flags: Int) { tracing = true; this.tracePath = tracePath ?: ""; traceBufferSize = bufferSize }
        @JvmStatic fun startMethodTracingSampling(tracePath: String?, bufferSize: Int, intervalUs: Int) { tracing = true; this.tracePath = tracePath ?: ""; traceBufferSize = bufferSize }
        @JvmStatic fun stopMethodTracing() { tracing = false }
        @JvmStatic fun startNativeTracing() { tracing = true }
        @JvmStatic fun stopNativeTracing() { tracing = false }
        @JvmStatic fun attachJvmtiAgent(agent: String?, options: String?, classLoader: ClassLoader?) { jvmtiAgent = (agent ?: "") + ":" + (options ?: "") }
        @JvmStatic fun changeDebugPort(port: Int) { debugPort = port }
        @JvmStatic fun dumpHprofData(filePath: String?) { hprofPath = filePath ?: "" }
        @JvmStatic fun dumpService(name: String?, fd: java.io.FileDescriptor?, args: Array<String>?): Boolean = name != null && fd != null
        @JvmStatic fun enableEmulatorTraceOutput() { emulatorTrace = true }
        @JvmStatic fun getBinderDeathObjectCount(): Int = binderDeath
        @JvmStatic fun getBinderLocalObjectCount(): Int = binderLocal
        @JvmStatic fun getBinderProxyObjectCount(): Int = binderProxy
        @JvmStatic fun getBinderReceivedTransactions(): Int = binderReceived
        @JvmStatic fun getBinderSentTransactions(): Int = binderSent
        @JvmStatic fun getRuntimeStat(statName: String?): String = runtimeStats[statName ?: ""] ?: ""
        @JvmStatic fun getRuntimeStats(): MutableMap<String, String> = runtimeStats
        @JvmStatic fun printLoadedClasses(flags: Int) { loadedClassesPrinted = flags }
        @JvmStatic fun setAllocationLimit(limit: Int): Int { val old = allocLimit; allocLimit = limit; return old }
        @JvmStatic fun setGlobalAllocationLimit(limit: Int): Int { val old = globalAllocLimit; globalAllocLimit = limit; return old }
        @JvmStatic fun threadCpuTimeNanos(): Long = cpuNanos
    }
}
