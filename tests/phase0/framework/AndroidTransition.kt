package android.transition

open class Transition {
    constructor()
    open fun setDuration(duration: Long): Transition = this
    open fun getDuration(): Long = 0L
    open fun setStartDelay(delay: Long): Transition = this
    open fun setInterpolator(interpolator: android.animation.TimeInterpolator?): Transition = this
    open fun addTarget(target: android.view.View?) { }
    open fun addTarget(targetId: Int) { }
    open fun addListener(listener: Any?) { }
    open fun removeListener(listener: Any?) { }
    open fun setPathMotion(pathMotion: Any?) { }
}

open class TransitionSet : Transition {
    constructor()
    fun addTransition(transition: Transition?): TransitionSet = this
    fun removeTransition(transition: Transition?): TransitionSet = this
    override fun setDuration(duration: Long): TransitionSet = this
    override fun setInterpolator(interpolator: android.animation.TimeInterpolator?): TransitionSet = this
    override fun setStartDelay(delay: Long): TransitionSet = this
    fun setOrdering(ordering: Int): TransitionSet = this
    companion object {
        const val ORDERING_SEQUENTIAL = 1
        const val ORDERING_TOGETHER = 0
    }
}

open class TransitionManager {
    constructor()
    open fun setTransition(fromScene: Any?, toScene: Any?, transition: Transition?) { }
    open fun setTransition(scene: Any?, transition: Transition?) { }
    open fun transitionTo(scene: Any?) { }
    companion object {
        @JvmStatic fun beginDelayedTransition(sceneRoot: android.view.ViewGroup?) { }
        @JvmStatic fun beginDelayedTransition(sceneRoot: android.view.ViewGroup?, transition: Transition?) { }
        @JvmStatic fun endTransitions(sceneRoot: android.view.ViewGroup?) { }
    }
}
