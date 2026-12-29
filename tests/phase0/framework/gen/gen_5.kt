package android.app.job

import andru.stub.Stub

open class JobInfo {
    private var jobIdValue: Int = 0
    private var serviceValue: android.content.ComponentName? = null
    private var extrasValue: android.os.PersistableBundle? = null
    constructor()
    constructor(id: Int, service: android.content.ComponentName?) { this.jobIdValue = id; this.serviceValue = service }
    open fun getId(): Int = jobIdValue
    open fun getService(): android.content.ComponentName? = serviceValue
    open fun getExtras(): android.os.PersistableBundle? = extrasValue
    internal fun setExtrasValue(b: android.os.PersistableBundle?) { extrasValue = b }
    private var expeditedValue: Boolean = false
    private var persistedValue: Boolean = false
    private var requiresChargingValue: Boolean = false
    private var requiresDeviceIdleValue: Boolean = false
    private var requiresBatteryNotLowValue: Boolean = false
    private var requiresStorageNotLowValue: Boolean = false
    private var requiredNetworkTypeValue: Int = 0
    private var overrideDeadlineValue: Long = -1L
    private var minimumLatencyValue: Long = -1L
    private var backoffDelayValue: Long = -1L
    private var backoffPolicyValue: Int = 0
    internal fun setBuilderState(ex: Boolean, p: Boolean, ch: Boolean, idle: Boolean, bat: Boolean, stor: Boolean, net: Int, dl: Long, lat: Long, bd: Long, bp: Int) {
        expeditedValue = ex; persistedValue = p; requiresChargingValue = ch; requiresDeviceIdleValue = idle
        requiresBatteryNotLowValue = bat; requiresStorageNotLowValue = stor; requiredNetworkTypeValue = net
        overrideDeadlineValue = dl; minimumLatencyValue = lat; backoffDelayValue = bd; backoffPolicyValue = bp
    }
    open fun isExpedited(): Boolean = expeditedValue
    open fun isPersisted(): Boolean = persistedValue
    open fun isRequireCharging(): Boolean = requiresChargingValue
    open fun isRequireDeviceIdle(): Boolean = requiresDeviceIdleValue
    open fun isRequireBatteryNotLow(): Boolean = requiresBatteryNotLowValue
    open fun isRequireStorageNotLow(): Boolean = requiresStorageNotLowValue
    open fun getNetworkType(): Int = requiredNetworkTypeValue
    open fun getMaxExecutionDelayMillis(): Long = overrideDeadlineValue
    open fun getMinLatencyMillis(): Long = minimumLatencyValue
    open fun getBackoffDelayMillis(): Long = backoffDelayValue
    open fun getBackoffPolicy(): Int = backoffPolicyValue

    open class Builder {
        private var jobId: Int = 0
        private var svc: android.content.ComponentName? = null
        private var extrasBundle: android.os.PersistableBundle? = null
        private var expedited: Boolean = false
        private var persisted: Boolean = false
        private var requiresCharging: Boolean = false
        private var requiresDeviceIdle: Boolean = false
        private var requiresBatteryNotLow: Boolean = false
        private var requiresStorageNotLow: Boolean = false
        private var requiredNetworkType: Int = 0
        private var overrideDeadline: Long = -1L
        private var minimumLatency: Long = -1L
        private var backoffDelay: Long = -1L
        private var backoffPolicy: Int = 0
        constructor(i: Int, landroidcontentcomponentname: android.content.ComponentName) { jobId = i; svc = landroidcontentcomponentname }
        open fun build(): android.app.job.JobInfo {
            val j = android.app.job.JobInfo(jobId, svc); j.setExtrasValue(extrasBundle); j.setBuilderState(expedited, persisted, requiresCharging, requiresDeviceIdle, requiresBatteryNotLow, requiresStorageNotLow, requiredNetworkType, overrideDeadline, minimumLatency, backoffDelay, backoffPolicy); return j
        }
        open fun setOverrideDeadline(j: Long): android.app.job.JobInfo.Builder { overrideDeadline = j; return this }
        open fun setMinimumLatency(j: Long): android.app.job.JobInfo.Builder { minimumLatency = j; return this }
        open fun setExtras(b: android.os.PersistableBundle?): android.app.job.JobInfo.Builder { extrasBundle = b; return this }
        open fun setTriggerContentUpdateDelay(j: Long): android.app.job.JobInfo.Builder = this
        open fun setTriggerContentMaxDelay(j: Long): android.app.job.JobInfo.Builder = this
        open fun setTraceTag(s: String?): android.app.job.JobInfo.Builder = this
        open fun setRequiresStorageNotLow(b: Boolean): android.app.job.JobInfo.Builder { requiresStorageNotLow = b; return this }
        open fun setRequiresDeviceIdle(b: Boolean): android.app.job.JobInfo.Builder { requiresDeviceIdle = b; return this }
        open fun setRequiresCharging(b: Boolean): android.app.job.JobInfo.Builder { requiresCharging = b; return this }
        open fun setRequiresBatteryNotLow(b: Boolean): android.app.job.JobInfo.Builder { requiresBatteryNotLow = b; return this }
        open fun setRequiredNetworkType(t: Int): android.app.job.JobInfo.Builder { requiredNetworkType = t; return this }
        open fun setRequiredNetwork(r: Any?): android.app.job.JobInfo.Builder = this
        open fun setPersisted(b: Boolean): android.app.job.JobInfo.Builder { persisted = b; return this }
        open fun setImportantWhileForeground(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setExpedited(b: Boolean): android.app.job.JobInfo.Builder { expedited = b; return this }
        open fun setBackoffCriteria(j: Long, i: Int): android.app.job.JobInfo.Builder { backoffDelay = j; backoffPolicy = i; return this }
        open fun addTriggerContentUri(u: Any?): android.app.job.JobInfo.Builder = this
    }
}

open class JobParameters {
    private val completed: ArrayList<android.app.job.JobWorkItem> = ArrayList()
    private var workCount: Int = 0
    constructor()
    open fun completeWork(workItem: android.app.job.JobWorkItem?) { if (workItem != null) completed.add(workItem) }
    open fun dequeueWork(): android.app.job.JobWorkItem? = if (workCount > 0) { workCount--; android.app.job.JobWorkItem(null) } else null
    fun getCompletedCount(): Int = completed.size
    fun getCompletedWork(): ArrayList<android.app.job.JobWorkItem> = completed
    fun enqueueWorkForTest() { workCount++ }
}

open class JobScheduler {
    constructor()
    private val pending = java.util.ArrayList<android.app.job.JobInfo>()
    private var nextJobId = 10000
    private val workItems: ArrayList<android.app.job.JobWorkItem> = ArrayList()
    open fun enqueue(jobInfo: android.app.job.JobInfo, workItem: android.app.job.JobWorkItem?): Int {
        if (workItem != null) workItems.add(workItem)
        return enqueue(jobInfo)
    }
    fun getWorkItemCount(): Int = workItems.size
    open fun enqueue(jobInfo: android.app.job.JobInfo): Int {
        // Minimal in-memory job scheduler: accept the job and remember it.
        val id = if (jobInfo.getId() != 0) jobInfo.getId() else nextJobId++
        pending.add(jobInfo)
        return 1
    }
    open fun cancel(jobId: Int) {
        val it = pending.iterator()
        while (it.hasNext()) { if (it.next().getId() == jobId) it.remove() }
    }
    open fun cancelAll() { pending.clear() }
    open fun getAllPendingJobs(): MutableList<android.app.job.JobInfo> = java.util.ArrayList(pending)
    open fun forNamespace(namespace: String?): android.app.job.JobScheduler = this
    open fun schedule(jobInfo: android.app.job.JobInfo): Int = enqueue(jobInfo)
}

open class JobServiceEngine {
    constructor(landroidappservice: android.app.Service)
}

open class JobWorkItem {
    private var intentValue: android.content.Intent? = null
    private var workId: Int = 0
    constructor(intent: android.content.Intent?) { intentValue = intent }
    open fun getIntent(): android.content.Intent? = intentValue
    fun getWorkId(): Int = workId
}
