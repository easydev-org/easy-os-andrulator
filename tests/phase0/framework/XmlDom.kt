package org.w3c.dom

interface Node {
    fun getNodeName(): String
    fun getChildNodes(): NodeList
    fun getNamespaceURI(): String?
    fun getLocalName(): String?
    fun lookupPrefix(namespaceURI: String?): String?
}

interface NodeList {
    fun getLength(): Int
    fun item(index: Int): Node?
}

interface Element : Node {
    fun getAttribute(name: String): String
    fun getAttributeNS(namespaceURI: String?, localName: String?): String
}

interface Document : Node {
    fun getDocumentElement(): Element?
}
