package android.animation

open class LayoutTransition {
    private val enabledTypes: HashSet<Int> = HashSet()
    private val durations: HashMap<Int, Long> = HashMap()
    private val startDelays: HashMap<Int, Long> = HashMap()
    private val animators: HashMap<Int, Animator?> = HashMap()
    private var defaultDuration: Long = 300L
    constructor()
    fun enableTransitionType(transitionType: Int) { enabledTypes.add(transitionType) }
    fun disableTransitionType(transitionType: Int) { enabledTypes.remove(transitionType) }
    fun isTransitionTypeEnabled(transitionType: Int): Boolean = enabledTypes.contains(transitionType)
    fun getEnabledTransitionTypes(): HashSet<Int> = HashSet(enabledTypes)
    fun setDuration(duration: Long) { defaultDuration = duration }
    fun getDuration(): Long = defaultDuration
    fun setDuration(transitionType: Int, duration: Long) { durations[transitionType] = duration }
    fun getDuration(transitionType: Int): Long = durations[transitionType] ?: defaultDuration
    fun setAnimator(transitionType: Int, animator: Animator?) { animators[transitionType] = animator }
    fun getAnimator(transitionType: Int): Animator? = animators[transitionType]
    fun setStartDelay(transitionType: Int, delay: Long) { startDelays[transitionType] = delay }
    fun getStartDelay(transitionType: Int): Long = startDelays[transitionType] ?: 0L
    companion object {
        const val CHANGE_APPEARING = 0
        const val CHANGE_DISAPPEARING = 1
        const val APPEARING = 2
        const val DISAPPEARING = 3
        const val CHANGING = 4
    }
}
