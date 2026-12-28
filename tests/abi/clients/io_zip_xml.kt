// ABI client: java.io streams/RandomAccessFile, GZIP/Zip streams, MessageDigest, zip CRC, formatting, XML DOM, org.json, URL encode.
fun main() {
    // File IO via host fs
    val dir = java.io.File("/tmp/abi_io_dir")
    dir.mkdirs()
    val f = java.io.File(dir, "a.txt")
    java.io.FileOutputStream(f).use { it.write("line1\nline2\n".toByteArray()) }
    println("file.exists=" + f.exists() + " len=" + f.length() + " name=" + f.name)
    println("file.canonical=" + (f.canonicalPath.endsWith("a.txt")))
    val lines = java.io.BufferedReader(java.io.FileReader(f)).use { r -> val out = ArrayList<String>(); var l = r.readLine(); while (l != null) { out.add(l); l = r.readLine() }; out }
    println("file.lines=" + lines)
    val buf = java.io.BufferedInputStream(java.io.FileInputStream(f))
    println("buf.first=" + buf.read() + " avail=" + (buf.available() >= 0))
    buf.close()
    val raf = java.io.RandomAccessFile(f, "rw")
    raf.seek(0); raf.write("LINE1".toByteArray()); raf.seek(0)
    println("raf.read=" + raf.readLine() + " len=" + raf.length())
    raf.close()
    // rename / delete
    val f2 = java.io.File(dir, "b.txt")
    println("file.rename=" + f.renameTo(f2) + " f2exists=" + f2.exists())
    println("file.delete=" + f2.delete() + " exists=" + f2.exists())
    dir.delete()

    // Data streams
    val bos = java.io.ByteArrayOutputStream()
    val dos = java.io.DataOutputStream(bos)
    dos.writeUTF("hello"); dos.writeInt(7); dos.writeDouble(2.5); dos.writeLong(99L); dos.writeBoolean(false)
    val dis = java.io.DataInputStream(java.io.ByteArrayInputStream(bos.toByteArray()))
    println("data.utf=" + dis.readUTF() + " i=" + dis.readInt() + " d=" + dis.readDouble() + " l=" + dis.readLong() + " z=" + dis.readBoolean())

    // StringReader/StringWriter/Pushback
    val sw = java.io.StringWriter()
    sw.write("abc"); sw.append("def")
    println("sw=" + sw.toString())
    val sr = java.io.StringReader("xy")
    println("sr=" + sr.read() + "," + sr.read() + "," + sr.read())

    // GZIP
    val raw = java.io.ByteArrayOutputStream()
    val gz = java.util.zip.GZIPOutputStream(raw)
    gz.write("compress me".toByteArray()); gz.close()
    val gzBytes = raw.toByteArray()
    val gun = java.util.zip.GZIPInputStream(java.io.ByteArrayInputStream(gzBytes))
    val out = java.io.ByteArrayOutputStream(); val tmp = ByteArray(64); var n = gun.read(tmp); while (n > 0) { out.write(tmp, 0, n); n = gun.read(tmp) }
    gun.close()
    println("gzip=" + String(out.toByteArray()) + " size=" + gzBytes.size)

    // Zip
    val zbo = java.io.ByteArrayOutputStream()
    val zos = java.util.zip.ZipOutputStream(zbo)
    zos.putNextEntry(java.util.zip.ZipEntry("dir/hello.txt"))
    zos.write("zip content".toByteArray().let { "zip content".toByteArray() })
    zos.closeEntry()
    zos.putNextEntry(java.util.zip.ZipEntry("second.txt"))
    zos.write("two".toByteArray())
    zos.closeEntry()
    zos.close()
    val zis = java.util.zip.ZipInputStream(java.io.ByteArrayInputStream(zbo.toByteArray()))
    var ze = zis.nextEntry
    val entries = ArrayList<String>()
    while (ze != null) { entries.add(ze.name); ze = zis.nextEntry }
    println("zip.entries=" + entries)
    zis.close()
    println("zip.bytes=" + (zbo.size() > 0))

    // MessageDigest SHA-256 / MD5
    val sha = java.security.MessageDigest.getInstance("SHA-256")
    val hex = sha.digest("abc".toByteArray()).joinToString("") { String.format("%02x", it.toInt() and 0xff) }
    println("sha256=" + hex)
    val md5 = java.security.MessageDigest.getInstance("MD5")
    println("md5=" + md5.digest("abc".toByteArray()).joinToString("") { String.format("%02x", it.toInt() and 0xff) })

    // CRC32
    val crc = java.util.zip.CRC32()
    crc.update("123456789".toByteArray())
    println("crc32=" + crc.value)

    // Number/Date formatting
    println("date.format=" + java.text.SimpleDateFormat("yyyy-MM-dd HH:mm:ss").format(java.util.Date(0L)))
    println("decimal.format=" + java.text.DecimalFormat("0.00").format(3.14159))
    println("message.format=" + java.text.MessageFormat.format("Hello {0}, {1}!", "World", 42))

    // XML DOM
    val dbf = javax.xml.parsers.DocumentBuilderFactory.newInstance()
    val db = dbf.newDocumentBuilder()
    val doc = db.parse(java.io.ByteArrayInputStream("<root a=\"1\"><item>one</item><item>two</item></root>".toByteArray()))
    println("xml.root=" + doc.documentElement.tagName + " attr=" + doc.documentElement.getAttribute("a"))
    val nodes = doc.documentElement.getElementsByTagName("item")
    println("xml.items=" + nodes.length + " " + nodes.item(0).textContent + "," + nodes.item(1).textContent)

    // JSONObject / JSONArray (org.json in android.jar)
    val jo = org.json.JSONObject()
    jo.put("name", "bob"); jo.put("age", 30); jo.put("ok", true)
    jo.put("arr", org.json.JSONArray().put(1).put("x"))
    val parsed = org.json.JSONObject(jo.toString())
    println("json.name=" + parsed.getString("name") + " age=" + parsed.getInt("age") + " ok=" + parsed.getBoolean("ok"))
    println("json.arr=" + parsed.getJSONArray("arr").length() + " " + parsed.getJSONArray("arr").getString(1))
    println("json.has=" + parsed.has("name") + " " + parsed.has("nope") + " opt=" + parsed.optString("nope", "def"))

    // URL / Uri / URLEncoder
    println("urlenc=" + java.net.URLEncoder.encode("a b&c", "UTF-8"))
    println("urldec=" + java.net.URLDecoder.decode("a+b%26c", "UTF-8"))
    println("uri.encode=" + android.net.Uri.encode("a b"))

    println("END")
}
