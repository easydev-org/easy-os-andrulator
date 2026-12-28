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
    constructor()
    open fun getAccuracy(): Float = 0f
    open fun getAltitude(): Double = 0.0
    open fun getBearing(): Float = 0f
    open fun getBearingAccuracyDegrees(): Float = 0f
    open fun getElapsedRealtimeNanos(): Long = 0L
    open fun getElapsedRealtimeUncertaintyNanos(): Double = 0.0
    open fun getExtras(): android.os.Bundle = Stub.make("Landroid/os/Bundle;", 2) as android.os.Bundle
    open fun getLatitude(): Double = 0.0
    open fun getLongitude(): Double = 0.0
    open fun getMslAltitudeAccuracyMeters(): Float = 0f
    open fun getMslAltitudeMeters(): Double = 0.0
    open fun getProvider(): String = ""
    open fun getSpeed(): Float = 0f
    open fun getSpeedAccuracyMetersPerSecond(): Float = 0f
    open fun getTime(): Long = 0L
    open fun getVerticalAccuracyMeters(): Float = 0f
    open fun hasAccuracy(): Boolean = false
    open fun hasAltitude(): Boolean = false
    open fun hasBearing(): Boolean = false
    open fun hasBearingAccuracy(): Boolean = false
    open fun hasMslAltitude(): Boolean = false
    open fun hasMslAltitudeAccuracy(): Boolean = false
    open fun hasSpeed(): Boolean = false
    open fun hasSpeedAccuracy(): Boolean = false
    open fun hasVerticalAccuracy(): Boolean = false
    open fun isFromMockProvider(): Boolean = false
    open fun removeBearingAccuracy(): Unit { }
    open fun removeMslAltitude(): Unit { }
    open fun removeMslAltitudeAccuracy(): Unit { }
    open fun removeSpeedAccuracy(): Unit { }
    open fun removeVerticalAccuracy(): Unit { }
    open fun reset(): Unit { }
    open fun setAccuracy(f: Float): Unit { }
    open fun setAltitude(d: Double): Unit { }
    open fun setBearing(f: Float): Unit { }
    open fun setBearingAccuracyDegrees(f: Float): Unit { }
    open fun setElapsedRealtimeNanos(j: Long): Unit { }
    open fun setElapsedRealtimeUncertaintyNanos(d: Double): Unit { }
    open fun setExtras(landroidosbundle: android.os.Bundle): Unit { }
    open fun setLatitude(d: Double): Unit { }
    open fun setLongitude(d: Double): Unit { }
    open fun setMslAltitudeAccuracyMeters(f: Float): Unit { }
    open fun setMslAltitudeMeters(d: Double): Unit { }
    open fun setProvider(ljavalangstring: String): Unit { }
    open fun setSpeed(f: Float): Unit { }
    open fun setSpeedAccuracyMetersPerSecond(f: Float): Unit { }
    open fun setTime(j: Long): Unit { }
    open fun setVerticalAccuracyMeters(f: Float): Unit { }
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
