package android.view.animation

import andru.stub.Stub

open class AccelerateInterpolator {
    constructor()
}

open class AnimationUtils {
    constructor()
    companion object {
        @JvmStatic fun currentAnimationTimeMillis(): Long = android.os.Looper.now()
        @JvmStatic fun loadInterpolator(context: android.content.Context?, id: Int): android.view.animation.Interpolator = android.view.animation.Interpolator()
        @JvmStatic fun loadAnimation(context: android.content.Context?, id: Int): android.view.animation.Animation = android.view.animation.Animation()
    }
}

open class Animation {
    private var durationValue: Long = 0L
    var fillAfter: Boolean = false
    var fillBefore: Boolean = true
    var startOffset: Long = 0L
    var repeatCount: Int = 0
    var repeatMode: Int = 0
    var interpolator: android.view.animation.Interpolator? = null
    constructor()
    open fun setDuration(d: Long): Animation { durationValue = d; return this }
    open fun getDuration(): Long = durationValue
    open fun setFillAfter(b: Boolean): Animation { fillAfter = b; return this }
    open fun setFillBefore(b: Boolean): Animation { fillBefore = b; return this }
    open fun setStartOffset(o: Long): Animation { startOffset = o; return this }
    open fun setRepeatCount(c: Int): Animation { repeatCount = c; return this }
    open fun setRepeatMode(m: Int): Animation { repeatMode = m; return this }
    open fun setInterpolator(i: android.view.animation.Interpolator?): Animation { interpolator = i; return this }
    open fun setAnimationListener(l: Any?) { }
    open fun start() { }
    open fun cancel() { }
    open fun reset() { }
    open fun hasStarted(): Boolean = false
    open fun hasEnded(): Boolean = false
    open fun getTransformation(currentTime: Long, outTransformation: android.view.animation.Transformation): Boolean = false
}

open class Transformation {
    constructor()
    private val matrix = android.graphics.Matrix()
    private var alpha: Float = 1f
    open fun getMatrix(): android.graphics.Matrix = matrix
    open fun setAlpha(a: Float) { alpha = a }
    open fun getAlpha(): Float = alpha
    open fun clear() { alpha = 1f }
}

open class DecelerateInterpolator {
    constructor()
}

open class Interpolator {
    constructor()
    open fun getInterpolation(f: Float): Float = 0f
}

open class PathInterpolator {
    constructor(f: Float, f2: Float)
    constructor(f: Float, f2: Float, f3: Float, f4: Float)
    constructor(landroidgraphicspath: android.graphics.Path)
}
