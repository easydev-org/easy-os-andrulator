//! Linux/POSIX syscall emulation for `android.system.Os` and app-bundled
//! syscall wrappers (e.g. me.zhanghai.android.files' `Syscall`/`SeLinux`).
//!
//! Everything is backed by the `Host` filesystem hooks (the VM has no OS
//! syscalls). File descriptors and directory handles are emulated in tables
//! on the `Vm`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::java::{ACC_PUBLIC, ACC_STATIC};
use crate::vm::{ObjData, Val, Vm, VmError};

const BS: &str = "Lme/zhanghai/android/files/provider/common/ByteString;";
const SYSCALL: &str = "Lme/zhanghai/android/files/provider/linux/syscall/Syscall;";
const STRUCT_STAT: &str = "Lme/zhanghai/android/files/provider/linux/syscall/StructStat;";
const STRUCT_TIMESPEC: &str = "Lme/zhanghai/android/files/provider/linux/syscall/StructTimespec;";
const STRUCT_PASSWD: &str = "Lme/zhanghai/android/files/provider/linux/syscall/StructPasswd;";
const STRUCT_GROUP: &str = "Lme/zhanghai/android/files/provider/linux/syscall/StructGroup;";
const STRUCT_DIRENT: &str = "Lme/zhanghai/android/files/provider/linux/syscall/StructDirent;";
const SELINUX: &str = "Lme/zhanghai/android/libselinux/SeLinux;";

fn byte_array(vm: &mut Vm, bytes: &[u8]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i32); }
    }
    Ok(arr)
}

fn array_bytes(vm: &Vm, r: u32) -> Vec<u8> {
    match vm.obj(r) {
        Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() },
        Err(_) => Vec::new(),
    }
}

/// Guest ByteString -> Rust string (reads its `bytes` field).
fn bs_str(vm: &Vm, r: u32) -> String {
    if r == 0 { return String::new(); }
    match vm.get_instance_field(r, "bytes") {
        Ok(Val::Ref(b)) if b != 0 => String::from_utf8_lossy(&array_bytes(vm, b)).into_owned(),
        _ => String::new(),
    }
}

/// Guest String -> Rust string (receiver or ref).
fn str_arg(vm: &Vm, v: Val) -> String {
    vm.str_of(v.as_ref()).map(String::from).unwrap_or_default()
}

fn make_byte_string(vm: &mut Vm, s: &str) -> Result<u32, VmError> {
    let arr = byte_array(vm, s.as_bytes())?;
    let obj = vm.alloc_obj(BS)?;
    let _ = vm.invoke_virtual(obj, "<init>([B)V", &[Val::Ref(arr)]);
    Ok(obj)
}

fn make_timespec(vm: &mut Vm, sec: i64, nsec: i64) -> Result<u32, VmError> {
    let obj = vm.alloc_obj(STRUCT_TIMESPEC)?;
    let _ = vm.invoke_virtual(obj, "<init>(JJ)V", &[Val::Long(sec), Val::Long(nsec)]);
    Ok(obj)
}

fn now_secs(vm: &mut Vm) -> (i64, i64) {
    let ms = vm.host.wall_ms();
    (ms.div_euclid(1000), (ms.rem_euclid(1000)) * 1_000_000)
}

fn guest_path(p: &str) -> String {
    // Strip trailing slash (except root) just like path normalisation does.
    let mut s = String::from(p);
    while s.len() > 1 && s.ends_with('/') { s.pop(); }
    s
}

fn path_mode(vm: &mut Vm, path: &str) -> (u32, i64, i64, i64) {
    let p = guest_path(path);
    let is_dir = vm.host.fs_is_dir(&p);
    let is_file = vm.host.fs_is_file(&p);
    let exists = vm.host.fs_exists(&p);
    let mode = if is_dir { 0x4000 | 0o755 } else if is_file || exists { 0x8000 | 0o644 } else { 0 };
    let size = if is_dir { 4096 } else { vm.host.fs_len(&p) };
    let mtime_ms = vm.host.fs_mtime(&p);
    (mode, size, mtime_ms, if is_dir { 2 } else { 1 })
}

fn make_os_timespec(vm: &mut Vm, sec: i64, nsec: i64) -> Result<u32, VmError> {
    let obj = vm.alloc_obj("Landroid/system/StructTimespec;")?;
    let _ = vm.invoke_virtual(obj, "<init>(JJ)V", &[Val::Long(sec), Val::Long(nsec)]);
    Ok(obj)
}

/// Build an `android.system.StructStat` (Os.stat/lstat) from host metadata.
fn make_os_struct_stat(vm: &mut Vm, path: &str) -> Result<u32, VmError> {
    let p = guest_path(path);
    let (mode, size, mtime_ms, nlink) = path_mode(vm, &p);
    let (sec, nsec) = if mtime_ms > 0 { (mtime_ms.div_euclid(1000), (mtime_ms.rem_euclid(1000)) * 1_000_000) } else { now_secs(vm) };
    let at = make_os_timespec(vm, sec, nsec)?;
    let mt = make_os_timespec(vm, sec, nsec)?;
    let ct = make_os_timespec(vm, sec, nsec)?;
    let obj = vm.alloc_obj("Landroid/system/StructStat;")?;
    let _ = vm.set_instance_field(obj, "st_dev", Val::Long(1));
    let _ = vm.set_instance_field(obj, "st_ino", Val::Long(1));
    let _ = vm.set_instance_field(obj, "st_mode", Val::Int(mode as i32));
    let _ = vm.set_instance_field(obj, "st_nlink", Val::Long(nlink));
    let _ = vm.set_instance_field(obj, "st_uid", Val::Int(0));
    let _ = vm.set_instance_field(obj, "st_gid", Val::Int(0));
    let _ = vm.set_instance_field(obj, "st_rdev", Val::Long(0));
    let _ = vm.set_instance_field(obj, "st_size", Val::Long(size));
    let _ = vm.set_instance_field(obj, "st_blksize", Val::Long(4096));
    let _ = vm.set_instance_field(obj, "st_blocks", Val::Long((size + 511) / 512));
    let _ = vm.set_instance_field(obj, "st_atime", Val::Long(sec));
    let _ = vm.set_instance_field(obj, "st_mtime", Val::Long(sec));
    let _ = vm.set_instance_field(obj, "st_ctime", Val::Long(sec));
    let _ = vm.set_instance_field(obj, "st_atim", Val::Ref(at));
    let _ = vm.set_instance_field(obj, "st_mtim", Val::Ref(mt));
    let _ = vm.set_instance_field(obj, "st_ctim", Val::Ref(ct));
    Ok(obj)
}

/// Build a Files-app `me.zhanghai...syscall.StructStat` via its 13-arg ctor.
fn make_struct_stat(vm: &mut Vm, path: &str) -> Result<u32, VmError> {
    let p = guest_path(path);
    let (mode, size, mtime_ms, nlink) = path_mode(vm, &p);
    let (sec, nsec) = if mtime_ms > 0 { (mtime_ms.div_euclid(1000), (mtime_ms.rem_euclid(1000)) * 1_000_000) } else { now_secs(vm) };
    let at = make_timespec(vm, sec, nsec)?;
    let mt = make_timespec(vm, sec, nsec)?;
    let ct = make_timespec(vm, sec, nsec)?;
    let obj = vm.alloc_obj(STRUCT_STAT)?;
    let _ = vm.invoke_virtual(obj, "<init>(JJIJIIJJJJLme/zhanghai/android/files/provider/linux/syscall/StructTimespec;Lme/zhanghai/android/files/provider/linux/syscall/StructTimespec;Lme/zhanghai/android/files/provider/linux/syscall/StructTimespec;)V",
        &[Val::Long(1), Val::Long(1), Val::Int(mode as i32), Val::Long(nlink), Val::Int(0), Val::Int(0),
          Val::Long(0), Val::Long(size), Val::Long(4096), Val::Long((size + 511) / 512),
          Val::Ref(at), Val::Ref(mt), Val::Ref(ct)]);
    Ok(obj)
}

fn make_passwd(vm: &mut Vm, name: &str, uid: i32, gid: i32) -> Result<u32, VmError> {
    let n = make_byte_string(vm, name)?;
    let g = make_byte_string(vm, name)?;
    let d = make_byte_string(vm, "/")?;
    let s = make_byte_string(vm, "/system/bin/sh")?;
    let obj = vm.alloc_obj(STRUCT_PASSWD)?;
    let _ = vm.invoke_virtual(obj, "<init>(Lme/zhanghai/android/files/provider/common/ByteString;IILme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V",
        &[Val::Ref(n), Val::Int(uid), Val::Int(gid), Val::Ref(g), Val::Ref(d), Val::Ref(s)]);
    Ok(obj)
}

fn make_group(vm: &mut Vm, name: &str, gid: i32) -> Result<u32, VmError> {
    let n = make_byte_string(vm, name)?;
    let p = make_byte_string(vm, "x")?;
    let mem = vm.alloc_array("[Lme/zhanghai/android/files/provider/common/ByteString;", 0, Val::Ref(0))?;
    let obj = vm.alloc_obj(STRUCT_GROUP)?;
    let _ = vm.invoke_virtual(obj, "<init>(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;I[Lme/zhanghai/android/files/provider/common/ByteString;)V",
        &[Val::Ref(n), Val::Ref(p), Val::Int(gid), Val::Ref(mem)]);
    Ok(obj)
}

fn make_dirent(vm: &mut Vm, name: &str, ino: i64, dtype: i32) -> Result<u32, VmError> {
    let bn = make_byte_string(vm, name)?;
    let obj = vm.alloc_obj(STRUCT_DIRENT)?;
    let _ = vm.invoke_virtual(obj, "<init>(JJIILme/zhanghai/android/files/provider/common/ByteString;)V",
        &[Val::Long(ino), Val::Long(0), Val::Int((19 + name.len() + 1) as i32), Val::Int(dtype), Val::Ref(bn)]);
    Ok(obj)
}

fn strerror_message(e: i32) -> &'static str {
    match e {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        4 => "Interrupted system call",
        5 => "I/O error",
        9 => "Bad file descriptor",
        11 => "Try again",
        13 => "Permission denied",
        16 => "Device or resource busy",
        17 => "File exists",
        18 => "Invalid cross-device link",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        28 => "No space left on device",
        30 => "Read-only file system",
        39 => "Directory not empty",
        40 => "Too many symbolic links encountered",
        _ => "Unknown error",
    }
}

// ---- fd helpers -----------------------------------------------------------

fn fd_handle(vm: &Vm, fd_obj: u32) -> Option<i32> {
    for (fd, (_, _, _, obj)) in vm.os_fds.iter() {
        if *obj == fd_obj { return Some(*fd); }
    }
    for (fd, (_, _, obj)) in vm.os_pipes.iter() {
        if *obj == fd_obj { return Some(*fd); }
    }
    None
}
fn fd_of_arg(vm: &Vm, args: &[Val], idx: usize) -> Option<i32> {
    let o = args.get(idx).map(|v| v.as_ref()).unwrap_or(0);
    fd_handle(vm, o)
}

fn read_fd(vm: &mut Vm, fd: i32, buf: u32, off: usize, count: usize) -> i32 {
    if let Some((kind, _, _)) = vm.os_pipes.get(&fd).copied() {
        if kind != 0 { return -1; }
        let data = vm.os_pipe_data.get(&fd).cloned().unwrap_or_default();
        if data.is_empty() {
            let nonblock = vm.os_fd_flags.get(&fd).copied().unwrap_or(0) & 0x800 != 0;
            if nonblock { return -2; }
            return 0;
        }
        let n = data.len().min(count).min(buf_len(vm, buf).saturating_sub(off));
        if n == 0 { return 0; }
        if let ObjData::Array(ref mut a) = vm.obj_mut(buf).map(|o| &mut o.data).unwrap_or(&mut ObjData::None) {
            for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[i] as i32); } }
        }
        if let Some(e) = vm.os_pipe_data.get_mut(&fd) { e.drain(0..n); }
        return n as i32;
    }
    let (path, pos) = match vm.os_fds.get(&fd) { Some((p, pos, _, _)) => (p.clone(), *pos), None => return -1 };
    let data = vm.host.fs_read(&path).unwrap_or_default();
    if pos as usize >= data.len() { return 0; }
    let n = ((data.len() - pos as usize).min(count)).min(buf_len(vm, buf).saturating_sub(off));
    if n == 0 { return 0; }
    if let ObjData::Array(ref mut a) = vm.obj_mut(buf).map(|o| &mut o.data).unwrap_or(&mut ObjData::None) {
        for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[pos as usize + i] as i32); } }
    }
    if let Some(e) = vm.os_fds.get_mut(&fd) { e.1 = pos + n as i64; }
    n as i32
}
fn buf_len(vm: &Vm, buf: u32) -> usize {
    match vm.obj(buf) { Ok(o) => match &o.data { ObjData::Array(a) => a.len(), _ => 0 }, Err(_) => 0 }
}
fn write_fd(vm: &mut Vm, fd: i32, buf: u32, off: usize, count: usize) -> i32 {
    let mut data = Vec::new();
    if let Ok(o) = vm.obj(buf) {
        if let ObjData::Array(ref a) = o.data {
            for i in 0..count { if off + i < a.len() { data.push(a[off + i].as_int() as u8); } }
        }
    }
    if let Some((kind, peer, _)) = vm.os_pipes.get(&fd).copied() {
        let n = data.len() as i32;
        if kind == 1 {
            vm.os_pipe_data.entry(peer).or_insert_with(Vec::new).extend_from_slice(&data);
            // Wake any poller blocked waiting on this pipe.
            vm.os_abandoned_threads.clear();
        }
        return n;
    }
    let (path, append) = match vm.os_fds.get(&fd) { Some((p, _, app, _)) => (p.clone(), *app), None => return -1 };
    let n = data.len() as i32;
    if append {
        let _ = vm.host.fs_write(&path, true, &data);
        let len = vm.host.fs_len(&path);
        if let Some(e) = vm.os_fds.get_mut(&fd) { e.1 = len; }
    } else {
        let pos = vm.os_fds.get(&fd).map(|e| e.1.max(0) as usize).unwrap_or(0);
        let mut cur = vm.host.fs_read(&path).unwrap_or_default();
        if cur.len() < pos + data.len() { cur.resize(pos + data.len(), 0); }
        cur[pos..pos + data.len()].copy_from_slice(&data);
        let _ = vm.host.fs_write(&path, false, &cur);
        if let Some(e) = vm.os_fds.get_mut(&fd) { e.1 = (pos + data.len()) as i64; }
    }
    n
}

// ---- android.system.Os statics --------------------------------------------

fn os_stat_common(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let path = str_arg(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    let p = guest_path(&path);
    if !vm.host.fs_exists(&p) && !vm.host.fs_is_dir(&p) && !p.is_empty() {
        // still return a zero-mode stat so callers can detect ENOENT-ish state
    }
    let obj = make_os_struct_stat(vm, &p)?;
    Ok(Val::Ref(obj))
}
fn os_stat(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { os_stat_common(vm, args) }
fn os_readlink(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let path = str_arg(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    let r = vm.alloc_string(&path);
    Ok(Val::Ref(r))
}
fn os_lseek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 0) { Some(f) => f, None => return Ok(Val::Long(-1)) };
    let offset = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let whence = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let (path, pos) = match vm.os_fds.get(&fd) { Some((p, pos, _, _)) => (p.clone(), *pos), None => return Ok(Val::Long(-1)) };
    let newpos = match whence {
        0 => offset,
        1 => pos + offset,
        2 => vm.host.fs_len(&path) + offset,
        _ => return Ok(Val::Long(-1)),
    };
    let newpos = newpos.max(0);
    if let Some(e) = vm.os_fds.get_mut(&fd) { e.1 = newpos; }
    Ok(Val::Long(newpos))
}
fn os_gettid(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1000)) }
fn os_getpid(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1000)) }
fn os_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 0) { Some(f) => f, None => return Ok(Val::Int(-1)) };
    let buf = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let cnt = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    Ok(Val::Int(write_fd(vm, fd, buf, off, cnt)))
}
fn os_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 0) { Some(f) => f, None => return Ok(Val::Int(-1)) };
    let buf = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let cnt = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    Ok(Val::Int(read_fd(vm, fd, buf, off, cnt)))
}
fn os_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    if let Some(fd) = fd_of_arg(vm, args, 0) {
        vm.os_fds.remove(&fd);
        vm.os_pipes.remove(&fd);
        vm.os_pipe_data.remove(&fd);
        vm.os_fd_flags.remove(&fd);
    }
    Ok(Val::Int(0))
}
fn os_strerror(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let e = args.get(0).map(|v| v.as_int()).unwrap_or(0);
    let r = vm.alloc_string(strerror_message(e));
    Ok(Val::Ref(r))
}
fn os_socketpair(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Os.socketpair(domain, type, protocol, fd1, fd2): fd1 becomes the read
    // end and fd2 the write end of an in-memory pipe pair.
    let fd1 = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    let fd2 = args.get(4).map(|v| v.as_ref()).unwrap_or(0);
    if fd1 == 0 || fd2 == 0 { return Ok(Val::Int(0)); }
    let a = vm.os_next_fd; vm.os_next_fd += 1;
    let b = vm.os_next_fd; vm.os_next_fd += 1;
    vm.os_pipes.insert(a, (0u8, 0, fd1));
    vm.os_pipes.insert(b, (1u8, a, fd2));
    vm.os_pipe_data.insert(a, Vec::new());
    vm.os_fd_flags.insert(a, 0);
    vm.os_fd_flags.insert(b, 0);
    Ok(Val::Int(0))
}
fn os_setenv(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = str_arg(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    let v = str_arg(vm, args.get(1).copied().unwrap_or(Val::Ref(0)));
    vm.os_env.insert(k, v);
    Ok(Val::Int(0))
}
fn os_getenv(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = str_arg(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    match vm.os_env.get(&k).cloned() {
        Some(v) => { let r = vm.alloc_string(&v); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn os_poll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { poll_wait_point(vm, args) }

// ---- Files Syscall instance natives ---------------------------------------

fn sys_stat(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = bs_str(vm, bs);
    let obj = make_struct_stat(vm, &p)?;
    Ok(Val::Ref(obj))
}
fn sys_lstat(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { sys_stat(vm, args) }

fn sys_opendir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    if !vm.host.fs_is_dir(&p) {
        return Ok(Val::Long(0));
    }
    let names = vm.host.fs_list(&p);
    let h = vm.os_next_dir;
    vm.os_next_dir += 1;
    vm.os_dirs.insert(h, (names, 0));
    Ok(Val::Long(h))
}
fn sys_readdir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let item = match vm.os_dirs.get_mut(&h) {
        Some((names, idx)) => {
            if *idx >= names.len() { None } else {
                let n = names[*idx].clone();
                let i = *idx;
                *idx += 1;
                Some((n, i))
            }
        }
        None => None,
    };
    match item {
        Some((name, i)) => {
            let obj = make_dirent(vm, &name, (i + 1) as i64, 0)?;
            Ok(Val::Ref(obj))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn sys_closedir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    vm.os_dirs.remove(&h);
    Ok(Val::Int(0))
}

fn sys_getpwuid(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let uid = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (name, gid) = match uid {
        0 => ("root", 0),
        1000 => ("system", 1000),
        10123 => ("u0_a123", 10123),
        _ => ("app", uid),
    };
    let obj = make_passwd(vm, name, uid, gid)?;
    Ok(Val::Ref(obj))
}
fn sys_getpwnam(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let name = bs_str(vm, bs);
    let uid = match name.as_str() { "root" => 0, "system" => 1000, _ => 10123 };
    let obj = make_passwd(vm, &name, uid, uid)?;
    Ok(Val::Ref(obj))
}
fn sys_getgrgid(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let gid = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (name, g) = match gid {
        0 => ("root", 0),
        1000 => ("system", 1000),
        10123 => ("u0_a123", 10123),
        _ => ("app", gid),
    };
    let obj = make_group(vm, name, g)?;
    Ok(Val::Ref(obj))
}
fn sys_getgrnam(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let name = bs_str(vm, bs);
    let gid = match name.as_str() { "root" => 0, "system" => 1000, _ => 10123 };
    let obj = make_group(vm, &name, gid)?;
    Ok(Val::Ref(obj))
}
fn sys_getpwent(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn sys_getgrent(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn sys_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }

fn sys_access(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    let ok = vm.host.fs_exists(&p) || vm.host.fs_is_dir(&p) || vm.host.fs_is_file(&p);
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn sys_mkdir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    let _ = vm.host.fs_mkdir(&p);
    Ok(Val::Int(0))
}
fn sys_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    let _ = vm.host.fs_delete(&p);
    Ok(Val::Int(0))
}
fn sys_rename(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = guest_path(&bs_str(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0)));
    let b = guest_path(&bs_str(vm, args.get(2).map(|v| v.as_ref()).unwrap_or(0)));
    let _ = vm.host.fs_rename(&a, &b);
    Ok(Val::Int(0))
}
fn sys_symlink(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let target = bs_str(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    let path = guest_path(&bs_str(vm, args.get(2).map(|v| v.as_ref()).unwrap_or(0)));
    let _ = vm.host.fs_write(&path, false, target.as_bytes());
    Ok(Val::Int(0))
}
fn sys_link(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = guest_path(&bs_str(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0)));
    let b = guest_path(&bs_str(vm, args.get(2).map(|v| v.as_ref()).unwrap_or(0)));
    if let Some(data) = vm.host.fs_read(&a) { let _ = vm.host.fs_write(&b, false, &data); }
    Ok(Val::Int(0))
}
fn sys_readlink(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = bs_str(vm, bs);
    let t = vm.host.fs_read(&guest_path(&p)).map(|d| String::from_utf8_lossy(&d).into_owned()).unwrap_or(p);
    let r = make_byte_string(vm, &t)?;
    Ok(Val::Ref(r))
}
fn sys_realpath(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    let r = make_byte_string(vm, &p)?;
    Ok(Val::Ref(r))
}
fn sys_open(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bs = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let p = guest_path(&bs_str(vm, bs));
    let flags = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let append = (flags & 0x400) != 0;
    let create = (flags & 0x40) != 0;
    let trunc = (flags & 0x200) != 0;
    if create && !vm.host.fs_exists(&p) {
        let _ = vm.host.fs_write(&p, false, &[]);
    }
    if trunc {
        let _ = vm.host.fs_write(&p, false, &[]);
    }
    let fd_obj = vm.alloc_obj("Ljava/io/FileDescriptor;")?;
    let fd = vm.os_next_fd;
    vm.os_next_fd += 1;
    vm.os_fds.insert(fd, (p, 0, append, fd_obj));
    Ok(Val::Ref(fd_obj))
}
fn sys_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { os_close(vm, args) }
fn sys_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 1) { Some(f) => f, None => return Ok(Val::Int(-1)) };
    let buf = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let cnt = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    Ok(Val::Int(read_fd(vm, fd, buf, off, cnt)))
}
fn sys_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 1) { Some(f) => f, None => return Ok(Val::Int(-1)) };
    let buf = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let cnt = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    Ok(Val::Int(write_fd(vm, fd, buf, off, cnt)))
}
fn sys_lseek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fd = match fd_of_arg(vm, args, 1) { Some(f) => f, None => return Ok(Val::Long(-1)) };
    let offset = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let whence = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let (path, pos) = match vm.os_fds.get(&fd) { Some((p, pos, _, _)) => (p.clone(), *pos), None => return Ok(Val::Long(-1)) };
    let newpos = match whence { 0 => offset, 1 => pos + offset, 2 => vm.host.fs_len(&path) + offset, _ => return Ok(Val::Long(-1)) }.max(0);
    if let Some(e) = vm.os_fds.get_mut(&fd) { e.1 = newpos; }
    Ok(Val::Long(newpos))
}
fn poll_ready(vm: &mut Vm, arr_val: Val) -> Result<i32, VmError> {
    let arr = arr_val.as_ref();
    if arr == 0 { return Ok(0); }
    let items: Vec<u32> = match vm.obj(arr) {
        Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_ref()).collect(), _ => return Ok(0) },
        Err(_) => return Ok(0),
    };
    let mut ready = 0i32;
    for r in items {
        if r == 0 { continue; }
        let fd_obj = match vm.get_instance_field(r, "fd") { Ok(Val::Ref(x)) => x, _ => 0 };
        let events = match vm.get_instance_field(r, "events") { Ok(v) => v.as_int(), _ => 1 };
        let mut rev = 0i32;
        if fd_obj != 0 {
            if let Some(kfd) = fd_handle(vm, fd_obj) {
                if let Some((kind, _, _)) = vm.os_pipes.get(&kfd).copied() {
                    if kind == 0 {
                        let has = vm.os_pipe_data.get(&kfd).map(|d| !d.is_empty()).unwrap_or(false);
                        if has { rev |= events & 1; }
                    }
                }
            }
        }
        let _ = vm.set_instance_field(r, "revents", Val::Int(rev as i16 as i32));
        if rev != 0 { ready += 1; }
    }
    Ok(ready)
}
fn poll_wait_point(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // android.system.Os.poll(fds, timeout) has the array at arg0; Files'
    // Syscall.poll(this, fds, timeout) at arg1.
    let arr_val = if let Some(v) = args.get(0) {
        if matches!(vm.obj(v.as_ref()), Ok(o) if matches!(o.data, ObjData::Array(_))) { *v }
        else { args.get(1).copied().unwrap_or(Val::Ref(0)) }
    } else { Val::Ref(0) };
    let timeout = args.last().map(|v| v.as_int()).unwrap_or(-1);
    let ready = poll_ready(vm, arr_val)?;
    if ready > 0 {
        return Ok(Val::Int(ready));
    }
    // Nothing ready: this is a blocking wait point. The poller thread has no
    // one else to wake it in this single-threaded VM, so mark the current
    // worker thread as blocked (pump_daemon_threads skips it until a pipe is
    // written) and unwind.
    let ct = vm.current_thread.unwrap_or(0);
    if ct != 0 && timeout < 0 {
        if !vm.os_abandoned_threads.contains(&ct) { vm.os_abandoned_threads.push(ct); }
        return Err(VmError::Fatal(String::from("idle coordinator loop aborted")));
    }
    if timeout > 0 {
        vm.host.sleep_ms(timeout.min(16) as i64);
    }
    Ok(Val::Int(0))
}
fn sys_poll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { poll_wait_point(vm, args) }
fn sys_statvfs(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let obj = vm.alloc_obj("Landroid/system/StructStatVfs;")?;
    let _ = vm.invoke_virtual(obj, "<init>()V", &[]);
    let _ = vm.set_instance_field(obj, "f_bsize", Val::Long(4096));
    let _ = vm.set_instance_field(obj, "f_frsize", Val::Long(4096));
    let _ = vm.set_instance_field(obj, "f_blocks", Val::Long(1_000_000));
    let _ = vm.set_instance_field(obj, "f_bfree", Val::Long(500_000));
    let _ = vm.set_instance_field(obj, "f_bavail", Val::Long(500_000));
    let _ = vm.set_instance_field(obj, "f_namemax", Val::Long(255));
    Ok(Val::Ref(obj))
}
fn sys_getfilecon(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = make_byte_string(vm, "u:object_r:app_data_file:s0")?;
    Ok(Val::Ref(r))
}
fn sys_getpwuid_sys(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { sys_getpwuid(vm, args) }
fn sys_strerror(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let e = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let r = vm.alloc_string(strerror_message(e));
    Ok(Val::Ref(r))
}
fn sys_ioctl_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // fcntl_void(fd, cmd) / fcntl_int(fd, cmd, arg)
    let fd = match fd_of_arg(vm, args, 1) { Some(f) => f, None => return Ok(Val::Int(-1)) };
    let cmd = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    match cmd {
        3 => Ok(Val::Int(vm.os_fd_flags.get(&fd).copied().unwrap_or(0))), // F_GETFL
        4 => { let fl = args.get(3).map(|v| v.as_int()).unwrap_or(0); vm.os_fd_flags.insert(fd, fl); Ok(Val::Int(0)) } // F_SETFL
        _ => Ok(Val::Int(0)),
    }
}
fn sys_inotify_init1(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let fd_obj = vm.alloc_obj("Ljava/io/FileDescriptor;")?;
    Ok(Val::Ref(fd_obj))
}
fn sys_inotify_get_events(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Lme/zhanghai/android/files/provider/linux/syscall/StructInotifyEvent;", 0, Val::Ref(0))?;
    Ok(Val::Ref(arr))
}
fn sys_sendfile(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn sys_socketpair(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let fd_a_obj = vm.alloc_obj("Ljava/io/FileDescriptor;")?;
    let fd_b_obj = vm.alloc_obj("Ljava/io/FileDescriptor;")?;
    let a = vm.os_next_fd; vm.os_next_fd += 1;
    let b = vm.os_next_fd; vm.os_next_fd += 1;
    vm.os_pipes.insert(a, (0u8, 0, fd_a_obj));
    vm.os_pipes.insert(b, (1u8, a, fd_b_obj));
    vm.os_pipe_data.insert(a, Vec::new());
    vm.os_fd_flags.insert(a, 0);
    vm.os_fd_flags.insert(b, 0);
    let arr = vm.alloc_array("[Ljava/io/FileDescriptor;", 2, Val::Ref(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        v[0] = Val::Ref(fd_a_obj);
        v[1] = Val::Ref(fd_b_obj);
    }
    Ok(Val::Ref(arr))
}
fn sys_mount(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }
fn sys_getmntent(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn sys_setmntent(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn sys_hasmntopt(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn sys_lgetxattr(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[B", 0, Val::Int(0))?;
    Ok(Val::Ref(arr))
}
fn sys_llistxattr(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Lme/zhanghai/android/files/provider/common/ByteString;", 0, Val::Ref(0))?;
    Ok(Val::Ref(arr))
}

// SeLinux static natives
fn sel_getfilecon(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = byte_array(vm, b"u:object_r:app_data_file:s0\0")?;
    Ok(Val::Ref(arr))
}
fn sel_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn sel_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }

pub fn register(vm: &mut Vm) {
    // ---- android.system.Os ----
    let os = "Landroid/system/Os;";
    vm.register_native(os, "stat", "(Ljava/lang/String;)Landroid/system/StructStat;", os_stat);
    vm.register_native(os, "lstat", "(Ljava/lang/String;)Landroid/system/StructStat;", os_stat);
    vm.register_native(os, "readlink", "(Ljava/lang/String;)Ljava/lang/String;", os_readlink);
    vm.register_native(os, "lseek", "(Ljava/io/FileDescriptor;JI)J", os_lseek);
    vm.register_native(os, "gettid", "()I", os_gettid);
    vm.register_native(os, "getpid", "()I", os_getpid);
    vm.register_native(os, "write", "(Ljava/io/FileDescriptor;[BII)I", os_write);
    vm.register_native(os, "read", "(Ljava/io/FileDescriptor;[BII)I", os_read);
    vm.register_native(os, "close", "(Ljava/io/FileDescriptor;)V", os_close);
    vm.register_native(os, "strerror", "(I)Ljava/lang/String;", os_strerror);
    vm.register_native(os, "socketpair", "(IIILjava/io/FileDescriptor;Ljava/io/FileDescriptor;)V", os_socketpair);
    vm.register_native(os, "setenv", "(Ljava/lang/String;Ljava/lang/String;Z)V", os_setenv);
    vm.register_native(os, "getenv", "(Ljava/lang/String;)Ljava/lang/String;", os_getenv);
    vm.register_native(os, "poll", "([Landroid/system/StructPollfd;I)I", os_poll);

    // ---- Files Syscall ----
    let reg = |vm: &mut Vm, name: &str, proto: &str, f: crate::vm::NativeFn| {
        vm.register_native(SYSCALL, name, proto, f);
    };
    reg(vm, "stat", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/linux/syscall/StructStat;", sys_stat);
    reg(vm, "lstat", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/linux/syscall/StructStat;", sys_lstat);
    reg(vm, "opendir", "(Lme/zhanghai/android/files/provider/common/ByteString;)J", sys_opendir);
    reg(vm, "readdir", "(J)Lme/zhanghai/android/files/provider/linux/syscall/StructDirent;", sys_readdir);
    reg(vm, "closedir", "(J)V", sys_closedir);
    reg(vm, "getpwuid", "(I)Lme/zhanghai/android/files/provider/linux/syscall/StructPasswd;", sys_getpwuid_sys);
    reg(vm, "getpwnam", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/linux/syscall/StructPasswd;", sys_getpwnam);
    reg(vm, "getgrgid", "(I)Lme/zhanghai/android/files/provider/linux/syscall/StructGroup;", sys_getgrgid);
    reg(vm, "getgrnam", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/linux/syscall/StructGroup;", sys_getgrnam);
    reg(vm, "getpwent", "()Lme/zhanghai/android/files/provider/linux/syscall/StructPasswd;", sys_getpwent);
    reg(vm, "getgrent", "()Lme/zhanghai/android/files/provider/linux/syscall/StructGroup;", sys_getgrent);
    reg(vm, "access", "(Lme/zhanghai/android/files/provider/common/ByteString;I)Z", sys_access);
    reg(vm, "mkdir", "(Lme/zhanghai/android/files/provider/common/ByteString;I)V", sys_mkdir);
    reg(vm, "remove", "(Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_remove);
    reg(vm, "rename", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_rename);
    reg(vm, "symlink", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_symlink);
    reg(vm, "link", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_link);
    reg(vm, "readlink", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/common/ByteString;", sys_readlink);
    reg(vm, "realpath", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/common/ByteString;", sys_realpath);
    reg(vm, "open", "(Lme/zhanghai/android/files/provider/common/ByteString;II)Ljava/io/FileDescriptor;", sys_open);
    reg(vm, "read", "(Ljava/io/FileDescriptor;[BII)I", sys_read);
    reg(vm, "write", "(Ljava/io/FileDescriptor;[BII)I", sys_write);
    reg(vm, "close", "(Ljava/io/FileDescriptor;)V", sys_close);
    reg(vm, "poll", "([Landroid/system/StructPollfd;I)I", sys_poll);
    reg(vm, "statvfs", "(Lme/zhanghai/android/files/provider/common/ByteString;)Landroid/system/StructStatVfs;", sys_statvfs);
    reg(vm, "getfilecon", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/common/ByteString;", sys_getfilecon);
    reg(vm, "lgetfilecon", "(Lme/zhanghai/android/files/provider/common/ByteString;)Lme/zhanghai/android/files/provider/common/ByteString;", sys_getfilecon);
    reg(vm, "strerror", "(I)Ljava/lang/String;", sys_strerror);
    reg(vm, "ioctl_int", "(Ljava/io/FileDescriptor;ILme/zhanghai/android/files/provider/linux/syscall/Int32Ref;)I", sys_ioctl_int);
    reg(vm, "fcntl_void", "(Ljava/io/FileDescriptor;I)I", sys_ioctl_int);
    reg(vm, "fcntl_int", "(Ljava/io/FileDescriptor;II)I", sys_ioctl_int);
    reg(vm, "inotify_init1", "(I)Ljava/io/FileDescriptor;", sys_inotify_init1);
    reg(vm, "inotify_add_watch", "(Ljava/io/FileDescriptor;Lme/zhanghai/android/files/provider/common/ByteString;I)I", sys_ioctl_int);
    reg(vm, "inotify_rm_watch", "(Ljava/io/FileDescriptor;I)V", sys_noop);
    reg(vm, "inotify_get_events", "([BII)[Lme/zhanghai/android/files/provider/linux/syscall/StructInotifyEvent;", sys_inotify_get_events);
    reg(vm, "sendfile", "(Ljava/io/FileDescriptor;Ljava/io/FileDescriptor;Landroid/system/Int64Ref;J)J", sys_sendfile);
    reg(vm, "mount", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;J[B)I", sys_mount);
    reg(vm, "getmntent", "(J)Lme/zhanghai/android/files/provider/linux/syscall/StructMntent;", sys_getmntent);
    reg(vm, "setmntent", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)J", sys_setmntent);
    reg(vm, "endmntent", "(J)V", sys_noop);
    reg(vm, "hasmntopt", "(Lme/zhanghai/android/files/provider/linux/syscall/StructMntent;Lme/zhanghai/android/files/provider/common/ByteString;)Z", sys_hasmntopt);
    reg(vm, "lgetxattr", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)[B", sys_lgetxattr);
    reg(vm, "llistxattr", "(Lme/zhanghai/android/files/provider/common/ByteString;)[Lme/zhanghai/android/files/provider/common/ByteString;", sys_llistxattr);
    reg(vm, "lsetxattr", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;[BI)V", sys_noop);
    reg(vm, "chmod", "(Lme/zhanghai/android/files/provider/common/ByteString;I)V", sys_noop);
    reg(vm, "chown", "(Lme/zhanghai/android/files/provider/common/ByteString;II)V", sys_noop);
    reg(vm, "lchown", "(Lme/zhanghai/android/files/provider/common/ByteString;II)V", sys_noop);
    reg(vm, "utimens", "(Lme/zhanghai/android/files/provider/common/ByteString;[Lme/zhanghai/android/files/provider/linux/syscall/StructTimespec;)V", sys_noop);
    reg(vm, "lutimens", "(Lme/zhanghai/android/files/provider/common/ByteString;[Lme/zhanghai/android/files/provider/linux/syscall/StructTimespec;)V", sys_noop);
    reg(vm, "setfilecon", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_noop);
    reg(vm, "lsetfilecon", "(Lme/zhanghai/android/files/provider/common/ByteString;Lme/zhanghai/android/files/provider/common/ByteString;)V", sys_noop);
    reg(vm, "is_selinux_enabled", "()Z", sel_false);
    reg(vm, "security_getenforce", "()Z", sel_false);
    reg(vm, "selinux_android_restorecon", "(Lme/zhanghai/android/files/provider/common/ByteString;I)V", sys_noop);
    reg(vm, "setpwent", "()V", sys_noop);
    reg(vm, "endpwent", "()V", sys_noop);
    reg(vm, "setgrent", "()V", sys_noop);
    reg(vm, "endgrent", "()V", sys_noop);

    // ---- SeLinux static natives ----
    vm.register_native(SELINUX, "getfilecon", "([B)[B", sel_getfilecon);
    vm.register_native(SELINUX, "lgetfilecon", "([B)[B", sel_getfilecon);
    vm.register_native(SELINUX, "is_selinux_enabled", "()Z", sel_false);
    vm.register_native(SELINUX, "security_getenforce", "()Z", sel_false);
    vm.register_native(SELINUX, "setfilecon", "([B[B)V", sel_noop);
    vm.register_native(SELINUX, "lsetfilecon", "([B[B)V", sel_noop);

    let _ = (ACC_PUBLIC, ACC_STATIC, format!(""));
}
