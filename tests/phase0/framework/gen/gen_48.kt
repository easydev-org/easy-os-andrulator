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
    constructor()
    open fun getParagraphCount(): Int = 0
    open fun getParagraphEnd(i: Int): Int = 0
    open fun getParagraphStart(i: Int): Int = 0
    open fun getSpans(i: Int, i2: Int, ljavalangclass: Class<*>): Array<Any?> = Stub.make("[Ljava/lang/Object;", 2) as Array<Any?>
    open fun removeSpan(ljavalangobject: Any?): Unit { }
    open fun setSpan(ljavalangobject: Any?, i: Int, i2: Int, i3: Int): Unit { }
    companion object {
        @JvmStatic fun create(ljavalangcharsequence: CharSequence, landroidtextprecomputedtextparams: android.text.PrecomputedText.Params): android.text.PrecomputedText = Stub.make("Landroid/text/PrecomputedText;", 3) as android.text.PrecomputedText
    }

    open class Params {
        constructor()
        open fun getBreakStrategy(): Int = 0
        open fun getHyphenationFrequency(): Int = 0
        open fun getTextDirection(): android.text.TextDirectionHeuristic = Stub.make("Landroid/text/TextDirectionHeuristic;", 2) as android.text.TextDirectionHeuristic
        open fun getTextPaint(): android.text.TextPaint = Stub.make("Landroid/text/TextPaint;", 2) as android.text.TextPaint

        open class Builder {
            constructor(landroidtexttextpaint: android.text.TextPaint)
            open fun build(): android.text.PrecomputedText.Params = Stub.make("Landroid/text/PrecomputedText\$Params;", 2) as android.text.PrecomputedText.Params
            open fun setBreakStrategy(i: Int): android.text.PrecomputedText.Params.Builder = Stub.make("Landroid/text/PrecomputedText\$Params\$Builder;", 2) as android.text.PrecomputedText.Params.Builder
            open fun setHyphenationFrequency(i: Int): android.text.PrecomputedText.Params.Builder = Stub.make("Landroid/text/PrecomputedText\$Params\$Builder;", 2) as android.text.PrecomputedText.Params.Builder
            open fun setTextDirection(landroidtexttextdirectionheuristic: android.text.TextDirectionHeuristic): android.text.PrecomputedText.Params.Builder = Stub.make("Landroid/text/PrecomputedText\$Params\$Builder;", 2) as android.text.PrecomputedText.Params.Builder
        }
    }
}

open class Selection {
    constructor()
    companion object {
        @JvmStatic fun getSelectionEnd(ljavalangcharsequence: CharSequence): Int = 0
        @JvmStatic fun getSelectionStart(ljavalangcharsequence: CharSequence): Int = 0
        @JvmStatic fun removeSelection(landroidtextspannable: android.text.Spannable): Unit { }
        @JvmStatic fun setSelection(landroidtextspannable: android.text.Spannable, i: Int): Unit { }
    }
}

