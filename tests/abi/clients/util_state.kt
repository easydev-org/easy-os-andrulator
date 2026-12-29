// ABI client: android.util real state through the public SDK surface
// (SparseLongArray, LruCache counters/create hook, Property reflective
// get/set/isReadOnly, TimingLogger splits/dump).
fun main() {
    // SparseLongArray
    val sla = android.util.SparseLongArray()
    sla.put(5, 50L); sla.put(1, 10L); sla.put(3, 30L)
    println("sla.size=" + sla.size() + " keys=" + sla.keyAt(0) + "," + sla.keyAt(1) + "," + sla.keyAt(2) + " vals=" + sla.valueAt(0) + "," + sla.valueAt(2))
    println("sla.indexOf=" + sla.indexOfKey(3) + "," + sla.indexOfKey(99) + " get=" + sla.get(5) + "," + sla.get(99, -1L))
    sla.delete(5)
    println("sla.afterDelete=" + sla.size() + " " + sla.get(5, -1L))
    sla.removeAt(0)
    println("sla.afterRemoveAt=" + sla.size() + " " + sla.keyAt(0))
    sla.clear()
    println("sla.cleared=" + sla.size())

    // LruCache
    val cache = object : android.util.LruCache<String, String>(2) {
        override fun create(key: String): String? = if (key.startsWith("new")) "created-" + key else null
        override fun sizeOf(key: String, value: String): Int = 1
    }
    cache.put("a", "1")
    cache.put("b", "2")
    println("lru.hit=" + cache.get("a") + " misses=" + cache.missCount() + " hits=" + cache.hitCount() + " puts=" + cache.putCount() + " create=" + cache.createCount() + " evict=" + cache.evictionCount())
    println("lru.created=" + cache.get("new1") + " createCount=" + cache.createCount())
    cache.put("c", "3")
    println("lru.afterEvict=" + cache.size() + " evict=" + cache.evictionCount() + " hasA=" + (cache.get("a") != null) + " hasB=" + (cache.get("b") != null))

    // Property reflective get/set + isReadOnly
    class Bean {
        @JvmField var name: String = "init"
        fun getSize(): Int = 7
    }
    val bean = Bean()
    val nameProp = android.util.Property.of(Bean::class.java, String::class.java, "name")
    println("prop.name=" + nameProp.getName() + " get=" + nameProp.get(bean))
    nameProp.set(bean, "changed")
    println("prop.set=" + bean.name + " ro=" + nameProp.isReadOnly())
    val sizeProp = android.util.Property.of(Bean::class.java, Int::class.javaObjectType, "size")
    println("prop.size=" + sizeProp.get(bean) + " name=" + sizeProp.getName())

    // TimingLogger
    val tl = android.util.TimingLogger("tag", "label")
    tl.addSplit("first")
    tl.addSplit("second")
    tl.dumpToLog()
    tl.reset("tag2", "label2")
    println("timing=ok")

    println("END")
}
