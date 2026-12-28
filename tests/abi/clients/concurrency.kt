// ABI client: atomics, CountDownLatch/Semaphore/CyclicBarrier, ExecutorService shutdown/terminate, FutureTask, ThreadLocal, ConcurrentHashMap/CopyOnWriteArrayList/BlockingQueue.
import java.util.concurrent.*
import java.util.concurrent.atomic.*

fun main() {
    // Atomic family
    val ai = AtomicInteger(5)
    println("ai=" + ai.get() + "," + ai.incrementAndGet() + "," + ai.getAndAdd(2) + "," + ai.get() + "," + ai.compareAndSet(8, 10) + "," + ai.get())
    val al = AtomicLong(7L)
    println("al=" + al.get() + "," + al.addAndGet(3L) + "," + al.getAndIncrement() + "," + al.get())
    val ab = AtomicBoolean(false)
    println("ab=" + ab.get() + "," + ab.compareAndSet(false, true) + "," + ab.get() + "," + ab.getAndSet(false) + "," + ab.get())
    val ar = AtomicReference<String>("a")
    println("ar=" + ar.get() + "," + ar.compareAndSet("a", "b") + "," + ar.getAndSet("c") + "," + ar.get())

    // Latch
    val latch = CountDownLatch(2)
    latch.countDown(); println("latch.start=" + latch.getCount())
    latch.countDown()
    println("latch.end=" + latch.getCount() + " await=" + latch.await(1, TimeUnit.SECONDS))

    // Semaphore
    val sem = Semaphore(1)
    println("sem.try=" + sem.tryAcquire() + "," + sem.availablePermits() + "," + sem.tryAcquire())
    sem.release()
    println("sem.rel=" + sem.availablePermits() + "," + sem.tryAcquire() + "," + sem.availablePermits())

    // FutureTask / ExecutorService
    val ft = FutureTask<String>(Callable { "v" })
    ft.run()
    println("ft=" + ft.isDone() + "," + ft.get())
    val ex = Executors.newSingleThreadExecutor()
    val f = ex.submit(Callable { 21 * 2 })
    println("exec=" + f.get())
    ex.shutdown()
    println("exec.term=" + ex.isTerminated())

    // ThreadLocal
    val tl = ThreadLocal<Int>()
    tl.set(3)
    println("tl=" + tl.get())
    tl.remove()
    println("tl.remove=" + tl.get())

    // ConcurrentHashMap / CopyOnWriteArrayList
    val chm = ConcurrentHashMap<String, Int>()
    chm.put("a", 1); chm.putIfAbsent("b", 2); chm.putIfAbsent("a", 9)
    println("chm=" + chm.size + "," + chm.get("a") + "," + chm.getOrDefault("z", 7) + "," + (chm.remove("b", 2)) + "," + chm.size)
    val cow = CopyOnWriteArrayList<String>()
    cow.add("x"); cow.add("y")
    println("cow=" + cow.size + "," + cow.get(0) + "," + cow.contains("y"))

    // BlockingQueue
    val q = LinkedBlockingQueue<Int>()
    q.offer(1); q.offer(2)
    println("q=" + q.size + "," + q.peek() + "," + q.poll() + "," + q.size)

    // Thread + join + synchronized counter
    val counter = intArrayOf(0)
    val t = Thread(Runnable { synchronized(counter) { counter[0] += 5 } })
    t.start(); t.join()
    println("thread.counter=" + counter[0])
    val v2 = Thread(Runnable { counter[0] += 3 })
    v2.start(); v2.join()
    println("thread.counter2=" + counter[0])

    // ExecutorService fixed pool + invokeAll + shutdownNow
    val pool = Executors.newFixedThreadPool(2)
    val fs = ArrayList<Future<String>>()
    for (i in 0..2) { fs.add(pool.submit(Callable { "t" + i })) }
    val vals = ArrayList<String>()
    for (f in fs) vals.add(f.get())
    vals.sort()
    println("pool=" + vals.joinToString(","))
    pool.shutdown()
    println("pool.shutdown=" + pool.isShutdown + "," + pool.isTerminated)

    // Handler creation + post (API surface)
    val looper = android.os.Looper.getMainLooper()
    val h = android.os.Handler(looper)
    val posted = booleanArrayOf(false)
    h.post(Runnable { posted[0] = true })
    println("handler.post=" + posted[0])

    println("END")
}
