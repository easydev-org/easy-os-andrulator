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
    private val map = java.util.TreeMap<Int, Long>()
    constructor()
    constructor(initialCapacity: Int)
    open fun clear() { map.clear() }
    open fun delete(key: Int) { map.remove(key) }
    open fun indexOfKey(key: Int): Int = map.keys.toList().indexOf(key)
    open fun indexOfValue(value: Long): Int = map.values.toList().indexOf(value)
    open fun keyAt(i: Int): Int = map.keys.toList().getOrNull(i) ?: 0
    open fun put(key: Int, value: Long) { map[key] = value }
    open fun append(key: Int, value: Long) { map[key] = value }
    open fun get(key: Int): Long = map[key] ?: 0L
    open fun get(key: Int, defaultValue: Long): Long = map[key] ?: defaultValue
    open fun removeAt(i: Int) { val k = map.keys.toList().getOrNull(i) ?: return; map.remove(k) }
    open fun size(): Int = map.size
    open fun valueAt(i: Int): Long = map.values.toList().getOrNull(i) ?: 0L
    override fun toString(): String = map.toString()
    fun clone(): SparseLongArray { val c = SparseLongArray(); c.map.putAll(map); return c }
}

open class StateSet {
    constructor()
    companion object {
        @JvmStatic fun trimStateSet(i: IntArray, i2: Int): IntArray = Stub.make("[I", 3) as IntArray
    }
}
