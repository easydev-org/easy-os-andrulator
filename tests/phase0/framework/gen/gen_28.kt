package android.media

import andru.stub.Stub

open class AudioAttributes {
    constructor()

    open class Builder {
        constructor()
        open fun build(): android.media.AudioAttributes = Stub.make("Landroid/media/AudioAttributes;", 2) as android.media.AudioAttributes
        open fun setContentType(i: Int): android.media.AudioAttributes.Builder = Stub.make("Landroid/media/AudioAttributes\$Builder;", 2) as android.media.AudioAttributes.Builder
        open fun setLegacyStreamType(i: Int): android.media.AudioAttributes.Builder = Stub.make("Landroid/media/AudioAttributes\$Builder;", 2) as android.media.AudioAttributes.Builder
        open fun setUsage(i: Int): android.media.AudioAttributes.Builder = Stub.make("Landroid/media/AudioAttributes\$Builder;", 2) as android.media.AudioAttributes.Builder
    }
}

open class AudioManager {
    private var modeValue: Int = 0
    private var sessionId: Int = 1
    constructor()
    open fun generateAudioSessionId(): Int { val id = sessionId; sessionId += 1; return id }
    open fun getMode(): Int = modeValue
    open fun setMode(mode: Int) { modeValue = mode }
}

open class Image {
    private var widthValue: Int = 0
    private var heightValue: Int = 0
    private var closed: Boolean = false
    private val planes: Array<Any?> = arrayOf<Any?>(Image.Plane())
    constructor()
    open fun close(): Unit { closed = true }
    open fun getHeight(): Int = heightValue
    open fun getPlanes(): Array<Any?> = planes
    open fun getWidth(): Int = widthValue

    open class Plane {
        private val bufferValue: Any? = null
        constructor()
        open fun getBuffer(): Any? = bufferValue
    }
}

open class ImageReader {
    private var listener: ImageReader.OnImageAvailableListener? = null
    private var handler: android.os.Handler? = null
    private var closed: Boolean = false
    private var widthValue: Int = 0
    private var heightValue: Int = 0
    constructor()
    open fun acquireLatestImage(): android.media.Image = Stub.make("Landroid/media/Image;", 2) as android.media.Image
    open fun close(): Unit { closed = true; listener = null }
    open fun getSurface(): android.view.Surface = Stub.make("Landroid/view/Surface;", 2) as android.view.Surface
    open fun setOnImageAvailableListener(listener: android.media.ImageReader.OnImageAvailableListener?, handler: android.os.Handler?): Unit { this.listener = listener; this.handler = handler }
    companion object {
        @JvmStatic fun newInstance(width: Int, height: Int, format: Int, maxImages: Int): android.media.ImageReader = ImageReader()
    }

    open class OnImageAvailableListener {
        constructor()
    }
}

open class MediaRouter {
    constructor()
}
