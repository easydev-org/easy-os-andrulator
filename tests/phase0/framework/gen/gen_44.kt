package android.system

import andru.stub.Stub

open class Os {
    constructor()
    companion object {
        @JvmStatic fun readlink(ljavalangstring: String): String = ""
        @JvmStatic fun stat(ljavalangstring: String): android.system.StructStat = Stub.make("Landroid/system/StructStat;", 3) as android.system.StructStat
    }
}

open class OsConstants {
    constructor()
    companion object {
        @JvmStatic fun S_ISREG(i: Int): Boolean = false
    }
}

open class StructStat {
    constructor()
    @JvmField var st_mode: Int = 0
}
