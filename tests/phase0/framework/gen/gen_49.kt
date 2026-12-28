package android.text.format

import andru.stub.Stub

open class DateUtils {
    companion object {
        const val SECOND_IN_MILLIS: Long = 1000L
        const val MINUTE_IN_MILLIS: Long = 60000L
        const val HOUR_IN_MILLIS: Long = 3600000L
        const val DAY_IN_MILLIS: Long = 86400000L
        const val WEEK_IN_MILLIS: Long = 604800000L
        const val YEAR_IN_MILLIS: Long = 31449600000L
        @JvmStatic fun isToday(whenTimeMillis: Long): Boolean {
            val now = System.currentTimeMillis()
            val tz = java.util.TimeZone.getDefault()
            val off = tz.getOffset(now)
            val day = 86400000L
            return ((now + off) / day) == ((whenTimeMillis + off) / day)
        }
        @JvmStatic fun isToday(whenTimeMillis: Long, nowTimeMillis: Long): Boolean {
            val tz = java.util.TimeZone.getDefault()
            val off = tz.getOffset(nowTimeMillis)
            val day = 86400000L
            return ((nowTimeMillis + off) / day) == ((whenTimeMillis + off) / day)
        }
        @JvmStatic fun formatElapsedTime(elapsedSeconds: Long): String {
            val s = elapsedSeconds
            val h = s / 3600; val m = (s % 3600) / 60; val sec = s % 60
            return if (h > 0) String.format("%d:%02d:%02d", h, m, sec) else String.format("%02d:%02d", m, sec)
        }
        @JvmStatic fun getRelativeTimeSpanString(time: Long): CharSequence = formatElapsedTime(time / 1000)
        @JvmStatic fun getRelativeTimeSpanString(time: Long, now: Long, minResolution: Long): CharSequence = formatElapsedTime((now - time) / 1000)
    }
}

open class DateFormat {
    constructor()
    companion object {
        @JvmStatic fun getBestDateTimePattern(locale: java.util.Locale?, skeleton: String?): String = skeleton ?: ""
        @JvmStatic fun is24HourFormat(context: android.content.Context?): Boolean = true
        @JvmStatic fun getTimeFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getTimeInstance()
        @JvmStatic fun getMediumDateFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getDateInstance()
        @JvmStatic fun getLongDateFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getDateInstance()
        @JvmStatic fun getDateFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getDateInstance()
        @JvmStatic fun format(inFormat: CharSequence, inTimeInMillis: Long): CharSequence {
            val f = java.text.SimpleDateFormat(inFormat.toString())
            return f.format(java.util.Date(inTimeInMillis))
        }
    }
}
