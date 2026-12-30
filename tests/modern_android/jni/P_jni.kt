package app.jni

import android.app.Activity
import android.os.Bundle
import android.util.Log

/** A2 JNI probe: System.loadLibrary loads APK lib/x86_64/libjniprobe.so; static Java_* and
 *  RegisterNatives natives are invoked; JNI callbacks into Java, exceptions and byte arrays run. */
class MainActivity : Activity() {
    private var cbValue = 0
    private var notified = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("jniprobe")
        Log.i("jniprobe", "loaded=" + true)
        val added = nativeAdd(20, 22)
        Log.i("jniprobe", "nativeAdd=" + added)
        val msg = nativeGreet("world")
        Log.i("jniprobe", "nativeGreet=" + msg)
        val reg = registeredAdd(3, 4)
        Log.i("jniprobe", "registeredAdd=" + reg)
        setCbValue(77)
        val r = callbackImpl(this)
        Log.i("jniprobe", "callbackImpl=" + r + " cbValue=" + cbValue)
        notifyImpl(this, "from-c")
        Log.i("jniprobe", "notified=" + notified)
        val ex = try { throwFromNative(); "no-exception" } catch (e: IllegalArgumentException) { "caught:" + e.message }
        Log.i("jniprobe", "throwFromNative=" + ex)
        val doubled = doubleBytes(byteArrayOf(1, 2, 3, 4))
        Log.i("jniprobe", "doubleBytes=" + doubled.toList())
        val ok = (added == 42 && msg == "hello world" && reg == 7 && r == 55 && cbValue == 55 &&
                  notified == "from-c" && ex == "caught:boom" && doubled.toList() == listOf(2, 4, 6, 8))
        if (ok) Log.i("jniprobe", "A2_JNI_PASS") else Log.i("jniprobe", "A2_JNI_FAIL")
    }

    // Static JNI natives (C symbols Java_app_jni_MainActivity_*).
    external fun nativeAdd(a: Int, b: Int): Int
    external fun nativeGreet(s: String): String
    external fun callbackImpl(self: MainActivity): Int
    external fun notifyImpl(self: MainActivity, s: String)
    external fun throwFromNative(): String
    external fun doubleBytes(data: ByteArray): ByteArray

    // Instance native registered via RegisterNatives in JNI_OnLoad.
    external fun registeredAdd(a: Int, b: Int): Int

    // Callbacks from C (called via JNIEnv CallIntMethod / CallVoidMethod).
    fun setCbValue(v: Int) { cbValue = v }
    fun getCbValue(): Int = cbValue
    fun onNotify(s: String) { notified = s }
}
