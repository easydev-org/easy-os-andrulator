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
    private var changedCount: Int = 0
    private var invalidatedCount: Int = 0
    open fun onChanged() { changedCount++ }
    open fun onInvalidated() { invalidatedCount++ }
    fun getChangedCount(): Int = changedCount
    fun getInvalidatedCount(): Int = invalidatedCount
}

open class ContentObserver(handler: android.os.Handler?) {
    private var lastSelfChange: Boolean = false
    private var lastUri: android.net.Uri? = null
    private var changeCount: Int = 0
    open fun onChange(selfChange: Boolean) { lastSelfChange = selfChange; changeCount++ }
    open fun onChange(selfChange: Boolean, uri: android.net.Uri?) { lastSelfChange = selfChange; lastUri = uri; changeCount++ }
    open fun deliverSelfNotifications(): Boolean = false
    fun getLastSelfChange(): Boolean = lastSelfChange
    fun getLastUri(): android.net.Uri? = lastUri
    fun getChangeCount(): Int = changeCount
    fun dispatchChange(selfChange: Boolean, uri: android.net.Uri?) { onChange(selfChange, uri) }
}

open class CharArrayBuffer(capacity: Int) {
    var data: CharArray = CharArray(capacity)
    var sizeCopied: Int = 0
}

open class CursorWindow(private val windowName: String, windowSizeBytes: Long) {
    private var columnNames: Array<String> = emptyArray()
    private var dataRows: ArrayList<Array<Any?>> = ArrayList()
    private var startPosition: Int = 0
    private var numRows: Int = 0
    fun getName(): String = windowName
    fun setStartPosition(pos: Int) { startPosition = pos }
    fun getStartPosition(): Int = startPosition
    fun setNumColumns(n: Int) { if (columnNames.size > n) columnNames = Array(n) { columnNames[it] } }
    fun setNumRows(n: Int) { numRows = n }
    fun getNumRows(): Int = dataRows.size
    fun getString(row: Int, column: Int): String? = cellAt(row, column)?.toString()
    fun getLong(row: Int, column: Int): Long = when (val v = cellAt(row, column)) { is Number -> v.toLong(); is String -> v.toLongOrNull() ?: 0L; else -> 0L }
    fun getDouble(row: Int, column: Int): Double = when (val v = cellAt(row, column)) { is Number -> v.toDouble(); is String -> v.toDoubleOrNull() ?: 0.0; else -> 0.0 }
    fun isNull(row: Int, column: Int): Boolean = cellAt(row, column) == null
    fun isString(row: Int, column: Int): Boolean = cellAt(row, column) is String
    fun isLong(row: Int, column: Int): Boolean = cellAt(row, column) is Long || cellAt(row, column) is Int
    fun isFloat(row: Int, column: Int): Boolean = cellAt(row, column) is Double || cellAt(row, column) is Float
    fun getBlob(row: Int, column: Int): ByteArray? = cellAt(row, column) as? ByteArray
    fun clear() { dataRows.clear(); startPosition = 0; numRows = 0 }
    fun close() { clear() }
    private fun cellAt(row: Int, column: Int): Any? {
        val r = dataRows.getOrNull(row) ?: return null
        return r.getOrNull(column)
    }
    internal fun setColumns(cols: Array<String>) { columnNames = cols }
    internal fun addRow(row: Array<Any?>) { dataRows.add(row) }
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
    private var wantsAllOnMoveCallsValue: Boolean = false
    internal fun setWantsAllOnMoveCallsInternal(b: Boolean) { wantsAllOnMoveCallsValue = b }
    open fun getWantsAllOnMoveCalls(): Boolean = wantsAllOnMoveCallsValue
    open fun getExtras(): Bundle = extrasValue
    open fun setExtras(extras: Bundle) { extrasValue = extras }
    private var notificationUriValue: android.net.Uri? = null
    private var notificationUriResolver: android.content.ContentResolver? = null
    internal val contentObservers: ArrayList<ContentObserver> = ArrayList()
    internal val dataSetObservers: ArrayList<DataSetObserver> = ArrayList()
    open fun setNotificationUri(cr: android.content.ContentResolver?, uri: android.net.Uri?) {
        notificationUriResolver = cr; notificationUriValue = uri
    }
    open fun getNotificationUri(): android.net.Uri? = notificationUriValue
    open fun getNotificationUris(): MutableList<android.net.Uri> = if (notificationUriValue != null) arrayListOf(notificationUriValue!!) else ArrayList()
    open fun registerContentObserver(observer: ContentObserver) { if (!contentObservers.contains(observer)) contentObservers.add(observer) }
    open fun unregisterContentObserver(observer: ContentObserver) { contentObservers.remove(observer) }
    open fun registerDataSetObserver(observer: DataSetObserver) { if (!dataSetObservers.contains(observer)) dataSetObservers.add(observer) }
    open fun unregisterDataSetObserver(observer: DataSetObserver) { dataSetObservers.remove(observer) }
    fun getContentObserverCount(): Int = contentObservers.size
    fun getDataSetObserverCount(): Int = dataSetObservers.size
    fun notifyContentObservers(selfChange: Boolean) { for (o in ArrayList(contentObservers)) o.dispatchChange(selfChange, notificationUriValue) }
    fun notifyDataSetObserversChanged() { for (o in ArrayList(dataSetObservers)) o.onChanged() }
    private var deactivatedValue: Boolean = false
    open fun deactivate() {
        deactivatedValue = true
        for (o in ArrayList(contentObservers)) o.dispatchChange(false, notificationUriValue)
    }
    fun isDeactivated(): Boolean = deactivatedValue
    open fun requery(): Boolean = true
    open fun respond(extras: Bundle): Bundle = extras
    open fun copyStringToBuffer(columnIndex: Int, buffer: CharArrayBuffer) {
        val s = getString(columnIndex)
        if (s == null) { buffer.sizeCopied = 0; return }
        val n = minOf(s.length, buffer.data.size)
        for (i in 0 until n) buffer.data[i] = s[i]
        if (buffer.data.size > s.length) buffer.data[s.length] = '\u0000'
        buffer.sizeCopied = s.length
    }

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

open class CursorWrapper(private val cursor: Cursor?) {
    fun getWrappedCursor(): Cursor? = cursor
    fun getCount(): Int = cursor?.getCount() ?: 0
    fun getColumnNames(): Array<String> = cursor?.getColumnNames() ?: emptyArray()
    fun getColumnCount(): Int = cursor?.getColumnCount() ?: 0
    fun getColumnName(index: Int): String = cursor?.getColumnName(index) ?: ""
    fun getColumnIndex(name: String): Int = cursor?.getColumnIndex(name) ?: -1
    fun getColumnIndexOrThrow(name: String): Int = cursor?.getColumnIndexOrThrow(name) ?: -1
    fun moveToPosition(position: Int): Boolean = cursor?.moveToPosition(position) ?: false
    fun getPosition(): Int = cursor?.getPosition() ?: -1
    fun isClosed(): Boolean = cursor?.isClosed() ?: true
    fun close() { cursor?.close() }
    fun getString(columnIndex: Int): String? = cursor?.getString(columnIndex)
    fun getInt(columnIndex: Int): Int = cursor?.getInt(columnIndex) ?: 0
    fun getLong(columnIndex: Int): Long = cursor?.getLong(columnIndex) ?: 0L
    fun getDouble(columnIndex: Int): Double = cursor?.getDouble(columnIndex) ?: 0.0
    fun getFloat(columnIndex: Int): Float = cursor?.getFloat(columnIndex) ?: 0f
    fun getBlob(columnIndex: Int): ByteArray? = cursor?.getBlob(columnIndex)
    fun getType(columnIndex: Int): Int = cursor?.getType(columnIndex) ?: 0
    fun isNull(columnIndex: Int): Boolean = cursor?.isNull(columnIndex) ?: true
    fun getExtras(): Bundle = cursor?.getExtras() ?: Bundle()
    fun getWantsAllOnMoveCalls(): Boolean = cursor?.getWantsAllOnMoveCalls() ?: false
    fun getNotificationUri(): android.net.Uri? = cursor?.getNotificationUri()
    fun getNotificationUris(): MutableList<android.net.Uri> = cursor?.getNotificationUris() ?: ArrayList()
    fun deactivate() { cursor?.deactivate() }
    fun copyStringToBuffer(columnIndex: Int, buffer: CharArrayBuffer) { cursor?.copyStringToBuffer(columnIndex, buffer) }
    fun moveToFirst(): Boolean = cursor?.moveToFirst() ?: false
    fun moveToLast(): Boolean = cursor?.moveToLast() ?: false
    fun moveToNext(): Boolean = cursor?.moveToNext() ?: false
    fun moveToPrevious(): Boolean = cursor?.moveToPrevious() ?: false
    fun move(offset: Int): Boolean = cursor?.move(offset) ?: false
    fun isFirst(): Boolean = cursor?.isFirst() ?: false
    fun isLast(): Boolean = cursor?.isLast() ?: false
    fun isBeforeFirst(): Boolean = cursor?.isBeforeFirst() ?: true
    fun isAfterLast(): Boolean = cursor?.isAfterLast() ?: true
    fun requery(): Boolean = cursor?.requery() ?: false
    fun getExtras2(): Bundle = cursor?.getExtras() ?: Bundle()
    fun getColumnIndex2(name: String): Int = cursor?.getColumnIndex(name) ?: -1
    fun setNotificationUri2(cr: android.content.ContentResolver?, uri: android.net.Uri?) { cursor?.setNotificationUri(cr, uri) }
    fun registerContentObserver2(o: ContentObserver) { cursor?.registerContentObserver(o) }
    fun unregisterContentObserver2(o: ContentObserver) { cursor?.unregisterContentObserver(o) }
    fun registerDataSetObserver2(o: DataSetObserver) { cursor?.registerDataSetObserver(o) }
    fun unregisterDataSetObserver2(o: DataSetObserver) { cursor?.unregisterDataSetObserver(o) }
}

open class AbstractWindowedCursor : Cursor() {
    private var windowValue: CursorWindow? = null
    fun getWindow(): CursorWindow? = windowValue
    fun setWindow(window: CursorWindow?) { windowValue = window }
    fun hasWindow(): Boolean = windowValue != null
    fun isBlob(columnIndex: Int): Boolean = getType(columnIndex) == 4
    fun isString(columnIndex: Int): Boolean = getType(columnIndex) == 3
    fun isLong(columnIndex: Int): Boolean = getType(columnIndex) == 1
    fun isFloat(columnIndex: Int): Boolean = getType(columnIndex) == 2
    override fun isNull(columnIndex: Int): Boolean = getType(columnIndex) == 0
}
