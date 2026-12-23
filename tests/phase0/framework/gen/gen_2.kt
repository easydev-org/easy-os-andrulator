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

open class ValueAnimator {
    constructor()
    open fun addListener(landroidanimationanimatoranimatorlistener: android.animation.Animator.AnimatorListener): Unit { }
    open fun addUpdateListener(landroidanimationvalueanimatoranimatorupdatelistener: android.animation.ValueAnimator.AnimatorUpdateListener): Unit { }
    open fun getAnimatedFraction(): Float = 0f
    open fun setDuration(j: Long): android.animation.ValueAnimator = Stub.make("Landroid/animation/ValueAnimator;", 2) as android.animation.ValueAnimator
    open fun start(): Unit { }
    companion object {
        @JvmStatic fun ofFloat(f: FloatArray): android.animation.ValueAnimator = Stub.make("Landroid/animation/ValueAnimator;", 3) as android.animation.ValueAnimator
    }

    open class AnimatorUpdateListener {
        constructor()
    }
}
