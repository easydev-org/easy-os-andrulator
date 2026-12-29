package android.content.res

import android.util.DisplayMetrics
import android.util.TypedValue

/** Global caches shared across Theme instances: resource style bags and
 * framework->app attribute aliases are immutable per APK. */
private val styleAttrsCache: HashMap<Int, HashMap<Int, TypedValue>> = HashMap()
private val styleOwnCache: HashMap<Int, HashMap<Int, TypedValue>> = HashMap()
private val applyStyleCache: HashMap<Long, HashMap<Int, TypedValue>> = HashMap()
private val attrAliasCache: HashMap<Int, Int> = HashMap()
/** Resolved theme attribute values keyed by the identity of an immutable
 * theme attr map (copy-on-write: every theme mutation installs a new map). */
private var nextThemeId: Int = 1
/** Interns immutable theme attr maps by content: contexts cloned with the
 * same style chain share one themeId so TypedArray/TypedValue caches hit. */
private val themeIntern: HashMap<HashMap<Int, TypedValue>, Int> = HashMap()
private val resolvedByTheme: HashMap<Int, HashMap<Int, TypedValue?>> = HashMap()
private val rawByTheme: HashMap<Int, HashMap<String, String>> = HashMap()
private fun internThemeId(m: HashMap<Int, TypedValue>): Int {
    val existing = themeIntern[m]
    if (existing != null) return existing
    val id = nextThemeId++
    if (themeIntern.size < 4096) themeIntern[m] = id
    return id
}
private fun frameworkAttrAliasFor(res: Resources, attr: Int): Int {
    val c = attrAliasCache[attr]
    if (c != null) return c
    val nm = try { res.nativeGetEntryName(attr) } catch (e: Throwable) { "" }
    var appAttr = 0
    if (nm.isNotEmpty()) appAttr = try { res.nativeFindIdentifier("attr", nm) } catch (e: Throwable) { 0 }
    attrAliasCache[attr] = appAttr
    return appAttr
}
@JvmField internal val MISSING_TV = TypedValue().also { it.type = -1 }
@JvmField internal val EMPTY_STYLE_MAP = HashMap<Int, TypedValue>()

/** Real resource access backed by the APK's resources.arsc (host hooks). */
open class Resources {
    private val assetsRef: android.content.res.AssetManager = android.content.res.AssetManager()
    private val metrics: DisplayMetrics = DisplayMetrics().also {
        it.densityDpi = android.util.DisplayInfo.densityDpi()
        it.density = it.densityDpi / 160.0f
        it.scaledDensity = it.density
        it.widthPixels = android.util.DisplayInfo.width()
        it.heightPixels = android.util.DisplayInfo.height()
        it.xdpi = it.densityDpi.toFloat()
        it.ydpi = it.densityDpi.toFloat()
    }
    private val config: Configuration = Configuration()
    fun getSystem(): Resources = getSystemResources()
    external fun nativeGetString(id: Int): String
    external fun nativeGetQuantityString(id: Int, quantity: Int): String
    external fun nativeGetColor(id: Int): Int
    external fun nativeResolve(id: Int): Array<Any?>
    external fun nativeResolveType(id: Int): Int
    external fun nativeResolveData(id: Int): Int
    external fun nativeResolveString(id: Int): String
    external fun nativeRawString(idx: Int): String
    external fun nativeBagParent(id: Int): Int
    external fun nativeBagItems(id: Int): IntArray
    external fun nativeGetTypeName(id: Int): String
    external fun nativeGetEntryName(id: Int): String
    external fun nativeFindIdentifier(type: String, name: String): Int
    external fun nativeGetFile(id: Int): ByteArray?
    external fun nativeGetThemeResId(): Int

    fun getString(id: Int): String = nativeGetString(id)
    fun getColor(id: Int): Int = nativeGetColor(id)
    fun getAssets(): android.content.res.AssetManager = assetsRef
    fun updateConfiguration(config: Configuration?, metrics: android.util.DisplayMetrics?) {
        if (config != null) { this.config.densityDpi = config.densityDpi; this.config.screenWidthDp = config.screenWidthDp; this.config.screenHeightDp = config.screenHeightDp; this.config.smallestScreenWidthDp = config.smallestScreenWidthDp; this.config.fontScale = config.fontScale }
    }
    fun getString(id: Int, vararg args: Any?): String = formatString(nativeGetString(id), args)
    private fun formatString(fmt: String, args: Array<out Any?>): String {
        val b = StringBuilder(); var i = 0; var nextArg = 0
        while (i < fmt.length) {
            val c = fmt[i]
            if (c == '%' && i + 1 < fmt.length) {
                var j = i + 1
                if (fmt[j] == '%') { b.append('%'); i = j + 1; continue }
                if (fmt[j] == 'n') { b.append('\n'); i = j + 1; continue }
                val specStart = j
                // positional argument index: %1$s
                var explicitIdx = -1
                var k = j
                while (k < fmt.length && fmt[k].isDigit()) k++
                if (k > j && k < fmt.length && fmt[k] == '$') {
                    explicitIdx = fmt.substring(j, k).toIntOrNull()?.minus(1) ?: -1
                    j = k + 1
                }
                var left = false; var zero = false; var plus = false; var space = false
                while (j < fmt.length) {
                    when (fmt[j]) {
                        '-' -> { left = true; j++ }
                        '0' -> { zero = true; j++ }
                        '+' -> { plus = true; j++ }
                        ' ' -> { space = true; j++ }
                        '#', ',', '(' -> { j++ }
                        else -> { break }
                    }
                }
                var width = 0
                while (j < fmt.length && fmt[j].isDigit()) { width = width * 10 + (fmt[j] - '0'); j++ }
                var prec = -1
                if (j < fmt.length && fmt[j] == '.') {
                    j++; prec = 0
                    while (j < fmt.length && fmt[j].isDigit()) { prec = prec * 10 + (fmt[j] - '0'); j++ }
                }
                while (j < fmt.length && (fmt[j] == 'l' || fmt[j] == 't' || fmt[j] == 'T')) j++
                if (j >= fmt.length) { b.append(fmt.substring(specStart - 1)); break }
                val conv = fmt[j]; j++
                val ai = if (explicitIdx >= 0) explicitIdx else { val a = nextArg; nextArg++; a }
                val arg = if (ai >= 0 && ai < args.size) args[ai] else null
                var out: String = when (conv) {
                    's', 'S' -> arg?.toString() ?: "null"
                    'd' -> ((arg as? Number)?.toLong() ?: arg?.toString()?.trim()?.toLongOrNull() ?: 0L).toString()
                    'x', 'X' -> { val v = (arg as? Number)?.toLong() ?: 0L; val h = java.lang.Long.toHexString(v); if (conv == 'X') h.uppercase() else h }
                    'o' -> java.lang.Long.toOctalString((arg as? Number)?.toLong() ?: 0L)
                    'f' -> { val d = (arg as? Number)?.toDouble() ?: 0.0; val p = if (prec >= 0) prec else 6; fmtFixed(d, p) }
                    'b', 'B' -> (arg?.let { if (it is Boolean) it else true } ?: false).toString()
                    'c', 'C' -> arg?.toString() ?: ""
                    else -> "%" + fmt.substring(specStart, j)
                }
                if (prec >= 0 && (conv == 's' || conv == 'S') && out.length > prec) out = out.substring(0, prec)
                if (conv == 'S') out = out.uppercase()
                if (conv == 'd' && arg is Number && arg.toLong() >= 0) {
                    if (plus) out = "+" + out else if (space) out = " " + out
                }
                if (conv == 'f' && (arg as? Number)?.toDouble()?.let { it >= 0.0 && !it.isNaN() } == true) {
                    if (plus) out = "+" + out else if (space) out = " " + out
                }
                if (width > out.length) {
                    val pad = width - out.length
                    out = if (left) out + " ".repeat(pad) else if (zero && conv in "dxXof") "0".repeat(pad) + out else " ".repeat(pad) + out
                }
                b.append(out); i = j
            } else { b.append(c); i++ }
        }
        return b.toString()
    }
    private fun fmtFixed(d: Double, p: Int): String {
        // Minimal fixed-point formatting (avoids relying on Locale-aware APIs).
        val neg = d < 0.0
        val a = if (neg) -d else d
        val scale = Math.pow(10.0, p.toDouble())
        val scaled = Math.round(a * scale)
        val ip = scaled / scale.toLong()
        val fp = scaled % scale.toLong()
        val fs = fp.toString().padStart(p, '0')
        return (if (neg) "-" else "") + ip.toString() + (if (p > 0) "." + fs else "")
    }
    fun getDisplayMetrics(): DisplayMetrics = metrics
    fun getConfiguration(): Configuration = config
    fun getColor(id: Int, theme: Theme?): Int = resolveColor(id, theme)
    fun getColorStateList(id: Int, theme: Theme?): ColorStateList {
        val tn = try { nativeGetTypeName(id) } catch (e: Throwable) { "" }
        if (tn == "color") {
            val csl = colorStateListFromXml(id, theme)
            if (csl != null) return csl
        }
        return ColorStateList(intArrayOf(resolveColor(id, theme)))
    }
    /** Parse a color selector XML resource into a ColorStateList. */
    fun colorStateListFromXml(id: Int, theme: Theme?): ColorStateList? {
        val raw = try { nativeInflateXml(id) } catch (e: Throwable) { null } ?: return null
        if (raw.isEmpty()) return null
        val root = try { android.view.LayoutInflater(null).parseLayoutTree(raw) } catch (e: Throwable) { null } ?: return null
        if (root.name != "selector" && root.name != "color") return null
        val specs = ArrayList<IntArray>()
        val cols = ArrayList<Int>()
        fun resolveVal(v: String?): Int {
            if (v == null || v.isEmpty()) return 0
            if (v.startsWith("#")) { val c = parseColor(v); return c ?: 0 }
            if (v.startsWith("@")) {
                val rid = v.substring(1).toLongOrNull()?.toInt() ?: return 0
                return resolveColor(rid, theme)
            }
            if (v.startsWith("?")) {
                val rid = v.substring(1).toLongOrNull()?.toInt() ?: return 0
                val tv = theme?.resolveAttrValue(rid) ?: return 0
                if (tv.type in 0x1c..0x1f) return tv.data
                if (tv.type == 1 && tv.data != 0) return resolveColor(tv.data, theme)
                return 0
            }
            return parseColor(v) ?: 0
        }
        if (root.name == "color") {
            val c = resolveVal(root.named["color"] ?: root.named["value"] ?: root.named["@color"])
            return if (c != 0) ColorStateList.valueOf(c) else null
        }
        for (child in root.children) {
            if (child.name != "item") continue
            var colStr: String? = null
            var defaultColor = false
            val stateList = ArrayList<Int>()
            for ((k, v) in child.named) {
                if (k == "color") colStr = v
                else if (k.startsWith("state_")) {
                    val stId = try { nativeFindIdentifier("attr", k) } catch (e: Throwable) { 0 }
                    if (stId != 0) {
                        val on = v == "true" || v == "1" || v == "-1"
                        stateList.add(if (on) stId else -stId)
                    }
                }
            }
            if (colStr == null) continue
            val c = resolveVal(colStr)
            if (stateList.isEmpty()) { if (cols.isEmpty()) { cols.add(c); specs.add(IntArray(0)) }; defaultColor = true }
            else { cols.add(c); specs.add(stateList.toIntArray()) }
            if (defaultColor) { /* first default wins */ }
        }
        if (cols.isEmpty()) return null
        return ColorStateList(cols.toIntArray(), specs.toTypedArray())
    }
    fun getDrawable(i: Int): android.graphics.drawable.Drawable? = getDrawable(i, null)
    fun getDrawable(i: Int, theme: Theme?): android.graphics.drawable.Drawable? {
        var id = i
        // Follow resource references (aliases) to the concrete drawable entry.
        val t0 = try { nativeResolveType(id) } catch (e: Throwable) { 0 }
        if (t0 == 1) {
            val tn0 = nativeGetTypeName(id)
            if (tn0 == "drawable" || tn0 == "mipmap") {
                val d = nativeResolveData(id)
                if (d != 0) id = d
            }
        }
        val type = nativeGetTypeName(id)
        val entry = nativeGetEntryName(id)
        // A color resource loaded through getDrawable() yields a ColorDrawable
        // (Android Resources.loadDrawable handles TYPE_COLOR).
        if (type == "color") {
            val c = try { getColor(id, theme) } catch (e: Throwable) { 0 }
            return android.graphics.drawable.ColorDrawable(c)
        }
        if (type == "drawable" || type == "mipmap") {
            val raw = try { nativeInflateXml(id) } catch (e: Throwable) { null }
            if (raw != null && raw.length > 0) {
                val root = raw.substringBefore('\n').split('\u0001').getOrNull(1) ?: ""
                return when (root) {
                    "vector" -> { val vd = android.graphics.drawable.VectorDrawable(); vd.sourceResId = id; vd }
                    "layer-list", "level-list" -> { buildLayerList(raw) }
                    "shape" -> buildShapeFromRaw(raw)
                    "ripple" -> android.graphics.drawable.RippleDrawable()
                    "selector", "animated-selector" -> buildStateList(raw)
                    "transition" -> buildTransitionDrawable(raw)
                    "inset" -> android.graphics.drawable.InsetDrawable()
                    "scale" -> android.graphics.drawable.ScaleDrawable()
                    "rotate" -> android.graphics.drawable.RotateDrawable()
                    "clip" -> android.graphics.drawable.ClipDrawable()
                    "adaptive-icon" -> android.graphics.drawable.Drawable()
                    "animation-list" -> android.graphics.drawable.Drawable()
                    "" -> android.graphics.drawable.Drawable()
                    else -> android.graphics.drawable.Drawable()
                }
            }
            // Not a text/binary XML drawable: try to decode it as an image
            // (PNG) via BitmapFactory.
            val file = try { nativeGetFile(id) } catch (e: Throwable) { null }
            if (file != null && file.size >= 8 && (file[0].toInt() and 0xff) == 0x89 && (file[1].toInt() and 0xff) == 0x50) {
                val bm = try { android.graphics.BitmapFactory.decodeByteArray(file, 0, file.size) } catch (e: Throwable) { null }
                if (bm != null) return android.graphics.drawable.BitmapDrawable(this, bm)
            }
            return android.graphics.drawable.Drawable()
        }
        return null
    }
    /** Parse one line's attribute map ("k=v\u0002k=v" with a "\u0004<type>" suffix). */
    private fun lineAttrs(parts: List<String>): HashMap<String, String> {
        val out = HashMap<String, String>()
        if (parts.size < 3) return out
        for (kv in parts[2].split('\u0002')) {
            val eq = kv.indexOf('=')
            if (eq <= 0) continue
            var v = kv.substring(eq + 1)
            val sep = v.lastIndexOf('\u0004')
            if (sep >= 0) v = v.substring(0, sep)
            out[parts[0].let { kv.substring(0, eq) }] = v
        }
        return out
    }
    private fun dimenAttr(attrs: HashMap<String, String>, name: String): Int {
        val s = attrs[name] ?: return 0
        val m = getDisplayMetrics()
        val d = m.density
        val iv = s.toIntOrNull()
        if (iv != null) {
            val unit = iv and 0xf
            val radix = (iv shr 4) and 3
            val mant = (iv and -256).toFloat()
            val v = mant / (256.0f * (1 shl (8 * radix)))
            return when (unit) {
                1 -> (v * d).toInt()
                2 -> (v * m.scaledDensity).toInt()
                3 -> (v * m.xdpi / 72f).toInt()
                4 -> (v * m.xdpi).toInt()
                5 -> (v * m.xdpi / 25.4f).toInt()
                else -> v.toInt()
            }
        }
        return when {
            s.endsWith("dp") || s.endsWith("dip") -> (s.dropLast(2).toFloatOrNull()?.times(d) ?: 0f).toInt()
            s.endsWith("sp") -> (s.dropLast(2).toFloatOrNull()?.times(m.scaledDensity) ?: 0f).toInt()
            s.endsWith("px") -> s.dropLast(2).toFloatOrNull()?.toInt() ?: 0
            else -> s.toFloatOrNull()?.toInt() ?: 0
        }
    }
    private fun parseColorAttr(v: String?): Int? {
        if (v == null) return null
        if (v.startsWith("#")) return parseColor(v)
        val id = if (v.startsWith("@")) v.substring(1).toIntOrNull() ?: 0 else v.toIntOrNull() ?: 0
        if (id == 0) return null
        return try { getColor(id, null) } catch (e: Throwable) { null }
    }
    private fun buildLayerList(raw: String): android.graphics.drawable.LayerDrawable {
        val ld = android.graphics.drawable.LayerDrawable()
        // Parse the line-based tree: <item> children at depth 1, each may have
        // a nested drawable element at depth 2, per-item insets/size and an
        // android:id attribute.
        val lines = raw.split('\n')
        var itemIndex = -1
        var itemAttrs: HashMap<String, String> = HashMap()
        for (line in lines) {
            val parts = line.split('\u0001')
            if (parts.size < 2) continue
            val depth = parts[0].toIntOrNull() ?: -1
            val name = parts[1]
            val attrs = lineAttrs(parts)
            if (depth == 1 && name == "item") {
                itemIndex = ld.getNumberOfLayers()
                itemAttrs = attrs
                val idv = attrs["\u0040id"] ?: attrs["16842960"] ?: ""
                val id = if (idv.startsWith("@")) idv.substring(1).toIntOrNull() ?: 0 else idv.toIntOrNull() ?: 0
                ld.addLayer(android.graphics.drawable.ColorDrawable(), id)
                val l = dimenAttr(attrs, "\u0040left") ; val t = dimenAttr(attrs, "\u0040top")
                val r = dimenAttr(attrs, "\u0040right"); val b = dimenAttr(attrs, "\u0040bottom")
                if (l != 0 || t != 0 || r != 0 || b != 0) ld.setLayerInset(itemIndex, l, t, r, b)
                val sw = dimenAttr(attrs, "\u0040width"); val sh = dimenAttr(attrs, "\u0040height")
                if (sw != 0 || sh != 0) ld.setLayerSize(itemIndex, if (sw != 0) sw else -1, if (sh != 0) sh else -1)
                val grav = attrs["\u0040gravity"]?.toIntOrNull() ?: 0
                if (grav != 0) ld.setLayerGravity(itemIndex, grav)
            } else if (depth == 2 && itemIndex >= 0) {
                val child: android.graphics.drawable.Drawable = when (name) {
                    "shape" -> buildShapeDrawable(attrs)
                    "vector" -> android.graphics.drawable.VectorDrawable()
                    "color" -> android.graphics.drawable.ColorDrawable(parseColorAttr(attrs["\u0040color"]) ?: 0)
                    "inset" -> android.graphics.drawable.InsetDrawable()
                    "bitmap" -> android.graphics.drawable.BitmapDrawable()
                    else -> android.graphics.drawable.ColorDrawable()
                }
                ld.setDrawable(itemIndex, child)
            }
        }
        return ld
    }
    /** Parse a <transition> drawable: two <item android:drawable="@drawable/..."/> layers. */
    private fun buildTransitionDrawable(raw: String): android.graphics.drawable.TransitionDrawable {
        val layers = ArrayList<android.graphics.drawable.Drawable?>()
        for (line in raw.split('\n')) {
            val parts = line.split('\u0001')
            if (parts.size < 2) continue
            val depth = parts[0].toIntOrNull() ?: -1
            if (depth != 1 || parts[1] != "item") continue
            val attrs = lineAttrs(parts)
            val dref = attrs["\u0040drawable"]
            var d: android.graphics.drawable.Drawable? = null
            if (dref != null) {
                val rid = if (dref.startsWith("@")) dref.substring(1).toIntOrNull() ?: 0 else dref.toIntOrNull() ?: 0
                if (rid != 0) d = getDrawable(rid, null)
            }
            layers.add(d ?: android.graphics.drawable.ColorDrawable())
        }
        return android.graphics.drawable.TransitionDrawable(layers.toTypedArray<android.graphics.drawable.Drawable?>())
    }
    /** Parse a <selector> into a StateListDrawable (items -> state sets + drawables). */
    private fun buildStateList(raw: String): android.graphics.drawable.StateListDrawable {
        val sd = android.graphics.drawable.StateListDrawable()
        val lines = raw.split('\n')
        for (line in lines) {
            val parts = line.split('\u0001')
            if (parts.size < 2) continue
            val depth = parts[0].toIntOrNull() ?: -1
            if (depth != 1 || parts[1] != "item") continue
            val attrs = lineAttrs(parts)
            val state = ArrayList<Int>()
            for (k in attrs.keys) {
                if (!k.startsWith("@state_")) continue
                val name = k.substring("@state_".length)
                val id = when (name) {
                    "pressed" -> 16842919; "focused" -> 16842908; "selected" -> 16842913
                    "enabled" -> 16842910; "checked" -> 16842912; "activated" -> 16842924
                    "hovered" -> 16842911; "window_focused" -> 16842909; "disabled" -> -16842910
                    "checkable" -> 16842911; else -> 0
                }
                if (id != 0) {
                    val v = attrs[k] ?: "true"
                    if (v == "false" || v == "0") state.add(-id) else state.add(id)
                }
            }
            val dref = attrs["\u0040drawable"]
            val cref = attrs["\u0040color"]
            var d: android.graphics.drawable.Drawable? = null
            if (dref != null) {
                val rid = if (dref.startsWith("@")) dref.substring(1).toIntOrNull() ?: 0 else dref.toIntOrNull() ?: 0
                if (rid != 0) {
                    val t = try { nativeResolveType(rid) } catch (e: Throwable) { 0 }
                    val tn = try { nativeGetTypeName(rid) } catch (e: Throwable) { "" }
                    if (t == 1 && tn == "drawable") {
                        val target = nativeResolveData(rid)
                        if (target != 0 && target != rid) d = getDrawable(target, null)
                    } else d = getDrawable(rid, null)
                }
            }
            if (d == null && cref != null) {
                val c = parseColorAttr(cref)
                if (c != null) d = android.graphics.drawable.ColorDrawable(c)
            }
            if (d != null) sd.addState(state.toIntArray(), d)
        }
        return sd
    }
    /** Build a GradientDrawable from a <shape> XML document: root attrs plus
     *  child elements (<size>, <solid>, <corners>, <stroke>, <gradient>). */
    private fun buildShapeFromRaw(raw: String): android.graphics.drawable.GradientDrawable {
        val gd = android.graphics.drawable.GradientDrawable()
        val lines = raw.split('\n')
        val rootAttrs = lineAttrs(lines.firstOrNull()?.split('\u0001') ?: listOf("0", "shape", ""))
        val shape = rootAttrs["\u0040shape"]?.toIntOrNull() ?: 0
        gd.setShape(shape)
        for (line in lines) {
            val parts = line.split('\u0001')
            if (parts.size < 2) continue
            val name = parts[1]
            val attrs = lineAttrs(parts)
            when (name) {
                "size" -> {
                    val w = dimenAttr(attrs, "\u0040width"); val h = dimenAttr(attrs, "\u0040height")
                    if (w > 0 || h > 0) gd.setSize(w, h)
                }
                "solid" -> { val c = parseColorAttr(attrs["\u0040color"]); if (c != null) gd.setColor(c) }
                "corners" -> { val r = dimenAttr(attrs, "\u0040radius"); if (r > 0) gd.setCornerRadius(r.toFloat()) }
                "stroke" -> {
                    val w = dimenAttr(attrs, "\u0040width"); val c = parseColorAttr(attrs["\u0040color"])
                    if (w > 0 && c != null) gd.setStroke(w, c)
                }
            }
        }
        return gd
    }
    /** Build a GradientDrawable from a <shape> element's attributes (size/color/solid). */
    private fun buildShapeDrawable(attrs: HashMap<String, String>): android.graphics.drawable.GradientDrawable {
        val gd = android.graphics.drawable.GradientDrawable()
        val sw = dimenAttr(attrs, "\u0040width"); val sh = dimenAttr(attrs, "\u0040height")
        if (sw > 0 || sh > 0) gd.setSize(sw, sh)
        val col = parseColorAttr(attrs["\u0040color"])
        if (col != null) gd.setColor(col)
        val shape = attrs["\u0040shape"]?.toIntOrNull() ?: 0
        gd.setShape(shape)
        return gd
    }
    private fun bytesContains(b: ByteArray, s: String): Boolean {
        val pat = s.toByteArray()
        var i = 0
        while (i + pat.size <= b.size) {
            var ok = true
            var j = 0
            while (j < pat.size) { if (b[i + j] != pat[j]) { ok = false; break }; j++ }
            if (ok) return true
            i++
        }
        return false
    }
    fun resolveColor(id: Int, theme: Theme?): Int {
        var curId = id
        var type = nativeResolveType(curId)
        var data = nativeResolveData(curId)
        var depth = 0
        while (depth < 24) {
            if (type == 1 && data != 0) {
                // resource reference (@color/alias): follow the chain
                curId = data
                type = nativeResolveType(curId)
                data = nativeResolveData(curId)
                depth++
                continue
            }
            if (type == 2 && data != 0) {
                // ?attr/... resolved through the theme
                val tv = theme?.resolveAttrValue(data)
                if (tv == null) return 0
                type = tv.type; data = tv.data
                depth++
                continue
            }
            break
        }
        if (type in 0x1c..0x1f) return data
        if (type == 3) {
            val s = nativeResolveString(curId)
            val c = parseColor(s); if (c != null) return c
        }
        return 0
    }
    private fun parseColor(s: String): Int? {
        if (s.startsWith("#")) {
            val h = s.substring(1)
            return when (h.length) {
                6 -> (0xFF000000.toInt()) or h.toInt(16)
                8 -> h.toLong(16).toInt()
                3 -> {
                    val r = h[0].toString().toInt(16) * 17; val g = h[1].toString().toInt(16) * 17; val b = h[2].toString().toInt(16) * 17
                    (0xFF000000.toInt()) or (r shl 16) or (g shl 8) or b
                }
                else -> null
            }
        }
        return null
    }
    fun getDimension(id: Int): Float = resolveDimension(id, null)
    fun getDimensionPixelSize(id: Int): Int = resolveDimension(id, null).toInt()
    fun getDimensionPixelOffset(id: Int): Int = resolveDimension(id, null).toInt()
    fun resolveDimension(id: Int, theme: Theme?): Float {
        var type = nativeResolveType(id)
        val data = nativeResolveData(id)
        if (type == 2) { val tv = theme?.resolveAttrValue(data); if (tv != null) { type = tv.type; return typedToFloat(tv.type, tv.data, tv.data) } }
        return typedToFloat(type, data, data)
    }
    private fun typedToFloat(type: Int, data: Int, _raw: Int): Float {
        return when (type) {
            5 -> complexToDimension(data)
            4 -> java.lang.Float.intBitsToFloat(data)
            0x10, 0x11 -> data.toFloat()
            0x12 -> if (data != 0) 1f else 0f
            else -> data.toFloat()
        }
    }
    private fun complexToDimension(data: Int): Float {
        val unit = data and 0xf
        val radix = (data shr 4) and 3
        val mantissa = (data and -256).toFloat()
        val radixMult = when (radix) {
            0 -> 1.0f / 256.0f
            1 -> 1.0f / 32768.0f
            2 -> 1.0f / 8388608.0f
            else -> 1.0f / 2147483648.0f
        }
        val v = mantissa * radixMult
        return when (unit) {
            0 -> v
            1 -> v * metrics.density
            2 -> v * metrics.scaledDensity
            3 -> v * metrics.xdpi * (1.0f / 72)
            4 -> v * metrics.xdpi
            5 -> v * metrics.xdpi * (1.0f / 25.4f)
            else -> v
        }
    }
    internal fun complexDimensionPx(data: Int): Float = complexToDimension(data)
    internal fun resolveComplexDimension(data: Int): Float = complexToDimension(data)
    fun getBoolean(id: Int): Boolean = nativeResolveData(id) != 0
    fun getInteger(id: Int): Int = nativeResolveData(id)
    fun getText(id: Int): CharSequence = nativeGetString(id)
    fun getQuantityString(id: Int, quantity: Int): String = nativeGetQuantityString(id, quantity)
    fun getQuantityString(id: Int, quantity: Int, vararg args: Any?): String = formatString(nativeGetQuantityString(id, quantity), args)
    fun getQuantityText(id: Int, quantity: Int): CharSequence = nativeGetQuantityString(id, quantity)
    fun getStringArray(id: Int): Array<String> {
        // Array resources: nativeResolve(id) -> [type, data, string]; for an
        // array the bag id is in data and nativeBagItems returns [attr, type, data] triples.
        val r = nativeResolve(id)
        val ty = (r.getOrNull(0) as? Int) ?: 0
        var data = (r.getOrNull(1) as? Int) ?: 0
        // Array resources are bags (no scalar value entry): bag id is the
        // resource id itself; nativeBagItems(id) returns [attr, type, data].
        var items = nativeBagItems(data)
        if (items.isEmpty() && data != id) {
            data = id
            items = nativeBagItems(data)
        }
        if (items.isEmpty()) {
            // Follow a reference alias to the real array resource.
            var cur = id
            var hops = 0
            while (hops < 8) {
                val t = nativeResolveType(cur); val d = nativeResolveData(cur)
                if (t == 1 && d != 0 && d != cur) {
                    cur = d
                    val bi = nativeBagItems(cur)
                    if (bi.isNotEmpty()) { items = bi; break }
                } else break
                hops++
            }
        }
        if (items.isEmpty()) return emptyArray()
        val out = ArrayList<String>()
        var k = 0
        while (k + 2 < items.size) {
            var t = items[k + 1]; var d = items[k + 2]
            var hops = 0
            var byRef = false
            // Array items are often references to string resources (type 1):
            // follow the reference chain to the concrete string.
            while (t == 1 && d != 0 && hops < 16) {
                val nt = nativeResolveType(d)
                val nd = nativeResolveData(d)
                if (nt == 0) break
                byRef = true
                if (nt == 3) { t = 3; break }
                t = nt; d = nd; hops++
            }
            if (t == 3) out.add(if (byRef) nativeResolveString(d) else nativeRawString(d))
            else if (t == 0x10 || t == 0x11) out.add(d.toString())
            k += 3
        }
        return out.toTypedArray()
    }
    fun getTextArray(id: Int): Array<CharSequence> = getStringArray(id).map { it as CharSequence }.toTypedArray()
    fun getIdentifier(name: String, defType: String?, defPackage: String?): Int = nativeFindIdentifier(defType ?: "", name)
    fun getResourceName(resid: Int): String {
        val t = nativeGetTypeName(resid); val e = nativeGetEntryName(resid)
        return if (t.isEmpty()) "" else "app.hello:$t/$e"
    }
    fun getResourcePackageName(resid: Int): String = "app.hello"
    fun getResourceTypeName(resid: Int): String = nativeGetTypeName(resid)
    fun getResourceEntryName(resid: Int): String = nativeGetEntryName(resid)
    fun obtainTypedArray(id: Int): TypedArray {
        val ta = TypedArray()
        ta.initArray(id)
        return ta
    }
    fun obtainAttributes(set: android.util.AttributeSet?, attrs: IntArray): TypedArray {
        val ta = TypedArray()
        val th = set as? android.content.res.XmlResourceParserImpl
        ta.initAttrSet(android.content.res.Resources.Theme(this), set, attrs)
        return ta
    }
    fun openRawResource(id: Int): java.io.InputStream? {
        val b = nativeGetFile(id) ?: return null
        return java.io.ByteArrayInputStream(b)
    }
    fun getLayout(layoutId: Int): XmlResourceParser = getXml(layoutId)
    fun getXml(resId: Int): XmlResourceParser {
        val p = XmlResourceParserImpl()
        p.open(this, resId)
        return p
    }
    external fun nativeInflateXml(resId: Int): String?
    fun newTheme(): Theme = Theme(this)
    fun getValue(id: Int, outValue: android.util.TypedValue, resolveRefs: Boolean) {
        outValue.type = nativeResolveType(id)
        outValue.data = nativeResolveData(id)
        outValue.string = nativeResolveString(id)
        outValue.resourceId = id
    }
    fun getValue(id: Int, outValue: android.util.TypedValue) { getValue(id, outValue, true) }

    /** A resolved resource value. */
    class Value(val type: Int, val data: Int, val string: String?) {
        var resourceId: Int = 0
    }

    /** Resolve an attribute in a theme (used by Theme/TypedArray). */
    open class Theme(val res: Resources) {
        fun getResources(): Resources = res
        /** Immutable after construction (copy-on-write on every mutation). */
        private var attrs: HashMap<Int, TypedValue> = HashMap()
        private val styles = ArrayList<Int>()
        var appliedStyle: Int = 0
        /** Cache identity: themes cloned via setTo() share the same immutable
         * attrs map (copy-on-write), so TypedArray results can be shared too. */
        var themeId: Int = nextThemeId++
            private set
        private var resolvedMap: HashMap<Int, TypedValue?> = HashMap()
        private var rawMap: HashMap<String, String> = HashMap()
        private var typedThemeCache: HashMap<Any, Array<Any?>> = HashMap()
        private fun bindAttrs(next: HashMap<Int, TypedValue>) {
            attrs = next
            // Any theme mutation (applyStyle/setTo) gets a fresh content-interned
            // themeId; resolved/raw caches are shared per themeId.
            val id = internThemeId(next)
            themeId = id
            resolvedMap = resolvedByTheme.getOrPut(id) { HashMap() }
            rawMap = rawByTheme.getOrPut(id) { HashMap() }
            typedThemeCache = HashMap()
        }
        private fun invalidateCache() { typedThemeCache.clear() }
        constructor() : this(Resources())
        init {
            resolvedByTheme[themeId] = resolvedMap
            rawByTheme[themeId] = rawMap
        }

        fun setTo(other: Theme) {
            bindAttrs(other.attrs)
            styles.clear(); styles.addAll(other.styles)
            appliedStyle = other.appliedStyle
            invalidateCache()
        }
        /** Android Theme.applyStyle(resid, force): force=true lets the style
         * chain override existing attributes; force=false only fills attrs
         * not already present (overlay semantics). */
        fun applyStyle(style: Int, force: Boolean) {
            if (style == 0) return
            if (force) { applyStyle(style); return }
            styles.add(style)
            appliedStyle = style
            applyStyleIfMissingInternal(style)
        }
        private var rebaseCount: Int = 0
        /** Android Theme.rebase(): re-anchors the theme on its base (no-op here). */
        fun rebase() { rebaseCount++ }
        fun getRebaseCount(): Int = rebaseCount
        fun applyStyle(style: Int) {
            if (style == 0) return
            styles.add(style)
            appliedStyle = style
            // Android mergeStyle(style, top=true): the style's own items
            // override existing attrs; parent-chain items only fill gaps.
            // Cache the result by (immutable attrs map identity, style):
            // ContextThemeWrappers cloned via setTo() apply the same styles.
            val key = (themeId.toLong() shl 32) or (style.toLong() and 0xffffffffL)
            val cached = applyStyleCache[key]
            if (cached != null) {
                bindAttrs(cached)
                invalidateCache()
                return
            }
            // Android mergeStyle(style, top=true): the style's own items
            // override existing attrs; parent-chain items only fill gaps.
            val next = HashMap(attrs)
            mergeStyleInto(next, style, 0)
            if (applyStyleCache.size < 2048) applyStyleCache[key] = next
            bindAttrs(next)
            invalidateCache()
        }
        /** Fill attributes not already present from a fallback/inherited style. */
        fun applyStyleIfMissing(style: Int) { applyStyleIfMissingInternal(style) }
        /** Fill attributes not already present from another theme. */
        fun applyThemeIfMissing(other: Theme) {
            var changed = false
            for (k in other.attrs.keys) if (!attrs.containsKey(k)) { changed = true; break }
            if (changed) {
                val next = HashMap(attrs)
                for ((k, v) in other.attrs) if (!next.containsKey(k)) next[k] = v
                bindAttrs(next)
                invalidateCache()
            }
        }
        private fun applyStyleIfMissingInternal(style: Int) {
            if (style == 0) return
            val merged = collectStyleAttrs(style)
            var changed = false
            for (k in merged.keys) if (!attrs.containsKey(k)) { changed = true; break }
            if (changed) {
                val next = HashMap(attrs)
                for ((k, v) in merged) if (!next.containsKey(k)) next[k] = v
                bindAttrs(next)
            }
            invalidateCache()
        }
        private fun mergeStyle(style: Int, top: Boolean, depth: Int) {
            if (style == 0 || depth > 80) return
            val parent = res.nativeBagParent(style)
            val items = res.nativeBagItems(style)
            // first apply this style's own items (top-level overrides parents)
            var i = 0
            while (i + 2 < items.size) {
                val attr = items[i]; val type = items[i + 1]; val data = items[i + 2]
                if (top || !attrs.containsKey(attr)) {
                    val tv = TypedValue(); tv.type = type; tv.data = data; tv.resourceId = 0
                    if (type == 1) tv.resourceId = data
                    attrs.put(attr, tv)
                    // Framework style items (e.g. windowActionBar/windowNoTitle
                    // from Theme.Material.*) also satisfy an app-defined attr of
                    // the same name (AppCompat's compatibility attrs); AppCompat
                    // checks its own attr id via hasValue.
                    if (attr < 0x02000000) {
                        val appAttr = frameworkAttrAlias(attr)
                        // An "(attribute) appAttr" value is an alias from the
                        // framework attr to the app attr; mapping the key would
                        // create a self-reference that shadows the real app attr.
                        val selfAlias = type == 2 && data == appAttr
                        if (appAttr != 0 && appAttr != attr && !selfAlias) {
                            if (top || !attrs.containsKey(appAttr)) attrs.put(appAttr, tv)
                        }
                    }
                }
                i += 3
            }
            if (parent != 0) mergeStyle(parent, false, depth + 1)
        }
        /**
         * Resolve a theme attribute value, optionally following resource
         * references (@string/...) and attribute references (?attr/...).
         * This mirrors AssetManager/Theme.resolveAttribute with resolveRefs.
         */
        private fun resolveValue(raw: TypedValue, out: TypedValue, resolveRefs: Boolean, depth: Int) {
            var type = raw.type
            var data = raw.data
            var resid = raw.resourceId
            var str = raw.string?.toString()
            var cur = raw
            var d = depth
            while (resolveRefs && d < 40) {
                if (type == 1 && data != 0) {
                    val id = data
                    val nt = res.nativeResolveType(id)
                    val nd = res.nativeResolveData(id)
                    if (nt == 0) break
                    type = nt; data = nd; resid = id
                    str = if (nt == 3) res.nativeResolveString(id) else null
                    d++
                    continue
                }
                if (type == 2 && data != 0) {
                    val next = attrs[data]
                    if (next == null) break
                    cur = next
                    type = cur.type; data = cur.data; resid = cur.resourceId; str = cur.string?.toString()
                    d++
                    continue
                }
                break
            }
            // A style-bag string item stores the raw string-pool index in
            // `data`; expose the actual string so TypedArray.getString works
            // (e.g. android:viewInflaterClass -> MaterialComponentsViewInflater).
            if (type == 3 && str == null) {
                str = try { res.nativeRawString(data) } catch (e: Throwable) { null }
            }
            out.type = type; out.data = data; out.resourceId = resid
            out.string = str
        }
        fun resolveAttribute(id: Int, outValue: TypedValue, resolveRefs: Boolean): Boolean {
            val tv = attrs.get(id) ?: return false
            resolveValue(tv, outValue, resolveRefs, 0)
            return true
        }
        internal fun resolveRawString(raw: String): String {
            val c = rawMap[raw]
            if (c != null) return c
            val v = resolveRawStringUncached(raw)
            if (rawMap.size < 4096) rawMap[raw] = v
            return v
        }
        private fun resolveRawStringUncached(raw: String): String {
            if (raw.startsWith("@")) {
                val id = raw.substring(1).toIntOrNull() ?: return ""
                val r = res
                val tn = try { r.nativeGetTypeName(id) } catch (e: Throwable) { "" }
                if (tn == "id") return id.toString()
                val t = try { r.nativeResolveType(id) } catch (e: Throwable) { 0 }
                val d = try { r.nativeResolveData(id) } catch (e: Throwable) { 0 }
                if (t == 2) {
                    val tv = try { resolveAttrValue(id) } catch (e: Throwable) { null }
                    if (tv != null) {
                        if (tv.type == 3) return (tv.string ?: "").toString()
                        if (tv.type in 0x1c..0x1f) return "#" + tv.data.toUInt().toString(16).padStart(8, '0')
                        return tv.data.toString()
                    }
                    return ""
                }
                if (id >= 0x01000000 && id < 0x02000000) {
                    if (t == 3) return try { r.nativeResolveString(id) } catch (e: Throwable) { "" }
                    if (t in 0x1c..0x1f) return "#" + d.toUInt().toString(16).padStart(8, '0')
                    return id.toString()
                }
                if (t == 3) return try { r.nativeResolveString(id) } catch (e: Throwable) { "" }
                if (t in 0x1c..0x1f) return "#" + d.toUInt().toString(16).padStart(8, '0')
                if (t == 1 && d == 0) return id.toString()
                if (t == 1 && r.nativeGetTypeName(id) == "id") return d.toString()
                return d.toString()
            }
            if (raw.startsWith("?")) {
                val id = raw.substring(1).toIntOrNull() ?: return ""
                val tv = try { resolveAttrValue(id) } catch (e: Throwable) { null }
                if (tv != null) {
                    if (tv.type == 3) return (tv.string ?: "").toString()
                    if (tv.type in 0x1c..0x1f) return "#" + tv.data.toUInt().toString(16).padStart(8, '0')
                    return tv.data.toString()
                }
                return ""
            }
            return raw
        }
        internal fun resolveRaw(raw: TypedValue): TypedValue {
            val out = TypedValue()
            resolveValue(raw, out, true, 0)
            return out
        }
        fun resolveAttrValue(attr: Int): TypedValue? {
            val cached = resolvedMap[attr]
            if (cached != null) return if (cached === MISSING_TV) null else cached
            val tv = attrs[attr]
            val res: TypedValue? = if (tv == null) frameworkAttrDefault(attr) else {
                val out = TypedValue()
                resolveValue(tv, out, true, 0)
                out
            }
            if (res != null) {
                resolvedMap[attr] = res
                return res
            }
            resolvedMap[attr] = MISSING_TV
            return null
        }
        /**
         * Defaults for Android framework theme attributes (android.R.attr.*)
         * that the app's own resource table cannot define because the framework
         * package is not bundled. Only consulted when the attribute is absent
         * from the applied style chain.
         */
        private fun frameworkAttrAlias(attr: Int): Int = frameworkAttrAliasFor(res, attr)
        private fun frameworkAttrDefault(attr: Int): TypedValue? {
            // Style-valued framework attributes: point at themselves so the
            // value is a valid non-zero resource reference (ThemeEnforcement
            // requires getResourceId(...) != -1; applying the framework style
            // later yields an empty attr set since the framework package is not
            // bundled).
            when (attr) {
                0x01010034, 0x01010035, // textAppearance / textAppearanceInverse
                0x01010036, 0x01010038 -> { // textColorPrimary / textColorSecondary
                    val out = TypedValue(); out.type = 1; out.data = attr; out.resourceId = attr
                    return out
                }
            }
            val v = when (attr) {
                0x01010451, 0x01010452 -> 0x00000000 // statusBarColor / navigationBarColor
                0x01010054 -> 0xFFFFFFFF.toInt()     // windowBackground
                0x01010433, 0x01010434, 0x01010435 -> 0xFF3F51B5.toInt() // colorPrimary/Dark/Accent
                0x01010031 -> 0xFFFFFFFF.toInt()     // colorBackground
                else -> return null
            }
            val out = TypedValue(); out.type = 0x1d; out.data = v
            return out
        }
        fun getAttributeValue(attr: Int): TypedValue? {
            val tv = attrs.get(attr) ?: return null
            val out = TypedValue()
            resolveValue(tv, out, true, 0)
            return out
        }
        fun obtainStyledAttributes(attrs: IntArray): TypedArray {
            val ta = TypedArray()
            ta.initTheme(this, attrs)
            return ta
        }
        fun obtainStyledAttributes(set: android.util.AttributeSet?, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): TypedArray {
            val ta = TypedArray()
            ta.initAttrSet(this, set, attrs, defStyleAttr, defStyleRes)
            return ta
        }
        private val mergedStyleCache: HashMap<Long, HashMap<Int, TypedValue>> = HashMap()
        internal fun collectMergedStyles(xs: Int, defStyleAttr: Int, defStyleRes: Int): HashMap<Int, TypedValue> {
            val key = (xs.toLong() shl 40) or ((defStyleAttr.toLong() and 0xfffff) shl 20) or (defStyleRes.toLong() and 0xfffff)
            val c = mergedStyleCache[key]
            if (c != null) return c
            val styled = HashMap<Int, TypedValue>()
            if (xs != 0) styled.putAll(collectStyleAttrs(xs))
            if (defStyleAttr != 0) {
                val ds = resolveStyleAttr(defStyleAttr)
                if (ds != 0) {
                    val m = collectStyleAttrs(ds)
                    for ((k, v) in m) if (!styled.containsKey(k)) styled[k] = v
                }
            }
            if (defStyleRes != 0) {
                val m = collectStyleAttrs(defStyleRes)
                for ((k, v) in m) if (!styled.containsKey(k)) styled[k] = v
            }
            if (mergedStyleCache.size < 1024) mergedStyleCache[key] = styled
            return styled
        }
        /** The style bag's own items only (no parent chain), cached. */
        internal fun collectStyleOwnAttrs(style: Int): HashMap<Int, TypedValue> {
            val cached = styleOwnCache[style]
            if (cached != null) return cached
            val m = HashMap<Int, TypedValue>()
            val items = res.nativeBagItems(style)
            var i = 0
            while (i + 2 < items.size) {
                val attr = items[i]; val type = items[i + 1]; val data = items[i + 2]
                val tv = TypedValue(); tv.type = type; tv.data = data
                if (type == 1) tv.resourceId = data
                m[attr] = tv
                if (attr < 0x02000000) {
                    val appAttr = frameworkAttrAliasFor(res, attr)
                    val selfAlias = type == 2 && data == appAttr
                    if (appAttr != 0 && appAttr != attr && !selfAlias && !m.containsKey(appAttr)) m[appAttr] = tv
                }
                i += 3
            }
            if (styleOwnCache.size < 2048) styleOwnCache[style] = m
            return m
        }
        /** Merge a style (and its parent chain) into a fresh attr map (first wins). */
        internal fun collectStyleAttrs(style: Int): HashMap<Int, TypedValue> {
            val cached = styleAttrsCache[style]
            if (cached != null) return cached
            val m = HashMap<Int, TypedValue>()
            mergeStyleInto(m, style, 0)
            if (styleAttrsCache.size < 2048) styleAttrsCache[style] = m
            return m
        }

        private fun mergeStyleInto(target: HashMap<Int, TypedValue>, style: Int, depth: Int) {
            if (style == 0 || depth > 80) return
            val parent = res.nativeBagParent(style)
            val items = res.nativeBagItems(style)
            var i = 0
            while (i + 2 < items.size) {
                val attr = items[i]; val type = items[i + 1]; val data = items[i + 2]
                if (!target.containsKey(attr)) {
                    val tv = TypedValue(); tv.type = type; tv.data = data
                    if (type == 1) tv.resourceId = data
                    target[attr] = tv
                    // Framework style items also satisfy an app-defined attr of
                    // the same name (AppCompat compatibility attrs), exactly as
                    // Theme.mergeStyle does.
                    if (attr < 0x02000000) {
                        val appAttr = frameworkAttrAliasFor(res, attr)
                        val selfAlias = type == 2 && data == appAttr
                        if (appAttr != 0 && appAttr != attr && !selfAlias && !target.containsKey(appAttr)) target[appAttr] = tv
                    }
                }
                i += 3
            }
            if (parent != 0) mergeStyleInto(target, parent, depth + 1)
        }
        /** Resolve a defStyleAttr attribute to its style resource id (0 if none). */
        internal fun resolveStyleAttr(attr: Int): Int {
            if (attr == 0) return 0
            val tv = resolveAttrValue(attr) ?: return 0
            if (tv.type == 1 && tv.data != 0) return tv.data
            return 0
        }
        fun obtainStyledAttributes(style: Int, attrs: IntArray): TypedArray {
            val ta = TypedArray()
            ta.initTheme(this, attrs)
            return ta
        }
        fun obtainStyledAttributes(attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): TypedArray {
            val ta = TypedArray()
            ta.initTheme(this, attrs)
            return ta
        }
        fun obtainStyledAttributes(style: Int, attrs: IntArray, defStyleAttr: Int, defStyleRes: Int): TypedArray {
            val ta = TypedArray()
            ta.initTheme(this, attrs)
            return ta
        }
        fun obtainStyledAttributes(set: android.util.AttributeSet?, attrs: IntArray): TypedArray {
            val ta = TypedArray()
            ta.initAttrSet(this, set, attrs)
            return ta
        }
        fun resolveAttribute(attr: Int, tv: TypedValue, resolveRefs: Boolean, defaultValue: TypedValue): Boolean {
            if (resolveAttribute(attr, tv, resolveRefs)) return true
            tv.type = defaultValue.type; tv.data = defaultValue.data; tv.string = defaultValue.string
            tv.resourceId = defaultValue.resourceId
            return false
        }
        fun hasAttribute(attr: Int): Boolean = attrs.containsKey(attr)
        internal fun typedThemeCacheGet(attrs: IntArray): Array<Any?>? = typedThemeCache[attrs]
        internal fun typedThemeCachePut(attrs: IntArray, v: Array<Any?>) {
            if (typedThemeCache.size < 512) typedThemeCache[attrs] = v
        }
    }
}

class Configuration {
    constructor() { }
    constructor(other: Configuration) {
        densityDpi = other.densityDpi; screenWidthDp = other.screenWidthDp; screenHeightDp = other.screenHeightDp
        smallestScreenWidthDp = other.smallestScreenWidthDp; fontScale = other.fontScale
        fontWeightAdjustment = other.fontWeightAdjustment; orientation = other.orientation
        uiMode = other.uiMode; screenLayout = other.screenLayout; keyboardHidden = other.keyboardHidden
        hardKeyboardHidden = other.hardKeyboardHidden; locales = other.locales; localeValue = other.localeValue
    }
    private var localeValue: java.util.Locale? = java.util.Locale.getDefault()
    fun getLocale(): java.util.Locale? = localeValue
    var densityDpi: Int = android.util.DisplayInfo.densityDpi()
    var screenWidthDp: Int = (android.util.DisplayInfo.width() * 160 / android.util.DisplayInfo.densityDpi().coerceAtLeast(1))
    var screenHeightDp: Int = (android.util.DisplayInfo.height() * 160 / android.util.DisplayInfo.densityDpi().coerceAtLeast(1))
    var smallestScreenWidthDp: Int = (minOf(android.util.DisplayInfo.width(), android.util.DisplayInfo.height()) * 160 / android.util.DisplayInfo.densityDpi().coerceAtLeast(1))
    var fontScale: Float = 1.0f
    var fontWeightAdjustment: Int = 0
    var orientation: Int = 1
    var uiMode: Int = 0x11 // UI_MODE_TYPE_NORMAL | UI_MODE_NIGHT_NO
    var screenLayout: Int = 0
    var keyboardHidden: Int = 0
    var hardKeyboardHidden: Int = 0
    var locales: Any? = null
    private var layoutDirectionValue: Int = 0
    fun getLayoutDirection(): Int = layoutDirectionValue
    fun diff(delta: Configuration?): Int {
        if (delta == null) return 0
        var changed = 0
        if (densityDpi != delta.densityDpi) changed = changed or 0x1000
        if (screenWidthDp != delta.screenWidthDp || screenHeightDp != delta.screenHeightDp || smallestScreenWidthDp != delta.smallestScreenWidthDp) changed = changed or 0x400
        if (fontScale != delta.fontScale) changed = changed or 0x40000000
        if (orientation != delta.orientation) changed = changed or 0x80
        if (uiMode != delta.uiMode) changed = changed or 0x200
        if (keyboardHidden != delta.keyboardHidden) changed = changed or 0x20
        if (hardKeyboardHidden != delta.hardKeyboardHidden) changed = changed or 0x10
        if (screenLayout != delta.screenLayout) changed = changed or 0x100
        return changed
    }
    fun setLayoutDirection(locale: java.util.Locale?) { layoutDirectionValue = if (locale != null && locale.getLanguage() in listOf("ar", "he", "fa", "ur")) 1 else 0 }
    fun setTo(other: Configuration) {
        densityDpi = other.densityDpi; screenWidthDp = other.screenWidthDp; screenHeightDp = other.screenHeightDp
        smallestScreenWidthDp = other.smallestScreenWidthDp; fontScale = other.fontScale
        fontWeightAdjustment = other.fontWeightAdjustment; orientation = other.orientation
        uiMode = other.uiMode; screenLayout = other.screenLayout; keyboardHidden = other.keyboardHidden
        hardKeyboardHidden = other.hardKeyboardHidden; locales = other.locales; localeValue = other.localeValue
    }
    fun updateFrom(other: Configuration): Int { setTo(other); return 0 }
    fun getLocales(): android.os.LocaleList = (locales as? android.os.LocaleList) ?: android.os.LocaleList.getDefault()
    fun setLocales(l: android.os.LocaleList?) { locales = l; if (l != null && l.size() > 0) localeValue = l.get(0) }
    fun setLocale(l: java.util.Locale?) { localeValue = l }
    companion object {
        const val ORIENTATION_PORTRAIT: Int = 1
        const val ORIENTATION_LANDSCAPE: Int = 2
    }
}

private var systemResources: Resources? = null
private fun getSystemResources(): Resources { var r = systemResources; if (r == null) { r = Resources(); systemResources = r }; return r }

/** A resolved set of attribute values (obtainStyledAttributes). */
class TypedArray {
    @JvmField var length: Int = 0
    fun getResources(): Resources = resRef ?: Resources()
    fun getChangingConfigurations(): Int = changingConfigurations
    fun getType(index: Int): Int = if (index in types.indices) types[index] else 0
    fun getFraction(index: Int, base: Int, pbase: Int, defValue: Float): Float {
        if (!hasValue(index)) return defValue
        if (types[index] == android.util.TypedValue.TYPE_FRACTION) return android.util.TypedValue.complexToFraction(datas[index], base.toFloat(), pbase.toFloat())
        return defValue
    }
    fun length(): Int = length
    @JvmField var changingConfigurations: Int = 0
    @JvmField var attrIds: IntArray = IntArray(0)
    @JvmField var types: IntArray = IntArray(0)
    @JvmField var datas: IntArray = IntArray(0)
    @JvmField var strings: Array<String?> = arrayOfNulls(0)
    @JvmField var resourceIds: IntArray = IntArray(0)
    @JvmField var values: Array<TypedValue?> = arrayOfNulls(0)
    @JvmField var resRef: Resources? = null
    @JvmField var themeRef: Resources.Theme? = null

    internal fun initArray(id: Int) {
        // typed array resource (array of values)
        val r = Resources()
        val items = r.nativeBagItems(id)
        val n = items.size / 3
        length = n
        attrIds = IntArray(n); types = IntArray(n); datas = IntArray(n); strings = arrayOfNulls(n); resourceIds = IntArray(n)
        values = arrayOfNulls(n)
        var i = 0
        while (i < n) {
            attrIds[i] = items[i * 3]
            types[i] = items[i * 3 + 1]
            datas[i] = items[i * 3 + 2]
            i++
        }
        resRef = r
    }
    internal fun adopt(theme: Resources.Theme, attrs: IntArray, cached: Array<Any?>) {
        resRef = theme.res; themeRef = theme
        attrIds = attrs
        length = attrs.size
        @Suppress("UNCHECKED_CAST")
        types = cached[0] as IntArray
        @Suppress("UNCHECKED_CAST")
        datas = cached[1] as IntArray
        @Suppress("UNCHECKED_CAST")
        strings = cached[2] as Array<String?>
        @Suppress("UNCHECKED_CAST")
        resourceIds = cached[3] as IntArray
        @Suppress("UNCHECKED_CAST")
        values = cached[4] as Array<TypedValue?>
    }
    internal fun snapshot(): Array<Any?> = arrayOf(types, datas, strings, resourceIds, values)
    internal fun initTheme(theme: Resources.Theme, attrs: IntArray) {
        val cached = theme.typedThemeCacheGet(attrs)
        if (cached != null) { adopt(theme, attrs, cached); return }
        resRef = theme.res; themeRef = theme
        attrIds = attrs
        val n = attrs.size
        length = n
        types = IntArray(n); datas = IntArray(n); strings = arrayOfNulls(n); resourceIds = IntArray(n); values = arrayOfNulls(n)
        for (i in 0 until n) {
            val tv = theme.resolveAttrValue(attrs[i])
            if (tv != null) {
                types[i] = tv.type; datas[i] = tv.data; resourceIds[i] = tv.resourceId; strings[i] = tv.string?.toString()
                values[i] = tv
            } else {
                types[i] = 0; datas[i] = 0
            }
        }
        theme.typedThemeCachePut(attrs, snapshot())
    }
    internal fun initAttrSet(theme: Resources.Theme, set: Any?, attrs: IntArray, defStyleAttr: Int = 0, defStyleRes: Int = 0) {
        // Cache identity: an AttributeSetImpl is created fresh for each view
        // inflation, but its underlying LayoutNode tree is shared (layout tree
        // cache), so key by the node to reuse resolved TypedArrays across
        // repeated inflations of the same layout.
        // Cache identity: an AttributeSetImpl is created fresh for each view
        // inflation, but its underlying LayoutNode tree is shared (layout tree
        // cache), so store resolved TypedArrays on the node and reuse them
        // across repeated inflations of the same layout.
        val nodeKey: android.view.LayoutNode? = if (set is android.view.AttributeSetImpl) set.node else null
        if (nodeKey != null) {
            val cached = nodeKey.getTypedArrayCache(theme.themeId, attrs, defStyleAttr, defStyleRes)
            if (cached != null) { adopt(theme, attrs, cached); return }
        }
        resRef = theme.res; themeRef = theme
        attrIds = attrs
        val n = attrs.size
        length = n
        types = IntArray(n); datas = IntArray(n); strings = arrayOfNulls(n); resourceIds = IntArray(n); values = arrayOfNulls(n)
        // 1) explicit attributes from the XML AttributeSet
        if (set is android.view.AttributeSetImpl) {
            for (i in 0 until n) {
                val a = set.getAttr(attrs[i])
                if (a != null) {
                    val tv = TypedValue()
                    if (a.type == 1) { tv.type = 1; tv.data = a.data; tv.resourceId = a.data }
                    else { tv.type = a.type; tv.data = a.data }
                    if (a.type == 3) tv.string = a.string
                    types[i] = tv.type; datas[i] = tv.data; resourceIds[i] = tv.resourceId; strings[i] = a.string
                    values[i] = tv
                    if (a.type == 2) {
                        val t = theme.resolveAttrValue(a.data)
                        if (t != null) { types[i] = t.type; datas[i] = t.data; resourceIds[i] = t.resourceId; values[i] = t }
                    }
                }
            }
        } else if (set is android.content.res.XmlResourceParserImpl) {
            for (i in 0 until n) {
                val a = set.getAttr(attrs[i])
                if (a != null) {
                    val tv = TypedValue()
                    if (a.type == 1) { tv.type = 1; tv.data = a.data; tv.resourceId = a.data }
                    else { tv.type = a.type; tv.data = a.data }
                    if (a.type == 3) tv.string = a.string
                    types[i] = tv.type; datas[i] = tv.data; resourceIds[i] = tv.resourceId; strings[i] = a.string
                    values[i] = tv
                    // attribute reference (?attr) is resolved through the theme
                    if (a.type == 2) {
                        val t = theme.resolveAttrValue(a.data)
                        if (t != null) { types[i] = t.type; datas[i] = t.data; resourceIds[i] = t.resourceId; values[i] = t }
                    }
                }
            }
        }
        // 2) styles: XML android:style attribute, then defStyleAttr, then
        // defStyleRes (each merged with its parent chain, earlier wins).
        val xs = if (set is android.util.AttributeSet) try { set.getStyleAttribute() } catch (e: Throwable) { 0 } else 0
        val styled: HashMap<Int, TypedValue> = if (xs == 0 && defStyleAttr == 0 && defStyleRes == 0) EMPTY_STYLE_MAP else theme.collectMergedStyles(xs, defStyleAttr, defStyleRes)
        if (styled !== EMPTY_STYLE_MAP) {
            for (i in 0 until n) {
                if (types[i] == 0) {
                    val raw = styled[attrs[i]]
                    val tv = if (raw != null) theme.resolveRaw(raw) else theme.resolveAttrValue(attrs[i])
                    if (tv != null) { types[i] = tv.type; datas[i] = tv.data; resourceIds[i] = tv.resourceId; strings[i] = tv.string?.toString(); values[i] = tv }
                }
            }
        } else {
            for (i in 0 until n) {
                if (types[i] == 0) {
                    val tv = theme.resolveAttrValue(attrs[i])
                    if (tv != null) { types[i] = tv.type; datas[i] = tv.data; resourceIds[i] = tv.resourceId; strings[i] = tv.string?.toString(); values[i] = tv }
                }
            }
        }
        if (nodeKey != null) nodeKey.putTypedArrayCache(theme.themeId, attrs, defStyleAttr, defStyleRes, snapshot())
    }
    fun getIndexCount(): Int {
        var c = 0
        for (t in types) if (t != 0) c++
        return c
    }
    fun getIndex(i: Int): Int {
        var c = 0
        for (k in types.indices) if (types[k] != 0) { if (c == i) return k; c++ }
        return -1
    }
    fun hasValue(i: Int): Boolean = i >= 0 && i < types.size && types[i] != 0
    fun getValue(i: Int, outValue: android.util.TypedValue?): Boolean {
        if (!hasValue(i)) return false
        if (outValue != null) {
            outValue.type = types[i]; outValue.data = datas[i]; outValue.resourceId = resourceIds[i]
            outValue.string = strings[i]?.toString()
        }
        return true
    }
    private fun stringAt(i: Int): String? {
        if (!hasValue(i)) return null
        if (types[i] == 3) return strings[i]
        val r = resRef ?: return null
        if (types[i] == 1 && resourceIds[i] != 0) return try { r.getString(resourceIds[i]) } catch (e: Throwable) { null }
        return null
    }
    fun getString(i: Int): String? = stringAt(i)
    fun getText(i: Int): CharSequence? = stringAt(i)
    fun getNonConfigurationString(i: Int, allowed: Int): String? = stringAt(i)
    fun getInt(i: Int, defValue: Int): Int = if (hasValue(i) && types[i] != 1) datas[i] else defValue
    fun getInteger(i: Int, defValue: Int): Int = getInt(i, defValue)
    fun getBoolean(i: Int, defValue: Boolean): Boolean {
        if (!hasValue(i)) return defValue
        val t = types[i]; val d = datas[i]
        if (t == 0x12) return d != 0
        if (t == 1 && d != 0) { val r = resRef; if (r != null) { if (r.nativeResolveType(d) == 0x12) return r.nativeResolveData(d) != 0 } }
        return d != 0
    }
    private fun valueToFloat(i: Int): Float {
        var t = types[i]
        var d = datas[i]
        val r = resRef
        var hops = 0
        // Resolve resource references (@dimen/...) and theme attributes
        // (?attr/...) to the concrete dimension/number before converting.
        while (hops < 16) {
            if (t == 1 && d != 0 && r != null) {
                val nt = try { r.nativeResolveType(d) } catch (e: Throwable) { 0 }
                if (nt == 0 || nt == 1) break
                val nd = try { r.nativeResolveData(d) } catch (e: Throwable) { 0 }
                t = nt; d = nd; hops++; continue
            }
            if (t == 2 && d != 0) {
                val tv = try { themeRef?.resolveAttrValue(d) } catch (e: Throwable) { null }
                if (tv == null) break
                t = tv.type; d = tv.data; hops++; continue
            }
            break
        }
        return when (t) {
            4 -> java.lang.Float.intBitsToFloat(d)
            5 -> dimToFloat(d)
            // Unresolved reference/theme attribute: must not leak the
            // resource id as a pixel dimension.
            1, 2 -> 0f
            else -> d.toFloat()
        }
    }
    fun getFloat(i: Int, defValue: Float): Float {
        if (!hasValue(i)) return defValue
        return valueToFloat(i)
    }
    fun getDimension(i: Int, defValue: Float): Float = if (hasValue(i)) valueToFloat(i) else defValue
    fun getDimensionPixelSize(i: Int, defValue: Int): Int = if (hasValue(i)) Math.round(valueToFloat(i)) else defValue
    fun getDimensionPixelOffset(i: Int, defValue: Int): Int = if (hasValue(i)) valueToFloat(i).toInt() else defValue
    private fun dimToFloat(data: Int): Float {
        val unit = data and 0xf
        val radix = (data shr 4) and 3
        val mantissa = (data and -256).toFloat()
        val radixMult = when (radix) {
            0 -> 1.0f / 256.0f
            1 -> 1.0f / 32768.0f
            2 -> 1.0f / 8388608.0f
            else -> 1.0f / 2147483648.0f
        }
        val v = mantissa * radixMult
        val metrics = resRef?.getDisplayMetrics()
        val density = metrics?.density ?: 1.0f
        return when (unit) {
            0 -> v
            1 -> v * density
            2 -> v * (metrics?.scaledDensity ?: 1.0f)
            3 -> v * (metrics?.xdpi ?: density * 160f) / 72f
            4 -> v * (metrics?.xdpi ?: density * 160f)
            5 -> v * (metrics?.xdpi ?: density * 160f) / 25.4f
            else -> v
        }
    }
    fun getColor(i: Int, defValue: Int): Int {
        if (!hasValue(i)) return defValue
        val t = types[i]; val d = datas[i]
        // @null (reference with data 0) means "not set".
        if (t == 1 && d == 0) return defValue
        val r = resRef
        if (t in 0x1c..0x1f) return d
        if (t == 1 && r != null) return try { r.resolveColor(d, themeRef) } catch (e: Throwable) { defValue }
        if (t == 2 && r != null) { val tv = themeRef?.resolveAttrValue(d); if (tv != null) { if (tv.type in 0x1c..0x1f) return tv.data; if (tv.type == 1 && tv.data != 0) return r.resolveColor(tv.data, themeRef) }; return defValue }
        if (t == 3 && strings[i] != null) { val s = strings[i]!!; if (s.startsWith("#")) return try { if (s.length == 9) s.substring(1).toLong(16).toInt() else (0xFF000000.toInt()) or s.substring(1).toInt(16) } catch (e: Throwable) { defValue } }
        if (t == 0x10 || t == 0x11) return d
        return defValue
    }
    fun getColorStateList(i: Int): ColorStateList? {
        if (!hasValue(i)) return null
        val t = types[i]; val d = datas[i]
        if (t == 1 && d == 0) return null
        if (t == 2) {
            val tv = themeRef?.resolveAttrValue(d) ?: return null
            if (tv.type == 1 && tv.data == 0) return null
            val r = resRef
            if (tv.type == 1 && r != null && tv.data != 0) return r.getColorStateList(tv.data, themeRef)
            if (tv.type in 0x1c..0x1f) return ColorStateList.valueOf(tv.data)
            if (tv.type == 3 && tv.string != null) { val c = parseHex(tv.string.toString()); if (c != null) return ColorStateList.valueOf(c) }
            return null
        }
        if (t == 1) {
            val r = resRef ?: return null
            return try { r.getColorStateList(d, themeRef) } catch (e: Throwable) { null }
        }
        if (t in 0x1c..0x1f) return ColorStateList.valueOf(d)
        if (t == 3 && strings[i] != null) {
            val s = strings[i]!!
            val c = parseHex(s)
            if (c != null) return ColorStateList.valueOf(c)
            if (s.startsWith("res/color/") || s.endsWith(".xml")) {
                val rid = if (i in resourceIds.indices) resourceIds[i] else 0
                if (rid != 0) { val csl = resRef?.colorStateListFromXml(rid, themeRef); if (csl != null) return csl }
            }
        }
        return null
    }
    private fun parseHex(s: String): Int? {
        if (!s.startsWith("#")) return null
        val h = s.substring(1)
        return try { when (h.length) { 6 -> (0xFF000000.toInt()) or h.toInt(16); 8 -> h.toLong(16).toInt(); 3 -> { val r = h[0].toString().toInt(16) * 17; val g = h[1].toString().toInt(16) * 17; val b = h[2].toString().toInt(16) * 17; (0xFF000000.toInt()) or (r shl 16) or (g shl 8) or b }; else -> null } } catch (e: Throwable) { null }
    }
    fun getDrawable(i: Int): android.graphics.drawable.Drawable? {
        if (!hasValue(i)) return null
        val r = resRef ?: return null
        val t = types[i]; val d = datas[i]
        if (t in 0x1c..0x1f) return android.graphics.drawable.ColorDrawable(d)
        if (t == 1 && d != 0) return try { r.getDrawable(d, themeRef) } catch (e: Throwable) { null }
        if (t == 2) {
            val th = themeRef
            if (th != null) {
                val tv = th.resolveAttrValue(d)
                if (tv != null) {
                    if (tv.resourceId != 0) {
                        val g = try { r.getDrawable(tv.resourceId, th) } catch (e: Throwable) { null }
                        if (g != null) return g
                    }
                    if (tv.type in 0x1c..0x1f) return android.graphics.drawable.ColorDrawable(tv.data)
                }
            }
            // Theme attribute pointing at a framework drawable (e.g.
            // android:attr/actionBarItemBackground, selectableItemBackground):
            // the framework package is not bundled, so yield a generic
            // Drawable instead of null (callers dereference the result).
            return android.graphics.drawable.ColorDrawable(0)
        }
        if (t == 0) return android.graphics.drawable.ColorDrawable(0)
        return null
    }
    fun getResourceId(i: Int, defValue: Int): Int {
        if (!hasValue(i)) return defValue
        val r = resourceIds[i]
        if (r != 0) return r
        if (types[i] == 1 && datas[i] != 0) return datas[i]
        return defValue
    }
    fun getLayoutDimension(i: Int, name: String?): Int = if (hasValue(i)) valueToFloat(i).toInt() else -2
    fun getLayoutDimension(i: Int, defValue: Int): Int = if (hasValue(i)) valueToFloat(i).toInt() else defValue
    fun getTextArray(i: Int): Array<CharSequence>? {
        if (!hasValue(i)) return null
        val t = types[i]
        if (t == 1 && resourceIds[i] != 0) {
            val r = resRef
            if (r != null) return try { r.getTextArray(resourceIds[i]) } catch (e: Throwable) { null }
        }
        if (t == 3) return arrayOf(strings[i] ?: "")
        return null
    }
    fun peekValue(i: Int): android.util.TypedValue? = if (hasValue(i)) values[i] else null
    private var recycledValue: Boolean = false
    private var closedValue: Boolean = false
    fun recycle() { recycledValue = true }
    fun close() { closedValue = true }
    fun isRecycled(): Boolean = recycledValue
    fun isClosed(): Boolean = closedValue
}

open class ColorStateList(private val colors: IntArray = IntArray(0), private val states: Array<IntArray>? = null) {
    constructor(stateSpecs: Array<IntArray>?, stateColors: IntArray) : this(stateColors, stateSpecs)
    fun getDefaultColor(): Int = if (colors.isNotEmpty()) colors[0] else 0
    fun getColorForState(stateSet: IntArray?, defaultColor: Int): Int {
        val specs = states
        if (specs == null || specs.isEmpty() || colors.isEmpty()) return getDefaultColor()
        for (i in specs.indices) {
            if (i >= colors.size) break
            if (matches(specs[i], stateSet)) return colors[i]
        }
        return defaultColor
    }
    private fun matches(spec: IntArray, stateSet: IntArray?): Boolean {
        if (stateSet == null) return spec.isEmpty()
        var i = 0
        while (i + 1 < spec.size) {
            val state = spec[i]
            if (state == 0) break
            val want = spec[i + 1] != 0
            var found = false
            var j = 0
            while (j < stateSet.size) {
                val s = stateSet[j]
                if (s == state) { found = true; break }
                // states are compared by positive/negative pairs
                if (s == -state) { found = false; break }
                j++
            }
            if (want != found) return false
            i += 2
        }
        return true
    }
    fun isStateful(): Boolean = colors.size > 1 || (states != null && states.isNotEmpty())
    fun getColors(): IntArray = colors
    fun withAlpha(alpha: Int): ColorStateList {
        val out = IntArray(colors.size)
        for (i in colors.indices) {
            val c = colors[i]
            val a = (c ushr 24) and 0xff
            val na = (a * alpha / 255) and 0xff
            out[i] = (na shl 24) or (c and 0x00ffffff)
        }
        return ColorStateList(out, states)
    }
    companion object {
        @JvmStatic fun valueOf(color: Int): ColorStateList = ColorStateList(intArrayOf(color))
    }
}
interface XmlResourceParser : org.xmlpull.v1.XmlPullParser, android.util.AttributeSet {
    override fun getPositionDescription(): String?
    override fun getAttributeCount(): Int
    override fun getAttributeName(index: Int): String?
    override fun getAttributeNamespace(index: Int): String?
    override fun getAttributeValue(index: Int): String?
    override fun getAttributeValue(namespace: String?, name: String?): String?
}
