// ABI client: android.icu real state through the public SDK surface
// (NumberFormatter.with().unit/usage/.locale() -> LocalizedNumberFormatter ->
// FormattedNumber output unit/text, DecimalFormatSymbols, DateTimePattern
// Generator hour cycle, Calendar type/time fields, TimeZone, Measure, ULocale).
fun main() {
    val localized = android.icu.number.NumberFormatter.with()
        .unit(android.icu.util.MeasureUnit.CELSIUS)
        .usage("measurement")
        .locale(java.util.Locale.US)
    val fn = localized.format(42L)
    println("num.text=" + fn.toString() + " unit=" + fn.getOutputUnit()?.getIdentifier())
    val fn2 = localized.format(android.icu.util.Measure(36.5, android.icu.util.MeasureUnit.CELSIUS))
    println("num.measure=" + fn2.toString() + " unit=" + fn2.getOutputUnit()?.getIdentifier())
    val lf = android.icu.number.NumberFormatter.withLocale(java.util.Locale.US)
    println("num.withLocale=" + lf.format(7).toString())

    // DecimalFormatSymbols
    val dfs = android.icu.text.DecimalFormatSymbols.getInstance(java.util.Locale.US)
    println("dfs=" + dfs.getZeroDigit() + "," + dfs.getGroupingSeparator() + "," + dfs.getDecimalSeparator() + "," + dfs.getMinusSign() + " digits=" + dfs.getDigitStrings().size)

    // DateTimePatternGenerator
    val dpg = android.icu.text.DateTimePatternGenerator.getInstance(java.util.Locale.US)
    println("dpg.hourCycle=" + dpg.getDefaultHourCycle() + " pattern=" + dpg.getBestPattern("yMd"))

    // Calendar
    val cal = android.icu.util.Calendar.getInstance(java.util.Locale.US)
    cal.setTimeInMillis(123456789L)
    cal.setFirstDayOfWeek(2)
    cal.setLenient(false)
    println("cal=" + cal.getType() + " millis=" + cal.getTimeInMillis() + " firstDay=" + cal.getFirstDayOfWeek() + " lenient=" + cal.isLenient())

    // TimeZone / Measure
    val tz = android.icu.util.TimeZone.getTimeZone("America/New_York")
    tz.setRawOffset(3600000)
    println("tz=" + tz.getID() + " raw=" + tz.getRawOffset() + " default=" + android.icu.util.TimeZone.getDefault().getID())
    val m = android.icu.util.Measure(5, android.icu.util.MeasureUnit.METER)
    println("measure=" + m.getNumber() + " unit=" + m.getUnit()?.getIdentifier() + " str=" + m.toString())

    // ULocale
    val ul = android.icu.util.ULocale.forLanguageTag("fr-CA")
    println("ulocale=" + ul.getLanguage() + "," + ul.getCountry() + " tag=" + ul.toString())

    println("END")
}
