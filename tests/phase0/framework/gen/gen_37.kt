package android.os

import andru.stub.Stub

open class BatteryManager {
    constructor()
    open fun getIntProperty(id: Int): Int = if (id == 4) 100 else 1
    open fun getLongProperty(id: Int): Long = 0L
    open fun isCharging(): Boolean = false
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
        @JvmStatic fun getExternalStorageState(): String = "mounted"
        @JvmStatic fun getExternalStorageState(file: java.io.File?): String = "mounted"
        @JvmStatic fun isExternalStorageRemovable(): Boolean = false
        @JvmStatic fun isExternalStorageRemovable(file: java.io.File?): Boolean = false
        @JvmStatic fun isExternalStorageLegacy(): Boolean = false
        @JvmStatic fun isExternalStorageLegacy(file: java.io.File?): Boolean = false
        @JvmStatic fun isExternalStorageManager(): Boolean = true
        @JvmStatic fun isExternalStorageManager(file: java.io.File?): Boolean = true
    }
}

open class IInterface {
    constructor()
}

open class OperationCanceledException {
    constructor()
}

open class ParcelFileDescriptor {
    constructor()
    open fun close(): Unit { }
    open fun getFd(): Int = 0
    open fun getFileDescriptor(): Any? = null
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
    open fun isPowerSaveMode(): Boolean = false
    open fun isInteractive(): Boolean = true
    open fun newWakeLock(i: Int, ljavalangstring: String): android.os.PowerManager.WakeLock = Stub.make("Landroid/os/PowerManager\$WakeLock;", 2) as android.os.PowerManager.WakeLock

    open class WakeLock {
        constructor()
        open fun acquire(j: Long): Unit { }
        open fun release(): Unit { }
        open fun setReferenceCounted(z: Boolean): Unit { }
    }
}

open class Process {
    constructor()
    companion object {
        @JvmStatic fun isApplicationUid(i: Int): Boolean = false
        @JvmStatic fun myPid(): Int = 1000
        @JvmStatic fun myTid(): Int = 1000
        @JvmStatic fun myUid(): Int = 0
        @JvmStatic fun setThreadPriority(i: Int): Unit { }
        @JvmStatic fun isIsolated(): Boolean = false
        @JvmStatic fun myUserHandle(): android.os.UserHandle = android.os.UserHandle()
    }
}

open class ResultReceiver {
    constructor()
    open fun send(i: Int, landroidosbundle: android.os.Bundle): Unit { }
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
        @JvmStatic fun noteSlowCall(name: String?) { }
    }

    open class ThreadPolicy {
        constructor()
        open class Builder {
            constructor()
            constructor(policy: ThreadPolicy?)
            fun build(): ThreadPolicy = ThreadPolicy()
            fun permitAll(): Builder = this
            fun permitDiskReads(): Builder = this
            fun permitDiskWrites(): Builder = this
            fun detectAll(): Builder = this
            fun detectDiskReads(): Builder = this
            fun detectDiskWrites(): Builder = this
            fun detectNetwork(): Builder = this
            fun detectCustomSlowCalls(): Builder = this
            fun detectResourceMismatches(): Builder = this
            fun detectUnbufferedIo(): Builder = this
            fun detectExplicitGc(): Builder = this
            fun penaltyDeath(): Builder = this
            fun penaltyDeathOnNetwork(): Builder = this
            fun penaltyDialog(): Builder = this
            fun penaltyDropBox(): Builder = this
            fun penaltyFlashScreen(): Builder = this
            fun penaltyLog(): Builder = this
            fun penaltyListener(executor: java.util.concurrent.Executor?, listener: Any?): Builder = this
            fun threadPolicyMask(): Int = 0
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
    open fun isManagedProfile(): Boolean = false
    open fun isDemoUser(): Boolean = false
    open fun isSystemUser(): Boolean = true
    open fun getUserProfiles(): MutableList<android.os.UserHandle> = ArrayList(listOf(android.os.UserHandle()))
    open fun getSerialNumberForUser(user: android.os.UserHandle?): Long = 0L
    open fun getUserSerialNumber(userId: Int): Long = 0L
    open fun getUserHandle(userId: Int): android.os.UserHandle = android.os.UserHandle()
    open fun isUserAGoat(): Boolean = false
}

open class Vibrator {
    constructor()
}
