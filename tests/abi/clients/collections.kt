fun main() {
    // ArrayList / HashMap / HashSet
    val l = ArrayList<String>()
    l.add("b"); l.add("a"); l.add("c"); l.remove("b")
    println("list=" + l + " size=" + l.size + " contains=" + l.contains("a") + " get=" + l[0])
    val m = LinkedHashMap<String, Int>()
    m["x"] = 1; m["y"] = 2; m["x"] = 3
    println("map=" + m + " size=" + m.size + " get=" + m["x"] + " keys=" + m.keys)
    val s = HashSet<Int>(); s.add(1); s.add(2); s.add(1)
    println("set=" + s.size + " contains=" + s.contains(2))
    println("coll.max=" + listOf(3, 1, 2).maxOrNull() + " sorted=" + listOf(3, 1, 2).sorted())

    // Arrays
    val a = intArrayOf(3, 1, 2)
    java.util.Arrays.sort(a)
    println("arrays.sort=" + a.joinToString(","))
    println("arrays.equals=" + java.util.Arrays.equals(intArrayOf(1,2), intArrayOf(1,2)) + " " + java.util.Arrays.equals(intArrayOf(1), intArrayOf(2)))
    println("arrays.copy=" + java.util.Arrays.copyOf(a, 5).joinToString(","))
    println("arrays.fill=" + IntArray(3).also { java.util.Arrays.fill(it, 7) }.joinToString(","))
    println("arrays.binary=" + java.util.Arrays.binarySearch(intArrayOf(1,3,5), 3))
    println("arrays.sortObj=" + arrayOf("b","a").also { java.util.Arrays.sort(it) }.joinToString(","))
    println("arrays.range=" + java.util.Arrays.copyOfRange(intArrayOf(1,2,3,4), 1, 3).joinToString(","))
    println("arrays.toString=" + java.util.Arrays.toString(intArrayOf(1,2)))
    println("arrays.deep=" + java.util.Arrays.deepToString(arrayOf(arrayOf("a"), arrayOf("b"))))

    // Collections
    val cl = java.util.Collections.unmodifiableList(listOf("a", "b"))
    println("collections.unmod=" + cl)
    val sl = ArrayList(listOf(2, 1, 3)); java.util.Collections.sort(sl)
    println("collections.sort=" + sl)
    println("collections.empty=" + java.util.Collections.emptyList<Int>().size + " " + java.util.Collections.emptyMap<Int,Int>().size)
    println("collections.singleton=" + java.util.Collections.singletonList(9))
    println("collections.reverse=" + sl.also { java.util.Collections.reverse(it) })
    println("collections.max=" + java.util.Collections.max(sl))
    println("collections.frequency=" + java.util.Collections.frequency(listOf(1,2,1), 1))

    // Objects / Comparable
    println("objects.equals=" + java.util.Objects.equals(null, null) + " " + java.util.Objects.equals("a", "a"))
    println("objects.hash=" + java.util.Objects.hash("a", 1))
    println("objects.toString=" + java.util.Objects.toString(null, "def"))
    val p = Pair(1, "x"); println("pair=" + p.first + "," + p.second)
    val tr = Triple(1, 2, 3); println("triple=" + tr.first + "," + tr.second + "," + tr.third)

    // Parcel stub behaviour
    val parcel = android.os.Parcel.obtain()
    parcel.writeInt(42)
    parcel.writeString("hi")
    parcel.setDataPosition(0)
    println("parcel.int=" + parcel.readInt() + " str=" + parcel.readString())
    parcel.recycle()
    println("END")
}
