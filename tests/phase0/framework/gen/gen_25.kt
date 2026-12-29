package android.icu.text

import andru.stub.Stub

open class DateTimePatternGenerator {
    private var localeTag: String = "en"
    private var hourCycleValue: Any? = DateFormat.HOUR_CYCLE_23
    constructor() { hourCycleValue = DateFormat.HOUR_CYCLE_23 }
    internal constructor(locale: Any?) {
        localeTag = when (locale) {
            is java.util.Locale -> locale.toLanguageTag()
            is android.icu.util.ULocale -> locale.tag
            is String -> locale
            else -> "en"
        }
        hourCycleValue = DateFormat.HOUR_CYCLE_23
    }
    open fun getDefaultHourCycle(): Any? = hourCycleValue
    fun getLocaleTag(): String = localeTag
    fun setDefaultHourCycle(cycle: Any?) { hourCycleValue = cycle }
    fun getBestPattern(pattern: String?): String = pattern ?: ""
    companion object {
        @JvmStatic fun getInstance(): DateTimePatternGenerator = DateTimePatternGenerator("en")
        @JvmStatic fun getInstance(locale: Any?): DateTimePatternGenerator = DateTimePatternGenerator(locale)
    }
}

open class DecimalFormatSymbols {
    private var localeTag: String = "en"
    private var zeroDigit: Char = '0'
    private var groupingSeparator: Char = ','
    private var decimalSeparator: Char = '.'
    private var minusSign: Char = '-'
    private var perMill: Char = '\u2030'
    private var percent: Char = '%'
    private var patternSeparator: Char = ';'
    private var exponentSeparator: String = "E"
    private var infinity: String = "\u221e"
    private var naN: String = "NaN"
    private var digitStringsValue: Array<Any?> = arrayOf("0", "1", "2", "3", "4", "5", "6", "7", "8", "9")
    constructor()
    internal constructor(locale: Any?) {
        localeTag = when (locale) {
            is java.util.Locale -> locale.toLanguageTag()
            is android.icu.util.ULocale -> locale.tag
            is String -> locale
            else -> "en"
        }
    }
    open fun getDigitStrings(): Array<Any?> = digitStringsValue
    open fun getZeroDigit(): Char = zeroDigit
    open fun getGroupingSeparator(): Char = groupingSeparator
    open fun getDecimalSeparator(): Char = decimalSeparator
    open fun getMinusSign(): Char = minusSign
    open fun getPercent(): Char = percent
    open fun getPerMill(): Char = perMill
    open fun getPatternSeparator(): Char = patternSeparator
    open fun getExponentSeparator(): String = exponentSeparator
    open fun getInfinity(): String = infinity
    open fun getNaN(): String = naN
    fun getLocaleTag(): String = localeTag
    fun setZeroDigit(c: Char) { zeroDigit = c }
    fun setDigitStrings(arr: Array<Any?>) { digitStringsValue = arr }
    companion object {
        @JvmStatic fun getInstance(): DecimalFormatSymbols = DecimalFormatSymbols("en")
        @JvmStatic fun getInstance(locale: Any?): DecimalFormatSymbols = DecimalFormatSymbols(locale)
    }
}

open class DateFormat {
    constructor()
    enum class HourCycle { HOUR_CYCLE_11, HOUR_CYCLE_12, HOUR_CYCLE_23, HOUR_CYCLE_24 }
    companion object {
        @JvmField val HOUR_CYCLE_11: HourCycle = HourCycle.HOUR_CYCLE_11
        @JvmField val HOUR_CYCLE_12: HourCycle = HourCycle.HOUR_CYCLE_12
        @JvmField val HOUR_CYCLE_23: HourCycle = HourCycle.HOUR_CYCLE_23
        @JvmField val HOUR_CYCLE_24: HourCycle = HourCycle.HOUR_CYCLE_24
    }
}
