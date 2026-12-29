package android.os.ext

import andru.stub.Stub

open class SdkExtensions {
    constructor()
    companion object {
        @JvmField var versions: HashMap<Int, Int> = HashMap()
        @JvmStatic fun getExtensionVersion(i: Int): Int = versions[i] ?: 0
        @JvmStatic fun setExtensionVersion(i: Int, v: Int) { versions[i] = v }
    }
}
