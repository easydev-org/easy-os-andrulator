package android.icu.util

import andru.stub.Stub

open class Calendar {
    constructor()
    open fun getType(): String = ""
    companion object {
        @JvmStatic fun getInstance(ljavautillocale: Any?): Any? = null
    }
}

open class MeasureUnit {
    constructor()
    @JvmField var CELSIUS: Any? = null
    open fun getIdentifier(): String = ""
}

open class ULocale {
    constructor()
    open fun getScript(): String = ""
    companion object {
        @JvmStatic fun addLikelySubtags(landroidicuutilulocale: Any?): Any? = null
        @JvmStatic fun forLocale(ljavautillocale: Any?): Any? = null
    }
}
