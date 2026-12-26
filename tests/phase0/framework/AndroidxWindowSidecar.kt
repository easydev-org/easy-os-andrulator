package androidx.window.sidecar

/**
 * Vendor sidecar API declaration (androidx.window.sidecar). No sidecar service
 * exists in the sandbox; androidx.window's SidecarCompat catches
 * NoClassDefFoundError / UnsupportedOperationException and treats the device as
 * having no sidecar implementation.
 */
open class SidecarProvider {
    companion object {
        @JvmStatic fun getApiVersion(): String {
            throw UnsupportedOperationException("Sidecar not supported on this device")
        }
    }
}
