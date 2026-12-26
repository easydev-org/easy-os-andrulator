package androidx.window.extensions

/**
 * Vendor window-extension API declaration (androidx.window.extensions).
 * Devices without an OEM extension do not ship an implementation; the
 * androidx.window library probes this class via reflection and falls back to
 * the sidecar or stub adapter when the probe fails. Our sandbox has no vendor
 * extension, so the provider throws UnsupportedOperationException exactly as
 * the API contract specifies for unsupported devices.
 */
interface WindowExtensions {
    fun getVendorApiLevel(): Int
    fun getWindowLayoutComponent(): Any?
}

object WindowExtensionsProvider {
    @JvmStatic fun getWindowExtensions(): WindowExtensions {
        throw UnsupportedOperationException("WindowExtensions not supported on this device")
    }
}
