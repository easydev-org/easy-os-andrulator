package android.service.quicksettings

import andru.stub.Stub

open class TileService {
    private var activityAndCollapseCount: Int = 0
    private var lastPendingIntent: android.app.PendingIntent? = null
    private var lastIntent: android.content.Intent? = null
    private var lockedValue: Boolean = false
    constructor()
    open fun startActivityAndCollapse(pendingIntent: android.app.PendingIntent?) { activityAndCollapseCount++; lastPendingIntent = pendingIntent }
    open fun startActivityAndCollapse(intent: android.content.Intent?) { activityAndCollapseCount++; lastIntent = intent }
    fun getActivityAndCollapseCount(): Int = activityAndCollapseCount
    fun getLastPendingIntent(): android.app.PendingIntent? = lastPendingIntent
    fun getLastIntent(): android.content.Intent? = lastIntent
    fun isLocked(): Boolean = lockedValue
    fun setLockedForTest(b: Boolean) { lockedValue = b }
    companion object {
        private var listeningStateCount: Int = 0
        @JvmStatic fun requestListeningState(context: android.content.Context?, component: android.content.ComponentName?) { listeningStateCount++ }
        fun getListeningStateRequestCount(): Int = listeningStateCount
    }
}
