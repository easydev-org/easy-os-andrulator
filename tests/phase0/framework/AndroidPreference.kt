package android.preference

import android.content.Context
import android.content.SharedPreferences

object PreferenceManager {
    @JvmStatic fun getDefaultSharedPreferencesName(context: Context): String = context.packageName + "_preferences"
    @JvmStatic fun getDefaultSharedPreferences(context: Context): SharedPreferences =
        context.getSharedPreferences(getDefaultSharedPreferencesName(context), 0)
    @JvmStatic fun setDefaultValues(context: Context, resId: Int, readAgain: Boolean) { }
    @JvmStatic fun setDefaultValues(context: Context, resId: Int, readAgain: Boolean, keys: Array<String>?) { }
}
