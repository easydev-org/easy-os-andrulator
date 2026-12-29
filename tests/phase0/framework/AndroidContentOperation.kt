package android.content

open class ContentProviderResult {
    constructor()
    constructor(uri: android.net.Uri?) { this.uri = uri }
    constructor(count: Int) { this.count = count }
    @JvmField var uri: android.net.Uri? = null
    @JvmField var count: Int? = null
}

open class ContentProviderOperation private constructor() {
    private var uriValue: android.net.Uri? = null
    private var values = ContentValues()
    private var selection: String? = null
    private var selectionArgs: Array<String>? = null
    fun getUri(): android.net.Uri? = uriValue
    fun resolveValueBackReferences(backRefs: Array<ContentProviderResult?>?, index: Int): Array<Any?>? {
        val out = ArrayList<Any?>()
        val prev = backRefs?.getOrNull(index)
        out.add(prev?.uri)
        out.add(prev?.count)
        return out.toTypedArray()
    }
    open class Builder internal constructor() {
        internal val op = ContentProviderOperation()
        fun withValue(key: String?, value: Any?): Builder {
            if (key != null) {
                when (value) {
                    null -> op.values.putNull(key)
                    is String -> op.values.put(key, value)
                    is Int -> op.values.put(key, value)
                    is Long -> op.values.put(key, value)
                    is Double -> op.values.put(key, value)
                    is Float -> op.values.put(key, value)
                    is Boolean -> op.values.put(key, value)
                    is ByteArray -> op.values.put(key, value)
                    else -> op.values.put(key, value.toString())
                }
            }
            return this
        }
        fun withSelection(selection: String?, selectionArgs: Array<String>?): Builder { op.selection = selection; op.selectionArgs = selectionArgs; return this }
        fun withSelectionBackReference(selectionArgIndex: Int, previousResult: Int): Builder = this
        fun withValueBackReference(key: String?, previousResult: Int): Builder { if (key != null) op.values.put(key, 0); return this }
        fun build(): ContentProviderOperation = op
    }
    companion object {
        @JvmStatic fun newInsert(uri: android.net.Uri?): Builder { val b = Builder(); b.op.uriValue = uri; return b }
        @JvmStatic fun newUpdate(uri: android.net.Uri?): Builder { val b = Builder(); b.op.uriValue = uri; return b }
        @JvmStatic fun newDelete(uri: android.net.Uri?): Builder { val b = Builder(); b.op.uriValue = uri; return b }
        @JvmStatic fun newAssertQuery(uri: android.net.Uri?): Builder { val b = Builder(); b.op.uriValue = uri; return b }
    }
}
