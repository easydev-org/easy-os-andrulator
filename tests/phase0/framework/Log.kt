package android.util

object Log {
    @JvmStatic fun v(tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    private fun withTr(msg: String, tr: Throwable?): String = if (tr == null) msg else msg + ": " + tr.toString()
    @JvmStatic fun v(tag: String, msg: String, tr: Throwable?): Int { nativeLog(tag, withTr(msg, tr)); return 0 }
    @JvmStatic fun d(tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    @JvmStatic fun d(tag: String, msg: String, tr: Throwable?): Int { nativeLog(tag, withTr(msg, tr)); return 0 }
    @JvmStatic fun i(tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    @JvmStatic fun i(tag: String, msg: String, tr: Throwable?): Int { nativeLog(tag, withTr(msg, tr)); return 0 }
    @JvmStatic fun w(tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    @JvmStatic fun w(tag: String, msg: String, tr: Throwable?): Int { nativeLog(tag, withTr(msg, tr)); return 0 }
    @JvmStatic fun w(tag: String, tr: Throwable?): Int { nativeLog(tag, ""); return 0 }
    @JvmStatic fun e(tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    @JvmStatic fun e(tag: String, msg: String, tr: Throwable?): Int { nativeLog(tag, withTr(msg, tr)); return 0 }
    @JvmStatic fun println(priority: Int, tag: String, msg: String): Int { nativeLog(tag, msg); return 0 }
    @JvmStatic fun isLoggable(tag: String, level: Int): Boolean = level >= 4  // default INFO
    @JvmStatic fun getStackTraceString(tr: Throwable?): String = tr?.toString() ?: ""
    external fun nativeLog(tag: String, msg: String)
}
