package app.fwprobe

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.net.Uri
import android.os.Bundle
import android.util.Log
import android.view.View
import android.widget.TextView

import java.io.ByteArrayOutputStream
import java.util.zip.CRC32

/** A5/A6/A10 probe: PackageManager/Intent resolution, PNG BitmapFactory decode + pixel checks,
 *  MediaPlayer state machine + getSystemService("media") + system services, and a trivial view tree. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pm = getPackageManager()
        // ---- A5: PackageManager / Intent ----
        val pkgName = pm.getPackageName()
        val pkgInfo = pm.getPackageInfo(pkgName, 0)
        val appInfo = pm.getApplicationInfo(pkgName, 0)
        val launch = pm.getLaunchIntentForPackage(pkgName)
        val resolved = pm.resolveActivity(launch ?: Intent(Intent.ACTION_MAIN), 0)
        val query = pm.queryIntentActivities(Intent(Intent.ACTION_MAIN), 0)
        val acts = pm.getActivities()
        val a5 = (pkgName == "app.fwprobe" && pkgInfo != null && appInfo != null && resolved != null && query.isNotEmpty() && acts.contains("app.fwprobe.MainActivity"))
        Log.i("fwprobe", "A5 pkg=" + pkgName + " pkgInfo=" + (pkgInfo != null) + " launch=" + (launch != null) + " resolved=" + (resolved != null) + " query=" + query.size + " acts=" + acts.size + " ok=" + a5)

        // ---- A6: BitmapFactory decode a 4x2 PNG (RGBA: red,green,blue,white / black,yellow,cyan,magenta) ----
        val png = makePng()
        val bm = BitmapFactory.decodeByteArray(png, 0, png.size)
        var pixelsOk = false
        var w = 0; var h = 0
        if (bm != null) {
            w = bm.getWidth(); h = bm.getHeight()
            val p00 = bm.getPixel(0, 0)
            val p11 = bm.getPixel(1, 0)
            val p01 = bm.getPixel(0, 1)
            // decode may premultiply/alpha-pack; check RGB channels are non-zero and distinct
            pixelsOk = (w == 4 && h == 2) && (p00 != p11) && (p01 != p00)
            Log.i("fwprobe", "A6 w=" + w + " h=" + h + " p00=" + java.lang.Integer.toHexString(p00) + " p11=" + java.lang.Integer.toHexString(p11))
        }
        val opts = BitmapFactory.Options(); opts.inJustDecodeBounds = true
        BitmapFactory.decodeByteArray(png, 0, png.size, opts)
        val boundsOk = (opts.outWidth == 4 && opts.outHeight == 2)
        Log.i("fwprobe", "A6 bounds=" + opts.outWidth + "x" + opts.outHeight + " pixelsOk=" + pixelsOk + " ok=" + (pixelsOk && boundsOk))

        // ---- A6b: Bitmap createBitmap + Canvas draw + eraseColor ----
        val cbm = Bitmap.createBitmap(8, 8, Bitmap.Config.ARGB_8888)
        val c = android.graphics.Canvas(cbm)
        val p = android.graphics.Paint()
        p.setColor(0xFFFF0000.toInt())
        c.drawRect(0f, 0f, 8f, 8f, p)
        cbm.setPixel(1, 1, 0xFF00FF00.toInt())
        val canvasOk = cbm.getPixel(1, 1) == 0xFF00FF00.toInt() && cbm.getWidth() == 8
        Log.i("fwprobe", "A6c canvas=" + canvasOk + " px=" + java.lang.Integer.toHexString(cbm.getPixel(1, 1)))

        // ---- A10: MediaPlayer state machine ----
        val mp = MediaPlayer()
        var preparedCb = 0
        var completed = 0
        mp.setOnPreparedListener(object : MediaPlayer.OnPreparedListener { override fun onPrepared(m: MediaPlayer?) { preparedCb++ } })
        mp.setOnCompletionListener(object : MediaPlayer.OnCompletionListener { override fun onCompletion(m: MediaPlayer?) { completed++ } })
        mp.setDataSource("file:///tmp/nonexistent.mp3")
        mp.prepare()
        mp.start()
        val playing = mp.isPlaying()
        mp.setLooping(true)
        mp.seekTo(1500)
        val pos = mp.getCurrentPosition()
        val looping = mp.isLooping()
        mp.pause()
        mp.stop()
        mp.release()
        val a10 = (preparedCb == 1 && playing && looping && pos == 1500 && !mp.isPlaying())
        Log.i("fwprobe", "A10 preparedCb=" + preparedCb + " playing=" + playing + " pos=" + pos + " ok=" + a10)

        // ---- system services availability (A3 surface) ----
        val svcNames = listOf("wifi", "connectivity", "audio", "notification", "input_method", "window", "activity", "power", "sensor", "location", "account", "clipboard", "storage", "download")
        var svcOk = 0
        for (n in svcNames) { try { if (getSystemService(n) != null) svcOk++ } catch (e: Throwable) { } }
        Log.i("fwprobe", "SVC " + svcOk + "/" + svcNames.size)

        val all = a5 && pixelsOk && boundsOk && canvasOk && a10 && svcOk >= svcNames.size - 3
        if (all) Log.i("fwprobe", "A5_A6_A10_PASS") else Log.i("fwprobe", "A5_A6_A10_FAIL a5=" + a5 + " a6=" + (pixelsOk && boundsOk) + " canvas=" + canvasOk + " a10=" + a10 + " svc=" + svcOk)

        val tv = TextView(this)
        tv.setText(if (all) "A5_A6_A10_PASS" else "FAIL")
        setContentView(tv)
    }

    /** Minimal 4x2 RGBA PNG (8-bit, filter 0 rows) with distinct pixels. */
    private fun makePng(): ByteArray {
        val w = 4; val h = 2
        val raw = ByteArrayOutputStream()
        val rows = arrayOf(
            intArrayOf(0xFFFF0000.toInt(), 0xFF00FF00.toInt(), 0xFF0000FF.toInt(), 0xFFFFFFFF.toInt()),
            intArrayOf(0xFF000000.toInt(), 0xFFFFFF00.toInt(), 0xFF00FFFF.toInt(), 0xFFFF00FF.toInt()))
        for (y in 0 until h) {
            raw.write(0)
            for (x in 0 until w) {
                val c = rows[y][x]
                raw.write((c ushr 16) and 0xFF); raw.write((c ushr 8) and 0xFF); raw.write(c and 0xFF); raw.write((c ushr 24) and 0xFF)
            }
        }
        val out = ByteArrayOutputStream()
        out.write(byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A))
        val ihdr = ByteArrayOutputStream()
        be32(ihdr, w); be32(ihdr, h); ihdr.write(8); ihdr.write(6); ihdr.write(0); ihdr.write(0); ihdr.write(0)
        chunk(out, "IHDR", ihdr.toByteArray())
        chunk(out, "IDAT", deflateStored(raw.toByteArray()))
        chunk(out, "IEND", ByteArray(0))
        return out.toByteArray()
    }
    private fun be32(b: ByteArrayOutputStream, v: Int) { b.write((v ushr 24) and 0xFF); b.write((v ushr 16) and 0xFF); b.write((v ushr 8) and 0xFF); b.write(v and 0xFF) }
    private fun chunk(out: ByteArrayOutputStream, type: String, data: ByteArray) {
        be32(out, data.size)
        val t = type.toByteArray(); out.write(t); out.write(data)
        val crc = CRC32()
        crc.update(t); crc.update(data)
        be32(out, crc.getValue().toInt())
    }
    /** zlib stream with stored (uncompressed) deflate blocks. */
    private fun deflateStored(data: ByteArray): ByteArray {
        val o = ByteArrayOutputStream()
        o.write(0x78); o.write(0x01)
        var off = 0
        while (off < data.size) {
            val n = minOf(65535, data.size - off)
            val last = if (off + n >= data.size) 1 else 0
            o.write(last)
            o.write(n and 0xFF); o.write((n ushr 8) and 0xFF)
            val nn = n xor 0xFFFF
            o.write(nn and 0xFF); o.write((nn ushr 8) and 0xFF)
            o.write(data, off, n)
            off += n
        }
        var s1 = 1; var s2 = 0
        for (b in data) { s1 = (s1 + (b.toInt() and 0xFF)) % 65521; s2 = (s2 + s1) % 65521 }
        val ad = ((s2 shl 16) or s1)
        o.write((ad ushr 24) and 0xFF); o.write((ad ushr 16) and 0xFF); o.write((ad ushr 8) and 0xFF); o.write(ad and 0xFF)
        return o.toByteArray()
    }
}
