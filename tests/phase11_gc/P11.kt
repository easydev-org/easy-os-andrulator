package app.hello

import android.app.Activity
import android.os.Bundle
import android.os.GcStats
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 11: VM garbage collection.
 * Allocates a large number of short-lived objects and arrays (garbage), keeps a
 * smaller set of long-lived objects, forces System.gc(), and verifies:
 *  - the heap is reclaimed (live objects drop, freed slots are reused)
 *  - retained objects keep their values (GC roots are correct)
 *  - references stored in arrays/fields are traced (no premature collection)
 *  - allocation continues to work after collection (slot reuse)
 */
class MainActivity : Activity() {
    class Node(val id: Int, val label: String) {
        var next: Node? = null
    }

    private fun makeGarbage(n: Int): Int {
        var acc = 0
        for (i in 0 until n) {
            val s = "garbage-" + i
            val arr = IntArray(4)
            arr[0] = i
            val n2 = Node(i, s)
            acc += n2.id + arr[0] + s.length
        }
        return acc
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val baseCycles = GcStats.cycles()
        val g1 = makeGarbage(2000)
        val afterGarbage = GcStats.heapObjects()
        Log.i("p11", "pre-gc cycles=" + GcStats.cycles() + " live=" + GcStats.live() + " free=" + GcStats.free() + " heap=" + afterGarbage)

        // Build a retained linked list and an array of retained nodes.
        var head: Node? = null
        for (i in 0 until 50) {
            val nd = Node(i, "keep-" + i)
            nd.next = head
            head = nd
        }
        val keep = Array(20) { i -> Node(1000 + i, "arr-" + i) }
        System.gc()
        val c1 = GcStats.cycles()
        val live1 = GcStats.live()
        val free1 = GcStats.free()

        // Verify retained objects are intact after GC.
        var count = 0
        var sum = 0
        var cur = head
        while (cur != null) { count++; sum += cur.id; cur = cur.next }
        var arrSum = 0
        for (n in keep) arrSum += n.id + n.label.length

        // Second wave: allocate more garbage; slots freed by GC are reused.
        val g2 = makeGarbage(3000)
        System.gc()
        val c2 = GcStats.cycles()
        val live2 = GcStats.live()
        val freedTotal = GcStats.freedTotal()

        val retainedOk = count == 50 && sum == 1225 && arrSum == 20300
        val gcRan = c1 > baseCycles && c2 > c1
        val reclaimed = freedTotal > 0 && live1 < afterGarbage && live2 < afterGarbage
        val listAlive = head != null && head!!.label == "keep-49" && keep[7].id == 1007 && keep[19].next == null
        val ok = retainedOk && gcRan && reclaimed && listAlive && g1 > 0 && g2 > 0
        Log.i("p11", "cycles=" + baseCycles + "->" + c1 + "->" + c2 + " afterGarbage=" + afterGarbage +
            " live1=" + live1 + " free1=" + free1 + " live2=" + live2 + " freedTotal=" + freedTotal +
            " count=" + count + " sum=" + sum + " arrSum=" + arrSum)
        Log.i("p11", "retainedOk=" + retainedOk + " gcRan=" + gcRan + " reclaimed=" + reclaimed + " listAlive=" + listAlive)
        if (ok) Log.i("p11", "PHASE11_GC_PASS") else Log.i("p11", "PHASE11_GC_FAIL")

        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF114488.toInt())
        root.addView(v)
        setContentView(root)
    }
}
