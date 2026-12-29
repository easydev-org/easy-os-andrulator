package android.os

import java.util.Locale

object Build {
    class VERSION {
        companion object {
            @JvmField val SDK_INT: Int = 35
            @JvmField val RELEASE: String = "15"
            @JvmField val CODENAME: String = "REL"
            @JvmField val INCREMENTAL: String = "1"
            @JvmField val PREVIEW_SDK_INT: Int = 0
            @JvmField val SDK_INT_FULL: Int = 35
        }
    }
    @JvmField val SUPPORTED_ABIS: Array<String> = arrayOf("arm64-v8a", "armeabi-v7a", "armeabi")
    @JvmField val CPU_ABI: String = "arm64-v8a"
    @JvmField val CPU_ABI2: String = ""
    @JvmField val DEVICE: String = "generic"
    @JvmField val MODEL: String = "generic"
    @JvmField val MANUFACTURER: String = "OpenAndroid"
    @JvmField val BRAND: String = "OpenAndroid"
    @JvmField val PRODUCT: String = "openandroid"
    @JvmField val HARDWARE: String = "generic"
    @JvmField val TYPE: String = "user"
    @JvmField val TAGS: String = "release-keys"
    @JvmField val ID: String = "OPENANDROID"
    @JvmField val DISPLAY: String = "OPENANDROID"
    @JvmField val BOARD: String = "openandroid"
    @JvmField val BOOTLOADER: String = "unknown"
    @JvmField val FINGERPRINT: String = "OpenAndroid/generic/generic:15/OPENANDROID/1:user/release-keys"
    @JvmField val HOST: String = "openandroid"
    @JvmField val USER: String = "android"
    @JvmField val RADIO: String = "unknown"
    @JvmField val SERIAL: String = "unknown"
}

object Trace {
    @JvmField var enabled: Boolean = false
    @JvmField var sectionDepth: Int = 0
    @JvmField var lastSection: String = ""
    @JvmField var counters: HashMap<String, Long> = HashMap()
    @JvmField var asyncSections: HashMap<String, Int> = HashMap()
    @JvmStatic fun beginSection(name: String) { lastSection = name; sectionDepth++ }
    @JvmStatic fun beginSection(name: String, layer: Int) { lastSection = name; sectionDepth++ }
    @JvmStatic fun endSection() { if (sectionDepth > 0) sectionDepth-- }
    @JvmStatic fun isEnabled(): Boolean = enabled
    @JvmStatic fun beginAsyncSection(name: String, cookie: Int) { asyncSections[name] = cookie }
    @JvmStatic fun endAsyncSection(name: String, cookie: Int) { asyncSections.remove(name) }
    @JvmStatic fun setCounter(name: String, counterValue: Long) { counters[name] = counterValue }
}

class LocaleList {
    private val list: ArrayList<Locale>
    constructor() { list = ArrayList(); list.add(Locale.US) }
    constructor(vararg locales: Locale) { list = ArrayList(); if (locales.isEmpty()) list.add(Locale.US) else for (l in locales) list.add(l) }
    constructor(other: LocaleList?) { list = ArrayList(); if (other != null) for (l in other.list) list.add(l) }
    fun isEmpty(): Boolean = list.isEmpty()
    fun size(): Int = list.size
    fun get(i: Int): Locale? = if (i >= 0 && i < list.size) list.get(i) else null
    fun toLanguageTags(): String { val b = StringBuilder(); for ((i, l) in list.withIndex()) { if (i > 0) b.append(","); b.append(l.toLanguageTag()) }; return b.toString() }
    companion object {
        @JvmStatic fun getDefault(): LocaleList = LocaleList(Locale.US)
        @JvmStatic fun getAdjustedDefault(): LocaleList = LocaleList(Locale.US)
        @JvmStatic fun forLanguageTags(tags: String?): LocaleList {
            if (tags == null || tags.length == 0) return LocaleList()
            val parts = tags.split(",")
            val arr = ArrayList<Locale>()
            for (p in parts) { val t = p.trim(); if (t.length > 0) arr.add(Locale.forLanguageTag(t)) }
            return LocaleList(*arr.toTypedArray())
        }
    }
}

/**
 * Real android.os.AsyncTask: the VM is single-threaded, so background work is
 * executed inline on the calling thread and the result is delivered to
 * onPostExecute through the main Looper (like the platform's main-thread
 * callback). This is enough for apps that use AsyncTask for decoding / IO.
 */
open class AsyncTask<Params : Any?, Progress : Any?, Result : Any?> {
    enum class Status { PENDING, RUNNING, FINISHED }

    private var statusValue: Status = Status.PENDING
    private var cancelledValue: Boolean = false
    private var resultValue: Any? = null
    private var exceptionValue: Throwable? = null
    private val handler: Handler = Handler(Looper.getMainLooper())

    open fun onPreExecute() { }
    @Suppress("UNCHECKED_CAST")
    open fun doInBackground(vararg params: Params?): Result? = null as Result?
    open fun onProgressUpdate(vararg values: Progress?) { }
    open fun onPostExecute(result: Result?) { }
    open fun onCancelled(result: Result?) { onCancelled() }
    open fun onCancelled() { }
    open fun onCancelled(result: Result?, cancelled: Boolean) { }

    fun getStatus(): Status = statusValue
    fun isCancelled(): Boolean = cancelledValue

    fun cancel(mayInterruptIfRunning: Boolean): Boolean {
        if (statusValue == Status.FINISHED) return false
        cancelledValue = true
        return true
    }

    @SafeVarargs
    fun execute(vararg params: Params?): AsyncTask<Params, Progress, Result> =
        executeOnExecutor(THREAD_POOL_EXECUTOR, *params)

    @Suppress("UNCHECKED_CAST")
    @SafeVarargs
    fun executeOnExecutor(exec: java.util.concurrent.Executor?, vararg params: Params?): AsyncTask<Params, Progress, Result> {
        if (statusValue != Status.PENDING) {
            throw IllegalStateException("Cannot execute task: the task is already running.")
        }
        statusValue = Status.RUNNING
        onPreExecute()
        var out: Any? = null
        var err: Throwable? = null
        try {
            out = doInBackground(*params)
        } catch (t: Throwable) {
            err = t
        }
        if (err == null) {
            resultValue = out
            statusValue = Status.FINISHED
            handler.post(Runnable {
                if (cancelledValue) onCancelled(out as Result?) else onPostExecute(out as Result?)
            })
        } else {
            exceptionValue = err
            statusValue = Status.FINISHED
            // AsyncTask rethrows RuntimeException from doInBackground on the
            // main thread; report the exception to the caller (delivered via
            // the handler so it propagates like the platform).
            handler.post(Runnable { throw RuntimeException(err) })
        }
        return this
    }

    fun publishProgress(vararg values: Progress?) {
        if (cancelledValue) return
        handler.post(Runnable { onProgressUpdate(*values) })
    }

    companion object {
        @JvmField val SERIAL_EXECUTOR: java.util.concurrent.Executor = java.util.concurrent.Executors.newSingleThreadExecutor()
        @JvmField val THREAD_POOL_EXECUTOR: java.util.concurrent.Executor = java.util.concurrent.Executors.newFixedThreadPool(4)
    }
}
