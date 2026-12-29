package android.icu.util

import andru.stub.Stub

open class Calendar {
    private var typeValue: String = "gregorian"
    private var localeTag: String = "en"
    private var zoneId: String = "UTC"
    private var millisValue: Long = 0L
    private var firstDayOfWeekValue: Int = 1
    private var minimalDaysInFirstWeekValue: Int = 1
    private var lenientValue: Boolean = true
    constructor()
    internal constructor(locale: Any?, zone: String) {
        localeTag = when (locale) { is java.util.Locale -> locale.toLanguageTag(); is android.icu.util.ULocale -> locale.tag; is String -> locale; else -> "en" }
        zoneId = zone
    }
    open fun getType(): String = typeValue
    fun getLocaleTag(): String = localeTag
    fun getTimeZoneId(): String = zoneId
    fun getTimeInMillis(): Long = millisValue
    fun setTimeInMillis(ms: Long) { millisValue = ms }
    fun getFirstDayOfWeek(): Int = firstDayOfWeekValue
    fun setFirstDayOfWeek(d: Int) { firstDayOfWeekValue = d }
    fun getMinimalDaysInFirstWeek(): Int = minimalDaysInFirstWeekValue
    fun setMinimalDaysInFirstWeek(d: Int) { minimalDaysInFirstWeekValue = d }
    fun isLenient(): Boolean = lenientValue
    fun setLenient(b: Boolean) { lenientValue = b }
    companion object {
        @JvmStatic fun getInstance(): Calendar = Calendar("en", "UTC")
        @JvmStatic fun getInstance(locale: Any?): Calendar = Calendar(locale, "UTC")
        @JvmStatic fun getInstance(zone: android.icu.util.TimeZone?): Calendar = Calendar("en", zone?.getID() ?: "UTC")
        @JvmStatic fun getInstance(zone: android.icu.util.TimeZone?, locale: Any?): Calendar = Calendar(locale, zone?.getID() ?: "UTC")
    }
}

open class TimeZone {
    private var idValue: String = "UTC"
    private var rawOffsetValue: Int = 0
    private var useDaylightTimeValue: Boolean = false
    constructor()
    constructor(id: String) { idValue = id }
    open fun getID(): String = idValue
    open fun getRawOffset(): Int = rawOffsetValue
    open fun setRawOffset(ms: Int) { rawOffsetValue = ms }
    open fun useDaylightTime(): Boolean = useDaylightTimeValue
    fun setUseDaylightTime(b: Boolean) { useDaylightTimeValue = b }
    override fun toString(): String = "TimeZone($idValue)"
    companion object {
        @JvmField val GMT_ZONE: TimeZone = TimeZone("GMT")
        @JvmField val UNKNOWN_ZONE: TimeZone = TimeZone("Etc/Unknown")
        @JvmStatic fun getDefault(): TimeZone = TimeZone("UTC")
        @JvmStatic fun getTimeZone(id: String?): TimeZone = TimeZone(id ?: "UTC")
        @JvmStatic fun getTimeZone(id: String?, type: Int): TimeZone = TimeZone(id ?: "UTC")
        @JvmStatic fun getAvailableIDs(): Array<String> = arrayOf("UTC", "GMT", "Etc/UTC")
    }
}

open class Measure {
    private var numberValue: Number? = null
    private var unitValue: android.icu.util.MeasureUnit? = null
    constructor(number: Number?, unit: android.icu.util.MeasureUnit?) { numberValue = number; unitValue = unit }
    fun getNumber(): Number? = numberValue
    fun getUnit(): android.icu.util.MeasureUnit? = unitValue
    override fun toString(): String = (numberValue?.toString() ?: "0") + " " + (unitValue?.getIdentifier() ?: "")
}

open class MeasureUnit {
    private var identifierValue: String = ""
    constructor()
    fun getIdentifier(): String = identifierValue
    override fun toString(): String = identifierValue
    companion object {
        @JvmField val CELSIUS: MeasureUnit = MeasureUnit().also { it.identifierValue = "temperature-celsius" }
        @JvmField val FAHRENHEIT: MeasureUnit = MeasureUnit().also { it.identifierValue = "temperature-fahrenheit" }
        @JvmField val KELVIN: MeasureUnit = MeasureUnit().also { it.identifierValue = "temperature-kelvin" }
        @JvmField val METER: MeasureUnit = MeasureUnit().also { it.identifierValue = "length-meter" }
        @JvmField val KILOMETER: MeasureUnit = MeasureUnit().also { it.identifierValue = "length-kilometer" }
        @JvmField val SECOND: MeasureUnit = MeasureUnit().also { it.identifierValue = "duration-second" }
    }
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
