fun main() {
    // Context via Application-like: use ActivityThread.currentApplication() if present? No, use a ContextThemeWrapper/Activity? SDK android.jar has no impl.
    // SharedPreferences via Context.getSharedPreferences needs a Context impl. Use android.content.Context? abstract.
    // Use android.os.Build fields
    println("build.brand=" + android.os.Build.BRAND)
    println("build.manufacturer=" + android.os.Build.MANUFACTURER)
    println("build.model=" + android.os.Build.MODEL)
    println("build.device=" + android.os.Build.DEVICE)
    println("build.fingerprint=" + android.os.Build.FINGERPRINT)
    println("build.sdk=" + android.os.Build.VERSION.SDK_INT + " rel=" + android.os.Build.VERSION.RELEASE)
    println("build.codes=" + android.os.Build.VERSION_CODES.N + "," + android.os.Build.VERSION_CODES.O + "," + android.os.Build.VERSION_CODES.P + "," + android.os.Build.VERSION_CODES.Q + "," + android.os.Build.VERSION_CODES.R + "," + android.os.Build.VERSION_CODES.S + "," + android.os.Build.VERSION_CODES.TIRAMISU)

    // Byte streams
    val bos = java.io.ByteArrayOutputStream()
    val dos = java.io.DataOutputStream(bos)
    dos.writeInt(123); dos.writeUTF("abc"); dos.writeBoolean(true)
    dos.flush()
    val dis = java.io.DataInputStream(java.io.ByteArrayInputStream(bos.toByteArray()))
    println("data=" + dis.readInt() + "," + dis.readUTF() + "," + dis.readBoolean())

    // StringBuilder / String methods
    val sb = StringBuilder("abc")
    sb.append(123).insert(1, "X").reverse()
    println("sb=" + sb + " len=" + sb.length + " charAt=" + sb[0])
    println("str=" + "Hello World".substring(6) + " lower=" + "ABC".lowercase() + " contains=" + "abc".contains("b") + " eq=" + "a".equals("A", true))

    // Integer/Long/Boolean/Double parsing & formatting
    println("int.parse=" + Integer.parseInt("42") + " hex=" + Integer.parseInt("ff", 16) + " bin=" + Integer.toBinaryString(5) + " hex=" + Integer.toHexString(255))
    println("int.max=" + Integer.MAX_VALUE + " min=" + Integer.MIN_VALUE + " bytes=" + Integer.BYTES)
    println("long.parse=" + java.lang.Long.parseLong("-12345678901") + " max=" + java.lang.Long.MAX_VALUE)
    println("bool.parse=" + java.lang.Boolean.parseBoolean("true") + "," + java.lang.Boolean.parseBoolean("x"))
    println("dbl=" + java.lang.Double.parseDouble("1.5") + " nan=" + java.lang.Double.isNaN(java.lang.Double.NaN))
    println("math=" + Math.max(3, 5) + "," + Math.min(3L, 5L) + "," + Math.abs(-4) + "," + Math.round(2.6) + "," + Math.floor(2.7) + "," + Math.ceil(2.1))
    println("math.pow=" + Math.pow(2.0, 10.0) + " sqrt=" + Math.sqrt(16.0))

    // Collections framework extras
    val dq = java.util.ArrayDeque<String>()
    dq.addFirst("b"); dq.addFirst("a"); dq.addLast("c")
    println("deque=" + dq + " peek=" + dq.peekFirst() + " pop=" + dq.pollLast() + " size=" + dq.size)
    val dq2 = java.util.LinkedList<String>()
    dq2.add("x"); dq2.add("y")
    println("ll=" + dq2 + " first=" + dq2.getFirst() + " remove=" + dq2.removeLast() + " size=" + dq2.size)
    val ts = java.util.TreeSet(listOf(3, 1, 2))
    println("treeset=" + ts + " first=" + ts.first() + " last=" + ts.last())
    val tm = java.util.TreeMap<Int, String>()
    tm[3] = "c"; tm[1] = "a"; tm[2] = "b"
    println("treemap=" + tm + " first=" + tm.firstKey() + " last=" + tm.lastKey())
    println("optional=" + java.util.Optional.of("x").map { it + "!" }.orElse("none") + " empty=" + java.util.Optional.empty<Int>().isPresent)

    println("END")
}
