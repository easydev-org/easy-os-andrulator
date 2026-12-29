// ABI client: android.graphics real state (Paint, Path, PathMeasure, Picture, Canvas,
// Bitmap, ColorSpace, Color, Drawable/LayerDrawable/GradientDrawable/RippleDrawable/
// ShapeDrawable/DrawableWrapper, shapes, Icon, BitmapFactory, FontStyle/FontFamily).
fun main() {
    // Paint
    val p = android.graphics.Paint()
    p.setShadowLayer(2f, 1f, 3f, 0x80000000.toInt())
    println("paint.shadow=" + p.getShadowLayerRadius() + "," + p.getShadowLayerDx() + "," + p.getShadowLayerDy() + " color=" + Integer.toHexString(p.getShadowLayerColor()))
    p.clearShadowLayer()
    println("paint.shadowCleared=" + p.getShadowLayerRadius())
    p.setFakeBoldText(true); p.setSubpixelText(true); p.setLinearText(true); p.setElegantTextHeight(true); p.setDither(true)
    println("paint.flags=" + p.isFakeBoldText() + " " + p.isSubpixelText() + " " + p.isLinearText() + " " + p.isElegantTextHeight() + " " + p.isDither())
    val pe = android.graphics.DashPathEffect(floatArrayOf(2f, 2f), 0f)
    println("paint.pathEffect=" + (p.setPathEffect(pe) == null) + " " + (p.getPathEffect() === pe))
    val mf = android.graphics.MaskFilter()
    println("paint.maskFilter=" + (p.setMaskFilter(mf) == null) + " " + (p.getMaskFilter() === mf))
    val bm = android.graphics.BlendMode.SRC_OVER
    p.setBlendMode(bm)
    println("paint.blend=" + (p.getBlendMode() === bm))
    p.setTextLocales(android.os.LocaleList.forLanguageTags("fr-CA,en"))
    println("paint.locales=" + p.getTextLocales().toLanguageTags())
    println("paint.locale=" + p.getTextLocales().toLanguageTags())

    // Path
    val path = android.graphics.Path()
    println("path.emptyConvex=" + path.isConvex())
    path.moveTo(0f, 0f); path.lineTo(10f, 0f); path.lineTo(10f, 10f); path.close()
    val pb = android.graphics.RectF(); path.computeBounds(pb, true)
    println("path.triConvex=" + path.isConvex() + " bounds=" + pb.width().toInt() + "x" + pb.height().toInt())
    val m = android.graphics.Matrix(); m.setScale(2f, 3f)
    path.transform(m)
    val pb2 = android.graphics.RectF(); path.computeBounds(pb2, true)
    println("path.transformed=" + pb2.width().toInt() + "x" + pb2.height().toInt())
    val a = android.graphics.Path(); a.addRect(0f, 0f, 10f, 10f, android.graphics.Path.Direction.CW)
    val b = android.graphics.Path(); b.addRect(5f, 5f, 20f, 20f, android.graphics.Path.Direction.CW)
    val u = android.graphics.Path()
    println("path.union=" + u.op(a, b, android.graphics.Path.Op.UNION))
    val ub = android.graphics.RectF(); u.computeBounds(ub, true)
    println("path.unionBounds=" + ub.width().toInt() + "x" + ub.height().toInt())
    val i = android.graphics.Path()
    println("path.intersect=" + i.op(a, b, android.graphics.Path.Op.INTERSECT))
    val ib = android.graphics.RectF(); i.computeBounds(ib, true)
    println("path.intersectBounds=" + ib.width().toInt() + "x" + ib.height().toInt())
    val big = android.graphics.Path(); big.addRect(0f, 0f, 100f, 100f, android.graphics.Path.Direction.CW)
    val small = android.graphics.Path(); small.addRect(200f, 200f, 300f, 300f, android.graphics.Path.Direction.CW)
    println("path.intersectEmpty=" + i.op(big, small, android.graphics.Path.Op.INTERSECT))
    val self = android.graphics.Path(); self.addRect(0f, 0f, 10f, 10f, android.graphics.Path.Direction.CW)
    println("path.selfUnion=" + self.op(b, android.graphics.Path.Op.UNION))
    val sb = android.graphics.RectF(); self.computeBounds(sb, true)
    println("path.selfBounds=" + sb.width().toInt() + "x" + sb.height().toInt())

    // PathMeasure
    val line = android.graphics.Path(); line.moveTo(0f, 0f); line.lineTo(100f, 0f); line.lineTo(100f, 100f)
    val pm = android.graphics.PathMeasure(line, false)
    println("pm.len=" + pm.getLength().toInt())
    val seg = android.graphics.Path()
    println("pm.seg=" + pm.getSegment(25f, 75f, seg, true) + " empty=" + seg.isEmpty())
    val segb = android.graphics.RectF(); seg.computeBounds(segb, true)
    println("pm.segBounds=" + segb.width().toInt() + "x" + segb.height().toInt())

    // Picture
    val pic = android.graphics.Picture()
    val pc = pic.beginRecording(40, 30)
    pc.drawRect(0f, 0f, 10f, 10f, android.graphics.Paint())
    pic.endRecording()
    println("picture=" + pic.width + "x" + pic.height)

    // Canvas flags
    val canvas = android.graphics.Canvas()
    canvas.disableZ(); canvas.enableZ()
    println("canvas.hw=" + canvas.isHardwareAccelerated())

    // Bitmap density + prepareToDraw
    val bmp = android.graphics.Bitmap.createBitmap(4, 4, android.graphics.Bitmap.Config.ARGB_8888)
    bmp.setDensity(320)
    bmp.prepareToDraw()
    println("bitmap=" + bmp.getDensity())

    // ColorSpace / Color
    val cs = android.graphics.ColorSpace.get(android.graphics.ColorSpace.Named.SRGB)
    println("cs=" + cs.getMinValue(0) + "," + cs.getMaxValue(0) + " name=" + cs.getName() + " model=" + cs.getModel())
    val c = android.graphics.Color.valueOf(0.25f, 0.5f, 0.75f, 0.5f)
    println("color=" + c.alpha() + " comps=" + c.getComponents().size + " model=" + c.getModel())

    // Drawable state
    val d = android.graphics.drawable.ColorDrawable(0xFF112233.toInt())
    d.setAutoMirrored(true); d.setChangingConfigurations(7)
    d.setDither(true); d.setFilterBitmap(true); d.setHotspot(3f, 4f); d.setHotspotBounds(1, 2, 3, 4)
    val hb = android.graphics.Rect(); d.getHotspotBounds(hb)
    println("drawable=" + d.isAutoMirrored() + " cfg=" + d.getChangingConfigurations() + " hotspotBounds=" + hb.left + "," + hb.top + "," + hb.right + "," + hb.bottom)
    d.setColorFilter(0x80FF0000.toInt(), android.graphics.PorterDuff.Mode.SRC_ATOP)
    println("drawable.cf=" + (d.getColorFilter() != null))
    d.setBounds(0, 0, 20, 10)
    println("drawable.min=" + d.getMinimumWidth() + "x" + d.getMinimumHeight() + " intrinsic=" + d.getIntrinsicWidth() + " opacity=" + d.getOpacity())
    val pad = android.graphics.Rect()
    println("drawable.padding=" + d.getPadding(pad) + " empty=" + pad.isEmpty())

    // LayerDrawable per-layer state
    val l0 = android.graphics.drawable.ColorDrawable(0xFF000000.toInt())
    val l1 = android.graphics.drawable.ColorDrawable(0xFFFFFFFF.toInt())
    val ld = android.graphics.drawable.LayerDrawable(arrayOf<android.graphics.drawable.Drawable?>(l0, l1))
    ld.setLayerInset(0, 1, 2, 3, 4)
    ld.setLayerInsetLeft(1, 5); ld.setLayerInsetTop(1, 6); ld.setLayerInsetRight(1, 7); ld.setLayerInsetBottom(1, 8)
    ld.setLayerGravity(0, 0x33); ld.setLayerSize(0, 30, 40); ld.setLayerWidth(1, 50); ld.setLayerHeight(1, 60)
    ld.setLayerInsetStart(0, 9); ld.setLayerInsetEnd(0, 10)
    println("layer.inset0=" + ld.getLayerInsetLeft(0) + "," + ld.getLayerInsetTop(0) + "," + ld.getLayerInsetRight(0) + "," + ld.getLayerInsetBottom(0))
    println("layer.inset1=" + ld.getLayerInsetLeft(1) + "," + ld.getLayerInsetTop(1) + "," + ld.getLayerInsetRight(1) + "," + ld.getLayerInsetBottom(1))
    println("layer.extra=" + ld.getLayerGravity(0) + " " + ld.getLayerWidth(0) + "x" + ld.getLayerHeight(0) + " " + ld.getLayerWidth(1) + "x" + ld.getLayerHeight(1) + " " + ld.getLayerInsetStart(0) + "," + ld.getLayerInsetEnd(0))

    // GradientDrawable / RippleDrawable / ShapeDrawable
    val gd = android.graphics.drawable.GradientDrawable()
    println("gradient.empty=" + (gd.getColor() == null))
    gd.setColor(0xFF00FF00.toInt())
    println("gradient.color=" + (gd.getColor() != null))
    val rp = android.graphics.drawable.RippleDrawable(android.content.res.ColorStateList.valueOf(0xFF336699.toInt()), null, null)
    rp.setRadius(5)
    println("ripple=" + rp.getRadius())
    val sd = android.graphics.drawable.ShapeDrawable(android.graphics.drawable.shapes.RectShape())
    sd.setBounds(0, 0, 30, 20)
    println("shapeDrawable=" + sd.getIntrinsicWidth() + "x" + sd.getIntrinsicHeight())

    // shapes
    val rs = android.graphics.drawable.shapes.RectShape()
    rs.resize(30f, 20f)
    val o = android.graphics.Outline()
    rs.getOutline(o)
    val orc = android.graphics.Rect(); o.getRect(orc)
    println("rectShape=" + rs.getWidth() + "x" + rs.getHeight() + " outline=" + orc.width() + "x" + orc.height())
    val rr = android.graphics.drawable.shapes.RoundRectShape(floatArrayOf(4f, 4f, 4f, 4f, 4f, 4f, 4f, 4f), null, null)
    rr.resize(40f, 20f)
    val o2 = android.graphics.Outline(); rr.getOutline(o2)
    println("roundRect=" + o2.getRadius())
    val arc = android.graphics.drawable.shapes.ArcShape(10f, 90f)
    arc.resize(50f, 50f)
    val o3 = android.graphics.Outline(); arc.getOutline(o3)
    val o3r = android.graphics.Rect(); o3.getRect(o3r)
    println("arc=" + arc.getStartAngle() + "," + arc.getSweepAngle() + " outline=" + o3r.width())
    val oval = android.graphics.drawable.shapes.OvalShape(); oval.resize(12f, 8f)
    val o4 = android.graphics.Outline(); oval.getOutline(o4)
    println("oval=" + oval.hasAlpha() + " " + o4.getRect(android.graphics.Rect()))

    // Icon
    val ic = android.graphics.drawable.Icon.createWithResource("com.example", 123)
    println("icon=" + ic.getType() + " " + ic.getResPackage() + " " + ic.getResId())

    // FontStyle / FontFamily
    val fs = android.graphics.fonts.FontStyle(600, 1)
    println("fontStyle=" + fs.getWeight() + "," + fs.getSlant())

    println("END")
}
