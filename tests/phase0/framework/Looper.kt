package android.os

import kotlin.jvm.JvmStatic

/** Single-threaded message queue with delayed delivery and Handler targets. */
class Looper private constructor(isMain: Boolean) {
    constructor() : this(false)
    private var items: Array<Message?> = arrayOfNulls(16)
    private var head: Int = 0
    private var tail: Int = 0
    private var quitting: Boolean = false
    private val thread: Thread = if (isMain) nativeMainThread() else Thread.currentThread()
    private val idleHandlers = ArrayList<Runnable>()

    fun getThread(): Thread = thread
    fun isQuitting(): Boolean = quitting
    fun quit() { quitting = true }
    fun quitSafely() { quitting = true }

    fun enqueue(m: Message) {
        if (tail == items.size) {
            if (head > 0) {
                var i = head
                var j = 0
                while (i < tail) { items[j] = items[i]; i++; j++ }
                tail = tail - head
                head = 0
            } else {
                val bigger = arrayOfNulls<Message?>(items.size * 2)
                var i = 0
                while (i < items.size) { bigger[i] = items[i]; i++ }
                items = bigger
            }
        }
        var pos = tail
        while (pos > head && items[pos - 1]!!.whenMillis > m.whenMillis) {
            items[pos] = items[pos - 1]
            pos--
        }
        items[pos] = m
        tail++
    }

    fun post(m: Message) { enqueue(m) }

    fun poll(): Message? {
        if (head == tail) return null
        val m = items[head]
        items[head] = null
        head++
        if (head == tail) { head = 0; tail = 0 }
        return m
    }

    fun peekWhen(): Long = if (head == tail) Long.MAX_VALUE else items[head]!!.whenMillis
    fun removeCallbacks(r: Runnable, token: Any? = null): Int {
        var removed = 0
        var i = head
        while (i < tail) {
            val m = items[i]
            if (m != null && m.getCallback() === r && (token == null || m.obj === token)) {
                // shift left
                var j = i
                while (j + 1 < tail) { items[j] = items[j + 1]; j++ }
                items[tail - 1] = null
                tail--
                removed++
            } else i++
        }
        if (head == tail) { head = 0; tail = 0 }
        return removed
    }
    fun removeCallbacksAndMessages(token: Any?): Int {
        var removed = 0
        var i = head
        while (i < tail) {
            val m = items[i]
            if (m != null && (token == null || m.obj === token || m.getTarget() === token)) {
                var j = i
                while (j + 1 < tail) { items[j] = items[j + 1]; j++ }
                items[tail - 1] = null
                tail--
                removed++
            } else i++
        }
        if (head == tail) { head = 0; tail = 0 }
        return removed
    }
    fun removeMessages(what: Int, token: Any? = null): Int {
        var removed = 0
        var i = head
        while (i < tail) {
            val m = items[i]
            if (m != null && m.what == what && (token == null || m.obj === token)) {
                var j = i
                while (j + 1 < tail) { items[j] = items[j + 1]; j++ }
                items[tail - 1] = null
                tail--
                removed++
            } else i++
        }
        if (head == tail) { head = 0; tail = 0 }
        return removed
    }
    fun hasMessages(): Boolean = head != tail
    fun hasMessages(what: Int): Boolean {
        var i = head
        while (i < tail) {
            val m = items[i]
            if (m != null && m.what == what) return true
            i++
        }
        return false
    }
    fun addIdleHandler(h: Runnable) { idleHandlers.add(h) }
    fun removeIdleHandler(h: Runnable) { idleHandlers.remove(h) }

    /** Deliver all messages whose time has come. Returns the number delivered. */
    fun drain(now: Long, max: Int): Int {
        var n = 0
        while (n < max) {
            val m = peekWhen()
            if (m > now) break
            val msg = poll() ?: break
            n++
            if (msg.getCallback() != null) {
                msg.getCallback()!!.run()
            } else {
                val h = msg.getTarget()
                if (h != null && !h.dispatchMessage(msg)) h.handleMessage(msg)
            }
        }
        if (n == 0 && head == tail && idleHandlers.size > 0) {
            for (h in ArrayList(idleHandlers)) h.run()
        }
        return n
    }

    /** Legacy synchronous drain (no clock): deliver everything queued in FIFO order. */
    fun loop(handler: Handler) {
        while (true) {
            val m = poll() ?: break
            if (m.getTarget() == null) m.setTarget(handler)
            if (m.getCallback() != null) m.getCallback()!!.run() else handler.handleMessage(m)
        }
    }

    companion object {
        private val extraLoopers = ArrayList<Looper>()
        @JvmStatic fun registerLooper(l: Looper) { if (!extraLoopers.contains(l)) extraLoopers.add(l) }
        @JvmStatic fun unregisterLooper(l: Looper) { extraLoopers.remove(l) }
        @JvmStatic fun drainAll(now: Long, max: Int): Int {
            var n = 0
            val list = ArrayList(extraLoopers)
            for (l in list) {
                if (n >= max) break
                n += l.drain(now, max - n)
            }
            return n
        }
        @JvmStatic fun nextAllWhen(): Long {
            var w = main.peekWhen()
            for (l in extraLoopers) { val lw = l.peekWhen(); if (lw < w) w = lw }
            return w
        }
        @JvmStatic external fun nativeMainThread(): Thread
        @JvmStatic external fun nativeEnterMainThread(): Thread?
        @JvmStatic external fun nativeRestoreThread(prev: Thread?)
        /** Run [block] with Thread.currentThread() reporting the main thread. */
        @JvmStatic fun runOnMain(block: Runnable) {
            val prev = nativeEnterMainThread()
            try { block.run() } finally { nativeRestoreThread(prev) }
        }
        private val main = Looper(true)
        @JvmStatic fun getMainLooper(): Looper = main
        @JvmStatic fun getMainLooperOrNull(): Looper? = main
        @JvmStatic fun myLooper(): Looper? {
            if (Thread.currentThread() === main.thread) return main
            return threadingLocal.get()
        }
        @JvmField var mainPrepared: Boolean = true
        @JvmStatic fun prepareMainLooper() { mainPrepared = true }
        @JvmStatic fun prepare() { threadingLocal.set(main) }
        private val threadingLocal = ThreadLocal<Looper?>()
        @JvmStatic external fun nativeNowMillis(): Long
        @JvmStatic fun now(): Long = nativeNowMillis()
        @JvmStatic fun drainMain(now: Long, max: Int): Int = main.drain(now, max)
        @JvmStatic fun hasMainMessages(): Boolean = main.hasMessages()
        @JvmStatic fun nextMainWhen(): Long = main.peekWhen()
        @JvmStatic fun quitMain() { main.quit() }
    }
}
