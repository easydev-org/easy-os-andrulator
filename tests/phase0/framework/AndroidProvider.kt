package android.provider

import android.content.ContentResolver
import android.net.Uri

/** android.provider.Settings: in-process settings store with sensible defaults. */
open class Settings {
    open class NameValueTable

    private open class Base {
        companion object {
            private val stores = HashMap<String, HashMap<String, Any?>>()
            private fun store(ns: String): HashMap<String, Any?> {
                var m = stores.get(ns)
                if (m == null) { m = HashMap(); stores.put(ns, m) }
                return m
            }
            @JvmStatic fun getUriFor(ns: String, name: String?): Uri = Uri.parse("content://settings/" + ns + "/" + (name ?: ""))
            @JvmStatic fun getString(ns: String, cr: ContentResolver?, name: String?): String? = store(ns).get(name) as? String
            @JvmStatic fun putString(ns: String, cr: ContentResolver?, name: String?, value: String?): Boolean {
                if (name != null) { if (value == null) store(ns).remove(name) else store(ns).put(name, value) }
                return true
            }
            @JvmStatic fun getInt(ns: String, cr: ContentResolver?, name: String?, def: Int): Int = (store(ns).get(name) as? Number)?.toInt() ?: def
            @JvmStatic fun getInt(ns: String, cr: ContentResolver?, name: String?): Int = getInt(ns, cr, name, 0)
            @JvmStatic fun putInt(ns: String, cr: ContentResolver?, name: String?, value: Int): Boolean { if (name != null) store(ns).put(name, value); return true }
            @JvmStatic fun getLong(ns: String, cr: ContentResolver?, name: String?, def: Long): Long = (store(ns).get(name) as? Number)?.toLong() ?: def
            @JvmStatic fun getLong(ns: String, cr: ContentResolver?, name: String?): Long = getLong(ns, cr, name, 0L)
            @JvmStatic fun putLong(ns: String, cr: ContentResolver?, name: String?, value: Long): Boolean { if (name != null) store(ns).put(name, value); return true }
            @JvmStatic fun getFloat(ns: String, cr: ContentResolver?, name: String?, def: Float): Float {
                // The sandbox has no real frame-clock animations: report zero
                // animator scale so Compose/View animations settle immediately
                // (matches the previous generic-stub default and keeps apps
                // from spinning in animation loops).
                if (name == "animator_duration_scale" || name == "window_animation_scale" || name == "transition_animation_scale") return 0f
                return (store(ns).get(name) as? Number)?.toFloat() ?: def
            }
            @JvmStatic fun getFloat(ns: String, cr: ContentResolver?, name: String?): Float = getFloat(ns, cr, name, 0f)
            @JvmStatic fun putFloat(ns: String, cr: ContentResolver?, name: String?, value: Float): Boolean { if (name != null) store(ns).put(name, value); return true }
        }
    }

    open class Global {
        companion object {
            @JvmStatic fun getUriFor(name: String?): Uri = Base.getUriFor("global", name)
            @JvmStatic fun getString(cr: ContentResolver?, name: String?): String? = Base.getString("global", cr, name)
            @JvmStatic fun putString(cr: ContentResolver?, name: String?, value: String?): Boolean = Base.putString("global", cr, name, value)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?, def: Int): Int = Base.getInt("global", cr, name, def)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?): Int = Base.getInt("global", cr, name)
            @JvmStatic fun putInt(cr: ContentResolver?, name: String?, value: Int): Boolean = Base.putInt("global", cr, name, value)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?, def: Long): Long = Base.getLong("global", cr, name, def)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?): Long = Base.getLong("global", cr, name)
            @JvmStatic fun putLong(cr: ContentResolver?, name: String?, value: Long): Boolean = Base.putLong("global", cr, name, value)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?, def: Float): Float = Base.getFloat("global", cr, name, def)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?): Float = Base.getFloat("global", cr, name)
            @JvmStatic fun putFloat(cr: ContentResolver?, name: String?, value: Float): Boolean = Base.putFloat("global", cr, name, value)
        }
    }

    open class System {
        companion object {
            @JvmStatic fun getUriFor(name: String?): Uri = Base.getUriFor("system", name)
            @JvmStatic fun getString(cr: ContentResolver?, name: String?): String? = Base.getString("system", cr, name)
            @JvmStatic fun putString(cr: ContentResolver?, name: String?, value: String?): Boolean = Base.putString("system", cr, name, value)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?, def: Int): Int = Base.getInt("system", cr, name, def)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?): Int = Base.getInt("system", cr, name)
            @JvmStatic fun putInt(cr: ContentResolver?, name: String?, value: Int): Boolean = Base.putInt("system", cr, name, value)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?, def: Long): Long = Base.getLong("system", cr, name, def)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?): Long = Base.getLong("system", cr, name)
            @JvmStatic fun putLong(cr: ContentResolver?, name: String?, value: Long): Boolean = Base.putLong("system", cr, name, value)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?, def: Float): Float = Base.getFloat("system", cr, name, def)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?): Float = Base.getFloat("system", cr, name)
            @JvmStatic fun putFloat(cr: ContentResolver?, name: String?, value: Float): Boolean = Base.putFloat("system", cr, name, value)
            @JvmStatic fun canWrite(context: android.content.Context?): Boolean = true
            @JvmStatic fun getConfiguration(cr: ContentResolver?, outConfig: android.content.res.Configuration?) {
                if (outConfig == null) return
                // Report the current display configuration (the sandbox has a
                // single default display); mode/rotation/screen size are
                // derived from DisplayInfo + the settings namespace.
                outConfig.orientation = if (android.util.DisplayInfo.width() > android.util.DisplayInfo.height()) 2 else 1
                outConfig.screenWidthDp = (android.util.DisplayInfo.width() / 1.0f).toInt().let { if (it <= 0) 360 else it }
                outConfig.screenHeightDp = (android.util.DisplayInfo.height() / 1.0f).toInt().let { if (it <= 0) 640 else it }
                outConfig.setLocale(java.util.Locale.getDefault())
            }
            @JvmField val DEFAULT_NOTIFICATION_URI: Uri = Uri.parse("content://settings/system/notification_sound")
            @JvmField val SCREEN_BRIGHTNESS_MODE_AUTOMATIC: Int = 1
            @JvmField val SCREEN_BRIGHTNESS_MODE_MANUAL: Int = 0
        }
    }

    open class Secure {
        companion object {
            @JvmStatic fun getUriFor(name: String?): Uri = Base.getUriFor("secure", name)
            @JvmStatic fun getString(cr: ContentResolver?, name: String?): String? = Base.getString("secure", cr, name)
            @JvmStatic fun putString(cr: ContentResolver?, name: String?, value: String?): Boolean = Base.putString("secure", cr, name, value)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?, def: Int): Int = Base.getInt("secure", cr, name, def)
            @JvmStatic fun getInt(cr: ContentResolver?, name: String?): Int = Base.getInt("secure", cr, name)
            @JvmStatic fun putInt(cr: ContentResolver?, name: String?, value: Int): Boolean = Base.putInt("secure", cr, name, value)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?, def: Long): Long = Base.getLong("secure", cr, name, def)
            @JvmStatic fun getLong(cr: ContentResolver?, name: String?): Long = Base.getLong("secure", cr, name)
            @JvmStatic fun putLong(cr: ContentResolver?, name: String?, value: Long): Boolean = Base.putLong("secure", cr, name, value)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?, def: Float): Float = Base.getFloat("secure", cr, name, def)
            @JvmStatic fun getFloat(cr: ContentResolver?, name: String?): Float = Base.getFloat("secure", cr, name)
            @JvmStatic fun putFloat(cr: ContentResolver?, name: String?, value: Float): Boolean = Base.putFloat("secure", cr, name, value)
        }
    }

    private var canDrawOverlaysValue: Boolean = false
    fun setCanDrawOverlays(b: Boolean) { canDrawOverlaysValue = b }
    companion object {
        private var canDrawOverlaysDefault: Boolean = false
        @JvmStatic fun setCanDrawOverlaysEnabled(b: Boolean) { canDrawOverlaysDefault = b }
        @JvmStatic fun canDrawOverlays(context: android.content.Context?): Boolean = canDrawOverlaysDefault
        const val ACTION_APPLICATION_DETAILS_SETTINGS: String = "android.settings.APPLICATION_DETAILS_SETTINGS"
        const val ACTION_SETTINGS: String = "android.settings.SETTINGS"
        const val ACTION_WIFI_SETTINGS: String = "android.settings.WIFI_SETTINGS"
        const val ACTION_WIRELESS_SETTINGS: String = "android.settings.WIRELESS_SETTINGS"
        const val ACTION_NOTIFICATION_LISTENER_SETTINGS: String = "android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS"
        const val ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS: String = "android.settings.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS"
        const val EXTRA_APP_PACKAGE: String = "android.provider.extra.APP_PACKAGE"
    }
}
