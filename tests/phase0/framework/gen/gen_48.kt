package android.text

import andru.stub.Stub

open class Html {
    constructor()
    companion object {
        @JvmStatic fun escapeHtml(ljavalangcharsequence: CharSequence): String = ""
        @JvmStatic fun fromHtml(ljavalangstring: String): android.text.Spanned = Stub.make("Landroid/text/Spanned;", 3) as android.text.Spanned
        @JvmStatic fun fromHtml(ljavalangstring: String, i: Int): android.text.Spanned = Stub.make("Landroid/text/Spanned;", 3) as android.text.Spanned
        @JvmStatic fun fromHtml(ljavalangstring: String, i: Int, landroidtexthtmlimagegetter: android.text.Html.ImageGetter, landroidtexthtmltaghandler: android.text.Html.TagHandler): android.text.Spanned = Stub.make("Landroid/text/Spanned;", 3) as android.text.Spanned
        @JvmStatic fun toHtml(landroidtextspanned: android.text.Spanned): String = ""
        @JvmStatic fun toHtml(landroidtextspanned: android.text.Spanned, i: Int): String = ""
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

open class SpannableStringBuilder {
    constructor()
    constructor(ljavalangcharsequence: CharSequence)
    open fun append(c: Char): android.text.SpannableStringBuilder = Stub.make("Landroid/text/SpannableStringBuilder;", 2) as android.text.SpannableStringBuilder
    open fun length(): Int = 0
    open fun setSpan(ljavalangobject: Any?, i: Int, i2: Int, i3: Int): Unit { }
}
