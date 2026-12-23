package android.os

/** Interpreter inline-cache statistics exposed by the Rust VM. */
object VmStats {
    external fun nativeStats(): LongArray
    @JvmStatic fun calls(): Long = nativeStats()[0]
    @JvmStatic fun hits(): Long = nativeStats()[1]
    @JvmStatic fun methodCache(): Int = nativeStats()[2].toInt()
    @JvmStatic fun fieldCache(): Int = nativeStats()[3].toInt()
}
