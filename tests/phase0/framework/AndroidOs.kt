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
    @JvmStatic fun beginSection(name: String): Unit { }
    @JvmStatic fun beginSection(name: String, layer: Int): Unit { }
    @JvmStatic fun endSection(): Unit { }
    @JvmStatic fun isEnabled(): Boolean = false
    @JvmStatic fun beginAsyncSection(name: String, cookie: Int): Unit { }
    @JvmStatic fun endAsyncSection(name: String, cookie: Int): Unit { }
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
