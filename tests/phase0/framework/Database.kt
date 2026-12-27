package android.database

import android.os.Bundle

open class SQLException(msg: String?) : RuntimeException(msg) {
    constructor() : this(null)
}

/** android.database.Observable: observer list base for DataSetObservable etc. */
open class Observable {
    protected val mObservers: ArrayList<Any?> = ArrayList()
    open fun registerObserver(observer: Any?) {
        if (observer == null) return
        if (!mObservers.contains(observer)) mObservers.add(observer)
    }
    open fun unregisterObserver(observer: Any?) { mObservers.remove(observer) }
    open fun unregisterAll() { mObservers.clear() }
}

open class DataSetObservable : Observable() {
    open fun notifyChanged() {
        for (i in mObservers.size - 1 downTo 0) {
            val o = mObservers.get(i) as? DataSetObserver
            o?.onChanged()
        }
    }
    open fun notifyInvalidated() {
        for (i in mObservers.size - 1 downTo 0) {
            val o = mObservers.get(i) as? DataSetObserver
            o?.onInvalidated()
        }
    }
}

open class DataSetObserver {
    open fun onChanged() { }
    open fun onInvalidated() { }
}

open class ContentObserver(handler: android.os.Handler?) {
    open fun onChange(selfChange: Boolean) { }
    open fun onChange(selfChange: Boolean, uri: android.net.Uri?) { }
    open fun deliverSelfNotifications(): Boolean = false
}

open class CharArrayBuffer(capacity: Int) {
    var data: CharArray = CharArray(capacity)
    var sizeCopied: Int = 0
}

open class CursorWindow(private val windowName: String, windowSizeBytes: Long) {
    fun getName(): String = windowName
}

interface DatabaseErrorHandler {
    fun onCorruption(db: android.database.sqlite.SQLiteDatabase)
}

open class Cursor : java.io.Closeable {
    constructor()

    private var columnNamesValue: Array<String> = emptyArray()
    open var rows: ArrayList<Array<Any?>> = ArrayList()
    open var positionValue: Int = -1
    open var closedValue: Boolean = false
    open var extrasValue: Bundle = Bundle()

    override fun close() { closedValue = true }
    open fun isClosed(): Boolean = closedValue
    open fun getCount(): Int = rows.size
    open fun getColumnNames(): Array<String> = columnNamesValue
    fun setColumnNamesForRuntime(names: Array<String>) { columnNamesValue = names }
    open fun getColumnCount(): Int = columnNamesValue.size
    open fun getColumnName(index: Int): String = if (index in columnNamesValue.indices) columnNamesValue[index] else ""
    open fun getColumnIndex(name: String): Int {
        for (i in columnNamesValue.indices) if (columnNamesValue[i].equals(name, ignoreCase = true)) return i
        return -1
    }
    open fun getColumnIndexOrThrow(name: String): Int {
        val i = getColumnIndex(name)
        if (i < 0) throw IllegalArgumentException("column '$name' does not exist")
        return i
    }
    open fun getPosition(): Int = positionValue
    open fun moveToPosition(position: Int): Boolean {
        if (position < 0 || position >= rows.size) { positionValue = if (position < 0) -1 else rows.size; return false }
        positionValue = position
        return true
    }
    open fun move(offset: Int): Boolean = moveToPosition(positionValue + offset)
    open fun moveToFirst(): Boolean = if (rows.isEmpty()) false else moveToPosition(0)
    open fun moveToLast(): Boolean = if (rows.isEmpty()) false else moveToPosition(rows.size - 1)
    open fun moveToNext(): Boolean = moveToPosition(positionValue + 1)
    open fun moveToPrevious(): Boolean = moveToPosition(positionValue - 1)
    open fun isFirst(): Boolean = positionValue == 0 && !rows.isEmpty()
    open fun isLast(): Boolean = positionValue == rows.size - 1 && !rows.isEmpty()
    open fun isBeforeFirst(): Boolean = positionValue < 0
    open fun isAfterLast(): Boolean = positionValue >= rows.size
    open fun getWantsAllOnMoveCalls(): Boolean = false
    open fun getExtras(): Bundle = extrasValue
    open fun setExtras(extras: Bundle) { extrasValue = extras }
    open fun setNotificationUri(cr: android.content.ContentResolver?, uri: android.net.Uri?) { }
    open fun getNotificationUri(): android.net.Uri? = null
    open fun registerContentObserver(observer: ContentObserver) { }
    open fun unregisterContentObserver(observer: ContentObserver) { }
    open fun registerDataSetObserver(observer: DataSetObserver) { }
    open fun unregisterDataSetObserver(observer: DataSetObserver) { }
    open fun deactivate() { }
    open fun requery(): Boolean = true
    open fun respond(extras: Bundle): Bundle = extras
    open fun copyStringToBuffer(columnIndex: Int, buffer: CharArrayBuffer) { }

    private fun cell(columnIndex: Int): Any? {
        if (positionValue < 0 || positionValue >= rows.size) return null
        val row = rows[positionValue]
        return if (columnIndex in row.indices) row[columnIndex] else null
    }
    open fun isNull(columnIndex: Int): Boolean = cell(columnIndex) == null

    open fun getString(columnIndex: Int): String? {
        val v = cell(columnIndex) ?: return null
        return when (v) {
            is String -> v
            is ByteArray -> String(v)
            else -> v.toString()
        }
    }
    open fun getInt(columnIndex: Int): Int {
        val v = cell(columnIndex) ?: return 0
        return when (v) {
            is Int -> v
            is Long -> v.toInt()
            is Double -> v.toInt()
            is Float -> v.toInt()
            is String -> v.toIntOrNull() ?: 0
            else -> 0
        }
    }
    open fun getLong(columnIndex: Int): Long {
        val v = cell(columnIndex) ?: return 0L
        return when (v) {
            is Long -> v
            is Int -> v.toLong()
            is Double -> v.toLong()
            is Float -> v.toLong()
            is String -> v.toLongOrNull() ?: 0L
            else -> 0L
        }
    }
    open fun getShort(columnIndex: Int): Short = getInt(columnIndex).toShort()
    open fun getDouble(columnIndex: Int): Double {
        val v = cell(columnIndex) ?: return 0.0
        return when (v) {
            is Double -> v
            is Float -> v.toDouble()
            is Int -> v.toDouble()
            is Long -> v.toDouble()
            is String -> v.toDoubleOrNull() ?: 0.0
            else -> 0.0
        }
    }
    open fun getFloat(columnIndex: Int): Float = getDouble(columnIndex).toFloat()
    open fun getBlob(columnIndex: Int): ByteArray? = cell(columnIndex) as? ByteArray
    open fun getType(columnIndex: Int): Int {
        val v = cell(columnIndex) ?: return 0
        return when (v) {
            is String -> 3
            is Long, is Int -> 1
            is Double, is Float -> 2
            is ByteArray -> 4
            else -> 0
        }
    }
}

open class MatrixCursor(columnNames: Array<String>, initialCapacity: Int = 0) : Cursor() {
    constructor(columns: Array<String>) : this(columns, 0)
    init {
        setColumnNamesForRuntime(columnNames)
    }
    fun addRow(columnValues: Array<Any?>) { rows.add(columnValues.copyOf()) }
    fun addRow(columnValues: Iterable<Any?>) {
        val list = ArrayList<Any?>()
        for (v in columnValues) list.add(v)
        rows.add(list.toTypedArray())
    }
    fun newRow(): RowBuilder = RowBuilder(this)
    class RowBuilder(private val cursor: MatrixCursor) {
        private val values = ArrayList<Any?>()
        fun add(value: Any?): RowBuilder { values.add(value); return this }
        fun addAll(values: Iterable<Any?>): RowBuilder { for (v in values) this.values.add(v); return this }
        fun build() { cursor.addRow(values) }
    }
}
