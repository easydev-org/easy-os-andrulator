package android.app.role

open class RoleManager {
    constructor()
    open fun isRoleAvailable(role: String?): Boolean = false
    open fun isRoleHeld(role: String?): Boolean = false
    open fun createRequestRoleIntent(role: String?): android.content.Intent = android.content.Intent()
    open fun getRoleHolders(role: String?): MutableList<String> = ArrayList()
    companion object {
        const val ROLE_BROWSER = "android.app.role.BROWSER"
        const val ROLE_DIALER = "android.app.role.DIALER"
        const val ROLE_SMS = "android.app.role.SMS"
        const val ROLE_HOME = "android.app.role.HOME"
    }
}
