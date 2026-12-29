// ABI client: android.location real state through the public SDK surface
// (GnssStatus.Callback counters, GpsStatus.Listener events,
// GnssMeasurementsEvent.Callback counters, LocationManager providers /
// location-enabled / last-known state).
fun main() {
    val ctx = android.app.Application()
    val lm = ctx.getSystemService(android.content.Context.LOCATION_SERVICE) as android.location.LocationManager

    // GnssStatus.Callback
    var started = 0; var stopped = 0; var firstFix = -1
    val gcb = object : android.location.GnssStatus.Callback() {
        override fun onStarted() { started++ }
        override fun onStopped() { stopped++ }
        override fun onFirstFix(ttffMillis: Int) { firstFix = ttffMillis }
        override fun onSatelliteStatusChanged(status: android.location.GnssStatus) { }
    }
    gcb.onStarted(); gcb.onFirstFix(123); gcb.onStopped()
    println("gnss.cb=" + started + "," + stopped + "," + firstFix)

    // GpsStatus.Listener
    var gpsEvents = 0; var gpsLast = -1
    val gl = object : android.location.GpsStatus.Listener {
        override fun onGpsStatusChanged(event: Int) { gpsEvents++; gpsLast = event }
    }
    gl.onGpsStatusChanged(1); gl.onGpsStatusChanged(4)
    println("gps.listener=" + gpsEvents + "," + gpsLast)

    // LocationManager: providers / location enabled
    println("locmgr=" + lm.isLocationEnabled() + "," + lm.getAllProviders().size + " gps=" + lm.isProviderEnabled("gps") + " pvd=" + lm.hasProvider("gps"))

    // Location fields
    val loc = android.location.Location("gps")
    loc.setLatitude(1.5); loc.setLongitude(2.5)
    println("location=" + loc.getProvider() + "," + loc.getLatitude() + "," + loc.getLongitude() + " hasAccuracy=" + loc.hasAccuracy())

    println("END")
}
