package android.graphics.text

import andru.stub.Stub

open class LineBreakConfig {
    constructor()
    companion object {
        @JvmField val LINE_BREAK_STYLE_NONE: Int = 0
        @JvmField val LINE_BREAK_STYLE_NORMAL: Int = 1
        @JvmField val LINE_BREAK_STYLE_LOOSE: Int = 2
        @JvmField val LINE_BREAK_STYLE_STRICT: Int = 3
        @JvmField val LINE_BREAK_WORD_STYLE_NONE: Int = 0
        @JvmField val LINE_BREAK_WORD_STYLE_NORMAL: Int = 1
        @JvmField val LINE_BREAK_WORD_STYLE_PHRASE: Int = 2
    }

    open class Builder {
        constructor()
        open fun build(): android.graphics.text.LineBreakConfig = Stub.make("Landroid/graphics/text/LineBreakConfig;", 2) as android.graphics.text.LineBreakConfig
        open fun setLineBreakStyle(i: Int): android.graphics.text.LineBreakConfig.Builder = Stub.make("Landroid/graphics/text/LineBreakConfig\$Builder;", 2) as android.graphics.text.LineBreakConfig.Builder
        open fun setLineBreakWordStyle(i: Int): android.graphics.text.LineBreakConfig.Builder = Stub.make("Landroid/graphics/text/LineBreakConfig\$Builder;", 2) as android.graphics.text.LineBreakConfig.Builder
    }
}

open class MeasuredText {
    constructor()
}
