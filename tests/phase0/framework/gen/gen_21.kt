package android.hardware.fingerprint

import andru.stub.Stub

open class FingerprintManager {
    constructor()
    open fun authenticate(landroidhardwarefingerprintfingerprintmanagercryptoobject: android.hardware.fingerprint.FingerprintManager.CryptoObject, landroidoscancellationsignal: android.os.CancellationSignal, i: Int, landroidhardwarefingerprintfingerprintmanagerauthenticationcallback: android.hardware.fingerprint.FingerprintManager.AuthenticationCallback, landroidoshandler: android.os.Handler): Unit { }
    open fun hasEnrolledFingerprints(): Boolean = false
    open fun isHardwareDetected(): Boolean = false

    open class AuthenticationCallback {
        constructor()
    }

    open class AuthenticationResult {
        constructor()
        open fun getCryptoObject(): android.hardware.fingerprint.FingerprintManager.CryptoObject = Stub.make("Landroid/hardware/fingerprint/FingerprintManager\$CryptoObject;", 2) as android.hardware.fingerprint.FingerprintManager.CryptoObject
    }

    open class CryptoObject {
        constructor(ljavasecuritysignature: Any?)
        open fun getCipher(): Any? = null
        open fun getMac(): Any? = null
        open fun getSignature(): Any? = null
    }
}
