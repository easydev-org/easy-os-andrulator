fun main() {
    // SparseArray / SparseIntArray
    val sa = android.util.SparseArray<String>()
    sa.put(5, "five"); sa.put(1, "one"); sa.put(3, "three")
    println("sparse.size=" + sa.size() + " get5=" + sa.get(5) + " get9=" + sa.get(9) + " default=" + sa.get(9, "def"))
    println("sparse.keyAt=" + sa.keyAt(0) + "," + sa.keyAt(1) + "," + sa.keyAt(2) + " indexOfKey=" + sa.indexOfKey(3))
    println("sparse.valueAt=" + sa.valueAt(0) + "," + sa.valueAt(2) + " contains=" + sa.indexOfKey(9))
    sa.remove(3)
    println("sparse.afterRemove=" + sa.size() + " " + sa.get(3, "gone"))
    sa.append(10, "ten")
    println("sparse.append=" + sa.get(10) + " keyAtLast=" + sa.keyAt(sa.size() - 1))
    val sia = android.util.SparseIntArray()
    sia.put(2, 20); sia.put(4, 40)
    println("sparseInt=" + sia.size() + " " + sia.get(2) + " " + sia.get(9, -1) + " keyAt0=" + sia.keyAt(0))

    // ArrayMap
    val am = android.util.ArrayMap<String, Int>()
    am.put("b", 2); am.put("a", 1); am.put("c", 3)
    println("arraymap.size=" + am.size + " get=" + am.get("a") + " contains=" + am.containsKey("b") + " " + am.containsValue(3))
    println("arraymap.keyAt=" + am.keyAt(0) + " valueAt=" + am.valueAt(0))
    am.remove("b")
    println("arraymap.afterRemove=" + am.size + " " + am.keys + " " + am.values)

    // LruCache
    val lru = android.util.LruCache<String, Int>(2)
    lru.put("a", 1); lru.put("b", 2); lru.put("c", 3)
    println("lru.size=" + lru.size() + " a=" + lru.get("a") + " b=" + lru.get("b") + " c=" + lru.get("c"))
    lru.remove("c")
    println("lru.afterRemove=" + lru.size())

    // ContentValues
    val cv = android.content.ContentValues()
    cv.put("name", "widget")
    cv.put("count", 42)
    cv.put("price", 9.5)
    cv.put("flag", true)
    cv.putNull("empty")
    println("cv.size=" + cv.size() + " name=" + cv.getAsString("name") + " count=" + cv.getAsInteger("count") + " long=" + cv.getAsLong("count"))
    println("cv.double=" + cv.getAsDouble("price") + " bool=" + cv.getAsBoolean("flag") + " missing=" + cv.getAsString("nope"))
    println("cv.keys=" + cv.keySet().sorted() + " contains=" + cv.containsKey("name") + " " + cv.containsKey("nope"))
    val cv2 = android.content.ContentValues(cv)
    println("cv.copy=" + cv2.getAsString("name") + " " + cv2.size())
    cv.remove("name")
    println("cv.afterRemove=" + cv.containsKey("name") + " putAll=" + cv2.size())

    // ComponentName
    val cn = android.content.ComponentName("com.example.app", "com.example.app.MainActivity")
    println("cn.pkg=" + cn.packageName + " cls=" + cn.className + " short=" + cn.shortClassName + " flat=" + cn.flattenToString())
    val cn2 = android.content.ComponentName.unflattenFromString(cn.flattenToString())
    println("cn.unflatten=" + cn2?.packageName + "/" + cn2?.className + " equals=" + (cn == cn2))

    // IntentFilter
    val inf = android.content.IntentFilter(android.content.Intent.ACTION_VIEW)
    inf.addCategory(android.content.Intent.CATEGORY_DEFAULT)
    inf.addDataScheme("https")
    inf.addDataAuthority("example.com", null)
    println("filter.action=" + inf.hasAction(android.content.Intent.ACTION_VIEW) + " cat=" + inf.hasCategory(android.content.Intent.CATEGORY_DEFAULT))
    println("filter.countActions=" + inf.countActions() + " schemes=" + inf.countDataSchemes() + " auth=" + inf.countDataAuthorities())

    // Patterns / DateUtils / DateFormat
    println("patterns.web=" + android.util.Patterns.WEB_URL.matcher("https://example.com/a").matches() + " " + android.util.Patterns.WEB_URL.matcher("not a url").matches())
    println("patterns.email=" + android.util.Patterns.EMAIL_ADDRESS.matcher("a@b.co").matches() + " " + android.util.Patterns.EMAIL_ADDRESS.matcher("bad").matches())
    println("date.isToday=" + android.text.format.DateUtils.isToday(System.currentTimeMillis()))
    println("date.format=" + android.text.format.DateFormat.format("yyyy-MM-dd", 0L))

    // Matrix / RectF / Path
    val m = android.graphics.Matrix()
    m.setScale(2f, 3f)
    m.postTranslate(10f, 20f)
    val pts = floatArrayOf(1f, 2f)
    m.mapPoints(pts)
    println("matrix.point=" + pts[0] + "," + pts[1])
    val rf = android.graphics.RectF(1.5f, 2.5f, 5.5f, 8.5f)
    println("rectf=" + rf.width() + " " + rf.height() + " center=" + rf.centerX() + "," + rf.centerY() + " empty=" + rf.isEmpty)
    rf.inset(0.5f, 0.5f)
    println("rectf.inset=" + rf.left + "," + rf.top + "," + rf.right + "," + rf.bottom)
    val path = android.graphics.Path()
    path.moveTo(0f, 0f); path.lineTo(10f, 0f); path.lineTo(10f, 10f); path.close()
    val bounds = android.graphics.RectF()
    path.computeBounds(bounds, true)
    println("path.bounds=" + bounds.left + "," + bounds.top + "," + bounds.right + "," + bounds.bottom + " empty=" + path.isEmpty)

    // Paint / Typeface basics
    val paint = android.graphics.Paint()
    paint.color = 0xFF112233.toInt()
    paint.textSize = 24f
    paint.isAntiAlias = true
    println("paint=" + Integer.toHexString(paint.color) + " size=" + paint.textSize + " aa=" + paint.isAntiAlias + " measure=" + (paint.measureText("hello") > 0f))
    println("typeface.default=" + (android.graphics.Typeface.DEFAULT != null) + " bold=" + (android.graphics.Typeface.DEFAULT_BOLD != null))
    val p2 = android.graphics.Paint(paint)
    println("paint.copy=" + Integer.toHexString(p2.color) + " " + p2.textSize)

    // TypedValue / DisplayMetrics sizing
    val dm = android.util.DisplayMetrics()
    dm.density = 2f; dm.xdpi = 320f; dm.scaledDensity = 2f
    println("dm.px=" + android.util.TypedValue.applyDimension(android.util.TypedValue.COMPLEX_UNIT_DIP, 10f, dm) + " sp=" + android.util.TypedValue.applyDimension(android.util.TypedValue.COMPLEX_UNIT_SP, 10f, dm))

    println("END")
}
