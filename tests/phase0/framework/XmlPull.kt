package org.xmlpull.v1

/** Minimal XmlPullParser contract used by Android XML resource parsing. */
interface XmlPullParser {
    fun getEventType(): Int
    fun getName(): String?
    fun getNamespace(): String?
    fun getDepth(): Int
    fun getLineNumber(): Int
    fun getPositionDescription(): String?
    fun next(): Int
    fun nextTag(): Int
    fun getAttributeCount(): Int
    fun getAttributeName(index: Int): String?
    fun getAttributeNamespace(index: Int): String?
    fun getAttributeValue(index: Int): String?
    fun getAttributeValue(namespace: String?, name: String?): String?
    fun close()
    fun require(type: Int, namespace: String?, name: String?) {
        if (getEventType() != type) {
            val e = XmlPullParserException("expected event " + type + " got " + getEventType())
            throw e
        }
    }
    fun setInput(input: java.io.InputStream?, encoding: String?) { }
    fun nativeParsePlainXml(raw: String): String = ""
    companion object {
        const val START_DOCUMENT = 0
        const val END_DOCUMENT = 1
        const val START_TAG = 2
        const val END_TAG = 3
        const val TEXT = 4
        const val CDSECT = 5
        const val ENTITY_REF = 6
        const val IGNORABLE_WHITESPACE = 7
        const val PROCESSING_INSTRUCTION = 8
        const val COMMENT = 9
        const val DOCDECL = 10
    }
}

open class XmlPullParserException(message: String) : Exception(message)
open class XmlPullParserFactory {
    fun newPullParser(): XmlPullParser = android.content.res.XmlResourceParserImpl()
    companion object {
        @JvmStatic fun newInstance(): XmlPullParserFactory = XmlPullParserFactory()
    }
}
