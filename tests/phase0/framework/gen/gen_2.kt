package android.animation

import andru.stub.Stub

open class Animator {
    constructor()

    open class AnimatorListener {
        constructor()
    }
}

open class AnimatorListenerAdapter {
    constructor()
}

open class TimeInterpolator {
    constructor()
}

open class StateListAnimator {
    private val states: ArrayList<Pair<IntArray, Animator?>> = ArrayList()
    constructor()
    open fun addState(stateSpec: IntArray, animator: Animator?) { states.add(Pair(stateSpec, animator)) }
    open fun jumpToCurrentState() { }
    open fun clone(): android.animation.StateListAnimator = StateListAnimator()
}

open class ValueAnimator {
    private var durationValue: Long = 300L
    private var fractionValue: Float = 0f
    private var listeners: ArrayList<Animator.AnimatorListener> = ArrayList()
    private var updateListeners: ArrayList<ValueAnimator.AnimatorUpdateListener> = ArrayList()
    constructor()
    open fun addListener(l: android.animation.Animator.AnimatorListener?) { if (l != null) listeners.add(l) }
    open fun removeListener(l: android.animation.Animator.AnimatorListener?) { listeners.remove(l) }
    open fun addUpdateListener(l: ValueAnimator.AnimatorUpdateListener?) { if (l != null) updateListeners.add(l) }
    open fun removeUpdateListener(l: ValueAnimator.AnimatorUpdateListener?) { updateListeners.remove(l) }
    open fun removeAllUpdateListeners() { updateListeners.clear() }
    open fun getAnimatedFraction(): Float = fractionValue
    open fun getAnimatedValue(): Any? = null
    open fun setDuration(j: Long): android.animation.ValueAnimator { durationValue = j; return this }
    open fun getDuration(): Long = durationValue
    open fun setStartDelay(d: Long): android.animation.ValueAnimator = this
    open fun setInterpolator(i: android.animation.TimeInterpolator?): android.animation.ValueAnimator = this
    open fun setRepeatCount(c: Int): android.animation.ValueAnimator = this
    open fun setRepeatMode(m: Int): android.animation.ValueAnimator = this
    open fun start(): Unit { fractionValue = 1f }
    open fun cancel() { }
    open fun end() { fractionValue = 1f }
    open fun isRunning(): Boolean = false
    open fun isStarted(): Boolean = false
    open fun pause() { }
    open fun resume() { }
    companion object {
        @JvmStatic fun ofFloat(f: FloatArray): android.animation.ValueAnimator = ValueAnimator()
        @JvmStatic fun ofInt(i: IntArray): android.animation.ValueAnimator = ValueAnimator()
        @JvmStatic fun ofArgb(i: IntArray): android.animation.ValueAnimator = ValueAnimator()
        @JvmStatic fun ofObject(evaluator: Any?, values: Array<Any?>): android.animation.ValueAnimator = ValueAnimator()
        @JvmStatic fun areAnimatorsEnabled(): Boolean = true
        @JvmStatic fun getDurationScale(): Float = 1f
        @JvmStatic fun setDurationScale(scale: Float): Boolean = true
    }

    open class AnimatorUpdateListener {
        constructor()
    }
}
