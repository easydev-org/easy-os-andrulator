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
        }
    }
}

object Trace {
    @JvmStatic fun beginSection(name: String): Unit { }
    @JvmStatic fun beginSection(name: String, layer: Int): Unit { }
    @JvmStatic fun endSection(): Unit { }
    @JvmStatic fun isEnabled(): Boolean = false
    @JvmStatic fun beginAsyncSection(name: String, cookie: Int): Unit { }
    @JvmStatic fun endAsyncSection(name: String, cookie: Int): Unit { }
}

class LocaleList {
    fun isEmpty(): Boolean = true
    fun size(): Int = 0
    fun get(i: Int): Locale? = null
    companion object {
        @JvmStatic fun getDefault(): LocaleList = LocaleList()
    }
}
