package android.appwidget

import andru.stub.Stub

open class AppWidgetManager {
    constructor()
    private val updates = HashMap<Int, android.widget.RemoteViews?>()
    private val providerUpdates: HashMap<String, android.widget.RemoteViews?> = HashMap()
    private val options = HashMap<Int, android.os.Bundle>()
    private val viewDataChangedCalls: ArrayList<Pair<ArrayList<Int>, Int>> = ArrayList()
    private val appWidgetIdsByProvider: HashMap<String, IntArray> = HashMap()
    private var installedProvidersCount: Int = 0
    open fun notifyAppWidgetViewDataChanged(appWidgetIds: IntArray?, viewId: Int) {
        val ids = ArrayList<Int>()
        if (appWidgetIds != null) for (id in appWidgetIds) ids.add(id)
        viewDataChangedCalls.add(Pair(ids, viewId))
    }
    open fun notifyAppWidgetViewDataChanged(appWidgetId: Int, viewId: Int) {
        notifyAppWidgetViewDataChanged(intArrayOf(appWidgetId), viewId)
    }
    fun getViewDataChangedCount(): Int = viewDataChangedCalls.size
    fun getLastViewDataChangedIds(): ArrayList<Int> = viewDataChangedCalls.lastOrNull()?.first ?: ArrayList()
    fun getLastViewDataChangedViewId(): Int = viewDataChangedCalls.lastOrNull()?.second ?: -1
    open fun updateAppWidget(appWidgetId: Int, views: android.widget.RemoteViews?) { updates.put(appWidgetId, views) }
    open fun updateAppWidget(appWidgetIds: IntArray?, views: android.widget.RemoteViews?) { if (appWidgetIds != null) for (id in appWidgetIds) updates.put(id, views) }
    open fun updateAppWidget(provider: android.content.ComponentName?, views: android.widget.RemoteViews?) {
        if (provider == null) return
        providerUpdates[provider.flattenToString()] = views
        val ids = appWidgetIdsByProvider[provider.flattenToString()]
        if (ids != null) for (id in ids) updates.put(id, views)
    }
    fun getUpdatedViews(appWidgetId: Int): android.widget.RemoteViews? = updates[appWidgetId]
    fun getUpdatedViews(provider: android.content.ComponentName?): android.widget.RemoteViews? = providerUpdates[provider?.flattenToString() ?: ""]
    open fun updateAppWidgetOptions(appWidgetId: Int, options: android.os.Bundle?) {
        if (options == null) return
        val cur = this.options.getOrPut(appWidgetId) { android.os.Bundle() }
        cur.putAll(options)
    }
    open fun getAppWidgetOptions(appWidgetId: Int): android.os.Bundle = options[appWidgetId] ?: android.os.Bundle()
    open fun getAppWidgetIds(provider: android.content.ComponentName?): IntArray = appWidgetIdsByProvider[provider?.flattenToString() ?: ""] ?: IntArray(0)
    fun setAppWidgetIds(provider: android.content.ComponentName?, ids: IntArray) { appWidgetIdsByProvider[provider?.flattenToString() ?: ""] = ids }
    open fun getInstalledProviders(): MutableList<Any?> = ArrayList()
    fun setInstalledProvidersCount(n: Int) { installedProvidersCount = n }
    fun getInstalledProvidersCount(): Int = installedProvidersCount
    private val widgetPreviews: ArrayList<Triple<String?, Int, android.widget.RemoteViews?>> = ArrayList()
    open fun setWidgetPreview(provider: android.content.ComponentName?, previewCategory: Int, preview: android.widget.RemoteViews?): Boolean {
        widgetPreviews.add(Triple(provider?.flattenToString(), previewCategory, preview))
        return true
    }
    fun getWidgetPreviewCount(): Int = widgetPreviews.size
    companion object {
        private var instanceValue: AppWidgetManager? = null
        @JvmStatic fun getInstance(context: android.content.Context?): AppWidgetManager { var i = instanceValue; if (i == null) { i = AppWidgetManager(); instanceValue = i }; return i }
    }
}

open class AppWidgetHost(context: android.content.Context?, hostId: Int) {
    private var listening: Boolean = false
    private var listenCount: Int = 0
    private var stopCount: Int = 0
    private var nextWidgetId: Int = 1
    private val allocatedIds: HashSet<Int> = HashSet()
    private val deletedIds: ArrayList<Int> = ArrayList()
    private var providerChangeListener: Any? = null
    private var lastCreateViewId: Int = -1
    private var lastCreateViewContext: android.content.Context? = null
    private var createdViewCount: Int = 0
    private var lastCreatedView: android.view.View? = null
    constructor(context: android.content.Context?) : this(context, 0)
    open fun startListening() { listening = true; listenCount++ }
    open fun stopListening() { listening = false; stopCount++ }
    fun isListening(): Boolean = listening
    fun getListenCount(): Int = listenCount
    fun getStopCount(): Int = stopCount
    open fun allocateAppWidgetId(): Int { val id = nextWidgetId++; allocatedIds.add(id); return id }
    fun getAllocatedAppWidgetIds(): HashSet<Int> = allocatedIds
    open fun deleteAppWidgetId(appWidgetId: Int) { allocatedIds.remove(appWidgetId); deletedIds.add(appWidgetId) }
    fun getDeletedAppWidgetIds(): ArrayList<Int> = deletedIds
    open fun createView(context: android.content.Context?, appWidgetId: Int): android.view.View? {
        lastCreateViewId = appWidgetId; lastCreateViewContext = context; createdViewCount++
        if (lastCreatedView == null) lastCreatedView = android.view.View(context)
        return lastCreatedView
    }
    fun getLastCreateViewId(): Int = lastCreateViewId
    fun getLastCreateViewContext(): android.content.Context? = lastCreateViewContext
    fun getCreatedViewCount(): Int = createdViewCount
    open fun setOnProviderChangeListener(l: Any?) { providerChangeListener = l }
    fun getOnProviderChangeListener(): Any? = providerChangeListener
    open fun onAppWidgetRemoved(appWidgetId: Int) { deleteAppWidgetId(appWidgetId) }
}
