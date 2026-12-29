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
    private var listener: AnimationListener? = null
    private var startedValue: Boolean = false
    private var endedValue: Boolean = false
    private var startTimeValue: Long = -1L
    private var moreValue: Boolean = true
    private var cyclesDone: Int = 0
    private var lastFraction: Float = 0f
    private var listenerStarted: Boolean = false
    private var listenerEnded: Boolean = false
    constructor()
    open fun setDuration(d: Long): Animation { durationValue = d; return this }
    open fun getDuration(): Long = durationValue
    open fun setFillAfter(b: Boolean): Animation { fillAfter = b; return this }
    open fun setFillBefore(b: Boolean): Animation { fillBefore = b; return this }
    open fun setStartOffset(o: Long): Animation { startOffset = o; return this }
    open fun setRepeatCount(c: Int): Animation { repeatCount = c; return this }
    open fun setRepeatMode(m: Int): Animation { repeatMode = m; return this }
    open fun setInterpolator(i: android.view.animation.Interpolator?): Animation { interpolator = i; return this }
    open fun setAnimationListener(l: Any?) { listener = l as? AnimationListener }
    open fun start() { startedValue = true; endedValue = false; listenerStarted = false; listenerEnded = false; startTimeValue = android.os.Looper.now() }
    open fun startNow() { start() }
    open fun cancel() { startedValue = false; endedValue = true; moreValue = false }
    open fun reset() { startedValue = false; endedValue = false; moreValue = true; cyclesDone = 0; lastFraction = 0f; startTimeValue = -1L; listenerStarted = false; listenerEnded = false }
    protected open fun applyTransformation(interpolatedTime: Float, t: Transformation?) { }
    open fun hasStarted(): Boolean = startedValue
    open fun hasEnded(): Boolean = endedValue
    open fun getStartTime(): Long = startTimeValue
    open fun setStartTime(t: Long) { startTimeValue = t }
    open fun getTransformation(currentTime: Long, outTransformation: android.view.animation.Transformation): Boolean {
        return getTransformation(currentTime, outTransformation, 1f)
    }
    open fun getTransformation(currentTime: Long, outTransformation: android.view.animation.Transformation, scale: Float): Boolean {
        if (startTimeValue < 0L) startTimeValue = currentTime
        var elapsed = currentTime - startTimeValue - startOffset
        val dur = if (scale > 0f) (durationValue / scale).toLong() else durationValue
        if (!listenerStarted) { listenerStarted = true; startedValue = true; listener?.onAnimationStart(this) }
        if (dur <= 0L) {
            applyTransformation(1f, outTransformation)
            if (!listenerEnded) { listenerEnded = true; endedValue = true; moreValue = false; listener?.onAnimationEnd(this) }
            return false
        }
        if (elapsed < 0L) elapsed = 0L
        var fraction = elapsed.toFloat() / dur
        if (fraction >= 1f) {
            if (repeatCount == INFINITE) {
                fraction = fraction % 1f
            } else {
                fraction = 1f
                endedValue = true
            }
        }
        val interp = interpolator
        var t = if (interp != null) interp.getInterpolation(fraction) else fraction
        if (repeatMode == REVERSE && (cyclesDone % 2) == 1) t = 1f - t
        lastFraction = t
        applyTransformation(t, outTransformation)
        if (endedValue && !listenerEnded) { listenerEnded = true; moreValue = false; listener?.onAnimationEnd(this) }
        return moreValue
    }
    fun getLastFraction(): Float = lastFraction
    interface AnimationListener {
        fun onAnimationStart(animation: Animation?)
        fun onAnimationEnd(animation: Animation?)
        fun onAnimationRepeat(animation: Animation?)
    }
    companion object {
        const val INFINITE = -1
        const val RESTART = 1
        const val REVERSE = 2
        const val ABSOLUTE = 0
        const val RELATIVE_TO_SELF = 1
        const val RELATIVE_TO_PARENT = 2
        const val START_ON_FIRST_FRAME = -1
        const val ZORDER_BOTTOM = -1
        const val ZORDER_NORMAL = 0
        const val ZORDER_TOP = 1
    }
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
    private var changingConfiguration: Boolean = false
    constructor()
    override fun getInterpolation(input: Float): Float = input
    open fun setChangingConfiguration(b: Boolean) { changingConfiguration = b }
    open fun getChangingConfiguration(): Boolean = changingConfiguration
}

open class LinearInterpolator : BaseInterpolator {
    constructor() : super()
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : super()
    override fun getInterpolation(input: Float): Float = input.coerceIn(0f, 1f)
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
    private var controlX1: Float = 0f
    private var controlY1: Float = 0f
    private var controlX2: Float = 1f
    private var controlY2: Float = 1f
    constructor() : super()
    constructor(f: Float, f2: Float) : super() { controlX1 = f; controlY1 = f2 }
    constructor(f: Float, f2: Float, f3: Float, f4: Float) : super() { controlX1 = f; controlY1 = f2; controlX2 = f3; controlY2 = f4 }
    constructor(landroidgraphicspath: android.graphics.Path) : super()
    override fun getInterpolation(f: Float): Float {
        if (f <= 0f) return 0f
        if (f >= 1f) return 1f
        val t = f.coerceIn(0f, 1f)
        // Cubic Bezier (0,0)-(x1,y1)-(x2,y2)-(1,1): solve x(u)=t by bisection, then y(u).
        var lo = 0f; var hi = 1f; var u = t
        for (i in 0 until 24) {
            u = (lo + hi) * 0.5f
            val x = 3f * (1f - u) * (1f - u) * u * controlX1 + 3f * (1f - u) * u * u * controlX2 + u * u * u
            if (x < t) lo = u else hi = u
        }
        return 3f * (1f - u) * (1f - u) * u * controlY1 + 3f * (1f - u) * u * u * controlY2 + u * u * u
    }
}
