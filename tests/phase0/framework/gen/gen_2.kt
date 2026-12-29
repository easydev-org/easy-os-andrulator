package android.animation

import andru.stub.Stub

open class Animator {
    private var durationValue: Long = 300L
    private var startDelayValue: Long = 0L
    private var interpolatorValue: TimeInterpolator? = null
    private var targetValue: Any? = null
    private var startedValue: Boolean = false
    private var runningValue: Boolean = false
    private var pausedValue: Boolean = false
    protected val listenerList: ArrayList<AnimatorListener> = ArrayList()
    private val pauseListenerList: ArrayList<AnimatorPauseListener> = ArrayList()
    constructor()

    interface AnimatorListener {
        fun onAnimationStart(animation: Animator?)
        fun onAnimationEnd(animation: Animator?)
        fun onAnimationCancel(animation: Animator?)
        fun onAnimationRepeat(animation: Animator?)
    }

    interface AnimatorPauseListener {
        fun onAnimationPause(animation: Animator?)
        fun onAnimationResume(animation: Animator?)
    }

    open fun setDuration(duration: Long): Animator { durationValue = duration; return this }
    open fun getDuration(): Long = durationValue
    open fun setStartDelay(startDelay: Long) { startDelayValue = startDelay }
    open fun getStartDelay(): Long = startDelayValue
    open fun setInterpolator(value: TimeInterpolator?) { interpolatorValue = value }
    open fun getInterpolator(): TimeInterpolator? = interpolatorValue
    open fun setTarget(target: Any?) { targetValue = target }
    open fun getTarget(): Any? = targetValue
    open fun addListener(listener: AnimatorListener?) { if (listener != null && !listenerList.contains(listener)) listenerList.add(listener) }
    open fun removeListener(listener: AnimatorListener?) { listenerList.remove(listener) }
    open fun removeAllListeners() { listenerList.clear() }
    open fun getListeners(): ArrayList<AnimatorListener> = ArrayList(listenerList)
    open fun addPauseListener(listener: AnimatorPauseListener?) { if (listener != null && !pauseListenerList.contains(listener)) pauseListenerList.add(listener) }
    open fun removePauseListener(listener: AnimatorPauseListener?) { pauseListenerList.remove(listener) }
    protected fun beginRunning() { startedValue = true; runningValue = true; pausedValue = false }
    protected fun finishRunning() { runningValue = false; startedValue = false; pausedValue = false }
    protected fun dispatchStart() { for (l in ArrayList(listenerList)) l.onAnimationStart(this) }
    protected fun dispatchEnd() { for (l in ArrayList(listenerList)) l.onAnimationEnd(this) }
    // Single-threaded VM: animations complete synchronously (notify start then
    // end) so listener-driven flows (e.g. leanback onboarding animations) run.
    open fun start() {
        if (startedValue) return
        beginRunning()
        dispatchStart()
        if (runningValue) {
            finishRunning()
            dispatchEnd()
        }
    }
    open fun cancel() { if (startedValue) { finishRunning(); for (l in ArrayList(listenerList)) l.onAnimationCancel(this) } else finishRunning() }
    open fun end() {
        val wasStarted = startedValue
        if (!wasStarted) dispatchStart()
        finishRunning()
        if (!wasStarted || !pausedValue) dispatchEnd()
    }
    open fun pause() { if (startedValue && !pausedValue) pausedValue = true }
    open fun resume() { if (startedValue && pausedValue) pausedValue = false }
    open fun isRunning(): Boolean = runningValue
    open fun isStarted(): Boolean = startedValue
    open fun isPaused(): Boolean = pausedValue
    open fun getTotalDuration(): Long = durationValue + startDelayValue
    open fun clone(): Animator = Animator().also { it.durationValue = durationValue; it.startDelayValue = startDelayValue; it.interpolatorValue = interpolatorValue; it.targetValue = targetValue }
}

open class AnimatorListenerAdapter : Animator.AnimatorListener {
    constructor()
    override fun onAnimationStart(animation: Animator?) { }
    override fun onAnimationEnd(animation: Animator?) { }
    override fun onAnimationCancel(animation: Animator?) { }
    override fun onAnimationRepeat(animation: Animator?) { }
}

interface TimeInterpolator {
    fun getInterpolation(input: Float): Float
}

open class StateListAnimator {
    private val states: ArrayList<Pair<IntArray, Animator?>> = ArrayList()
    constructor()
    open fun addState(stateSpec: IntArray, animator: Animator?) { states.add(Pair(stateSpec, animator)) }
    open fun jumpToCurrentState() { }
    open fun clone(): android.animation.StateListAnimator = StateListAnimator()
}

interface TypeEvaluator<T> {
    fun evaluate(fraction: Float, startValue: T?, endValue: T?): T?
}

abstract class TypeConverter<T, V> {
    constructor()
    abstract fun convert(value: T?): V?
}

open class FloatEvaluator : TypeEvaluator<Number> {
    constructor()
    override fun evaluate(fraction: Float, startValue: Number?, endValue: Number?): Number? {
        val start = startValue?.toFloat() ?: 0f
        val end = endValue?.toFloat() ?: 0f
        return start + fraction * (end - start)
    }
}

open class ArgbEvaluator : TypeEvaluator<Int> {
    constructor()
    override fun evaluate(fraction: Float, startValue: Int?, endValue: Int?): Int? {
        val start = startValue ?: 0
        val end = endValue ?: 0
        val sa = (start ushr 24) and 0xff; val sr = (start ushr 16) and 0xff; val sg = (start ushr 8) and 0xff; val sb = start and 0xff
        val ea = (end ushr 24) and 0xff; val er = (end ushr 16) and 0xff; val eg = (end ushr 8) and 0xff; val eb = end and 0xff
        val a = (sa + ((ea - sa) * fraction).toInt()) and 0xff
        val r = (sr + ((er - sr) * fraction).toInt()) and 0xff
        val g = (sg + ((eg - sg) * fraction).toInt()) and 0xff
        val b = (sb + ((eb - sb) * fraction).toInt()) and 0xff
        return (a shl 24) or (r shl 16) or (g shl 8) or b
    }
}

open class Keyframe {
    private var fractionValue: Float = 0f
    private var valueValue: Any? = null
    private var interpolatorValue: TimeInterpolator? = null
    private var typeValue: Class<*>? = null
    constructor()
    open fun getFraction(): Float = fractionValue
    open fun setFraction(fraction: Float) { fractionValue = fraction }
    open fun getValue(): Any? = valueValue
    open fun setValue(value: Any?) { valueValue = value }
    open fun getInterpolator(): TimeInterpolator? = interpolatorValue
    open fun setInterpolator(interpolator: TimeInterpolator?) { interpolatorValue = interpolator }
    open fun getType(): Class<*>? = typeValue
    open fun hasValue(): Boolean = valueValue != null
    companion object {
        @JvmStatic fun ofFloat(fraction: Float): Keyframe = Keyframe().also { it.setFraction(fraction) }
        @JvmStatic fun ofFloat(fraction: Float, value: Float): Keyframe = Keyframe().also { it.setFraction(fraction); it.setValue(value) }
        @JvmStatic fun ofInt(fraction: Float): Keyframe = Keyframe().also { it.setFraction(fraction) }
        @JvmStatic fun ofInt(fraction: Float, value: Int): Keyframe = Keyframe().also { it.setFraction(fraction); it.setValue(value) }
        @JvmStatic fun ofObject(fraction: Float): Keyframe = Keyframe().also { it.setFraction(fraction) }
        @JvmStatic fun ofObject(fraction: Float, value: Any?): Keyframe = Keyframe().also { it.setFraction(fraction); it.setValue(value) }
    }
}

open class PropertyValuesHolder {
    private var propertyNameValue: String? = null
    private var propertyValue: android.util.Property<*, *>? = null
    private var values: Any? = null
    private var evaluatorValue: TypeEvaluator<*>? = null
    private var converterValue: TypeConverter<*, *>? = null
    constructor()
    open fun getPropertyName(): String? = propertyNameValue
    open fun setProperty(property: android.util.Property<*, *>?) { propertyValue = property; if (property != null) propertyNameValue = property.getName() }
    open fun getProperty(): android.util.Property<*, *>? = propertyValue
    open fun setEvaluator(evaluator: TypeEvaluator<*>?) { evaluatorValue = evaluator }
    open fun getEvaluator(): TypeEvaluator<*>? = evaluatorValue
    open fun setConverter(converter: TypeConverter<*, *>?) { converterValue = converter }
    open fun getConverter(): TypeConverter<*, *>? = converterValue
    fun getValues(): Any? = values
    open fun setIntValues(vararg values: Int) { this.values = values }
    open fun setFloatValues(vararg values: Float) { this.values = values }
    open fun setObjectValues(vararg values: Any?) { this.values = values }
    open fun setKeyframes(vararg values: Keyframe) { this.values = values }
    open fun clone(): PropertyValuesHolder = PropertyValuesHolder().also { it.propertyNameValue = propertyNameValue; it.propertyValue = propertyValue; it.values = values; it.evaluatorValue = evaluatorValue }
    companion object {
        @JvmStatic fun ofFloat(propertyName: String?, vararg values: Float): PropertyValuesHolder = PropertyValuesHolder().also { it.propertyNameValue = propertyName; it.values = values }
        @JvmStatic fun ofFloat(property: android.util.Property<*, *>?, vararg values: Float): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property); it.values = values }
        @JvmStatic fun ofInt(propertyName: String?, vararg values: Int): PropertyValuesHolder = PropertyValuesHolder().also { it.propertyNameValue = propertyName; it.values = values }
        @JvmStatic fun ofInt(property: android.util.Property<*, *>?, vararg values: Int): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property); it.values = values }
        @JvmStatic fun ofObject(propertyName: String?, evaluator: TypeEvaluator<*>?, vararg values: Any?): PropertyValuesHolder = PropertyValuesHolder().also { it.propertyNameValue = propertyName; it.evaluatorValue = evaluator; it.values = values }
        @JvmStatic fun ofObject(property: android.util.Property<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property); it.evaluatorValue = evaluator; it.values = values }
        @JvmStatic fun ofObject(property: android.util.Property<*, *>?, converter: TypeConverter<*, *>?, path: android.graphics.Path?): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property) }
        @JvmStatic fun ofObject(property: android.util.Property<*, *>?, converter: TypeConverter<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property); it.evaluatorValue = evaluator; it.values = values }
        @JvmStatic fun ofKeyframe(propertyName: String?, vararg values: Keyframe): PropertyValuesHolder = PropertyValuesHolder().also { it.propertyNameValue = propertyName; it.values = values }
        @JvmStatic fun ofKeyframe(property: android.util.Property<*, *>?, vararg values: Keyframe): PropertyValuesHolder = PropertyValuesHolder().also { it.setProperty(property); it.values = values }
    }
}

open class ValueAnimator : Animator() {
    private var fractionValue: Float = 0f
    private var updateListeners: ArrayList<ValueAnimator.AnimatorUpdateListener> = ArrayList()
    private var repeatCountValue: Int = 0
    private var repeatModeValue: Int = 0
    private var valuesValue: Array<PropertyValuesHolder> = emptyArray()
    private var evaluatorValue: TypeEvaluator<*>? = null
    private var floatValuesValue: FloatArray = FloatArray(0)
    private var intValuesValue: IntArray = IntArray(0)
    private var objectValuesValue: Array<Any?> = emptyArray()
    private var reversedValue: Boolean = false

    interface AnimatorUpdateListener {
        fun onAnimationUpdate(animation: ValueAnimator?)
    }

    interface DurationScaleChangeListener {
        fun onChanged(scale: Float)
    }

    open fun addUpdateListener(l: ValueAnimator.AnimatorUpdateListener?) { if (l != null) updateListeners.add(l) }
    open fun removeUpdateListener(l: ValueAnimator.AnimatorUpdateListener?) { updateListeners.remove(l) }
    open fun removeAllUpdateListeners() { updateListeners.clear() }
    open fun getAnimatedFraction(): Float = fractionValue
    open fun getAnimatedValue(): Any? {
        val f = fractionValue
        if (floatValuesValue.isNotEmpty()) {
            if (floatValuesValue.size == 1) return floatValuesValue[0]
            val idx = (f * (floatValuesValue.size - 1)).toInt().coerceIn(0, floatValuesValue.size - 2)
            val local = f * (floatValuesValue.size - 1) - idx
            return floatValuesValue[idx] + local * (floatValuesValue[idx + 1] - floatValuesValue[idx])
        }
        if (intValuesValue.isNotEmpty()) {
            if (intValuesValue.size == 1) return intValuesValue[0]
            val idx = (f * (intValuesValue.size - 1)).toInt().coerceIn(0, intValuesValue.size - 2)
            val local = f * (intValuesValue.size - 1) - idx
            return (intValuesValue[idx] + local * (intValuesValue[idx + 1] - intValuesValue[idx])).toInt()
        }
        if (objectValuesValue.isNotEmpty()) {
            if (objectValuesValue.size == 1) return objectValuesValue[0]
            val ev = evaluatorValue ?: return objectValuesValue[0]
            @Suppress("UNCHECKED_CAST")
            val gen = ev as TypeEvaluator<Any?>
            return gen.evaluate(f, objectValuesValue[0], objectValuesValue[objectValuesValue.size - 1])
        }
        return null
    }
    fun getAnimatedValue(propertyName: String?): Any? {
        if (propertyName == null) return getAnimatedValue()
        return getAnimatedValue()
    }
    fun getFloatValues(): FloatArray = floatValuesValue
    fun getIntValues(): IntArray = intValuesValue
    fun getObjectValues(): Array<Any?> = objectValuesValue
    fun isReversed(): Boolean = reversedValue
    override fun setDuration(j: Long): ValueAnimator { super.setDuration(j); return this }
    override fun setStartDelay(d: Long) { super.setStartDelay(d) }
    override fun getStartDelay(): Long = super.getStartDelay()
    override fun setInterpolator(i: TimeInterpolator?) { super.setInterpolator(i) }
    override fun getInterpolator(): TimeInterpolator? = super.getInterpolator()
    open fun setRepeatCount(c: Int) { repeatCountValue = c }
    open fun getRepeatCount(): Int = repeatCountValue
    open fun setRepeatMode(m: Int) { repeatModeValue = m }
    open fun getRepeatMode(): Int = repeatModeValue
    open fun getValues(): Array<PropertyValuesHolder> = valuesValue
    open fun setValues(vararg values: PropertyValuesHolder) { valuesValue = values as Array<PropertyValuesHolder> }
    open fun setFloatValues(vararg values: Float) {
        floatValuesValue = values; intValuesValue = IntArray(0); objectValuesValue = emptyArray()
        valuesValue = arrayOf(PropertyValuesHolder.ofFloat("", *values))
    }
    open fun setIntValues(vararg values: Int) {
        intValuesValue = values; floatValuesValue = FloatArray(0); objectValuesValue = emptyArray()
        valuesValue = arrayOf(PropertyValuesHolder.ofInt("", *values))
    }
    open fun setObjectValues(vararg values: Any?) {
        objectValuesValue = values as Array<Any?>; floatValuesValue = FloatArray(0); intValuesValue = IntArray(0)
        valuesValue = arrayOf(PropertyValuesHolder.ofObject("", evaluatorValue, *values))
    }
    open fun setEvaluator(evaluator: TypeEvaluator<*>?) { evaluatorValue = evaluator }
    open fun getEvaluator(): TypeEvaluator<*>? = evaluatorValue
    private fun dispatchUpdate() { for (l in ArrayList(updateListeners)) l.onAnimationUpdate(this) }
    override fun start() {
        fractionValue = if (reversedValue) 1f else 0f
        super.start()
        if (!updateListeners.isEmpty()) { fractionValue = if (reversedValue) 0f else 1f; dispatchUpdate() }
    }
    override fun cancel() { super.cancel() }
    override fun end() { fractionValue = if (reversedValue) 0f else 1f; super.end(); dispatchUpdate() }
    open fun reverse() { reversedValue = !reversedValue }
    companion object {
        @JvmStatic fun ofFloat(vararg values: Float): ValueAnimator = ValueAnimator().also { it.setFloatValues(*values) }
        @JvmStatic fun ofInt(vararg values: Int): ValueAnimator = ValueAnimator().also { it.setIntValues(*values) }
        @JvmStatic fun ofArgb(vararg values: Int): ValueAnimator = ValueAnimator().also { it.setIntValues(*values) }
        @JvmStatic fun ofObject(evaluator: TypeEvaluator<*>?, vararg values: Any?): ValueAnimator = ValueAnimator().also { it.evaluatorValue = evaluator; it.setObjectValues(*values) }
        @JvmStatic fun areAnimatorsEnabled(): Boolean = true
        @JvmStatic fun getDurationScale(): Float = 1f
        @JvmStatic fun setDurationScale(scale: Float): Boolean = true
        private var frameDelayValue: Long = 10L
        private var durationScaleValue: Float = 1f
        private val durationScaleListeners: ArrayList<DurationScaleChangeListener> = ArrayList()
        @JvmStatic fun getFrameDelay(): Long = frameDelayValue
        @JvmStatic fun setFrameDelay(delay: Long) { frameDelayValue = delay }
        @JvmStatic fun registerDurationScaleChangeListener(l: DurationScaleChangeListener?): Boolean {
            if (l == null || durationScaleListeners.contains(l)) return false
            durationScaleListeners.add(l); return true
        }
        @JvmStatic fun unregisterDurationScaleChangeListener(l: DurationScaleChangeListener?): Boolean {
            if (l == null) return false
            return durationScaleListeners.remove(l)
        }
        fun getDurationScaleListenerCount(): Int = durationScaleListeners.size
        fun getDurationScaleValue(): Float = durationScaleValue
    }
}

open class ObjectAnimator : ValueAnimator() {
    private var propertyNameValue: String? = null
    private var propertyValue: android.util.Property<*, *>? = null
    private var autoCancel: Boolean = true
    private var valuesArray: Any? = null

    open fun getPropertyName(): String? = propertyNameValue
    open fun setPropertyName(name: String?) { propertyNameValue = name }
    open fun getProperty(): android.util.Property<*, *>? = propertyValue
    open fun setProperty(property: android.util.Property<*, *>?) { propertyValue = property; if (property != null) propertyNameValue = property.getName() }
    override fun setTarget(target: Any?) { super.setTarget(target) }
    override fun getTarget(): Any? = super.getTarget()
    override fun setDuration(j: Long): ObjectAnimator { super.setDuration(j); return this }
    open fun setAutoCancel(cancel: Boolean) { autoCancel = cancel }
    override fun setEvaluator(evaluator: TypeEvaluator<*>?) { super.setEvaluator(evaluator) }
    override fun setFloatValues(vararg values: Float) { valuesArray = values; super.setFloatValues(*values) }
    override fun setIntValues(vararg values: Int) { valuesArray = values; super.setIntValues(*values) }
    override fun setObjectValues(vararg values: Any?) { valuesArray = values as Array<Any?>; super.setObjectValues(*values) }
    override fun setValues(vararg values: PropertyValuesHolder) { super.setValues(*values) }
    override fun start() { super.start() }
    override fun cancel() { super.cancel() }
    override fun end() { super.end() }
    override fun isStarted(): Boolean = super.isStarted()
    override fun isRunning(): Boolean = super.isRunning()
    override fun reverse() { super.reverse(); reversedObjectValue = !reversedObjectValue }
    private var reversedObjectValue: Boolean = false
    private var setupStartCount: Int = 0
    private var setupEndCount: Int = 0
    open fun setupStartValues() { setupStartCount++ }
    open fun setupEndValues() { setupEndCount++ }
    fun getSetupStartCount(): Int = setupStartCount
    fun getSetupEndCount(): Int = setupEndCount
    fun isReversedObject(): Boolean = reversedObjectValue
    override fun clone(): ObjectAnimator = ObjectAnimator().also { it.propertyNameValue = propertyNameValue; it.propertyValue = propertyValue; it.setTarget(getTarget()); it.setDuration(getDuration()) }
    override fun toString(): String = "ObjectAnimator@" + hashCode().toString(16) + "{target=" + getTarget() + ", property=" + propertyNameValue + "}"
    companion object {
        @JvmStatic fun ofFloat(target: Any?, property: android.util.Property<*, *>?, vararg values: Float): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property); it.setFloatValues(*values) }
        @JvmStatic fun ofFloat(target: Any?, propertyName: String?, vararg values: Float): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName); it.setFloatValues(*values) }
        @JvmStatic fun ofInt(target: Any?, property: android.util.Property<*, *>?, vararg values: Int): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property); it.setIntValues(*values) }
        @JvmStatic fun ofInt(target: Any?, propertyName: String?, vararg values: Int): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName); it.setIntValues(*values) }
        @JvmStatic fun ofArgb(target: Any?, property: android.util.Property<*, *>?, vararg values: Int): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property); it.setIntValues(*values) }
        @JvmStatic fun ofArgb(target: Any?, propertyName: String?, vararg values: Int): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName); it.setIntValues(*values) }
        @JvmStatic fun ofObject(target: Any?, property: android.util.Property<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property); it.setEvaluator(evaluator); it.setObjectValues(*values) }
        @JvmStatic fun ofObject(target: Any?, propertyName: String?, evaluator: TypeEvaluator<*>?, vararg values: Any?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName); it.setEvaluator(evaluator); it.setObjectValues(*values) }
        @JvmStatic fun ofObject(target: Any?, property: android.util.Property<*, *>?, converter: TypeConverter<*, *>?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property) }
        @JvmStatic fun ofObject(target: Any?, property: android.util.Property<*, *>?, converter: TypeConverter<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property); it.setEvaluator(evaluator); it.setObjectValues(*values) }
        @JvmStatic fun ofObject(target: Any?, propertyName: String?, converter: TypeConverter<*, *>?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofPropertyValuesHolder(target: Any?, vararg values: PropertyValuesHolder): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setValues(*values) }
        @JvmStatic fun ofFloat(target: Any?, property: android.util.Property<*, *>?, property2: android.util.Property<*, *>?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property) }
        @JvmStatic fun ofFloat(target: Any?, propertyName: String?, propertyName2: String?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofInt(target: Any?, property: android.util.Property<*, *>?, property2: android.util.Property<*, *>?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setProperty(property) }
        @JvmStatic fun ofInt(target: Any?, propertyName: String?, propertyName2: String?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiFloat(target: Any?, propertyName: String?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiFloat(target: Any?, propertyName: String?, values: Array<FloatArray>?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiFloat(target: Any?, propertyName: String?, converter: TypeConverter<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiInt(target: Any?, propertyName: String?, path: android.graphics.Path?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiInt(target: Any?, propertyName: String?, values: Array<IntArray>?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
        @JvmStatic fun ofMultiInt(target: Any?, propertyName: String?, converter: TypeConverter<*, *>?, evaluator: TypeEvaluator<*>?, vararg values: Any?): ObjectAnimator = ObjectAnimator().also { it.setTarget(target); it.setPropertyName(propertyName) }
    }
}

open class AnimatorSet : Animator() {
    private val childAnimations: ArrayList<Animator> = ArrayList()
    private var currentPlayTime: Long = 0L

    inner class Builder internal constructor() {
        constructor(set: AnimatorSet) : this()
        open fun with(animator: Animator?): Builder { if (animator != null) addChild(animator); return this }
        open fun before(animator: Animator?): Builder { if (animator != null) addChild(animator); return this }
        open fun after(animator: Animator?): Builder { if (animator != null) addChild(animator); return this }
        open fun after(delay: Long): Builder = this
    }

    private fun addChild(animator: Animator) { if (!childAnimations.contains(animator)) childAnimations.add(animator) }
    open fun getChildAnimations(): ArrayList<Animator> = childAnimations
    open fun play(animator: Animator?): Builder { if (animator != null) addChild(animator); return Builder() }
    open fun playSequentially(items: Array<out Animator?>?) { if (items != null) for (a in items) if (a != null) addChild(a) }
    open fun playSequentially(items: List<Animator?>?) { if (items != null) for (a in items) if (a != null) addChild(a) }
    open fun playTogether(items: Collection<Animator?>?) { if (items != null) for (a in items) if (a != null) addChild(a) }
    open fun playTogether(vararg items: Animator?) { for (a in items) if (a != null) addChild(a) }
    open fun setCurrentPlayTime(playTime: Long) { currentPlayTime = playTime }
    open fun getCurrentPlayTime(): Long = currentPlayTime
    override fun getDuration(): Long { var m = 0L; for (a in childAnimations) { val d = a.getDuration(); if (d > m) m = d }; return m }
    override fun setDuration(duration: Long): AnimatorSet { super.setDuration(duration); for (a in childAnimations) a.setDuration(duration); return this }
    override fun setInterpolator(interpolator: TimeInterpolator?) { super.setInterpolator(interpolator); for (a in childAnimations) a.setInterpolator(interpolator) }
    override fun setTarget(target: Any?) { super.setTarget(target); for (a in childAnimations) a.setTarget(target) }
    override fun getTotalDuration(): Long { var m = 0L; for (a in childAnimations) { val d = a.getTotalDuration(); if (d > m) m = d }; return m }
    override fun start() {
        if (isStarted()) return
        beginRunning()
        dispatchStart()
        for (a in childAnimations) a.start()
        if (isRunning()) {
            finishRunning()
            dispatchEnd()
        }
    }
    override fun cancel() { for (a in childAnimations) a.cancel(); super.cancel() }
    override fun end() { for (a in childAnimations) a.end(); super.end() }
    override fun isRunning(): Boolean = super.isRunning()
    override fun isStarted(): Boolean = super.isStarted()
    private var reversedSetValue: Boolean = false
    open fun reverse() {
        reversedSetValue = !reversedSetValue
        for (a in childAnimations) { if (a is ValueAnimator) a.reverse() }
    }
    fun isReversedSet(): Boolean = reversedSetValue
    open fun setupStartValues() { for (a in childAnimations) { if (a is ValueAnimator) { /* no-op */ } } }
    open fun setupEndValues() { for (a in childAnimations) { if (a is ObjectAnimator) a.setupEndValues() else if (a is AnimatorSet) a.setupEndValues() } }
    override fun clone(): AnimatorSet { val s = AnimatorSet(); s.setDuration(getDuration()); return s }
    override fun toString(): String = "AnimatorSet@" + hashCode().toString(16) + "{size=" + childAnimations.size + "}"
}

open class AnimatorInflater {
    constructor()
    companion object {
        @JvmStatic fun loadAnimator(context: android.content.Context?, id: Int): Animator = ObjectAnimator()
        @JvmStatic fun loadStateListAnimator(context: android.content.Context?, id: Int): StateListAnimator = StateListAnimator()
    }
}
