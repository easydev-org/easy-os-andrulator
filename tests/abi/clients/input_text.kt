// ABI client: MotionEvent/KeyEvent/ViewConfiguration, SpannableString/SpannableStringBuilder, TextUtils ellipsize, Paint text metrics/breakText.
fun main() {
    // MotionEvent obtain / copy / action masking / pointer coords
    val e = android.view.MotionEvent.obtain(100L, 120L, android.view.MotionEvent.ACTION_DOWN, 10f, 20f, 0)
    println("me.down=" + e.downTime + " evt=" + e.eventTime + " action=" + e.action + " masked=" + e.actionMasked + " idx=" + e.actionIndex)
    println("me.xy=" + e.x + "," + e.y + " raw=" + e.rawX + "," + e.rawY + " pointers=" + e.pointerCount + " id0=" + e.getPointerId(0))
    e.setAction(android.view.MotionEvent.ACTION_POINTER_DOWN or (1 shl 8))
    println("me.pointerDown=" + e.actionMasked + " idx=" + e.actionIndex)
    val e2 = android.view.MotionEvent.obtain(e)
    e2.offsetLocation(5f, -2f)
    println("me.copy=" + e2.x + "," + e2.y + " orig=" + e.x + "," + e.y)
    e.recycle(); e2.recycle()
    val pp = android.view.MotionEvent.PointerProperties()
    pp.id = 7; pp.toolType = android.view.MotionEvent.TOOL_TYPE_FINGER
    println("me.pp=" + pp.id + "," + pp.toolType)
    val pc = android.view.MotionEvent.PointerCoords(); pc.x = 1.5f; pc.y = 2.5f; pc.pressure = 0.5f
    println("me.pc=" + pc.x + "," + pc.y + "," + pc.pressure)
    println("me.axis=" + e.getAxisValue(android.view.MotionEvent.AXIS_X) + "," + e.getAxisValue(android.view.MotionEvent.AXIS_Y))

    // KeyEvent
    val k = android.view.KeyEvent(android.view.KeyEvent.ACTION_DOWN, android.view.KeyEvent.KEYCODE_A)
    println("key.action=" + k.action + " code=" + k.keyCode + " unicode=" + k.unicodeChar + " repeat=" + k.repeatCount)
    println("key.consts=" + android.view.KeyEvent.KEYCODE_ENTER + "," + android.view.KeyEvent.KEYCODE_DEL + "," + android.view.KeyEvent.KEYCODE_BACK + "," + android.view.KeyEvent.KEYCODE_VOLUME_UP)
    println("key.actionConsts=" + android.view.KeyEvent.ACTION_DOWN + "," + android.view.KeyEvent.ACTION_UP)
    println("key.meta=" + android.view.KeyEvent.META_SHIFT_ON + "," + android.view.KeyEvent.META_CTRL_ON + "," + android.view.KeyEvent.META_ALT_ON)
    println("key.isDown=" + k.action + " toString=" + k.toString())

    // ViewConfiguration
    val vc = android.view.ViewConfiguration.get(android.app.Application())
    println("vc.touchSlop=" + (vc.scaledTouchSlop > 0) + " longPress=" + (android.view.ViewConfiguration.getLongPressTimeout() > 0) + " tap=" + (android.view.ViewConfiguration.getTapTimeout() > 0))
    println("vc.doubleTap=" + (android.view.ViewConfiguration.getDoubleTapTimeout() > 0) + " flick=" + (vc.scaledMinimumFlingVelocity >= 0) + " maxFling=" + (vc.scaledMaximumFlingVelocity > 0))

    // SpannableString / Spanned
    val ss = android.text.SpannableString("Hello World")
    val span = android.text.style.ForegroundColorSpan(0xFFFF0000.toInt())
    ss.setSpan(span, 0, 5, android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    println("span.len=" + ss.length + " str=" + ss.toString() + " start=" + ss.getSpanStart(span) + " end=" + ss.getSpanEnd(span))
    println("span.flags=" + ss.getSpanFlags(span) + " count=" + ss.getSpans(0, ss.length, android.text.style.ForegroundColorSpan::class.java).size)
    ss.removeSpan(span)
    println("span.afterRemove=" + ss.getSpanStart(span))
    println("spanned.consts=" + android.text.Spanned.SPAN_EXCLUSIVE_EXCLUSIVE + "," + android.text.Spanned.SPAN_INCLUSIVE_INCLUSIVE + "," + android.text.Spanned.SPAN_PARAGRAPH)

    // Editable / SpannableStringBuilder
    val sb = android.text.SpannableStringBuilder("abc")
    sb.append("def"); sb.insert(0, "X"); sb.replace(1, 2, "YY"); sb.delete(0, 1)
    println("ssb=" + sb.toString() + " len=" + sb.length)
    val cs = android.text.SpannableStringBuilder("hello")
    cs.setSpan(span, 1, 3, 0)
    println("ssb.span=" + cs.getSpanStart(span) + "," + cs.getSpanEnd(span))
    cs.clear()
    println("ssb.clear=" + cs.length)

    // TextUtils / Html
    println("text.split2=" + android.text.TextUtils.split("a|b||c", "\\|").joinToString(","))
    println("text.ellipsize=" + android.text.TextUtils.ellipsize("Hello World", android.text.TextPaint(), 50f, android.text.TextUtils.TruncateAt.END))
    println("text.truncate=" + android.text.TextUtils.TruncateAt.END + "," + android.text.TextUtils.TruncateAt.MIDDLE)

    // Typeface / Paint text metrics
    val p = android.graphics.Paint()
    p.textSize = 30f
    val fm = p.getFontMetrics()
    println("fm.ascent<0=" + (fm.ascent < 0f) + " descent>0=" + (fm.descent > 0f) + " spacing=" + (p.fontSpacing > 0f))
    println("paint.break=" + (p.breakText("hello world", true, 100f, null) > 0))
    println("paint.measure=" + (p.measureText("hello") > 0f))
    println("END")
}
