package org.w3c.dom

interface Node {
    fun getNodeName(): String
    fun getChildNodes(): NodeList
    fun getNamespaceURI(): String?
    fun getLocalName(): String?
    fun lookupPrefix(namespaceURI: String?): String?
    fun getNodeType(): Short = 0
    fun getNodeValue(): String? = null
    fun setNodeValue(value: String?) { }
    fun getParentNode(): Node? = null
    fun getFirstChild(): Node? = getChildNodes().item(0)
    fun getLastChild(): Node? { val nl = getChildNodes(); return if (nl.getLength() > 0) nl.item(nl.getLength() - 1) else null }
    fun getPreviousSibling(): Node? = null
    fun getNextSibling(): Node? = null
    fun getAttributes(): NamedNodeMap? = null
    fun hasAttributes(): Boolean = getAttributes() != null
    fun hasChildNodes(): Boolean = getChildNodes().getLength() > 0
    fun getTextContent(): String? = null
    fun setTextContent(text: String?) { }
    fun getOwnerDocument(): Document? = null
    fun getPrefix(): String? = null
    fun setPrefix(prefix: String?) { }
    fun getBaseURI(): String? = null
    fun appendChild(newChild: Node): Node = newChild
    fun insertBefore(newChild: Node, refChild: Node?): Node = newChild
    fun removeChild(oldChild: Node): Node = oldChild
    fun replaceChild(newChild: Node, oldChild: Node): Node = oldChild
    fun cloneNode(deep: Boolean): Node = this
    fun isSameNode(other: Node?): Boolean = this === other
    fun isEqualNode(other: Node?): Boolean = this === other
    fun normalize() { }
    fun lookupNamespaceURI(prefix: String?): String? = null
    fun isDefaultNamespace(namespaceURI: String?): Boolean = false
    fun compareDocumentPosition(other: Node?): Short = 0
    fun isSupported(feature: String?, version: String?): Boolean = false
    fun getFeature(feature: String?, version: String?): Any? = null
    fun setUserData(key: String?, data: Any?, handler: UserDataHandler?): Any? = null
    fun getUserData(key: String?): Any? = null
}

interface NodeList {
    fun getLength(): Int
    fun item(index: Int): Node?
}

interface NamedNodeMap {
    fun getLength(): Int
    fun item(index: Int): Node?
    fun getNamedItem(name: String?): Node? = null
    fun getNamedItemNS(namespaceURI: String?, localName: String?): Node? = null
}

interface Attr : Node {
    fun getName(): String = getNodeName()
    fun getValue(): String? = getNodeValue()
    fun setValue(value: String?) { }
    fun getSpecified(): Boolean = true
    fun getOwnerElement(): Element? = getParentNode() as? Element
    fun isId(): Boolean = false
}

interface CharacterData : Node {
    fun getData(): String = ""
    fun setData(data: String?) { }
    fun getLength(): Int = getData().length
    fun substringData(offset: Int, count: Int): String {
        val d = getData(); val s = offset.coerceAtLeast(0); val e = (s + count.coerceAtLeast(0)).coerceAtMost(d.length)
        return if (s >= d.length) "" else d.substring(s, e)
    }
    fun appendData(arg: String?) { }
    fun insertData(offset: Int, arg: String?) { }
    fun deleteData(offset: Int, count: Int) { }
    fun replaceData(offset: Int, count: Int, arg: String?) { }
}

interface Text : CharacterData {
    fun splitText(offset: Int): Text = this
    fun isElementContentWhitespace(): Boolean = false
    fun getWholeText(): String = getData()
}

interface Comment : CharacterData

interface CDATASection : Text

interface DocumentFragment : Node

interface DocumentType : Node {
    fun getName(): String = getNodeName()
    fun getPublicId(): String? = null
    fun getSystemId(): String? = null
    fun getInternalSubset(): String? = null
}

interface DOMImplementation {
    fun hasFeature(feature: String?, version: String?): Boolean = true
    fun createDocument(namespaceURI: String?, qualifiedName: String?, doctype: DocumentType?): Document? = null
    fun createDocumentType(qualifiedName: String?, publicId: String?, systemId: String?): DocumentType? = null
}

interface TypeInfo {
    fun getTypeName(): String? = null
    fun getTypeNamespace(): String? = null
    fun isDerivedFrom(typeNamespaceArg: String?, typeNameArg: String?, derivationMethod: Int): Boolean = false
}

interface UserDataHandler {
    fun handle(operation: Short, key: String?, data: Any?, src: Node?, dst: Node?) { }
    companion object {
        const val NODE_CLONED: Short = 1
        const val NODE_IMPORTED: Short = 2
        const val NODE_DELETED: Short = 3
        const val NODE_RENAMED: Short = 4
        const val NODE_ADOPTED: Short = 5
    }
}

interface Element : Node {
    fun getAttribute(name: String): String
    fun getAttributeNS(namespaceURI: String?, localName: String?): String
    fun getTagName(): String = getNodeName()
    fun getElementsByTagName(name: String): NodeList = EmptyNodeList
    fun getElementsByTagNameNS(namespaceURI: String?, localName: String?): NodeList = EmptyNodeList
    fun getAttributeNode(name: String): Attr? = null
    fun getAttributeNodeNS(namespaceURI: String?, localName: String?): Attr? = null
    fun hasAttribute(name: String): Boolean = false
    fun hasAttributeNS(namespaceURI: String?, localName: String?): Boolean = false
    fun setAttribute(name: String, value: String) { }
    fun setAttributeNS(namespaceURI: String?, qualifiedName: String?, value: String) { }
    fun removeAttribute(name: String) { }
    fun removeAttributeNS(namespaceURI: String?, localName: String?) { }
    fun setAttributeNode(newAttr: Attr): Attr? = null
    fun setAttributeNodeNS(newAttr: Attr): Attr? = null
    fun removeAttributeNode(oldAttr: Attr): Attr = oldAttr
    fun setIdAttribute(name: String, isId: Boolean) { }
    fun setIdAttributeNS(namespaceURI: String?, localName: String?, isId: Boolean) { }
    fun setIdAttributeNode(idAttr: Attr, isId: Boolean) { }
    fun getSchemaTypeInfo(): TypeInfo? = null
}

interface Document : Node {
    fun getDocumentElement(): Element?
    fun getElementsByTagName(name: String): NodeList = EmptyNodeList
    fun getElementsByTagNameNS(namespaceURI: String?, localName: String?): NodeList = EmptyNodeList
    fun getElementById(elementId: String): Element? = null
    fun createElement(tagName: String): Element? = null
    fun createElementNS(namespaceURI: String?, qualifiedName: String?): Element? = null
    fun createAttribute(name: String): Attr? = null
    fun createAttributeNS(namespaceURI: String?, qualifiedName: String?): Attr? = null
    fun createTextNode(data: String?): Text? = null
    fun createComment(data: String?): Comment? = null
    fun createCDATASection(data: String?): CDATASection? = null
    fun createDocumentFragment(): DocumentFragment? = null
    fun getDoctype(): DocumentType? = null
    fun getImplementation(): DOMImplementation? = null
    fun getDocumentURI(): String? = null
    fun setDocumentURI(documentURI: String?) { }
    fun getXmlEncoding(): String? = null
    fun getInputEncoding(): String? = null
    fun getXmlStandalone(): Boolean = false
    fun setXmlStandalone(standalone: Boolean) { }
    fun getXmlVersion(): String? = "1.0"
    fun setXmlVersion(version: String?) { }
    fun getStrictErrorChecking(): Boolean = true
    fun setStrictErrorChecking(strictErrorChecking: Boolean) { }
    fun normalizeDocument() { }
    fun importNode(importedNode: Node?, deep: Boolean): Node? = importedNode
    fun adoptNode(source: Node?): Node? = source
    fun renameNode(n: Node?, namespaceURI: String?, qualifiedName: String?): Node? = n
    fun getDomConfig(): Any? = null
}

/** Shared empty NodeList for default interface implementations. */
object EmptyNodeList : NodeList {
    override fun getLength(): Int = 0
    override fun item(index: Int): Node? = null
}
