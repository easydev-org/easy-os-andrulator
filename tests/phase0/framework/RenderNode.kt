package android.graphics

import android.view.View

class RenderNode(name: String) {
    var name: String = name
    var left: Int = 0; var top: Int = 0; var right: Int = 0; var bottom: Int = 0
    var alphaValue: Float = 1f
    var scaleXValue: Float = 1f; var scaleYValue: Float = 1f
    var translationXValue: Float = 0f; var translationYValue: Float = 0f
    var elevationValue: Float = 0f
    var rotationValue: Float = 0f; var rotationXValue: Float = 0f; var rotationYValue: Float = 0f
    var cameraDistanceValue: Float = 0f
    var pivotXValue: Float = 0f; var pivotYValue: Float = 0f
    var clipToOutlineValue: Boolean = false
    var clipToBoundsValue: Boolean = true
    var overlapping: Boolean = true
    var ambientShadow: Int = 0
    var spotShadow: Int = 0
    var effect: RenderEffect? = null
    var outlineValue: Outline? = null
    var valid: Boolean = true
    private var mMatrix: Matrix = Matrix()
    var recordingCanvas: RecordingCanvas? = null
    val commands: ArrayList<DrawCommand> = ArrayList()

    fun setPivotX(v: Float): Boolean { pivotXValue = v; return true }
    fun setPivotY(v: Float): Boolean { pivotYValue = v; return true }
    fun getPivotX(): Float = pivotXValue
    fun getPivotY(): Float = pivotYValue
    fun resetPivot(): Boolean { pivotXValue = 0f; pivotYValue = 0f; return true }
    fun setHasOverlappingRendering(b: Boolean): Boolean { overlapping = b; return true }
    fun hasOverlappingRendering(): Boolean = overlapping
    fun setClipToBounds(b: Boolean): Boolean { clipToBoundsValue = b; return true }
    fun getClipToBounds(): Boolean = clipToBoundsValue
    fun setClipToOutline(b: Boolean): Boolean { clipToOutlineValue = b; return true }
    fun getClipToOutline(): Boolean = clipToOutlineValue
    fun setAlpha(v: Float): Boolean { alphaValue = v; return true }
    fun getAlpha(): Float = alphaValue
    fun setScaleX(v: Float): Boolean { scaleXValue = v; return true }
    fun setScaleY(v: Float): Boolean { scaleYValue = v; return true }
    fun getScaleX(): Float = scaleXValue
    fun getScaleY(): Float = scaleYValue
    fun setTranslationX(v: Float): Boolean { translationXValue = v; return true }
    fun setTranslationY(v: Float): Boolean { translationYValue = v; return true }
    fun getTranslationX(): Float = translationXValue
    fun getTranslationY(): Float = translationYValue
    fun setElevation(v: Float): Boolean { elevationValue = v; return true }
    fun getElevation(): Float = elevationValue
    fun setRotation(v: Float): Boolean { rotationValue = v; return true }
    fun setRotationZ(v: Float): Boolean { rotationValue = v; return true }
    fun getRotation(): Float = rotationValue
    fun setRotationX(v: Float): Boolean { rotationXValue = v; return true }
    fun setRotationY(v: Float): Boolean { rotationYValue = v; return true }
    fun getRotationX(): Float = rotationXValue
    fun getRotationY(): Float = rotationYValue
    fun setCameraDistance(v: Float): Boolean { cameraDistanceValue = v; return true }
    fun getCameraDistance(): Float = cameraDistanceValue
    fun setLeftTopRightBottom(l: Int, t: Int, r: Int, b: Int): Boolean { left = l; top = t; right = r; bottom = b; return true }
    fun offsetLeftAndRight(dx: Int): Boolean { left += dx; right += dx; return true }
    fun offsetTopAndBottom(dy: Int): Boolean { top += dy; bottom += dy; return true }
    fun setAmbientShadowColor(c: Int): Boolean { ambientShadow = c; return true }
    fun setSpotShadowColor(c: Int): Boolean { spotShadow = c; return true }
    fun getAmbientShadowColor(): Int = ambientShadow
    fun getSpotShadowColor(): Int = spotShadow
    fun setRenderEffect(e: RenderEffect?): Boolean { effect = e; return true }
    fun setOutline(o: Outline?): Boolean { outlineValue = o; return true }
    fun getMatrix(): Matrix = mMatrix
    fun getMatrix(out: Matrix) {
        out.reset()
        val v = out.values
        val sx = scaleXValue; val sy = scaleYValue
        val rad = rotationValue * kotlin.math.PI.toFloat() / 180f
        val cs = kotlin.math.cos(rad); val sn = kotlin.math.sin(rad)
        // translate(tx + pivot) * rotate * scale * translate(-pivot)
        v[0] = cs * sx; v[1] = -sn * sy; v[2] = translationXValue + pivotXValue - (cs * sx * pivotXValue - sn * sy * pivotYValue)
        v[3] = sn * sx; v[4] = cs * sy; v[5] = translationYValue + pivotYValue - (sn * sx * pivotXValue + cs * sy * pivotYValue)
        v[6] = 0f; v[7] = 0f; v[8] = 1f
    }
    fun getInverseMatrix(): Matrix = mMatrix
    fun isValid(): Boolean = valid
    fun hasDisplayList(): Boolean = true
    fun getUniqueId(): Long = 0
    fun start(width: Int, height: Int): RecordingCanvas {
        val c = RecordingCanvas()
        c.canvasWidth = width; c.canvasHeight = height
        c.recordTarget = this
        commands.clear()
        recordingCanvas = c
        return c
    }
    fun beginRecording(): RecordingCanvas { recording = true; return start(right - left, bottom - top) }
    fun beginRecording(width: Int, height: Int): RecordingCanvas { recording = true; return start(width, height) }
    var recording: Boolean = false
    var displayListValid: Boolean = false
    fun endRecording() { recordingCanvas?.recordTarget = null; recording = false; displayListValid = commands.isNotEmpty() }
    fun end() { endRecording() }
    fun discardDisplayList() { commands.clear(); displayListValid = false; recordingCanvas = null }
    fun destroyDisplayListData() { commands.clear(); displayListValid = false; recordingCanvas = null; recording = false }
    fun setPosition(l: Int, t: Int, r: Int, b: Int): Boolean { left = l; top = t; right = r; bottom = b; return true }
    fun setUseCompositingLayer(b: Boolean, p: Paint?): Boolean { return true }
    fun setLayerType(t: Int): Boolean { return true }
    fun setLayerPaint(p: Paint?): Boolean { return true }
    companion object {
        @JvmStatic fun create(name: String): RenderNode = RenderNode(name)
    }
}
