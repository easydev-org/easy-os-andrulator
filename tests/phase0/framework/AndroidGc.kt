package android.os

/** Runtime heap/GC diagnostics exposed by the Rust VM. */
object GcStats {
    external fun nativeStats(): LongArray
    @JvmStatic fun cycles(): Long = nativeStats()[0]
    @JvmStatic fun live(): Int = nativeStats()[1].toInt()
    @JvmStatic fun free(): Int = nativeStats()[2].toInt()
    @JvmStatic fun freedTotal(): Long = nativeStats()[3]
    @JvmStatic fun heapObjects(): Int = nativeStats()[4].toInt()
}
