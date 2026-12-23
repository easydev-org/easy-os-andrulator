package android.os

import andru.stub.Stub

open class AsyncTask {
    constructor()
    @JvmField var THREAD_POOL_EXECUTOR: java.util.concurrent.Executor = Stub.make("Ljava/util/concurrent/Executor;", 1) as java.util.concurrent.Executor
}

open class BatteryManager {
    constructor()
}

open class DropBoxManager {
    constructor()
}

open class Environment {
    constructor()
    companion object {
        @JvmStatic fun getExternalStorageDirectory(): Any? = null
        @JvmStatic fun getExternalStorageState(ljavaiofile: Any?): String = ""
    }
}

open class HandlerThread {
    constructor(ljavalangstring: String)
    constructor(ljavalangstring: String, i: Int)
    open fun getLooper(): android.os.Looper = Stub.make("Landroid/os/Looper;", 2) as android.os.Looper
    open fun quit(): Boolean = false
    open fun start(): Unit { }
}

open class IInterface {
    constructor()
}

open class Message {
    constructor()
    @JvmField var obj: Any? = null
    @JvmField var what: Int = 0
    open fun isAsynchronous(): Boolean = false
    open fun sendToTarget(): Unit { }
    open fun setAsynchronous(z: Boolean): Unit { }
    companion object {
        @JvmStatic fun obtain(): android.os.Message = Stub.make("Landroid/os/Message;", 3) as android.os.Message
    }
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
    constructor()
    open fun containsKey(ljavalangstring: String): Boolean = false
    open fun getBoolean(ljavalangstring: String): Boolean = false
    open fun getInt(ljavalangstring: String): Int = 0
    open fun getPersistableBundle(ljavalangstring: String): android.os.PersistableBundle = Stub.make("Landroid/os/PersistableBundle;", 2) as android.os.PersistableBundle
    open fun getString(ljavalangstring: String): String = ""
    open fun putBoolean(ljavalangstring: String, z: Boolean): Unit { }
    open fun putInt(ljavalangstring: String, i: Int): Unit { }
    open fun putPersistableBundle(ljavalangstring: String, landroidospersistablebundle: android.os.PersistableBundle): Unit { }
    open fun putString(ljavalangstring: String, ljavalangstring2: String): Unit { }
    open fun putStringArray(ljavalangstring: String, ljavalangstring2: Array<Any?>): Unit { }
}

open class PowerManager {
    constructor()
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
        @JvmStatic fun myPid(): Int = 0
        @JvmStatic fun myTid(): Int = 0
        @JvmStatic fun myUid(): Int = 0
        @JvmStatic fun setThreadPriority(i: Int): Unit { }
    }
}

open class ResultReceiver {
    constructor()
    open fun send(i: Int, landroidosbundle: android.os.Bundle): Unit { }
}

open class StrictMode {
    constructor()
    companion object {
        @JvmStatic fun allowThreadDiskWrites(): android.os.StrictMode.ThreadPolicy = Stub.make("Landroid/os/StrictMode\$ThreadPolicy;", 3) as android.os.StrictMode.ThreadPolicy
        @JvmStatic fun setThreadPolicy(landroidosstrictmodethreadpolicy: android.os.StrictMode.ThreadPolicy): Unit { }
    }

    open class ThreadPolicy {
        constructor()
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
    open fun isUserUnlocked(): Boolean = false
}

open class Vibrator {
    constructor()
}
