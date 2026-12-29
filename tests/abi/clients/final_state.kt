// ABI client: final android cleanup batch through the public SDK surface
// (AccessibilityServiceInfo, BackEvent progress/touch/edge, ColorSpace.getModel
// + Color.getModel, PreferenceManager.setDefaultValues,
// RemoteCallbackList.getRegisteredCallbackItem, Settings store).
fun main() {
    val ctx = android.app.Application()
    val cr = ctx.getContentResolver()

    // AccessibilityServiceInfo
    val asi = android.accessibilityservice.AccessibilityServiceInfo()
    println("asi=" + asi.getCapabilities() + " desc=" + asi.loadDescription(ctx.getPackageManager()))

    // BackEvent
    val be = android.window.BackEvent(0.5f, 10f, 20f, android.window.BackEvent.EDGE_LEFT)
    println("back=" + be.getProgress() + "," + be.getTouchX() + "," + be.getTouchY() + "," + be.getSwipeEdge())

    // ColorSpace / Color model
    val cs = android.graphics.ColorSpace.get(android.graphics.ColorSpace.Named.SRGB)
    val csLab = android.graphics.ColorSpace.get(android.graphics.ColorSpace.Named.CIE_LAB)
    val csXyz = android.graphics.ColorSpace.get(android.graphics.ColorSpace.Named.CIE_XYZ)
    println("cs.models=" + cs.getModel() + "," + csLab.getModel() + "," + csXyz.getModel())
    val c = android.graphics.Color.valueOf(0.1f, 0.2f, 0.3f, 1f)
    println("color.model=" + c.getModel() + " comps=" + c.getModel().getComponentCount())

    // PreferenceManager.setDefaultValues
    android.preference.PreferenceManager.setDefaultValues(ctx, 1234, false)
    println("pref=ok")

    // PermissionControllerManager via Context service (if mapped)
    val pcm = ctx.getSystemService("permission_controller")
    println("pcm=" + (pcm != null))

    // RemoteCallbackList registered item access
    val rcl = android.os.RemoteCallbackList<android.os.IInterface>()
    val cbObj = object : android.os.IInterface {
        override fun asBinder(): android.os.IBinder = android.os.Binder()
    }
    rcl.register(cbObj, "cookie")
    println("rcl.count=" + rcl.getRegisteredCallbackCount() + " item=" + (rcl.getRegisteredCallbackItem(0) === cbObj) + " cookie=" + rcl.getRegisteredCallbackCookie(0))

    // Settings global store
    android.provider.Settings.Global.putString(cr, "final", "ok")
    println("settings=" + android.provider.Settings.Global.getString(cr, "final"))

    println("END")
}
