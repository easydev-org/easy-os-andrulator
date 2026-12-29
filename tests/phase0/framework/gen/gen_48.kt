package android.text

import andru.stub.Stub

open class Html {
    constructor()
    companion object {
        @JvmStatic fun escapeHtml(cs: CharSequence): String {
            val sb = StringBuilder()
            for (c in cs) when (c) {
                '&' -> sb.append("&amp;")
                '<' -> sb.append("&lt;")
                '>' -> sb.append("&gt;")
                else -> sb.append(c)
            }
            return sb.toString()
        }
        private fun parseHtml(s: String): String {
            val sb = StringBuilder()
            var i = 0
            while (i < s.length) {
                val c = s[i]
                if (c == '<') {
                    val end = s.indexOf('>', i)
                    if (end < 0) { sb.append(c); i++ } else {
                        val tag = s.substring(i + 1, end).trim().lowercase()
                        if (tag == "br" || tag.startsWith("br/") || tag == "/p" || tag == "/div" || tag == "/li" || tag == "/tr" || tag == "/h1" || tag == "/h2" || tag == "/h3") sb.append('\n')
                        i = end + 1
                    }
                } else if (c == '&') {
                    val semi = s.indexOf(';', i)
                    val ent = if (semi > i && semi - i <= 10) s.substring(i + 1, semi) else null
                    val repl = when (ent) {
                        "amp" -> "&"; "lt" -> "<"; "gt" -> ">"; "quot" -> "\""; "apos" -> "'"; "nbsp" -> " ";
                        else -> if (ent != null && ent.startsWith("#")) {
                            try { if (ent.startsWith("#x") || ent.startsWith("#X")) String(Character.toChars(ent.substring(2).toInt(16))) else String(Character.toChars(ent.substring(1).toInt())) } catch (e: Exception) { null }
                        } else null
                    }
                    if (repl != null && ent != null) { sb.append(repl); i = semi + 1 } else { sb.append(c); i++ }
                } else { sb.append(c); i++ }
            }
            return sb.toString()
        }
        @JvmStatic fun fromHtml(source: String): android.text.Spanned = android.text.SpannableString(parseHtml(source))
        @JvmStatic fun fromHtml(source: String, flags: Int): android.text.Spanned = android.text.SpannableString(parseHtml(source))
        @JvmStatic fun fromHtml(source: String, flags: Int, imageGetter: android.text.Html.ImageGetter?, tagHandler: android.text.Html.TagHandler?): android.text.Spanned = android.text.SpannableString(parseHtml(source))
        @JvmStatic fun toHtml(text: android.text.Spanned): String = escapeHtml(text)
        @JvmStatic fun toHtml(text: android.text.Spanned, flags: Int): String = escapeHtml(text)
    }

    open class ImageGetter {
        constructor()
    }

    open class TagHandler {
        constructor()
    }
}

open class PrecomputedText {
    private var textValue: CharSequence = ""
    private val paraStarts: IntArray
    private val paraEnds: IntArray
    private val spans: ArrayList<Triple<Any?, Int, Int>> = ArrayList()
    constructor() { paraStarts = intArrayOf(0); paraEnds = intArrayOf(0) }
    internal constructor(text: CharSequence) {
        textValue = text
        val starts = ArrayList<Int>(); val ends = ArrayList<Int>()
        var s = 0
        for (i in 0 until text.length) {
            if (text[i] == '\n') { starts.add(s); ends.add(i); s = i + 1 }
        }
        starts.add(s); ends.add(text.length)
        paraStarts = starts.toIntArray(); paraEnds = ends.toIntArray()
    }
    open fun getParagraphCount(): Int = paraStarts.size
    open fun getParagraphEnd(i: Int): Int = if (i in paraEnds.indices) paraEnds[i] else textValue.length
    open fun getParagraphStart(i: Int): Int = if (i in paraStarts.indices) paraStarts[i] else textValue.length
    open fun getSpans(start: Int, end: Int, type: Class<*>): Array<Any?> {
        val out = ArrayList<Any?>()
        for (sp in spans) if (type.isInstance(sp.first) && sp.second <= end && sp.third >= start) out.add(sp.first)
        return out.toTypedArray()
    }
    open fun removeSpan(what: Any?) { spans.removeAll { it.first == what } }
    open fun setSpan(what: Any?, start: Int, end: Int, flags: Int) { spans.removeAll { it.first == what }; spans.add(Triple(what, start, end)) }
    open fun getSpanStart(what: Any?): Int = spans.firstOrNull { it.first == what }?.second ?: -1
    open fun getSpanEnd(what: Any?): Int = spans.firstOrNull { it.first == what }?.third ?: -1
    fun getText(): CharSequence = textValue
    companion object {
        @JvmStatic fun create(text: CharSequence?, params: android.text.PrecomputedText.Params?): android.text.PrecomputedText = PrecomputedText(text ?: "")
    }

    open class Params {
        private var breakStrategyValue: Int = 0
        private var hyphenationFrequencyValue: Int = 0
        private var textDirectionValue: android.text.TextDirectionHeuristic = android.text.TextDirectionHeuristics.LTR
        private var textPaintValue: android.text.TextPaint = android.text.TextPaint()
        constructor()
        internal constructor(paint: android.text.TextPaint) { textPaintValue = paint }
        open fun getBreakStrategy(): Int = breakStrategyValue
        open fun getHyphenationFrequency(): Int = hyphenationFrequencyValue
        open fun getTextDirection(): android.text.TextDirectionHeuristic = textDirectionValue
        open fun getTextPaint(): android.text.TextPaint = textPaintValue

        open class Builder {
            private val p: Params
            constructor(paint: android.text.TextPaint) { p = Params(paint) }
            open fun build(): android.text.PrecomputedText.Params = p
            open fun setBreakStrategy(i: Int): android.text.PrecomputedText.Params.Builder { p.breakStrategyValue = i; return this }
            open fun setHyphenationFrequency(i: Int): android.text.PrecomputedText.Params.Builder { p.hyphenationFrequencyValue = i; return this }
            open fun setTextDirection(h: android.text.TextDirectionHeuristic?): android.text.PrecomputedText.Params.Builder { if (h != null) p.textDirectionValue = h; return this }
        }
    }
}

open class Selection {
    constructor()
    companion object {
        private const val SELECTION_START = 0
        private const val SELECTION_END = 1
        private class START(val pos: Int = -1) : NoCopySpan
        private class END(val pos: Int = -1) : NoCopySpan
        @JvmStatic fun getSelectionStart(text: CharSequence?): Int {
            if (text !is android.text.Spanned) return -1
            val arr = text.getSpans(0, text.length, START::class.java)
            val s = arr.firstOrNull() as? START ?: return -1
            return s.pos
        }
        @JvmStatic fun getSelectionEnd(text: CharSequence?): Int {
            if (text !is android.text.Spanned) return -1
            val arr = text.getSpans(0, text.length, END::class.java)
            val e = arr.firstOrNull() as? END ?: return -1
            return e.pos
        }
        @JvmStatic fun removeSelection(text: android.text.Spannable?) {
            if (text == null) return
            for (s in text.getSpans(0, text.length, START::class.java)) text.removeSpan(s)
            for (s in text.getSpans(0, text.length, END::class.java)) text.removeSpan(s)
        }
        @JvmStatic fun setSelection(text: android.text.Spannable?, start: Int, stop: Int) {
            if (text == null) return
            removeSelection(text)
            text.setSpan(START(start), start, start, android.text.Spanned.SPAN_POINT_POINT)
            text.setSpan(END(stop), stop, stop, android.text.Spanned.SPAN_POINT_POINT)
        }
        @JvmStatic fun setSelection(text: android.text.Spannable?, index: Int) { setSelection(text, index, index) }
    }
}
interface NoCopySpan

