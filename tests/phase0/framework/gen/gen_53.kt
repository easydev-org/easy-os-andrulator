package android.util

import andru.stub.Stub

open class Pair {
    constructor()
    constructor(first: Any?, second: Any?) { this.first = first; this.second = second }
    @JvmField var first: Any? = null
    @JvmField var second: Any? = null
    companion object {
        @JvmStatic fun create(ljavalangobject: Any?, ljavalangobject2: Any?): android.util.Pair {
            val p = android.util.Pair()
            p.first = ljavalangobject
            p.second = ljavalangobject2
            return p
        }
    }
    override fun equals(other: Any?): Boolean = other is android.util.Pair && first == other.first && second == other.second
    override fun hashCode(): Int = (if (first == null) 0 else first.hashCode()) * 31 + (if (second == null) 0 else second.hashCode())
}

open class SparseLongArray {
    constructor()
    open fun clear(): Unit { }
    open fun delete(i: Int): Unit { }
    open fun indexOfKey(i: Int): Int = 0
    open fun keyAt(i: Int): Int = 0
    open fun put(i: Int, j: Long): Unit { }
    open fun removeAt(i: Int): Unit { }
    open fun size(): Int = 0
    open fun valueAt(i: Int): Long = 0L
}

open class StateSet {
    constructor()
    companion object {
        @JvmStatic fun trimStateSet(i: IntArray, i2: Int): IntArray = Stub.make("[I", 3) as IntArray
    }
}
