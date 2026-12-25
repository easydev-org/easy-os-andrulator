package android.text.format

import andru.stub.Stub

open class DateFormat {
    constructor()
    companion object {
        @JvmStatic fun getBestDateTimePattern(locale: java.util.Locale?, skeleton: String?): String = skeleton ?: ""
        @JvmStatic fun is24HourFormat(context: android.content.Context?): Boolean = true
        @JvmStatic fun getTimeFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getTimeInstance()
        @JvmStatic fun getMediumDateFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getDateInstance()
        @JvmStatic fun getLongDateFormat(context: android.content.Context?): java.text.DateFormat = java.text.DateFormat.getDateInstance()
    }
}
