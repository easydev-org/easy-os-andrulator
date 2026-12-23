package android.os

import kotlin.jvm.JvmStatic

/** Single-threaded message queue (Phase 1/2 subset, no kotlin stdlib). */
class Looper {
    class Message(val what: Int, val obj: Any?) {
        companion object { @JvmStatic fun obtain(): Message = Message(0, null) }
    }
    private var items: Array<Message?> = arrayOfNulls(16)
    private var head: Int = 0
    private var tail: Int = 0
    private val thread: Thread = Thread.currentThread()

    fun getThread(): Thread = thread

    fun post(m: Message) {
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
        items[tail] = m
        tail++
    }

    fun poll(): Message? {
        if (head == tail) return null
        val m = items[head]
        items[head] = null
        head++
        return m
    }

    fun loop(handler: Handler) {
        while (true) {
            val m = poll() ?: break
            handler.handleMessage(m)
        }
    }

    companion object {
        private val main = Looper()
        @JvmStatic fun getMainLooper(): Looper = main
        @JvmStatic fun getMainLooperOrNull(): Looper? = main
        @JvmStatic fun myLooper(): Looper? = main
        @JvmStatic fun prepareMainLooper() { }
        @JvmStatic fun prepare() { threadingLocal.set(main) }
        private val threadingLocal = ThreadLocal<Looper?>()
    }
}
