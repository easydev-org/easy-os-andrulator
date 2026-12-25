package android.view

/** Simple layout gravity constants (matches android.view.Gravity). */
object Gravity {
    const val NO_GRAVITY = 0
    const val LEFT = 3
    const val START = 0x00800003
    const val RIGHT = 5
    const val END = 0x00800005
    const val TOP = 48
    const val BOTTOM = 80
    const val CENTER_VERTICAL = 16
    const val CENTER_HORIZONTAL = 1
    const val CENTER = 17
    const val FILL = 119
    const val FILL_HORIZONTAL = 7
    const val FILL_VERTICAL = 112
    const val TOP_LEFT = 51
    const val TOP_RIGHT = 53
    const val BOTTOM_LEFT = 83
    const val BOTTOM_RIGHT = 85
    const val CENTER_LEFT = 19
    const val CENTER_RIGHT = 21
    const val TOP_CENTER = 49
    const val BOTTOM_CENTER = 81
    const val RELATIVE_LAYOUT_DIRECTION = 0x00800000
    @JvmStatic fun apply(gravity: Int, w: Int, h: Int, container: android.graphics.Rect, outRect: android.graphics.Rect) {
        apply(gravity, w, h, container, outRect, 0)
    }
    @JvmStatic fun apply(gravity: Int, w: Int, h: Int, container: android.graphics.Rect, outRect: android.graphics.Rect, layoutDirection: Int) {
        val g = getAbsoluteGravity(gravity, layoutDirection)
        val absGrav = g and 0x70 or (g and 0x07)
        val x: Int
        val y: Int
        when (absGrav and 0x07) {
            LEFT -> x = container.left
            RIGHT -> x = container.right - w
            else -> x = container.left + (container.width() - w) / 2
        }
        when (absGrav and 0x70) {
            TOP -> y = container.top
            BOTTOM -> y = container.bottom - h
            else -> y = container.top + (container.height() - h) / 2
        }
        outRect.set(x, y, x + w, y + h)
    }
    @JvmStatic fun getAbsoluteGravity(gravity: Int, layoutDirection: Int): Int {
        val result = gravity and RELATIVE_LAYOUT_DIRECTION.inv()
        if (layoutDirection == 1) {
            if (result and START == START) { return (result and START.inv()) or RIGHT }
            if (result and END == END) { return (result and END.inv()) or LEFT }
        } else {
            if (result and START == START) { return (result and START.inv()) or LEFT }
            if (result and END == END) { return (result and END.inv()) or RIGHT }
        }
        return result
    }
}

