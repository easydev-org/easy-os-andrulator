package android.text.util

import andru.stub.Stub

open class Linkify {
    constructor()
    @JvmField var sUrlMatchFilter: android.text.util.Linkify.MatchFilter = Stub.make("Landroid/text/util/Linkify\$MatchFilter;", 1) as android.text.util.Linkify.MatchFilter
    companion object {
        @JvmStatic fun addLinks(landroidtextspannable: android.text.Spannable, i: Int): Boolean = false
        @JvmStatic fun addLinks(landroidtextspannable: android.text.Spannable, ljavautilregexpattern: Any?, ljavalangstring: String): Boolean = false
        @JvmStatic fun addLinks(landroidtextspannable: android.text.Spannable, ljavautilregexpattern: Any?, ljavalangstring: String, landroidtextutillinkifymatchfilter: android.text.util.Linkify.MatchFilter, landroidtextutillinkifytransformfilter: android.text.util.Linkify.TransformFilter): Boolean = false
        @JvmStatic fun addLinks(landroidtextspannable: android.text.Spannable, ljavautilregexpattern: Any?, ljavalangstring: String, ljavalangstring2: Array<Any?>, landroidtextutillinkifymatchfilter: android.text.util.Linkify.MatchFilter, landroidtextutillinkifytransformfilter: android.text.util.Linkify.TransformFilter): Boolean = false
    }

    open class MatchFilter {
        constructor()
        open fun acceptMatch(ljavalangcharsequence: CharSequence, i: Int, i2: Int): Boolean = false
    }

    open class TransformFilter {
        constructor()
        open fun transformUrl(ljavautilregexmatcher: Any?, ljavalangstring: String): String = ""
    }
}
