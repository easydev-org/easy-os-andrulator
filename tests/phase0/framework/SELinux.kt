package android.os

/**
 * Real android.os.SELinux: small set of static queries. Termux probes
 * getContext()/getFileContext(String) reflectively via hidden-API bypass;
 * the methods must exist on the class for getDeclaredMethod to resolve.
 */
object SELinux {
    @JvmField var context: String = "u:r:untrusted_app:s0"
    @JvmField var fileContexts: HashMap<String, String> = HashMap()
    @JvmField var fsCreateContext: String = ""
    @JvmField var enforced: Boolean = true
    @JvmField var enabled: Boolean = true
    @JvmStatic fun getContext(): String = context
    @JvmStatic fun getFileContext(path: String?): String? = fileContexts[path ?: ""] ?: "u:object_r:app_data_file:s0"
    @JvmStatic fun isSELinuxEnforced(): Boolean = enforced
    @JvmStatic fun isSELinuxEnabled(): Boolean = enabled
    @JvmStatic fun setFSCreateContext(context: String?): Boolean { fsCreateContext = context ?: ""; return true }
    @JvmStatic fun setFileContext(path: String?, context: String?): Boolean { fileContexts[path ?: ""] = context ?: ""; return true }
}
