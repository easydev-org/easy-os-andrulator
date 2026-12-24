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

    fun setPivotX(v: Float) { pivotXValue = v }
    fun setPivotY(v: Float) { pivotYValue = v }
    fun getPivotX(): Float = pivotXValue
    fun getPivotY(): Float = pivotYValue
    fun resetPivot() { pivotXValue = 0f; pivotYValue = 0f }
    fun setHasOverlappingRendering(b: Boolean) { overlapping = b }
    fun hasOverlappingRendering(): Boolean = overlapping
    fun setClipToBounds(b: Boolean) { clipToBoundsValue = b }
    fun getClipToBounds(): Boolean = clipToBoundsValue
    fun setClipToOutline(b: Boolean) { clipToOutlineValue = b }
    fun getClipToOutline(): Boolean = clipToOutlineValue
    fun setAlpha(v: Float) { alphaValue = v }
    fun getAlpha(): Float = alphaValue
    fun setScaleX(v: Float) { scaleXValue = v }
    fun setScaleY(v: Float) { scaleYValue = v }
    fun getScaleX(): Float = scaleXValue
    fun getScaleY(): Float = scaleYValue
    fun setTranslationX(v: Float) { translationXValue = v }
    fun setTranslationY(v: Float) { translationYValue = v }
    fun getTranslationX(): Float = translationXValue
    fun getTranslationY(): Float = translationYValue
    fun setElevation(v: Float) { elevationValue = v }
    fun getElevation(): Float = elevationValue
    fun setRotation(v: Float) { rotationValue = v }
    fun getRotation(): Float = rotationValue
    fun setRotationX(v: Float) { rotationXValue = v }
    fun setRotationY(v: Float) { rotationYValue = v }
    fun getRotationX(): Float = rotationXValue
    fun getRotationY(): Float = rotationYValue
    fun setCameraDistance(v: Float) { cameraDistanceValue = v }
    fun getCameraDistance(): Float = cameraDistanceValue
    fun setLeftTopRightBottom(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
    fun offsetLeftAndRight(dx: Int) { left += dx; right += dx }
    fun offsetTopAndBottom(dy: Int) { top += dy; bottom += dy }
    fun setAmbientShadowColor(c: Int) { ambientShadow = c }
    fun setSpotShadowColor(c: Int) { spotShadow = c }
    fun getAmbientShadowColor(): Int = ambientShadow
    fun getSpotShadowColor(): Int = spotShadow
    fun setRenderEffect(e: RenderEffect?) { effect = e }
    fun setOutline(o: Outline?) { outlineValue = o }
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
    fun beginRecording(): RecordingCanvas = start(right - left, bottom - top)
    fun beginRecording(width: Int, height: Int): RecordingCanvas = start(width, height)
    fun endRecording() { recordingCanvas?.recordTarget = null }
    fun end() { }
    fun discardDisplayList() { }
    fun destroyDisplayListData() { }
    fun setPosition(l: Int, t: Int, r: Int, b: Int) { left = l; top = t; right = r; bottom = b }
    fun setUseCompositingLayer(b: Boolean, p: Paint?) { }
    fun setLayerType(t: Int) { }
    fun setLayerPaint(p: Paint?) { }
    companion object {
        @JvmStatic fun create(name: String): RenderNode = RenderNode(name)
    }
}
