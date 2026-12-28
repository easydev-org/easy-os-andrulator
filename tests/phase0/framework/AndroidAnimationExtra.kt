package android.animation

open class LayoutTransition {
    constructor()
    fun enableTransitionType(transitionType: Int) { }
    fun disableTransitionType(transitionType: Int) { }
    fun setDuration(duration: Long) { }
    fun setAnimator(transitionType: Int, animator: Animator?) { }
    fun setStartDelay(transitionType: Int, delay: Long) { }
    companion object {
        const val CHANGE_APPEARING = 0
        const val CHANGE_DISAPPEARING = 1
        const val APPEARING = 2
        const val DISAPPEARING = 3
        const val CHANGING = 4
    }
}
