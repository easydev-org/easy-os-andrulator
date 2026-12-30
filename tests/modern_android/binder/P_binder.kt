package app.binderprobe

import android.app.Activity
import android.os.Binder
import android.os.Bundle
import android.os.Parcel
import android.util.Log

/** Remote service: computes a sum on the values received through a marshalled Parcel. */
class RemoteCalc : Binder() {
    override fun onTransact(code: Int, data: Parcel?, reply: Parcel?, flags: Int): Boolean {
        if (code == 7) {
            val a = data?.readInt() ?: 0
            val b = data?.readInt() ?: 0
            val msg = data?.readString() ?: ""
            reply?.writeInt(a + b)
            reply?.writeString("calc:" + msg + ":" + (a + b))
            return true
        }
        return false
    }
}

private fun parcel(a: Int, b: Int, msg: String): ByteArray {
    val p = Parcel(); p.writeInt(a); p.writeInt(b); p.writeString(msg); return p.marshall()
}

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val svc = "app.binderprobe/.RemoteCalc"
        // 1) local transaction: same-process Binder.onTransact (Parcel marshalling round-trip)
        val local = RemoteCalc()
        val req = Parcel()
        req.writeInt(40); req.writeInt(2); req.writeString("local")
        val rep = Parcel()
        var mid = 0
        val localOk = local.transact(7, req, rep, 0)
        rep.setDataPosition(0)
        mid = rep.readInt()
        val lm = rep.readString() ?: ""
        // 2) remote transaction: BinderProxy -> host binder bridge -> separate OS process
        val proxy = android.os.BinderProxy(svc)
        val rreq = Parcel()
        rreq.writeInt(123); rreq.writeInt(456); rreq.writeString("remote")
        val rrep = Parcel()
        val remoteOk = proxy.transact(7, rreq, rrep, 0)
        rrep.setDataPosition(0)
        val rid = rrep.readInt()
        val rm = rrep.readString() ?: ""
        Log.i("binder", "local ok=" + localOk + " id=" + mid + " msg=" + lm)
        Log.i("binder", "remote ok=" + remoteOk + " id=" + rid + " msg=" + rm)
        // 3) refcount + death notification semantics
        val localSvc = RemoteCalc()
        localSvc.addLocalRef(); localSvc.addLocalRef()
        val rcAfterAcquire = localSvc.getLocalRefCount()
        val zero1 = localSvc.releaseLocalRef()
        val zero2 = localSvc.releaseLocalRef()
        val rcAfterRelease = localSvc.getLocalRefCount()
        var died = 0
        val rec = object : android.os.IBinder.DeathRecipient { override fun binderDied() { died++ } }
        localSvc.linkToDeath(rec, 0)
        val linkedCount = localSvc.getDeathRecipientCount()
        val aliveBefore = localSvc.isBinderAlive()
        localSvc.notifyDeath()
        localSvc.notifyDeath()
        val aliveAfter = localSvc.isBinderAlive()
        val unlinked = localSvc.unlinkToDeath(rec, 0)
        // a dead proxy notifies death recipients when its remote process is gone
        var proxyDied = 0
        val badProxy = android.os.BinderProxy("app.binderprobe/.NoSuchService")
        badProxy.linkToDeath(object : android.os.IBinder.DeathRecipient { override fun binderDied() { proxyDied++ } }, 0)
        val badOk = badProxy.transact(1, Parcel(), Parcel(), 0)
        val recOk = rcAfterAcquire == 2 && zero1 == false && zero2 == true && rcAfterRelease == 0 &&
                    linkedCount == 1 && aliveBefore && died == 1 && !aliveAfter && unlinked && proxyDied == 1
        Log.i("binder", "refcount acq=" + rcAfterAcquire + " zero1=" + zero1 + " zero2=" + zero2 + " left=" + rcAfterRelease + " linked=" + linkedCount + " died=" + died + " aliveBefore=" + aliveBefore + " aliveAfter=" + aliveAfter + " unlinked=" + unlinked + " badProxyDead=" + proxyDied + " badOk=" + badOk + " ok=" + recOk)
        // 4) weak references: weak ref keeps the node schedule alive; when the last weak ref is
        //    dropped with no strong ref the node dies (death recipients fire).
        val weakSvc = RemoteCalc()
        weakSvc.addWeakRef(); weakSvc.addWeakRef()
        val weak2 = weakSvc.getWeakRefCount()
        var weakDied = 0
        weakSvc.linkToDeath(object : android.os.IBinder.DeathRecipient { override fun binderDied() { weakDied++ } }, 0)
        val w1 = weakSvc.releaseWeakRef()   // 2 -> 1, still alive
        val w2 = weakSvc.releaseWeakRef()   // 1 -> 0, no strong refs -> dies
        val weakOk = weak2 == 2 && !w1 && w2 && weakDied == 1 && !weakSvc.isBinderAlive() && weakSvc.getWeakRefCount() == 0
        // 5) concurrent transactions: 4 transactions to the same remote service in parallel child
        //    processes, each computing a+b; verify every reply and distinct child PIDs.
        val batch = proxy.transactBatch(intArrayOf(7, 7, 7, 7), arrayOf(
            parcel(1, 2, "a"), parcel(10, 20, "b"), parcel(100, 200, "c"), parcel(1000, 2000, "d")))
        var batchOk = batch != null && batch.size == 4
        val ids = ArrayList<Int>()
        val msgs = ArrayList<String>()
        if (batch != null) for (i in 0 until batch.size) {
            val r = batch[i]
            if (r == null) { batchOk = false; continue }
            val pr = Parcel(); pr.unmarshall(r); pr.setDataPosition(0)
            ids.add(pr.readInt()); msgs.add(pr.readString() ?: "")
        }
        val expIds = listOf(3, 30, 300, 3000)
        val expMsgs = listOf("calc:a:3", "calc:b:30", "calc:c:300", "calc:d:3000")
        batchOk = batchOk && ids == expIds && msgs == expMsgs
        Log.i("binder", "weak w2=" + weak2 + " w1=" + w1 + " w2zero=" + w2 + " weakDied=" + weakDied + " alive=" + weakSvc.isBinderAlive() + " ok=" + weakOk)
        Log.i("binder", "batch ids=" + ids + " msgs=" + msgs + " ok=" + batchOk)
        val ok = localOk && mid == 42 && lm == "calc:local:42" && remoteOk && rid == 579 && rm == "calc:remote:579" && recOk && weakOk && batchOk
        if (ok) Log.i("binder", "A3_BINDER_PASS") else Log.i("binder", "A3_BINDER_FAIL")
    }
}
