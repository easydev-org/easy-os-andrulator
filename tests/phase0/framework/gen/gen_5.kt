package android.app.job

import andru.stub.Stub

open class JobInfo {
    constructor()

    open class Builder {
        constructor(i: Int, landroidcontentcomponentname: android.content.ComponentName)
        open fun build(): android.app.job.JobInfo = Stub.make("Landroid/app/job/JobInfo;", 2) as android.app.job.JobInfo
        open fun setOverrideDeadline(j: Long): android.app.job.JobInfo.Builder = Stub.make("Landroid/app/job/JobInfo\$Builder;", 2) as android.app.job.JobInfo.Builder
    }
}

open class JobParameters {
    constructor()
    open fun completeWork(landroidappjobjobworkitem: android.app.job.JobWorkItem): Unit { }
    open fun dequeueWork(): android.app.job.JobWorkItem = Stub.make("Landroid/app/job/JobWorkItem;", 2) as android.app.job.JobWorkItem
}

open class JobScheduler {
    constructor()
    open fun enqueue(landroidappjobjobinfo: android.app.job.JobInfo, landroidappjobjobworkitem: android.app.job.JobWorkItem): Int = 0
}

open class JobServiceEngine {
    constructor(landroidappservice: android.app.Service)
}

open class JobWorkItem {
    constructor(landroidcontentintent: android.content.Intent)
    open fun getIntent(): android.content.Intent = Stub.make("Landroid/content/Intent;", 2) as android.content.Intent
}
