package android.os

import andru.stub.Stub

open class BatteryManager {
    constructor()
    open fun getIntProperty(id: Int): Int = if (id == 4) 100 else 1
    open fun getLongProperty(id: Int): Long = 0L
    @JvmField var charging: Boolean = true
    open fun isCharging(): Boolean = charging
}

open class DropBoxManager {
    constructor()
}

open class Environment {
    constructor()
    companion object {
        const val DIRECTORY_MUSIC = "Music"
        const val DIRECTORY_PODCASTS = "Podcasts"
        const val DIRECTORY_RINGTONES = "Ringtones"
        const val DIRECTORY_ALARMS = "Alarms"
        const val DIRECTORY_NOTIFICATIONS = "Notifications"
        const val DIRECTORY_PICTURES = "Pictures"
        const val DIRECTORY_MOVIES = "Movies"
        const val DIRECTORY_DOWNLOADS = "Download"
        const val DIRECTORY_DCIM = "DCIM"
        const val DIRECTORY_DOCUMENTS = "Documents"
        const val MEDIA_MOUNTED = "mounted"
        @JvmStatic fun getExternalStorageDirectory(): java.io.File = java.io.File("/storage/emulated/0")
        @JvmStatic fun getExternalStoragePublicDirectory(type: String?): java.io.File = java.io.File("/storage/emulated/0/" + (type ?: ""))
        @JvmStatic fun getDataDirectory(): java.io.File = java.io.File("/data")
        @JvmStatic fun getRootDirectory(): java.io.File = java.io.File("/system")
        @JvmField var storageState: String = MEDIA_MOUNTED
        @JvmField var removable: Boolean = false
        @JvmField var legacy: Boolean = false
        @JvmField var storageManager: Boolean = true
        @JvmStatic fun getExternalStorageState(): String = storageState
        @JvmStatic fun getExternalStorageState(file: java.io.File?): String = storageState
        @JvmStatic fun isExternalStorageRemovable(): Boolean = removable
        @JvmStatic fun isExternalStorageRemovable(file: java.io.File?): Boolean = removable
        @JvmStatic fun isExternalStorageLegacy(): Boolean = legacy
        @JvmStatic fun isExternalStorageLegacy(file: java.io.File?): Boolean = legacy
        @JvmStatic fun isExternalStorageManager(): Boolean = storageManager
        @JvmStatic fun isExternalStorageManager(file: java.io.File?): Boolean = storageManager
    }
}

open class IInterface {
    constructor()
}

open class OperationCanceledException : RuntimeException {
    constructor() : super()
}

open class ParcelFileDescriptor {
    private var fdValue: Int = 0
    private var fdObj: Any? = null
    private var closed: Boolean = false
    constructor()
    constructor(fd: Int) { fdValue = fd }
    open fun close() { closed = true }
    open fun getFd(): Int = fdValue
    open fun getFileDescriptor(): Any? = fdObj
    open fun isClosed(): Boolean = closed
    companion object {
        @JvmStatic fun open(ljavaiofile: Any?, i: Int): android.os.ParcelFileDescriptor = Stub.make("Landroid/os/ParcelFileDescriptor;", 3) as android.os.ParcelFileDescriptor
    }
}

open class PersistableBundle {
    private val map: java.util.LinkedHashMap<String, Any?> = java.util.LinkedHashMap()
    constructor()
    open fun containsKey(key: String): Boolean = map.containsKey(key)
    open fun getBoolean(key: String): Boolean = (map.get(key) as? Boolean) ?: false
    open fun getBoolean(key: String, def: Boolean): Boolean = (map.get(key) as? Boolean) ?: def
    open fun getInt(key: String): Int = (map.get(key) as? Int) ?: 0
    open fun getInt(key: String, def: Int): Int = (map.get(key) as? Int) ?: def
    open fun getLong(key: String): Long = (map.get(key) as? Long) ?: 0L
    open fun getLong(key: String, def: Long): Long = (map.get(key) as? Long) ?: def
    open fun getDouble(key: String): Double = (map.get(key) as? Double) ?: 0.0
    open fun getString(key: String): String? = map.get(key) as? String
    open fun getString(key: String, def: String?): String? = (map.get(key) as? String) ?: def
    open fun getPersistableBundle(key: String): android.os.PersistableBundle? = map.get(key) as? android.os.PersistableBundle
    open fun getStringArray(key: String): Array<String>? = map.get(key) as? Array<String>
    open fun putBoolean(key: String, z: Boolean) { map.put(key, z) }
    open fun putInt(key: String, i: Int) { map.put(key, i) }
    open fun putLong(key: String, j: Long) { map.put(key, j) }
    open fun putDouble(key: String, d: Double) { map.put(key, d) }
    open fun putPersistableBundle(key: String, b: android.os.PersistableBundle?) { map.put(key, b) }
    open fun putString(key: String, v: String?) { map.put(key, v) }
    open fun putStringArray(key: String, v: Array<String>?) { map.put(key, v) }
    open fun size(): Int = map.size
    open fun isEmpty(): Boolean = map.isEmpty()
    open fun keySet(): Set<String> = map.keys
}

open class PowerManager {
    constructor()
    open fun isIgnoringBatteryOptimizations(packageName: String?): Boolean = true
    @JvmField var powerSaveMode: Boolean = false
    open fun isPowerSaveMode(): Boolean = powerSaveMode
    open fun isInteractive(): Boolean = true
    open fun newWakeLock(i: Int, tag: String): android.os.PowerManager.WakeLock = android.os.PowerManager.WakeLock(tag)

    open class WakeLock {
        private var tag: String = ""
        private var acquireCount: Int = 0
        private var releaseCount: Int = 0
        constructor()
        constructor(tag: String?) { this.tag = tag ?: "" }
        @JvmField var held: Boolean = false
        @JvmField var referenceCounted: Boolean = true
        @JvmField var timeout: Long = -1L
        open fun acquire() { acquireCount++; held = true }
        open fun acquire(j: Long) { acquireCount++; held = true; timeout = j }
        open fun release() { releaseCount++; if (releaseCount >= acquireCount || !referenceCounted) held = false }
        open fun release(count: Int) { releaseCount += count; if (releaseCount >= acquireCount || !referenceCounted) held = false }
        open fun setReferenceCounted(z: Boolean) { referenceCounted = z }
        open fun isHeld(): Boolean = held
        fun getAcquireCount(): Int = acquireCount
        fun getReleaseCount(): Int = releaseCount
        fun getTag(): String = tag
    }
}

open class Process {
    constructor()
    companion object {
        @JvmField var pid: Int = 1000
        @JvmField var tid: Int = 1000
        @JvmField var uid: Int = 0
        @JvmField var threadPriority: Int = 0
        @JvmField var isolated: Boolean = false
        @JvmStatic fun isApplicationUid(i: Int): Boolean = i >= 10000 && i < 20000
        @JvmStatic fun myPid(): Int = pid
        @JvmStatic fun myTid(): Int = tid
        @JvmStatic fun myUid(): Int = uid
        @JvmStatic fun setThreadPriority(i: Int) { threadPriority = i }
        @JvmStatic fun isIsolated(): Boolean = isolated
        @JvmStatic fun myUserHandle(): android.os.UserHandle = android.os.UserHandle()
    }
}

open class ResultReceiver {
    private var lastCode: Int = 0
    private var lastData: android.os.Bundle? = null
    private var handler: android.os.Handler? = null
    constructor()
    constructor(h: android.os.Handler?) { handler = h }
    open fun send(i: Int, landroidosbundle: android.os.Bundle) { lastCode = i; lastData = landroidosbundle }
    open fun onReceiveResult(resultCode: Int, resultData: android.os.Bundle?) { }
    fun getLastCode(): Int = lastCode
    fun getLastData(): android.os.Bundle? = lastData
}

open class StrictMode {
    constructor()
    companion object {
        private var threadPolicy: ThreadPolicy = ThreadPolicy()
        private var vmPolicy: VmPolicy = VmPolicy()
        @JvmStatic fun allowThreadDiskWrites(): android.os.StrictMode.ThreadPolicy = ThreadPolicy()
        @JvmStatic fun allowThreadDiskReads(): android.os.StrictMode.ThreadPolicy = ThreadPolicy()
        @JvmStatic fun setThreadPolicy(p: android.os.StrictMode.ThreadPolicy?) { if (p != null) threadPolicy = p }
        @JvmStatic fun getThreadPolicy(): android.os.StrictMode.ThreadPolicy = threadPolicy
        @JvmStatic fun setVmPolicy(p: android.os.StrictMode.VmPolicy?) { if (p != null) vmPolicy = p }
        @JvmStatic fun getVmPolicy(): android.os.StrictMode.VmPolicy = vmPolicy
        @JvmField var slowCalls: Int = 0
        @JvmField var lastSlowCall: String = ""
        @JvmStatic fun noteSlowCall(name: String?) { slowCalls++; lastSlowCall = name ?: "" }
    }

    open class ThreadPolicy {
        @JvmField var policyMask: Int = 0
        constructor()
        open class Builder {
            constructor()
            constructor(policy: ThreadPolicy?)
            private var mask: Int = 0
            fun build(): ThreadPolicy { val p = ThreadPolicy(); p.policyMask = mask; return p }
            fun permitAll(): Builder { mask = 0; return this }
            fun permitDiskReads(): Builder { mask = mask and 1.inv(); return this }
            fun permitDiskWrites(): Builder { mask = mask and 2.inv(); return this }
            fun detectAll(): Builder = with(0x3f)
            fun detectDiskReads(): Builder = with(1)
            fun detectDiskWrites(): Builder = with(2)
            fun detectNetwork(): Builder = with(4)
            fun detectCustomSlowCalls(): Builder = with(8)
            fun detectResourceMismatches(): Builder = with(16)
            fun detectUnbufferedIo(): Builder = with(32)
            fun detectExplicitGc(): Builder = with(64)
            fun penaltyDeath(): Builder = this
            fun penaltyDeathOnNetwork(): Builder = this
            fun penaltyDialog(): Builder = this
            fun penaltyDropBox(): Builder = this
            fun penaltyFlashScreen(): Builder = this
            fun penaltyLog(): Builder = this
            fun penaltyListener(executor: java.util.concurrent.Executor?, listener: Any?): Builder = this
            fun threadPolicyMask(): Int = mask
            private fun with(bit: Int): Builder { mask = mask or bit; return this }
        }
    }

    open class VmPolicy {
        constructor()
        open class Builder {
            constructor()
            constructor(policy: VmPolicy?)
            fun build(): VmPolicy = VmPolicy()
            fun detectAll(): Builder = this
            fun penaltyLog(): Builder = this
            fun penaltyDeath(): Builder = this
            fun penaltyDropBox(): Builder = this
            fun detectLeakedSqlLiteObjects(): Builder = this
            fun detectLeakedClosableObjects(): Builder = this
            fun detectLeakedRegistrationObjects(): Builder = this
            fun detectFileUriExposure(): Builder = this
            fun detectCleartextNetwork(): Builder = this
            fun detectUntaggedSockets(): Builder = this
            fun detectNonSdkApiUsage(): Builder = this
            fun permitNonSdkApiUsage(): Builder = this
        }
    }
}

open class UserHandle {
    constructor()
    companion object {
        @JvmStatic fun getUserHandleForUid(i: Int): android.os.UserHandle = Stub.make("Landroid/os/UserHandle;", 3) as android.os.UserHandle
    }
}

open class UserManager {
    constructor()
    // The runtime runs with an unlocked credential-encrypted store (single-user,
    // already-booted device), so WorkManager and other components must not treat
    // this as direct-boot mode.
    open fun isUserUnlocked(): Boolean = true
    open fun isManagedProfile(): Boolean = managedProfile
    open fun isDemoUser(): Boolean = demoUser
    open fun isSystemUser(): Boolean = true
    open fun getUserProfiles(): MutableList<android.os.UserHandle> = ArrayList(listOf(android.os.UserHandle()))
    open fun getSerialNumberForUser(user: android.os.UserHandle?): Long = 0L
    open fun getUserSerialNumber(userId: Int): Long = 0L
    open fun getUserHandle(userId: Int): android.os.UserHandle = android.os.UserHandle()
    @JvmField var demoUser: Boolean = false
    @JvmField var managedProfile: Boolean = false
    @JvmField var goat: Boolean = false
    open fun isUserAGoat(): Boolean = goat
}

open class Vibrator {
    constructor()
}
