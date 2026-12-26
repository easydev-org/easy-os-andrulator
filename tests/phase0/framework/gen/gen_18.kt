package android.hardware

import andru.stub.Stub

open class ConsumerIrManager {
    constructor()
}

open class HardwareBuffer {
    constructor()
    open fun getFormat(): Int = 0
}

open class SensorManager {
    constructor()
    open fun getDefaultSensor(type: Int): android.hardware.Sensor = android.hardware.Sensor(type)
    open fun getDefaultSensor(type: Int, wakeUp: Boolean): android.hardware.Sensor = android.hardware.Sensor(type)
    open fun getSensorList(type: Int): MutableList<android.hardware.Sensor> = ArrayList()
    open fun registerListener(listener: Any?, sensor: android.hardware.Sensor?, rate: Int): Boolean = false
    open fun unregisterListener(listener: Any?) { }
}

open class Sensor(private val typeValue: Int) {
    constructor() : this(0)
    open fun getType(): Int = typeValue
    open fun getName(): String = "sensor-" + typeValue
    open fun getVendor(): String = "easyos"
    open fun getVersion(): Int = 1
    open fun getMaximumRange(): Float = 0f
    open fun getResolution(): Float = 0f
    open fun getPower(): Float = 0f
    open fun getMinDelay(): Int = 0
}
