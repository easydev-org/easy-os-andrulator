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
        fun read() { }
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
    fun killBackgroundProcesses(packageName: String) { }
    fun restartPackage(packageName: String) { }
    fun isLowRamDevice(): Boolean = false
    fun getDeviceConfigurationInfo(): android.content.pm.ConfigurationInfo = android.content.pm.ConfigurationInfo()
    fun clearApplicationUserData(): Boolean = true
    fun getHistoricalProcessExitReasons(packageName: String?, pid: Int, maxNum: Int): MutableList<Any?> = ArrayList<Any?>()
}
