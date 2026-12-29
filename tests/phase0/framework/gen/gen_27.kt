package android.location

import andru.stub.Stub

open class GnssMeasurementsEvent {
    constructor()

    open class Callback {
        constructor()
        open fun onGnssMeasurementsReceived(landroidlocationgnssmeasurementsevent: android.location.GnssMeasurementsEvent): Unit { }
        open fun onStatusChanged(i: Int): Unit { }
    }
}

open class GnssStatus {
    constructor()
    open fun getAzimuthDegrees(i: Int): Float = 0f
    open fun getBasebandCn0DbHz(i: Int): Float = 0f
    open fun getCarrierFrequencyHz(i: Int): Float = 0f
    open fun getCn0DbHz(i: Int): Float = 0f
    open fun getConstellationType(i: Int): Int = 0
    open fun getElevationDegrees(i: Int): Float = 0f
    open fun getSatelliteCount(): Int = 0
    open fun getSvid(i: Int): Int = 0
    open fun hasAlmanacData(i: Int): Boolean = false
    open fun hasBasebandCn0DbHz(i: Int): Boolean = false
    open fun hasCarrierFrequencyHz(i: Int): Boolean = false
    open fun hasEphemerisData(i: Int): Boolean = false
    open fun usedInFix(i: Int): Boolean = false

    open class Callback {
        constructor()
    }
}

open class GpsSatellite {
    constructor()
    open fun getAzimuth(): Float = 0f
    open fun getElevation(): Float = 0f
    open fun getPrn(): Int = 0
    open fun getSnr(): Float = 0f
    open fun hasAlmanac(): Boolean = false
    open fun hasEphemeris(): Boolean = false
    open fun usedInFix(): Boolean = false
}

open class GpsStatus {
    constructor()
    open fun getSatellites(): Iterable<Any?> = Stub.make("Ljava/lang/Iterable;", 2) as Iterable<Any?>
    open fun getTimeToFirstFix(): Int = 0

    open class Listener {
        constructor()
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
    constructor()
    open fun addGpsStatusListener(landroidlocationgpsstatuslistener: android.location.GpsStatus.Listener): Boolean = false
    open fun getCurrentLocation(ljavalangstring: String, landroidoscancellationsignal: android.os.CancellationSignal, ljavautilconcurrentexecutor: java.util.concurrent.Executor, ljavautilfunctionconsumer: Any?): Unit { }
    open fun getGnssHardwareModelName(): String = ""
    open fun getGnssYearOfHardware(): Int = 0
    open fun getGpsStatus(landroidlocationgpsstatus: android.location.GpsStatus): android.location.GpsStatus = Stub.make("Landroid/location/GpsStatus;", 2) as android.location.GpsStatus
    open fun hasProvider(ljavalangstring: String): Boolean = false
    open fun isLocationEnabled(): Boolean = false
    open fun isProviderEnabled(provider: String?): Boolean = provider == "gps" || provider == "network" || provider == "passive"
    open fun registerGnssMeasurementsCallback(landroidlocationgnssmeasurementseventcallback: android.location.GnssMeasurementsEvent.Callback): Boolean = false
    open fun registerGnssMeasurementsCallback(landroidlocationgnssmeasurementseventcallback: android.location.GnssMeasurementsEvent.Callback, landroidoshandler: android.os.Handler): Boolean = false
    open fun registerGnssStatusCallback(landroidlocationgnssstatuscallback: android.location.GnssStatus.Callback, landroidoshandler: android.os.Handler): Boolean = false
    open fun removeUpdates(landroidlocationlocationlistener: android.location.LocationListener): Unit { }
    open fun requestLocationUpdates(ljavalangstring: String, landroidlocationlocationrequest: android.location.LocationRequest, ljavautilconcurrentexecutor: java.util.concurrent.Executor, landroidlocationlocationlistener: android.location.LocationListener): Unit { }
    open fun getProviders(enabledOnly: Boolean): MutableList<String> = if (enabledOnly) ArrayList(listOf("gps", "network")) else ArrayList(listOf("gps", "network", "passive"))
    open fun sendExtraCommand(provider: String?, command: String?, extras: android.os.Bundle?): Boolean = false
    open fun requestLocationUpdates(provider: String, minTimeMs: Long, minDistance: Float, listener: android.location.LocationListener?) { }
    open fun requestSingleUpdate(provider: String?, listener: android.location.LocationListener?, looper: android.os.Looper?) { }
    open fun getAllProviders(): MutableList<String> = ArrayList(listOf("gps", "network", "passive"))
    open fun getLastKnownLocation(provider: String?): android.location.Location? = null
    open fun unregisterGnssMeasurementsCallback(landroidlocationgnssmeasurementseventcallback: android.location.GnssMeasurementsEvent.Callback): Unit { }
    open fun unregisterGnssStatusCallback(landroidlocationgnssstatuscallback: android.location.GnssStatus.Callback): Unit { }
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
