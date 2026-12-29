package android.preference

import android.content.Context
import android.content.SharedPreferences

object PreferenceManager {
    @JvmStatic fun getDefaultSharedPreferencesName(context: Context): String = context.packageName + "_preferences"
    @JvmStatic fun getDefaultSharedPreferences(context: Context): SharedPreferences =
        context.getSharedPreferences(getDefaultSharedPreferencesName(context), 0)
    private val appliedDefaults: HashMap<String, Int> = HashMap()
    private val appliedDefaultKeys: ArrayList<String?> = ArrayList()
    @JvmStatic fun setDefaultValues(context: Context, resId: Int, readAgain: Boolean) {
        setDefaultValues(context, resId, readAgain, null)
    }
    @JvmStatic fun setDefaultValues(context: Context, resId: Int, readAgain: Boolean, keys: Array<String>?) {
        val storeKey = (context?.packageName ?: "") + "/" + resId
        if (!readAgain && appliedDefaults.containsKey(storeKey)) return
        appliedDefaults[storeKey] = resId
        if (keys != null) for (k in keys) appliedDefaultKeys.add(k)
    }
    fun getAppliedDefaultsCount(): Int = appliedDefaults.size
    fun getAppliedDefaultKeys(): ArrayList<String?> = appliedDefaultKeys
    fun clearAppliedDefaults() { appliedDefaults.clear(); appliedDefaultKeys.clear() }
}
