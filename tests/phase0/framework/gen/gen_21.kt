package android.hardware.fingerprint

import andru.stub.Stub

open class FingerprintManager {
    private var enrolled: Boolean = false
    private var detected: Boolean = true
    constructor()
    open fun authenticate(cryptoObject: android.hardware.fingerprint.FingerprintManager.CryptoObject?, cancel: android.os.CancellationSignal?, flags: Int, callback: android.hardware.fingerprint.FingerprintManager.AuthenticationCallback?, handler: android.os.Handler?): Unit { }
    open fun hasEnrolledFingerprints(): Boolean = enrolled
    open fun isHardwareDetected(): Boolean = detected
    open fun setEnrolled(v: Boolean) { enrolled = v }
    open fun setHardwareDetected(v: Boolean) { detected = v }

    open class AuthenticationCallback {
        constructor()
        open fun onAuthenticationError(errorCode: Int, errString: CharSequence?) { }
        open fun onAuthenticationHelp(helpCode: Int, helpString: CharSequence?) { }
        open fun onAuthenticationSucceeded(result: android.hardware.fingerprint.FingerprintManager.AuthenticationResult?) { }
        open fun onAuthenticationFailed() { }
    }

    open class AuthenticationResult {
        private val crypto: android.hardware.fingerprint.FingerprintManager.CryptoObject?
        constructor() { crypto = null }
        constructor(cryptoObject: android.hardware.fingerprint.FingerprintManager.CryptoObject?) { crypto = cryptoObject }
        open fun getCryptoObject(): android.hardware.fingerprint.FingerprintManager.CryptoObject? = crypto
    }

    open class CryptoObject {
        private val cipherValue: Any?
        private val macValue: Any?
        private val signatureValue: Any?
        constructor(cipher: javax.crypto.Cipher?) { cipherValue = cipher; macValue = null; signatureValue = null }
        constructor(mac: javax.crypto.Mac?) { cipherValue = null; macValue = mac; signatureValue = null }
        constructor(signature: java.security.Signature?) { cipherValue = null; macValue = null; signatureValue = signature }
        open fun getCipher(): javax.crypto.Cipher? = cipherValue as? javax.crypto.Cipher
        open fun getMac(): javax.crypto.Mac? = macValue as? javax.crypto.Mac
        open fun getSignature(): java.security.Signature? = signatureValue as? java.security.Signature
    }
}
