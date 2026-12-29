// ABI client: VM/JDK semantics fixed for real APK coroutine/future code
// (Throwable(Throwable) carries cause, array receivers dispatch Object
// methods, Math float scalar functions: scalb/ulp/getExponent/nextAfter/fma).
fun main() {
    // Throwable(Throwable) carries its cause (ExecutionException(Throwable) path)
    val root = IllegalStateException("root")
    val wrapped = java.util.concurrent.ExecutionException(root)
    println("throwable.cause=" + (wrapped.cause === root) + " msg=" + (wrapped.cause?.message))
    val wrapped2 = Exception("outer", root)
    println("throwable.cause2=" + (wrapped2.cause === root))
    val noCause = Exception("plain")
    println("throwable.nocause=" + (noCause.cause == null))

    // Arrays are Objects: invoke-virtual equals/hashCode/toString through Object
    val a = intArrayOf(1, 2, 3)
    val b = intArrayOf(1, 2, 3)
    val arr: Any = a
    val sarr = arrayOf("x", "y")
    println("array.eqself=" + arr.equals(arr) + " eqother=" + arr.equals(b) + " str=" + sarr.toString().startsWith("[Ljava.lang.String;@"))

    // Math float scalar functions (as Kotlin sees them through Android SDK stubs)
    println("scalb.f=" + Math.scalb(1.5, 2) + " d=" + Math.scalb(1.5, 2) + " neg=" + Math.scalb(1.0, -2))
    println("ulp.f=" + Math.ulp(1.0f) + " f2=" + Math.ulp(2.0f))
    println("exp.f=" + Math.getExponent(8.0f) + " zero=" + Math.getExponent(0.5f))

    // Intrinsics.areEqual on arrays
    println("areEqual.arrays=" + kotlin.jvm.internal.Intrinsics.areEqual(a, b) + " same=" + kotlin.jvm.internal.Intrinsics.areEqual(a, a))

    println("END")
}
