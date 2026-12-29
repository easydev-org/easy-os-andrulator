package android.util

open class Property<T, V : Any?>(private val type: Class<*>?, private val name: String) {
    open fun get(obj: T): V? = null
    open fun set(obj: T, value: V?) { }
    open fun getName(): String = name
    open fun getType(): Class<*>? = type
    open fun isReadOnly(): Boolean = false
    override fun toString(): String = "Property($name)"
    companion object {
        @JvmStatic fun <T, V : Any?> of(hostType: Class<T>?, valueType: Class<*>?, name: String?): Property<T, V> {
            val propName = name ?: ""
            return object : Property<T, V>(valueType, propName) {
                @Suppress("UNCHECKED_CAST")
                override fun get(obj: T): V? {
                    if (obj == null) return null
                    val cls = obj.javaClass
                    val cap = propName.replaceFirstChar { it.uppercaseChar() }
                    for (mn in arrayOf("get$cap", "is$cap", propName)) {
                        try {
                            val m = cls.getMethod(mn)
                            if (m.getParameterTypes().isEmpty()) return m.invoke(obj) as V?
                        } catch (e: Throwable) { }
                    }
                    try {
                        val f = cls.getField(propName)
                        return f.get(obj) as V?
                    } catch (e: Throwable) { }
                    return null
                }
                override fun set(obj: T, value: V?) {
                    if (obj == null) return
                    val cls = obj.javaClass
                    val cap = propName.replaceFirstChar { it.uppercaseChar() }
                    val vt = value?.javaClass
                    if (vt != null) {
                        try {
                            val m = cls.getMethod("set$cap", vt)
                            m.invoke(obj, value); return
                        } catch (e: Throwable) { }
                    }
                    try {
                        val f = cls.getField(propName)
                        f.set(obj, value); return
                    } catch (e: Throwable) { }
                }
                override fun isReadOnly(): Boolean {
                    if (hostType == null) return false
                    val cap = propName.replaceFirstChar { it.uppercaseChar() }
                    for (mn in arrayOf("set$cap", propName)) {
                        try {
                            val m = hostType.getMethod(mn)
                            if (m.getParameterTypes().isEmpty()) continue
                            return false
                        } catch (e: Throwable) { }
                    }
                    try {
                        val f = hostType.getField(propName)
                        if (!java.lang.reflect.Modifier.isFinal(f.modifiers)) return false
                    } catch (e: Throwable) { }
                    return true
                }
            }
        }
    }
}

abstract class FloatProperty<T>(name: String) : Property<T, Float>(Float::class.javaObjectType, name) {
    abstract fun setValue(obj: T, value: Float)
    override fun set(obj: T, value: Float?) { setValue(obj, value ?: 0f) }
}
