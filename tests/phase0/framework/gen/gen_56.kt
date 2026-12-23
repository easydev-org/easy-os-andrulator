package android.view.animation

import andru.stub.Stub

open class AccelerateInterpolator {
    constructor()
}

open class AnimationUtils {
    constructor()
    companion object {
        @JvmStatic fun currentAnimationTimeMillis(): Long = 0L
    }
}

open class DecelerateInterpolator {
    constructor()
}

open class Interpolator {
    constructor()
    open fun getInterpolation(f: Float): Float = 0f
}

open class PathInterpolator {
    constructor(f: Float, f2: Float)
    constructor(f: Float, f2: Float, f3: Float, f4: Float)
    constructor(landroidgraphicspath: android.graphics.Path)
}
