package android.hardware.display

import andru.stub.Stub

open class DisplayManager {
    constructor()
    open fun getDisplay(i: Int): android.view.Display = Stub.make("Landroid/view/Display;", 2) as android.view.Display
    open fun getDisplays(): Array<Any?> = Stub.make("[Landroid/view/Display;", 2) as Array<Any?>
}
