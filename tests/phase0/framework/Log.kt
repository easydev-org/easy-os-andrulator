package android.util

object Log {
    fun i(tag: String, msg: String) { nativeLog(tag, msg) }
    fun d(tag: String, msg: String) { nativeLog(tag, msg) }
    fun w(tag: String, msg: String) { nativeLog(tag, msg) }
    fun e(tag: String, msg: String) { nativeLog(tag, msg) }
    fun e(tag: String, msg: String, tr: Throwable) { nativeLog(tag, msg) }
    fun w(tag: String, msg: String, tr: Throwable) { nativeLog(tag, msg) }
    fun d(tag: String, msg: String, tr: Throwable) { nativeLog(tag, msg) }
    fun i(tag: String, msg: String, tr: Throwable) { nativeLog(tag, msg) }
    external fun nativeLog(tag: String, msg: String)
}
