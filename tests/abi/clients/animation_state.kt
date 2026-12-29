// ABI client: android.animation real state through the public SDK surface
// (ValueAnimator float/int/object values + animated value + update listeners +
// reverse + static duration scale/frame delay, ObjectAnimator setup*Values /
// property name, AnimatorSet reverse/setup*Values, PropertyValuesHolder
// converter, LayoutTransition enable/disable/duration/animator/startDelay,
// AnimatorListenerAdapter callbacks).
fun main() {
    // ValueAnimator float values + animated value + update listeners
    val va = android.animation.ValueAnimator.ofFloat(0f, 10f, 20f)
    var updates = 0
    va.addUpdateListener(object : android.animation.ValueAnimator.AnimatorUpdateListener {
        override fun onAnimationUpdate(animation: android.animation.ValueAnimator) { updates++ }
    })
    println("va.values=" + va.getValues().size + " start=" + va.getAnimatedValue())
    va.start()
    println("va.afterStart=" + va.getAnimatedValue() + " updates=" + updates + " started=" + va.isStarted() + " running=" + va.isRunning())
    va.end()
    println("va.afterEnd=" + va.getAnimatedValue() + " updates=" + updates)

    // Int values + reverse
    val vi = android.animation.ValueAnimator.ofInt(0, 100)
    vi.start(); vi.end()
    println("vi.values=" + vi.getValues().size + " value=" + vi.getAnimatedValue())
    vi.reverse()
    vi.start(); vi.end()
    println("vi.afterReverse=" + vi.getAnimatedValue())

    // Object values with evaluator
    val vo = android.animation.ValueAnimator.ofObject(object : android.animation.TypeEvaluator<String> {
        override fun evaluate(fraction: Float, startValue: String?, endValue: String?): String = (startValue ?: "") + (endValue ?: "")
    }, "a", "b")
    vo.end()
    println("vo.values=" + vo.getValues().size + " value=" + vo.getAnimatedValue())

    // Static duration scale listeners + frame delay
    val l = object : android.animation.ValueAnimator.DurationScaleChangeListener {
        override fun onChanged(scale: Float) { }
    }
    println("va.scale=" + android.animation.ValueAnimator.registerDurationScaleChangeListener(l) + "," + android.animation.ValueAnimator.registerDurationScaleChangeListener(l) + " unreg=" + android.animation.ValueAnimator.unregisterDurationScaleChangeListener(l) + "," + android.animation.ValueAnimator.unregisterDurationScaleChangeListener(l))
    android.animation.ValueAnimator.setFrameDelay(16L)
    println("va.frameDelay=" + android.animation.ValueAnimator.getFrameDelay())

    // ObjectAnimator
    val oa = android.animation.ObjectAnimator.ofFloat(null, "alpha", 0f, 1f)
    oa.setupStartValues(); oa.setupEndValues()
    println("oa.prop=" + oa.getPropertyName() + " values=" + oa.getValues().size)

    // AnimatorSet
    val set = android.animation.AnimatorSet()
    val c1 = android.animation.ValueAnimator.ofFloat(0f, 1f)
    val c2 = android.animation.ValueAnimator.ofFloat(0f, 2f)
    set.playTogether(c1, c2)
    set.setupStartValues(); set.setupEndValues(); set.reverse()
    println("set.children=" + set.getChildAnimations().size + " same=" + (set.getChildAnimations()[0] === c1))

    // PropertyValuesHolder
    val pvh = android.animation.PropertyValuesHolder.ofFloat("x", 1f, 2f)
    pvh.setFloatValues(3f, 4f)
    println("pvh.name=" + pvh.getPropertyName())

    // LayoutTransition
    val lt = android.animation.LayoutTransition()
    lt.enableTransitionType(android.animation.LayoutTransition.APPEARING)
    lt.enableTransitionType(android.animation.LayoutTransition.DISAPPEARING)
    lt.disableTransitionType(android.animation.LayoutTransition.DISAPPEARING)
    lt.setDuration(250L)
    lt.setDuration(android.animation.LayoutTransition.APPEARING, 100L)
    lt.setStartDelay(android.animation.LayoutTransition.APPEARING, 20L)
    val la = android.animation.ValueAnimator.ofFloat(0f, 1f)
    lt.setAnimator(android.animation.LayoutTransition.APPEARING, la)
    println("lt=" + lt.isTransitionTypeEnabled(android.animation.LayoutTransition.APPEARING) + "," + lt.isTransitionTypeEnabled(android.animation.LayoutTransition.DISAPPEARING) + " dur=" + lt.getDuration(android.animation.LayoutTransition.APPEARING) + " delay=" + lt.getStartDelay(android.animation.LayoutTransition.APPEARING) + " anim=" + (lt.getAnimator(android.animation.LayoutTransition.APPEARING) === la))

    // AnimatorListenerAdapter
    var start = 0; var end = 0
    val adapter = object : android.animation.AnimatorListenerAdapter() {
        override fun onAnimationStart(animation: android.animation.Animator) { start++ }
        override fun onAnimationEnd(animation: android.animation.Animator) { end++ }
    }
    va.addListener(adapter)
    va.start(); va.end()
    println("adapter=" + start + "," + end)

    println("END")
}
