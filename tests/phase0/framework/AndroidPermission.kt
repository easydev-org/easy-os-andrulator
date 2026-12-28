package android.permission

open class PermissionControllerManager {
    constructor()
    fun revokeRuntimePermission(packageName: String?, permissionName: String?, executor: java.util.concurrent.Executor?, callback: Any?) { }
    fun getAppPermission(packageName: String?, permissionName: String?, executor: java.util.concurrent.Executor?, callback: Any?) { }
    fun getRuntimePermissionBackup(packageName: String?, executor: java.util.concurrent.Executor?, callback: Any?) { }
}
