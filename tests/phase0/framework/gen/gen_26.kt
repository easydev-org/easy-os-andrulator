package android.icu.util

import andru.stub.Stub

open class Calendar {
    constructor()
    open fun getType(): String = ""
    companion object {
        @JvmStatic fun getInstance(ljavautillocale: Any?): Any? = null
    }
}

open class MeasureUnit {
    constructor()
    @JvmField var CELSIUS: Any? = null
    open fun getIdentifier(): String = ""
}

open class ULocale(val tag: String) {
    constructor() : this("en")
    open fun getScript(): String {
        val parts = tag.split('-', '_')
        return parts.firstOrNull { it.length == 4 && it.all { c -> c.isLetter() } } ?: ""
    }
    fun getLanguage(): String = tag.split('-', '_').firstOrNull() ?: ""
    fun getCountry(): String = tag.split('-', '_').getOrNull(1)?.takeIf { it.length == 2 } ?: ""
    fun toLocale(): java.util.Locale = java.util.Locale.forLanguageTag(tag.replace('_', '-'))
    override fun toString(): String = tag
    override fun equals(other: Any?): Boolean = other is ULocale && other.tag == tag
    override fun hashCode(): Int = tag.hashCode()
    companion object {
        @JvmStatic fun forLocale(locale: java.util.Locale?): ULocale = ULocale(locale?.toLanguageTag() ?: "en")
        @JvmStatic fun getDefault(): ULocale = forLocale(java.util.Locale.getDefault())
        @JvmStatic fun addLikelySubtags(locale: ULocale): ULocale = locale
        @JvmStatic fun addLikelySubtags(locale: ULocale, out: ULocale): ULocale = locale
        @JvmStatic fun createCanonical(tag: String?): ULocale = ULocale(tag ?: "en")
        @JvmStatic fun forLanguageTag(tag: String?): ULocale = ULocale(tag ?: "en")
    }
}
