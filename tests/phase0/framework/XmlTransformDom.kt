package javax.xml.transform.dom

import org.w3c.dom.Node

open class DOMSource : javax.xml.transform.Source {
    private var node: Node? = null
    private var systemId: String? = null
    constructor() : super()
    constructor(node: Node?) : super() { this.node = node }
    constructor(node: Node?, systemId: String?) : super() { this.node = node; this.systemId = systemId }
    open fun getNode(): Node? = node
    open fun setNode(node: Node?) { this.node = node }
    open fun getSystemId(): String? = systemId
    open fun setSystemId(systemId: String?) { this.systemId = systemId }
}
