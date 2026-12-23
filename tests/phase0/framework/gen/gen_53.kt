package android.util

import andru.stub.Stub

open class Pair {
    constructor()
    @JvmField var first: Any? = null
    @JvmField var second: Any? = null
    companion object {
        @JvmStatic fun create(ljavalangobject: Any?, ljavalangobject2: Any?): android.util.Pair = Stub.make("Landroid/util/Pair;", 3) as android.util.Pair
    }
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
