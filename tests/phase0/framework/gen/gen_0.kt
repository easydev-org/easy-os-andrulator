package android.accessibilityservice

import andru.stub.Stub

open class AccessibilityServiceInfo {
    constructor()
    open fun getCapabilities(): Int = 0
    open fun loadDescription(landroidcontentpmpackagemanager: android.content.pm.PackageManager): String = ""
}
