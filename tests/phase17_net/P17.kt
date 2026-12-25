package app.hello

import android.app.Activity
import android.os.Bundle
import android.util.Log

/**
 * Phase 17: host-backed java.net.Socket TCP + javax.net.ssl.SSLSocket TLS.
 * Talks to local HTTP (127.0.0.1:18017) and HTTPS (127.0.0.1:18018) servers.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val plain = tryPlain()
        val tls = tryTls()
        Log.i("p17", "plain=" + plain)
        Log.i("p17", "tls=" + tls)
        if (plain && tls) Log.i("p17", "PHASE17_NET_PASS") else Log.i("p17", "PHASE17_NET_FAIL plain=" + plain + " tls=" + tls)
    }

    private fun readAll(inp: java.io.InputStream): String {
        val buf = ByteArray(4096)
        val sb = StringBuilder()
        var n = inp.read(buf)
        while (n > 0) {
            sb.append(String(buf, 0, n))
            if (sb.contains("PHASE17_SERVER_OK")) break
            n = inp.read(buf)
        }
        return sb.toString()
    }

    private fun tryPlain(): Boolean {
        return try {
            val s = java.net.Socket()
            s.soTimeout = 5000
            s.connect(java.net.InetSocketAddress("127.0.0.1", 18017), 5000)
            val out = s.getOutputStream()
            out.write("GET / HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n".toByteArray())
            out.flush()
            val resp = readAll(s.getInputStream())
            s.close()
            Log.i("p17", "plainResp=" + resp.replace("\r\n", "|"))
            resp.contains("PHASE17_SERVER_OK")
        } catch (e: Throwable) {
            Log.i("p17", "plainEXC=" + e.javaClass.name + ": " + e.message)
            false
        }
    }

    private fun tryTls(): Boolean {
        return try {
            val raw = java.net.Socket()
            raw.soTimeout = 5000
            raw.connect(java.net.InetSocketAddress("127.0.0.1", 18018), 5000)
            val ctx = javax.net.ssl.SSLContext.getInstance("TLS")
            ctx.init(null, null, null)
            val factory = ctx.getSocketFactory()
            val s = factory.createSocket(raw, "127.0.0.1", 18018, true) as javax.net.ssl.SSLSocket
            s.soTimeout = 5000
            s.startHandshake()
            val out = s.getOutputStream()
            out.write("GET / HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n".toByteArray())
            out.flush()
            val resp = readAll(s.getInputStream())
            val sess = s.getSession()
            Log.i("p17", "tlsSession=" + sess.getProtocol() + " " + sess.getCipherSuite() + " peers=" + sess.getPeerCertificates().size)
            s.close()
            Log.i("p17", "tlsResp=" + resp.replace("\r\n", "|"))
            resp.contains("PHASE17_SERVER_OK")
        } catch (e: Throwable) {
            Log.i("p17", "tlsEXC=" + e.javaClass.name + ": " + e.message)
            false
        }
    }
}
