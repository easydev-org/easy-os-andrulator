package android.icu.number

import andru.stub.Stub

open class FormattedNumber {
    constructor()
    open fun getOutputUnit(): Any? = null
}

open class LocalizedNumberFormatter {
    constructor()
    open fun format(j: Long): Any? = null
}

open class NumberFormatter {
    constructor()
    companion object {
        @JvmStatic fun with(): Any? = null
    }
}

open class NumberFormatterSettings {
    constructor()
}

open class UnlocalizedNumberFormatter {
    constructor()
    open fun locale(ljavautillocale: Any?): Any? = null
    open fun unit(landroidicuutilmeasureunit: Any?): Any? = null
    open fun usage(ljavalangstring: String): Any? = null
}
