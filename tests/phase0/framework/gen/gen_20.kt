package android.hardware.display

import andru.stub.Stub

open class DisplayManager {
    private val listeners: ArrayList<DisplayListener> = ArrayList()
    constructor()
    open fun getDisplay(i: Int): android.view.Display = Stub.make("Landroid/view/Display;", 2) as android.view.Display
    open fun getDisplays(): Array<Any?> = Stub.make("[Landroid/view/Display;", 2) as Array<Any?>
    open fun registerDisplayListener(listener: DisplayListener?, handler: android.os.Handler?) { if (listener != null && !listeners.contains(listener)) listeners.add(listener) }
    open fun unregisterDisplayListener(listener: DisplayListener?) { listeners.remove(listener) }
    open interface DisplayListener {
        fun onDisplayAdded(displayId: Int)
        fun onDisplayRemoved(displayId: Int)
        fun onDisplayChanged(displayId: Int)
    }
}
