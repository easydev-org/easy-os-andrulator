package android.hardware

open class Camera {
    constructor()
    open class Parameters {
        private var flashMode: String? = "off"
        private var supportedFlashModes: ArrayList<String> = ArrayList(listOf("off", "auto", "on"))
        fun getFlashMode(): String? = flashMode
        fun setFlashMode(value: String?) { flashMode = value }
        fun getSupportedFlashModes(): MutableList<String>? = supportedFlashModes
        fun getPictureSize(): Any? = null
        fun setPictureSize(w: Int, h: Int) { }
        fun getSupportedPictureSizes(): MutableList<Any?> = ArrayList()
        fun setPreviewSize(w: Int, h: Int) { }
        fun getSupportedPreviewSizes(): MutableList<Any?> = ArrayList()
        fun setRotation(rotation: Int) { }
        fun setPreviewFormat(format: Int) { }
        fun setPictureFormat(format: Int) { }
        fun setFocusMode(value: String?) { }
        fun getSupportedFocusModes(): MutableList<String> = ArrayList(listOf("auto"))
        fun setJpegQuality(quality: Int) { }
        fun setRecordingHint(hint: Boolean) { }
        fun setVideoSize(w: Int, h: Int) { }
        fun setPreviewFrameRate(rate: Int) { }
        fun setPreviewFpsRange(min: Int, max: Int) { }
        fun setSceneMode(mode: String?) { }
        fun getSupportedSceneModes(): MutableList<String>? = ArrayList()
        fun setColorEffect(effect: String?) { }
        fun getSupportedColorEffects(): MutableList<String>? = ArrayList()
        fun setWhiteBalance(wb: String?) { }
        fun getSupportedWhiteBalance(): MutableList<String>? = ArrayList()
        fun setAntibanding(ab: String?) { }
        fun getSupportedAntibanding(): MutableList<String>? = ArrayList()
        fun setExposureCompensation(ev: Int) { }
        fun getMinExposureCompensation(): Int = 0
        fun getMaxExposureCompensation(): Int = 0
        fun getExposureCompensationStep(): Float = 0f
        fun setZoom(zoom: Int) { }
        fun getZoom(): Int = 0
        fun getMaxZoom(): Int = 0
        fun isZoomSupported(): Boolean = false
        fun setVideoStabilization(v: Boolean) { }
        fun getSupportedVideoSizes(): MutableList<Any?>? = null
        fun setPreviewFormat2(f: Int) { }
    }
    open class CameraInfo {
        var facing: Int = 0
        var orientation: Int = 0
        var canDisableShutterSound: Boolean = false
    }
    open fun getParameters(): Parameters = Parameters()
    open fun setParameters(params: Parameters?) { }
    open fun release() { }
    open fun reconnect() { }
    open fun startPreview() { }
    open fun stopPreview() { }
    open fun setPreviewDisplay(holder: Any?) { }
    open fun setDisplayOrientation(degrees: Int) { }
    open fun takePicture(shutter: Any?, raw: Any?, jpeg: Any?) { }
    open fun autoFocus(cb: Any?) { }
    open fun cancelAutoFocus() { }
    open fun setOneShotPreviewCallback(cb: Any?) { }
    open fun lock() { }
    open fun unlock() { }
    open fun setErrorCallback(cb: Any?) { }
    open fun addCallbackBuffer(buffer: ByteArray?) { }
    open fun setPreviewCallbackWithBuffer(cb: Any?) { }
    open fun setPreviewCallback(cb: Any?) { }
    interface ErrorCallback { fun onError(error: Int, camera: Camera?) }
    interface PictureCallback { fun onPictureTaken(data: ByteArray?, camera: Camera?) }
    interface PreviewCallback { fun onPreviewFrame(data: ByteArray?, camera: Camera?) }
    interface AutoFocusCallback { fun onAutoFocus(success: Boolean, camera: Camera?) }
    interface ShutterCallback { fun onShutter() }
    companion object {
        @JvmStatic fun open(): Camera = Camera()
        @JvmStatic fun open(cameraId: Int): Camera = Camera()
        @JvmStatic fun getNumberOfCameras(): Int = 1
        @JvmStatic fun getCameraInfo(cameraId: Int, info: CameraInfo?) { }
    }
}
