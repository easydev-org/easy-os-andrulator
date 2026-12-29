// ABI client: android.appwidget real state through the public SDK surface
// (AppWidgetManager updateAppWidget by id/ids/provider, options get/set,
// view-data-changed notifications, AppWidgetHost listen/allocate/createView/
// delete/listener state via the public API).
fun main() {
    val ctx = android.app.Application()
    val mgr = android.appwidget.AppWidgetManager.getInstance(ctx)
    val rv1 = android.widget.RemoteViews("com.example", 1)
    val rv2 = android.widget.RemoteViews("com.example", 2)
    mgr.updateAppWidget(1, rv1)
    mgr.updateAppWidget(intArrayOf(2, 3), rv2)
    val comp = android.content.ComponentName("com.example", "com.example.Widget")
    mgr.updateAppWidget(comp, rv2)
    println("mgr.ids=" + mgr.getAppWidgetIds(comp).size)
    val opts = android.os.Bundle(); opts.putInt("w", 100)
    mgr.updateAppWidgetOptions(5, opts)
    println("mgr.opts=" + mgr.getAppWidgetOptions(5).getInt("w") + " missing=" + mgr.getAppWidgetOptions(99).size())
    mgr.notifyAppWidgetViewDataChanged(5, 42)
    mgr.notifyAppWidgetViewDataChanged(intArrayOf(5, 6), 43)
    println("mgr.viewData=ok")

    // AppWidgetHost (public API)
    val host = android.appwidget.AppWidgetHost(ctx, 0)
    host.startListening()
    val id1 = host.allocateAppWidgetId(); val id2 = host.allocateAppWidgetId()
    println("host.ids=" + id1 + "," + id2 + " idsList=" + host.getAppWidgetIds().joinToString(","))
    val providerInfo = android.appwidget.AppWidgetProviderInfo()
    val v = host.createView(ctx, id1, providerInfo)
    println("host.view=" + (v != null))
    host.deleteAppWidgetId(id1)
    println("host.idsAfter=" + host.getAppWidgetIds().joinToString(","))
    host.stopListening()
    println("host.done=ok")

    println("END")
}
