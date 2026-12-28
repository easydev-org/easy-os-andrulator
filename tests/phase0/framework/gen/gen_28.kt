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
    constructor()
    open fun generateAudioSessionId(): Int = 1
    open fun getMode(): Int = 0
    open fun setMode(mode: Int) { }
}

open class Image {
    constructor()
    open fun close(): Unit { }
    open fun getHeight(): Int = 0
    open fun getPlanes(): Array<Any?> = Stub.make("[Landroid/media/Image\$Plane;", 2) as Array<Any?>
    open fun getWidth(): Int = 0

    open class Plane {
        constructor()
        open fun getBuffer(): Any? = null
    }
}

open class ImageReader {
    constructor()
    open fun acquireLatestImage(): android.media.Image = Stub.make("Landroid/media/Image;", 2) as android.media.Image
    open fun close(): Unit { }
    open fun getSurface(): android.view.Surface = Stub.make("Landroid/view/Surface;", 2) as android.view.Surface
    open fun setOnImageAvailableListener(landroidmediaimagereaderonimageavailablelistener: android.media.ImageReader.OnImageAvailableListener, landroidoshandler: android.os.Handler): Unit { }
    companion object {
        @JvmStatic fun newInstance(i: Int, i2: Int, i3: Int, i4: Int): android.media.ImageReader = Stub.make("Landroid/media/ImageReader;", 3) as android.media.ImageReader
    }

    open class OnImageAvailableListener {
        constructor()
    }
}

open class MediaRouter {
    constructor()
}
