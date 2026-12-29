package android.transition

open class Transition() {
    private var durationValue: Long = 300L
    private var startDelayValue: Long = 0L
    private var interpolatorValue: android.animation.TimeInterpolator? = null
    private var pathMotionValue: Any? = null
    private val targetIds: ArrayList<Int> = ArrayList()
    private val targetViews: ArrayList<android.view.View?> = ArrayList()
    private val listeners: ArrayList<TransitionListener?> = ArrayList()
    open fun setDuration(duration: Long): Transition { durationValue = duration; return this }
    open fun getDuration(): Long = durationValue
    open fun setStartDelay(delay: Long): Transition { startDelayValue = delay; return this }
    open fun getStartDelay(): Long = startDelayValue
    open fun setInterpolator(interpolator: android.animation.TimeInterpolator?): Transition { interpolatorValue = interpolator; return this }
    open fun getInterpolator(): android.animation.TimeInterpolator? = interpolatorValue
    open fun addTarget(target: android.view.View?) { if (target != null) targetViews.add(target) }
    open fun addTarget(targetId: Int) { if (!targetIds.contains(targetId)) targetIds.add(targetId) }
    open fun removeTarget(target: android.view.View?) { targetViews.remove(target) }
    open fun removeTarget(targetId: Int) { targetIds.remove(targetId) }
    open fun addListener(listener: Any?) { if (listener is TransitionListener && !listeners.contains(listener)) listeners.add(listener) }
    open fun removeListener(listener: Any?) { listeners.remove(listener) }
    fun getListenerCount(): Int = listeners.size
    fun getTargetIdCount(): Int = targetIds.size
    fun getTargetViewCount(): Int = targetViews.size
    fun hasTargetId(id: Int): Boolean = targetIds.contains(id)
    fun hasTargetView(v: android.view.View?): Boolean = targetViews.contains(v)
    open fun setPathMotion(pathMotion: Any?) { pathMotionValue = pathMotion }
    open fun getPathMotion(): Any? = pathMotionValue
    fun dispatchStart() { for (l in ArrayList(listeners)) try { l?.onTransitionStart(this) } catch (e: Throwable) { } }
    fun dispatchEnd() { for (l in ArrayList(listeners)) try { l?.onTransitionEnd(this) } catch (e: Throwable) { } }
    fun dispatchCancel() { for (l in ArrayList(listeners)) try { l?.onTransitionCancel(this) } catch (e: Throwable) { } }
    interface TransitionListener {
        fun onTransitionStart(transition: Transition?)
        fun onTransitionEnd(transition: Transition?)
        fun onTransitionCancel(transition: Transition?)
        fun onTransitionPause(transition: Transition?)
        fun onTransitionResume(transition: Transition?)
    }
}

open class TransitionSet : Transition() {
    private val transitions: ArrayList<Transition> = ArrayList()
    private var orderingValue: Int = ORDERING_TOGETHER
    fun addTransition(transition: Transition?): TransitionSet {
        if (transition != null && !transitions.contains(transition)) transitions.add(transition)
        return this
    }
    fun removeTransition(transition: Transition?): TransitionSet { transitions.remove(transition); return this }
    fun getTransitionCount(): Int = transitions.size
    fun getTransitionAt(i: Int): Transition? = transitions.getOrNull(i)
    override fun setDuration(duration: Long): TransitionSet {
        super.setDuration(duration)
        for (t in transitions) t.setDuration(duration)
        return this
    }
    override fun setInterpolator(interpolator: android.animation.TimeInterpolator?): TransitionSet {
        super.setInterpolator(interpolator)
        for (t in transitions) t.setInterpolator(interpolator)
        return this
    }
    override fun setStartDelay(delay: Long): TransitionSet {
        super.setStartDelay(delay)
        for (t in transitions) t.setStartDelay(delay)
        return this
    }
    fun setOrdering(ordering: Int): TransitionSet { orderingValue = ordering; return this }
    fun getOrdering(): Int = orderingValue
    companion object {
        const val ORDERING_SEQUENTIAL = 1
        const val ORDERING_TOGETHER = 0
    }
}

open class TransitionManager {
    private var defaultTransition: Transition? = null
    private val sceneTransitions: HashMap<Any?, Transition?> = HashMap()
    private val pairTransitions: HashMap<String, Transition?> = HashMap()
    private var currentScene: Any? = null
    private var lastTransition: Transition? = null
    private var transitionToCount: Int = 0
    constructor()
    open fun setTransition(fromScene: Any?, toScene: Any?, transition: Transition?) {
        pairTransitions[pairKey(fromScene, toScene)] = transition
        if (fromScene == null && toScene != null) sceneTransitions[toScene] = transition
    }
    open fun setTransition(scene: Any?, transition: Transition?) {
        if (scene == null) defaultTransition = transition else sceneTransitions[scene] = transition
    }
    open fun transitionTo(scene: Any?) {
        lastTransition = sceneTransitions[scene] ?: defaultTransition
        currentScene = scene
        transitionToCount++
        if (scene is Scene) { Scene.setCurrentScene(scene.getSceneRoot(), scene) }
    }
    fun getCurrentScene(): Any? = currentScene
    fun getLastTransition(): Transition? = lastTransition
    fun getTransitionFor(fromScene: Any?, toScene: Any?): Transition? = pairTransitions[pairKey(fromScene, toScene)]
    fun getTransitionFor(scene: Any?): Transition? = sceneTransitions[scene] ?: defaultTransition
    fun getDefaultTransition(): Transition? = defaultTransition
    fun getTransitionToCount(): Int = transitionToCount
    private fun pairKey(from: Any?, to: Any?): String = (from?.hashCode() ?: 0).toString() + "->" + (to?.hashCode() ?: 0).toString()
    companion object {
        private val pendingTransitions: HashMap<android.view.ViewGroup?, Transition?> = HashMap()
        private val endedManagers: ArrayList<TransitionManager> = ArrayList()
        @JvmStatic fun beginDelayedTransition(sceneRoot: android.view.ViewGroup?) { beginDelayedTransition(sceneRoot, null) }
        @JvmStatic fun beginDelayedTransition(sceneRoot: android.view.ViewGroup?, transition: Transition?) {
            if (sceneRoot == null) return
            pendingTransitions[sceneRoot] = transition ?: Transition()
        }
        @JvmStatic fun endTransitions(sceneRoot: android.view.ViewGroup?) {
            if (sceneRoot == null) return
            val t = pendingTransitions.remove(sceneRoot)
            if (t != null) { t.dispatchStart(); t.dispatchEnd() }
            endedManagers.add(TransitionManager())
        }
        fun hasPendingTransition(sceneRoot: android.view.ViewGroup?): Boolean = pendingTransitions.containsKey(sceneRoot)
        fun getPendingTransition(sceneRoot: android.view.ViewGroup?): Transition? = pendingTransitions[sceneRoot]
        fun getEndedCount(): Int = endedManagers.size
    }
}

open class TransitionValues {
    @JvmField val values: HashMap<String, Any?> = HashMap()
    @JvmField var view: android.view.View? = null
    constructor()
}

abstract class PathMotion {
    constructor()
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : this()
    abstract fun getPath(startX: Float, startY: Float, endX: Float, endY: Float): android.graphics.Path
}

open class Fade() : Transition() {
    private var fadeBehavior: Int = FADE_IN_OUT
    constructor(fadingEdge: Int) : this() { fadeBehavior = fadingEdge }
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : this() { }
    fun getFadeBehavior(): Int = fadeBehavior
    open fun captureStartValues(transitionValues: TransitionValues?) { }
    open fun captureEndValues(transitionValues: TransitionValues?) { }
    open fun onAppear(sceneRoot: android.view.ViewGroup?, view: android.view.View?, startValues: TransitionValues?, endValues: TransitionValues?): android.animation.Animator? = null
    open fun onDisappear(sceneRoot: android.view.ViewGroup?, view: android.view.View?, startValues: TransitionValues?, endValues: TransitionValues?): android.animation.Animator? = null
    companion object {
        const val FADE_IN = 1
        const val FADE_OUT = 2
        const val FADE_IN_OUT = 3
    }
}

open class Slide() : Transition() {
    private var slideEdgeValue: Int = 0x50
    constructor(slideEdge: Int) : this() { slideEdgeValue = slideEdge }
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : this() { }
    open fun setSlideEdge(slideEdge: Int) { slideEdgeValue = slideEdge }
    open fun getSlideEdge(): Int = slideEdgeValue
    open fun captureStartValues(transitionValues: TransitionValues?) { }
    open fun captureEndValues(transitionValues: TransitionValues?) { }
    open fun onAppear(sceneRoot: android.view.ViewGroup?, view: android.view.View?, startValues: TransitionValues?, endValues: TransitionValues?): android.animation.Animator? = null
    open fun onDisappear(sceneRoot: android.view.ViewGroup?, view: android.view.View?, startValues: TransitionValues?, endValues: TransitionValues?): android.animation.Animator? = null
}

open class ChangeBounds() : Transition() {
    private var resizeClipValue: Boolean = false
    private var reparentValue: Boolean = false
    constructor(context: android.content.Context?, attrs: android.util.AttributeSet?) : this() { }
    open fun getTransitionProperties(): Array<String> = emptyArray()
    open fun setResizeClip(resizeClip: Boolean) { resizeClipValue = resizeClip }
    open fun getResizeClip(): Boolean = resizeClipValue
    open fun setReparent(reparent: Boolean) { reparentValue = reparent }
    open fun captureStartValues(transitionValues: TransitionValues?) { }
    open fun captureEndValues(transitionValues: TransitionValues?) { }
    open fun createAnimator(sceneRoot: android.view.ViewGroup?, startValues: TransitionValues?, endValues: TransitionValues?): android.animation.Animator? = null
}

open class Scene {
    private val sceneRootValue: android.view.ViewGroup
    private var layoutValue: android.view.View? = null
    private var enterActionValue: Runnable? = null
    private var exitActionValue: Runnable? = null
    private var enterCount: Int = 0
    private var exitCount: Int = 0
    constructor(sceneRoot: android.view.ViewGroup) { sceneRootValue = sceneRoot }
    constructor(sceneRoot: android.view.ViewGroup, layout: android.view.View?) { sceneRootValue = sceneRoot; layoutValue = layout }
    constructor(sceneRoot: android.view.ViewGroup, layout: android.view.ViewGroup?) { sceneRootValue = sceneRoot; layoutValue = layout }
    open fun getSceneRoot(): android.view.ViewGroup = sceneRootValue
    open fun getLayout(): android.view.View? = layoutValue
    open fun exit() { exitCount++; exitActionValue?.run() }
    open fun enter() { enterCount++; enterActionValue?.run() }
    fun getEnterCount(): Int = enterCount
    fun getExitCount(): Int = exitCount
    open fun setEnterAction(action: Runnable?) { enterActionValue = action }
    open fun setExitAction(action: Runnable?) { exitActionValue = action }
    companion object {
        private val sceneForLayout: HashMap<Int, Scene> = HashMap()
        private val currentScenes: HashMap<android.view.ViewGroup, Scene> = HashMap()
        @JvmStatic fun getSceneForLayout(sceneRoot: android.view.ViewGroup, layoutId: Int, context: android.content.Context?): Scene {
            val key = (sceneRoot.hashCode() * 31) xor layoutId
            var s = sceneForLayout[key]
            if (s == null) { s = Scene(sceneRoot, null); sceneForLayout[key] = s }
            return s
        }
        @JvmStatic fun getCurrentScene(sceneRoot: android.view.ViewGroup?): Scene? = if (sceneRoot == null) null else currentScenes[sceneRoot]
        fun setCurrentScene(sceneRoot: android.view.ViewGroup?, scene: Scene?) { if (sceneRoot != null && scene != null) currentScenes[sceneRoot] = scene }
    }
}
