package android.os

class CancellationSignal {
    interface OnCancelListener { fun onCancel() }
    private var listener: OnCancelListener? = null
    private var canceled: Boolean = false
    fun setOnCancelListener(l: OnCancelListener?) {
        listener = l
        if (canceled && l != null) l.onCancel()
    }
    fun cancel() {
        if (canceled) return
        canceled = true
        listener?.onCancel()
    }
    fun throwIfCanceled() { if (canceled) throw android.os.OperationCanceledException() }
    fun isCanceled(): Boolean = canceled
}

/** Real android.os.Message: fields + obtain pool + sendToTarget into target Handler. */
open class Message {
    @JvmField var what: Int = 0
    @JvmField var obj: Any? = null
    @JvmField var arg1: Int = 0
    @JvmField var arg2: Int = 0
    @JvmField var data: Bundle? = null
    private var targetField: Handler? = null
    private var callbackField: Runnable? = null
    var whenMillis: Long = 0
    private var asynchronous: Boolean = false
    constructor() { }
    constructor(what: Int, obj: Any?) { this.what = what; this.obj = obj }
    open fun isAsynchronous(): Boolean = asynchronous
    open fun setAsynchronous(z: Boolean) { asynchronous = z }
    open fun sendToTarget() { val t = targetField; if (t != null) t.sendMessage(this) }
    open fun getTarget(): Handler? = targetField
    open fun setTarget(h: Handler?) { targetField = h }
    open fun getCallback(): Runnable? = callbackField
    open fun setCallback(r: Runnable?) { callbackField = r }
    open fun getWhen(): Long = whenMillis
    open fun setWhen(w: Long) { whenMillis = w }
    open fun getData(): Bundle { var d = data; if (d == null) { d = Bundle(); data = d }; return d }
    open fun setData(b: Bundle?) { data = b }
    open fun peekData(): Bundle? = data
    open fun getObj(): Any? = obj
    open fun setObj(o: Any?) { obj = o }
    open fun getWhat(): Int = what
    open fun setWhat(w: Int) { what = w }
    open fun getArg1(): Int = arg1
    open fun setArg1(a: Int) { arg1 = a }
    open fun getArg2(): Int = arg2
    open fun setArg2(a: Int) { arg2 = a }
    open fun recycle() { }
    open fun copyFrom(o: Message?) {
        if (o == null) return
        what = o.what; arg1 = o.arg1; arg2 = o.arg2; obj = o.obj; data = o.data; callbackField = o.callbackField
    }
    override fun toString(): String = "Message{what=" + what + " arg1=" + arg1 + " arg2=" + arg2 + " obj=" + obj + "}"
    companion object {
        @JvmStatic fun obtain(): Message = Message()
        @JvmStatic fun obtain(what: Int): Message = Message(what, null)
        @JvmStatic fun obtain(what: Int, obj: Any?): Message = Message(what, obj)
        @JvmStatic fun obtain(h: Handler?, what: Int): Message = Message(what, null).also { it.targetField = h }
        @JvmStatic fun obtain(h: Handler?, what: Int, obj: Any?): Message = Message(what, obj).also { it.targetField = h }
        @JvmStatic fun obtain(h: Handler?, r: Runnable?): Message = Message().also { it.targetField = h; it.callbackField = r }
        @JvmStatic fun obtain(h: Handler?, what: Int, arg1: Int, arg2: Int): Message = Message(what, null).also { it.targetField = h; it.arg1 = arg1; it.arg2 = arg2 }
        @JvmStatic fun obtain(o: Message): Message = Message().also { it.copyFrom(o) }
    }
}
open class Handler {
    private var looperField: Looper
    private var callback: Callback? = null
    constructor() { looperField = Looper.getMainLooper() }
    constructor(cb: Callback?) { looperField = Looper.getMainLooper(); callback = cb }
    constructor(l: Looper) { looperField = l }
    constructor(l: Looper, cb: Callback?) { looperField = l; callback = cb }
    constructor(l: Looper, cb: Callback?, async: Boolean) { looperField = l; callback = cb }
    fun getLooper(): Looper = looperField
    fun getImpl(): Any? = this
    fun getMessageName(msg: Message?): String? = msg?.let { "Message(" + it.what + ")" }
    interface Callback { fun handleMessage(msg: Message): Boolean }
    open fun handleMessage(msg: Message) {
        val cb = callback
        if (cb != null) cb.handleMessage(msg)
    }
    internal fun dispatchMessage(msg: Message): Boolean {
        val cb = callback
        if (cb != null) return cb.handleMessage(msg)
        if (msg.getCallback() != null) return false
        handleMessage(msg)
        return true
    }
    fun obtainMessage(): Message = Message().also { it.setTarget(this) }
    fun obtainMessage(what: Int): Message = Message(what, null).also { it.setTarget(this) }
    fun obtainMessage(what: Int, obj: Any?): Message = Message(what, obj).also { it.setTarget(this) }
    fun obtainMessage(what: Int, arg1: Int, arg2: Int): Message = Message(what, null).also { it.setTarget(this); it.arg1 = arg1; it.arg2 = arg2 }
    fun obtainMessage(what: Int, arg1: Int, arg2: Int, obj: Any?): Message = Message(what, obj).also { it.setTarget(this); it.arg1 = arg1; it.arg2 = arg2 }
    fun sendMessage(msg: Message): Boolean {
        msg.setTarget(this)
        msg.whenMillis = Looper.now()
        looperField.enqueue(msg)
        return true
    }
    fun sendMessageDelayed(msg: Message, delayMillis: Long): Boolean {
        msg.setTarget(this)
        msg.whenMillis = Looper.now() + delayMillis
        looperField.enqueue(msg)
        return true
    }
    fun sendMessageAtTime(msg: Message, uptimeMillis: Long): Boolean {
        msg.setTarget(this)
        msg.whenMillis = uptimeMillis
        looperField.enqueue(msg)
        return true
    }
    fun post(r: Runnable): Boolean {
        val m = Message()
        m.setCallback(r)
        m.setTarget(this)
        m.whenMillis = Looper.now()
        looperField.enqueue(m)
        return true
    }
    fun postDelayed(r: Runnable, delayMillis: Long): Boolean {
        val m = Message()
        m.setCallback(r)
        m.setTarget(this)
        m.whenMillis = Looper.now() + delayMillis
        looperField.enqueue(m)
        return true
    }
    fun postAtTime(r: Runnable, uptimeMillis: Long): Boolean {
        val m = Message()
        m.setCallback(r)
        m.setTarget(this)
        m.whenMillis = uptimeMillis
        looperField.enqueue(m)
        return true
    }
    fun postAtFrontOfQueue(r: Runnable): Boolean { return post(r) }
    fun hasMessages(what: Int): Boolean { return looperField.hasMessages(what) }
    fun sendEmptyMessage(what: Int): Boolean { return sendMessage(Message(what, null)) }
    fun sendEmptyMessageDelayed(what: Int, delayMillis: Long): Boolean { return sendMessageDelayed(Message(what, null), delayMillis) }
    fun sendEmptyMessageAtTime(what: Int, uptimeMillis: Long): Boolean { return sendMessageAtTime(Message(what, null), uptimeMillis) }
    fun sendMessageAtFrontOfQueue(msg: Message): Boolean { return sendMessage(msg) }
    fun removeCallbacks(r: Runnable): Boolean { looperField.removeCallbacks(r, null); return true }
    fun removeCallbacks(r: Runnable, token: Any?) { looperField.removeCallbacks(r, token) }
    fun removeMessages(what: Int) { looperField.removeMessages(what, null) }
    fun removeMessages(what: Int, obj: Any?) { looperField.removeMessages(what, obj) }
    fun removeCallbacksAndMessages(token: Any?) { looperField.removeCallbacksAndMessages(token) }
    companion object {
        @JvmStatic fun createAsync(l: Looper, cb: Callback?): Handler = Handler(l, cb)
        @JvmStatic fun createAsync(l: Looper): Handler = Handler(l)
    }
}

interface IBinder {
    interface DeathRecipient { fun binderDied() }
    fun linkToDeath(recipient: DeathRecipient?, flags: Int) { }
    fun unlinkToDeath(recipient: DeathRecipient?, flags: Int): Boolean = false
    fun isBinderAlive(): Boolean = true
    fun pingBinder(): Boolean = true
}
open class Binder : IBinder {
    private var interfaceValue: android.os.IInterface? = null
    private var descriptorValue: String? = null
    private var pendingCommands: Int = 0
    private var lastTransactionCode: Int = -1
    private val deathRecipients: ArrayList<IBinder.DeathRecipient?> = ArrayList()
    private var deathNotified: Boolean = false
    private var localRefCount: Int = 0
    private var alive: Boolean = true
    fun attachInterface(owner: android.os.IInterface?, descriptor: String?) { interfaceValue = owner; descriptorValue = descriptor }
    fun getInterfaceDescriptor(): String? = descriptorValue
    fun queryLocalInterface(descriptor: String?): android.os.IInterface? = if (descriptor == descriptorValue) interfaceValue else null
    fun flushPendingCommands() { pendingCommands = 0 }
    fun getLastTransactionCode(): Int = lastTransactionCode
    private var weakRefCount: Int = 0
    private var weakRefPinned: Boolean = false
    private var inFlight: Int = 0
    private var maxInFlight: Int = 0
    private var totalTransactions: Int = 0
    private val threadIds: ArrayList<Long> = ArrayList()
    private val txStack: ArrayList<String> = ArrayList()
    private var txMaxDepth: Int = 0
    /** Oneway transactions accepted without a reply (kernel binder oneway queue semantics). */
    private var onewayCount: Int = 0
    private var nestedTasks: Int = 0
    fun getTxMaxDepth(): Int = txMaxDepth
    fun getOnewayCount(): Int = onewayCount
    fun getNestedTaskCount(): Int = nestedTasks
    /** Binder.dispatchTransaction-style reentrant call used to test transaction stack depth. */
    fun nestedTransact(code: Int, data: android.os.Parcel?, reply: android.os.Parcel?, flags: Int, depth: Int): Boolean {
        nestedTasks++
        return transact(code, data, reply, flags)
    }
    fun countOneway() { onewayCount++ }
    /** Transactions currently being executed (serialized like one kernel binder thread per node). */
    fun getInFlightTransactions(): Int = inFlight
    fun getMaxInFlightTransactions(): Int = maxInFlight
    fun getTotalTransactions(): Int = totalTransactions
    fun getTransactionThreadIds(): List<Long> = threadIds
    /** Local reference counting semantics (as if a kernel binder node were held by the host). */
    fun addLocalRef() { localRefCount++; weakRefPinned = true }
    fun releaseLocalRef(): Boolean { if (localRefCount > 0) localRefCount--; if (localRefCount == 0) weakRefPinned = false; return localRefCount == 0 }
    fun getLocalRefCount(): Int = localRefCount
    /** Weak references (Binder.incStrong/decStrong analogue): weak refs keep no strong ref; the node
     *  stays alive while weakRefCount > 0 OR a strong ref exists; once both are zero the node is dead. */
    fun addWeakRef() { weakRefCount++; if (alive) { /* weak ref keeps proxy alive */ } }
    fun releaseWeakRef(): Boolean { if (weakRefCount > 0) weakRefCount--; if (weakRefCount == 0 && localRefCount == 0) { notifyDeath(); return true }; return false }
    fun getWeakRefCount(): Int = weakRefCount
    fun isWeakAlive(): Boolean = alive || weakRefCount > 0 || localRefCount > 0
    override fun linkToDeath(recipient: IBinder.DeathRecipient?, flags: Int) {
        if (recipient == null) throw IllegalArgumentException("recipient is null")
        // weak refs alone do not keep death recipients from firing: only the strong node does
        if (!alive) { recipient.binderDied(); return }
        if (!deathRecipients.contains(recipient)) deathRecipients.add(recipient)
    }
    override fun unlinkToDeath(recipient: IBinder.DeathRecipient?, flags: Int): Boolean {
        val i = deathRecipients.indexOf(recipient)
        if (i >= 0) { deathRecipients.removeAt(i); return true }
        return false
    }
    override fun isBinderAlive(): Boolean = alive
    override fun pingBinder(): Boolean = alive
    /** Mark the node dead and notify all registered death recipients exactly once. */
    fun notifyDeath() {
        if (!alive) return
        alive = false
        if (deathNotified) return
        deathNotified = true
        val list = ArrayList(deathRecipients)
        for (r in list) { try { r?.binderDied() } catch (e: Throwable) { } }
    }
    fun getDeathRecipientCount(): Int = deathRecipients.size
    protected fun markDead() = notifyDeath()
    /** Perform a synchronous Binder transaction (marshalled Parcel in, Parcel reply out).
     *  When this binder is a [BinderProxy] with a remote service name the transaction is routed
     *  through the host to a separate OS process (real multi-process Binder-equivalent). */
    open fun transact(code: Int, data: android.os.Parcel?, reply: android.os.Parcel?, flags: Int): Boolean {
        val d = data ?: android.os.Parcel()
        val r = reply ?: android.os.Parcel()
        // The kernel Binder reads the transaction data from offset 0; the reply starts empty.
        d.setDataPosition(0)
        // Binder driver semantics: transactions to one node are serialized (a single kernel
        // binder thread is dispatched per transaction).  Track concurrency and issuing threads.
        synchronized(this) {
            inFlight++
            if (inFlight > maxInFlight) maxInFlight = inFlight
            totalTransactions++
            val tid = Thread.currentThread().getId()
            if (!threadIds.contains(tid)) threadIds.add(tid)
        }
        // Reentrant transactions from inside onTransact (a node calling itself) are allowed by the
        // binder driver: transaction stack depth and thread id are tracked here.
        txStack.add(code.toString())
        if (txStack.size > txMaxDepth) txMaxDepth = txStack.size
        try {
            return onTransact(code, d, r, flags)
        } finally {
            if (txStack.isNotEmpty()) txStack.removeAt(txStack.size - 1)
            synchronized(this) { inFlight-- }
        }
    }
    /** Local handler (invoked in the target process for a transaction). */
    open fun onTransact(code: Int, data: android.os.Parcel?, reply: android.os.Parcel?, flags: Int): Boolean { lastTransactionCode = code; pendingCommands++; return code != 0 }
    companion object {
        const val FLAG_ONEWAY = 1
        const val FLAG_REPLY = 16
        @JvmStatic external fun nativeBinderTransact(service: String, code: Int, data: ByteArray): ByteArray?
        /** Run several transactions to the same service concurrently (each in its own OS process). */
        @JvmStatic external fun nativeBinderTransactBatch(service: String, codes: IntArray, datas: Array<ByteArray>): Array<ByteArray?>?
    }
}

/**
 * Client-side handle for a Binder owned by another app/process (package/.Class form).
 * `transact()` marshals the Parcel, routes it to the host's Binder bridge, which starts a
 * separate OS process for the target service and lets its Binder.onTransact() run the call;
 * the reply Parcel bytes come back to this process and are unmarshalled here.
 */
open class BinderProxy(private val service: String) : Binder() {
    override fun transact(code: Int, data: android.os.Parcel?, reply: android.os.Parcel?, flags: Int): Boolean {
        val d = data ?: android.os.Parcel()
        // FLAG_ONEWAY: the kernel queues the transaction and returns immediately; no reply is
        // produced by the target and the caller's reply Parcel is untouched.
        if ((flags and FLAG_ONEWAY) != 0) {
            countOneway()
            Binder.nativeBinderTransact(service, code, d.marshall())
            return true
        }
        val out = Binder.nativeBinderTransact(service, code, d.marshall()) ?: run {
            // Remote endpoint is gone: notify death recipients like a kernel binder death.
            markDead()
            return false
        }
        val r = reply ?: android.os.Parcel()
        r.unmarshall(out)
        return true
    }
    fun getServiceName(): String = service
    /** Concurrent batch: N transactions dispatched in parallel to separate child processes. */
    fun transactBatch(codes: IntArray, datas: Array<ByteArray>): Array<ByteArray?>? = nativeBinderTransactBatch(service, codes, datas)
    /** Thread-level concurrency probe: issues N transactions from N Java Threads (each thread
     *  blocks on its own remote transaction) and returns the replies in issue order. */
    fun transactFromThreads(codes: IntArray, datas: Array<ByteArray>): Array<ByteArray?>? {
        val n = codes.size
        val out = arrayOfNulls<ByteArray>(n)
        val threads = arrayOfNulls<Thread>(n)
        for (i in 0 until n) {
            val t = object : Thread() {
                override fun run() {
                    val p = Parcel(); p.unmarshall(datas[i]); p.setDataPosition(0)
                    val r = Parcel()
                    if (transact(codes[i], p, r, 0)) out[i] = r.marshall()
                }
            }
            t.setName("binder-client-" + i)
            threads[i] = t
            t.start()
        }
        for (t in threads) { try { t?.join() } catch (e: Throwable) { } }
        return out
    }
}


/**
 * Real android.os.HandlerThread: a thread with its own Looper. The VM is
 * single-threaded, so instead of blocking the main loop this registers the
 * Looper with Looper.drainAll(), which the frame pump drains cooperatively
 * (like a background HandlerThread running its message loop).
 */
open class HandlerThread : Thread {
    private var looperField: Looper? = null
    private var priorityValue: Int = 0
    constructor(name: String?) : super(name) { }
    constructor(name: String?, priority: Int) : super(name) { priorityValue = priority }
    override fun start() {
        val l = Looper()
        looperField = l
        Looper.registerLooper(l)
        setInstanceStarted()
    }
    private var instanceStarted: Boolean = false
    private fun setInstanceStarted() { instanceStarted = true }
    fun isInstanceStarted(): Boolean = instanceStarted
    open fun getLooper(): Looper? {
        var l = looperField
        if (l == null) { l = Looper(); looperField = l; Looper.registerLooper(l) }
        return l
    }
    open fun getThreadId(): Int = 1
    open fun quit(): Boolean {
        val l = looperField
        if (l != null) { l.quit(); Looper.unregisterLooper(l) }
        return true
    }
    open fun quitSafely(): Boolean = quit()
}
