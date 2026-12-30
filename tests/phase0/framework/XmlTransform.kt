package javax.xml.transform

import org.w3c.dom.Node

open class TransformerConfigurationException(message: String?) : Exception(message)
open class TransformerException(message: String?) : Exception(message)
open class TransformerFactoryConfigurationError(message: String?) : Error(message)

interface Source
interface Result

open class TransformerFactory {
    open fun newTransformer(): Transformer = Transformer()
    open fun newTransformer(source: Source?): Transformer = Transformer()
    open fun newTemplates(source: Source?): Any? = null
    open fun setFeature(name: String, value: Boolean) { }
    open fun getFeature(name: String): Boolean = false
    open fun setAttribute(name: String, value: Any?) { }
    open fun getAttribute(name: String): Any? = null
    open fun setURIResolver(resolver: Any?) { }
    open fun getURIResolver(): Any? = null
    companion object {
        @JvmStatic fun newInstance(): TransformerFactory = javax.xml.transform.sax.SAXTransformerFactory()
        @JvmStatic fun newInstance(factoryClassName: String?, classLoader: ClassLoader?): TransformerFactory = javax.xml.transform.sax.SAXTransformerFactory()
    }
}

open class Transformer {
    private val outputProperties: HashMap<String, String> = HashMap()
    open fun transform(source: Source?, result: Result?) {
        val node = (source as? javax.xml.transform.dom.DOMSource)?.getNode() ?: return
        val xml = serialize(node)
        val res = result ?: return
        if (res is javax.xml.transform.stream.StreamResult) {
            val w = res.getWriter()
            if (w != null) { w.write(xml); w.flush(); return }
            val os = res.getOutputStream()
            if (os != null) { os.write(xml.toByteArray(java.nio.charset.StandardCharsets.UTF_8)); os.flush(); return }
            val sid = res.getSystemId()
            if (sid != null) { try { java.io.FileOutputStream(sid).use { it.write(xml.toByteArray(java.nio.charset.StandardCharsets.UTF_8)) } } catch (e: Throwable) { } }
        }
    }
    open fun setParameter(name: String?, value: Any?) { }
    open fun getParameter(name: String?): Any? = null
    open fun setOutputProperty(name: String?, value: String?) { if (name != null) outputProperties[name] = value ?: "" }
    open fun getOutputProperty(name: String?): String? = outputProperties[name]
    open fun setOutputProperties(props: java.util.Properties?) { }
    open fun getOutputProperties(): java.util.Properties = java.util.Properties()
    open fun setURIResolver(resolver: Any?) { }
    open fun getURIResolver(): Any? = null
    open fun setErrorListener(listener: Any?) { }
    open fun getErrorListener(): Any? = null

    private fun esc(s: String): String = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    private fun escAttr(s: String): String = esc(s).replace("\"", "&quot;")
    private fun serialize(node: Node): String {
        val sb = StringBuilder()
        sb.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")
        writeNode(node, sb)
        return sb.toString()
    }
    private fun writeNode(node: Node, sb: StringBuilder) {
        when (node.getNodeType().toInt()) {
            1 -> {
                val el = node as org.w3c.dom.Element
                val name = el.getTagName()
                sb.append('<').append(name)
                val attrs = el.getAttributes()
                if (attrs != null) {
                    for (i in 0 until attrs.getLength()) {
                        val a = attrs.item(i) as? org.w3c.dom.Attr ?: continue
                        sb.append(' ').append(a.getName()).append("=\"").append(escAttr(a.getValue() ?: "")).append('"')
                    }
                }
                val kids = el.getChildNodes()
                if (kids == null || kids.getLength() == 0) { sb.append("/>"); return }
                sb.append('>')
                for (i in 0 until kids.getLength()) { kids.item(i)?.let { writeNode(it, sb) } }
                sb.append("</").append(name).append('>')
            }
            3, 4 -> sb.append(esc(node.getNodeValue() ?: node.getTextContent() ?: ""))
            8 -> sb.append("<!--").append(node.getNodeValue() ?: "").append("-->")
            else -> {
                val kids = node.getChildNodes()
                if (kids != null) for (i in 0 until kids.getLength()) { kids.item(i)?.let { writeNode(it, sb) } }
            }
        }
    }
}


