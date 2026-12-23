package app.hello

import android.app.Activity
import android.graphics.Canvas
import android.graphics.Paint
import android.os.Bundle
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.util.Log
import android.view.View
import android.view.ViewGroup

/**
 * Phase 10: real TrueType font metrics and glyph rasterization.
 * Verifies:
 *  - Paint.measureText uses real font advances (proportional, not 0.6*size)
 *  - Paint.breakText wraps according to the real advance widths
 *  - Paint.getFontMetrics returns real ascent/descent from the font
 *  - StaticLayout computes wrapped lines, baselines and heights from metrics
 *  - Canvas.drawText draws anti-aliased glyph coverage into the framebuffer
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val p = TextPaint()
        p.setTextSize(16f)
        p.setColor(0xFFFFFFFF.toInt())
        val wHi = p.measureText("Hi")
        val wW = p.measureText("W")
        val wi = p.measureText("i")
        val wHello = p.measureText("Hello")
        val fm = p.getFontMetricsInt()
        Log.i("p10", "measure Hi=" + wHi + " W=" + wW + " i=" + wi + " Hello=" + wHello)
        Log.i("p10", "metrics ascent=" + fm.ascent + " descent=" + fm.descent + " top=" + fm.top + " bottom=" + fm.bottom)

        // proportional advances: W wider than i, Hello narrower than 5*W
        val proportional = wW > wi && wHello > wHi && wHello < wW * 5f
        // breakText must split "Hello World" at width of "Hello" plus space
        val mw = FloatArray(1)
        val n = p.breakText("Hello World", 0, 11, wHello + 1f, mw)
        Log.i("p10", "breakText n=" + n + " measured=" + mw[0] + " full=" + p.measureText("Hello World"))

        // StaticLayout wraps "Hello World Hello" at the width of "Hello W"
        val width = p.measureText("Hello W").toInt().coerceAtLeast(10)
        val sl = StaticLayout("Hello World Hello", p, width, Layout.Alignment.ALIGN_NORMAL, 1f, 0f, true)
        val lines = sl.getLineCount()
        Log.i("p10", "layout lines=" + lines + " height=" + sl.getHeight() +
            " l0=" + sl.getLineStart(0) + ".." + sl.getLineEnd(0) +
            " l1=" + sl.getLineStart(1) + ".." + sl.getLineEnd(1) +
            " base0=" + sl.getLineBaseline(0) + " base1=" + sl.getLineBaseline(1))
        val layoutOk = lines >= 2 && sl.getLineBaseline(1) > sl.getLineBaseline(0) &&
            sl.getLineBaseline(0) > 0 && sl.getHeight() > sl.getLineBaseline(1) &&
            sl.getLineEnd(0) <= sl.getLineStart(1)

        val root = ViewGroup(96, 52)
        root.setBackgroundColor(0x00000000)
        val v = View(96, 52)
        v.setBackgroundColor(0x00000000)
        root.addView(v)
        setContentView(root)
        val canvas = Canvas()
        canvas.handle = v.handle
        canvas.canvasWidth = 96
        canvas.canvasHeight = 52
        val p2 = Paint()
        p2.setColor(0xFFFFFFFF.toInt())
        p2.setTextSize(20f)
        canvas.drawText("Hi", 4f, 24f, p2)
        // second line via StaticLayout
        val p3 = TextPaint()
        p3.setColor(0xFF66CCFF.toInt())
        p3.setTextSize(12f)
        val sl2 = StaticLayout("Hello World", p3, 90, Layout.Alignment.ALIGN_NORMAL, 1f, 0f, true)
        sl2.draw(canvas)
        v.invalidate()

        val ok = proportional && n == 5 && layoutOk && fm.ascent < 0 && fm.descent > 0
        Log.i("p10", "proportional=" + proportional + " n=" + n + " layoutOk=" + layoutOk + " metricsOk=" + (fm.ascent < 0 && fm.descent > 0))
        if (ok) Log.i("p10", "PHASE10_TEXT_PASS") else Log.i("p10", "PHASE10_TEXT_FAIL")
    }
}
