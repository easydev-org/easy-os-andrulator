package org.json

import java.util.ArrayList
import java.util.LinkedHashMap

class JSONException : Exception {
    constructor() : super()
    constructor(message: String?) : super(message)
}

private class JsonParser(private val s: String) {
    private var i = 0
    private fun ws() { while (i < s.length && (s[i] == ' ' || s[i] == '\n' || s[i] == '\r' || s[i] == '\t' || s[i] == '\uFEFF')) i++ }
    fun parse(): Any? {
        ws()
        val v = value()
        ws()
        if (i != s.length) throw JSONException("unexpected trailing data")
        return v
    }
    private fun value(): Any? {
        ws()
        if (i >= s.length) throw JSONException("unexpected end")
        val c = s[i]
        return when (c) {
            '{' -> obj()
            '[' -> arr()
            '"' -> str()
            't' -> { lit("true"); true }
            'f' -> { lit("false"); false }
            'n' -> { lit("null"); null }
            else -> num()
        }
    }
    private fun lit(t: String) {
        if (i + t.length > s.length || s.substring(i, i + t.length) != t) throw JSONException("bad literal")
        i += t.length
    }
    private fun obj(): JSONObject {
        val m = LinkedHashMap<String, Any?>()
        i++
        ws()
        if (i < s.length && s[i] == '}') { i++; return JSONObject(m) }
        while (true) {
            ws()
            if (i >= s.length || s[i] != '"') throw JSONException("expected key")
            val k = str()
            ws()
            if (i >= s.length || s[i] != ':') throw JSONException("expected colon")
            i++
            m.put(k, value())
            ws()
            if (i >= s.length) throw JSONException("unexpected end in object")
            if (s[i] == ',') { i++; continue }
            if (s[i] == '}') { i++; break }
            throw JSONException("expected comma or brace")
        }
        return JSONObject(m)
    }
    private fun arr(): JSONArray {
        val l = ArrayList<Any?>()
        i++
        ws()
        if (i < s.length && s[i] == ']') { i++; return JSONArray(l) }
        while (true) {
            l.add(value())
            ws()
            if (i >= s.length) throw JSONException("unexpected end in array")
            if (s[i] == ',') { i++; continue }
            if (s[i] == ']') { i++; break }
            throw JSONException("expected comma or bracket")
        }
        return JSONArray(l)
    }
    private fun str(): String {
        val b = StringBuilder()
        i++
        while (i < s.length) {
            val c = s[i++]
            if (c == '"') return b.toString()
            if (c == '\\') {
                if (i >= s.length) throw JSONException("bad escape")
                val e = s[i++]
                when (e) {
                    '"' -> b.append('"')
                    '\\' -> b.append('\\')
                    '/' -> b.append('/')
                    'b' -> b.append(8.toChar())
                    'f' -> b.append(12.toChar())
                    'n' -> b.append('\n')
                    'r' -> b.append('\r')
                    't' -> b.append('\t')
                    'u' -> {
                        if (i + 4 > s.length) throw JSONException("bad unicode escape")
                        b.append(s.substring(i, i + 4).toInt(16).toChar()); i += 4
                    }
                    else -> throw JSONException("bad escape")
                }
            } else b.append(c)
        }
        throw JSONException("unterminated string")
    }
    private fun num(): Any {
        val st = i
        if (i < s.length && (s[i] == '-' || s[i] == '+')) i++
        var isInt = true
        while (i < s.length && s[i].isDigit()) i++
        if (i < s.length && s[i] == '.') { isInt = false; i++; while (i < s.length && s[i].isDigit()) i++ }
        if (i < s.length && (s[i] == 'e' || s[i] == 'E')) {
            isInt = false; i++
            if (i < s.length && (s[i] == '+' || s[i] == '-')) i++
            while (i < s.length && s[i].isDigit()) i++
        }
        if (st == i) throw JSONException("unexpected character")
        val t = s.substring(st, i)
        if (isInt) {
            return try { t.toLong() as Any } catch (e: NumberFormatException) { t.toDouble() }
        }
        return try { t.toDouble() } catch (e: NumberFormatException) { throw JSONException("bad number") }
    }
}

internal fun jsonWrite(b: StringBuilder, v: Any?) {
    if (v == null) { b.append("null"); return }
    if (v is JSONObject) { b.append(v.toJsonString()); return }
    if (v is JSONArray) { b.append(v.toJsonString()); return }
    if (v is String) {
        b.append('"')
        for (c in v) {
            when (c) {
                '"' -> b.append("\\\"")
                '\\' -> b.append("\\\\")
                '\n' -> b.append("\\n")
                '\r' -> b.append("\\r")
                '\t' -> b.append("\\t")
                else -> b.append(c)
            }
        }
        b.append('"'); return
    }
    if (v is Boolean || v is Number) { b.append(v.toString()); return }
    b.append('"'); b.append(v.toString().replace("\\", "\\\\").replace("\"", "\\\"")); b.append('"')
}

open class JSONObject internal constructor(internal val map: LinkedHashMap<String, Any?>) {
    companion object {
        /** org.json.JSONObject.NULL sentinel: JSON null marker used by Flutter/Android code. */
        @JvmField val NULL: Any = JSONObject.Null()
    }
    class Null { override fun toString(): String = "null"; override fun equals(other: Any?): Boolean = other is Null }
    constructor() : this(LinkedHashMap())
    constructor(copyFrom: Map<*, *>?) : this(LinkedHashMap()) { if (copyFrom != null) for ((k, v) in copyFrom) if (k != null) map.put(k.toString(), v) }
    constructor(source: String) : this(parseObject(source))
    constructor(reader: Any?) : this(LinkedHashMap()) { throw JSONException("unsupported source") }

    fun put(key: String, value: Any?): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Boolean): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Int): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Long): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Double): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Byte): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Short): JSONObject { map.put(key, value); return this }
    fun put(key: String, value: Float): JSONObject { map.put(key, value); return this }
    fun putOpt(key: String, value: Any?): JSONObject { if (key != null && value != null) map.put(key, value); return this }
    fun accumulate(key: String, value: Any?): JSONObject { return this }
    fun get(key: String): Any? { if (!map.containsKey(key)) throw JSONException("no such key: " + key); return map.get(key) }
    fun opt(key: String): Any? = map.get(key)
    fun opt(key: String, fallback: Any?): Any? = if (map.containsKey(key)) map.get(key) else fallback
    fun has(key: String): Boolean = map.containsKey(key)
    fun isNull(key: String): Boolean = !map.containsKey(key) || map.get(key) == null
    fun remove(key: String): Any? = map.remove(key)
    fun length(): Int = map.size
    fun keys(): Iterator<String> = map.keys.iterator()
    fun names(): JSONArray { val a = JSONArray(); for (k in map.keys) a.put(k); return a }
    fun getString(key: String): String { val v = get(key); if (v !is String) throw JSONException("not a string"); return v }
    fun optString(key: String): String { val v = map.get(key); return if (v == null) "" else v.toString() }
    fun optString(key: String, fallback: String?): String { val v = map.get(key); return if (v == null) fallback as String else v.toString() }
    fun getInt(key: String): Int { val v = get(key); return (v as? Number)?.toInt() ?: throw JSONException("not a number") }
    fun optInt(key: String, fallback: Int): Int { val v = map.get(key); return (v as? Number)?.toInt() ?: fallback }
    fun getLong(key: String): Long { val v = get(key); return (v as? Number)?.toLong() ?: throw JSONException("not a number") }
    fun optLong(key: String, fallback: Long): Long { val v = map.get(key); return (v as? Number)?.toLong() ?: fallback }
    fun getDouble(key: String): Double { val v = get(key); return (v as? Number)?.toDouble() ?: throw JSONException("not a number") }
    fun optDouble(key: String, fallback: Double): Double { val v = map.get(key); return (v as? Number)?.toDouble() ?: fallback }
    fun getBoolean(key: String): Boolean { val v = get(key); return v as? Boolean ?: throw JSONException("not a boolean") }
    fun optBoolean(key: String, fallback: Boolean): Boolean { val v = map.get(key); return v as? Boolean ?: fallback }
    fun getJSONObject(key: String): JSONObject { val v = get(key); return v as? JSONObject ?: throw JSONException("not an object") }
    fun optJSONObject(key: String): JSONObject? = map.get(key) as? JSONObject
    fun getJSONArray(key: String): JSONArray { val v = get(key); return v as? JSONArray ?: throw JSONException("not an array") }
    fun optJSONArray(key: String): JSONArray? = map.get(key) as? JSONArray
    internal fun toJsonString(): String {
        val b = StringBuilder(); b.append('{')
        var first = true
        for ((k, v) in map) {
            if (!first) b.append(','); first = false
            jsonWrite(b, k); b.append(':'); jsonWrite(b, v)
        }
        b.append('}'); return b.toString()
    }
    override fun toString(): String = toJsonString()
}

internal fun parseObject(source: String): LinkedHashMap<String, Any?> {
    val v = JsonParser(source).parse()
    if (v !is JSONObject) throw JSONException("not an object")
    return v.map
}
internal fun parseArray(source: String): ArrayList<Any?> {
    val v = JsonParser(source).parse()
    if (v !is JSONArray) throw JSONException("not an array")
    return v.list
}

open class JSONArray internal constructor(internal val list: ArrayList<Any?>) {
    constructor() : this(ArrayList())
    constructor(collection: Collection<*>?) : this(ArrayList()) { if (collection != null) for (v in collection) list.add(v) }
    constructor(source: String) : this(parseArray(source))
    constructor(reader: Any?) : this(ArrayList()) { throw JSONException("unsupported source") }

    fun put(value: Any?): JSONArray { list.add(value); return this }
    fun put(value: Boolean): JSONArray { list.add(value); return this }
    fun put(value: Int): JSONArray { list.add(value); return this }
    fun put(value: Long): JSONArray { list.add(value); return this }
    fun put(value: Double): JSONArray { list.add(value); return this }
    fun put(index: Int, value: Any?): JSONArray { while (list.size <= index) list.add(null); list[index] = value; return this }
    fun putOpt(value: Any?): JSONArray { if (value != null) list.add(value); return this }
    fun length(): Int = list.size
    fun get(index: Int): Any? { if (index < 0 || index >= list.size) throw JSONException("index out of range"); return list[index] }
    fun opt(index: Int): Any? = if (index >= 0 && index < list.size) list[index] else null
    fun getString(index: Int): String { val v = get(index); if (v !is String) throw JSONException("not a string"); return v }
    fun optString(index: Int): String? { val v = opt(index); return v?.toString() }
    fun getInt(index: Int): Int = (get(index) as? Number)?.toInt() ?: throw JSONException("not a number")
    fun getLong(index: Int): Long = (get(index) as? Number)?.toLong() ?: throw JSONException("not a number")
    fun getDouble(index: Int): Double = (get(index) as? Number)?.toDouble() ?: throw JSONException("not a number")
    fun getBoolean(index: Int): Boolean = get(index) as? Boolean ?: throw JSONException("not a boolean")
    fun getJSONObject(index: Int): JSONObject = get(index) as? JSONObject ?: throw JSONException("not an object")
    fun getJSONArray(index: Int): JSONArray = get(index) as? JSONArray ?: throw JSONException("not an array")
    fun isNull(index: Int): Boolean = index < 0 || index >= list.size || list[index] == null
    fun remove(index: Int): Any? = if (index >= 0 && index < list.size) list.removeAt(index) else null
    internal fun toJsonString(): String {
        val b = StringBuilder(); b.append('[')
        for ((i, v) in list.withIndex()) { if (i > 0) b.append(','); jsonWrite(b, v) }
        b.append(']'); return b.toString()
    }
    override fun toString(): String = toJsonString()
}

class JSONStringer {
    private val b = StringBuilder()
    private var needComma = false
    constructor()
    fun `object`(): JSONStringer { if (needComma) b.append(','); b.append('{'); needComma = false; return this }
    fun endObject(): JSONStringer { b.append('}'); needComma = true; return this }
    fun array(): JSONStringer { if (needComma) b.append(','); b.append('['); needComma = false; return this }
    fun endArray(): JSONStringer { b.append(']'); needComma = true; return this }
    fun key(name: String): JSONStringer { if (needComma) b.append(','); jsonWrite(b, name); b.append(':'); needComma = false; return this }
    fun value(value: Any?): JSONStringer { if (needComma) b.append(','); jsonWrite(b, value); needComma = true; return this }
    override fun toString(): String = b.toString()
}

class JSONTokener(private val s: String) {
    fun nextValue(): Any? = JsonParser(s).parse()
    fun nextString(c: Char): String = ""
    fun more(): Boolean = false
    fun back(): Unit { }
    fun skipTo(c: Char): Char = c
}
