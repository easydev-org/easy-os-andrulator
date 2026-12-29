package android.location

import andru.stub.Stub

open class GnssMeasurementsEvent {
    private val measurements: ArrayList<Any?> = ArrayList()
    private var clockValue: Any? = null
    constructor()
    internal constructor(measurements: List<Any?>, clock: Any?) { this.measurements.addAll(measurements); clockValue = clock }
    open fun getMeasurements(): MutableCollection<Any?> = measurements
    open fun getClock(): Any? = clockValue

    open class Callback {
        private var receivedCount: Int = 0
        private var lastEvent: GnssMeasurementsEvent? = null
        private var statusValue: Int = 0
        private var statusChangeCount: Int = 0
        constructor()
        open fun onGnssMeasurementsReceived(event: GnssMeasurementsEvent) { receivedCount++; lastEvent = event }
        open fun onStatusChanged(status: Int) { statusValue = status; statusChangeCount++ }
        fun getReceivedCount(): Int = receivedCount
        fun getLastEvent(): GnssMeasurementsEvent? = lastEvent
        fun getStatus(): Int = statusValue
        fun getStatusChangeCount(): Int = statusChangeCount
    }
}

open class GnssStatus {
    private val satellites = ArrayList<GpsSatellite>()
    constructor()
    internal constructor(list: List<GpsSatellite>) { satellites.addAll(list) }
    private fun sat(i: Int): GpsSatellite? = if (i in 0 until satellites.size) satellites[i] else null
    open fun getAzimuthDegrees(i: Int): Float = sat(i)?.getAzimuth() ?: 0f
    private val basebandCn0: HashMap<Int, Float> = HashMap()
    private val carrierFrequency: HashMap<Int, Float> = HashMap()
    fun setBasebandCn0DbHzForTest(i: Int, v: Float) { basebandCn0[i] = v }
    fun setCarrierFrequencyHzForTest(i: Int, v: Float) { carrierFrequency[i] = v }
    fun setAllBasebandAvailableForTest(baseband: Boolean) { allBasebandAvailable = baseband }
    fun setAllCarrierFrequencyAvailableForTest(available: Boolean) { allCarrierAvailable = available }
    private var allBasebandAvailable: Boolean = false
    private var allCarrierAvailable: Boolean = false
    open fun getBasebandCn0DbHz(i: Int): Float = basebandCn0[i] ?: 0f
    open fun getCarrierFrequencyHz(i: Int): Float = carrierFrequency[i] ?: 0f
    open fun getCn0DbHz(i: Int): Float = sat(i)?.getSnr() ?: 0f
    open fun getConstellationType(i: Int): Int = 1
    open fun getElevationDegrees(i: Int): Float = sat(i)?.getElevation() ?: 0f
    open fun getSatelliteCount(): Int = satellites.size
    open fun getSvid(i: Int): Int = sat(i)?.getPrn() ?: 0
    open fun hasAlmanacData(i: Int): Boolean = sat(i)?.hasAlmanac() ?: false
    open fun hasBasebandCn0DbHz(i: Int): Boolean = allBasebandAvailable || basebandCn0.containsKey(i)
    open fun hasCarrierFrequencyHz(i: Int): Boolean = allCarrierAvailable || carrierFrequency.containsKey(i)
    open fun hasEphemerisData(i: Int): Boolean = sat(i)?.hasEphemeris() ?: false
    open fun usedInFix(i: Int): Boolean = sat(i)?.usedInFix() ?: false

    open class Callback {
        private var startedCount: Int = 0
        private var stoppedCount: Int = 0
        private var firstFixCount: Int = 0
        private var lastTtff: Int = 0
        private var satelliteStatusCount: Int = 0
        private var lastStatus: GnssStatus? = null
        constructor()
        open fun onStarted() { startedCount++ }
        open fun onStopped() { stoppedCount++ }
        open fun onFirstFix(ttffMillis: Int) { firstFixCount++; lastTtff = ttffMillis }
        open fun onSatelliteStatusChanged(status: GnssStatus?) { satelliteStatusCount++; lastStatus = status }
        fun getStartedCount(): Int = startedCount
        fun getStoppedCount(): Int = stoppedCount
        fun getFirstFixCount(): Int = firstFixCount
        fun getLastTtff(): Int = lastTtff
        fun getSatelliteStatusChangedCount(): Int = satelliteStatusCount
        fun getLastStatus(): GnssStatus? = lastStatus
    }
}

open class GpsSatellite {
    private var azimuth = 0f; private var elevation = 0f; private var prn = 0; private var snr = 0f
    private var almanac = false; private var ephemeris = false; private var inFix = false
    constructor()
    internal constructor(prn: Int) { this.prn = prn }
    open fun getAzimuth(): Float = azimuth
    open fun getElevation(): Float = elevation
    open fun getPrn(): Int = prn
    open fun getSnr(): Float = snr
    open fun hasAlmanac(): Boolean = almanac
    open fun hasEphemeris(): Boolean = ephemeris
    open fun usedInFix(): Boolean = inFix
}

open class GpsStatus {
    private val satellites = ArrayList<GpsSatellite>()
    private var timeToFirstFix: Int = 0
    constructor()
    open fun getSatellites(): Iterable<Any?> = satellites
    open fun getTimeToFirstFix(): Int = timeToFirstFix

    open class Listener {
        private var eventCount: Int = 0
        private var lastEvent: Int = 0
        constructor()
        open fun onGpsStatusChanged(event: Int) { eventCount++; lastEvent = event }
        fun getEventCount(): Int = eventCount
        fun getLastEvent(): Int = lastEvent
    }
}

open class Location {
    private var accuracy = 0f; private var hasAccuracyFlag = false
    private var altitude = 0.0; private var hasAltitudeFlag = false
    private var bearing = 0f; private var hasBearingFlag = false
    private var bearingAccuracy = 0f; private var hasBearingAccuracyFlag = false
    private var elapsedRealtimeNanos = 0L; private var elapsedRealtimeUncertaintyNanos = 0.0
    private var extras: android.os.Bundle = android.os.Bundle()
    private var latitude = 0.0; private var longitude = 0.0
    private var mslAltitudeAccuracy = 0f; private var mslAltitude = 0.0; private var hasMslAltitudeFlag = false; private var hasMslAltitudeAccuracyFlag = false
    private var provider = ""
    private var speed = 0f; private var speedAccuracy = 0f; private var hasSpeedFlag = false; private var hasSpeedAccuracyFlag = false
    private var time = 0L
    private var verticalAccuracy = 0f; private var hasVerticalAccuracyFlag = false
    private var mock = false
    constructor()
    constructor(provider: String?) { this.provider = provider ?: "" }
    open fun getAccuracy(): Float = accuracy
    open fun getAltitude(): Double = altitude
    open fun getBearing(): Float = bearing
    open fun getBearingAccuracyDegrees(): Float = bearingAccuracy
    open fun getElapsedRealtimeNanos(): Long = elapsedRealtimeNanos
    open fun getElapsedRealtimeUncertaintyNanos(): Double = elapsedRealtimeUncertaintyNanos
    open fun getExtras(): android.os.Bundle = extras
    open fun getLatitude(): Double = latitude
    open fun getLongitude(): Double = longitude
    open fun getMslAltitudeAccuracyMeters(): Float = mslAltitudeAccuracy
    open fun getMslAltitudeMeters(): Double = mslAltitude
    open fun getProvider(): String = provider
    open fun getSpeed(): Float = speed
    open fun getSpeedAccuracyMetersPerSecond(): Float = speedAccuracy
    open fun getTime(): Long = time
    open fun getVerticalAccuracyMeters(): Float = verticalAccuracy
    open fun hasAccuracy(): Boolean = hasAccuracyFlag
    open fun hasAltitude(): Boolean = hasAltitudeFlag
    open fun hasBearing(): Boolean = hasBearingFlag
    open fun hasBearingAccuracy(): Boolean = hasBearingAccuracyFlag
    open fun hasMslAltitude(): Boolean = hasMslAltitudeFlag
    open fun hasMslAltitudeAccuracy(): Boolean = hasMslAltitudeAccuracyFlag
    open fun hasSpeed(): Boolean = hasSpeedFlag
    open fun hasSpeedAccuracy(): Boolean = hasSpeedAccuracyFlag
    open fun hasVerticalAccuracy(): Boolean = hasVerticalAccuracyFlag
    open fun isFromMockProvider(): Boolean = mock
    open fun removeBearingAccuracy(): Unit { bearingAccuracy = 0f; hasBearingAccuracyFlag = false }
    open fun removeMslAltitude(): Unit { mslAltitude = 0.0; hasMslAltitudeFlag = false }
    open fun removeMslAltitudeAccuracy(): Unit { mslAltitudeAccuracy = 0f; hasMslAltitudeAccuracyFlag = false }
    open fun removeSpeedAccuracy(): Unit { speedAccuracy = 0f; hasSpeedAccuracyFlag = false }
    open fun removeVerticalAccuracy(): Unit { verticalAccuracy = 0f; hasVerticalAccuracyFlag = false }
    open fun reset(): Unit {
        accuracy = 0f; hasAccuracyFlag = false; altitude = 0.0; hasAltitudeFlag = false
        bearing = 0f; hasBearingFlag = false; bearingAccuracy = 0f; hasBearingAccuracyFlag = false
        elapsedRealtimeNanos = 0L; elapsedRealtimeUncertaintyNanos = 0.0; extras = android.os.Bundle()
        latitude = 0.0; longitude = 0.0; mslAltitudeAccuracy = 0f; mslAltitude = 0.0
        hasMslAltitudeFlag = false; hasMslAltitudeAccuracyFlag = false; provider = ""
        speed = 0f; speedAccuracy = 0f; hasSpeedFlag = false; hasSpeedAccuracyFlag = false
        time = 0L; verticalAccuracy = 0f; hasVerticalAccuracyFlag = false
    }
    open fun setAccuracy(f: Float): Unit { accuracy = f; hasAccuracyFlag = true }
    open fun setAltitude(d: Double): Unit { altitude = d; hasAltitudeFlag = true }
    open fun setBearing(f: Float): Unit { bearing = f; hasBearingFlag = true }
    open fun setBearingAccuracyDegrees(f: Float): Unit { bearingAccuracy = f; hasBearingAccuracyFlag = true }
    open fun setElapsedRealtimeNanos(j: Long): Unit { elapsedRealtimeNanos = j }
    open fun setElapsedRealtimeUncertaintyNanos(d: Double): Unit { elapsedRealtimeUncertaintyNanos = d }
    open fun setExtras(b: android.os.Bundle?): Unit { extras = b ?: android.os.Bundle() }
    open fun setLatitude(d: Double): Unit { latitude = d }
    open fun setLongitude(d: Double): Unit { longitude = d }
    open fun setMslAltitudeAccuracyMeters(f: Float): Unit { mslAltitudeAccuracy = f; hasMslAltitudeAccuracyFlag = true }
    open fun setMslAltitudeMeters(d: Double): Unit { mslAltitude = d; hasMslAltitudeFlag = true }
    open fun setProvider(s: String?): Unit { provider = s ?: "" }
    open fun setSpeed(f: Float): Unit { speed = f; hasSpeedFlag = true }
    open fun setSpeedAccuracyMetersPerSecond(f: Float): Unit { speedAccuracy = f; hasSpeedAccuracyFlag = true }
    open fun setTime(j: Long): Unit { time = j }
    open fun setVerticalAccuracyMeters(f: Float): Unit { verticalAccuracy = f; hasVerticalAccuracyFlag = true }
}

open class LocationListener {
    constructor()
}

open class LocationManager {
    private val providers = ArrayList(listOf("gps", "network", "passive"))
    private val enabledProviders = java.util.HashSet(listOf("gps", "network"))
    private val lastKnown = java.util.HashMap<String, Location>()
    private val gpsStatusListeners = ArrayList<GpsStatus.Listener>()
    private val gnssStatusCallbacks = ArrayList<GnssStatus.Callback>()
    private val gnssMeasureCallbacks = ArrayList<GnssMeasurementsEvent.Callback>()
    private val updates = ArrayList<Any?>()
    private var locationEnabled: Boolean = true
    constructor()
    open fun addGpsStatusListener(listener: android.location.GpsStatus.Listener): Boolean { gpsStatusListeners.add(listener); return true }
    private var currentLocationCount: Int = 0
    private var lastCurrentProvider: String? = null
    private var lastCurrentConsumer: Any? = null
    private var currentLocationValue: Location? = null
    fun setCurrentLocationForTest(loc: Location?) { currentLocationValue = loc }
    open fun getCurrentLocation(provider: String, cancellationSignal: android.os.CancellationSignal?, executor: java.util.concurrent.Executor?, consumer: Any?) {
        currentLocationCount++; lastCurrentProvider = provider; lastCurrentConsumer = consumer
        if (consumer != null) {
            try {
                val m = consumer.javaClass.getMethod("accept", Any::class.java)
                m.invoke(consumer, currentLocationValue)
            } catch (e: Throwable) { }
        }
    }
    fun getCurrentLocationCount(): Int = currentLocationCount
    fun getLastCurrentProvider(): String? = lastCurrentProvider
    fun getLastCurrentConsumer(): Any? = lastCurrentConsumer
    open fun getGnssHardwareModelName(): String = "easyos-gnss"
    open fun getGnssYearOfHardware(): Int = 2020
    open fun getGpsStatus(status: android.location.GpsStatus?): android.location.GpsStatus = status ?: GpsStatus()
    open fun hasProvider(provider: String): Boolean = providers.contains(provider)
    open fun isLocationEnabled(): Boolean = locationEnabled
    open fun setLocationEnabled(enabled: Boolean) { locationEnabled = enabled }
    open fun isProviderEnabled(provider: String?): Boolean = enabledProviders.contains(provider ?: "")
    open fun registerGnssMeasurementsCallback(cb: android.location.GnssMeasurementsEvent.Callback): Boolean { gnssMeasureCallbacks.add(cb); return true }
    open fun registerGnssMeasurementsCallback(cb: android.location.GnssMeasurementsEvent.Callback, handler: android.os.Handler?): Boolean { gnssMeasureCallbacks.add(cb); return true }
    open fun registerGnssStatusCallback(cb: android.location.GnssStatus.Callback, handler: android.os.Handler?): Boolean { gnssStatusCallbacks.add(cb); return true }
    open fun registerGnssStatusCallback(cb: android.location.GnssStatus.Callback): Boolean { gnssStatusCallbacks.add(cb); return true }
    open fun removeUpdates(listener: android.location.LocationListener?) { updates.remove(listener) }
    open fun requestLocationUpdates(provider: String, request: android.location.LocationRequest?, executor: java.util.concurrent.Executor?, listener: android.location.LocationListener?) { if (listener != null && !updates.contains(listener)) updates.add(listener) }
    open fun getProviders(enabledOnly: Boolean): MutableList<String> = if (enabledOnly) ArrayList(providers.filter { enabledProviders.contains(it) }) else ArrayList(providers)
    open fun sendExtraCommand(provider: String?, command: String?, extras: android.os.Bundle?): Boolean = providers.contains(provider ?: "")
    open fun requestLocationUpdates(provider: String, minTimeMs: Long, minDistance: Float, listener: android.location.LocationListener?) { if (listener != null && !updates.contains(listener)) updates.add(listener) }
    open fun requestSingleUpdate(provider: String?, listener: android.location.LocationListener?, looper: android.os.Looper?) { if (listener != null && !updates.contains(listener)) updates.add(listener) }
    open fun getAllProviders(): MutableList<String> = ArrayList(providers)
    open fun getLastKnownLocation(provider: String?): android.location.Location? = lastKnown[provider ?: ""]
    open fun setLastKnownLocation(provider: String, location: Location?) { if (location != null) lastKnown[provider] = location else lastKnown.remove(provider) }
    open fun unregisterGnssMeasurementsCallback(cb: android.location.GnssMeasurementsEvent.Callback) { gnssMeasureCallbacks.remove(cb) }
    open fun unregisterGnssStatusCallback(cb: android.location.GnssStatus.Callback) { gnssStatusCallbacks.remove(cb) }
}

open class LocationRequest {
    constructor()

    open class Builder {
        constructor(j: Long)
        open fun build(): android.location.LocationRequest = Stub.make("Landroid/location/LocationRequest;", 2) as android.location.LocationRequest
        open fun setDurationMillis(j: Long): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
        open fun setMaxUpdateDelayMillis(j: Long): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
        open fun setMaxUpdates(i: Int): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
        open fun setMinUpdateDistanceMeters(f: Float): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
        open fun setMinUpdateIntervalMillis(j: Long): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
        open fun setQuality(i: Int): android.location.LocationRequest.Builder = Stub.make("Landroid/location/LocationRequest\$Builder;", 2) as android.location.LocationRequest.Builder
    }
}
