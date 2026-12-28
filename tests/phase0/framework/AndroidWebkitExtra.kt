package android.webkit

open class ServiceWorkerController {
    constructor()
    open fun setServiceWorkerClient(client: Any?) { }
    open fun getServiceWorkerWebSettings(): ServiceWorkerWebSettings = ServiceWorkerWebSettings()
    companion object {
        private val instanceValue: ServiceWorkerController = ServiceWorkerController()
        @JvmStatic fun getInstance(): ServiceWorkerController = instanceValue
    }
}

open class ServiceWorkerWebSettings {
    constructor()
    open fun setCacheMode(mode: Int) { }
    open fun setAllowContentAccess(allow: Boolean) { }
    open fun setAllowFileAccess(allow: Boolean) { }
    open fun setBlockNetworkLoads(flag: Boolean) { }
}
