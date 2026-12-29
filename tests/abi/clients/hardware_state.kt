// ABI client: android.hardware real state through the public SDK surface
// (Camera.open/setPreviewDisplay/cancelAutoFocus + Parameters exposure range
// and supported video sizes, FingerprintManager authenticate dispatch/callback,
// CryptoObject accessors).
fun main() {
    // Camera via Camera.open()
    val cam = android.hardware.Camera.open()
    cam.setPreviewDisplay(null)
    cam.cancelAutoFocus()
    println("camera=ok")

    // Camera.Parameters
    val p = cam.getParameters()
    p.setExposureCompensation(1)
    println("params.ev=" + p.getMinExposureCompensation() + "," + p.getMaxExposureCompensation() + "," + p.getExposureCompensation() + " video=" + (p.getSupportedVideoSizes() != null))

    // FingerprintManager via Context system service
    val ctx = android.app.Application()
    val fm = ctx.getSystemService("fingerprint") as android.hardware.fingerprint.FingerprintManager
    var succeeded = 0; var errorCode = 0
    val cb = object : android.hardware.fingerprint.FingerprintManager.AuthenticationCallback() {
        override fun onAuthenticationSucceeded(result: android.hardware.fingerprint.FingerprintManager.AuthenticationResult?) { succeeded++ }
        override fun onAuthenticationError(code: Int, msg: CharSequence?) { errorCode = code }
    }
    fm.authenticate(null, null, 0, cb, null)
    println("fp.auth=" + succeeded + "," + errorCode + " enrolled=" + fm.hasEnrolledFingerprints())

    // Cancelled signal -> error callback
    val cs = android.os.CancellationSignal(); cs.cancel()
    fm.authenticate(null, cs, 0, cb, null)
    println("fp.canceled=" + errorCode)

    // CryptoObject accessors
    val sig = java.security.Signature.getInstance("SHA256withECDSA")
    val crypto = android.hardware.fingerprint.FingerprintManager.CryptoObject(sig)
    println("crypto.sig=" + (crypto.getSignature() === sig) + " cipher=" + (crypto.getCipher() == null) + " mac=" + (crypto.getMac() == null))

    println("END")
}
