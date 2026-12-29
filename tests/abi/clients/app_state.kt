// ABI client: android.app real state through the public SDK surface
// (Activity title/transitions/locks/recreate, Application.onTerminate,
// PendingIntent send/cancel, RemoteAction, RemoteInput results,
// Person, NotificationChannelGroup, ActivityOptions, UiModeManager,
// RoleManager, DialogFragment, JobScheduler).
fun main() {
    val ctx = android.app.Application()

    // Activity (subclass, public API)
    val act = object : android.app.Activity() {}
    act.setTitle("Hello")
    println("act.title=" + act.getTitle())
    act.overridePendingTransition(1, 2)
    act.overrideActivityTransition(0, 3, 4)
    act.setShowWhenLocked(true); act.setTurnScreenOn(true)
    act.recreate()
    println("act.child=" + act.isChild() + " finishing=" + act.isFinishing())

    // Application
    ctx.onTerminate()
    println("app.perm=" + ctx.checkPermission("android.permission.CAMERA", 1, 1))

    // PendingIntent
    val intent = android.content.Intent("android.intent.action.VIEW")
    val pi = android.app.PendingIntent.getActivity(ctx, 5, intent, 0)
    var finished = 0
    val of = object : android.app.PendingIntent.OnFinished {
        override fun onSendFinished(pendingIntent: android.app.PendingIntent?, intent: android.content.Intent?, resultCode: Int, resultData: String?, resultExtras: android.os.Bundle?) {
            finished++
        }
    }
    pi.send(7, of, null)
    println("pi.finished=" + finished + " sender=" + (pi.getIntentSender() != null))

    // RemoteAction
    val icon = android.graphics.drawable.Icon.createWithResource("com.example", 1)
    val ra = android.app.RemoteAction(icon, "title", "desc", pi)
    ra.setEnabled(false); ra.setShouldShowIcon(false)
    println("remoteAction=" + ra.getTitle() + "," + ra.getContentDescription() + " enabled=" + ra.isEnabled() + " showIcon=" + ra.shouldShowIcon())

    // RemoteInput
    val ri = android.app.RemoteInput.Builder("key1").setLabel("Reply").setAllowFreeFormInput(true).setChoices(arrayOf<CharSequence>("a", "b")).build()
    println("remoteInput=" + ri.getResultKey() + "," + ri.getLabel() + "," + ri.getAllowFreeFormInput() + " choices=" + ri.getChoices().size)
    val target = android.content.Intent()
    val results = android.os.Bundle(); results.putString("key1", "hello")
    android.app.RemoteInput.addResultsToIntent(arrayOf(ri), target, results)
    println("remoteInput.results=" + android.app.RemoteInput.getResultsFromIntent(target)?.getString("key1"))

    // Person
    val person = android.app.Person.Builder().setName("Alice").setKey("k").setBot(true).setImportant(true).build()
    println("person=" + person.getName() + "," + person.getKey() + " bot=" + person.isBot() + " important=" + person.isImportant())

    // NotificationChannelGroup
    val g = android.app.NotificationChannelGroup("g1", "Group")
    g.setDescription("desc")
    println("group=" + g.getId() + "," + g.getName() + " blocked=" + g.isBlocked())

    // ActivityOptions
    val opts = android.app.ActivityOptions.makeBasic()
    opts.setLaunchBounds(android.graphics.Rect(0, 0, 10, 10))
    opts.requestUsageTimeReport(pi)
    println("opts=" + opts.getLaunchBounds()?.width() + " bundle=" + (opts.toBundle() != null))

    // UiModeManager / RoleManager / JobScheduler via system services
    val um = ctx.getSystemService(android.content.Context.UI_MODE_SERVICE) as android.app.UiModeManager
    println("uimode=" + um.getCurrentModeType())
    val rm = ctx.getSystemService(android.content.Context.ROLE_SERVICE) as android.app.role.RoleManager
    println("role=" + rm.isRoleAvailable(android.app.role.RoleManager.ROLE_BROWSER) + "," + rm.isRoleHeld(android.app.role.RoleManager.ROLE_BROWSER))
    val js = ctx.getSystemService(android.content.Context.JOB_SCHEDULER_SERVICE) as android.app.job.JobScheduler
    println("job=" + js.getAllPendingJobs().size)

    // DialogFragment
    val df = android.app.DialogFragment()
    df.setShowsDialog(false)
    df.onCancel(null)
    println("dialog=" + df.showsDialog)

    // NotificationManager channels are real NotificationChannel objects (bnyro.clock crash fix)
    val nm = ctx.getSystemService(android.content.Context.NOTIFICATION_SERVICE) as android.app.NotificationManager
    val ch = android.app.NotificationChannel("clock", "Clock", 3)
    nm.createNotificationChannel(ch)
    val chans = nm.getNotificationChannels()
    println("channels=" + chans.size + " same=" + (chans[0] === ch) + " id=" + nm.getNotificationChannel("clock")?.getId())
    nm.deleteNotificationChannel("clock")
    println("channels.afterDelete=" + nm.getNotificationChannels().size + " get=" + (nm.getNotificationChannel("clock") == null))

    println("END")
}
