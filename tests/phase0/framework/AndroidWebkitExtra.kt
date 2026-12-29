package android.webkit

open class ServiceWorkerController {
    private var clientValue: Any? = null
    constructor()
    open fun setServiceWorkerClient(client: Any?) { clientValue = client }
    open fun getServiceWorkerWebSettings(): ServiceWorkerWebSettings = ServiceWorkerWebSettings()
    companion object {
        private val instanceValue: ServiceWorkerController = ServiceWorkerController()
        @JvmStatic fun getInstance(): ServiceWorkerController = instanceValue
    }
}

open class ServiceWorkerWebSettings {
    private var cacheModeValue: Int = -1
    private var allowContentAccessValue: Boolean = true
    private var allowFileAccessValue: Boolean = true
    private var blockNetworkLoadsValue: Boolean = false
    constructor()
    open fun setCacheMode(mode: Int) { cacheModeValue = mode }
    open fun getCacheMode(): Int = cacheModeValue
    open fun setAllowContentAccess(allow: Boolean) { allowContentAccessValue = allow }
    open fun getAllowContentAccess(): Boolean = allowContentAccessValue
    open fun setAllowFileAccess(allow: Boolean) { allowFileAccessValue = allow }
    open fun getAllowFileAccess(): Boolean = allowFileAccessValue
    open fun setBlockNetworkLoads(flag: Boolean) { blockNetworkLoadsValue = flag }
    open fun getBlockNetworkLoads(): Boolean = blockNetworkLoadsValue
}
