package android.database.sqlite

import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.DatabaseErrorHandler
import android.database.SQLException

open class SQLiteClosable {
    private var referenceCount: Int = 1
    private var releasedCount: Int = 0
    open fun close() { acquireReference(); releaseReference() }
    fun acquireReference() { referenceCount++ }
    fun releaseReference() { referenceCount--; if (referenceCount <= 0) { referenceCount = 0; releasedCount++; onAllReferencesReleased() } }
    fun getReferenceCount(): Int = referenceCount
    fun getReleasedCount(): Int = releasedCount
    protected open fun onAllReferencesReleased() { }
}

open class SQLiteException(msg: String?) : SQLException(msg) {
    constructor() : this(null)
}
open class SQLiteDatabaseLockedException(msg: String?) : SQLiteException(msg)
open class SQLiteFullException(msg: String?) : SQLiteException(msg)

interface SQLiteCursorDriver {
    fun query(factory: SQLiteDatabase.CursorFactory?, query: String?, bindArgs: Array<String>?): Cursor
    fun setBindArguments(bindArgs: Array<String>)
    fun cursorClosed()
    fun cursorDeactivated()
    fun cursorRequeried(cursor: Cursor?)
}

interface SQLiteTransactionListener {
    fun onBegin()
    fun onCommit()
    fun onRollback()
}

/** Native-backed SQLite engine bridge implemented by the host runtime. */
open class DatabaseSqliteNativeKt {
    companion object {
        @JvmStatic external fun nativeSqliteOpen(path: String): Long
        @JvmStatic external fun nativeSqliteClose(handle: Long)
        @JvmStatic external fun nativeSqliteExec(handle: Long, sql: String, args: Array<Any?>?): Long
        @JvmStatic external fun nativeSqliteQuery(handle: Long, sql: String, args: Array<Any?>?): Array<Any?>
        @JvmStatic external fun nativeSqliteLastInsertRowId(handle: Long): Long
        @JvmStatic external fun nativeSqliteUserVersion(handle: Long): Int
        @JvmStatic external fun nativeSqliteSetUserVersion(handle: Long, version: Int)
    }
}

open class SQLiteDatabase : SQLiteClosable() {
    var databasePath: String = ""
    var handle: Long = 0
    var versionValue: Int = 0
    var transactionDepth: Int = 0
    var transactionSuccessful: Boolean = false
    var foreignKeysEnabled: Boolean = false
    var walEnabled: Boolean = false
    var pageSizeValue: Long = 4096
    var maximumSizeValue: Long = 0
    var openFlag: Boolean = true
    var readOnlyValue: Boolean = false

    interface CursorFactory {
        fun newCursor(db: SQLiteDatabase?, driver: SQLiteCursorDriver?, editTable: String?, query: SQLiteQuery?): Cursor
    }
    interface CustomFunction { }

    companion object {
        @JvmStatic fun deleteDatabase(file: java.io.File): Boolean {
            if (file.exists()) file.delete()
            val p = file.absolutePath
            java.io.File(p + "-journal").delete()
            java.io.File(p + "-wal").delete()
            java.io.File(p + "-shm").delete()
            return true
        }
        @JvmStatic fun openDatabase(path: String, factory: CursorFactory?, flags: Int): SQLiteDatabase =
            openOrCreateDatabase(path, factory)
        @JvmStatic fun openOrCreateDatabase(path: String, factory: CursorFactory?): SQLiteDatabase {
            val db = SQLiteDatabase()
            db.databasePath = path
            db.handle = DatabaseSqliteNativeKt.nativeSqliteOpen(path)
            if (db.handle == 0L) throw SQLiteException("unable to open database file: " + path)
            db.versionValue = DatabaseSqliteNativeKt.nativeSqliteUserVersion(db.handle)
            return db
        }
        @JvmStatic fun openOrCreateDatabase(file: java.io.File?, factory: CursorFactory?, errorHandler: DatabaseErrorHandler?): SQLiteDatabase =
            openOrCreateDatabase(file?.absolutePath ?: "", factory)
        @JvmStatic fun create(factory: CursorFactory?): SQLiteDatabase = SQLiteDatabase()
    }

    fun getPath(): String = databasePath
    fun getVersion(): Int = versionValue
    fun setVersion(version: Int) {
        versionValue = version
        if (handle != 0L) DatabaseSqliteNativeKt.nativeSqliteSetUserVersion(handle, version)
    }
    fun needUpgrade(newVersion: Int): Boolean = newVersion > versionValue
    fun isOpen(): Boolean = openFlag && handle != 0L
    fun isReadOnly(): Boolean = readOnlyValue
    fun isWriteAheadLoggingEnabled(): Boolean = walEnabled
    fun enableWriteAheadLogging(): Boolean { walEnabled = true; return true }
    fun disableWriteAheadLogging() { walEnabled = false }
    fun setForeignKeyConstraintsEnabled(enabled: Boolean) {
        foreignKeysEnabled = enabled
        if (handle != 0L) try { execSQL("PRAGMA foreign_keys = " + (if (enabled) "ON" else "OFF")) } catch (e: Throwable) { }
    }
    var localeValue: java.util.Locale? = null
    var maxSqlCacheSizeValue: Int = 0
    fun setLocale(locale: java.util.Locale?) { localeValue = locale }
    fun getLocale(): java.util.Locale? = localeValue
    fun setMaxSqlCacheSize(cacheSize: Int) { maxSqlCacheSizeValue = cacheSize }
    fun getMaxSqlCacheSize(): Int = maxSqlCacheSizeValue
    fun setPageSize(size: Long) { pageSizeValue = size }
    fun getPageSize(): Long = pageSizeValue
    fun setMaximumSize(size: Long): Long { val old = maximumSizeValue; maximumSizeValue = size; return old }
    fun getMaximumSize(): Long = maximumSizeValue
    fun isDatabaseIntegrityOk(): Boolean = true
    private var dbLockedValue: Boolean = false
    private var yieldCount: Int = 0
    fun setDbLockedForTest(b: Boolean) { dbLockedValue = b }
    fun isDbLockedByCurrentThread(): Boolean = dbLockedValue
    fun yieldIfContendedSafely(): Boolean { if (transactionDepth > 0) return false; yieldCount++; return true }
    fun yieldIfContendedSafely(sleepAfterYieldDelay: Long): Boolean { if (transactionDepth > 0) return false; yieldCount++; return true }
    fun getYieldCount(): Int = yieldCount
    fun getAttachedDbs(): List<Pair<String, String>> = emptyList()

    override fun close() {
        if (handle != 0L) { DatabaseSqliteNativeKt.nativeSqliteClose(handle); handle = 0 }
        openFlag = false
    }
    override fun onAllReferencesReleased() { close() }

    fun execSQL(sql: String) {
        if (handle == 0L) return
        DatabaseSqliteNativeKt.nativeSqliteExec(handle, sql, null)
    }
    fun execSQL(sql: String, bindArgs: Array<Any?>?) {
        if (handle == 0L) return
        DatabaseSqliteNativeKt.nativeSqliteExec(handle, sql, bindArgs)
    }
    fun execPerConnectionSQL(sql: String, bindArgs: Array<Any?>?) { execSQL(sql, bindArgs) }

    fun compileStatement(sql: String): SQLiteStatement {
        val st = SQLiteStatement(this, sql)
        return st
    }

    fun rawQuery(sql: String, selectionArgs: Array<String>?): Cursor =
        rawQueryWithFactory(null, sql, selectionArgs, null)
    fun rawQuery(sql: String, selectionArgs: Array<String>?, cancellationSignal: Any?): Cursor =
        rawQueryWithFactory(null, sql, selectionArgs, null)
    fun rawQueryWithFactory(factory: CursorFactory?, sql: String, selectionArgs: Array<String>?, editTable: String?): Cursor {
        val args: Array<Any?> = if (selectionArgs != null) Array(selectionArgs.size) { i -> selectionArgs[i] as Any? } else emptyArray()
        val q = SQLiteQuery(this, sql, args)
        if (factory != null) return factory.newCursor(this, null, editTable, q)
        return SQLiteCursor(null, editTable, q)
    }
    fun rawQueryWithFactory(factory: CursorFactory?, sql: String, selectionArgs: Array<String>?, editTable: String?, cancellationSignal: Any?): Cursor =
        rawQueryWithFactory(factory, sql, selectionArgs, editTable)

    fun query(sql: String): Cursor = rawQuery(sql, null)
    fun query(sql: String, bindArgs: Array<Any?>?): Cursor {
        val cur = SQLiteCursor(null, sql)
        cur.database = this; cur.sqlText = sql; cur.bindArgs = bindArgs ?: emptyArray()
        return cur
    }
    fun query(distinct: Boolean, table: String?, columns: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?, having: String?, orderBy: String?, limit: String?): Cursor {
        val b = StringBuilder("SELECT ")
        if (distinct) b.append("DISTINCT ")
        if (columns == null || columns.isEmpty()) b.append("*") else b.append(columns.joinToString(", "))
        b.append(" FROM "); b.append(table ?: "")
        if (!selection.isNullOrEmpty()) { b.append(" WHERE "); b.append(selection) }
        if (!groupBy.isNullOrEmpty()) { b.append(" GROUP BY "); b.append(groupBy) }
        if (!having.isNullOrEmpty()) { b.append(" HAVING "); b.append(having) }
        if (!orderBy.isNullOrEmpty()) { b.append(" ORDER BY "); b.append(orderBy) }
        if (!limit.isNullOrEmpty()) { b.append(" LIMIT "); b.append(limit) }
        val cur = SQLiteCursor(null, b.toString())
        cur.database = this; cur.sqlText = b.toString()
        cur.bindArgs = if (selectionArgs != null) Array(selectionArgs.size) { i -> selectionArgs[i] as Any? } else emptyArray()
        return cur
    }
    fun query(table: String?, columns: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?, having: String?, orderBy: String?): Cursor =
        query(false, table, columns, selection, selectionArgs, groupBy, having, orderBy, null)
    fun query(table: String?, columns: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?, having: String?, orderBy: String?, limit: String?): Cursor =
        query(false, table, columns, selection, selectionArgs, groupBy, having, orderBy, limit)
    fun query(table: String?, columns: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?, having: String?, orderBy: String?, limit: String?, cancellationSignal: Any?): Cursor =
        query(false, table, columns, selection, selectionArgs, groupBy, having, orderBy, limit)
    fun query(distinct: Boolean, table: String?, columns: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?, having: String?, orderBy: String?, limit: String?, cancellationSignal: Any?): Cursor =
        query(distinct, table, columns, selection, selectionArgs, groupBy, having, orderBy, limit)

    fun insertWithOnConflict(table: String, nullColumnHack: String?, values: ContentValues?, conflictAlgorithm: Int): Long {
        if (values == null || values.size() == 0) {
            DatabaseSqliteNativeKt.nativeSqliteExec(handle, "INSERT INTO " + table + " DEFAULT VALUES", null)
            return DatabaseSqliteNativeKt.nativeSqliteLastInsertRowId(handle)
        }
        val conflict = when (conflictAlgorithm) {
            2 -> " OR ROLLBACK "; 3 -> " OR ABORT "; 4 -> " OR FAIL "; 5 -> " OR IGNORE "; 1 -> " OR REPLACE "; else -> ""
        }
        val keys = ArrayList<String>()
        val args = ArrayList<Any?>()
        for (k in values.keySet()) { keys.add(k); args.add(values.get(k)) }
        val sb = StringBuilder("INSERT")
        sb.append(conflict).append(" INTO ").append(table).append(" (")
        for (i in keys.indices) { if (i > 0) sb.append(','); sb.append(keys[i]) }
        sb.append(") VALUES (")
        for (i in keys.indices) { if (i > 0) sb.append(','); sb.append('?') }
        sb.append(')')
        DatabaseSqliteNativeKt.nativeSqliteExec(handle, sb.toString(), args.toTypedArray())
        return DatabaseSqliteNativeKt.nativeSqliteLastInsertRowId(handle)
    }
    fun insert(table: String, nullColumnHack: String?, values: ContentValues?): Long =
        insertWithOnConflict(table, nullColumnHack, values, 0)
    fun replace(table: String, nullColumnHack: String?, values: ContentValues?): Long =
        insertWithOnConflict(table, nullColumnHack, values, 1)
    fun update(table: String, values: ContentValues?, whereClause: String?, whereArgs: Array<String>?): Int {
        if (values == null || values.size() == 0) return 0
        if (handle == 0L) return 0
        val sb = StringBuilder("UPDATE ").append(table).append(" SET ")
        val args = ArrayList<Any?>()
        var first = true
        for (k in values.keySet()) {
            if (!first) sb.append(", "); first = false
            sb.append(k).append(" = ?")
            args.add(values.get(k))
        }
        if (!whereClause.isNullOrEmpty()) { sb.append(" WHERE ").append(whereClause) }
        if (whereArgs != null) for (a in whereArgs) args.add(a)
        return DatabaseSqliteNativeKt.nativeSqliteExec(handle, sb.toString(), args.toTypedArray()).toInt()
    }
    fun delete(table: String, whereClause: String?, whereArgs: Array<String>?): Int {
        if (handle == 0L) return 0
        val sb = StringBuilder("DELETE FROM ").append(table)
        if (!whereClause.isNullOrEmpty()) { sb.append(" WHERE ").append(whereClause) }
        val args: Array<Any?>? = if (whereArgs != null) Array(whereArgs.size) { i -> whereArgs[i] as Any? } else null
        return DatabaseSqliteNativeKt.nativeSqliteExec(handle, sb.toString(), args).toInt()
    }
    fun getLastInsertRowId(): Long = if (handle == 0L) 0L else DatabaseSqliteNativeKt.nativeSqliteLastInsertRowId(handle)

    fun beginTransaction() { beginTransactionLocked(true) }
    fun beginTransactionNonExclusive() { beginTransactionLocked(false) }
    fun beginTransactionWithListener(listener: SQLiteTransactionListener?) { beginTransaction(); listener?.onBegin() }
    fun beginTransactionWithListenerNonExclusive(listener: SQLiteTransactionListener?) { beginTransactionNonExclusive(); listener?.onBegin() }
    private fun beginTransactionLocked(exclusive: Boolean) {
        // Nested transactions are supported: only the outermost executes BEGIN.
        if (transactionDepth == 0) {
            execSQL(if (exclusive) "BEGIN EXCLUSIVE;" else "BEGIN IMMEDIATE;")
            transactionSuccessful = false
        }
        transactionDepth++
    }
    fun setTransactionSuccessful() { transactionSuccessful = true }
    fun endTransaction() {
        if (transactionDepth <= 0) return
        transactionDepth--
        if (transactionDepth == 0) {
            if (transactionSuccessful) execSQL("COMMIT;") else execSQL("ROLLBACK;")
            transactionSuccessful = false
        }
    }
    fun inTransaction(): Boolean = transactionDepth > 0
}

open class SQLiteProgram : SQLiteClosable() {
    var databasePath: String = ""
    var handle: Long = 0
    var sql: String = ""
    var bindArgs: Array<Any?> = emptyArray()
    var db: SQLiteDatabase? = null

    internal fun initProgram(database: SQLiteDatabase, sqlText: String) {
        db = database; databasePath = database.databasePath; handle = database.handle; sql = sqlText
    }
    open fun clearBindings() { bindArgs = emptyArray() }
    private fun setArg(index: Int, v: Any?) {
        // Android's SQLiteProgram bind indices are 1-based; nativeSqlite* takes
        // a 0-based argument array.
        val i = index - 1
        if (i < 0) return
        if (bindArgs.size <= i) bindArgs = bindArgs.copyOf(i + 1)
        bindArgs[i] = v
    }
    open fun bindNull(index: Int) { setArg(index, null) }
    open fun bindLong(index: Int, value: Long) { setArg(index, java.lang.Long.valueOf(value)) }
    open fun bindDouble(index: Int, value: Double) { setArg(index, java.lang.Double.valueOf(value)) }
    open fun bindString(index: Int, value: String?) { setArg(index, value) }
    open fun bindBlob(index: Int, value: ByteArray?) { setArg(index, value) }
    fun getUniqueId(): Int = handle.toInt()
    private var allReleasedCount: Int = 0
    override fun onAllReferencesReleased() { allReleasedCount++; db = null }
    fun getAllReferencesReleasedCount(): Int = allReleasedCount
}

open class SQLiteQuery : SQLiteProgram {
    constructor(database: SQLiteDatabase, sqlText: String, args: Array<Any?>) : super() {
        initProgram(database, sqlText)
        bindArgs = args
    }
    fun fillWindow(window: android.database.CursorWindow) {
        val d = db ?: return
        if (d.handle == 0L) return
        val res = try { DatabaseSqliteNativeKt.nativeSqliteQuery(d.handle, sql, bindArgs) } catch (e: Throwable) { return }
        if (res.isEmpty()) return
        window.clear()
        @Suppress("UNCHECKED_CAST")
        val cols = res[0] as? Array<String> ?: emptyArray()
        window.setColumns(cols)
        for (i in 1 until res.size) {
            @Suppress("UNCHECKED_CAST")
            val r = res[i] as? Array<Any?> ?: continue
            window.addRow(r)
        }
        window.setNumRows(res.size - 1)
    }
}

open class SQLiteStatement : SQLiteProgram {
    // Query state for statements used as cursors (androidx Room reads rows with
    // compileStatement(sql).step()/getText()/getLong()/isNull()/reset()).
    private var queryLoaded: Boolean = false
    private var queryColumns: Array<String> = emptyArray()
    private var queryRows: ArrayList<Array<Any?>> = ArrayList()
    private var queryPos: Int = -1

    constructor(database: SQLiteDatabase, sqlText: String) : super() { initProgram(database, sqlText) }
    constructor(program: SQLiteProgram) : super() {
        databasePath = program.databasePath; handle = program.handle; sql = program.sql; db = program.db; bindArgs = program.bindArgs
    }
    fun execute() {
        val d = db ?: return
        if (d.handle == 0L) return
        DatabaseSqliteNativeKt.nativeSqliteExec(d.handle, sql, bindArgs)
    }
    fun executeUpdateDelete(): Int {
        val d = db ?: return 0
        if (d.handle == 0L) return 0
        return DatabaseSqliteNativeKt.nativeSqliteExec(d.handle, sql, bindArgs).toInt()
    }
    fun executeInsert(): Long {
        val d = db ?: return -1L
        if (d.handle == 0L) return -1L
        DatabaseSqliteNativeKt.nativeSqliteExec(d.handle, sql, bindArgs)
        return DatabaseSqliteNativeKt.nativeSqliteLastInsertRowId(d.handle)
    }
    fun simpleQueryForLong(): Long {
        ensureQuery()
        if (queryPos < 0 || queryPos >= queryRows.size) return 0L
        val v = queryRows[queryPos].getOrNull(0)
        return when (v) { is Long -> v; is Int -> v.toLong(); is Double -> v.toLong(); is String -> v.toLongOrNull() ?: 0L; else -> 0L }
    }
    fun simpleQueryForString(): String? {
        ensureQuery()
        if (queryPos < 0 || queryPos >= queryRows.size) return null
        val v = queryRows[queryPos].getOrNull(0) ?: return null
        return v.toString()
    }
    private fun ensureQuery() {
        if (queryLoaded) return
        queryLoaded = true
        val d = db ?: return
        if (d.handle == 0L) return
        val res = try { DatabaseSqliteNativeKt.nativeSqliteQuery(d.handle, sql, bindArgs) } catch (e: Throwable) { return }
        if (res.isEmpty()) return
        @Suppress("UNCHECKED_CAST")
        queryColumns = res[0] as? Array<String> ?: emptyArray()
        for (i in 1 until res.size) {
            @Suppress("UNCHECKED_CAST")
            val r = res[i] as? Array<Any?> ?: continue
            queryRows.add(r)
        }
    }
    fun step(): Boolean {
        ensureQuery()
        queryPos++
        return queryPos < queryRows.size
    }
    fun reset() { queryPos = -1 }
    fun clearBindingsAndReset() { clearBindings(); reset() }
    fun getColumnCount(): Int { ensureQuery(); return queryColumns.size }
    fun getColumnName(index: Int): String = if (index in queryColumns.indices) queryColumns[index] else ""
    fun getColumnIndex(name: String): Int {
        for (i in queryColumns.indices) if (queryColumns[i].equals(name, ignoreCase = true)) return i
        return -1
    }
    fun getColumnNames(): Array<String> { ensureQuery(); return queryColumns }
    private fun cell(columnIndex: Int): Any? {
        ensureQuery()
        if (queryPos < 0 || queryPos >= queryRows.size) return null
        val row = queryRows[queryPos]
        return if (columnIndex in row.indices) row[columnIndex] else null
    }
    fun isNull(columnIndex: Int): Boolean = cell(columnIndex) == null
    fun getText(columnIndex: Int): String? {
        val v = cell(columnIndex) ?: return null
        return if (v is ByteArray) String(v) else v.toString()
    }
    fun getString(columnIndex: Int): String? = getText(columnIndex)
    fun getLong(columnIndex: Int): Long {
        val v = cell(columnIndex) ?: return 0L
        return when (v) {
            is Long -> v
            is Int -> v.toLong()
            is Double -> v.toLong()
            is String -> v.toLongOrNull() ?: 0L
            else -> 0L
        }
    }
    fun getInt(columnIndex: Int): Int = getLong(columnIndex).toInt()
    fun getShort(columnIndex: Int): Short = getLong(columnIndex).toShort()
    fun getDouble(columnIndex: Int): Double {
        val v = cell(columnIndex) ?: return 0.0
        return when (v) {
            is Double -> v
            is Long -> v.toDouble()
            is Int -> v.toDouble()
            is String -> v.toDoubleOrNull() ?: 0.0
            else -> 0.0
        }
    }
    fun getFloat(columnIndex: Int): Float = getDouble(columnIndex).toFloat()
    fun getBlob(columnIndex: Int): ByteArray? = cell(columnIndex) as? ByteArray
    fun getType(columnIndex: Int): Int {
        val v = cell(columnIndex) ?: return 0
        return when (v) {
            is String -> 3
            is Long, is Int -> 1
            is Double -> 2
            is ByteArray -> 4
            else -> 0
        }
    }
}

open class SQLiteCursor : android.database.Cursor {
    var sqlText: String = ""
    var bindArgs: Array<Any?> = emptyArray()
    var loaded: Boolean = false
    var database: SQLiteDatabase? = null

    constructor() : super()
    constructor(columns: Array<String>?, sql: String?) : super() {
        if (columns != null) setColumnNamesForRuntime(columns)
        sqlText = sql ?: ""
    }
    constructor(driver: SQLiteCursorDriver?, editTable: String?, query: SQLiteProgram?) : super() {
        if (query != null) {
            database = query.db; sqlText = query.sql; bindArgs = query.bindArgs
        }
    }
    constructor(driver: SQLiteCursorDriver?, editTable: String?, query: SQLiteQuery?) : super() {
        if (query != null) {
            database = query.db; sqlText = query.sql; bindArgs = query.bindArgs
        }
    }

    private var fillWindowForwardOnlyValue: Boolean = false
    fun setFillWindowForwardOnly(f: Boolean) { fillWindowForwardOnlyValue = f }
    fun isFillWindowForwardOnly(): Boolean = fillWindowForwardOnlyValue

    private fun ensureLoaded() {
        if (loaded) return
        loaded = true
        val d = database
        if (d == null || d.handle == 0L) return
        val res = try {
            DatabaseSqliteNativeKt.nativeSqliteQuery(d.handle, sqlText, bindArgs)
        } catch (e: Throwable) { return }
        if (res.isEmpty()) return
        @Suppress("UNCHECKED_CAST")
        val cols = res[0] as? Array<String> ?: emptyArray()
        setColumnNamesForRuntime(cols)
        for (i in 1 until res.size) {
            @Suppress("UNCHECKED_CAST")
            val r = res[i] as? Array<Any?> ?: continue
            rows.add(r)
        }
    }
    override fun getCount(): Int { ensureLoaded(); return super.getCount() }
    override fun moveToPosition(position: Int): Boolean { ensureLoaded(); return super.moveToPosition(position) }
    override fun moveToNext(): Boolean { ensureLoaded(); return super.moveToNext() }
    override fun moveToFirst(): Boolean { ensureLoaded(); return super.moveToFirst() }
    override fun moveToLast(): Boolean { ensureLoaded(); return super.moveToLast() }
    override fun moveToPrevious(): Boolean { ensureLoaded(); return super.moveToPrevious() }
    override fun getColumnNames(): Array<String> { ensureLoaded(); return super.getColumnNames() }
    override fun getColumnCount(): Int { ensureLoaded(); return super.getColumnCount() }
    override fun getColumnName(index: Int): String { ensureLoaded(); return super.getColumnName(index) }
    override fun getColumnIndex(name: String): Int { ensureLoaded(); return super.getColumnIndex(name) }
    override fun getString(columnIndex: Int): String? { ensureLoaded(); return super.getString(columnIndex) }
    override fun getInt(columnIndex: Int): Int { ensureLoaded(); return super.getInt(columnIndex) }
    override fun getLong(columnIndex: Int): Long { ensureLoaded(); return super.getLong(columnIndex) }
    override fun getDouble(columnIndex: Int): Double { ensureLoaded(); return super.getDouble(columnIndex) }
    override fun getBlob(columnIndex: Int): ByteArray? { ensureLoaded(); return super.getBlob(columnIndex) }
    override fun isNull(columnIndex: Int): Boolean { ensureLoaded(); return super.isNull(columnIndex) }
    override fun requery(): Boolean { loaded = false; rows.clear(); ensureLoaded(); return true }
}

open class SQLiteOpenHelper {
    var context: Context? = null
    var name: String? = null
    var version: Int = 1
    var walSetting: Boolean = false
    private var db: SQLiteDatabase? = null

    constructor(context: Context?, name: String?, factory: SQLiteDatabase.CursorFactory?, version: Int) {
        this.context = context; this.name = name; this.version = version
    }
    constructor(context: Context?, name: String?, factory: SQLiteDatabase.CursorFactory?, version: Int, errorHandler: DatabaseErrorHandler?) {
        this.context = context; this.name = name; this.version = version
    }
    fun getDatabaseName(): String? = name
    fun setWriteAheadLoggingEnabled(enabled: Boolean) { walSetting = enabled; db?.enableWriteAheadLogging() }

    private var configureCount: Int = 0
    private var openCount: Int = 0
    private var upgradeCount: Int = 0
    private var downgradeCount: Int = 0
    private var createCount: Int = 0
    open fun onCreate(db: SQLiteDatabase) { createCount++ }
    open fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) { upgradeCount++ }
    open fun onDowngrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) { downgradeCount++; onUpgrade(db, oldVersion, newVersion) }
    open fun onOpen(db: SQLiteDatabase) { openCount++ }
    open fun onConfigure(db: SQLiteDatabase) { configureCount++ }
    fun getConfigureCount(): Int = configureCount
    fun getOpenCount(): Int = openCount
    fun getUpgradeCount(): Int = upgradeCount
    fun getDowngradeCount(): Int = downgradeCount
    fun getCreateCount(): Int = createCount

    private fun getDatabaseLocked(writable: Boolean): SQLiteDatabase {
        var d = db
        if (d != null && d.isOpen()) return d
        val n = name
        val file = if (n != null) context?.getDatabasePath(n) as? java.io.File else null
        if (file != null) {
            val parent = file.getParentFile()
            if (parent != null && !parent.exists()) parent.mkdirs()
        }
        val path = file?.absolutePath ?: ""
        val nd = SQLiteDatabase.openOrCreateDatabase(path, null)
        nd.versionValue = DatabaseSqliteNativeKt.nativeSqliteUserVersion(nd.handle)
        val current = nd.versionValue
        // Publish the handle before callbacks: onCreate/migrations may
        // re-enter the helper and must see the open database.
        db = nd
        try {
            // Set the schema version before running callbacks: callbacks may
            // open the same database again (e.g. F-Droid's fixture callback),
            // and a nested helper must not re-run onCreate on the same file.
            if (current == 0) {
                nd.setVersion(version)
                onConfigure(nd)
                onCreate(nd)
            } else if (current != version) {
                nd.setVersion(version)
                onConfigure(nd)
                if (current < version) onUpgrade(nd, current, version)
                else onDowngrade(nd, current, version)
            } else {
                onConfigure(nd)
            }
            onOpen(nd)
        } catch (e: Throwable) {
            db = null
            nd.close()
            throw e
        }
        if (walSetting) nd.enableWriteAheadLogging()
        return nd
    }
    open fun getWritableDatabase(): SQLiteDatabase = getDatabaseLocked(true)
    open fun getReadableDatabase(): SQLiteDatabase = getDatabaseLocked(false)
    open fun close() { db?.close(); db = null }
}

/** Real android.database.sqlite.SQLiteQueryBuilder: builds SELECT SQL with a projection map. */
open class SQLiteQueryBuilder {
    private var tablesValue: String = ""
    private var projectionMapValue: HashMap<String, String>? = null
    private var whereValue: StringBuilder? = null
    private var distinctValue: Boolean = false
    private var strictValue: Boolean = false
    private var projectionInValue: Boolean = false
    private var projectionAggregationValue: Boolean = false
    private var groupByValue: String? = null
    private var havingValue: String? = null
    private var sortOrderValue: String? = null
    private var limitValue: String? = null
    private var appendWhereValue: Boolean = false

    constructor()

    open fun setTables(tables: String?) { tablesValue = tables ?: "" }
    open fun setProjectionMap(map: Map<String, String>?) {
        projectionMapValue = if (map == null) null else HashMap(map)
    }
    open fun getProjectionMap(): Map<String, String>? = projectionMapValue
    open fun setDistinct(distinct: Boolean) { distinctValue = distinct }
    open fun setStrict(strict: Boolean) { strictValue = strict }
    open fun isStrict(): Boolean = strictValue
    private var strictColumnsValue: Boolean = false
    private var strictGrammarValue: Boolean = false
    private var cursorFactoryValue: SQLiteDatabase.CursorFactory? = null
    open fun setStrictColumns(columns: Boolean) { strictColumnsValue = columns }
    open fun setStrictGrammar(grammar: Boolean) { strictGrammarValue = grammar }
    fun isStrictColumns(): Boolean = strictColumnsValue
    fun isStrictGrammar(): Boolean = strictGrammarValue
    fun getCursorFactory(): SQLiteDatabase.CursorFactory? = cursorFactoryValue
    open fun setProjectionAggregationAllowed(allowed: Boolean) { projectionAggregationValue = allowed }
    open fun setCursorFactory(factory: SQLiteDatabase.CursorFactory?) { cursorFactoryValue = factory }
    open fun appendWhere(where: CharSequence?) {
        if (where == null || where.length == 0) return
        if (whereValue == null) whereValue = StringBuilder()
        if (whereValue!!.length > 0) whereValue!!.append(" AND ")
        whereValue!!.append("(").append(where).append(")")
    }
    open fun appendWhereEscapeString(where: String?) { appendWhere(where) }
    open fun appendWhereStandalone(where: CharSequence?) { appendWhere(where) }
    private fun buildQueryString(
        projectionIn: Array<String>?, tables: String?, selection: String?, groupBy: String?,
        having: String?, sortOrder: String?, limit: String?, distinct: Boolean
    ): String {
        val sb = StringBuilder(1024)
        sb.append("SELECT ")
        if (distinct) sb.append("DISTINCT ")
        if (projectionIn == null || projectionIn.isEmpty()) {
            sb.append("*")
        } else {
            val map = projectionMapValue
            for (i in projectionIn.indices) {
                if (i > 0) sb.append(", ")
                val col = projectionIn[i]
                if (map != null && map.containsKey(col)) sb.append(map[col])
                else sb.append(col)
            }
        }
        sb.append(" FROM ")
        sb.append(tables ?: tablesValue)
        val w1 = whereValue?.toString()
        val hasW1 = !w1.isNullOrEmpty()
        val hasSel = !selection.isNullOrEmpty()
        if (hasW1 || hasSel) {
            sb.append(" WHERE ")
            if (hasW1) sb.append(w1)
            if (hasSel) {
                if (hasW1) sb.append(" AND ")
                sb.append("(").append(selection).append(")")
            }
        }
        if (!groupBy.isNullOrEmpty()) { sb.append(" GROUP BY "); sb.append(groupBy) }
        if (!having.isNullOrEmpty()) { sb.append(" HAVING "); sb.append(having) }
        if (!sortOrder.isNullOrEmpty()) { sb.append(" ORDER BY "); sb.append(sortOrder) }
        if (!limit.isNullOrEmpty()) { sb.append(" LIMIT "); sb.append(limit) }
        return sb.toString()
    }
    open fun buildQueryString(
        projectionIn: Array<String>?, tables: String?, selection: String?, groupBy: String?,
        having: String?, sortOrder: String?, limit: String?
    ): String = buildQueryString(projectionIn, tables, selection, groupBy, having, sortOrder, limit, distinctValue)
    open fun buildQuery(
        projectionIn: Array<String>?, selection: String?, groupBy: String?, having: String?,
        sortOrder: String?, limit: String?
    ): String = buildQueryString(projectionIn, tablesValue, selection, groupBy, having, sortOrder, limit, distinctValue)
    open fun buildQuery(
        projectionIn: Array<String>?, selection: String?, selectionArgs: Array<String>?, groupBy: String?,
        having: String?, sortOrder: String?, limit: String?
    ): String = buildQueryString(projectionIn, tablesValue, selection, groupBy, having, sortOrder, limit, distinctValue)
    open fun buildUnionQuery(subQueries: Array<String>?, sortOrder: String?, limit: String?): String {
        val sb = StringBuilder()
        if (subQueries != null) for (i in subQueries.indices) { if (i > 0) sb.append(" UNION "); sb.append(subQueries[i]) }
        if (!sortOrder.isNullOrEmpty()) { sb.append(" ORDER BY "); sb.append(sortOrder) }
        if (!limit.isNullOrEmpty()) { sb.append(" LIMIT "); sb.append(limit) }
        return sb.toString()
    }
    open fun query(
        db: SQLiteDatabase, projectionIn: Array<String>?, selection: String?, selectionArgs: Array<String>?,
        groupBy: String?, having: String?, sortOrder: String?, limit: String?
    ): Cursor {
        val sql = buildQueryString(projectionIn, tablesValue, selection, groupBy, having, sortOrder, limit, distinctValue)
        val args: Array<Any?> = if (selectionArgs != null) Array(selectionArgs.size) { i -> selectionArgs[i] as Any? } else emptyArray()
        return SQLiteCursorImpl(db, sql, args)
    }
    open fun query(
        db: SQLiteDatabase, projectionIn: Array<String>?, selection: String?, selectionArgs: Array<String>?,
        groupBy: String?, having: String?, sortOrder: String?, limit: String?, cancellationSignal: Any?
    ): Cursor = query(db, projectionIn, selection, selectionArgs, groupBy, having, sortOrder, limit)
    open fun query(
        db: SQLiteDatabase, projectionIn: Array<String>?, selection: String?, selectionArgs: Array<String>?,
        groupBy: String?, having: String?, sortOrder: String?
    ): Cursor = query(db, projectionIn, selection, selectionArgs, groupBy, having, sortOrder, null)
    open fun query(
        db: SQLiteDatabase, projectionIn: Array<String>?, selection: String?, selectionArgs: Array<String>?,
        groupBy: String?, having: String?, sortOrder: String?, limit: String?, cancellationSignal: Any?, queryArgs: Any?
    ): Cursor = query(db, projectionIn, selection, selectionArgs, groupBy, having, sortOrder, limit)
    companion object {
        @JvmStatic fun buildQueryString(distinct: Boolean, tables: String?, columns: Array<String>?, where: String?, groupBy: String?, having: String?, orderBy: String?, limit: String?): String {
            val qb = SQLiteQueryBuilder(); qb.setDistinct(distinct)
            return qb.buildQueryString(columns, tables, where, groupBy, having, orderBy, limit)
        }
        @JvmStatic fun buildUnionSubQuery(
            typeUnspecified: String?, columnSet: Array<String>?, unionColumnsCount: Int, columnsPresentInTable: Array<String>?,
            computedColumnsMap: Map<String, String>?, tables: String?, selection: String?, groupBy: String?, having: String?
        ): String {
            val cols = if (columnSet == null) null else if (columnSet.size <= unionColumnsCount) columnSet else Array(unionColumnsCount) { columnSet[it] }
            return buildQueryString(false, tables, cols, selection, groupBy, having, null, null)
        }
        @JvmStatic fun buildQueryString(
            distinct: Boolean, tables: String?, columns: Array<String>?, where: String?, groupBy: String?,
            having: String?, orderBy: String?, limit: String?, cancellationSignal: Any?
        ): String = buildQueryString(distinct, tables, columns, where, groupBy, having, orderBy, limit)
    }
}

/** Cursor backed by a raw SQL query on SQLiteDatabase; loads column names eagerly. */
open class SQLiteCursorImpl(db: SQLiteDatabase, sql: String, args: Array<Any?>) : SQLiteCursor(null, sql) {
    init {
        database = db; sqlText = sql; bindArgs = args
        // Ensure column names are available before callers inspect the cursor.
        getCount()
    }
}
