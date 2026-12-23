package android.database

import andru.stub.Stub

open class ContentObserver {
    constructor(landroidoshandler: android.os.Handler)
}

open class Cursor {
    constructor()
    open fun close(): Unit { }
    open fun getColumnIndex(ljavalangstring: String): Int = 0
    open fun getCount(): Int = 0
    open fun getInt(i: Int): Int = 0
    open fun getLong(i: Int): Long = 0L
    open fun moveToNext(): Boolean = false
}

open class CursorWindow {
    constructor(ljavalangstring: String, j: Long)
}

open class MatrixCursor {
    constructor(ljavalangstring: Array<Any?>, i: Int)
    open fun addRow(ljavalangobject: Array<Any?>): Unit { }
}
