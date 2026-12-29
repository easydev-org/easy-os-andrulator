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

    open class Builder {
        private var jobId: Int = 0
        private var svc: android.content.ComponentName? = null
        private var extrasBundle: android.os.PersistableBundle? = null
        constructor(i: Int, landroidcontentcomponentname: android.content.ComponentName) { jobId = i; svc = landroidcontentcomponentname }
        open fun build(): android.app.job.JobInfo {
            val j = android.app.job.JobInfo(jobId, svc); j.setExtrasValue(extrasBundle); return j
        }
        open fun setOverrideDeadline(j: Long): android.app.job.JobInfo.Builder = this
        open fun setMinimumLatency(j: Long): android.app.job.JobInfo.Builder = this
        open fun setExtras(b: android.os.PersistableBundle?): android.app.job.JobInfo.Builder { extrasBundle = b; return this }
        open fun setTriggerContentUpdateDelay(j: Long): android.app.job.JobInfo.Builder = this
        open fun setTriggerContentMaxDelay(j: Long): android.app.job.JobInfo.Builder = this
        open fun setTraceTag(s: String?): android.app.job.JobInfo.Builder = this
        open fun setRequiresStorageNotLow(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setRequiresDeviceIdle(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setRequiresCharging(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setRequiresBatteryNotLow(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setRequiredNetworkType(t: Int): android.app.job.JobInfo.Builder = this
        open fun setRequiredNetwork(r: Any?): android.app.job.JobInfo.Builder = this
        open fun setPersisted(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setImportantWhileForeground(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setExpedited(b: Boolean): android.app.job.JobInfo.Builder = this
        open fun setBackoffCriteria(j: Long, i: Int): android.app.job.JobInfo.Builder = this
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
