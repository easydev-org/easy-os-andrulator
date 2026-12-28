// ABI client: android.graphics Bitmap/Canvas/Paint/ColorMatrix/Region/Matrix behavior.
fun main() {
    // Bitmap pixels
    val b = android.graphics.Bitmap.createBitmap(4, 3, android.graphics.Bitmap.Config.ARGB_8888)
    println("bmp.size=" + b.width + "x" + b.height + " config=" + b.config + " byteCount=" + b.byteCount + " rowBytes=" + b.rowBytes)
    b.eraseColor(android.graphics.Color.RED)
    println("bmp.pixel0=" + Integer.toHexString(b.getPixel(0, 0)) + " last=" + Integer.toHexString(b.getPixel(3, 2)))
    b.setPixel(1, 1, 0xFF00FF00.toInt())
    println("bmp.setPixel=" + Integer.toHexString(b.getPixel(1, 1)) + " x=1,y=2=" + Integer.toHexString(b.getPixel(1, 2)))
    val px = IntArray(12)
    b.getPixels(px, 0, 4, 0, 0, 4, 3)
    println("bmp.getPixels=" + Integer.toHexString(px[0]) + "," + Integer.toHexString(px[5]))
    val b2 = android.graphics.Bitmap.createBitmap(2, 2, android.graphics.Bitmap.Config.ARGB_8888)
    b2.setPixels(intArrayOf(1, 2, 3, 4), 0, 2, 0, 0, 2, 2)
    println("bmp.setPixels=" + b2.getPixel(0, 0) + "," + b2.getPixel(1, 1))
    println("bmp.copy=" + (b.copy(android.graphics.Bitmap.Config.ARGB_8888, true) != null) + " recycled=" + b.isRecycled)

    // Canvas recording / draw ops
    val out = android.graphics.Bitmap.createBitmap(20, 10, android.graphics.Bitmap.Config.ARGB_8888)
    val c = android.graphics.Canvas(out)
    println("canvas.size=" + c.width + "x" + c.height)
    val paint = android.graphics.Paint().apply { color = 0xFF0000FF.toInt(); style = android.graphics.Paint.Style.FILL }
    c.drawColor(0xFF000000.toInt())
    c.drawRect(1f, 1f, 5f, 5f, paint)
    c.drawCircle(10f, 5f, 3f, paint)
    val p = android.graphics.Path().apply { moveTo(0f, 0f); lineTo(2f, 2f) }
    c.drawPath(p, paint)
    println("canvas.pixel0=" + Integer.toHexString(out.getPixel(0, 0)) + " rect=" + Integer.toHexString(out.getPixel(2, 2)) + " circle=" + Integer.toHexString(out.getPixel(10, 5)))
    val clip = c.clipBounds
    println("canvas.clip=" + clip.left + "," + clip.top + "," + clip.right + "," + clip.bottom)
    println("canvas.save=" + c.save() + " count=" + c.saveCount + " restore=" + c.restore())
    c.scale(2f, 2f)
    val mv1 = FloatArray(9); c.matrix.getValues(mv1)
    println("canvas.matrix.scale=" + mv1[0] + "," + mv1[4])
    c.restore()
    c.save()
    c.translate(3f, 4f)
    val mv2 = FloatArray(9); c.matrix.getValues(mv2)
    println("canvas.matrix.translate=" + mv2[2] + "," + mv2[5])
    c.restore()

    // ColorFilter / Shader / PorterDuff
    val pd = android.graphics.PorterDuffColorFilter(android.graphics.Color.RED, android.graphics.PorterDuff.Mode.SRC_IN)
    paint.colorFilter = pd
    println("paint.colorFilter=" + (paint.colorFilter != null))
    val matrix = android.graphics.ColorMatrix()
    matrix.setSaturation(0.5f)
    val cmf = android.graphics.ColorMatrixColorFilter(matrix)
    println("cmf=" + (cmf != null))
    println("color.matrix=" + java.util.Arrays.toString(matrix.array))

    // Paint metrics & text
    val tp = android.graphics.Paint().apply { textSize = 20f }
    println("paint.ascent=" + (tp.ascent() < 0f) + " descent=" + (tp.descent() >= 0f))
    println("paint.fontSpacing=" + (tp.fontSpacing > 0f) + " measure=" + (tp.measureText("abcd") > 0f))
    tp.color = 0xFF112233.toInt()
    println("paint.alpha=" + tp.alpha + " rgb=" + Integer.toHexString(tp.color))
    tp.alpha = 128
    println("paint.alphaSet=" + tp.alpha + " color=" + Integer.toHexString(tp.color))

    // Xfermode / BlendMode
    val xf = android.graphics.PorterDuffXfermode(android.graphics.PorterDuff.Mode.MULTIPLY)
    println("xfer=" + (xf != null))

    // Region
    val reg = android.graphics.Region()
    reg.set(0, 0, 10, 10)
    println("region.empty=" + reg.isEmpty + " contains=" + reg.contains(5, 5) + " bounds=" + reg.bounds)
    reg.union(android.graphics.Rect(20, 20, 30, 30))
    println("region.unionBounds=" + reg.bounds)

    // Matrix extras
    val m = android.graphics.Matrix()
    m.setRotate(90f)
    val pts = floatArrayOf(1f, 0f)
    m.mapPoints(pts)
    println("matrix.rotate=" + java.lang.Math.round(pts[0]) + "," + java.lang.Math.round(pts[1]))
    val inv = android.graphics.Matrix()
    println("matrix.invert=" + m.invert(inv) + " identity=" + m.isIdentity)
    val r = android.graphics.RectF(0f, 0f, 10f, 20f)
    val m2 = android.graphics.Matrix().apply { setScale(2f, 2f) }
    m2.mapRect(r)
    println("matrix.mapRect=" + r.left + "," + r.top + "," + r.right + "," + r.bottom)

    // Shader kinds
    println("sweep=" + (android.graphics.SweepGradient(0f, 0f, intArrayOf(1, 2), null) != null))
    println("linear=" + (android.graphics.LinearGradient(0f, 0f, 1f, 1f, intArrayOf(1, 2), null, android.graphics.Shader.TileMode.CLAMP) != null))
    println("radial=" + (android.graphics.RadialGradient(0f, 0f, 5f, intArrayOf(1, 2), null, android.graphics.Shader.TileMode.CLAMP) != null))
    println("END")
}
