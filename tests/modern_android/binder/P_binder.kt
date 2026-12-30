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
        val ok = localOk && mid == 42 && lm == "calc:local:42" && remoteOk && rid == 579 && rm == "calc:remote:579" && recOk
        if (ok) Log.i("binder", "A3_BINDER_PASS") else Log.i("binder", "A3_BINDER_FAIL")
    }
}
