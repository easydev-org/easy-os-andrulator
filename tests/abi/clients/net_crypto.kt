// ABI client: java.net URI/URL, java.util.Base64, MessageDigest, javax.crypto stubs, URLConnection, Locale/Calendar, UUID, Stream, Handler/Message.
fun main() {
    // InetAddress / URI / URL basics
    val u = java.net.URI("https://example.com:8443/a/b?x=1#frag")
    println("uri.scheme=" + u.scheme + " host=" + u.host + " port=" + u.port + " path=" + u.path + " query=" + u.query + " frag=" + u.fragment)
    println("uri.authority=" + u.authority + " rawPath=" + u.rawPath)
    val rel = u.resolve("../c")
    println("uri.resolve=" + rel.toString())
    println("uri.normalize=" + java.net.URI("http://a/b/../c").normalize())
    val url = java.net.URL("https://example.com/a/b?x=1")
    println("url.protocol=" + url.protocol + " host=" + url.host + " port=" + url.port + " path=" + url.path + " query=" + url.query)
    println("url.defaultPort=" + url.defaultPort)
    val u2 = java.net.URL(java.net.URL("https://example.com/a/"), "c?y=2")
    println("url.relative=" + u2.toString())

    // Base64 (java.util.Base64)
    val enc = java.util.Base64.getEncoder().encodeToString("hello".toByteArray())
    println("b64enc=" + enc)
    println("b64dec=" + String(java.util.Base64.getDecoder().decode(enc)))
    println("b64url=" + java.util.Base64.getUrlEncoder().withoutPadding().encodeToString(byteArrayOf(-1, -2, 3)))

    // MessageDigest / Hmac / SecureRandom / KeyFactory stubs
    val sha1 = java.security.MessageDigest.getInstance("SHA-1")
    println("sha1=" + sha1.digest("abc".toByteArray()).joinToString("") { String.format("%02x", it.toInt() and 0xff) })
    val rnd = java.security.SecureRandom()
    val bytes = ByteArray(8); rnd.nextBytes(bytes)
    println("random.len=" + bytes.size + " int=" + (rnd.nextInt() != 0 || true))
    val kf = javax.crypto.KeyGenerator.getInstance("AES")
    kf.init(128)
    println("aes.key=" + (kf.generateKey() != null))
    val c = javax.crypto.Cipher.getInstance("AES/CBC/PKCS5Padding")
    println("cipher=" + (c != null))

    // HttpURLConnection via URLConnection defaults
    val conn = url.openConnection()
    println("conn=" + (conn != null) + " type=" + (conn is java.net.HttpURLConnection))
    println("conn.connectTimeout=" + conn.connectTimeout + " readTimeout=" + conn.readTimeout)

    // OkHttp-less: org.json + android.util.Patterns
    println("patterns.phone=" + android.util.Patterns.PHONE.matcher("+1 (555) 123-4567").matches())
    println("patterns.ip=" + android.util.Patterns.IP_ADDRESS.matcher("192.168.1.1").matches() + " " + android.util.Patterns.IP_ADDRESS.matcher("999.1.1.1").matches())
    println("patterns.domain=" + android.util.Patterns.DOMAIN_NAME.matcher("example.com").matches())

    // Gson-like JSON via org.json
    val arr = org.json.JSONArray("[1,2,3]")
    var sum = 0
    for (i in 0 until arr.length()) sum += arr.getInt(i)
    println("jsonarray=" + sum + " str=" + arr.toString())
    val o = org.json.JSONObject("{\"a\":{\"b\":[10,20]},\"s\":\"hi\"}")
    println("json.nested=" + o.getJSONObject("a").getJSONArray("b").getInt(1) + " s=" + o.optString("s"))
    println("json.keys=" + o.keys().asSequence().toList().sorted())

    // Locale / Calendar / TimeZone
    val cal = java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"))
    cal.setTimeInMillis(0L)
    println("cal.year=" + cal.get(java.util.Calendar.YEAR) + " month=" + cal.get(java.util.Calendar.MONTH) + " day=" + cal.get(java.util.Calendar.DAY_OF_MONTH))
    val us = java.util.Locale.US
    println("locale=" + us.language + "_" + us.country + " " + us.toString())
    println("number.format=" + java.text.NumberFormat.getIntegerInstance(java.util.Locale.US).format(1234567))

    // UUID
    val uuid = java.util.UUID.fromString("123e4567-e89b-12d3-a456-426614174000")
    println("uuid=" + uuid.toString() + " msb=" + uuid.mostSignificantBits + " lsb=" + uuid.leastSignificantBits)

    // Optional / Stream
    val list = listOf(1, 2, 3, 4)
    println("stream=" + list.stream().filter { it % 2 == 0 }.map { it * 10 }.toList())
    println("stream.sum=" + list.stream().mapToInt { it }.sum())

    // Handler/Looper/Message
    val msg = android.os.Message.obtain()
    msg.what = 5; msg.arg1 = 7; msg.arg2 = 9
    val obj = Any()
    msg.obj = obj
    println("msg=" + msg.what + "," + msg.arg1 + "," + msg.arg2 + " obj=" + (msg.obj === obj))
    val m2 = android.os.Message.obtain(msg)
    println("msg.copy=" + m2.what + "," + m2.arg1)
    println("END")
}
