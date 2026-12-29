// ABI client: android.database real state through the public SDK surface
// (Cursor observers/notification/deactivate/copyStringToBuffer, CursorWrapper
// delegation, ContentObserver, DataSetObserver, CursorWindow, SQLiteDatabase,
// SQLiteOpenHelper, SQLiteQueryBuilder, SQLiteQuery.fillWindow, closable).
fun main() {
    val ctx = android.app.Application()

    // Cursor observers + notification + deactivate
    val c = android.database.MatrixCursor(arrayOf("name", "n"))
    c.addRow(arrayOf("alpha", 1)); c.addRow(arrayOf("beta", 2))
    var obsChanges = 0
    val co = object : android.database.ContentObserver(null) {
        override fun deliverSelfNotifications(): Boolean = true
        override fun onChange(selfChange: Boolean, uri: android.net.Uri?) { obsChanges++ }
    }
    var dsChanged = 0
    val dso = object : android.database.DataSetObserver() {
        override fun onChanged() { dsChanged++ }
    }
    val resolver = ctx.getContentResolver()
    c.registerContentObserver(co)
    c.registerDataSetObserver(dso)
    c.setNotificationUri(resolver, android.net.Uri.parse("content://test/items"))
    println("cursor.uri=" + c.getNotificationUri() + " uris=" + c.getNotificationUris()?.size)
    c.moveToFirst()
    val buf = android.database.CharArrayBuffer(16)
    c.copyStringToBuffer(0, buf)
    println("cursor.copy=" + buf.sizeCopied + " " + String(buf.data, 0, buf.sizeCopied) + " wants=" + c.getWantsAllOnMoveCalls())
    c.deactivate()
    c.unregisterContentObserver(co); c.unregisterDataSetObserver(dso)

    // ContentObserver + DataSetObserver direct dispatch
    co.onChange(true, android.net.Uri.parse("content://x"))
    println("observer.changes=" + obsChanges + " self=" + co.deliverSelfNotifications())
    android.database.DataSetObservable().apply { registerObserver(dso); notifyChanged(); unregisterObserver(dso) }
    println("dataset.changed=" + dsChanged)

    // CursorWrapper delegation
    val w = android.database.CursorWrapper(c)
    w.setNotificationUri(resolver, android.net.Uri.parse("content://wrap/x"))
    val buf2 = android.database.CharArrayBuffer(8)
    w.moveToFirst(); w.copyStringToBuffer(0, buf2)
    println("wrapper=" + w.getNotificationUri() + " copy=" + buf2.sizeCopied + " wants=" + w.getWantsAllOnMoveCalls() + " uri2=" + w.getNotificationUris()?.size)

    // CursorWindow
    val win = android.database.CursorWindow("w", 4096)
    win.setNumColumns(2); win.setStartPosition(0)
    println("window=" + win.getNumRows() + " start=" + win.getStartPosition() + " null=" + win.isNull(0, 0))

    // SQLite database file
    val dir = java.io.File(java.lang.System.getProperty("java.io.tmpdir") ?: "/tmp")
    if (!dir.exists()) dir.mkdirs()
    val f = java.io.File(dir, "dbtest_" + java.lang.System.nanoTime() + ".db")
    val db = android.database.sqlite.SQLiteDatabase.openOrCreateDatabase(f.getAbsolutePath(), null)
    db.execSQL("CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT, score REAL)")
    db.execSQL("INSERT INTO t (name, score) VALUES ('a', 1.5), ('b', 2.5)")
    println("db.open=" + db.isOpen() + " ro=" + db.isReadOnly())
    db.setLocale(java.util.Locale.US); db.setMaxSqlCacheSize(32)
    println("db.locked=" + db.isDbLockedByCurrentThread() + " yield=" + db.yieldIfContendedSafely() + " y=" + db.yieldIfContendedSafely(10L))
    db.beginTransaction()
    println("db.yieldInTx=" + db.yieldIfContendedSafely() + " inTx=" + db.inTransaction())
    db.setTransactionSuccessful(); db.endTransaction()
    println("db.yieldAfter=" + db.yieldIfContendedSafely())

    // SQLiteQueryBuilder
    val qb = android.database.sqlite.SQLiteQueryBuilder()
    qb.setTables("t"); qb.setStrict(true); qb.setStrictColumns(true); qb.setStrictGrammar(true)
    qb.setProjectionMap(HashMap(mapOf("nm" to "name")))
    val factory = object : android.database.sqlite.SQLiteDatabase.CursorFactory {
        override fun newCursor(db: android.database.sqlite.SQLiteDatabase?, driver: android.database.sqlite.SQLiteCursorDriver?, editTable: String?, query: android.database.sqlite.SQLiteQuery?): android.database.Cursor = android.database.MatrixCursor(arrayOf("x"))
    }
    qb.setCursorFactory(factory)
    println("qb=" + qb.getProjectionMap()?.get("nm") + " strict=" + qb.isStrict() + "," + qb.isStrictColumns() + "," + qb.isStrictGrammar() + " factory=" + (qb.getCursorFactory() === factory) + " query=" + qb.buildQuery(arrayOf("nm", "score"), "id > 0", null, null, "id", "1"))

    // Query through the public rawQuery path
    val cur = db.rawQuery("SELECT name, score FROM t ORDER BY id", emptyArray())
    cur.moveToFirst()
    println("rawQuery=" + cur.getCount() + " first=" + cur.getString(0) + " score=" + cur.getDouble(1) + " cols=" + cur.getColumnCount())
    cur.close()

    // SQLiteOpenHelper create/open/configure callbacks
    class Helper : android.database.sqlite.SQLiteOpenHelper(ctx, "helper_" + java.lang.System.nanoTime() + ".db", null, 2) {
        override fun onCreate(db: android.database.sqlite.SQLiteDatabase) { db.execSQL("CREATE TABLE c (id INTEGER)") }
        override fun onUpgrade(db: android.database.sqlite.SQLiteDatabase, oldVersion: Int, newVersion: Int) { }
    }
    val helper = Helper()
    val hdb = helper.getWritableDatabase()
    println("helper=" + (helper.getDatabaseName()?.startsWith("helper_") == true) + " open=" + hdb.isOpen())
    helper.close()
    db.close()
    f.delete()

    println("END")
}
