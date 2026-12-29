package android.view

import android.content.Context
import android.graphics.RenderNode as GfxRenderNode

/** android.view.RenderNode wraps android.graphics.RenderNode. */
class RenderNode(name: String) {
    val node: GfxRenderNode = GfxRenderNode(name)
    fun setPivotX(v: Float): Boolean = node.setPivotX(v)
    fun setPivotY(v: Float): Boolean = node.setPivotY(v)
    fun setLayerType(t: Int): Boolean = node.setLayerType(t)
    fun setHasOverlappingRendering(b: Boolean): Boolean = node.setHasOverlappingRendering(b)
    fun hasOverlappingRendering(): Boolean = node.hasOverlappingRendering()
    fun setLayerPaint(p: android.graphics.Paint?): Boolean = node.setLayerPaint(p)
    fun setClipToBounds(b: Boolean): Boolean = node.setClipToBounds(b)
    fun setScaleX(v: Float): Boolean = node.setScaleX(v)
    fun setScaleY(v: Float): Boolean = node.setScaleY(v)
    fun setTranslationX(v: Float): Boolean = node.setTranslationX(v)
    fun setTranslationY(v: Float): Boolean = node.setTranslationY(v)
    fun setElevation(v: Float): Boolean = node.setElevation(v)
    fun setRotation(v: Float): Boolean = node.setRotation(v)
    fun setRotationZ(v: Float): Boolean = node.setRotation(v)
    fun setRotationX(v: Float): Boolean = node.setRotationX(v)
    fun setRotationY(v: Float): Boolean = node.setRotationY(v)
    fun setCameraDistance(v: Float): Boolean = node.setCameraDistance(v)
    fun setClipToOutline(b: Boolean): Boolean = node.setClipToOutline(b)
    fun setAlpha(v: Float): Boolean = node.setAlpha(v)
    fun getAlpha(): Float = node.getAlpha()
    fun getScaleX(): Float = node.getScaleX()
    fun getScaleY(): Float = node.getScaleY()
    fun getTranslationX(): Float = node.getTranslationX()
    fun getTranslationY(): Float = node.getTranslationY()
    fun getElevation(): Float = node.getElevation()
    fun getRotation(): Float = node.getRotation()
    fun getRotationX(): Float = node.getRotationX()
    fun getRotationY(): Float = node.getRotationY()
    fun getCameraDistance(): Float = node.getCameraDistance()
    fun getPivotX(): Float = node.getPivotX()
    fun getPivotY(): Float = node.getPivotY()
    fun getClipToOutline(): Boolean = node.getClipToOutline()
    fun isValid(): Boolean = true
    fun setLeftTopRightBottom(l: Int, t: Int, r: Int, b: Int): Boolean = node.setLeftTopRightBottom(l, t, r, b)
    fun offsetLeftAndRight(dx: Int): Boolean = node.offsetLeftAndRight(dx)
    fun offsetTopAndBottom(dy: Int): Boolean = node.offsetTopAndBottom(dy)
    fun end() { node.end() }
    fun end(canvas: DisplayListCanvas?) { node.end() }
    fun start(width: Int, height: Int): android.view.DisplayListCanvas = DisplayListCanvas()
    fun destroyDisplayListData() { node.destroyDisplayListData() }
    fun discardDisplayList() { node.discardDisplayList() }
    fun getAmbientShadowColor(): Int = node.getAmbientShadowColor()
    fun getSpotShadowColor(): Int = node.getSpotShadowColor()
    fun setAmbientShadowColor(c: Int): Boolean = node.setAmbientShadowColor(c)
    fun setSpotShadowColor(c: Int): Boolean = node.setSpotShadowColor(c)
    fun getMatrix(): android.graphics.Matrix = node.getMatrix()
    fun getMatrix(out: android.graphics.Matrix) { node.getMatrix(out) }
    fun setOutline(o: android.graphics.Outline): Boolean = node.setOutline(o)
    companion object {
        @JvmStatic fun create(name: String): RenderNode = RenderNode(name)
        @JvmStatic fun create(name: String, view: android.view.View?): RenderNode = RenderNode(name)
    }
}
