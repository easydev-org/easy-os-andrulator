#!/usr/bin/env python3
"""Apply the hand-written ABI signature/behavior fixes (S1.1-S1.3).

Run once on the framework sources:
  python3 tools/abi/apply_handfix.py            # patch framework sources
The edits are idempotent-ish (skip if marker string already present).
"""
import os, sys
ROOT = "/tmp/localrepo"
FW = os.path.join(ROOT, "tests", "phase0", "framework")

def patch(path, pairs):
    p = os.path.join(FW, path)
    s = open(p).read()
    changed = False
    for old, new in pairs:
        if old not in s:
            print("MISS %s: %r" % (path, old[:70]))
            continue
        if new in s:
            continue
        s = s.replace(old, new, 1)
        changed = True
    if changed:
        open(p, "w").write(s)
        print("patched", path)

# ---------------- Activity.kt ----------------
patch("Activity.kt", [
    ("    fun getActionBar(): Any? = null\n",
     "    fun getActionBar(): android.app.ActionBar? = null\n"),
    ("    fun getIntent(): Intent = intentValue\n",
     "    fun getIntent(): Intent = intentValue\n"
     "    fun getComponentName(): android.content.ComponentName = android.content.ComponentName(packageName, javaClass.name)\n"
     "    fun getTitle(): CharSequence = titleValue\n"
     "    fun getLastNonConfigurationInstance(): Any? = null\n"
     "    fun getCurrentFocus(): View? = windowValue.getCurrentFocus()\n"
     "    fun getParentActivityIntent(): Intent? = null\n"
     "    fun getCallingActivity(): android.content.ComponentName? = null\n"
     "    fun getCallingPackage(): String? = null\n"),
])

# ---------------- Context.kt ----------------
patch("Context.kt", [
    ("    fun getDatabasePath(name: String): Any? = java.io.File(getDatabasePathPath(name))\n",
     "    open fun getDatabasePath(name: String): java.io.File = java.io.File(getDatabasePathPath(name))\n"),
    ("    fun getFilesDir(): Any? = java.io.File(getFilesDirPath())\n"
     "    fun getCacheDir(): Any? = java.io.File(getCacheDirPath())\n",
     "    open fun getFilesDir(): java.io.File = java.io.File(getFilesDirPath())\n"
     "    open fun getCacheDir(): java.io.File = java.io.File(getCacheDirPath())\n"),
    ("    fun getCodeCacheDir(): Any? = java.io.File(getCacheDirPath())\n"
     "    fun getNoBackupFilesDir(): Any? = java.io.File(getFilesDirPath())\n",
     "    open fun getCodeCacheDir(): java.io.File = java.io.File(getCacheDirPath())\n"
     "    open fun getNoBackupFilesDir(): java.io.File = java.io.File(getFilesDirPath())\n"),
    ("    open fun startService(service: Intent): Any? {\n"
     "        val comp = service.getComponent() ?: service.getAction() ?: return null\n",
     "    /** Internal startService implementation (same-process lifecycle + host request). */\n"
     "    open fun startServiceImpl(service: Intent): Any? {\n"
     "        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return null\n"),
    ("        return android.app.ActivityThread.nativeStartService(comp, service.toString())\n"
     "    }\n"
     "    open fun startForegroundService(service: Intent): Any? = startService(service)\n",
     "        return android.app.ActivityThread.nativeStartService(comp, service.toString())\n"
     "    }\n"
     "    /** Android API: returns the concrete ComponentName when known. */\n"
     "    open fun startService(service: Intent): android.content.ComponentName? {\n"
     "        val comp = service.getComponent() ?: service.getAction() ?: return null\n"
     "        val cls = componentClass(comp.flattenToString())\n"
     "        if (cls != null && (cls.startsWith(packageName + \".\") || cls == packageName))\n"
     "            return android.content.ComponentName(packageName, cls)\n"
     "        return android.content.ComponentName(packageName, comp.flattenToString())\n"
     "    }\n"
     "    open fun startForegroundService(service: Intent): android.content.ComponentName? = startService(service)\n"),
    ("        val comp = service.getComponent() ?: service.getAction() ?: return false\n",
     "        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return false\n"),
    ("        val comp = service.getComponent() ?: service.getAction() ?: return false\n"
     "        val cls = componentClass(comp)\n"
     "        val svc = (if (cls != null) findService(cls) else null) ?: (startService(service) as? android.app.Service) ?: return false\n",
     "        val comp = service.getComponent()?.flattenToString() ?: service.getAction() ?: return false\n"
     "        val cls = componentClass(comp)\n"
     "        val svc = (if (cls != null) findService(cls) else null) ?: (startServiceImpl(service) as? android.app.Service) ?: return false\n"),
])

# ---------------- Intent.kt ----------------
patch("Intent.kt", [
    ("    private var componentValue: String? = null\n",
     "    private var componentValue: ComponentName? = null\n"),
    ("    private var dataValue: String? = null\n",
     "    private var dataValue: android.net.Uri? = null\n"),
    ("    constructor(action: String?, component: String?) { actionValue = action; componentValue = component }\n"
     "    constructor(context: Context, cls: Class<*>) {\n"
     "        componentValue = cls.name\n"
     "    }\n",
     "    constructor(action: String?, component: String?) { actionValue = action; componentValue = ComponentName.unflattenFromString(component) }\n"
     "    constructor(context: Context, cls: Class<*>) {\n"
     "        componentValue = ComponentName(context.packageName, cls.name)\n"
     "    }\n"
     "    constructor(other: Intent) {\n"
     "        actionValue = other.actionValue; componentValue = other.componentValue; flagsValue = other.flagsValue\n"
     "        dataValue = other.dataValue; typeValue = other.typeValue; packageValue = other.packageValue\n"
     "        extras.putAll(other.extras); categories.addAll(other.categories)\n"
     "    }\n"
     "    constructor(action: String?, uri: android.net.Uri?) : this(action) { dataValue = uri }\n"
     "    constructor(action: String?, uri: android.net.Uri?, context: Context, cls: Class<*>) : this(action, uri) {\n"
     "        packageValue = context.packageName; componentValue = ComponentName(context.packageName, cls.name)\n"
     "    }\n"),
    ("    fun setComponent(c: String?): Intent { componentValue = c; return this }\n"
     "    fun getComponent(): String? = componentValue\n"
     "    fun setClassName(pkg: String, cls: String): Intent { componentValue = cls; packageValue = pkg; return this }\n"
     "    fun setClassName(context: Context, cls: String): Intent { componentValue = cls; packageValue = context.packageName; return this }\n"
     "    fun setClass(context: Context, cls: Class<*>): Intent { componentValue = cls.name; packageValue = context.packageName; return this }\n",
     "    fun setComponent(c: String?): Intent { componentValue = ComponentName.unflattenFromString(c); return this }\n"
     "    fun setComponent(c: ComponentName?): Intent { componentValue = c; return this }\n"
     "    fun getComponent(): ComponentName? = componentValue\n"
     "    fun setClassName(pkg: String, cls: String): Intent { componentValue = ComponentName(pkg, cls); packageValue = pkg; return this }\n"
     "    fun setClassName(context: Context, cls: String): Intent { componentValue = ComponentName(context.packageName, cls); packageValue = context.packageName; return this }\n"
     "    fun setClass(context: Context, cls: Class<*>): Intent { componentValue = ComponentName(context.packageName, cls.name); packageValue = context.packageName; return this }\n"),
    ("    fun setData(d: String?): Intent { dataValue = d; return this }\n"
     "    fun getData(): String? = dataValue\n",
     "    fun setData(d: android.net.Uri?): Intent { dataValue = d; return this }\n"
     "    fun setDataAndType(d: android.net.Uri?, t: String?): Intent { dataValue = d; typeValue = t; return this }\n"
     "    fun getData(): android.net.Uri? = dataValue\n"
     "    fun getDataString(): String? = dataValue?.toString()\n"),
    ("    fun addCategory(category: String?): Intent { if (category != null) categories.add(category); return this }\n"
     "    fun getCategories(): Array<String>? = if (categories.size == 0) null else categories.toTypedArray()\n",
     "    fun addCategory(category: String?): Intent { if (category != null) categories.add(category); return this }\n"
     "    fun getCategories(): MutableSet<String>? = if (categories.size == 0) null else java.util.LinkedHashSet(categories)\n"
     "    fun getStringArrayExtra(name: String): Array<String>? = null\n"
     "    fun getStringArrayListExtra(name: String): ArrayList<String>? = extras.get(name) as? ArrayList<String>\n"
     "    fun getBundleExtra(name: String): Bundle? = extras.get(name) as? Bundle\n"
     "    fun putStringArrayListExtra(name: String, value: ArrayList<String>?): Intent { extras.put(name, value); return this }\n"
     "    fun putIntegerArrayListExtra(name: String, value: ArrayList<Int>?): Intent { extras.put(name, value); return this }\n"
     "    fun putParcelableArrayListExtra(name: String, value: ArrayList<Any?>?): Intent { extras.put(name, value); return this }\n"
     "    fun getIntArrayExtra(name: String): IntArray? = extras.get(name) as? IntArray\n"
     "    fun getByteArrayExtra(name: String): ByteArray? = extras.get(name) as? ByteArray\n"
     "    fun getIntegerArrayListExtra(name: String): ArrayList<Int>? { val v = extras.get(name); if (v is ArrayList<*>) return v as ArrayList<Int>; return null }\n"
     "    fun filterEquals(other: Intent?): Boolean = other != null && actionValue == other.actionValue && componentValue == other.componentValue && dataValue == other.dataValue && typeValue == other.typeValue\n"
     "    fun filterHashCode(): Int = (actionValue ?: \"\").hashCode()\n"),
    ("    fun removeExtra(name: String) { extras.remove(name) }\n",
     "    fun removeExtra(name: String) { extras.remove(name) }\n"
     "    fun getBooleanArrayExtra(name: String): BooleanArray? = extras.get(name) as? BooleanArray\n"
     "    fun getLongArrayExtra(name: String): LongArray? = extras.get(name) as? LongArray\n"
     "    fun getFloatArrayExtra(name: String): FloatArray? = extras.get(name) as? FloatArray\n"
     "    fun getDoubleArrayExtra(name: String): DoubleArray? = extras.get(name) as? DoubleArray\n"
     "    fun getCharSequenceArrayExtra(name: String): Array<CharSequence?>? = null\n"
     "    fun getParcelableExtra(name: String): Any? = extras.get(name)\n"
     "    fun getSerializableExtra(name: String): java.io.Serializable? = extras.get(name) as? java.io.Serializable\n"
     "    fun putExtra(name: String, value: android.os.Bundle?): Intent { extras.put(name, value); return this }\n"
     "    fun putExtra(name: String, value: Array<String>?): Intent { extras.put(name, value); return this }\n"
     "    fun putExtra(name: String, value: IntArray?): Intent { extras.put(name, value); return this }\n"
     "    fun putExtra(name: String, value: LongArray?): Intent { extras.put(name, value); return this }\n"
     "    fun putExtra(name: String, value: ByteArray?): Intent { extras.put(name, value); return this }\n"
     "    fun putExtra(name: String, value: Parcelable?): Intent { extras.put(name, value); return this }\n"),
    ("        @JvmStatic fun parseUri(uri: String, flags: Int): Intent = Intent(ACTION_VIEW).setData(uri).setFlags(flags)\n",
     "        @JvmStatic fun parseUri(uri: String, flags: Int): Intent = Intent(ACTION_VIEW).setData(android.net.Uri.parse(uri)).setFlags(flags)\n"
     "        @JvmStatic fun createChooser(target: Intent, title: CharSequence?): Intent = Intent(ACTION_CHOOSER).putExtra(EXTRA_INTENT, target).putExtra(EXTRA_TITLE, title)\n"
     "        const val ACTION_CHOOSER = \"android.intent.action.CHOOSER\"\n"
     "        const val EXTRA_INTENT = \"android.intent.extra.INTENT\"\n"
     "        const val EXTRA_TITLE = \"android.intent.extra.TITLE\"\n"),
])

# ---------------- AndroidPm.kt ----------------
patch("AndroidPm.kt", [
    ("    fun getPermissionInfo(perm: String, flags: Int): Any? = null\n",
     "    fun getPermissionInfo(perm: String, flags: Int): PermissionInfo? = null\n"),
    ("    fun getApplicationIcon(packageName: String): Any? = null\n",
     "    fun getApplicationIcon(packageName: String): android.graphics.drawable.Drawable? = null\n"),
    ("    var versionCode: Long = 1\n",
     "    var versionCode: Int = 1\n"
     "    var lastUpdateTime: Long = 0L\n"
     "    var signatures: Array<android.content.pm.Signature>? = null\n"
     "    var reqFeatures: Array<FeatureInfo>? = null\n"),
])
# use getComponent() on Intent in AndroidPm.kt
p = os.path.join(FW, "AndroidPm.kt")
s = open(p).read()
s = s.replace("        val c = intent.getComponent()\n",
              "        val c = intent.getComponent()?.flattenToString()\n")
open(p, "w").write(s)

# ---------------- Graphics.kt ----------------
patch("Graphics.kt", [
    ("    private var mPathEffect: PathEffect? = null\n    private var mXfermode: Any? = null\n",
     "    private var mPathEffect: PathEffect? = null\n    private var mXfermode: Any? = null\n    private var mTextAlign: Align = Align.LEFT\n"),
    ("    open fun setPathEffect(e: PathEffect?) { mPathEffect = e }\n"
     "    open fun setXfermode(x: Any?) { mXfermode = x }\n",
     "    open fun setPathEffect(e: PathEffect?): PathEffect? { val prev = mPathEffect; mPathEffect = e; return prev }\n"
     "    open fun setXfermode(x: android.graphics.Xfermode?): android.graphics.Xfermode? { val prev = mXfermode; mXfermode = x; return prev }\n"
     "    open fun getXfermode(): android.graphics.Xfermode? = mXfermode as? android.graphics.Xfermode\n"
     "    open fun setMaskFilter(mf: MaskFilter?): MaskFilter? { return null }\n"
     "    open fun setTextAlign(a: Align) { mTextAlign = a }\n"
     "    open fun getTextAlign(): Align = mTextAlign\n"
     "    open fun ascent(): Float { refreshMetrics(); return -mAscent }\n"
     "    open fun descent(): Float { refreshMetrics(); return mDescent }\n"
     "    open fun getFontMetrics(): FontMetrics { refreshMetrics(); val fm = FontMetrics(); fm.ascent = mAscent; fm.descent = mDescent; fm.top = mAscent * 1.2f; fm.bottom = mDescent * 1.2f; return fm }\n"
     "    open fun reset() { mColor = 0xFF000000.toInt(); mAlpha = 255; mStrokeWidth = 0f; mStyle = Style.FILL; mPathEffect = null; mXfermode = null; mColorFilter = null; mShader = null }\n"),
    ("    open fun setFontVariationSettings(s: String?) { }\n",
     "    private var mFontVariation: String? = null\n"
     "    open fun setFontVariationSettings(s: String?): Boolean { mFontVariation = s; return s == null || s.isEmpty() || !s.startsWith(\"'\") }\n"
     "    open fun getFontVariationSettings(): String? = mFontVariation\n"
     "    open fun hasGlyph(text: String?): Boolean = !text.isNullOrEmpty()\n"
     "    open fun isElegantTextHeight(): Boolean = false\n"
     "    open fun setTextLocales(l: android.os.LocaleList?) { }\n"
     "    open fun getTextLocales(): android.os.LocaleList = android.os.LocaleList.getDefault()\n"),
    ("    fun getOetf(): Any? = null\n    fun getEotf(): Any? = null\n",
     "    fun getOetf(): java.util.function.DoubleUnaryOperator? = null\n    fun getEotf(): java.util.function.DoubleUnaryOperator? = null\n"),
    ("class BitmapConfig { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }",
     "class BitmapConfig { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }"),
    ("enum class BitmapConfig { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }\nclass Bitmap {\n    var widthValue: Int = 0\n    var heightValue: Int = 0\n    var configValue: BitmapConfig = BitmapConfig.ARGB_8888\n    val pixels: IntArray\n    constructor(w: Int, h: Int, cfg: BitmapConfig) {\n        widthValue = w; heightValue = h; configValue = cfg\n        pixels = IntArray(w * h)\n    }\n    fun getWidth(): Int = widthValue\n    fun getHeight(): Int = heightValue\n    fun getConfig(): BitmapConfig = configValue\n",
     "enum class BitmapConfig { ARGB_8888, RGB_565, ARGB_4444, ALPHA_8, RGBA_F16, HARDWARE }\nclass Bitmap {\n    var widthValue: Int = 0\n    var heightValue: Int = 0\n    var configValue: Config = Config.ARGB_8888\n    val pixels: IntArray\n    constructor(w: Int, h: Int, cfg: Config) {\n        widthValue = w; heightValue = h; configValue = cfg\n        pixels = IntArray(w * h)\n    }\n    fun getWidth(): Int = widthValue\n    fun getHeight(): Int = heightValue\n    fun getConfig(): Config = configValue\n"),
    ("    fun copy(cfg: BitmapConfig, mutable: Boolean): Bitmap = Bitmap(widthValue, heightValue, cfg)\n",
     "    fun copy(cfg: Config, mutable: Boolean): Bitmap = Bitmap(widthValue, heightValue, cfg)\n"),
    ("        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int): Bitmap = Bitmap(w, h, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int, m: Matrix?, filter: Boolean): Bitmap = Bitmap(w, h, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(colors: IntArray, width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, BitmapConfig.ARGB_8888)\n"
     "        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, BitmapConfig.ARGB_8888)\n",
     "        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, config)\n"
     "        @JvmStatic fun createBitmap(width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, config)\n"
     "        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int): Bitmap = Bitmap(w, h, src.configValue)\n"
     "        @JvmStatic fun createBitmap(src: Bitmap, x: Int, y: Int, w: Int, h: Int, m: Matrix?, filter: Boolean): Bitmap = Bitmap(w, h, src.configValue)\n"
     "        @JvmStatic fun createBitmap(colors: IntArray, width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, config)\n"
     "        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config): Bitmap = Bitmap(width, height, config)\n"
     "        @JvmStatic fun createBitmap(metrics: android.util.DisplayMetrics?, width: Int, height: Int, config: Config, hasAlpha: Boolean, colorSpace: ColorSpace?): Bitmap = Bitmap(width, height, config)\n"),
    ("    fun getPosTan(distance: Float, pos: FloatArray?, tan: FloatArray?) { if (pos != null) { pos[0] = distance; pos[1] = 0f }; if (tan != null) { tan[0] = 1f; tan[1] = 0f } }\n",
     "    fun getPosTan(distance: Float, pos: FloatArray?, tan: FloatArray?): Boolean { if (pos != null) { pos[0] = distance; pos[1] = 0f }; if (tan != null) { tan[0] = 1f; tan[1] = 0f }; return true }\n"),
    ("class Outline {\n    var alphaValue: Float = 1f\n    fun setAlpha(a: Float) { alphaValue = a }\n    fun getAlpha(): Float = alphaValue\n    fun setRoundRect(l: Int, t: Int, r: Int, b: Int, radius: Float) { }\n    fun setRoundRect(r: Rect, radius: Float) { }\n    fun setOval(l: Int, t: Int, r: Int, b: Int) { }\n    fun setRect(l: Int, t: Int, r: Int, b: Int) { }\n    fun setPath(path: Path) { }\n    fun set(other: Outline) { }\n    fun canClip(): Boolean = false\n    fun isEmpty(): Boolean = true\n}\n",
     "class Outline {\n    var alphaValue: Float = 1f\n    var radiusValue: Float = 0f\n    var rectValue: Rect? = null\n    var pathValue: Path? = null\n    var roundValue: Boolean = false\n    fun setAlpha(a: Float) { alphaValue = a }\n    fun getAlpha(): Float = alphaValue\n    fun setRoundRect(l: Int, t: Int, r: Int, b: Int, radius: Float) { rectValue = Rect(l, t, r, b); radiusValue = radius; roundValue = true; pathValue = null }\n    fun setRoundRect(r: Rect, radius: Float) { rectValue = Rect(r); radiusValue = radius; roundValue = true; pathValue = null }\n    fun setOval(l: Int, t: Int, r: Int, b: Int) { rectValue = Rect(l, t, r, b); radiusValue = -1f; roundValue = false; pathValue = null }\n    fun setRect(l: Int, t: Int, r: Int, b: Int) { rectValue = Rect(l, t, r, b); radiusValue = 0f; roundValue = false; pathValue = null }\n    fun setPath(path: Path) { pathValue = path; rectValue = null }\n    fun setConvexPath(path: Path) { setPath(path) }\n    fun set(other: Outline) { alphaValue = other.alphaValue; radiusValue = other.radiusValue; rectValue = other.rectValue?.let { Rect(it) }; pathValue = other.pathValue; roundValue = other.roundValue }\n    fun setEmpty() { rectValue = null; pathValue = null; radiusValue = 0f; alphaValue = 1f; roundValue = false }\n    fun canClip(): Boolean = rectValue != null || pathValue != null\n    fun isEmpty(): Boolean = rectValue == null && pathValue == null\n}\n"),
    ("    fun getSystemWindowInsets(): android.graphics.Rect = android.graphics.Rect(sysLeft, sysTop, sysRight, sysBottom)\n", "    fun getSystemWindowInsets(): android.graphics.Rect = android.graphics.Rect(sysLeft, sysTop, sysRight, sysBottom)\n"),
])

# ---------------- RenderNode.kt ----------------
patch("RenderNode.kt", [
    ("    fun resetPivot() { pivotXValue = 0f; pivotYValue = 0f }\n",
     "    fun resetPivot(): Boolean { pivotXValue = 0f; pivotYValue = 0f; return true }\n"),
])

# ---------------- AndroidUtil.kt ----------------
patch("AndroidUtil.kt", [
    ("class SparseIntArray {\n    private val map = HashMap<Int, Int>()\n    constructor()\n    constructor(initialCapacity: Int)\n    fun put(key: Int, value: Int) { map.put(key, value) }\n",
     "class SparseIntArray {\n    private val map = LinkedHashMap<Int, Int>()\n    private var sorted: Boolean = true\n    constructor()\n    constructor(initialCapacity: Int)\n    private fun keysSorted() { if (!sorted) { val arr = ArrayList(map.keys); arr.sort(); val old = LinkedHashMap(map); map.clear(); for (k in arr) map.put(k, old.get(k) ?: 0); sorted = true } }\n    fun put(key: Int, value: Int) { map.put(key, value); sorted = false }\n    fun append(key: Int, value: Int) { map.put(key, value); sorted = false }\n    fun get(key: Int): Int = map.get(key) ?: 0\n    fun get(key: Int, def: Int): Int = map.get(key) ?: def\n    fun size(): Int = map.size\n    fun keyAt(i: Int): Int { keysSorted(); return map.keys.toList().getOrNull(i) ?: 0 }\n    fun valueAt(i: Int): Int { keysSorted(); return map.values.toList().getOrNull(i) ?: 0 }\n    fun indexOfKey(key: Int): Int { keysSorted(); return map.keys.toList().indexOf(key) }\n    fun indexOfValue(v: Int): Int { keysSorted(); return map.values.toList().indexOf(v) }\n    fun removeAt(i: Int) { keysSorted(); val k = keyAt(i); if (map.containsKey(k)) map.remove(k) }\n    fun delete(key: Int) { map.remove(key) }\n    fun clear() { map.clear() }\n    fun clone(): SparseIntArray { val c = SparseIntArray(); keysSorted(); for ((k, v) in map) c.map.put(k, v); return c }\n}\n",),
])

# ---------------- View.kt ----------------
patch("View.kt", [
    ("    var x: Int = 0\n    var y: Int = 0\n",
     "    var x: Int = 0\n    var y: Int = 0\n    var translationXValue: Float = 0f\n    var translationYValue: Float = 0f\n    var clipToOutlineValue: Boolean = false\n    var screenReaderFocusableValue: Boolean = false\n    var forceDarkAllowedValue: Boolean = true\n    var backgroundValue: android.graphics.drawable.Drawable? = null\n    var contentDescriptionValue: CharSequence? = null\n    var stateDescriptionValue: CharSequence? = null\n    var accessibilityDelegateValue: AccessibilityDelegate? = null\n    var elevationValue: Float = 0f\n    fun getX(): Float = left.toFloat() + translationXValue\n    fun getY(): Float = top.toFloat() + translationYValue\n    fun getTranslationX(): Float = translationXValue\n    fun getTranslationY(): Float = translationYValue\n    fun setTranslationX(v: Float) { translationXValue = v }\n    fun setTranslationY(v: Float) { translationYValue = v }\n    fun getDrawingTime(): Long = android.view.Choreographer.getFrameTimeNanos() / 1000000L\n    fun getClipToOutline(): Boolean = clipToOutlineValue\n    fun setClipToOutline(v: Boolean) { clipToOutlineValue = v; invalidateOutline() }\n    fun isInEditMode(): Boolean = false\n    fun setScreenReaderFocusable(v: Boolean) { screenReaderFocusableValue = v }\n    fun isScreenReaderFocusable(): Boolean = screenReaderFocusableValue\n    fun setForceDarkAllowed(v: Boolean) { forceDarkAllowedValue = v }\n    fun isForceDarkAllowed(): Boolean = forceDarkAllowedValue\n    fun setStateDescription(d: CharSequence?) { stateDescriptionValue = d }\n    fun getStateDescription(): CharSequence? = stateDescriptionValue\n    fun setAccessibilityPaneTitle(t: CharSequence?) { }\n    fun getAccessibilityPaneTitle(): CharSequence? = null\n    fun isAccessibilityHeading(): Boolean = false\n    fun setAccessibilityHeading(b: Boolean) { }\n    fun getAccessibilityLiveRegion(): Int = 0\n    fun getImportantForAccessibility(): Int = 0\n    fun getAccessibilityDelegate(): AccessibilityDelegate? = accessibilityDelegateValue\n    fun offsetTopAndBottom(dy: Int) { top += dy; bottom += dy; y = top; if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom) }\n    fun offsetLeftAndRight(dx: Int) { left += dx; right += dx; x = left; if (handle != 0L) nativeSetFrame(handle, left, top, right, bottom) }\n    fun setViewTranslationCallback(cb: android.view.translation.ViewTranslationCallback?) { }\n    fun clearViewTranslationCallback() { }\n    fun getContentCaptureSession(): android.view.contentcapture.ContentCaptureSession? = null\n    fun saveAttributeDataForStyleable(context: Context?, styleable: IntArray?, attrs: android.util.AttributeSet?, ta: android.content.res.TypedArray?, defStyleAttr: Int, defStyleRes: Int) { }\n    fun getWindowInsetsController(): WindowInsetsController? = null\n    fun getDisplay(): android.view.Display = android.view.Display()\n    fun setElevation(v: Float) { elevationValue = v }\n    fun getElevation(): Float = elevationValue\n    fun getWindowToken2(): IBinder? = getWindowToken()\n"),
    ("    open fun removeCallbacks(action: Runnable) { }\n",
     "    open fun removeCallbacks(action: Runnable): Boolean = true\n"),
    ("    open fun setBackground(bg: Any?) { }\n    open fun getBackground(): Any? = null\n",
     "    open fun setBackground(bg: android.graphics.drawable.Drawable?) { backgroundValue = bg }\n    open fun setBackgroundDrawable(bg: android.graphics.drawable.Drawable?) { backgroundValue = bg }\n    open fun getBackground(): android.graphics.drawable.Drawable? = backgroundValue\n"),
    ("    open fun setAccessibilityDelegate(d: Any?) { }\n",
     "    open fun setAccessibilityDelegate(d: AccessibilityDelegate?) { accessibilityDelegateValue = d }\n"),
    ("    open fun getAccessibilityNodeProvider(): Any? = null\n    open fun getContentDescription(): Any? = null\n",
     "    open fun getAccessibilityNodeProvider(): android.view.accessibility.AccessibilityNodeProvider? = null\n    open fun getContentDescription(): CharSequence? = contentDescriptionValue\n"),
    ("    open fun setContentDescription(d: CharSequence?) { }\n",
     "    open fun setContentDescription(d: CharSequence?) { contentDescriptionValue = d }\n"),
    ("        this.x = left; this.y = top\n",
     "        this.x = left; this.y = top\n"),
    ("    open fun addView(v: View, params: ViewGroup.LayoutParams?) {\n        v.setLayoutParams(params)\n        addView(v)\n    }\n    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?) {\n",
     "    open fun addView(v: View, params: ViewGroup.LayoutParams?) {\n        v.setLayoutParams(params)\n        addView(v)\n    }\n    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?) {\n"),
    ("    override fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?) {\n        addViewInLayout(v, index, params, true)\n    }\n",
     "    override fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?): Boolean {\n        return addViewInLayout(v, index, params, true)\n    }\n"),
    ("    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?, preventRequestLayout: Boolean): Boolean {\n",
     "    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?, preventRequestLayout: Boolean): Boolean {\n"),
    ("    override fun dispatchDraw(canvas: Canvas) {\n        for (i in 0 until getChildCount()) {\n            val child = getChildAt(i) ?: continue\n            child.draw(canvas)\n        }\n    }\n",
     "    override fun dispatchDraw(canvas: Canvas) {\n        for (i in 0 until getChildCount()) {\n            val child = getChildAt(i) ?: continue\n            child.draw(canvas)\n        }\n    }\n"),
    ("    override fun setClipChildren(b: Boolean) { }\n",
     "    override fun setClipChildren(b: Boolean) { mClipChildren = b }\n")
])
# View.generic addViewInLayout override must return Boolean: patch the base class View method signature
p = os.path.join(FW, "View.kt")
s = open(p).read()
s = s.replace("    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?) {\n        v.setLayoutParams(params)\n        if (index < 0 || index >= children.size) children.add(v) else addAt(index, v)\n        v.parentRef = this\n    }\n",
              "    open fun addViewInLayout(v: View, index: Int, params: ViewGroup.LayoutParams?): Boolean {\n        v.setLayoutParams(params)\n        if (index < 0 || index >= children.size) children.add(v) else addAt(index, v)\n        v.parentRef = this\n        return true\n    }\n")
# ViewGroup fields & methods
s = s.replace("open class ViewGroup : View {\n    private var mClipChildren: Boolean = true\n    private var mClipToPadding: Boolean = true\n",
              "open class ViewGroup : View {\n    private var mClipChildren: Boolean = true\n    private var mClipToPadding: Boolean = true\n    fun getClipChildren(): Boolean = mClipChildren\n    fun getClipToPadding(): Boolean = mClipToPadding\n    fun setClipToPadding(b: Boolean) { mClipToPadding = b }\n    fun isTransitionGroup(): Boolean = false\n    fun setTransitionGroup(b: Boolean) { }\n    fun getTouchscreenBlocksFocus(): Boolean = false\n    fun setTouchscreenBlocksFocus(b: Boolean) { }\n    fun shouldDelayChildPressedState(): Boolean = true\n    fun getDescendantFocusability(): Int = descendentFocusability\n    fun getLayoutTransition(): Any? = null\n    fun setLayoutTransition(t: Any?) { }\n    fun getOverlay(): ViewGroupOverlay = ViewGroupOverlay()\n    fun suppressLayout(b: Boolean) { }\n    fun setChildrenDrawingCacheEnabled(b: Boolean) { }\n    fun setAddStatesFromChildren(b: Boolean) { }\n    fun setForceDarkAllowed(b: Boolean) { }\n    fun setBaselineAligned(b: Boolean) { }\n    fun isInEditMode2(): Boolean = false\n    fun cancelPendingInputEvents() { }\n    fun removeCallbacks2(r: Runnable): Boolean = true\n    fun startViewTransition(v: View) { }\n    fun endViewTransition(v: View) { }\n    fun bringChildToFront(v: View) { children.remove(v); children.add(v) }\n    fun getChildDrawingOrder(i: Int): Int = i\n    fun isChildrenDrawingOrderEnabled(): Boolean = false\n    fun clearChildFocus(c: View?) { }\n    fun requestChildFocus(c: View?, focused: View?) { }\n")
s = s.replace("    override fun dispatchKeyEvent(event: KeyEvent): Boolean {\n        if (!enabled) return false\n        val l = keyListener\n        if (l != null && l.onKey(this, event.getKeyCode(), event)) return true\n        return false\n    }\n",
              "    override fun dispatchKeyEvent(event: KeyEvent): Boolean {\n        if (!enabled) return false\n        val l = keyListener\n        if (l != null && l.onKey(this, event.getKeyCode(), event)) return true\n        return false\n    }\n")
open(p, "w").write(s)

# ViewTreeObserver: OnDrawListener + window focus
p = os.path.join(FW, "View.kt")
s = open(p).read()
s = s.replace("    interface OnTouchModeChangeListener { fun onTouchModeChanged(isInTouchMode: Boolean) }\n",
              "    interface OnTouchModeChangeListener { fun onTouchModeChanged(isInTouchMode: Boolean) }\n"
              "    interface OnDrawListener { fun onDraw() }\n"
              "    interface OnWindowFocusChangeListener { fun onWindowFocusChanged(hasFocus: Boolean) }\n"
              "    interface OnGlobalFocusChangeListener { fun onGlobalFocusChanged(oldFocus: View?, newFocus: View?) }\n"
              "    interface OnDrawListener2 { fun onDraw() }\n")
s = s.replace("    private val touchModeListeners = ArrayList<OnTouchModeChangeListener>()\n",
              "    private val touchModeListeners = ArrayList<OnTouchModeChangeListener>()\n"
              "    private val drawListeners = ArrayList<OnDrawListener>()\n"
              "    private val focusListeners = ArrayList<OnWindowFocusChangeListener>()\n"
              "    private val globalFocusListeners = ArrayList<OnGlobalFocusChangeListener>()\n"
              "    fun addOnDrawListener(l: OnDrawListener) { drawListeners.add(l) }\n"
              "    fun removeOnDrawListener(l: OnDrawListener) { drawListeners.remove(l) }\n"
              "    fun addOnWindowFocusChangeListener(l: OnWindowFocusChangeListener) { focusListeners.add(l) }\n"
              "    fun removeOnWindowFocusChangeListener(l: OnWindowFocusChangeListener) { focusListeners.remove(l) }\n"
              "    fun addOnGlobalFocusChangeListener(l: OnGlobalFocusChangeListener) { globalFocusListeners.add(l) }\n"
              "    fun removeOnGlobalFocusChangeListener(l: OnGlobalFocusChangeListener) { globalFocusListeners.remove(l) }\n"
              "    fun dispatchOnDraw() { for (l in ArrayList(drawListeners)) l.onDraw() }\n"
              "    fun dispatchOnWindowFocusChange(hasFocus: Boolean) { for (l in ArrayList(focusListeners)) l.onWindowFocusChanged(hasFocus) }\n")
open(p, "w").write(s)

# ---------------- Window.kt ----------------
patch("Window.kt", [
    ("    fun getInsetsController(): Any? = null\n    fun getAttributes(): Window.LayoutParams = Window.LayoutParams()\n    fun setAttributes(attrs: Window.LayoutParams) { }\n",
     "    private var insetsControllerValue: android.view.WindowInsetsController? = null\n    private var attributesValue: WindowManager.LayoutParams = WindowManager.LayoutParams()\n"
     "    private var contextValue: Context? = null\n"
     "    fun getInsetsController(): android.view.WindowInsetsController { var c = insetsControllerValue; if (c == null) { c = android.view.WindowInsetsController(); insetsControllerValue = c }; return c }\n"
     "    fun getAttributes(): WindowManager.LayoutParams = attributesValue\n"
     "    fun setAttributes(attrs: WindowManager.LayoutParams) { attributesValue = attrs }\n"
     "    fun getContext(): Context? = contextValue\n"
     "    fun setNavigationBarContrastEnforced(b: Boolean) { }\n"
     "    fun setStatusBarContrastEnforced(b: Boolean) { }\n"
     "    fun setBackgroundBlurRadius(r: Int) { }\n"
     "    fun setDimAmount(a: Float) { }\n"
     "    fun setGravity(g: Int) { }\n"
     "    fun peekDecorView(): View? = decorViewValue\n"
     "    fun getCurrentFocus(): View? { val d = decorViewValue; val f = d.findFocus(); return f ?: d }\n"
     "    fun getWindowManager(): WindowManager = android.content.Context.windowManagerInstance()\n"
     "    fun hasFeature(f: Int): Boolean = true\n"),
    ("    fun attachContext(c: Context) { decorViewValue.context = c }\n",
     "    fun attachContext(c: Context) { decorViewValue.context = c; contextValue = c }\n"),
    ("    class LayoutParams {\n        var width: Int = -1\n        var height: Int = -1\n    }\n",
     ""),
    ("    fun setBackgroundDrawable(d: Any?) { }\n",
     "    fun setBackgroundDrawable(d: android.graphics.drawable.Drawable?) { }\n"),
])

# ---------------- WindowManager.kt ----------------
patch("WindowManager.kt", [
    ("        var token: Any? = null\n",
     "        var token: Any? = null\n        var packageName: String? = null\n        var windowAnimations: Int = 0\n        var dimAmount: Float = 1f\n        var layoutInDisplayCutoutMode: Int = 0\n        var softInputMode2: Int = 0\n        constructor() : super()\n        constructor(w: Int, h: Int, type: Int, flags: Int, format: Int) : this(w, h) { this.type = type; this.flags = flags; this.format = format }\n        constructor(type: Int) : this() { this.type = type }\n"),
    ("open class WindowMetrics(private val boundsValue: android.graphics.Rect, private val densityDpiValue: Int) {\n    constructor() : this(android.graphics.Rect(0, 0, android.util.DisplayInfo.width(), android.util.DisplayInfo.height()), android.util.DisplayInfo.densityDpi())\n    open fun getBounds(): android.graphics.Rect = boundsValue\n    open fun getDensity(): Int = densityDpiValue\n    open fun getWindowInsets(): Any? = null\n}\n",
     "open class WindowMetrics(private val boundsValue: android.graphics.Rect, private val densityDpiValue: Int) {\n    constructor() : this(android.graphics.Rect(0, 0, android.util.DisplayInfo.width(), android.util.DisplayInfo.height()), android.util.DisplayInfo.densityDpi())\n    open fun getBounds(): android.graphics.Rect = boundsValue\n    open fun getDensity(): Float = densityDpiValue / 160.0f\n    open fun getWindowInsets(): android.view.WindowInsets = android.view.WindowInsets()\n}\n"),
])

# ---------------- AndroidWidgets.kt ----------------
patch("AndroidWidgets.kt", [
    ("    private var scaleTypeValue: Any? = null\n", "    private var scaleTypeValue: ScaleType = ScaleType.FIT_CENTER\n"),
    ("    open fun setScaleType(t: Any?) { scaleTypeValue = t }\n    open fun getScaleType(): Any? = scaleTypeValue\n",
     "    open fun setScaleType(t: ScaleType?) { if (t != null) scaleTypeValue = t }\n    open fun getScaleType(): ScaleType = scaleTypeValue\n"
     "    enum class ScaleType { MATRIX, FIT_XY, FIT_START, FIT_CENTER, FIT_END, CENTER, CENTER_CROP, CENTER_INSIDE }\n"
     "    open fun setImageBitmap(b: android.graphics.Bitmap?) { drawableValue = null; invalidate() }\n"
     "    open fun setImageMatrix(m: android.graphics.Matrix?) { }\n"
     "    open fun getImageMatrix(): android.graphics.Matrix = android.graphics.Matrix()\n"
     "    open fun setColorFilter(c: android.graphics.ColorFilter?) { }\n"
     "    open fun setBackgroundResource(r: Int) { }\n"
     "    open fun setBackgroundDrawable(d: android.graphics.drawable.Drawable?) { setBackground(d) }\n"
     "    open fun setImageLevel(l: Int) { }\n"
     "    open fun getImageTintList(): android.content.res.ColorStateList? = null\n"
     "    open fun setImageTintMode(m: android.graphics.PorterDuff.Mode?) { }\n"
     "    open fun getImageTintMode(): android.graphics.PorterDuff.Mode? = null\n"),
    ("    private var adapterValue: Any? = null\n    private var onItemClickListener: Any? = null\n    private var divider: Any? = null\n",
     "    private var adapterValue: android.widget.ListAdapter? = null\n    private var onItemClickListener: Any? = null\n    private var divider: Any? = null\n"),
    ("    open fun setAdapter(a: Any?) { adapterValue = a }\n    open fun getAdapter(): Any? = adapterValue\n",
     "    open fun setAdapter(a: android.widget.ListAdapter?) { adapterValue = a; removeAllViews(); val n = a?.getCount() ?: 0; for (i in 0 until n) { val v = a?.getView(i, null, this); if (v != null) addView(v) } }\n"
     "    open fun setAdapter(a: android.widget.Adapter?) { setAdapter(a as? android.widget.ListAdapter) }\n"
     "    open fun getAdapter(): android.widget.ListAdapter? = adapterValue\n"),
])

# ---------------- AndroidLayout.kt ----------------
patch("AndroidLayout.kt", [
    ("    private var factory: Any? = null\n    private var factory2: Any? = null\n    fun setFactory(f: Any?) { factory = f }\n    fun setFactory2(f: Any?) { factory2 = f }\n    fun getFactory(): Any? = factory\n    fun getFactory2(): Any? = factory2\n",
     "    private var factory: Factory? = null\n    private var factory2: Factory2? = null\n    fun setFactory(f: Factory?) { factory = f }\n    fun setFactory2(f: Factory2?) { factory2 = f }\n    fun getFactory(): Factory? = factory\n    fun getFactory2(): Factory2? = factory2\n"
     "    interface Factory { fun onCreateView(parent: View?, name: String, context: Context, attrs: android.util.AttributeSet?): View? }\n"
     "    interface Factory2 : Factory { fun onCreateView(parent: View?, name: String, context: Context, attrs: android.util.AttributeSet?): View? }\n"),
    ("        val f = factory\n", "        val f: Factory? = factory\n"),
])

# ---------------- Bundle.kt ----------------
patch("Bundle.kt", [
    ("    fun <T> getParcelable(key: String): T? = map.get(key) as? T\n",
     "    @Suppress(\"UNCHECKED_CAST\") fun <T : Parcelable> getParcelable(key: String): T? = map.get(key) as? T\n"),
    ("    fun <T> getSerializable(key: String): T? = map.get(key) as? T\n",
     "    fun getSerializable(key: String): java.io.Serializable? = map.get(key) as? java.io.Serializable\n"),
])

# ---------------- AndroidMisc.kt: Handler.removeCallbacks -> return already in gen? check ----------------
p = os.path.join(FW, "AndroidMisc.kt")
s = open(p).read()
s = s.replace("    fun removeCallbacks(r: Runnable) { }\n", "    fun removeCallbacks(r: Runnable): Boolean = true\n")
open(p, "w").write(s)

# ---------------- Drawables.kt: DrawableWrapper ----------------
patch("Drawables.kt", [
    ("open class ScaleDrawable : Drawable() { }\n",
     "open class ScaleDrawable : Drawable() { }\n\nopen class DrawableWrapper(private var wrapped: Drawable?) : Drawable() {\n    constructor() : this(null)\n    fun setDrawable(d: Drawable?) { wrapped = d }\n    fun getDrawable(): Drawable? = wrapped\n    override fun draw(canvas: android.graphics.Canvas) { wrapped?.draw(canvas) }\n    override fun getIntrinsicWidth(): Int = wrapped?.getIntrinsicWidth() ?: -1\n    override fun getIntrinsicHeight(): Int = wrapped?.getIntrinsicHeight() ?: -1\n    override fun invalidateSelf() { wrapped?.invalidateSelf() }\n    override fun mutate(): Drawable { wrapped?.mutate(); return this }\n    override fun setAlpha(a: Int) { wrapped?.setAlpha(a) }\n    override fun setColorFilter(c: android.graphics.ColorFilter?) { wrapped?.setColorFilter(c) }\n    override fun getOpacity(): Int = wrapped?.getOpacity() ?: 0\n    override fun setVisible(visible: Boolean, restart: Boolean): Boolean = wrapped?.setVisible(visible, restart) ?: false\n    override fun isStateful(): Boolean = wrapped?.isStateful() ?: false\n    override fun setState(state: IntArray): Boolean = wrapped?.setState(state) ?: false\n    override fun getConstantState(): Drawable.ConstantState? = wrapped?.getConstantState()\n}\n"),
])
print("done")
