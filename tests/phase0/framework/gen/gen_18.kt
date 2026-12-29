package android.hardware

import andru.stub.Stub

open class ConsumerIrManager {
    constructor()
}

open class HardwareBuffer {
    private var format: Int = 1
    constructor()
    constructor(format: Int) { this.format = format }
    open fun getFormat(): Int = format
}

open class SensorManager {
    private val sensors = ArrayList<android.hardware.Sensor>()
    private val listeners = java.util.HashMap<Any?, android.hardware.Sensor>()
    constructor()
    open fun getDefaultSensor(type: Int): android.hardware.Sensor = android.hardware.Sensor(type)
    open fun getDefaultSensor(type: Int, wakeUp: Boolean): android.hardware.Sensor = android.hardware.Sensor(type)
    open fun getSensorList(type: Int): MutableList<android.hardware.Sensor> = if (type == -1) ArrayList(sensors) else sensors.filter { it.getType() == type }.toMutableList()
    open fun registerListener(listener: Any?, sensor: android.hardware.Sensor?, rate: Int): Boolean { if (listener != null && sensor != null) { listeners[listener] = sensor; return true }; return false }
    open fun unregisterListener(listener: Any?) { listeners.remove(listener) }
}

open class Sensor(private val typeValue: Int) {
    constructor() : this(0)
    open fun getType(): Int = typeValue
    open fun getName(): String = "sensor-" + typeValue
    open fun getVendor(): String = "easyos"
    open fun getVersion(): Int = 1
    open fun getMaximumRange(): Float = 100f
    open fun getResolution(): Float = 0.01f
    open fun getPower(): Float = 0.1f
    open fun getMinDelay(): Int = 10000
}
