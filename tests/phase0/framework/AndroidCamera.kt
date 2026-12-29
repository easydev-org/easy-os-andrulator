package android.hardware

open class Camera {
    constructor()
    open class Parameters {
        private var flashMode: String? = "off"
        private var supportedFlashModes: ArrayList<String> = ArrayList(listOf("off", "auto", "on"))
        private var pictureSize: Any? = null
        private var previewSize: Any? = null
        private var rotation: Int = 0
        private var previewFormat: Int = 0
        private var pictureFormat: Int = 0
        private var focusMode: String? = "auto"
        private var jpegQuality: Int = 90
        private var recordingHint: Boolean = false
        private var videoSize: Any? = null
        private var previewFrameRate: Int = 0
        private var previewFpsMin: Int = 0
        private var previewFpsMax: Int = 0
        private var sceneMode: String? = null
        private var colorEffect: String? = null
        private var whiteBalance: String? = null
        private var antibanding: String? = null
        private var exposureCompensation: Int = 0
        private var minExposureCompensation: Int = 0
        private var maxExposureCompensation: Int = 0
        private var supportedVideoSizesValue: MutableList<Any?>? = null
        private var zoom: Int = 0
        private var videoStabilization: Boolean = false
        fun getFlashMode(): String? = flashMode
        fun setFlashMode(value: String?) { flashMode = value }
        fun getSupportedFlashModes(): MutableList<String>? = supportedFlashModes
        fun getPictureSize(): Any? = pictureSize
        fun setPictureSize(w: Int, h: Int) { pictureSize = Any() }
        fun getSupportedPictureSizes(): MutableList<Any?> = ArrayList()
        fun setPreviewSize(w: Int, h: Int) { previewSize = Any() }
        fun getPreviewSize(): Any? = previewSize
        fun getSupportedPreviewSizes(): MutableList<Any?> = ArrayList()
        fun setRotation(rotation: Int) { this.rotation = rotation }
        fun getRotation(): Int = rotation
        fun setPreviewFormat(format: Int) { previewFormat = format }
        fun getPreviewFormat(): Int = previewFormat
        fun setPictureFormat(format: Int) { pictureFormat = format }
        fun getPictureFormat(): Int = pictureFormat
        fun setFocusMode(value: String?) { focusMode = value }
        fun getFocusMode(): String? = focusMode
        fun getSupportedFocusModes(): MutableList<String> = ArrayList(listOf("auto"))
        fun setJpegQuality(quality: Int) { jpegQuality = quality }
        fun getJpegQuality(): Int = jpegQuality
        fun setRecordingHint(hint: Boolean) { recordingHint = hint }
        fun getRecordingHint(): Boolean = recordingHint
        fun setVideoSize(w: Int, h: Int) { videoSize = Any() }
        fun getVideoSize(): Any? = videoSize
        fun setPreviewFrameRate(rate: Int) { previewFrameRate = rate }
        fun getPreviewFrameRate(): Int = previewFrameRate
        fun setPreviewFpsRange(min: Int, max: Int) { previewFpsMin = min; previewFpsMax = max }
        fun getPreviewFpsRange(range: IntArray?) { if (range != null && range.size >= 2) { range[0] = previewFpsMin; range[1] = previewFpsMax } }
        fun setSceneMode(mode: String?) { sceneMode = mode }
        fun getSceneMode(): String? = sceneMode
        fun getSupportedSceneModes(): MutableList<String>? = ArrayList()
        fun setColorEffect(effect: String?) { colorEffect = effect }
        fun getColorEffect(): String? = colorEffect
        fun getSupportedColorEffects(): MutableList<String>? = ArrayList()
        fun setWhiteBalance(wb: String?) { whiteBalance = wb }
        fun getWhiteBalance(): String? = whiteBalance
        fun getSupportedWhiteBalance(): MutableList<String>? = ArrayList()
        fun setAntibanding(ab: String?) { antibanding = ab }
        fun getAntibanding(): String? = antibanding
        fun getSupportedAntibanding(): MutableList<String>? = ArrayList()
        fun setExposureCompensation(ev: Int) { exposureCompensation = ev }
        fun getExposureCompensation(): Int = exposureCompensation
        fun getMinExposureCompensation(): Int = minExposureCompensation
        fun getMaxExposureCompensation(): Int = maxExposureCompensation
        fun setExposureCompensationRange(min: Int, max: Int) { minExposureCompensation = min; maxExposureCompensation = max }
        fun getExposureCompensationStep(): Float = 0.5f
        fun setZoom(zoom: Int) { this.zoom = zoom }
        fun getZoom(): Int = zoom
        fun getMaxZoom(): Int = 10
        fun isZoomSupported(): Boolean = true
        fun setVideoStabilization(v: Boolean) { videoStabilization = v }
        fun getVideoStabilization(): Boolean = videoStabilization
        fun getSupportedVideoSizes(): MutableList<Any?>? = supportedVideoSizesValue
        fun setSupportedVideoSizes(sizes: MutableList<Any?>?) { supportedVideoSizesValue = sizes }
        fun setPreviewFormat2(f: Int) { previewFormat = f }
    }
    open class CameraInfo {
        var facing: Int = 0
        var orientation: Int = 0
        var canDisableShutterSound: Boolean = false
    }
    private var params: Parameters = Parameters()
    private var previewing: Boolean = false
    private var released: Boolean = false
    private var locked: Boolean = false
    private var displayOrientation: Int = 0
    private var errorCallback: Any? = null
    private var previewCallback: Any? = null
    private var previewCallbackWithBuffer: Any? = null
    private var oneShotCallback: Any? = null
    private val callbackBuffers = ArrayList<ByteArray>()
    open fun getParameters(): Parameters = params
    open fun setParameters(params: Parameters?) { if (params != null) this.params = params }
    open fun release() { released = true; previewing = false }
    open fun reconnect() { released = false }
    open fun startPreview() { if (!released) previewing = true }
    open fun stopPreview() { previewing = false }
    private var previewDisplayValue: Any? = null
    private var previewDisplaySetCount: Int = 0
    private var cancelAutoFocusCount: Int = 0
    open fun setPreviewDisplay(holder: Any?) { previewDisplayValue = holder; previewDisplaySetCount++ }
    fun getPreviewDisplay(): Any? = previewDisplayValue
    fun getPreviewDisplaySetCount(): Int = previewDisplaySetCount
    fun getCancelAutoFocusCount(): Int = cancelAutoFocusCount
    open fun setDisplayOrientation(degrees: Int) { displayOrientation = degrees }
    open fun getDisplayOrientation(): Int = displayOrientation
    open fun takePicture(shutter: Any?, raw: Any?, jpeg: Any?) { try { (shutter as? ShutterCallback)?.onShutter() } catch (e: Throwable) { } }
    open fun autoFocus(cb: Any?) { try { (cb as? AutoFocusCallback)?.onAutoFocus(true, this) } catch (e: Throwable) { } }
    open fun cancelAutoFocus() { cancelAutoFocusCount++ }
    open fun setOneShotPreviewCallback(cb: Any?) { oneShotCallback = cb }
    open fun lock() { locked = true }
    open fun unlock() { locked = false }
    open fun setErrorCallback(cb: Any?) { errorCallback = cb }
    open fun addCallbackBuffer(buffer: ByteArray?) { if (buffer != null) callbackBuffers.add(buffer) }
    open fun setPreviewCallbackWithBuffer(cb: Any?) { previewCallbackWithBuffer = cb }
    open fun setPreviewCallback(cb: Any?) { previewCallback = cb }
    interface ErrorCallback { fun onError(error: Int, camera: Camera?) }
    interface PictureCallback { fun onPictureTaken(data: ByteArray?, camera: Camera?) }
    interface PreviewCallback { fun onPreviewFrame(data: ByteArray?, camera: Camera?) }
    interface AutoFocusCallback { fun onAutoFocus(success: Boolean, camera: Camera?) }
    interface ShutterCallback { fun onShutter() }
    companion object {
        @JvmStatic fun open(): Camera = Camera()
        @JvmStatic fun open(cameraId: Int): Camera = Camera()
        @JvmStatic fun getNumberOfCameras(): Int = 1
        @JvmStatic fun getCameraInfo(cameraId: Int, info: CameraInfo?) {
            if (info != null) { info.facing = if (cameraId == 0) 1 else 0; info.orientation = 90; info.canDisableShutterSound = true }
        }
    }
}
