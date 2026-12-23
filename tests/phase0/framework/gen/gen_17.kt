package android.graphics.text

import andru.stub.Stub

open class LineBreakConfig {
    constructor()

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
