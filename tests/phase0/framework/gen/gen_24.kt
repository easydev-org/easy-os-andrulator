package android.icu.number

import andru.stub.Stub

open class FormattedNumber {
    private var textValue: String = ""
    private var outputUnitValue: Any? = null
    constructor()
    internal constructor(text: String, unit: Any?) { textValue = text; outputUnitValue = unit }
    open fun getOutputUnit(): Any? = outputUnitValue
    override fun toString(): String = textValue
    fun length(): Int = textValue.length
    fun charAt(i: Int): Char = textValue[i]
    fun subSequence(start: Int, end: Int): CharSequence = textValue.substring(start, end)
    fun toBigDecimal(): java.math.BigDecimal = try { java.math.BigDecimal(textValue) } catch (e: Throwable) { java.math.BigDecimal.ZERO }
}

open class NumberFormatterSettings<T>() {
    internal var localeValue: String? = null
    internal var unitValue: Any? = null
    internal var usageValue: String? = null
    internal var groupingValue: Any? = null
    internal var notationValue: Any? = null
    internal var precisionValue: Any? = null
    internal fun copyFrom(other: NumberFormatterSettings<*>?) {
        if (other == null) return
        localeValue = other.localeValue; unitValue = other.unitValue; usageValue = other.usageValue
        groupingValue = other.groupingValue; notationValue = other.notationValue; precisionValue = other.precisionValue
    }
    fun getLocaleTag(): String? = localeValue
    fun getUnit(): Any? = unitValue
    fun getUsage(): String? = usageValue
    open fun locale(locale: java.util.Locale?): T { localeValue = locale?.toLanguageTag() ?: "en"; @Suppress("UNCHECKED_CAST") return this as T }
    open fun locale(locale: android.icu.util.ULocale?): T { localeValue = locale?.tag ?: "en"; @Suppress("UNCHECKED_CAST") return this as T }
    open fun unit(unit: Any?): T { unitValue = unit; @Suppress("UNCHECKED_CAST") return this as T }
    open fun usage(usage: String?): T { usageValue = usage; @Suppress("UNCHECKED_CAST") return this as T }
    open fun grouping(g: Any?): T { groupingValue = g; @Suppress("UNCHECKED_CAST") return this as T }
}

open class UnlocalizedNumberFormatter {
    internal var localeValue: String? = null
    internal var unitValue: Any? = null
    internal var usageValue: String? = null
    fun getLocaleTag(): String? = localeValue
    fun getUnit(): Any? = unitValue
    fun getUsage(): String? = usageValue
    fun toLocalized(locale: String?): LocalizedNumberFormatter = LocalizedNumberFormatter(locale ?: "en", this)
    fun locale(locale: java.util.Locale?): LocalizedNumberFormatter = LocalizedNumberFormatter(locale?.toLanguageTag() ?: "en", this)
    fun locale(locale: android.icu.util.ULocale?): LocalizedNumberFormatter = LocalizedNumberFormatter(locale?.tag ?: "en", this)
    fun unit(unit: Any?): UnlocalizedNumberFormatter { unitValue = unit; return this }
    fun usage(usage: String?): UnlocalizedNumberFormatter { usageValue = usage; return this }
    fun grouping(g: Any?): UnlocalizedNumberFormatter = this
}

open class LocalizedNumberFormatter() : NumberFormatterSettings<LocalizedNumberFormatter>() {
    private var resolvedLocale: String = "en"
    internal constructor(locale: String?, source: UnlocalizedNumberFormatter?) : this() {
        resolvedLocale = locale ?: "en"
        if (source != null) { unitValue = source.unitValue; usageValue = source.usageValue; localeValue = source.localeValue }
    }

    open fun format(j: Long): FormattedNumber = formatNumber(j.toDouble())
    open fun format(d: Double): FormattedNumber = formatNumber(d)
    open fun format(n: Number?): FormattedNumber = formatNumber(n?.toDouble() ?: 0.0)
    open fun format(m: android.icu.util.Measure?): FormattedNumber = FormattedNumber((m?.getNumber()?.toDouble() ?: 0.0).let { v -> if (v == kotlin.math.floor(v) && !v.isInfinite()) v.toLong().toString() else v.toString() }, m?.getUnit() ?: unitValue)
    private fun formatNumber(v: Double): FormattedNumber {
        val text = if (v == kotlin.math.floor(v) && !v.isInfinite()) v.toLong().toString() else v.toString()
        return FormattedNumber(text, unitValue)
    }
    fun toFormat(): java.text.Format = java.text.DecimalFormat()
}

open class NumberFormatter {
    constructor()
    companion object {
        @JvmStatic fun with(): UnlocalizedNumberFormatter = UnlocalizedNumberFormatter()
        @JvmStatic fun withLocale(locale: java.util.Locale?): LocalizedNumberFormatter = LocalizedNumberFormatter(locale?.toLanguageTag() ?: "en", null as UnlocalizedNumberFormatter?)
        @JvmStatic fun withLocale(locale: android.icu.util.ULocale?): LocalizedNumberFormatter = LocalizedNumberFormatter(locale?.tag ?: "en", null as UnlocalizedNumberFormatter?)
    }
}
