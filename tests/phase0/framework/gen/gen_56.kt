package android.view.animation

import andru.stub.Stub

open class AccelerateInterpolator : BaseInterpolator {
    private var factor: Float = 1.0f
    constructor() : super()
    constructor(factor: Float) : super() { this.factor = factor }
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(input: Float): Float = (input * input * (if (factor == 1f) 1f else factor)).let { if (factor != 1f) it * factor + input * (1f - factor) else it }
}

open class AnimationUtils {
    constructor()
    companion object {
        @JvmStatic fun currentAnimationTimeMillis(): Long = android.os.Looper.now()
        @JvmStatic fun loadInterpolator(context: android.content.Context?, id: Int): android.view.animation.Interpolator = object : android.view.animation.Interpolator { override fun getInterpolation(input: Float): Float = input }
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
    protected open fun applyTransformation(interpolatedTime: Float, t: Transformation?) { }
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

open class DecelerateInterpolator : BaseInterpolator {
    private var factor: Float = 1.0f
    constructor() : super()
    constructor(factor: Float) : super() { this.factor = factor }
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(input: Float): Float {
        val f = factor
        if (f == 1f) { val t = 1f - input; return 1f - t * t }
        return input * (2f - f) + input * input * (f - 1f)
    }
}

interface Interpolator : android.animation.TimeInterpolator

abstract class BaseInterpolator : Interpolator {
    constructor()
    override fun getInterpolation(input: Float): Float = input
}

open class LinearInterpolator : BaseInterpolator {
    constructor() : super()
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(input: Float): Float = input
}

open class AccelerateDecelerateInterpolator : BaseInterpolator {
    constructor() : super()
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(input: Float): Float = ((Math.cos((input + 1) * Math.PI) / 2.0).toFloat() + 0.5f)
}

open class OvershootInterpolator : BaseInterpolator {
    private var tension: Float = 2.0f
    constructor() : super()
    constructor(tension: Float) : super() { this.tension = tension }
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(t: Float): Float {
        val tt = t - 1f
        return tt * tt * ((tension + 1f) * tt + tension) + 1f
    }
}

open class PathInterpolator : BaseInterpolator {
    constructor() : super()
    constructor(f: Float, f2: Float)
    constructor(f: Float, f2: Float, f3: Float, f4: Float) : super()
    constructor(landroidgraphicspath: android.graphics.Path) : super()
    override fun getInterpolation(f: Float): Float = f
}
