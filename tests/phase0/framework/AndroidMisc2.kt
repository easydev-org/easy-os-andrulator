package android.view

import android.content.Context
import android.graphics.RenderNode as GfxRenderNode

/** android.view.RenderNode wraps android.graphics.RenderNode. */
class RenderNode(name: String) {
    val node: GfxRenderNode = GfxRenderNode(name)
    fun setPivotX(v: Float) { node.setPivotX(v) }
    fun setPivotY(v: Float) { node.setPivotY(v) }
    fun setLayerType(t: Int) { }
    fun setHasOverlappingRendering(b: Boolean) { node.setHasOverlappingRendering(b) }
    fun hasOverlappingRendering(): Boolean = node.hasOverlappingRendering()
    fun setLayerPaint(p: android.graphics.Paint?) { }
    fun setClipToBounds(b: Boolean) { node.setClipToBounds(b) }
    fun setScaleX(v: Float) { node.setScaleX(v) }
    fun setScaleY(v: Float) { node.setScaleY(v) }
    fun setTranslationX(v: Float) { node.setTranslationX(v) }
    fun setTranslationY(v: Float) { node.setTranslationY(v) }
    fun setElevation(v: Float) { node.setElevation(v) }
    fun setRotation(v: Float) { node.setRotation(v) }
    fun setRotationX(v: Float) { node.setRotationX(v) }
    fun setRotationY(v: Float) { node.setRotationY(v) }
    fun setCameraDistance(v: Float) { node.setCameraDistance(v) }
    fun setClipToOutline(b: Boolean) { node.setClipToOutline(b) }
    fun setAlpha(v: Float) { node.setAlpha(v) }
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
    fun setLeftTopRightBottom(l: Int, t: Int, r: Int, b: Int) { node.setLeftTopRightBottom(l, t, r, b) }
    fun offsetLeftAndRight(dx: Int) { node.offsetLeftAndRight(dx) }
    fun offsetTopAndBottom(dy: Int) { node.offsetTopAndBottom(dy) }
    fun end() { node.end() }
    fun start(width: Int, height: Int): android.view.DisplayListCanvas = DisplayListCanvas()
    fun destroyDisplayListData() { }
    fun discardDisplayList() { }
    fun getAmbientShadowColor(): Int = node.getAmbientShadowColor()
    fun getSpotShadowColor(): Int = node.getSpotShadowColor()
    fun setAmbientShadowColor(c: Int) { node.setAmbientShadowColor(c) }
    fun setSpotShadowColor(c: Int) { node.setSpotShadowColor(c) }
    fun getMatrix(): android.graphics.Matrix = node.getMatrix()
    fun setOutline(o: android.graphics.Outline) { node.setOutline(o) }
    companion object {
        @JvmStatic fun create(name: String): RenderNode = RenderNode(name)
    }
}
