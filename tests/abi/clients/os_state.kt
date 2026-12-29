// ABI client: android.os real state through the public SDK surface (Debug counters,
// MemoryInfo, Trace, CancellationSignal, Environment, Process, UserManager,
// StorageManager, SdkExtensions, Handler.hasMessages, SystemClock.sleep, VibratorManager).
fun main() {
    // Debug counters + MemoryInfo
    android.os.Debug.resetAllCounts()
    android.os.Debug.startAllocCounting()
    println("debug.allocCounting=" + android.os.Debug.getGlobalAllocCount() + "," + android.os.Debug.getGlobalAllocSize())
    android.os.Debug.stopAllocCounting()
    val mi = android.os.Debug.MemoryInfo()
    android.os.Debug.getMemoryInfo(mi)
    println("debug.mi=" + mi.totalPss + " " + mi.getMemoryStat("summary.total-swap") + " " + mi.getMemoryStat("nope"))
    println("debug.native=" + android.os.Debug.getNativeHeapSize() + " " + android.os.Debug.getNativeHeapAllocatedSize() + " " + android.os.Debug.getNativeHeapFreeSize())
    println("debug.debugger=" + android.os.Debug.isDebuggerConnected() + " " + android.os.Debug.waitingForDebugger())
    println("debug.binder=" + android.os.Debug.getBinderLocalObjectCount() + "," + android.os.Debug.getBinderProxyObjectCount())
    println("debug.limit=" + android.os.Debug.setAllocationLimit(5) + " then=" + android.os.Debug.setAllocationLimit(9))
    println("debug.runtimeStat=" + android.os.Debug.getRuntimeStat("nope") + " stats=" + android.os.Debug.getRuntimeStats().size)

    // Trace (SDK surface)
    android.os.Trace.beginSection("a")
    android.os.Trace.endSection()
    println("trace.enabled=" + android.os.Trace.isEnabled())
    android.os.Trace.beginAsyncSection("x", 3)
    android.os.Trace.endAsyncSection("x", 3)
    android.os.Trace.setCounter("c", 7L)

    // CancellationSignal
    val cs = android.os.CancellationSignal()
    var cancelled = 0
    cs.setOnCancelListener(object : android.os.CancellationSignal.OnCancelListener { override fun onCancel() { cancelled++ } })
    println("cs.before=" + cs.isCanceled() + " " + cancelled)
    cs.cancel()
    cs.cancel()
    println("cs.after=" + cs.isCanceled() + " " + cancelled)
    var threw = false
    try { cs.throwIfCanceled() } catch (e: Throwable) { threw = true }
    println("cs.throw=" + threw)

    // Bundle value API + Parcelable describeContents
    val b = android.os.Bundle()
    b.putString("k", "v"); b.putInt("n", 3); b.putBoolean("z", true); b.putLong("l", 9L)
    println("bundle=" + b.getString("k") + "," + b.getInt("n") + "," + b.getBoolean("z") + "," + b.getLong("l") + " size=" + b.size() + " desc=" + b.describeContents())

    // Environment / Process / UserManager
    println("env=" + android.os.Environment.getExternalStorageState() + " " + android.os.Environment.isExternalStorageRemovable() + " " + android.os.Environment.isExternalStorageManager() + " " + android.os.Environment.getExternalStorageDirectory().getPath())
    println("proc=" + android.os.Process.myPid() + "," + android.os.Process.myUid() + "," + android.os.Process.isApplicationUid(10050) + "," + android.os.Process.isApplicationUid(5) + "," + android.os.Process.isIsolated())
    val ctx = android.app.Application()
    val um = ctx.getSystemService(android.content.Context.USER_SERVICE) as android.os.UserManager
    println("um=" + um.isUserUnlocked() + " " + um.isDemoUser() + " " + um.isManagedProfile() + " " + um.isUserAGoat())

    // StorageManager / SdkExtensions
    val sm = ctx.getSystemService(android.content.Context.STORAGE_SERVICE) as android.os.storage.StorageManager
    println("storage=" + sm.getStorageVolumes().size)
    println("sdk=" + android.os.ext.SdkExtensions.getExtensionVersion(1))

    // Handler.hasMessages(what) + SystemClock.sleep + VibratorManager
    val h = android.os.Handler(android.os.Looper.getMainLooper())
    h.sendEmptyMessage(42)
    println("handler.has42=" + h.hasMessages(42) + " has43=" + h.hasMessages(43))
    h.removeMessages(42)
    println("handler.afterRemove=" + h.hasMessages(42))
    android.os.SystemClock.sleep(5L)
    println("clock.sleep=ok")
    val vm = ctx.getSystemService(android.content.Context.VIBRATOR_MANAGER_SERVICE) as android.os.VibratorManager
    vm.cancel()
    println("vibrator.ids=" + vm.getVibratorIds().size)

    println("END")
}
