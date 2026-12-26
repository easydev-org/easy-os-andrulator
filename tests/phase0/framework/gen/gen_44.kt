package android.system

import andru.stub.Stub

open class Os {
    constructor()
    companion object {
        @JvmStatic fun readlink(ljavalangstring: String): String = ""
        @JvmStatic fun stat(path: String): android.system.StructStat = Stub.make("Landroid/system/StructStat;", 3) as android.system.StructStat
        @JvmStatic fun lstat(path: String): android.system.StructStat = Stub.make("Landroid/system/StructStat;", 3) as android.system.StructStat
    }
}

open class OsConstants {
    constructor()
    companion object {
        @JvmStatic fun S_ISREG(i: Int): Boolean = (i and 0xF000) == 0x8000
        @JvmStatic fun S_ISDIR(i: Int): Boolean = (i and 0xF000) == 0x4000
    }
}

open class StructTimespec {
    constructor()
    constructor(sec: Long, nsec: Long) { tv_sec = sec; tv_nsec = nsec }
    @JvmField var tv_sec: Long = 0L
    @JvmField var tv_nsec: Long = 0L
}

open class StructStat {
    constructor()
    @JvmField var st_mode: Int = 0
    @JvmField var st_size: Long = 0L
    @JvmField var st_dev: Long = 0L
    @JvmField var st_ino: Long = 0L
    @JvmField var st_nlink: Long = 1L
    @JvmField var st_uid: Int = 0
    @JvmField var st_gid: Int = 0
    @JvmField var st_rdev: Long = 0L
    @JvmField var st_atime: Long = 0L
    @JvmField var st_mtime: Long = 0L
    @JvmField var st_ctime: Long = 0L
    @JvmField var st_blksize: Long = 4096L
    @JvmField var st_blocks: Long = 0L
    @JvmField var st_atim: StructTimespec = StructTimespec()
    @JvmField var st_mtim: StructTimespec = StructTimespec()
    @JvmField var st_ctim: StructTimespec = StructTimespec()
}
