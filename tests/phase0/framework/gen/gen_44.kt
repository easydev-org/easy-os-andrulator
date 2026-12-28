package android.system

open class Os {
    constructor()
    companion object {
        @JvmStatic external fun readlink(path: String): String?
        @JvmStatic external fun stat(path: String): android.system.StructStat
        @JvmStatic external fun lstat(path: String): android.system.StructStat
        @JvmStatic external fun lseek(fd: java.io.FileDescriptor, offset: Long, whence: Int): Long
        @JvmStatic external fun gettid(): Int
        @JvmStatic external fun getpid(): Int
        @JvmStatic external fun write(fd: java.io.FileDescriptor, buffer: ByteArray, byteOffset: Int, byteCount: Int): Int
        @JvmStatic external fun read(fd: java.io.FileDescriptor, buffer: ByteArray, byteOffset: Int, byteCount: Int): Int
        @JvmStatic external fun close(fd: java.io.FileDescriptor)
        @JvmStatic external fun strerror(errno: Int): String
        @JvmStatic external fun socketpair(domain: Int, type: Int, protocol: Int, fd1: java.io.FileDescriptor, fd2: java.io.FileDescriptor)
        @JvmStatic external fun setenv(name: String, value: String, overwrite: Boolean)
        @JvmStatic external fun getenv(name: String): String?
        @JvmStatic external fun poll(fds: Array<android.system.StructPollfd>, timeoutMs: Int): Int
    }
}

open class OsConstants {
    constructor()
    companion object {
        @JvmField val O_RDONLY: Int = 0
        @JvmField val O_WRONLY: Int = 1
        @JvmField val O_RDWR: Int = 2
        @JvmField val O_ACCMODE: Int = 3
        @JvmField val O_CREAT: Int = 0x40
        @JvmField val O_EXCL: Int = 0x80
        @JvmField val O_TRUNC: Int = 0x200
        @JvmField val O_APPEND: Int = 0x400
        @JvmField val O_NONBLOCK: Int = 0x800
        @JvmField val O_DSYNC: Int = 0x1000
        @JvmField val O_SYNC: Int = 0x101000
        @JvmField val O_NOFOLLOW: Int = 0x20000
        @JvmField val F_OK: Int = 0
        @JvmField val X_OK: Int = 1
        @JvmField val W_OK: Int = 2
        @JvmField val R_OK: Int = 4
        @JvmField val SEEK_SET: Int = 0
        @JvmField val SEEK_CUR: Int = 1
        @JvmField val SEEK_END: Int = 2
        @JvmField val F_GETFL: Int = 3
        @JvmField val F_SETFL: Int = 4
        @JvmField val S_IFMT: Int = 0xF000
        @JvmField val S_IFSOCK: Int = 0xC000
        @JvmField val S_IFLNK: Int = 0xA000
        @JvmField val S_IFREG: Int = 0x8000
        @JvmField val S_IFBLK: Int = 0x6000
        @JvmField val S_IFDIR: Int = 0x4000
        @JvmField val S_IFCHR: Int = 0x2000
        @JvmField val S_IFIFO: Int = 0x1000
        @JvmField val S_ISUID: Int = 0x800
        @JvmField val S_ISGID: Int = 0x400
        @JvmField val S_ISVTX: Int = 0x200
        @JvmField val S_IRWXU: Int = 0x1C0
        @JvmField val S_IRUSR: Int = 0x100
        @JvmField val S_IWUSR: Int = 0x80
        @JvmField val S_IXUSR: Int = 0x40
        @JvmField val S_IRWXG: Int = 0x38
        @JvmField val S_IRGRP: Int = 0x20
        @JvmField val S_IWGRP: Int = 0x10
        @JvmField val S_IXGRP: Int = 0x8
        @JvmField val S_IRWXO: Int = 0x7
        @JvmField val S_IROTH: Int = 4
        @JvmField val S_IWOTH: Int = 2
        @JvmField val S_IXOTH: Int = 1
        @JvmField val POLLIN: Int = 1
        @JvmField val POLLPRI: Int = 2
        @JvmField val POLLOUT: Int = 4
        @JvmField val AF_UNIX: Int = 1
        @JvmField val SOCK_STREAM: Int = 1
        @JvmField val EPERM: Int = 1
        @JvmField val ENOENT: Int = 2
        @JvmField val EINTR: Int = 4
        @JvmField val EIO: Int = 5
        @JvmField val EBADF: Int = 9
        @JvmField val EAGAIN: Int = 11
        @JvmField val EACCES: Int = 13
        @JvmField val EBUSY: Int = 16
        @JvmField val EEXIST: Int = 17
        @JvmField val EXDEV: Int = 18
        @JvmField val ENOTDIR: Int = 20
        @JvmField val EISDIR: Int = 21
        @JvmField val EINVAL: Int = 22
        @JvmField val EROFS: Int = 30
        @JvmField val ENOTEMPTY: Int = 39
        @JvmField val ELOOP: Int = 40
        @JvmField val ENODATA: Int = 61
        @JvmStatic fun S_ISREG(i: Int): Boolean = (i and 0xF000) == 0x8000
        @JvmStatic fun S_ISDIR(i: Int): Boolean = (i and 0xF000) == 0x4000
        @JvmStatic fun S_ISLNK(i: Int): Boolean = (i and 0xF000) == 0xA000
        @JvmStatic fun S_ISBLK(i: Int): Boolean = (i and 0xF000) == 0x6000
        @JvmStatic fun S_ISCHR(i: Int): Boolean = (i and 0xF000) == 0x2000
        @JvmStatic fun S_ISFIFO(i: Int): Boolean = (i and 0xF000) == 0x1000
        @JvmStatic fun S_ISSOCK(i: Int): Boolean = (i and 0xF000) == 0xC000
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

open class StructStatVfs {
    constructor()
    @JvmField var f_bsize: Long = 4096L
    @JvmField var f_frsize: Long = 4096L
    @JvmField var f_blocks: Long = 0L
    @JvmField var f_bfree: Long = 0L
    @JvmField var f_bavail: Long = 0L
    @JvmField var f_files: Long = 0L
    @JvmField var f_ffree: Long = 0L
    @JvmField var f_favail: Long = 0L
    @JvmField var f_fsid: Long = 0L
    @JvmField var f_flag: Long = 0L
    @JvmField var f_namemax: Long = 255L
}

open class StructPollfd {
    constructor()
    @JvmField var fd: java.io.FileDescriptor? = null
    @JvmField var events: Short = 0
    @JvmField var revents: Short = 0
}

open class Int64Ref {
    constructor()
    constructor(value: Long) { this.value = value }
    @JvmField var value: Long = 0L
}

open class ErrnoException : Exception {
    @JvmField var errno: Int = 0
    @JvmField var functionName: String? = null
    constructor(message: String?, errno: Int) : super(message) { this.errno = errno; this.functionName = message }
    constructor(message: String?, errno: Int, cause: Throwable?) : super(message, cause) { this.errno = errno; this.functionName = message }
}
