package android.appwidget

import andru.stub.Stub

open class AppWidgetManager {
    constructor()
    open fun notifyAppWidgetViewDataChanged(appWidgetIds: IntArray?, viewId: Int) { }
    open fun notifyAppWidgetViewDataChanged(appWidgetId: Int, viewId: Int) { }
    private val updates = HashMap<Int, Any?>()
    open fun updateAppWidget(appWidgetId: Int, views: android.widget.RemoteViews?) { updates.put(appWidgetId, views) }
    open fun updateAppWidget(appWidgetIds: IntArray?, views: android.widget.RemoteViews?) { if (appWidgetIds != null) for (id in appWidgetIds) updates.put(id, views) }
    open fun updateAppWidget(provider: android.content.ComponentName?, views: android.widget.RemoteViews?) { }
    open fun updateAppWidgetOptions(appWidgetId: Int, options: android.os.Bundle?) { }
    open fun getAppWidgetOptions(appWidgetId: Int): android.os.Bundle = android.os.Bundle()
    open fun getAppWidgetIds(provider: android.content.ComponentName?): IntArray = IntArray(0)
    open fun getInstalledProviders(): MutableList<Any?> = ArrayList()
    companion object {
        private var instanceValue: AppWidgetManager? = null
        @JvmStatic fun getInstance(context: android.content.Context?): AppWidgetManager { var i = instanceValue; if (i == null) { i = AppWidgetManager(); instanceValue = i }; return i }
    }
}

open class AppWidgetHost(context: android.content.Context?, hostId: Int) {
    constructor(context: android.content.Context?) : this(context, 0)
    open fun startListening() { }
    open fun stopListening() { }
    open fun allocateAppWidgetId(): Int = 1
    open fun deleteAppWidgetId(appWidgetId: Int) { }
    open fun createView(context: android.content.Context?, appWidgetId: Int): android.view.View? = null
    open fun setOnProviderChangeListener(l: Any?) { }
}
