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

