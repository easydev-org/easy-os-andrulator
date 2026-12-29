package android.app.role

open class RoleManager {
    private val availableRoles: HashSet<String> = HashSet()
    private val heldRoles: HashMap<String, ArrayList<String>> = HashMap()
    constructor()
    open fun isRoleAvailable(role: String?): Boolean = role != null && availableRoles.contains(role)
    open fun isRoleHeld(role: String?): Boolean = role != null && (heldRoles[role]?.isNotEmpty() == true)
    open fun createRequestRoleIntent(role: String?): android.content.Intent = android.content.Intent("android.intent.action.REQUEST_ROLE").putExtra("android.intent.extra.ROLE_NAME", role)
    open fun getRoleHolders(role: String?): MutableList<String> = if (role == null) ArrayList() else ArrayList(heldRoles[role] ?: ArrayList())
    fun setRoleAvailable(role: String?, available: Boolean) { if (role != null) { if (available) availableRoles.add(role) else availableRoles.remove(role) } }
    fun setRoleHolder(role: String?, pkg: String?, held: Boolean) {
        if (role == null || pkg == null) return
        val list = heldRoles.getOrPut(role) { ArrayList() }
        if (held) { if (!list.contains(pkg)) list.add(pkg) } else list.remove(pkg)
    }
    companion object {
        const val ROLE_BROWSER = "android.app.role.BROWSER"
        const val ROLE_DIALER = "android.app.role.DIALER"
        const val ROLE_SMS = "android.app.role.SMS"
        const val ROLE_HOME = "android.app.role.HOME"
    }
}
