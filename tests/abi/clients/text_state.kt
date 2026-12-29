// ABI client: android.text real state through the public SDK surface
// (Layout/StaticLayout padding/ellipsis/rtl/selection, PrecomputedText + Params,
// Selection, Linkify, MetaKeyKeyListener, TextKeyListener, CharacterStyle
// subclasses, ReplacementSpan, TextUtils.getCapsMode, TextDirectionHeuristics).
fun main() {
    // Layout metrics
    val tp = android.text.TextPaint()
    tp.setTextSize(20f)
    val layout = android.text.StaticLayout("hello\nworld", 0, 11, tp, 200, android.text.Layout.Alignment.ALIGN_NORMAL, 1f, 0f, true)
    println("layout=" + layout.getLineCount() + " top=" + (layout.getTopPadding() >= 0) + " bottom=" + (layout.getBottomPadding() >= 0) + " left=" + layout.getLineLeft(0))
    println("layout.rtl=" + layout.isRtlCharAt(0) + " ellipsis=" + layout.getEllipsisStart(0) + "," + layout.getEllipsisCount(0))

    // StaticLayout with maxLines + ellipsize computes ellipsis range
    val ell = android.text.StaticLayout.Builder.obtain("line1\nline2\nline3", 0, 17, tp, 200).setMaxLines(2).setEllipsize(android.text.TextUtils.TruncateAt.END).build()
    println("ellipsis=" + ell.getLineCount() + " start=" + ell.getEllipsisStart(ell.getLineCount() - 1) + " count=" + ell.getEllipsisCount(ell.getLineCount() - 1))

    // Selection path
    val path = android.graphics.Path()
    layout.getSelectionPath(0, 5, path)
    println("selectionPath=" + (!path.isEmpty()))

    // StaticLayout / BoringLayout fallback flag
    val sl = android.text.StaticLayout("abc", 0, 3, tp, 100, android.text.Layout.Alignment.ALIGN_NORMAL, 1f, 0f, true)
    println("fallback=" + sl.isFallbackLineSpacingEnabled())

    // PrecomputedText
    val pct = android.text.PrecomputedText.create("p1\np2\np3", android.text.PrecomputedText.Params.Builder(tp).setBreakStrategy(2).setHyphenationFrequency(1).build())
    println("precomputed=" + pct.getParagraphCount() + " p0=" + pct.getParagraphStart(0) + "-" + pct.getParagraphEnd(0) + " p1=" + pct.getParagraphStart(1) + "-" + pct.getParagraphEnd(1))
    val span = android.text.style.ForegroundColorSpan(0xFF0000FF.toInt())
    pct.setSpan(span, 0, 2, 0)
    println("precomputed.span=" + pct.getSpanStart(span) + "," + pct.getSpanEnd(span) + " n=" + pct.getSpans(0, 10, android.text.style.ForegroundColorSpan::class.java).size)
    pct.removeSpan(span)
    println("precomputed.removed=" + (pct.getSpanStart(span) == -1))

    // PrecomputedText.Params
    val params = android.text.PrecomputedText.Params.Builder(tp).setBreakStrategy(3).setHyphenationFrequency(2).setTextDirection(android.text.TextDirectionHeuristics.RTL).build()
    println("params=" + params.getBreakStrategy() + "," + params.getHyphenationFrequency() + " rtl=" + params.getTextDirection().isRtl("abc", 0, 3) + " paint=" + (params.getTextPaint() === tp))

    // Selection
    val sp = android.text.SpannableString("hello world")
    android.text.Selection.setSelection(sp, 2, 5)
    println("selection=" + android.text.Selection.getSelectionStart(sp) + "," + android.text.Selection.getSelectionEnd(sp))
    android.text.Selection.setSelection(sp, 1)
    println("selection.collapsed=" + android.text.Selection.getSelectionStart(sp) + "," + android.text.Selection.getSelectionEnd(sp))
    android.text.Selection.removeSelection(sp)
    println("selection.removed=" + android.text.Selection.getSelectionStart(sp) + "," + android.text.Selection.getSelectionEnd(sp))

    // Linkify
    val link = android.text.SpannableString("visit https://example.com and mail a@b.co now")
    val added = android.text.util.Linkify.addLinks(link, android.text.util.Linkify.WEB_URLS or android.text.util.Linkify.EMAIL_ADDRESSES)
    val urls = link.getSpans(0, link.length, android.text.style.URLSpan::class.java)
    println("linkify=" + added + " n=" + urls.size + " first=" + (urls[0] as android.text.style.URLSpan).getURL())
    val pat = java.util.regex.Pattern.compile("[a-z]+")
    val link2 = android.text.SpannableString("abc 123 def")
    val added2 = android.text.util.Linkify.addLinks(link2, pat, "app://")
    println("linkify.custom=" + added2 + " n=" + link2.getSpans(0, link2.length, android.text.style.URLSpan::class.java).size)

    // MetaKeyKeyListener / TextKeyListener
    val ed = android.text.SpannableStringBuilder("x")
    val cleared = android.text.method.MetaKeyKeyListener.clearMetaKeyState(ed, 0x1000)
    println("meta=" + android.text.method.MetaKeyKeyListener.getMetaState(ed) + " after=" + android.text.method.MetaKeyKeyListener.getMetaState(ed) + " clearedIsUnit=" + (cleared === Unit))
    android.text.method.MetaKeyKeyListener.resetMetaState(ed)
    println("meta.reset=" + android.text.method.MetaKeyKeyListener.getMetaState(ed))
    val tk = android.text.method.TextKeyListener.getInstance()
    println("key=" + tk.getInputType() + " shouldCap=" + android.text.method.TextKeyListener.shouldCap(android.text.method.TextKeyListener.Capitalize.NONE, "abc", 0))

    // CharacterStyle subclasses / ReplacementSpan
    val fg = android.text.style.ForegroundColorSpan(0xFF00FF00.toInt())
    fg.updateDrawState(tp)
    println("fg=" + Integer.toHexString(tp.getColor()))
    val abs = android.text.style.AbsoluteSizeSpan(30)
    abs.updateMeasureState(tp)
    println("absSize=" + tp.getTextSize())
    val rs = object : android.text.style.ReplacementSpan() {
        override fun getSize(paint: android.graphics.Paint, text: CharSequence?, start: Int, end: Int, fm: android.graphics.Paint.FontMetricsInt?): Int = super.getSize(paint, text, start, end, fm)
        override fun draw(canvas: android.graphics.Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: android.graphics.Paint) { }
    }
    val fm = android.graphics.Paint.FontMetricsInt()
    println("replacement=" + rs.getSize(tp, "hello", 0, 5, fm) + " fm=" + fm.ascent)

    // TextUtils.getCapsMode / TextDirectionHeuristics
    println("caps=" + android.text.TextUtils.getCapsMode("hello", 0, 1) + "," + android.text.TextUtils.getCapsMode("end. next", 4, 2) + "," + android.text.TextUtils.getCapsMode("end next", 4, 2))
    println("dir=" + android.text.TextDirectionHeuristics.LTR.isRtl("abc", 0, 3) + "," + android.text.TextDirectionHeuristics.RTL.isRtl("abc", 0, 3))

    println("END")
}
