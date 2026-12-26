package android.util

open class Property<T, V : Any?>(private val type: Class<*>?, private val name: String) {
    open fun get(obj: T): V? = null
    open fun set(obj: T, value: V?) { }
    open fun getName(): String = name
    open fun getType(): Class<*>? = type
    open fun isReadOnly(): Boolean = false
    override fun toString(): String = "Property($name)"
    companion object {
        @JvmStatic fun <T, V : Any?> of(hostType: Class<T>?, valueType: Class<*>?, name: String?): Property<T, V> =
            object : Property<T, V>(valueType, name ?: "") { }
    }
}

abstract class FloatProperty<T>(name: String) : Property<T, Float>(Float::class.javaObjectType, name) {
    abstract fun setValue(obj: T, value: Float)
    override fun set(obj: T, value: Float?) { setValue(obj, value ?: 0f) }
}
