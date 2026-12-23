package app.hello

import android.app.Activity
import android.os.Bundle
import android.os.VmStats
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 13: faster interpreter — inline caches for virtual/interface dispatch
 * and field references, cached method keys and Arc-shared code items.
 * Runs a polymorphic call/field workload and verifies:
 *  - results are identical to the uncached semantics (correctness)
 *  - the inline caches actually hit (hits > 0, hit ratio high)
 *  - cache tables stay bounded (no per-call growth)
 */
class MainActivity : Activity() {
    interface Shape { fun area(): Int; fun name(): String }
    class Square(val s: Int) : Shape { override fun area(): Int = s * s; override fun name(): String = "sq" }
    class Rect(val w: Int, val h: Int) : Shape { override fun area(): Int = w * h; override fun name(): String = "rect" }
    class Counter { var n: Int = 0; var label: String = ""; fun bump(): Int { n += 1; return n } }

    private fun work(shapes: Array<Shape>, counter: Counter, rounds: Int): Int {
        var acc = 0
        for (r in 0 until rounds) {
            for (s in shapes) {
                acc += s.area()
                counter.label = s.name()
                counter.bump()
            }
        }
        return acc
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val shapes: Array<Shape> = arrayOf(Square(3), Rect(2, 5), Square(4), Rect(3, 7))
        val counter = Counter()
        // warm up caches
        val warm = work(shapes, counter, 10)
        val before = VmStats.nativeStats()
        val rounds = 2000
        val acc = work(shapes, counter, rounds)
        val after = VmStats.nativeStats()
        // Expected: per round areas = 9 + 10 + 16 + 21 = 56; bumps = 4*rounds
        val expected = 56 * rounds
        val calls = after[0] - before[0]
        val hits = after[1] - before[1]
        val ratio = if (calls > 0) hits * 100 / calls else 0
        val ok = acc == expected && counter.n == 4 * (rounds + 10) &&
            calls > 10000 && ratio > 90 && after[2] < 5000 && after[3] < 5000
        Log.i("p13", "acc=" + acc + " expected=" + expected + " bumps=" + counter.n +
            " calls=" + calls + " hits=" + hits + " hitRatio=" + ratio + "%" +
            " methodCache=" + after[2] + " fieldCache=" + after[3])
        if (ok) Log.i("p13", "PHASE13_INTERP_PASS") else Log.i("p13", "PHASE13_INTERP_FAIL")

        val root = ViewGroup(96, 52)
        val v = View(96, 52)
        v.setBackgroundColor(0xFF224466.toInt())
        root.addView(v)
        setContentView(root)
    }
}
