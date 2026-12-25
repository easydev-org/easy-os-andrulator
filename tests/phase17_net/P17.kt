package app.hello

import android.app.Activity
import android.os.Bundle
import android.util.Log

/**
 * Phase 17: java.net.Socket host-backed TCP transport.
 * Connects to the local HTTP server at ANDR_NET_HOST:ANDR_NET_PORT (passed via
 * the intent-less env), sends a GET /, reads the response and checks for the
 * expected body marker.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val host = "127.0.0.1"
        val port = 18017
        var ok = false
        var detail = ""
        try {
            val s = java.net.Socket()
            s.soTimeout = 5000
            s.connect(java.net.InetSocketAddress(host, port), 5000)
            val out = s.getOutputStream()
            val req = "GET / HTTP/1.0\r\nHost: " + host + "\r\n\r\n"
            out.write(req.toByteArray())
            out.flush()
            val inp = s.getInputStream()
            val buf = ByteArray(4096)
            val sb = StringBuilder()
            var n = inp.read(buf)
            while (n > 0) {
                sb.append(String(buf, 0, n))
                if (sb.contains("PHASE17_SERVER_OK")) break
                n = inp.read(buf)
            }
            detail = sb.toString()
            ok = detail.contains("PHASE17_SERVER_OK")
            s.close()
        } catch (e: Throwable) {
            detail = "EXC " + e.javaClass.name + ": " + e.message
        }
        Log.i("p17", "detail=" + detail)
        if (ok) Log.i("p17", "PHASE17_NET_PASS") else Log.i("p17", "PHASE17_NET_FAIL " + detail)
    }
}
