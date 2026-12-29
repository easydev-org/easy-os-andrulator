package android.app

import android.content.Context
import android.util.Log

open class ActivityManager(private val context: Context?) {
    constructor() : this(null)
    class RunningTaskInfo {
        var id: Int = 1
        var topActivity: Any? = null
        var baseActivity: Any? = null
        var numActivities: Int = 1
    }
    class RunningServiceInfo {
        var active: Boolean = false
        var pid: Int = 1000
        var uid: Int = 10000
        var process: String = ""
        var service: Any? = null
        var foreground: Boolean = false
        var started: Boolean = true
        var clientCount: Int = 0
        var clientPackage: String? = null
        var crashCount: Int = 0
        var lastActivityTime: Long = 0L
        var restarting: Long = 0L
    }
    class RunningAppProcessInfo {
        var pid: Int = 1000
        var processName: String = ""
        var uid: Int = 10000
    }
    class MemoryInfo {
        var totalMem: Long = 256L * 1024 * 1024
        var availMem: Long = 128L * 1024 * 1024
        var threshold: Long = 8L * 1024 * 1024
        var lowMemory: Boolean = false
        var totalPss: Long = 0L
        var readCount: Int = 0
        fun read() { readCount++; totalPss = 12L * 1024 * 1024; availMem = 128L * 1024 * 1024 }
    }
    fun getRunningTasks(maxNum: Int): MutableList<RunningTaskInfo> {
        val out = ArrayList<RunningTaskInfo>()
        val t = ActivityThread.currentActivityThread()
        val acts = t.getActivities()
        for (i in acts.size - 1 downTo 0) {
            if (out.size >= maxNum) break
            val rti = RunningTaskInfo()
            rti.id = acts.size - i
            rti.topActivity = acts.get(i)
            rti.baseActivity = acts.get(i)
            rti.numActivities = 1
            out.add(rti)
        }
        return out
    }
    fun getAppTasks(): MutableList<Any?> = ArrayList<Any?>()
    fun getRunningServices(maxNum: Int): MutableList<ActivityManager.RunningServiceInfo> {
        val out = ArrayList<ActivityManager.RunningServiceInfo>()
        val t = ActivityThread.currentActivityThread()
        val acts = t.getActivities()
        for (i in acts.indices) {
            if (out.size >= maxNum) break
            val rsi = RunningServiceInfo()
            rsi.active = true
            out.add(rsi)
        }
        return out
    }
    fun getRunningAppProcesses(): MutableList<RunningAppProcessInfo> {
        val out = ArrayList<RunningAppProcessInfo>()
        val p = RunningAppProcessInfo()
        p.processName = context?.packageName ?: "app"
        out.add(p)
        return out
    }
    fun getMemoryInfo(outInfo: MemoryInfo) { outInfo.read() }
    fun getProcessMemoryInfo(pids: IntArray): Array<Any?> = Array<Any?>(pids.size) { null }
    private var lowRamValue: Boolean = false
    private var backgroundRestrictedValue: Boolean = false
    private var processStateSummary: ByteArray? = null
    internal val killedPackages = ArrayList<String>()
    internal val restartedPackages = ArrayList<String>()
    fun killBackgroundProcesses(packageName: String) { killedPackages.add(packageName) }
    fun restartPackage(packageName: String) { restartedPackages.add(packageName) }
    fun isLowRamDevice(): Boolean = lowRamValue
    fun setLowRamDevice(v: Boolean) { lowRamValue = v }
    fun isBackgroundRestricted(): Boolean = backgroundRestrictedValue
    fun setBackgroundRestricted(v: Boolean) { backgroundRestrictedValue = v }
    fun setProcessStateSummary(state: ByteArray?) { processStateSummary = state }
    fun getProcessStateSummary(): ByteArray? = processStateSummary
    fun getMemoryClass(): Int = 256
    fun getLargeMemoryClass(): Int = 512
    fun getDeviceConfigurationInfo(): android.content.pm.ConfigurationInfo = android.content.pm.ConfigurationInfo()
    open class TaskDescription {
        @JvmField var label: String? = null
        @JvmField var iconRes: Int = 0
        @JvmField var primaryColor: Int = 0
        constructor()
        constructor(label: String?, icon: Int, primaryColor: Int) { this.label = label; iconRes = icon; this.primaryColor = primaryColor }
        constructor(label: String?, icon: android.graphics.Bitmap?, primaryColor: Int) { this.label = label; this.primaryColor = primaryColor }
        fun getLabel(): String? = label
        fun getIconRes(): Int = iconRes
        fun getPrimaryColor(): Int = primaryColor
        open class Builder {
            private val td = TaskDescription()
            constructor()
            constructor(td: TaskDescription?) { if (td != null) { this.td.label = td.label; this.td.iconRes = td.iconRes; this.td.primaryColor = td.primaryColor } }
            fun setLabel(label: String?): Builder { td.label = label; return this }
            fun setIcon(resId: Int): Builder { td.iconRes = resId; return this }
            fun setPrimaryColor(color: Int): Builder { td.primaryColor = color; return this }
            fun setBackgroundColor(color: Int): Builder = this
            fun setNavigationBarColor(color: Int): Builder = this
            fun setStatusBarColor(color: Int): Builder = this
            fun build(): TaskDescription = td
        }
    }
    companion object {
        private var userAMonkeyValue: Boolean = false
        @JvmStatic fun setUserAMonkey(b: Boolean) { userAMonkeyValue = b }
        @JvmStatic fun isUserAMonkey(): Boolean = userAMonkeyValue
    }
    fun clearApplicationUserData(): Boolean = true
    fun getHistoricalProcessExitReasons(packageName: String?, pid: Int, maxNum: Int): MutableList<Any?> = ArrayList<Any?>()
}
