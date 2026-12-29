package android.permission

open class PermissionControllerManager {
    private val revoked: ArrayList<Pair<String?, String?>> = ArrayList()
    private val appPermissionQueries: ArrayList<Pair<String?, String?>> = ArrayList()
    private val backupQueries: ArrayList<String?> = ArrayList()
    private var revokedResult: Int = 0
    private var appPermissionResult: Any? = null
    private var backupResult: Any? = null
    constructor()
    fun revokeRuntimePermission(packageName: String?, permissionName: String?, executor: java.util.concurrent.Executor?, callback: Any?) {
        revoked.add(Pair(packageName, permissionName))
        invokeCallback(callback, revokedResult)
    }
    fun getAppPermission(packageName: String?, permissionName: String?, executor: java.util.concurrent.Executor?, callback: Any?) {
        appPermissionQueries.add(Pair(packageName, permissionName))
        invokeCallback(callback, appPermissionResult)
    }
    fun getRuntimePermissionBackup(packageName: String?, executor: java.util.concurrent.Executor?, callback: Any?) {
        backupQueries.add(packageName)
        invokeCallback(callback, backupResult)
    }
    private fun invokeCallback(callback: Any?, result: Any?) {
        if (callback == null) return
        try { callback.javaClass.getMethod("accept", Any::class.java).invoke(callback, result) } catch (e: Throwable) { }
    }
    fun setRevokeResultForTest(perm: Int) { revokedResult = perm }
    fun setAppPermissionResultForTest(r: Any?) { appPermissionResult = r }
    fun setBackupResultForTest(r: Any?) { backupResult = r }
    fun getRevokedCount(): Int = revoked.size
    fun getLastRevoked(): Pair<String?, String?>? = revoked.lastOrNull()
    fun getAppPermissionQueryCount(): Int = appPermissionQueries.size
    fun getLastAppPermissionQuery(): Pair<String?, String?>? = appPermissionQueries.lastOrNull()
    fun getBackupQueryCount(): Int = backupQueries.size
}
