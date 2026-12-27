package android.os

/**
 * Real android.os.SELinux: small set of static queries. Termux probes
 * getContext()/getFileContext(String) reflectively via hidden-API bypass;
 * the methods must exist on the class for getDeclaredMethod to resolve.
 */
object SELinux {
    @JvmStatic fun getContext(): String = "u:r:untrusted_app:s0"
    @JvmStatic fun getFileContext(path: String?): String? = "u:object_r:app_data_file:s0"
    @JvmStatic fun isSELinuxEnforced(): Boolean = true
    @JvmStatic fun isSELinuxEnabled(): Boolean = true
    @JvmStatic fun setFSCreateContext(context: String?): Boolean = true
    @JvmStatic fun setFileContext(path: String?, context: String?): Boolean = true
}
