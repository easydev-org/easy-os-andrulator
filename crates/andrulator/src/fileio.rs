//! Host-backed `java.io` / `java.nio` file APIs and Android SQLite bridge.
//!
//! The VM itself is `no_std`; filesystem access goes through the `Host` trait.
//! File streams keep their small state (path/position) in guest instance
//! fields and read/write through the host hooks.  SQLite operations likewise
//! delegate to `Host::sqlite_*` (hosts provide an embedded SQLite engine).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::vec;

use crate::java::{ACC_PUBLIC, ACC_STATIC, ACC_FINAL, ACC_INTERFACE, ACC_ABSTRACT};
use crate::vm::{ObjData, SqlArg, SqlResult, SqlVal, Val, Vm, VmError};

fn noop(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn false2(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn false3(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn zero_i(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn zero_j(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn minus_one(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }
fn nullref(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn empty_str(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }

fn throw_sqlite(vm: &mut Vm, msg: &str) -> VmError {
    vm.make_exception("Landroid/database/sqlite/SQLiteException;", msg)
}

fn val_string(vm: &Vm, v: Val) -> String {
    vm.str_of(v.as_ref()).map(String::from).unwrap_or_default()
}

fn file_path(vm: &Vm, obj: u32) -> String {
    match vm.get_instance_field(obj, "path") {
        Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(),
        _ => String::new(),
    }
}

fn read_bytes(vm: &mut Vm, path: &str) -> Vec<u8> {
    vm.host.fs_read(path).unwrap_or_default()
}

fn alloc_byte_array(vm: &mut Vm, bytes: &[u8]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i32); }
    }
    Ok(arr)
}

fn byte_array_data(vm: &Vm, arr: u32) -> Vec<u8> {
    match vm.obj(arr) {
        Ok(o) => match &o.data {
            ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn write_at(vm: &mut Vm, path: &str, pos: i64, data: &[u8], append: bool) -> i64 {
    if append {
        let _ = vm.host.fs_write(path, true, data);
        return vm.host.fs_len(path);
    }
    let mut cur = vm.host.fs_read(path).unwrap_or_default();
    let start = pos.max(0) as usize;
    let end = start + data.len();
    if cur.len() < end { cur.resize(end, 0); }
    cur[start..end].copy_from_slice(data);
    let _ = vm.host.fs_write(path, false, &cur);
    end as i64
}

fn has_inst_field(vm: &Vm, r: u32, name: &str) -> bool {
    let cls = match vm.class_of(r) { Ok(c) => String::from(c), Err(_) => return false };
    vm.instance_field_slot(&cls, name).is_ok()
}
fn set_path_and_fields(vm: &mut Vm, r: u32, path: &str, pos: i64, append: bool) -> Result<(), VmError> {
    let s = vm.alloc_string(path);
    vm.set_instance_field(r, "path", Val::Ref(s))?;
    vm.set_instance_field(r, "pos", Val::Long(pos))?;
    if has_inst_field(vm, r, "append") { vm.set_instance_field(r, "append", Val::Int(if append { 1 } else { 0 }))?; }
    vm.set_instance_field(r, "closed", Val::Int(0))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// java.io.File
// ---------------------------------------------------------------------------

fn file_exists(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_exists(&p) { 1 } else { 0 })) }
fn file_is_file(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_is_file(&p) { 1 } else { 0 })) }
fn file_is_dir(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_is_dir(&p) { 1 } else { 0 })) }
fn file_can_read(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_exists(&p) { 1 } else { 0 })) }
fn file_can_write(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_exists(&p) { 1 } else { 0 })) }
fn file_length(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Long(vm.host.fs_len(&p))) }
fn file_last_modified(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Long(vm.host.fs_mtime(&p))) }
fn file_mkdir(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_mkdir(&p) { 1 } else { 0 })) }
fn file_mkdirs(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_mkdirs(&p) { 1 } else { 0 })) }
fn file_delete(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_delete(&p) { 1 } else { 0 })) }
fn file_create_new(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if vm.host.fs_create_new_file(&p) { 1 } else { 0 })) }

fn file_list_files(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let names = vm.host.fs_list(&p);
    let arr = vm.alloc_array("[Ljava/io/File;", names.len(), Val::Ref(0))?;
    for (i, n) in names.iter().enumerate() {
        let f = vm.alloc_obj("Ljava/io/File;")?;
        let child = if p.ends_with('/') { format!("{}{}", p, n) } else { format!("{}/{}", p, n) };
        let s = vm.alloc_string(&child);
        vm.set_instance_field(f, "path", Val::Ref(s))?;
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(f); }
    }
    Ok(Val::Ref(arr))
}

fn file_list(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let names = vm.host.fs_list(&p);
    let arr = vm.alloc_array("[Ljava/lang/String;", names.len(), Val::Ref(0))?;
    for (i, n) in names.iter().enumerate() {
        let s = vm.alloc_string(n);
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(s); }
    }
    Ok(Val::Ref(arr))
}

fn file_rename_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let from = file_path(vm, a[0].as_ref());
    let to = file_path(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if vm.host.fs_rename(&from, &to) { 1 } else { 0 }))
}

static mut TEMP_COUNTER: u64 = 0;
fn new_temp_name(prefix: &str, suffix: &str) -> String {
    let n = unsafe { TEMP_COUNTER += 1; TEMP_COUNTER };
    format!("{}{}{}", prefix, n, suffix)
}

fn file_create_temp(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let prefix = val_string(vm, a.get(0).copied().unwrap_or(Val::Ref(0)));
    let suffix = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    let dir = if a.len() >= 4 && a.get(2).map(|v| v.as_ref()).unwrap_or(0) != 0 {
        file_path(vm, a[2].as_ref())
    } else {
        String::from("/tmp")
    };
    let name = new_temp_name(&prefix, &suffix);
    let path = if dir.ends_with('/') { format!("{}{}", dir, name) } else { format!("{}/{}", dir, name) };
    let _ = vm.host.fs_mkdirs(&dir);
    let _ = vm.host.fs_write(&path, false, &[]);
    let f = vm.alloc_obj("Ljava/io/File;")?;
    let s = vm.alloc_string(&path);
    vm.set_instance_field(f, "path", Val::Ref(s))?;
    Ok(Val::Ref(f))
}

fn file_to_uri(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let s = vm.alloc_string(&format!("file://{}", p));
    Ok(Val::Ref(s))
}

fn file_get_absolute_file(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(a[0].as_ref())) }
fn file_is_absolute(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let p = file_path(vm, a[0].as_ref()); Ok(Val::Int(if p.starts_with('/') { 1 } else { 0 })) }
fn file_get_parent_file(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let parent = match p.rfind('/') { Some(i) => String::from(&p[..i]), None => return Ok(Val::Ref(0)) };
    let f = vm.alloc_obj("Ljava/io/File;")?;
    let s = vm.alloc_string(&parent);
    vm.set_instance_field(f, "path", Val::Ref(s))?;
    Ok(Val::Ref(f))
}
fn file_usable_space(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(1_000_000_000)) }

// ---------------------------------------------------------------------------
// FileOutputStream / FileInputStream / RandomAccessFile
// ---------------------------------------------------------------------------

fn fos_init(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    // (String) / (String, boolean) / (File) / (File, boolean) / (FileDescriptor)
    let recv = a[0].as_ref();
    let mut path = String::new();
    let mut append = false;
    let arg1 = a.get(1).copied().unwrap_or(Val::Ref(0));
    if arg1.as_ref() != 0 {
        // Could be a String/File reference, or a boolean for the (File, boolean) ctor.
        if let Some(s) = vm.str_of(arg1.as_ref()).map(String::from) {
            path = s;
        } else if vm.class_of(arg1.as_ref()).map(|c| c == "Ljava/io/File;").unwrap_or(false) {
            path = file_path(vm, arg1.as_ref());
        } else {
            // FileDescriptor ctor: no path
        }
    }
    if a.len() >= 3 {
        let v = a[2];
        if vm.class_of(v.as_ref()).map(|c| c == "Ljava/lang/String;" || c == "Ljava/io/File;").unwrap_or(false) || vm.str_of(v.as_ref()).is_some() {
            // (String, Boolean) form is unusual; if a[1] was path already handled
        } else {
            append = v.as_int() != 0;
        }
    }
    set_path_and_fields(vm, recv, &path, 0, append)?;
    if !path.is_empty() && !append {
        let _ = vm.host.fs_write(&path, false, &[]);
    }
    Ok(Val::Int(0))
}

fn fos_init_str(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    set_path_and_fields(vm, recv, &path, 0, false)?;
    let _ = vm.host.fs_write(&path, false, &[]);
    Ok(Val::Int(0))
}
fn fos_init_str_bool(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    let append = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
    set_path_and_fields(vm, recv, &path, 0, append)?;
    if !append { let _ = vm.host.fs_write(&path, false, &[]); }
    Ok(Val::Int(0))
}
fn fos_init_file(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = file_path(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0));
    set_path_and_fields(vm, recv, &path, 0, false)?;
    let _ = vm.host.fs_write(&path, false, &[]);
    Ok(Val::Int(0))
}
fn fos_init_file_bool(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = file_path(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0));
    let append = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
    set_path_and_fields(vm, recv, &path, 0, append)?;
    if !append { let _ = vm.host.fs_write(&path, false, &[]); }
    Ok(Val::Int(0))
}

fn stream_write_bytes(vm: &mut Vm, recv: u32, bytes: &[u8]) -> Result<(), VmError> {
    let path = file_path(vm, recv);
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p, Ok(Val::Int(p)) => p as i64, _ => 0 };
    let append = match vm.get_instance_field(recv, "append") { Ok(Val::Int(v)) => v != 0, _ => false };
    let np = write_at(vm, &path, pos, bytes, append);
    vm.set_instance_field(recv, "pos", Val::Long(np))?;
    if has_inst_field(vm, recv, "fcid") { let _ = vm.set_instance_field(recv, "fcid", Val::Int(-1)); }
    Ok(())
}

fn fos_write_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let b = a.get(1).map(|v| v.as_int() as u8).unwrap_or(0);
    stream_write_bytes(vm, a[0].as_ref(), &[b])?;
    Ok(Val::Int(0))
}
fn fos_write_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let data = byte_array_data(vm, arr);
    stream_write_bytes(vm, a[0].as_ref(), &data)?;
    Ok(Val::Int(0))
}
fn fos_write_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = a.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = a.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let data = byte_array_data(vm, arr);
    let end = (off + len).min(data.len());
    let slice = if off <= end { &data[off..end] } else { &[] };
    stream_write_bytes(vm, a[0].as_ref(), slice)?;
    Ok(Val::Int(0))
}
fn fos_flush(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn fos_close(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(a[0].as_ref(), "closed", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn make_file_channel(vm: &mut Vm, path: &str, pos: i64, append: bool, read_only: bool) -> Result<u32, VmError> {
    vm.ensure_hierarchy("Ljava/nio/channels/FileChannel;")?;
    let ch = vm.alloc_obj("Ljava/nio/channels/FileChannel;")?;
    let s = vm.alloc_string(path);
    vm.set_instance_field(ch, "path", Val::Ref(s))?;
    vm.set_instance_field(ch, "pos", Val::Long(pos))?;
    vm.set_instance_field(ch, "append", Val::Int(if append { 1 } else { 0 }))?;
    vm.set_instance_field(ch, "readOnly", Val::Int(if read_only { 1 } else { 0 }))?;
    vm.set_instance_field(ch, "closed", Val::Int(0))?;
    Ok(ch)
}

fn fos_get_channel(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    if let Ok(Val::Ref(c)) = vm.get_instance_field(recv, "channel") {
        if c != 0 { return Ok(Val::Ref(c)); }
    }
    let path = file_path(vm, recv);
    let append = match vm.get_instance_field(recv, "append") { Ok(Val::Int(v)) => v != 0, _ => false };
    let ch = make_file_channel(vm, &path, 0, append, false)?;
    vm.set_instance_field(recv, "channel", Val::Ref(ch))?;
    Ok(Val::Ref(ch))
}

fn fis_init(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let arg = a.get(1).copied().unwrap_or(Val::Ref(0));
    let mut path = String::new();
    if let Some(s) = vm.str_of(arg.as_ref()).map(String::from) {
        path = s;
    } else if vm.class_of(arg.as_ref()).map(|c| c == "Ljava/io/File;").unwrap_or(false) {
        path = file_path(vm, arg.as_ref());
    }
    set_path_and_fields(vm, recv, &path, 0, false)?;
    Ok(Val::Int(0))
}
fn fis_init_str(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    set_path_and_fields(vm, recv, &path, 0, false)?;
    vm.set_instance_field(recv, "fcid", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn fis_init_file(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = file_path(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0));
    set_path_and_fields(vm, recv, &path, 0, false)?;
    vm.set_instance_field(recv, "fcid", Val::Int(-1))?;
    Ok(Val::Int(0))
}
/// Load (or return cached) full contents of a FileInputStream. Cache id is
/// stored in the guest object's `fcid` field; cleared on close.
fn fis_cached(vm: &mut Vm, recv: u32) -> Vec<u8> {
    let id = match vm.get_instance_field(recv, "fcid") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => usize::MAX };
    if id < vm.fis_cache.len() { return vm.fis_cache[id].clone(); }
    let path = file_path(vm, recv);
    let data = read_bytes(vm, &path);
    vm.fis_cache.push(data.clone());
    let nid = (vm.fis_cache.len() - 1) as i32;
    let _ = vm.set_instance_field(recv, "fcid", Val::Int(nid));
    data
}
fn fis_read_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p.max(0) as usize, _ => 0 };
    let data = fis_cached(vm, recv);
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    vm.set_instance_field(recv, "pos", Val::Long((pos + 1) as i64))?;
    Ok(Val::Int(data[pos] as i8 as i32))
}
fn fis_read_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let cap = byte_array_data(vm, arr).len();
    if cap == 0 { return Ok(Val::Int(0)); }
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p.max(0) as usize, _ => 0 };
    let data = fis_cached(vm, recv);
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    let n = (data.len() - pos).min(cap);
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..n { v[i] = Val::Int(data[pos + i] as i32); }
    }
    vm.set_instance_field(recv, "pos", Val::Long((pos + n) as i64))?;
    Ok(Val::Int(n as i32))
}
fn fis_read_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = a.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = a.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p.max(0) as usize, _ => 0 };
    let data = fis_cached(vm, recv);
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    let n = (data.len() - pos).min(len);
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..n { if off + i < v.len() { v[off + i] = Val::Int(data[pos + i] as i32); } }
    }
    vm.set_instance_field(recv, "pos", Val::Long((pos + n) as i64))?;
    Ok(Val::Int(n as i32))
}
fn fis_read_fully(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = byte_array_data(vm, arr).len() as i32;
    fis_read_fully_range(vm, &[a[0], a.get(1).copied().unwrap_or(Val::Ref(0)), Val::Int(0), Val::Int(len)])
}
fn fis_read_fully_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = a.get(2).map(|v| v.as_int()).unwrap_or(0).max(0);
    let len = a.get(3).map(|v| v.as_int()).unwrap_or(0).max(0);
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p.max(0) as usize, Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
    let data = fis_cached(vm, recv);
    if pos + (len as usize) > data.len() { return Err(vm.make_exception("Ljava/io/EOFException;", "readFully EOF")); }
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..(len as usize) { let di = off as usize + i; if di < v.len() { v[di] = Val::Int(data[pos + i] as i32); } }
    }
    vm.set_instance_field(recv, "pos", Val::Long((pos + len as usize) as i64))?;
    Ok(Val::Int(0))
}
fn fis_skip(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let n = a.get(1).map(|v| v.as_long()).unwrap_or(0).max(0);
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p, _ => 0 };
    let len = vm.host.fs_len(&file_path(vm, recv));
    let np = (pos + n).min(len);
    vm.set_instance_field(recv, "pos", Val::Long(np))?;
    Ok(Val::Long(np - pos))
}
fn fis_available(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p, _ => 0 };
    let len = vm.host.fs_len(&file_path(vm, recv));
    Ok(Val::Int((len - pos).max(0) as i32))
}
fn fis_get_channel(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    if let Ok(Val::Ref(c)) = vm.get_instance_field(recv, "channel") { if c != 0 { return Ok(Val::Ref(c)); } }
    let path = file_path(vm, recv);
    let ch = make_file_channel(vm, &path, 0, false, true)?;
    vm.set_instance_field(recv, "channel", Val::Ref(ch))?;
    Ok(Val::Ref(ch))
}
fn fd_valid(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn stream_get_fd(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    // FileOutputStream/FileInputStream.getFD(): return a stable non-null
    // FileDescriptor per stream (DataStore/Okio call fd.sync() on it).
    let r = a[0].as_ref();
    if let Ok(Val::Ref(fd)) = vm.get_instance_field(r, "fd") {
        if fd != 0 { return Ok(Val::Ref(fd)); }
    }
    let fd = vm.alloc_obj("Ljava/io/FileDescriptor;")?;
    let _ = vm.set_instance_field(r, "fd", Val::Ref(fd));
    Ok(Val::Ref(fd))
}

fn raf_init(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let arg = a.get(1).copied().unwrap_or(Val::Ref(0));
    let path = if let Some(s) = vm.str_of(arg.as_ref()).map(String::from) { s } else { file_path(vm, arg.as_ref()) };
    let mode = val_string(vm, a.get(2).copied().unwrap_or(Val::Ref(0)));
    set_path_and_fields(vm, recv, &path, 0, false)?;
    let s = vm.alloc_string(&mode);
    vm.set_instance_field(recv, "mode", Val::Ref(s))?;
    if mode.contains('w') && !vm.host.fs_exists(&path) { let _ = vm.host.fs_write(&path, false, &[]); }
    Ok(Val::Int(0))
}
fn raf_read_line(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = file_path(vm, recv);
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p.max(0) as usize, Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
    let data = read_bytes(vm, &path);
    if pos >= data.len() { return Ok(Val::Ref(0)); }
    let mut p = pos;
    let mut bytes: Vec<u8> = Vec::new();
    let mut saw_any = false;
    while p < data.len() {
        let b = data[p];
        p += 1;
        saw_any = true;
        if b == b'\n' { break; }
        if b == b'\r' {
            if p < data.len() && data[p] == b'\n' { p += 1; }
            break;
        }
        bytes.push(b);
    }
    vm.set_instance_field(recv, "pos", Val::Long(p as i64))?;
    if !saw_any { return Ok(Val::Ref(0)); }
    let s = String::from_utf8_lossy(&bytes).into_owned();
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn raf_length(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    Ok(Val::Long(vm.host.fs_len(&p)))
}
fn raf_seek(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let pos = a.get(1).map(|v| v.as_long()).unwrap_or(0).max(0);
    vm.set_instance_field(a[0].as_ref(), "pos", Val::Long(pos))?;
    Ok(Val::Int(0))
}
fn raf_get_pointer(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "pos") { Ok(Val::Long(p)) => Ok(Val::Long(p)), Ok(Val::Int(p)) => Ok(Val::Long(p as i64)), _ => Ok(Val::Long(0)) }
}
fn raf_set_length(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    let path = file_path(vm, recv);
    let n = a.get(1).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let mut data = read_bytes(vm, &path);
    data.resize(n, 0);
    let _ = vm.host.fs_write(&path, false, &data);
    Ok(Val::Int(0))
}
fn raf_get_channel(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let recv = a[0].as_ref();
    if let Ok(Val::Ref(c)) = vm.get_instance_field(recv, "channel") { if c != 0 { return Ok(Val::Ref(c)); } }
    let path = file_path(vm, recv);
    let pos = match vm.get_instance_field(recv, "pos") { Ok(Val::Long(p)) => p, _ => 0 };
    let mode = match vm.get_instance_field(recv, "mode") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let ro = mode == "r";
    let ch = make_file_channel(vm, &path, pos, false, ro)?;
    vm.set_instance_field(recv, "channel", Val::Ref(ch))?;
    Ok(Val::Ref(ch))
}

// ---------------------------------------------------------------------------
// java.nio.ByteArray / ByteOrder / ByteBuffer / MappedByteBuffer
// ---------------------------------------------------------------------------

fn alloc_buffer_obj(vm: &mut Vm, class: &str, bytes: Vec<u8>, direct: bool) -> Result<u32, VmError> {
    vm.ensure_hierarchy(class)?;
    let r = vm.alloc_obj(class)?;
    let arr = alloc_byte_array(vm, &bytes)?;
    let n = bytes.len() as i32;
    vm.set_instance_field(r, "hb", Val::Ref(arr))?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    vm.set_instance_field(r, "lim", Val::Int(n))?;
    vm.set_instance_field(r, "cap", Val::Int(n))?;
    vm.set_instance_field(r, "mark", Val::Int(-1))?;
    vm.set_instance_field(r, "little", Val::Int(0))?;
    vm.set_instance_field(r, "direct", Val::Int(if direct { 1 } else { 0 }))?;
    Ok(r)
}

/// Build a direct ByteBuffer backed by a native address: its `hb` byte array is filled from the
/// native memory so Java code can read it, and `addr` remembers the native pointer.
pub fn alloc_direct_buffer_from_native(vm: &mut Vm, addr: u64, cap: usize) -> Result<u32, VmError> {
    let mut data = alloc::vec![0u8; cap];
    if addr != 0 && cap > 0 {
        unsafe { core::ptr::copy_nonoverlapping(addr as *const u8, data.as_mut_ptr(), cap); }
    }
    let r = alloc_buffer_obj(vm, "Ljava/nio/ByteBuffer;", data, true)?;
    vm.set_instance_field(r, "addr", Val::Long(addr as i64))?;
    Ok(r)
}
fn buf_bytes(vm: &Vm, r: u32) -> Vec<u8> {
    match vm.get_instance_field(r, "hb") { Ok(Val::Ref(a)) if a != 0 => byte_array_data(vm, a), _ => Vec::new() }
}
fn buf_pos(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn buf_lim(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "lim") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn buf_cap(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "cap") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn buf_little(vm: &Vm, r: u32) -> bool { match vm.get_instance_field(r, "little") { Ok(Val::Int(v)) => v != 0, _ => false } }

fn set_buf_byte(vm: &mut Vm, r: u32, idx: usize, b: u8) -> Result<(), VmError> {
    let hb = match vm.get_instance_field(r, "hb") { Ok(Val::Ref(a)) => a, _ => return Ok(()) };
    if let ObjData::Array(ref mut v) = vm.obj_mut(hb)?.data {
        if idx < v.len() { v[idx] = Val::Int(b as i32); }
    }
    Ok(())
}

fn allocate_buf(vm: &mut Vm, a: &[Val], direct: bool) -> Result<Val, VmError> {
    let n = a.get(0).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let r = alloc_buffer_obj(vm, "Ljava/nio/ByteBuffer;", vec![0u8; n], direct)?;
    Ok(Val::Ref(r))
}
fn wrap_buf(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let data = byte_array_data(vm, arr);
    let (off, len) = if a.len() >= 3 {
        (a[1].as_int().max(0) as usize, a[2].as_int().max(0) as usize)
    } else { (0, data.len()) };
    let end = (off + len).min(data.len());
    let slice = if off <= end { data[off..end].to_vec() } else { Vec::new() };
    let r = alloc_buffer_obj(vm, "Ljava/nio/ByteBuffer;", slice, false)?;
    // Keep the original backing array (wrap shares it in Java).
    if arr != 0 {
        vm.set_instance_field(r, "hb", Val::Ref(arr))?;
        vm.set_instance_field(r, "pos", Val::Int(off as i32))?;
        vm.set_instance_field(r, "lim", Val::Int(end as i32))?;
        vm.set_instance_field(r, "cap", Val::Int(data.len() as i32))?;
    }
    Ok(Val::Ref(r))
}
fn buf_position_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(buf_pos(vm, a[0].as_ref()) as i32)) }
fn buf_position_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let lim = buf_lim(vm, r) as i32;
    let v = a[1].as_int().max(0).min(lim);
    vm.set_instance_field(r, "pos", Val::Int(v))?;
    Ok(Val::Ref(r))
}
fn buf_limit_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(buf_lim(vm, a[0].as_ref()) as i32)) }
fn buf_limit_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let cap = buf_cap(vm, r) as i32;
    let v = a[1].as_int().max(0).min(cap);
    vm.set_instance_field(r, "lim", Val::Int(v))?;
    if buf_pos(vm, r) as i32 > v { vm.set_instance_field(r, "pos", Val::Int(v))?; }
    Ok(Val::Ref(r))
}
fn buf_capacity(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(buf_cap(vm, a[0].as_ref()) as i32)) }
fn buf_remaining(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    Ok(Val::Int((buf_lim(vm, r) as i32 - buf_pos(vm, r) as i32).max(0)))
}
fn buf_has_remaining(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    Ok(Val::Int(if buf_pos(vm, r) < buf_lim(vm, r) { 1 } else { 0 }))
}
fn buf_flip(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r) as i32;
    vm.set_instance_field(r, "lim", Val::Int(pos))?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn buf_clear(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let cap = buf_cap(vm, r) as i32;
    vm.set_instance_field(r, "lim", Val::Int(cap))?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn buf_compact(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r);
    let lim = buf_lim(vm, r);
    let cap = buf_cap(vm, r);
    let data = buf_bytes(vm, r);
    let rem = lim.saturating_sub(pos);
    for i in 0..rem {
        let b = data.get(pos + i).copied().unwrap_or(0);
        set_buf_byte(vm, r, i, b)?;
    }
    vm.set_instance_field(r, "pos", Val::Int(rem as i32))?;
    vm.set_instance_field(r, "lim", Val::Int(cap as i32))?;
    Ok(Val::Ref(r))
}
fn buf_rewind(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn buf_get_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r);
    if pos >= buf_lim(vm, r) {
        return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "buffer underflow"));
    }
    let data = buf_bytes(vm, r);
    vm.set_instance_field(r, "pos", Val::Int((pos + 1) as i32))?;
    Ok(Val::Int(data.get(pos).copied().unwrap_or(0) as i8 as i32))
}
fn buf_get_byte_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    let data = buf_bytes(vm, r);
    Ok(Val::Int(data.get(idx).copied().unwrap_or(0) as i8 as i32))
}
fn buf_get_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = a[1].as_ref();
    let pos = buf_pos(vm, r);
    let data = buf_bytes(vm, r);
    let n = (buf_lim(vm, r) - pos).min(byte_array_data(vm, arr).len());
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..n { if i < v.len() { v[i] = Val::Int(data[pos + i] as i32); } }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_get_bytes_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = a[1].as_ref();
    let off = a[2].as_int().max(0) as usize;
    let len = a[3].as_int().max(0) as usize;
    let pos = buf_pos(vm, r);
    let data = buf_bytes(vm, r);
    let n = (buf_lim(vm, r) - pos).min(len).min(byte_array_data(vm, arr).len().saturating_sub(off));
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..n { if off + i < v.len() { v[off + i] = Val::Int(data[pos + i] as i32); } }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_put_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r);
    if pos >= buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferOverflowException;", "buffer overflow")); }
    set_buf_byte(vm, r, pos, a[1].as_int() as u8)?;
    vm.set_instance_field(r, "pos", Val::Int((pos + 1) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_put_byte_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    set_buf_byte(vm, r, idx, a[2].as_int() as u8)?;
    Ok(Val::Ref(r))
}
fn buf_put_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = a[1].as_ref();
    let data = byte_array_data(vm, arr);
    let pos = buf_pos(vm, r);
    let n = (buf_lim(vm, r) - pos).min(data.len());
    for i in 0..n { set_buf_byte(vm, r, pos + i, data[i])?; }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_put_bytes_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = a[1].as_ref();
    let off = a[2].as_int().max(0) as usize;
    let len = a[3].as_int().max(0) as usize;
    let data = byte_array_data(vm, arr);
    let pos = buf_pos(vm, r);
    let end = (off + len).min(data.len());
    let n = (buf_lim(vm, r) - pos).min(end.saturating_sub(off));
    for i in 0..n { set_buf_byte(vm, r, pos + i, data[off + i])?; }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(Val::Ref(r))
}

fn buf_put_multi(vm: &mut Vm, r: u32, val: &[u8], idx_opt: Option<usize>) -> Result<(), VmError> {
    let pos = idx_opt.unwrap_or_else(|| buf_pos(vm, r));
    for (i, b) in val.iter().enumerate() { set_buf_byte(vm, r, pos + i, *b)?; }
    if idx_opt.is_none() { vm.set_instance_field(r, "pos", Val::Int((pos + val.len()) as i32))?; }
    Ok(())
}
fn buf_get_multi(vm: &Vm, r: u32, len: usize, idx_opt: Option<usize>) -> (Vec<u8>, usize) {
    let pos = idx_opt.unwrap_or_else(|| buf_pos(vm, r));
    let data = buf_bytes(vm, r);
    let mut out = vec![0u8; len];
    for i in 0..len { out[i] = data.get(pos + i).copied().unwrap_or(0); }
    (out, pos)
}

// We avoid macro complexity: implement int/short/long explicitly below.
fn buf_put_int(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    if a.len() >= 2 {
        let v = a[1].as_int() as u32;
        let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
        buf_put_multi(vm, r, &b, None)?; return Ok(Val::Ref(r));
    }
    Ok(Val::Ref(r))
}
fn buf_put_int2(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    let idx = a[1].as_int().max(0) as usize; let v = a[2].as_int() as u32;
    let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
    buf_put_multi(vm, r, &b, Some(idx))?; Ok(Val::Ref(r))
}
fn buf_get_int(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    let pos = buf_pos(vm, r);
    if pos + 4 > buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "buffer underflow")); }
    let (bytes, _) = buf_get_multi(vm, r, 4, Some(pos));
    let arr: [u8; 4] = [bytes[0], bytes[1], bytes[2], bytes[3]];
    let v = if little { u32::from_le_bytes(arr) } else { u32::from_be_bytes(arr) } as i32;
    vm.set_instance_field(r, "pos", Val::Int((pos + 4) as i32))?;
    Ok(Val::Int(v))
}
fn buf_get_int_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    let idx = a[1].as_int().max(0) as usize;
    let (bytes, _) = buf_get_multi(vm, r, 4, Some(idx));
    let arr: [u8; 4] = [bytes[0], bytes[1], bytes[2], bytes[3]];
    let v = if little { u32::from_le_bytes(arr) } else { u32::from_be_bytes(arr) } as i32;
    Ok(Val::Int(v))
}
fn buf_put_short(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    if a.len() >= 2 {
        let v = a[1].as_int() as u16; let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
        buf_put_multi(vm, r, &b, None)?; return Ok(Val::Ref(r));
    }
    Ok(Val::Ref(r))
}
fn buf_put_short2(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let idx = a[1].as_int().max(0) as usize; let v = a[2].as_int() as u16;
    let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
    buf_put_multi(vm, r, &b, Some(idx))?; Ok(Val::Ref(r))
}
fn buf_get_short(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let pos = buf_pos(vm, r);
    if pos + 2 > buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "buffer underflow")); }
    let (bytes, _) = buf_get_multi(vm, r, 2, Some(pos));
    let arr: [u8; 2] = [bytes[0], bytes[1]];
    let v = if little { u16::from_le_bytes(arr) } else { u16::from_be_bytes(arr) } as i16 as i32;
    vm.set_instance_field(r, "pos", Val::Int((pos + 2) as i32))?; Ok(Val::Int(v))
}
fn buf_get_short_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let idx = a[1].as_int().max(0) as usize;
    let (bytes, _) = buf_get_multi(vm, r, 2, Some(idx));
    let arr: [u8; 2] = [bytes[0], bytes[1]];
    let v = if little { u16::from_le_bytes(arr) } else { u16::from_be_bytes(arr) } as i16 as i32;
    Ok(Val::Int(v))
}
fn buf_put_long(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r);
    if a.len() >= 2 {
        let v = a[1].as_long() as u64; let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
        buf_put_multi(vm, r, &b, None)?; return Ok(Val::Ref(r));
    }
    Ok(Val::Ref(r))
}
fn buf_put_long2(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let idx = a[1].as_int().max(0) as usize; let v = a[2].as_long() as u64;
    let b = if little { v.to_le_bytes() } else { v.to_be_bytes() };
    buf_put_multi(vm, r, &b, Some(idx))?; Ok(Val::Ref(r))
}
fn buf_get_long(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let pos = buf_pos(vm, r);
    if pos + 8 > buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "buffer underflow")); }
    let (bytes, _) = buf_get_multi(vm, r, 8, Some(pos));
    let arr: [u8; 8] = [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]];
    let v = if little { u64::from_le_bytes(arr) } else { u64::from_be_bytes(arr) } as i64;
    vm.set_instance_field(r, "pos", Val::Int((pos + 8) as i32))?; Ok(Val::Long(v))
}
fn buf_get_long_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let little = buf_little(vm, r); let idx = a[1].as_int().max(0) as usize;
    let (bytes, _) = buf_get_multi(vm, r, 8, Some(idx));
    let arr: [u8; 8] = [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]];
    let v = if little { u64::from_le_bytes(arr) } else { u64::from_be_bytes(arr) } as i64;
    Ok(Val::Long(v))
}
fn buf_put_float(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec(); a2[1] = Val::Int(a[1].as_float().to_bits() as i32); buf_put_int(vm, &a2)
}
fn buf_put_float2(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec(); a2[2] = Val::Int(a[2].as_float().to_bits() as i32); buf_put_int2(vm, &a2)
}
fn buf_get_float(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_int(vm, a)?.as_int(); Ok(Val::Float(f32::from_bits(v as u32)))
}
fn buf_get_float_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_int_at(vm, a)?.as_int(); Ok(Val::Float(f32::from_bits(v as u32)))
}
fn buf_put_double(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec(); a2[1] = Val::Long(a[1].as_double().to_bits() as i64); buf_put_long(vm, &a2)
}
fn buf_put_double2(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec(); a2[2] = Val::Long(a[2].as_double().to_bits() as i64); buf_put_long2(vm, &a2)
}
fn buf_get_double(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_long(vm, a)?.as_long(); Ok(Val::Double(f64::from_bits(v as u64)))
}
fn buf_get_char(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_short(vm, a)?.as_int() as u16;
    Ok(Val::Int(v as i32))
}
fn buf_get_char_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_short_at(vm, a)?.as_int() as u16;
    Ok(Val::Int(v as i32))
}
fn buf_put_char(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec();
    if a2.len() >= 2 { a2[1] = Val::Int(a2[1].as_int()); }
    buf_put_short(vm, &a2)
}
fn buf_put_char_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let mut a2 = a.to_vec();
    if a2.len() >= 3 { a2[2] = Val::Int(a2[2].as_int()); }
    buf_put_short2(vm, &a2)
}
fn buf_get_double_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = buf_get_long_at(vm, a)?.as_long(); Ok(Val::Double(f64::from_bits(v as u64)))
}
fn buf_array(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "hb") { Ok(Val::Ref(h)) => Ok(Val::Ref(h)), _ => Ok(Val::Ref(0)) }
}
fn buf_array_offset(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn buf_has_array(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn buf_is_direct(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "direct") { Ok(Val::Int(v)) => Ok(Val::Int(if v != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}
fn buf_order_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let little = buf_little(vm, r);
    let f = if little { "LITTLE_ENDIAN" } else { "BIG_ENDIAN" };
    match vm.get_static_field("Ljava/nio/ByteOrder;", f) { Ok(v) => Ok(v), _ => Ok(Val::Ref(0)) }
}
fn buf_order_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arg = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let little_ref = match vm.get_static_field("Ljava/nio/ByteOrder;", "LITTLE_ENDIAN") { Ok(Val::Ref(x)) => x, _ => 0 };
    vm.set_instance_field(r, "little", Val::Int(if arg != 0 && arg == little_ref { 1 } else { 0 }))?;
    Ok(Val::Ref(r))
}
fn buf_duplicate(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_else(|_| String::from("Ljava/nio/ByteBuffer;"));
    let data = buf_bytes(vm, r);
    let nr = alloc_buffer_obj(vm, &cls, data, false)?;
    let hb = vm.get_instance_field(r, "hb")?;
    vm.set_instance_field(nr, "hb", hb)?;
    vm.set_instance_field(nr, "pos", Val::Int(buf_pos(vm, r) as i32))?;
    vm.set_instance_field(nr, "lim", Val::Int(buf_lim(vm, r) as i32))?;
    vm.set_instance_field(nr, "cap", Val::Int(buf_cap(vm, r) as i32))?;
    vm.set_instance_field(nr, "little", Val::Int(if buf_little(vm, r) { 1 } else { 0 }))?;
    Ok(Val::Ref(nr))
}

// ---------------------------------------------------------------------------
// FileChannel / FileLock
// ---------------------------------------------------------------------------

fn ch_pos(vm: &Vm, r: u32) -> i64 { match vm.get_instance_field(r, "pos") { Ok(Val::Long(p)) => p, _ => 0 } }
fn ch_closed(vm: &Vm, r: u32) -> bool { match vm.get_instance_field(r, "closed") { Ok(Val::Int(v)) => v != 0, _ => false } }

fn ch_size(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    Ok(Val::Long(vm.host.fs_len(&p)))
}
fn ch_position_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(ch_pos(vm, a[0].as_ref()))) }
fn ch_position_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let v = a[1].as_long().max(0);
    vm.set_instance_field(r, "pos", Val::Long(v))?;
    Ok(Val::Ref(r))
}
fn ch_write_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let b = a[1].as_int() as u8;
    let path = file_path(vm, r);
    let append = match vm.get_instance_field(r, "append") { Ok(Val::Int(v)) => v != 0, _ => false };
    let np = write_at(vm, &path, ch_pos(vm, r), &[b], append);
    vm.set_instance_field(r, "pos", Val::Long(np))?;
    Ok(Val::Int(1))
}
fn ch_write_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a[1].as_ref();
    let data = byte_array_data(vm, arr);
    let r = a[0].as_ref();
    let (off, len) = if a.len() >= 4 {
        (a[2].as_int().max(0) as usize, a[3].as_int().max(0) as usize)
    } else { (0, data.len()) };
    let end = (off + len).min(data.len());
    let slice = &data[off..end];
    let path = file_path(vm, r);
    let append = match vm.get_instance_field(r, "append") { Ok(Val::Int(v)) => v != 0, _ => false };
    let np = write_at(vm, &path, ch_pos(vm, r), slice, append);
    vm.set_instance_field(r, "pos", Val::Long(np))?;
    Ok(Val::Int(slice.len() as i32))
}
fn ch_read_byte(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let path = file_path(vm, r);
    let pos = ch_pos(vm, r).max(0) as usize;
    let data = read_bytes(vm, &path);
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    vm.set_instance_field(r, "pos", Val::Long((pos + 1) as i64))?;
    Ok(Val::Int(data[pos] as i8 as i32))
}
fn ch_read_bytes(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = a[1].as_ref();
    let (off, len) = if a.len() >= 4 {
        (a[2].as_int().max(0) as usize, a[3].as_int().max(0) as usize)
    } else { (0, byte_array_data(vm, arr).len()) };
    let path = file_path(vm, r);
    let pos = ch_pos(vm, r).max(0) as usize;
    let data = read_bytes(vm, &path);
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    let n = (data.len() - pos).min(len);
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for i in 0..n { if off + i < v.len() { v[off + i] = Val::Int(data[pos + i] as i32); } }
    }
    vm.set_instance_field(r, "pos", Val::Long((pos + n) as i64))?;
    Ok(Val::Int(n as i32))
}
fn make_file_lock(vm: &mut Vm, pos: i64, size: i64) -> Result<u32, VmError> {
    vm.ensure_hierarchy("Ljava/nio/channels/FileLock;")?;
    let r = vm.alloc_obj("Ljava/nio/channels/FileLock;")?;
    vm.set_instance_field(r, "valid", Val::Int(1))?;
    vm.set_instance_field(r, "pos", Val::Long(pos))?;
    vm.set_instance_field(r, "size", Val::Long(size))?;
    Ok(r)
}
fn ch_lock(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let size = vm.host.fs_len(&file_path(vm, r));
    let l = make_file_lock(vm, 0, size)?;
    Ok(Val::Ref(l))
}
fn ch_try_lock(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { ch_lock(vm, a) }
fn ch_map(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let position = a.get(2).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let size = a.get(3).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let path = file_path(vm, r);
    let data = read_bytes(vm, &path);
    let mut out = vec![0u8; size];
    for i in 0..size {
        let src = position + i;
        if src < data.len() { out[i] = data[src]; }
    }
    let mb = alloc_buffer_obj(vm, "Ljava/nio/MappedByteBuffer;", out, false)?;
    Ok(Val::Ref(mb))
}
fn ch_force(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn ch_transfer_from(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    // transferFrom(ReadableByteChannel src, long position, long count)
    let dst = a[0].as_ref();
    let src = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let position = a.get(2).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let count = a.get(3).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    if src == 0 { return Ok(Val::Long(0)); }
    let src_path = file_path(vm, src);
    let src_data = read_bytes(vm, &src_path);
    let src_pos = ch_pos(vm, src).max(0) as usize;
    let avail = src_data.len().saturating_sub(src_pos);
    let n = avail.min(count);
    if n == 0 { return Ok(Val::Long(0)); }
    let dst_path = file_path(vm, dst);
    let append = match vm.get_instance_field(dst, "append") { Ok(Val::Int(v)) => v != 0, _ => false };
    let slice = &src_data[src_pos..src_pos + n];
    let np = write_at(vm, &dst_path, position as i64, slice, append);
    vm.set_instance_field(dst, "pos", Val::Long(np))?;
    vm.set_instance_field(src, "pos", Val::Long((src_pos + n) as i64))?;
    Ok(Val::Long(n as i64))
}
fn ch_close(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let _ = vm.set_instance_field(r, "closed", Val::Int(1));
    Ok(Val::Int(0))
}
fn ch_is_open(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if ch_closed(vm, a[0].as_ref()) { 0 } else { 1 })) }

fn lock_valid(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "valid") { Ok(Val::Int(v)) => Ok(Val::Int(if v != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}
fn lock_release(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let _ = vm.set_instance_field(r, "valid", Val::Int(0));
    Ok(Val::Int(0))
}
fn lock_pos(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "pos") { Ok(Val::Long(p)) => Ok(Val::Long(p)), _ => Ok(Val::Long(0)) }
}
fn lock_size(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "size") { Ok(Val::Long(p)) => Ok(Val::Long(p)), _ => Ok(Val::Long(0)) }
}

// ---------------------------------------------------------------------------
// SQLite (Kotlin framework natives)
// ---------------------------------------------------------------------------

fn arg_to_sql(vm: &Vm, v: Val) -> SqlArg {
    match v {
        Val::Int(x) => SqlArg::Int(x as i64),
        Val::Long(x) => SqlArg::Int(x),
        Val::Float(x) => SqlArg::Float(x as f64),
        Val::Double(x) => SqlArg::Float(x),
        Val::Ref(r) => {
            if r == 0 { return SqlArg::Null; }
            if let Some(s) = vm.str_of(r) { return SqlArg::Text(String::from(s)); }
            let cls = vm.class_of(r).unwrap_or("");
            match cls {
                "Ljava/lang/Integer;" => match vm.get_instance_field(r, "value") { Ok(Val::Int(x)) => SqlArg::Int(x as i64), _ => SqlArg::Int(0) },
                "Ljava/lang/Long;" => match vm.get_instance_field(r, "value") { Ok(Val::Long(x)) => SqlArg::Int(x), _ => SqlArg::Int(0) },
                "Ljava/lang/Double;" => match vm.get_instance_field(r, "value") { Ok(Val::Double(x)) => SqlArg::Float(x), _ => SqlArg::Float(0.0) },
                "Ljava/lang/Float;" => match vm.get_instance_field(r, "value") { Ok(Val::Float(x)) => SqlArg::Float(x as f64), _ => SqlArg::Float(0.0) },
                "Ljava/lang/Boolean;" => match vm.get_instance_field(r, "value") { Ok(Val::Int(x)) => SqlArg::Int(if x != 0 { 1 } else { 0 }), _ => SqlArg::Int(0) },
                "Ljava/lang/Short;" | "Ljava/lang/Byte;" => match vm.get_instance_field(r, "value") { Ok(Val::Int(x)) => SqlArg::Int(x as i64), _ => SqlArg::Int(0) },
                _ => {
                    if cls.starts_with("[B") { SqlArg::Blob(byte_array_data(vm, r)) }
                    else if cls == "[Ljava/lang/Object;" {
                        // Kotlin Array<Any?> also has descriptor [Ljava/lang/Object;
                        SqlArg::Null
                    } else {
                        // last resort: toString()
                        SqlArg::Text(String::from(""))
                    }
                }
            }
        }
    }
}

fn collect_sql_args(vm: &Vm, arr: u32) -> Vec<SqlArg> {
    if arr == 0 { return Vec::new(); }
    let vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    vals.iter().map(|v| arg_to_sql(vm, *v)).collect()
}

fn sqlval_to_val(vm: &mut Vm, v: &SqlVal) -> Result<Val, VmError> {
    match v {
        SqlVal::Null => Ok(Val::Ref(0)),
        SqlVal::Int(x) => {
            let r = vm.alloc_obj("Ljava/lang/Long;")?;
            vm.set_instance_field(r, "value", Val::Long(*x))?;
            Ok(Val::Ref(r))
        }
        SqlVal::Float(x) => {
            let r = vm.alloc_obj("Ljava/lang/Double;")?;
            vm.set_instance_field(r, "value", Val::Double(*x))?;
            Ok(Val::Ref(r))
        }
        SqlVal::Text(s) => { let r = vm.alloc_string(s); Ok(Val::Ref(r)) }
        SqlVal::Blob(b) => { let a = alloc_byte_array(vm, b)?; Ok(Val::Ref(a)) }
    }
}

fn sqlite_open_fn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let path = val_string(vm, a.get(0).copied().unwrap_or(Val::Ref(0)));
    let h = vm.host.sqlite_open(&path);
    if h == 0 {
        return Err(throw_sqlite(vm, &format!("unable to open database file: {}", path)));
    }
    Ok(Val::Long(h))
}
fn sqlite_close_fn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    vm.host.sqlite_close(h);
    Ok(Val::Int(0))
}
fn sqlite_exec_fn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let sql = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    let args = collect_sql_args(vm, a.get(2).map(|v| v.as_ref()).unwrap_or(0));
    match vm.host.sqlite_exec(h, &sql, &args) {
        Ok(r) => Ok(Val::Long(r.changes)),
        Err(e) => Err(throw_sqlite(vm, &e)),
    }
}
fn sqlite_last_rowid_fn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let sql = "PRAGMA last_insert_rowid";
    // Host exposes last_insert_rowid through exec result; use query on sqlite_sequence-independent pragma.
    match vm.host.sqlite_query(h, "SELECT last_insert_rowid()", &[]) {
        Ok(r) => {
            let v = r.rows.get(0).and_then(|row| row.get(0)).map(|c| match c { SqlVal::Int(x) => *x, SqlVal::Float(x) => *x as i64, _ => 0 }).unwrap_or(0);
            let _ = sql;
            Ok(Val::Long(v))
        }
        Err(_) => Ok(Val::Long(0)),
    }
}
fn sqlite_query_fn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let sql = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    let args = collect_sql_args(vm, a.get(2).map(|v| v.as_ref()).unwrap_or(0));
    let res: SqlResult = match vm.host.sqlite_query(h, &sql, &args) {
        Ok(r) => r,
        Err(e) => return Err(throw_sqlite(vm, &e)),
    };
    let ncols = res.columns.len();
    let outer = vm.alloc_array("[Ljava/lang/Object;", res.rows.len() + 1, Val::Ref(0))?;
    let cols = vm.alloc_array("[Ljava/lang/String;", ncols, Val::Ref(0))?;
    for (i, c) in res.columns.iter().enumerate() {
        let s = vm.alloc_string(c);
        if let ObjData::Array(ref mut v) = vm.obj_mut(cols)?.data { v[i] = Val::Ref(s); }
    }
    if let ObjData::Array(ref mut v) = vm.obj_mut(outer)?.data { v[0] = Val::Ref(cols); }
    for (ri, row) in res.rows.iter().enumerate() {
        let ra = vm.alloc_array("[Ljava/lang/Object;", ncols, Val::Ref(0))?;
        for (ci, cell) in row.iter().enumerate() {
            let v = sqlval_to_val(vm, cell)?;
            if let ObjData::Array(ref mut a2) = vm.obj_mut(ra)?.data { if ci < a2.len() { a2[ci] = v; } }
        }
        if let ObjData::Array(ref mut v) = vm.obj_mut(outer)?.data { v[ri + 1] = Val::Ref(ra); }
    }
    Ok(Val::Ref(outer))
}

fn sqlite_user_version(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    match vm.host.sqlite_query(h, "PRAGMA user_version", &[]) {
        Ok(r) => {
            let v = r.rows.get(0).and_then(|row| row.get(0)).map(|c| match c { SqlVal::Int(x) => *x, SqlVal::Float(x) => *x as i64, _ => 0 }).unwrap_or(0);
            Ok(Val::Int(v as i32))
        }
        Err(_) => Ok(Val::Int(0)),
    }
}
fn sqlite_set_user_version(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let h = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let v = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let sql = format!("PRAGMA user_version = {}", v);
    match vm.host.sqlite_exec(h, &sql, &[]) { Ok(_) => Ok(Val::Int(0)), Err(e) => Err(throw_sqlite(vm, &e)) }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register(vm: &mut Vm) {
    // Override java.io.File stubs with host-backed implementations.
    vm.reg_class("Ljava/io/File;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/io/File;", "exists", "()Z", ACC_PUBLIC, file_exists);
    vm.reg_method("Ljava/io/File;", "isFile", "()Z", ACC_PUBLIC, file_is_file);
    vm.reg_method("Ljava/io/File;", "isDirectory", "()Z", ACC_PUBLIC, file_is_dir);
    vm.reg_method("Ljava/io/File;", "canRead", "()Z", ACC_PUBLIC, file_can_read);
    vm.reg_method("Ljava/io/File;", "canWrite", "()Z", ACC_PUBLIC, file_can_write);
    vm.reg_method("Ljava/io/File;", "length", "()J", ACC_PUBLIC, file_length);
    vm.reg_method("Ljava/io/File;", "lastModified", "()J", ACC_PUBLIC, file_last_modified);
    vm.reg_method("Ljava/io/File;", "mkdir", "()Z", ACC_PUBLIC, file_mkdir);
    vm.reg_method("Ljava/io/File;", "mkdirs", "()Z", ACC_PUBLIC, file_mkdirs);
    vm.reg_method("Ljava/io/File;", "delete", "()Z", ACC_PUBLIC, file_delete);
    vm.reg_method("Ljava/io/File;", "createNewFile", "()Z", ACC_PUBLIC, file_create_new);
    vm.reg_method("Ljava/io/File;", "listFiles", "()[Ljava/io/File;", ACC_PUBLIC, file_list_files);
    vm.reg_method("Ljava/io/File;", "toPath", "()Ljava/nio/file/Path;", ACC_PUBLIC, file_to_path);
    vm.reg_method("Ljava/io/File;", "toURI", "()Ljava/net/URI;", ACC_PUBLIC, file_to_uri);
    vm.reg_method("Ljava/io/File;", "listFiles", "(Ljava/io/FilenameFilter;)[Ljava/io/File;", ACC_PUBLIC, file_list_files_filter);
    vm.reg_method("Ljava/io/File;", "listFiles", "(Ljava/io/FileFilter;)[Ljava/io/File;", ACC_PUBLIC, file_list_files_ffilter);
    vm.reg_method("Ljava/io/File;", "list", "(Ljava/io/FilenameFilter;)[Ljava/lang/String;", ACC_PUBLIC, file_list_filter);
    vm.reg_method("Ljava/io/File;", "list", "()[Ljava/lang/String;", ACC_PUBLIC, file_list);
    vm.reg_method("Ljava/io/File;", "getParentFile", "()Ljava/io/File;", ACC_PUBLIC, file_get_parent_file);
    vm.reg_method("Ljava/io/File;", "getAbsoluteFile", "()Ljava/io/File;", ACC_PUBLIC, file_get_absolute_file);
    vm.reg_method("Ljava/io/File;", "getCanonicalFile", "()Ljava/io/File;", ACC_PUBLIC, file_get_absolute_file);
    vm.reg_method("Ljava/io/File;", "isAbsolute", "()Z", ACC_PUBLIC, file_is_absolute);
    vm.reg_method("Ljava/io/File;", "renameTo", "(Ljava/io/File;)Z", ACC_PUBLIC, file_rename_to);
    vm.reg_method("Ljava/io/File;", "deleteOnExit", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/io/File;", "toURI", "()Ljava/net/URI;", ACC_PUBLIC, file_to_uri);
    vm.reg_method("Ljava/io/File;", "getFreeSpace", "()J", ACC_PUBLIC, file_usable_space);
    vm.reg_method("Ljava/io/File;", "getUsableSpace", "()J", ACC_PUBLIC, file_usable_space);
    vm.reg_method("Ljava/io/File;", "getTotalSpace", "()J", ACC_PUBLIC, file_usable_space);
    vm.reg_method("Ljava/io/File;", "createTempFile", "(Ljava/lang/String;Ljava/lang/String;)Ljava/io/File;", ACC_PUBLIC | ACC_STATIC, file_create_temp);
    vm.reg_method("Ljava/io/File;", "createTempFile", "(Ljava/lang/String;Ljava/lang/String;Ljava/io/File;)Ljava/io/File;", ACC_PUBLIC | ACC_STATIC, file_create_temp);
    vm.reg_static_field("Ljava/io/File;", "separatorChar", "C");
    vm.reg_static_field("Ljava/io/File;", "separator", "Ljava/lang/String;");
    vm.reg_static_field("Ljava/io/File;", "pathSeparatorChar", "C");
    vm.reg_static_field("Ljava/io/File;", "pathSeparator", "Ljava/lang/String;");
    let _ = vm.set_static_field("Ljava/io/File;", "separatorChar", Val::Int('/' as i32));
    let _ = vm.set_static_field("Ljava/io/File;", "pathSeparatorChar", Val::Int(':' as i32));
    let sep = vm.alloc_string("/");
    let _ = vm.set_static_field("Ljava/io/File;", "separator", Val::Ref(sep));
    let psep = vm.alloc_string(":");
    let _ = vm.set_static_field("Ljava/io/File;", "pathSeparator", Val::Ref(psep));

    // FileDescriptor
    vm.reg_class("Ljava/io/FileDescriptor;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/FileDescriptor;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/io/FileDescriptor;", "valid", "()Z", ACC_PUBLIC, fd_valid);
    vm.reg_method("Ljava/io/FileDescriptor;", "sync", "()V", ACC_PUBLIC, noop);
    vm.reg_static_field("Ljava/io/FileDescriptor;", "in", "Ljava/io/FileDescriptor;");
    vm.reg_static_field("Ljava/io/FileDescriptor;", "out", "Ljava/io/FileDescriptor;");
    vm.reg_static_field("Ljava/io/FileDescriptor;", "err", "Ljava/io/FileDescriptor;");
    for f in ["in", "out", "err"] {
        let o = vm.alloc_obj("Ljava/io/FileDescriptor;").unwrap_or(0);
        let _ = vm.set_static_field("Ljava/io/FileDescriptor;", f, Val::Ref(o));
    }

    // FileOutputStream
    vm.reg_class("Ljava/io/FileOutputStream;", Some("Ljava/io/OutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "path", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "pos", "J");
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "append", "Z");
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "closed", "Z");
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "channel", "Ljava/nio/channels/FileChannel;");
    vm.reg_method("Ljava/io/FileOutputStream;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, fos_init_str);
    vm.reg_method("Ljava/io/FileOutputStream;", "<init>", "(Ljava/lang/String;Z)V", ACC_PUBLIC, fos_init_str_bool);
    vm.reg_method("Ljava/io/FileOutputStream;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, fos_init_file);
    vm.reg_method("Ljava/io/FileOutputStream;", "<init>", "(Ljava/io/File;Z)V", ACC_PUBLIC, fos_init_file_bool);
    vm.reg_method("Ljava/io/FileOutputStream;", "<init>", "(Ljava/io/FileDescriptor;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/io/FileOutputStream;", "write", "(I)V", ACC_PUBLIC, fos_write_byte);
    vm.reg_method("Ljava/io/FileOutputStream;", "write", "([B)V", ACC_PUBLIC, fos_write_bytes);
    vm.reg_method("Ljava/io/FileOutputStream;", "write", "([BII)V", ACC_PUBLIC, fos_write_range);
    vm.reg_method("Ljava/io/FileOutputStream;", "flush", "()V", ACC_PUBLIC, fos_flush);
    vm.reg_method("Ljava/io/FileOutputStream;", "close", "()V", ACC_PUBLIC, fos_close);
    vm.reg_method("Ljava/io/FileOutputStream;", "getChannel", "()Ljava/nio/channels/FileChannel;", ACC_PUBLIC, fos_get_channel);
    vm.reg_inst_field("Ljava/io/FileOutputStream;", "fd", "Ljava/io/FileDescriptor;");
    vm.reg_method("Ljava/io/FileOutputStream;", "getFD", "()Ljava/io/FileDescriptor;", ACC_PUBLIC, stream_get_fd);

    // FileInputStream
    vm.reg_class("Ljava/io/FileInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/FileInputStream;", "path", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/FileInputStream;", "pos", "J");
    vm.reg_inst_field("Ljava/io/FileInputStream;", "closed", "Z");
    vm.reg_inst_field("Ljava/io/FileInputStream;", "channel", "Ljava/nio/channels/FileChannel;");
    vm.reg_inst_field("Ljava/io/FileInputStream;", "fcid", "I");
    vm.reg_method("Ljava/io/FileInputStream;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, fis_init_str);
    vm.reg_method("Ljava/io/FileInputStream;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, fis_init_file);
    vm.reg_method("Ljava/io/FileInputStream;", "<init>", "(Ljava/io/FileDescriptor;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/io/FileInputStream;", "read", "()I", ACC_PUBLIC, fis_read_byte);
    vm.reg_method("Ljava/io/FileInputStream;", "read", "([B)I", ACC_PUBLIC, fis_read_bytes);
    vm.reg_method("Ljava/io/FileInputStream;", "read", "([BII)I", ACC_PUBLIC, fis_read_range);
    vm.reg_method("Ljava/io/FileInputStream;", "skip", "(J)J", ACC_PUBLIC, fis_skip);
    vm.reg_method("Ljava/io/FileInputStream;", "available", "()I", ACC_PUBLIC, fis_available);
    vm.reg_method("Ljava/io/FileInputStream;", "close", "()V", ACC_PUBLIC, fos_close);
    vm.reg_method("Ljava/io/FileInputStream;", "getChannel", "()Ljava/nio/channels/FileChannel;", ACC_PUBLIC, fis_get_channel);
    vm.reg_inst_field("Ljava/io/FileInputStream;", "fd", "Ljava/io/FileDescriptor;");
    vm.reg_method("Ljava/io/FileInputStream;", "getFD", "()Ljava/io/FileDescriptor;", ACC_PUBLIC, stream_get_fd);

    // RandomAccessFile
    vm.reg_class("Ljava/io/RandomAccessFile;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;", "Ljava/io/DataOutput;", "Ljava/io/DataInput;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/RandomAccessFile;", "path", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/RandomAccessFile;", "pos", "J");
    vm.reg_inst_field("Ljava/io/RandomAccessFile;", "closed", "Z");
    vm.reg_inst_field("Ljava/io/RandomAccessFile;", "channel", "Ljava/nio/channels/FileChannel;");
    vm.reg_inst_field("Ljava/io/RandomAccessFile;", "mode", "Ljava/lang/String;");
    vm.reg_method("Ljava/io/RandomAccessFile;", "<init>", "(Ljava/io/File;Ljava/lang/String;)V", ACC_PUBLIC, raf_init);
    vm.reg_method("Ljava/io/RandomAccessFile;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, raf_init);
    vm.reg_method("Ljava/io/RandomAccessFile;", "length", "()J", ACC_PUBLIC, raf_length);
    vm.reg_method("Ljava/io/RandomAccessFile;", "seek", "(J)V", ACC_PUBLIC, raf_seek);
    vm.reg_method("Ljava/io/RandomAccessFile;", "getFilePointer", "()J", ACC_PUBLIC, raf_get_pointer);
    vm.reg_method("Ljava/io/RandomAccessFile;", "setLength", "(J)V", ACC_PUBLIC, raf_set_length);
    vm.reg_method("Ljava/io/RandomAccessFile;", "read", "()I", ACC_PUBLIC, fis_read_byte);
    vm.reg_method("Ljava/io/RandomAccessFile;", "read", "([B)I", ACC_PUBLIC, fis_read_bytes);
    vm.reg_method("Ljava/io/RandomAccessFile;", "read", "([BII)I", ACC_PUBLIC, fis_read_range);
    vm.reg_method("Ljava/io/RandomAccessFile;", "write", "(I)V", ACC_PUBLIC, fos_write_byte);
    vm.reg_method("Ljava/io/RandomAccessFile;", "write", "([B)V", ACC_PUBLIC, fos_write_bytes);
    vm.reg_method("Ljava/io/RandomAccessFile;", "write", "([BII)V", ACC_PUBLIC, fos_write_range);
    vm.reg_method("Ljava/io/RandomAccessFile;", "close", "()V", ACC_PUBLIC, fos_close);
    vm.reg_method("Ljava/io/RandomAccessFile;", "getChannel", "()Ljava/nio/channels/FileChannel;", ACC_PUBLIC, raf_get_channel);
    vm.reg_method("Ljava/io/RandomAccessFile;", "readLine", "()Ljava/lang/String;", ACC_PUBLIC, raf_read_line);
    vm.reg_method("Ljava/io/RandomAccessFile;", "readFully", "([B)V", ACC_PUBLIC, fis_read_fully);
    vm.reg_method("Ljava/io/RandomAccessFile;", "readFully", "([BII)V", ACC_PUBLIC, fis_read_fully_range);

    // ByteOrder
    vm.reg_class("Ljava/nio/ByteOrder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_static_field("Ljava/nio/ByteOrder;", "BIG_ENDIAN", "Ljava/nio/ByteOrder;");
    vm.reg_static_field("Ljava/nio/ByteOrder;", "LITTLE_ENDIAN", "Ljava/nio/ByteOrder;");
    let be = vm.alloc_obj("Ljava/nio/ByteOrder;").unwrap_or(0);
    let le = vm.alloc_obj("Ljava/nio/ByteOrder;").unwrap_or(0);
    let _ = vm.set_static_field("Ljava/nio/ByteOrder;", "BIG_ENDIAN", Val::Ref(be));
    let _ = vm.set_static_field("Ljava/nio/ByteOrder;", "LITTLE_ENDIAN", Val::Ref(le));
    vm.reg_method("Ljava/nio/ByteOrder;", "nativeOrder", "()Ljava/nio/ByteOrder;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        vm.get_static_field("Ljava/nio/ByteOrder;", "LITTLE_ENDIAN")
    });

    // ByteBuffer + MappedByteBuffer
    vm.reg_class("Ljava/nio/Buffer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/Buffer;", "position", "()I", ACC_PUBLIC, buf_position_get);
    vm.reg_method("Ljava/nio/Buffer;", "position", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_position_set);
    vm.reg_method("Ljava/nio/Buffer;", "limit", "()I", ACC_PUBLIC, buf_limit_get);
    vm.reg_method("Ljava/nio/Buffer;", "limit", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_limit_set);
    vm.reg_method("Ljava/nio/Buffer;", "capacity", "()I", ACC_PUBLIC, buf_capacity);
    vm.reg_method("Ljava/nio/Buffer;", "remaining", "()I", ACC_PUBLIC, buf_remaining);
    vm.reg_method("Ljava/nio/Buffer;", "hasRemaining", "()Z", ACC_PUBLIC, buf_has_remaining);
    vm.reg_method("Ljava/nio/Buffer;", "flip", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_flip);
    vm.reg_method("Ljava/nio/Buffer;", "clear", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_clear);
    vm.reg_method("Ljava/nio/Buffer;", "rewind", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_rewind);
    vm.reg_class("Ljava/nio/ByteBuffer;", Some("Ljava/nio/Buffer;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "hb", "[B");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "pos", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "lim", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "cap", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "mark", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "little", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "direct", "I");
    vm.reg_inst_field("Ljava/nio/ByteBuffer;", "addr", "J");
    vm.reg_class("Ljava/nio/MappedByteBuffer;", Some("Ljava/nio/ByteBuffer;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    for cls in ["Ljava/nio/ByteBuffer;", "Ljava/nio/MappedByteBuffer;"] {
        vm.reg_method(cls, "wrap", "([B)Ljava/nio/ByteBuffer;", ACC_PUBLIC | ACC_STATIC, wrap_buf);
        vm.reg_method(cls, "wrap", "([BII)Ljava/nio/ByteBuffer;", ACC_PUBLIC | ACC_STATIC, wrap_buf);
        vm.reg_method(cls, "allocate", "(I)Ljava/nio/ByteBuffer;", ACC_PUBLIC | ACC_STATIC, wrap_alloc);
        vm.reg_method(cls, "allocateDirect", "(I)Ljava/nio/ByteBuffer;", ACC_PUBLIC | ACC_STATIC, wrap_alloc_direct);
        vm.reg_method(cls, "position", "()I", ACC_PUBLIC, buf_position_get);
        vm.reg_method(cls, "position", "(I)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_position_set);
        vm.reg_method(cls, "position", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_position_set);
        vm.reg_method(cls, "limit", "()I", ACC_PUBLIC, buf_limit_get);
        vm.reg_method(cls, "limit", "(I)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_limit_set);
        vm.reg_method(cls, "limit", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_limit_set);
        vm.reg_method(cls, "capacity", "()I", ACC_PUBLIC, buf_capacity);
        vm.reg_method(cls, "remaining", "()I", ACC_PUBLIC, buf_remaining);
        vm.reg_method(cls, "hasRemaining", "()Z", ACC_PUBLIC, buf_has_remaining);
        vm.reg_method(cls, "flip", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_flip);
        vm.reg_method(cls, "flip", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_flip);
        vm.reg_method(cls, "compact", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_compact);
        vm.reg_method(cls, "clear", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_clear);
        vm.reg_method(cls, "clear", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_clear);
        vm.reg_method(cls, "rewind", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_rewind);
        vm.reg_method(cls, "rewind", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_rewind);
        vm.reg_method(cls, "get", "()B", ACC_PUBLIC, buf_get_byte);
        vm.reg_method(cls, "get", "(I)B", ACC_PUBLIC, buf_get_byte_at);
        vm.reg_method(cls, "get", "([B)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_get_bytes);
        vm.reg_method(cls, "get", "([BII)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_get_bytes_range);
        vm.reg_method(cls, "put", "(B)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_byte);
        vm.reg_method(cls, "put", "(IB)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_byte_at);
        vm.reg_method(cls, "put", "([B)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_bytes);
        vm.reg_method(cls, "put", "([BII)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_bytes_range);
        vm.reg_method(cls, "putInt", "(I)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_int);
        vm.reg_method(cls, "putInt", "(II)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_int2);
        vm.reg_method(cls, "getInt", "()I", ACC_PUBLIC, buf_get_int);
        vm.reg_method(cls, "getInt", "(I)I", ACC_PUBLIC, buf_get_int_at);
        vm.reg_method(cls, "putShort", "(S)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_short);
        vm.reg_method(cls, "putShort", "(IS)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_short2);
        vm.reg_method(cls, "getShort", "()S", ACC_PUBLIC, buf_get_short);
        vm.reg_method(cls, "getShort", "(I)S", ACC_PUBLIC, buf_get_short_at);
        vm.reg_method(cls, "getChar", "()C", ACC_PUBLIC, buf_get_char);
        vm.reg_method(cls, "getChar", "(I)C", ACC_PUBLIC, buf_get_char_at);
        vm.reg_method(cls, "putChar", "(C)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_char);
        vm.reg_method(cls, "putChar", "(IC)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_char_at);
        vm.reg_method(cls, "putLong", "(J)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_long);
        vm.reg_method(cls, "putLong", "(IJ)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_long2);
        vm.reg_method(cls, "getLong", "()J", ACC_PUBLIC, buf_get_long);
        vm.reg_method(cls, "getLong", "(I)J", ACC_PUBLIC, buf_get_long_at);
        vm.reg_method(cls, "putFloat", "(F)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_float);
        vm.reg_method(cls, "putFloat", "(IF)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_float2);
        vm.reg_method(cls, "getFloat", "()F", ACC_PUBLIC, buf_get_float);
        vm.reg_method(cls, "getFloat", "(I)F", ACC_PUBLIC, buf_get_float_at);
        vm.reg_method(cls, "putDouble", "(D)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_double);
        vm.reg_method(cls, "putDouble", "(ID)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_put_double2);
        vm.reg_method(cls, "getDouble", "()D", ACC_PUBLIC, buf_get_double);
        vm.reg_method(cls, "getDouble", "(I)D", ACC_PUBLIC, buf_get_double_at);
        vm.reg_method(cls, "array", "()[B", ACC_PUBLIC, buf_array);
        vm.reg_method(cls, "arrayOffset", "()I", ACC_PUBLIC, buf_array_offset);
        vm.reg_method(cls, "hasArray", "()Z", ACC_PUBLIC, buf_has_array);
        vm.reg_method(cls, "isDirect", "()Z", ACC_PUBLIC, buf_is_direct);
        vm.reg_method(cls, "order", "()Ljava/nio/ByteOrder;", ACC_PUBLIC, buf_order_get);
        vm.reg_method(cls, "order", "(Ljava/nio/ByteOrder;)Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_order_set);
        vm.reg_method(cls, "duplicate", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_duplicate);
        vm.reg_method(cls, "slice", "()Ljava/nio/ByteBuffer;", ACC_PUBLIC, buf_duplicate);
        vm.reg_method(cls, "asIntBuffer", "()Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_as_int);
        vm.reg_method(cls, "asShortBuffer", "()Ljava/nio/ShortBuffer;", ACC_PUBLIC, buf_as_short);
        vm.reg_method(cls, "asLongBuffer", "()Ljava/nio/LongBuffer;", ACC_PUBLIC, buf_as_long);
        vm.reg_method(cls, "asFloatBuffer", "()Ljava/nio/FloatBuffer;", ACC_PUBLIC, buf_as_float);
        vm.reg_method(cls, "asDoubleBuffer", "()Ljava/nio/DoubleBuffer;", ACC_PUBLIC, buf_as_double);
    }
    vm.reg_method("Ljava/nio/MappedByteBuffer;", "force", "()Ljava/nio/MappedByteBuffer;", ACC_PUBLIC, nullref);
    vm.reg_method("Ljava/nio/MappedByteBuffer;", "load", "()Ljava/nio/MappedByteBuffer;", ACC_PUBLIC, nullref);
    vm.reg_method("Ljava/nio/MappedByteBuffer;", "isLoaded", "()Z", ACC_PUBLIC, false2);
    vm.reg_method("Ljava/nio/MappedByteBuffer;", "force", "(I)Ljava/nio/MappedByteBuffer;", ACC_PUBLIC, nullref);

    // Typed buffer views (share the ByteBuffer's backing byte array).
    for (cls, esz) in [("Ljava/nio/IntBuffer;", 4i32), ("Ljava/nio/ShortBuffer;", 2), ("Ljava/nio/LongBuffer;", 8), ("Ljava/nio/FloatBuffer;", 4), ("Ljava/nio/DoubleBuffer;", 8)] {
        vm.reg_class(cls, Some("Ljava/nio/Buffer;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
        vm.reg_inst_field(cls, "hb", "[B");
        vm.reg_inst_field(cls, "off", "I");
        vm.reg_inst_field(cls, "pos", "I");
        vm.reg_inst_field(cls, "lim", "I");
        vm.reg_inst_field(cls, "cap", "I");
        vm.reg_inst_field(cls, "little", "I");
        let ret = alloc::format!("(){}", cls);
        vm.reg_method(cls, "position", "()I", ACC_PUBLIC, buf_position_get);
        vm.reg_method(cls, "position", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_position_set);
        vm.reg_method(cls, "limit", "()I", ACC_PUBLIC, buf_limit_get);
        vm.reg_method(cls, "limit", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, buf_limit_set);
        vm.reg_method(cls, "capacity", "()I", ACC_PUBLIC, buf_capacity);
        vm.reg_method(cls, "remaining", "()I", ACC_PUBLIC, buf_remaining);
        vm.reg_method(cls, "hasRemaining", "()Z", ACC_PUBLIC, buf_has_remaining);
        vm.reg_method(cls, "flip", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_flip);
        vm.reg_method(cls, "clear", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_clear);
        vm.reg_method(cls, "rewind", "()Ljava/nio/Buffer;", ACC_PUBLIC, buf_rewind);
        vm.reg_method(cls, "rewind", &ret, ACC_PUBLIC, buf_rewind);
        vm.reg_method(cls, "flip", &ret, ACC_PUBLIC, buf_flip);
        vm.reg_method(cls, "clear", &ret, ACC_PUBLIC, buf_clear);
        vm.reg_method(cls, "order", "()Ljava/nio/ByteOrder;", ACC_PUBLIC, buf_order_get);
        vm.reg_method(cls, "order", "(Ljava/nio/ByteOrder;)Ljava/nio/Buffer;", ACC_PUBLIC, buf_order_set);
        vm.reg_method(cls, "array", "()[B", ACC_PUBLIC, buf_array);
        vm.reg_method(cls, "arrayOffset", "()I", ACC_PUBLIC, buf_array_offset);
        vm.reg_method(cls, "hasArray", "()Z", ACC_PUBLIC, buf_has_array);
        vm.reg_method(cls, "slice", &ret, ACC_PUBLIC, buf_typed_duplicate);
        vm.reg_method(cls, "duplicate", &ret, ACC_PUBLIC, buf_typed_duplicate);
        vm.reg_method(cls, "get", "()I", ACC_PUBLIC, buf_typed_get);
        vm.reg_method(cls, "get", "(I)I", ACC_PUBLIC, buf_typed_get_at);
        vm.reg_method(cls, "put", "(I)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_put);
        vm.reg_method(cls, "put", "(II)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_put_at);
        vm.reg_method(cls, "get", "([I)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_get_arr);
        vm.reg_method(cls, "get", "([III)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_get_arr_range);
        vm.reg_method(cls, "put", "([I)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_put_arr);
        vm.reg_method(cls, "put", "([III)Ljava/nio/IntBuffer;", ACC_PUBLIC, buf_typed_put_arr_range);
        let _ = esz;
    }

    // channels
    vm.reg_class("Ljava/nio/channels/Channel;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/ReadableByteChannel;", Some("Ljava/lang/Object;"), &["Ljava/nio/channels/Channel;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/WritableByteChannel;", Some("Ljava/lang/Object;"), &["Ljava/nio/channels/Channel;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/ByteChannel;", Some("Ljava/lang/Object;"), &["Ljava/nio/channels/ReadableByteChannel;", "Ljava/nio/channels/WritableByteChannel;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/spi/AbstractInterruptibleChannel;", Some("Ljava/lang/Object;"), &["Ljava/nio/channels/Channel;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/channels/spi/AbstractInterruptibleChannel;", "closed", "Z");
    vm.reg_method("Ljava/nio/channels/spi/AbstractInterruptibleChannel;", "close", "()V", ACC_PUBLIC, ch_close);
    vm.reg_method("Ljava/nio/channels/spi/AbstractInterruptibleChannel;", "isOpen", "()Z", ACC_PUBLIC, ch_is_open);
    vm.reg_class("Ljava/nio/channels/FileChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &["Ljava/nio/channels/ReadableByteChannel;", "Ljava/nio/channels/WritableByteChannel;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/channels/FileChannel;", "path", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/nio/channels/FileChannel;", "pos", "J");
    vm.reg_inst_field("Ljava/nio/channels/FileChannel;", "append", "Z");
    vm.reg_inst_field("Ljava/nio/channels/FileChannel;", "readOnly", "Z");
    vm.reg_method("Ljava/nio/channels/FileChannel;", "size", "()J", ACC_PUBLIC, ch_size);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "position", "()J", ACC_PUBLIC, ch_position_get);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "position", "(J)Ljava/nio/channels/FileChannel;", ACC_PUBLIC, ch_position_set);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "read", "()I", ACC_PUBLIC, ch_read_byte);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "read", "([B)I", ACC_PUBLIC, ch_read_bytes);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "read", "([BII)I", ACC_PUBLIC, ch_read_bytes);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "write", "(I)I", ACC_PUBLIC, ch_write_byte);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "write", "([B)I", ACC_PUBLIC, ch_write_bytes);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "write", "([BII)I", ACC_PUBLIC, ch_write_bytes);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "lock", "()Ljava/nio/channels/FileLock;", ACC_PUBLIC, ch_lock);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "lock", "(JJZ)Ljava/nio/channels/FileLock;", ACC_PUBLIC, ch_lock);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "tryLock", "()Ljava/nio/channels/FileLock;", ACC_PUBLIC, ch_try_lock);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "tryLock", "(JJZ)Ljava/nio/channels/FileLock;", ACC_PUBLIC, ch_try_lock);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "map", "(Ljava/nio/channels/FileChannel$MapMode;JJ)Ljava/nio/MappedByteBuffer;", ACC_PUBLIC, ch_map);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "force", "(Z)V", ACC_PUBLIC, ch_force);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "transferFrom", "(Ljava/nio/channels/ReadableByteChannel;JJ)J", ACC_PUBLIC, ch_transfer_from);
    vm.reg_method("Ljava/nio/channels/FileChannel;", "close", "()V", ACC_PUBLIC, ch_close);

    vm.reg_class("Ljava/nio/channels/FileChannel$MapMode;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_static_field("Ljava/nio/channels/FileChannel$MapMode;", "READ_ONLY", "Ljava/nio/channels/FileChannel$MapMode;");
    vm.reg_static_field("Ljava/nio/channels/FileChannel$MapMode;", "READ_WRITE", "Ljava/nio/channels/FileChannel$MapMode;");
    vm.reg_static_field("Ljava/nio/channels/FileChannel$MapMode;", "PRIVATE", "Ljava/nio/channels/FileChannel$MapMode;");
    for f in ["READ_ONLY", "READ_WRITE", "PRIVATE"] {
        let o = vm.alloc_obj("Ljava/nio/channels/FileChannel$MapMode;").unwrap_or(0);
        let _ = vm.set_static_field("Ljava/nio/channels/FileChannel$MapMode;", f, Val::Ref(o));
    }

    vm.reg_class("Ljava/nio/channels/FileLock;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/nio/channels/FileLock;", "valid", "Z");
    vm.reg_inst_field("Ljava/nio/channels/FileLock;", "pos", "J");
    vm.reg_inst_field("Ljava/nio/channels/FileLock;", "size", "J");
    vm.reg_method("Ljava/nio/channels/FileLock;", "isValid", "()Z", ACC_PUBLIC, lock_valid);
    vm.reg_method("Ljava/nio/channels/FileLock;", "release", "()V", ACC_PUBLIC, lock_release);
    vm.reg_method("Ljava/nio/channels/FileLock;", "close", "()V", ACC_PUBLIC, lock_release);
    vm.reg_method("Ljava/nio/channels/FileLock;", "position", "()J", ACC_PUBLIC, lock_pos);
    vm.reg_method("Ljava/nio/channels/FileLock;", "size", "()J", ACC_PUBLIC, lock_size);

    // java.nio.channels.spi.SelectorProvider (used by OkHttp/Netty for socket readiness)
    vm.reg_class("Ljava/nio/channels/spi/SelectorProvider;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/channels/spi/SelectorProvider;", "provider", "()Ljava/nio/channels/spi/SelectorProvider;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        vm.reg_class("Lsun/nio/ch/DefaultSelectorProvider;", Some("Ljava/nio/channels/spi/SelectorProvider;"), &[], ACC_PUBLIC);
        let o = vm.alloc_obj("Lsun/nio/ch/DefaultSelectorProvider;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/nio/channels/spi/SelectorProvider;", "openSocketChannel", "()Ljava/nio/channels/SocketChannel;", ACC_PUBLIC | ACC_ABSTRACT, |vm, _a| {
        vm.reg_class("Ljava/nio/channels/SocketChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &["Ljava/nio/channels/ByteChannel;"], ACC_PUBLIC | ACC_ABSTRACT);
        let o = vm.alloc_obj("Ljava/nio/channels/SocketChannel;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/nio/channels/spi/SelectorProvider;", "openServerSocketChannel", "()Ljava/nio/channels/ServerSocketChannel;", ACC_PUBLIC | ACC_ABSTRACT, |vm, _a| {
        vm.reg_class("Ljava/nio/channels/ServerSocketChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
        let o = vm.alloc_obj("Ljava/nio/channels/ServerSocketChannel;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/nio/channels/spi/SelectorProvider;", "openSelector", "()Ljava/nio/channels/spi/AbstractSelector;", ACC_PUBLIC | ACC_ABSTRACT, |vm, _a| {
        vm.reg_class("Ljava/nio/channels/spi/AbstractSelector;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
        let o = vm.alloc_obj("Ljava/nio/channels/spi/AbstractSelector;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_class("Ljava/nio/channels/SocketChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &["Ljava/nio/channels/ByteChannel;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "open", "()Ljava/nio/channels/SocketChannel;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/nio/channels/SocketChannel;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "isConnected", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "isBlocking", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "configureBlocking", "(Z)Ljava/nio/channels/SocketChannel;", ACC_PUBLIC, |_vm, a| Ok(a.get(0).copied().unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "close", "()V", ACC_PUBLIC, ch_close);
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "connect", "(Ljava/net/SocketAddress;)Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "finishConnect", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "read", "(Ljava/nio/ByteBuffer;)I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(-1)));
    vm.reg_method("Ljava/nio/channels/SocketChannel;", "write", "(Ljava/nio/ByteBuffer;)I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_class("Ljava/nio/channels/spi/AbstractSelector;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/channels/spi/AbstractSelector;", "close", "()V", ACC_PUBLIC, ch_close);
    vm.reg_method("Ljava/nio/channels/spi/AbstractSelector;", "isOpen", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_class("Ljava/nio/channels/Selector;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/SelectionKey;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/ServerSocketChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/channels/ServerSocketChannel;", "open", "()Ljava/nio/channels/ServerSocketChannel;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/nio/channels/ServerSocketChannel;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/nio/channels/ServerSocketChannel;", "accept", "()Ljava/nio/channels/SocketChannel;", ACC_PUBLIC, nullref);
    vm.reg_method("Ljava/nio/channels/ServerSocketChannel;", "close", "()V", ACC_PUBLIC, ch_close);
    vm.reg_method("Ljava/nio/channels/ServerSocketChannel;", "bind", "(Ljava/net/SocketAddress;I)Ljava/nio/channels/ServerSocketChannel;", ACC_PUBLIC, |_vm, a| Ok(a.get(0).copied().unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/nio/channels/ServerSocketChannel;", "setOption", "(Ljava/net/SocketOption;Ljava/lang/Object;)Ljava/nio/channels/ServerSocketChannel;", ACC_PUBLIC, |_vm, a| Ok(a.get(0).copied().unwrap_or(Val::Ref(0))));
    vm.reg_class("Ljava/nio/channels/DatagramChannel;", Some("Ljava/nio/channels/spi/AbstractInterruptibleChannel;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/channels/DatagramChannel;", "open", "()Ljava/nio/channels/DatagramChannel;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/nio/channels/DatagramChannel;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/nio/channels/DatagramChannel;", "close", "()V", ACC_PUBLIC, ch_close);
    vm.reg_method("Ljava/nio/channels/DatagramChannel;", "configureBlocking", "(Z)Ljava/nio/channels/DatagramChannel;", ACC_PUBLIC, |_vm, a| Ok(a.get(0).copied().unwrap_or(Val::Ref(0))));
    vm.reg_class("Ljava/net/SocketOption;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/channels/Channels;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/nio/channels/Channels;", "newChannel", "(Ljava/io/InputStream;)Ljava/nio/channels/ReadableByteChannel;", ACC_PUBLIC | ACC_STATIC, nullref);
    vm.reg_method("Ljava/nio/channels/Channels;", "newChannel", "(Ljava/io/OutputStream;)Ljava/nio/channels/WritableByteChannel;", ACC_PUBLIC | ACC_STATIC, nullref);

    // BufferUnderflow/Overflow exceptions
    for e in ["Ljava/nio/BufferUnderflowException;", "Ljava/nio/BufferOverflowException;"] {
        vm.reg_class(e, Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
    }
    register_charset(vm);
}

fn wrap_alloc(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { allocate_buf(vm, a, false) }
fn wrap_alloc_direct(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { allocate_buf(vm, a, true) }


// ---------------------------------------------------------------------------
// androidx.sqlite.driver.bundled native bindings (Room3 bundled SQLite driver)
// ---------------------------------------------------------------------------

fn sq_arg_int(vm: &Vm, v: Val) -> i64 {
    match v { Val::Int(x) => x as i64, Val::Long(x) => x, Val::Ref(r) if r != 0 => match vm.get_instance_field(r, "value") { Ok(Val::Long(x)) => x, Ok(Val::Int(x)) => x as i64, _ => 0 }, _ => 0 }
}
fn sq_arg_str(vm: &Vm, v: Val) -> String { val_string(vm, v) }

fn sq_native_open(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let path = val_string(vm, a.get(0).copied().unwrap_or(Val::Ref(0)));
    let flags = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    // flags from BundledSQLiteDriver: SQLITE_OPEN_READWRITE|CREATE|...
    let h = vm.host.sqlite_open(&path);
    let _ = flags;
    Ok(Val::Long(h))
}
fn sq_native_thread_safe(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.host.sqlite_threadsafe_mode())) }
fn sq_native_prepare(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let db = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let sql = val_string(vm, a.get(1).copied().unwrap_or(Val::Ref(0)));
    let st = vm.host.sqlite_prepare(db, &sql);
    if st == 0 { return Err(vm.make_exception("Ljava/lang/IllegalStateException;", &format!("sqlite prepare failed: {}", sql))); }
    Ok(Val::Long(st))
}
fn sq_native_close_conn(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let db = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    vm.host.sqlite_close(db);
    Ok(Val::Int(0))
}
fn sq_native_in_transaction(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let db = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    Ok(Val::Int(if vm.host.sqlite_in_transaction(db) { 1 } else { 0 }))
}
fn sq_native_load_extension(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn sq_native_step(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let r = vm.host.sqlite_step(st);
    if r < 0 { return Err(vm.make_exception("Ljava/lang/IllegalStateException;", "sqlite step failed")); }
    Ok(Val::Int(if r != 0 { 1 } else { 0 }))
}
fn sq_native_reset(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let _ = vm.host.sqlite_reset(st);
    Ok(Val::Int(0))
}
fn sq_native_finalize(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    vm.host.sqlite_finalize(st);
    Ok(Val::Int(0))
}
fn sq_native_col_count(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    Ok(Val::Int(vm.host.sqlite_column_count(st)))
}
fn sq_native_col_name(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let s = vm.host.sqlite_column_name(st, idx);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn sq_native_col_type(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(vm.host.sqlite_column_type(st, idx)))
}
fn sq_native_get_long(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Long(vm.host.sqlite_column_long(st, idx)))
}
fn sq_native_get_text(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    match vm.host.sqlite_column_text(st, idx) { Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }, None => Ok(Val::Ref(0)) }
}
fn sq_native_get_blob(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    match vm.host.sqlite_column_blob(st, idx) { Some(b) => { let r = alloc_byte_array(vm, &b)?; Ok(Val::Ref(r)) }, None => Ok(Val::Ref(0)) }
}
fn sq_native_bind_null(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let _ = vm.host.sqlite_bind_null(st, idx);
    Ok(Val::Int(0))
}
fn sq_native_bind_long(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let v = sq_arg_int(vm, a.get(2).copied().unwrap_or(Val::Int(0)));
    let _ = vm.host.sqlite_bind_long(st, idx, v);
    Ok(Val::Int(0))
}
fn sq_native_bind_text(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let s = sq_arg_str(vm, a.get(2).copied().unwrap_or(Val::Ref(0)));
    let _ = vm.host.sqlite_bind_text(st, idx, &s);
    Ok(Val::Int(0))
}
fn sq_native_bind_blob(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let idx = a.get(1).map(|v| v.as_int()).unwrap_or(0);
    let bytes = match a.get(2).copied() { Some(Val::Ref(r)) if r != 0 => byte_array_data(vm, r), _ => Vec::new() };
    let _ = vm.host.sqlite_bind_blob(st, idx, &bytes);
    Ok(Val::Int(0))
}
fn sq_native_clear_bindings(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let st = a.get(0).map(|v| v.as_long()).unwrap_or(0);
    let _ = vm.host.sqlite_clear_bindings(st);
    Ok(Val::Int(0))
}

pub fn register_android(vm: &mut Vm) {
    let cls = "Landroid/database/sqlite/DatabaseSqliteNativeKt;";
    vm.register_native(cls, "nativeSqliteOpen", "(Ljava/lang/String;)J", sqlite_open_fn);
    vm.register_native(cls, "nativeSqliteClose", "(J)V", sqlite_close_fn);
    vm.register_native(cls, "nativeSqliteExec", "(JLjava/lang/String;[Ljava/lang/Object;)J", sqlite_exec_fn);
    vm.register_native(cls, "nativeSqliteLastInsertRowId", "(J)J", sqlite_last_rowid_fn);
    vm.register_native(cls, "nativeSqliteQuery", "(JLjava/lang/String;[Ljava/lang/Object;)[Ljava/lang/Object;", sqlite_query_fn);
    vm.register_native(cls, "nativeSqliteUserVersion", "(J)I", sqlite_user_version);
    vm.register_native(cls, "nativeSqliteSetUserVersion", "(JI)V", sqlite_set_user_version);

    // androidx.sqlite.driver.bundled (Room 3 bundled SQLite driver) natives.
    let sd = "Landroidx/sqlite/driver/bundled/BundledSQLiteDriverKt;";
    vm.register_native(sd, "nativeOpen", "(Ljava/lang/String;I)J", sq_native_open);
    vm.register_native(sd, "nativeThreadSafeMode", "()I", sq_native_thread_safe);
    let sc = "Landroidx/sqlite/driver/bundled/BundledSQLiteConnectionKt;";
    vm.register_native(sc, "nativePrepare", "(JLjava/lang/String;)J", sq_native_prepare);
    vm.register_native(sc, "nativeClose", "(J)V", sq_native_close_conn);
    vm.register_native(sc, "nativeInTransaction", "(J)Z", sq_native_in_transaction);
    vm.register_native(sc, "nativeLoadExtension", "(JLjava/lang/String;Ljava/lang/String;)V", sq_native_load_extension);
    let ss = "Landroidx/sqlite/driver/bundled/BundledSQLiteStatementKt;";
    vm.register_native(ss, "nativeStep", "(J)Z", sq_native_step);
    vm.register_native(ss, "nativeReset", "(J)V", sq_native_reset);
    vm.register_native(ss, "nativeClose", "(J)V", sq_native_finalize);
    vm.register_native(ss, "nativeGetColumnCount", "(J)I", sq_native_col_count);
    vm.register_native(ss, "nativeGetColumnName", "(JI)Ljava/lang/String;", sq_native_col_name);
    vm.register_native(ss, "nativeGetColumnType", "(JI)I", sq_native_col_type);
    vm.register_native(ss, "nativeGetLong", "(JI)J", sq_native_get_long);
    vm.register_native(ss, "nativeGetText", "(JI)Ljava/lang/String;", sq_native_get_text);
    vm.register_native(ss, "nativeGetBlob", "(JI)[B", sq_native_get_blob);
    vm.register_native(ss, "nativeBindNull", "(JI)V", sq_native_bind_null);
    vm.register_native(ss, "nativeBindLong", "(JIJ)V", sq_native_bind_long);
    vm.register_native(ss, "nativeBindText", "(JILjava/lang/String;)V", sq_native_bind_text);
    vm.register_native(ss, "nativeBindBlob", "(JI[B)V", sq_native_bind_blob);
    vm.register_native(ss, "nativeClearBindings", "(J)V", sq_native_clear_bindings);
}

// ---------------------------------------------------------------------------
// java.nio.CharBuffer + java.nio.charset.{CoderResult,CodingErrorAction,
// CharsetDecoder,CharsetEncoder,MalformedInputException,...}
// ---------------------------------------------------------------------------

fn alloc_char_buffer(vm: &mut Vm, arr: u32, off: usize, cap: usize, pos: usize, lim: usize) -> Result<u32, VmError> {
    vm.ensure_hierarchy("Ljava/nio/CharBuffer;")?;
    let r = vm.alloc_obj("Ljava/nio/CharBuffer;")?;
    vm.set_instance_field(r, "hb", Val::Ref(arr))?;
    vm.set_instance_field(r, "off", Val::Int(off as i32))?;
    vm.set_instance_field(r, "cap", Val::Int(cap as i32))?;
    vm.set_instance_field(r, "pos", Val::Int(pos as i32))?;
    vm.set_instance_field(r, "lim", Val::Int(lim as i32))?;
    Ok(r)
}

fn char_array_data(vm: &Vm, arr: u32) -> Vec<u16> {
    match vm.obj(arr) {
        Ok(o) => match &o.data {
            ObjData::Array(a) => a.iter().map(|v| v.as_int() as u16).collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn cb_arr(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "hb") { Ok(Val::Ref(a)) => a, _ => 0 }
}
fn cb_off(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "off") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn cb_pos(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn cb_lim(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "lim") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn cb_cap(vm: &Vm, r: u32) -> usize { match vm.get_instance_field(r, "cap") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 } }
fn cb_set_pos(vm: &mut Vm, r: u32, v: usize) -> Result<(), VmError> { vm.set_instance_field(r, "pos", Val::Int(v as i32)) }
fn cb_set_lim(vm: &mut Vm, r: u32, v: usize) -> Result<(), VmError> { vm.set_instance_field(r, "lim", Val::Int(v as i32)) }
fn cb_get_at(vm: &Vm, r: u32, idx: usize) -> u16 {
    let a = cb_arr(vm, r);
    let data = char_array_data(vm, a);
    data.get(cb_off(vm, r) + idx).copied().unwrap_or(0)
}

fn cb_wrap_arr(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = a.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let data = char_array_data(vm, arr);
    let (off, len) = if a.len() >= 3 {
        (a[1].as_int().max(0) as usize, a[2].as_int().max(0) as usize)
    } else { (0, data.len()) };
    let end = (off + len).min(data.len());
    let r = alloc_char_buffer(vm, arr, off, data.len(), 0, end.saturating_sub(off))?;
    Ok(Val::Ref(r))
}
fn cb_wrap_seq(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let s = a.get(0).and_then(|v| vm.str_of(v.as_ref())).map(String::from).unwrap_or_default();
    let chars: Vec<u16> = s.encode_utf16().collect();
    let arr = vm.alloc_array("[C", chars.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (i, c) in chars.iter().enumerate() { v[i] = Val::Int(*c as i32); }
    }
    let (start, end) = if a.len() >= 3 {
        let st = a[1].as_int().max(0) as usize;
        let en = a[2].as_int().max(0) as usize;
        (st.min(chars.len()), en.min(chars.len()).max(st.min(chars.len())))
    } else { (0, chars.len()) };
    let r = alloc_char_buffer(vm, arr, start, chars.len(), 0, end - start)?;
    Ok(Val::Ref(r))
}
fn cb_allocate(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let n = a.get(0).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let arr = vm.alloc_array("[C", n, Val::Int(0))?;
    let r = alloc_char_buffer(vm, arr, 0, n, 0, n)?;
    Ok(Val::Ref(r))
}
fn cb_slice(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let arr = cb_arr(vm, r);
    let off = cb_off(vm, r) + cb_pos(vm, r);
    let rem = cb_lim(vm, r).saturating_sub(cb_pos(vm, r));
    let nr = alloc_char_buffer(vm, arr, off, rem, 0, rem)?;
    Ok(Val::Ref(nr))
}
fn cb_position_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(cb_pos(vm, a[0].as_ref()) as i32)) }
fn cb_position_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let v = a[1].as_int().max(0).min(cb_lim(vm, r) as i32) as usize;
    cb_set_pos(vm, r, v)?;
    Ok(Val::Ref(r))
}
fn cb_limit_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(cb_lim(vm, a[0].as_ref()) as i32)) }
fn cb_limit_set(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let v = a[1].as_int().max(0).min(cb_cap(vm, r) as i32) as usize;
    cb_set_lim(vm, r, v)?;
    if cb_pos(vm, r) > v { cb_set_pos(vm, r, v)?; }
    Ok(Val::Ref(r))
}
fn cb_capacity(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(cb_cap(vm, a[0].as_ref()) as i32)) }
fn cb_remaining(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    Ok(Val::Int(cb_lim(vm, r).saturating_sub(cb_pos(vm, r)) as i32))
}
fn cb_has_remaining(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    Ok(Val::Int(if cb_pos(vm, r) < cb_lim(vm, r) { 1 } else { 0 }))
}
fn cb_flip(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = cb_pos(vm, r);
    cb_set_lim(vm, r, pos)?;
    cb_set_pos(vm, r, 0)?;
    Ok(Val::Ref(r))
}
fn cb_clear(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let cap = cb_cap(vm, r);
    cb_set_lim(vm, r, cap)?;
    cb_set_pos(vm, r, 0)?;
    Ok(Val::Ref(r))
}
fn cb_rewind(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    cb_set_pos(vm, r, 0)?;
    Ok(Val::Ref(r))
}
fn cb_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = cb_pos(vm, r);
    if pos >= cb_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "underflow")); }
    let c = cb_get_at(vm, r, pos);
    cb_set_pos(vm, r, pos + 1)?;
    Ok(Val::Int(c as i32))
}
fn cb_put_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    let ch = a[2].as_int() as u16;
    let arr = cb_arr(vm, r);
    let w = cb_off(vm, r) + idx;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        if w < v.len() { v[w] = Val::Int(ch as i32); }
    }
    Ok(Val::Ref(r))
}
fn cb_array(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let arr = cb_arr(vm, a[0].as_ref());
    Ok(Val::Ref(arr))
}
fn cb_array_offset(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(cb_off(vm, a[0].as_ref()) as i32)) }
fn cb_has_array(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn cb_to_string(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = cb_pos(vm, r);
    let lim = cb_lim(vm, r);
    let mut units: Vec<u16> = Vec::new();
    for i in pos..lim { units.push(cb_get_at(vm, r, i)); }
    let s = String::from_utf16_lossy(&units);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}
fn cb_char_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    Ok(Val::Int(cb_get_at(vm, r, idx) as i32))
}
fn cb_length(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    Ok(Val::Int(cb_lim(vm, r).saturating_sub(cb_pos(vm, r)) as i32))
}
fn cb_subsequence(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let st = a[1].as_int().max(0) as usize;
    let en = a[2].as_int().max(0) as usize;
    let mut units: Vec<u16> = Vec::new();
    for i in st..en { units.push(cb_get_at(vm, r, i)); }
    let s = String::from_utf16_lossy(&units);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

// --- CoderResult ---
fn coder_result(vm: &mut Vm, kind: &str) -> Result<u32, VmError> {
    let r = vm.alloc_obj("Ljava/nio/charset/CoderResult;")?;
    let s = vm.alloc_string(kind);
    vm.set_instance_field(r, "kind", Val::Ref(s))?;
    Ok(r)
}
fn cr_is_underflow(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let ok = matches!(vm.get_instance_field(a[0].as_ref(), "kind"), Ok(Val::Ref(s)) if vm.str_of(s) == Some("underflow"));
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn cr_is_overflow(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let ok = matches!(vm.get_instance_field(a[0].as_ref(), "kind"), Ok(Val::Ref(s)) if vm.str_of(s) == Some("overflow"));
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn cr_throw_exception(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let kind = match vm.get_instance_field(a[0].as_ref(), "kind") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    if kind == "malformed" {
        return Err(vm.make_exception("Ljava/nio/charset/MalformedInputException;", "malformed input"));
    }
    if kind == "unmappable" {
        return Err(vm.make_exception("Ljava/nio/charset/UnmappableCharacterException;", "unmappable character"));
    }
    Ok(Val::Int(0))
}

// --- CharsetDecoder ---
fn decoder_charset(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "cs") { Ok(v @ Val::Ref(_)) => Ok(v), _ => Ok(Val::Ref(0)) }
}
fn decoder_identity(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(a[0].as_ref())) }
fn decoder_reset(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(a[0].as_ref(), "stateful", Val::Int(0))?;
    Ok(Val::Ref(a[0].as_ref()))
}

fn cs_name_of(vm: &Vm, cs: u32) -> String {
    match vm.get_instance_field(cs, "name") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}

fn decode_utf8_some(bytes: &[u8], pos: usize, lim: usize, out: &mut Vec<u16>, max_out: usize, end_of_input: bool, replace: bool) -> (usize, bool, bool) {
    // returns (bytes_consumed, overflow, malformed)
    let mut i = pos;
    let mut n_out = 0usize;
    let mut malformed = false;
    while i < lim {
        if n_out >= max_out { return (i - pos, true, malformed); }
        let b0 = bytes[i];
        if b0 < 0x80 { out.push(b0 as u16); i += 1; n_out += 1; continue; }
        let (need, cp_min): (usize, u32) = if b0 & 0xE0 == 0xC0 { (2, 0x80) } else if b0 & 0xF0 == 0xE0 { (3, 0x800) } else if b0 & 0xF8 == 0xF0 { (4, 0x10000) } else { (0, 0) };
        if need == 0 || b0 >= 0xF5 {
            if replace { out.push(0xFFFD); i += 1; n_out += 1; malformed = true; continue; }
            return (i - pos, false, true);
        }
        if i + need > lim {
            if end_of_input {
                if replace { out.push(0xFFFD); i = lim; n_out += 1; malformed = true; continue; }
                return (i - pos, false, true);
            }
            // need more bytes: leave incomplete sequence unconsumed
            break;
        }
        let mut cp: u32 = (b0 as u32) & (0xFF >> (need + 1));
        let mut ok = true;
        for k in 1..need {
            let b = bytes[i + k];
            if b & 0xC0 != 0x80 { ok = false; break; }
            cp = (cp << 6) | (b as u32 & 0x3F);
        }
        if !ok || cp < cp_min || cp > 0x10FFFF || (cp >= 0xD800 && cp <= 0xDFFF) {
            if replace { out.push(0xFFFD); i += 1; n_out += 1; malformed = true; continue; }
            return (i - pos, false, true);
        }
        i += need;
        if cp <= 0xFFFF {
            out.push(cp as u16); n_out += 1;
        } else {
            if n_out + 2 > max_out { return (i - need - pos, true, malformed); }
            let v = cp - 0x10000;
            out.push((0xD800 + (v >> 10)) as u16);
            out.push((0xDC00 + (v & 0x3FF)) as u16);
            n_out += 2;
        }
    }
    (i - pos, false, malformed)
}

fn decoder_decode_step(vm: &mut Vm, dec: u32, bb: u32, cb: u32, end_input: bool) -> Result<(u32, bool, bool), VmError> {
    let cs = match vm.get_instance_field(dec, "cs") { Ok(Val::Ref(c)) => c, _ => 0 };
    let name = cs_name_of(vm, cs);
    let bytes = buf_bytes(vm, bb);
    let bpos = buf_pos(vm, bb);
    let blim = buf_lim(vm, bb);
    let cpos = cb_pos(vm, cb);
    let clim = cb_lim(vm, cb);
    let max_out = clim.saturating_sub(cpos);
    let arr = cb_arr(vm, cb);
    let off = cb_off(vm, cb);
    let mut out: Vec<u16> = Vec::new();
    let replace = match vm.get_instance_field(dec, "replace", ) { Ok(Val::Int(v)) => v != 0, _ => true };
    let upper = name.to_uppercase();
    let (consumed, overflow, malformed) = if upper.contains("ISO-8859-1") || upper.contains("LATIN1") || upper.contains("US-ASCII") || upper.contains("ASCII") {
        let mut i = 0usize;
        let mut ov = false;
        while bpos + i < blim {
            if i >= max_out { ov = true; break; }
            let b = bytes[bpos + i];
            if upper.contains("ASCII") && b >= 0x80 { out.push(0xFFFD); } else { out.push(b as u16); }
            i += 1;
        }
        (i, ov, false)
    } else if upper.contains("UTF-16") {
        // handle BOM-less UTF-16BE/LE (best effort)
        let little = upper.contains("LE");
        let mut i = 0usize;
        let mut ov = false;
        while bpos + i + 2 <= blim {
            if i / 2 >= max_out { ov = true; break; }
            let (a, b) = (bytes[bpos + i], bytes[bpos + i + 1]);
            let u = if little { ((b as u16) << 8) | a as u16 } else { ((a as u16) << 8) | b as u16 };
            out.push(u);
            i += 2;
        }
        (i, ov, false)
    } else {
        decode_utf8_some(&bytes, bpos, blim, &mut out, max_out, end_input, replace)
    };
    // write out into char buffer at off+cpos
    let wdata: Vec<u16> = out;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (k, ch) in wdata.iter().enumerate() {
            let w = off + cpos + k;
            if w < v.len() { v[w] = Val::Int(*ch as i32); }
        }
    }
    buf_set_pos(vm, bb, bpos + consumed)?;
    cb_set_pos(vm, cb, cpos + wdata.len())?;
    Ok((if overflow { 1 } else if malformed { 2 } else { 0 }, overflow, malformed))
}

fn buf_set_pos(vm: &mut Vm, r: u32, v: usize) -> Result<(), VmError> {
    vm.set_instance_field(r, "pos", Val::Int(v as i32))
}

fn decoder_decode3(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let dec = a[0].as_ref();
    let bb = a[1].as_ref();
    let cb = a[2].as_ref();
    let end = a[3].as_int() != 0;
    let (_k, overflow, malformed) = decoder_decode_step(vm, dec, bb, cb, end)?;
    let kind = if overflow { "overflow" } else if malformed { "malformed" } else { "underflow" };
    let r = coder_result(vm, kind)?;
    Ok(Val::Ref(r))
}
fn decoder_decode1(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let dec = a[0].as_ref();
    let bb = a[1].as_ref();
    let bytes = buf_bytes(vm, bb);
    let bpos = buf_pos(vm, bb);
    let blim = buf_lim(vm, bb);
    let mut out: Vec<u16> = Vec::new();
    let _ = decode_utf8_some(&bytes, bpos, blim, &mut out, usize::MAX, true, true);
    let arr = vm.alloc_array("[C", out.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (i, c) in out.iter().enumerate() { v[i] = Val::Int(*c as i32); }
    }
    buf_set_pos(vm, bb, blim)?;
    let cb = alloc_char_buffer(vm, arr, 0, out.len(), 0, out.len())?;
    Ok(Val::Ref(cb))
}

// --- CharsetEncoder ---
fn encoder_charset(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(a[0].as_ref(), "cs") { Ok(v @ Val::Ref(_)) => Ok(v), _ => Ok(Val::Ref(0)) }
}
fn encoder_identity(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(a[0].as_ref())) }
fn encoder_max_bytes(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(4.0)) }
fn encoder_can_encode(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn encoder_encode1(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let dec = a[0].as_ref();
    let cb = a[1].as_ref();
    let cs = match vm.get_instance_field(dec, "cs") { Ok(Val::Ref(c)) => c, _ => 0 };
    let name = cs_name_of(vm, cs).to_uppercase();
    let pos = cb_pos(vm, cb);
    let lim = cb_lim(vm, cb);
    let mut s = String::new();
    for i in pos..lim { s.push(char::from_u32(cb_get_at(vm, cb, i) as u32).unwrap_or('?')); }
    let bytes: Vec<u8> = if name.contains("ISO-8859-1") {
        s.chars().map(|c| { let u = c as u32; if u < 256 { u as u8 } else { b'?' } }).collect()
    } else { s.into_bytes() };
    buf_set_pos(vm, cb, lim)?;
    let r = alloc_buffer_obj(vm, "Ljava/nio/ByteBuffer;", bytes, false)?;
    Ok(Val::Ref(r))
}
fn encoder_encode3(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let dec = a[0].as_ref();
    let cb = a[1].as_ref();
    let bb = a[2].as_ref();
    let cs = match vm.get_instance_field(dec, "cs") { Ok(Val::Ref(c)) => c, _ => 0 };
    let name = cs_name_of(vm, cs).to_uppercase();
    let cpos = cb_pos(vm, cb);
    let clim = cb_lim(vm, cb);
    let bpos = buf_pos(vm, bb);
    let blim = buf_lim(vm, bb);
    let mut out: Vec<u8> = Vec::new();
    let mut i = cpos;
    while i < clim {
        let ch = cb_get_at(vm, cb, i);
        let mut tmp = [0u8; 4];
        let st = if (0xD800..0xDC00).contains(&ch) && i + 1 < clim {
            let lo = cb_get_at(vm, cb, i + 1);
            let cp = 0x10000 + (((ch as u32 - 0xD800) << 10) | (lo as u32 - 0xDC00));
            i += 2;
            char::from_u32(cp).unwrap_or('\u{FFFD}').encode_utf8(&mut tmp)
        } else if (0xDC00..0xE000).contains(&ch) {
            i += 1; "\u{FFFD}".as_ref()
        } else {
            i += 1;
            char::from_u32(ch as u32).unwrap_or('\u{FFFD}').encode_utf8(&mut tmp)
        };
        let enc: Vec<u8> = if name.contains("ISO-8859-1") {
            st.chars().map(|c| { let u = c as u32; if u < 256 { u as u8 } else { b'?' } }).collect()
        } else { st.as_bytes().to_vec() };
        if bpos + out.len() + enc.len() > blim {
            let r = coder_result(vm, "overflow")?;
            return Ok(Val::Ref(r));
        }
        out.extend_from_slice(&enc);
    }
    for (k, b) in out.iter().enumerate() { set_buf_byte(vm, bb, bpos + k, *b)?; }
    buf_set_pos(vm, bb, bpos + out.len())?;
    cb_set_pos(vm, cb, i)?;
    let r = coder_result(vm, "underflow")?;
    Ok(Val::Ref(r))
}

fn new_charset_obj(vm: &mut Vm, name: &str) -> Result<u32, VmError> {
    vm.ensure_hierarchy("Ljava/nio/charset/Charset;")?;
    let r = vm.alloc_obj("Ljava/nio/charset/Charset;")?;
    let sr = vm.alloc_string(name);
    vm.set_instance_field(r, "name", Val::Ref(sr))?;
    Ok(r)
}
fn charset_new_decoder(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let cs = a[0].as_ref();
    vm.ensure_hierarchy("Ljava/nio/charset/CharsetDecoder;")?;
    let r = vm.alloc_obj("Ljava/nio/charset/CharsetDecoder;")?;
    vm.set_instance_field(r, "cs", Val::Ref(cs))?;
    vm.set_instance_field(r, "replace", Val::Int(1))?;
    Ok(Val::Ref(r))
}
fn charset_new_encoder(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let cs = a[0].as_ref();
    vm.ensure_hierarchy("Ljava/nio/charset/CharsetEncoder;")?;
    let r = vm.alloc_obj("Ljava/nio/charset/CharsetEncoder;")?;
    vm.set_instance_field(r, "cs", Val::Ref(cs))?;
    Ok(Val::Ref(r))
}
fn charset_display_name(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let n = cs_name_of(vm, r);
    let sr = vm.alloc_string(&n);
    Ok(Val::Ref(sr))
}
fn charset_equals(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let n1 = cs_name_of(vm, a[0].as_ref()).to_uppercase();
    let n2 = cs_name_of(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0)).to_uppercase();
    Ok(Val::Int(if !n1.is_empty() && n1 == n2 { 1 } else { 0 }))
}
fn charset_is_supported(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default().to_uppercase();
    let ok = n.contains("UTF") || n.contains("ASCII") || n.contains("ISO-8859-1") || n.contains("LATIN1");
    Ok(Val::Int(if ok { 1 } else { 0 }))
}

pub fn register_nio_file(vm: &mut Vm) {
    vm.reg_class("Ljava/nio/file/Path;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/lang/Iterable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/file/Path;", "path", "Ljava/lang/String;");
    vm.reg_class("Ljava/nio/file/Paths;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/nio/file/Files;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/nio/file/CopyOption;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/nio/file/StandardCopyOption;", Some("Ljava/lang/Object;"), &["Ljava/nio/file/CopyOption;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/nio/file/attribute/FileAttribute;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);

    vm.reg_method("Ljava/nio/file/Paths;", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", ACC_PUBLIC | ACC_STATIC, nio_paths_get);
    vm.reg_method("Ljava/nio/file/Files;", "createDirectory", "(Ljava/nio/file/Path;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", ACC_PUBLIC | ACC_STATIC, nio_files_create_dir);
    vm.reg_method("Ljava/nio/file/Files;", "createDirectories", "(Ljava/nio/file/Path;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", ACC_PUBLIC | ACC_STATIC, nio_files_create_dirs);
    vm.reg_method("Ljava/nio/file/Files;", "move", "(Ljava/nio/file/Path;Ljava/nio/file/Path;[Ljava/nio/file/CopyOption;)Ljava/nio/file/Path;", ACC_PUBLIC | ACC_STATIC, nio_files_move);
    vm.reg_method("Ljava/nio/file/Files;", "delete", "(Ljava/nio/file/Path;)V", ACC_PUBLIC | ACC_STATIC, nio_files_delete);
    vm.reg_method("Ljava/nio/file/Files;", "deleteIfExists", "(Ljava/nio/file/Path;)Z", ACC_PUBLIC | ACC_STATIC, nio_files_delete_if_exists);
    vm.reg_method("Ljava/nio/file/Files;", "exists", "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z", ACC_PUBLIC | ACC_STATIC, nio_files_exists);
    vm.reg_method("Ljava/nio/file/Files;", "isDirectory", "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z", ACC_PUBLIC | ACC_STATIC, nio_files_is_dir);
    vm.reg_method("Ljava/nio/file/Files;", "isRegularFile", "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z", ACC_PUBLIC | ACC_STATIC, nio_files_is_file);
    vm.reg_class("Ljava/nio/file/LinkOption;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/file/Files;", "readAllBytes", "(Ljava/nio/file/Path;)[B", ACC_PUBLIC | ACC_STATIC, nio_files_read_all);
    vm.reg_method("Ljava/nio/file/Files;", "write", "(Ljava/nio/file/Path;[B[Ljava/nio/file/OpenOption;)Ljava/nio/file/Path;", ACC_PUBLIC | ACC_STATIC, nio_files_write_all);
    vm.reg_class("Ljava/nio/file/OpenOption;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/file/Path;", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_resolve);
    vm.reg_method("Ljava/nio/file/Path;", "resolveSibling", "(Ljava/lang/String;)Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_resolve);
    vm.reg_method("Ljava/nio/file/Path;", "resolve", "(Ljava/nio/file/Path;)Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_resolve);
    vm.reg_method("Ljava/nio/file/Path;", "resolveSibling", "(Ljava/nio/file/Path;)Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_resolve);
    vm.reg_method("Ljava/nio/file/Path;", "getFileName", "()Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_get_file_name);
    vm.reg_method("Ljava/nio/file/Path;", "getParent", "()Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_get_parent);
    vm.reg_method("Ljava/nio/file/Path;", "getRoot", "()Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_get_root);
    vm.reg_method("Ljava/nio/file/Path;", "toFile", "()Ljava/io/File;", ACC_PUBLIC, nio_path_to_file);
    vm.reg_method("Ljava/nio/file/Path;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, nio_path_to_string);
    vm.reg_method("Ljava/nio/file/Path;", "normalize", "()Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_identity);
    vm.reg_method("Ljava/nio/file/Path;", "toAbsolutePath", "()Ljava/nio/file/Path;", ACC_PUBLIC, nio_path_identity);
    vm.reg_method("Ljava/nio/file/Path;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, nio_path_equals);
    vm.reg_method("Ljava/nio/file/Path;", "hashCode", "()I", ACC_PUBLIC, nio_path_hash);
    vm.reg_method("Ljava/nio/file/Path;", "startsWith", "(Ljava/nio/file/Path;)Z", ACC_PUBLIC, nio_path_starts_with);
    vm.reg_method("Ljava/nio/file/Path;", "endsWith", "(Ljava/lang/String;)Z", ACC_PUBLIC, nio_path_ends_with);
    // StandardCopyOption constants
    vm.reg_static_field("Ljava/nio/file/StandardCopyOption;", "REPLACE_EXISTING", "Ljava/nio/file/StandardCopyOption;");
    vm.reg_static_field("Ljava/nio/file/StandardCopyOption;", "ATOMIC_MOVE", "Ljava/nio/file/StandardCopyOption;");
    vm.reg_static_field("Ljava/nio/file/StandardCopyOption;", "COPY_ATTRIBUTES", "Ljava/nio/file/StandardCopyOption;");
    for f in ["REPLACE_EXISTING", "ATOMIC_MOVE", "COPY_ATTRIBUTES"] {
        let o = vm.alloc_obj("Ljava/nio/file/StandardCopyOption;").unwrap_or(0);
        if o != 0 { let _ = vm.set_static_field("Ljava/nio/file/StandardCopyOption;", f, Val::Ref(o)); }
    }
}

fn nio_new_path(vm: &mut Vm, p: &str) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/nio/file/Path;")?;
    let s = vm.alloc_string(p);
    vm.set_instance_field(o, "path", Val::Ref(s))?;
    Ok(Val::Ref(o))
}
fn nio_path_str(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "path") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn nio_arg_str(vm: &Vm, args: &[Val], i: usize) -> String {
    let r = args.get(i).map(|v| v.as_ref()).unwrap_or(0);
    if r == 0 { return String::new(); }
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls == "Ljava/nio/file/Path;" { nio_path_str(vm, r) } else { vm.str_of(r).map(String::from).unwrap_or_default() }
}
fn nio_path_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn nio_paths_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut p = nio_arg_str(vm, args, 0);
    let rest = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if rest != 0 {
        if let Ok(ObjData::Array(ref a)) = vm.obj(rest).map(|o| &o.data) {
            for x in a {
                let part = vm.str_of(x.as_ref()).map(String::from).unwrap_or_default();
                if !p.ends_with('/') { p.push('/'); }
                p.push_str(&part);
            }
        }
    }
    nio_new_path(vm, &p)
}
fn nio_path_resolve(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let base = nio_path_str(vm, args[0].as_ref());
    let other = nio_arg_str(vm, args, 1);
    let out = if other.starts_with('/') { other } else { let mut b = base.clone(); if !b.ends_with('/') { b.push('/'); } b.push_str(&other); b };
    nio_new_path(vm, &out)
}
fn nio_path_get_file_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let p = p.trim_end_matches('/');
    if p.is_empty() { return Ok(Val::Ref(0)); }
    let name = p.rsplit('/').next().unwrap_or(p);
    nio_new_path(vm, name)
}
fn nio_path_get_parent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let p = p.trim_end_matches('/');
    match p.rfind('/') { Some(0) => nio_new_path(vm, "/"), Some(i) => nio_new_path(vm, &p[..i]), None => Ok(Val::Ref(0)) }
}
fn nio_path_get_root(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    if p.starts_with('/') { nio_new_path(vm, "/") } else { Ok(Val::Ref(0)) }
}
fn nio_path_to_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let f = vm.alloc_obj("Ljava/io/File;")?;
    let s = vm.alloc_string(&p);
    vm.set_instance_field(f, "path", Val::Ref(s))?;
    Ok(Val::Ref(f))
}
fn nio_path_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let s = vm.alloc_string(&p); Ok(Val::Ref(s))
}
fn nio_path_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let cls = vm.class_of(o).map(String::from).unwrap_or_default();
    if cls != "Ljava/nio/file/Path;" { return Ok(Val::Int(0)); }
    Ok(Val::Int(if nio_path_str(vm, args[0].as_ref()) == nio_path_str(vm, o) { 1 } else { 0 }))
}
fn nio_path_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let mut h: i32 = 0; for c in p.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); }
    Ok(Val::Int(h))
}
fn nio_path_starts_with(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let q = nio_arg_str(vm, args, 1);
    Ok(Val::Int(if p == q || (p.starts_with(&q) && p[q.len()..].starts_with('/')) { 1 } else { 0 }))
}
fn nio_path_ends_with(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_path_str(vm, args[0].as_ref());
    let q = nio_arg_str(vm, args, 1);
    Ok(Val::Int(if p == q || p.ends_with(&q) { 1 } else { 0 }))
}
fn nio_files_create_dir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    if !vm.host.fs_mkdir(&p) { return Err(vm.make_exception("Ljava/io/IOException;", "cannot create directory")); }
    nio_new_path(vm, &p)
}
fn nio_files_create_dirs(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    let _ = vm.host.fs_mkdirs(&p);
    nio_new_path(vm, &p)
}
fn nio_files_move(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let src = nio_arg_str(vm, args, 0);
    let dst = nio_arg_str(vm, args, 1);
    let _ = vm.host.fs_rename(&src, &dst);
    nio_new_path(vm, &dst)
}
fn nio_files_delete(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    if !vm.host.fs_delete(&p) { return Err(vm.make_exception("Ljava/io/IOException;", "cannot delete")); }
    Ok(Val::Int(0))
}
fn nio_files_delete_if_exists(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    Ok(Val::Int(if vm.host.fs_delete(&p) { 1 } else { 0 }))
}
fn nio_files_exists(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    Ok(Val::Int(if vm.host.fs_exists(&p) { 1 } else { 0 }))
}
fn nio_files_is_dir(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    Ok(Val::Int(if vm.host.fs_is_dir(&p) { 1 } else { 0 }))
}
fn nio_files_is_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    Ok(Val::Int(if vm.host.fs_exists(&p) && !vm.host.fs_is_dir(&p) { 1 } else { 0 }))
}
fn nio_files_read_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    let bytes = vm.host.fs_read(&p).unwrap_or_default();
    let r = alloc_byte_array(vm, &bytes)?;
    Ok(Val::Ref(r))
}
fn nio_files_write_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = nio_arg_str(vm, args, 0);
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let bytes = if arr != 0 { byte_array_data(vm, arr) } else { Vec::new() };
    let _ = vm.host.fs_write(&p, false, &bytes);
    nio_new_path(vm, &p)
}

pub fn register_charset(vm: &mut Vm) {
    // CharBuffer
    vm.reg_class("Ljava/nio/CharBuffer;", Some("Ljava/nio/Buffer;"), &["Ljava/lang/Comparable;", "Ljava/lang/CharSequence;", "Ljava/lang/Appendable;", "Ljava/lang/Readable;"], ACC_PUBLIC | ACC_ABSTRACT);
    for f in ["hb", "off", "pos", "lim", "cap"] {
        match f {
            "hb" => vm.reg_inst_field("Ljava/nio/CharBuffer;", "hb", "[C"),
            _ => vm.reg_inst_field("Ljava/nio/CharBuffer;", f, "I"),
        }
    }
    vm.reg_method("Ljava/nio/CharBuffer;", "wrap", "([C)Ljava/nio/CharBuffer;", ACC_PUBLIC | ACC_STATIC, cb_wrap_arr);
    vm.reg_method("Ljava/nio/CharBuffer;", "wrap", "([CII)Ljava/nio/CharBuffer;", ACC_PUBLIC | ACC_STATIC, cb_wrap_arr);
    vm.reg_method("Ljava/nio/CharBuffer;", "wrap", "(Ljava/lang/CharSequence;II)Ljava/nio/CharBuffer;", ACC_PUBLIC | ACC_STATIC, cb_wrap_seq);
    vm.reg_method("Ljava/nio/CharBuffer;", "allocate", "(I)Ljava/nio/CharBuffer;", ACC_PUBLIC | ACC_STATIC, cb_allocate);
    vm.reg_method("Ljava/nio/CharBuffer;", "position", "()I", ACC_PUBLIC, cb_position_get);
    vm.reg_method("Ljava/nio/CharBuffer;", "position", "(I)Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_position_set);
    vm.reg_method("Ljava/nio/CharBuffer;", "position", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, cb_position_set);
    vm.reg_method("Ljava/nio/CharBuffer;", "limit", "()I", ACC_PUBLIC, cb_limit_get);
    vm.reg_method("Ljava/nio/CharBuffer;", "limit", "(I)Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_limit_set);
    vm.reg_method("Ljava/nio/CharBuffer;", "limit", "(I)Ljava/nio/Buffer;", ACC_PUBLIC, cb_limit_set);
    vm.reg_method("Ljava/nio/CharBuffer;", "capacity", "()I", ACC_PUBLIC, cb_capacity);
    vm.reg_method("Ljava/nio/CharBuffer;", "remaining", "()I", ACC_PUBLIC, cb_remaining);
    vm.reg_method("Ljava/nio/CharBuffer;", "hasRemaining", "()Z", ACC_PUBLIC, cb_has_remaining);
    vm.reg_method("Ljava/nio/CharBuffer;", "flip", "()Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_flip);
    vm.reg_method("Ljava/nio/CharBuffer;", "flip", "()Ljava/nio/Buffer;", ACC_PUBLIC, cb_flip);
    vm.reg_method("Ljava/nio/CharBuffer;", "clear", "()Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_clear);
    vm.reg_method("Ljava/nio/CharBuffer;", "clear", "()Ljava/nio/Buffer;", ACC_PUBLIC, cb_clear);
    vm.reg_method("Ljava/nio/CharBuffer;", "rewind", "()Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_rewind);
    vm.reg_method("Ljava/nio/CharBuffer;", "rewind", "()Ljava/nio/Buffer;", ACC_PUBLIC, cb_rewind);
    vm.reg_method("Ljava/nio/CharBuffer;", "slice", "()Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_slice);
    vm.reg_method("Ljava/nio/CharBuffer;", "get", "()C", ACC_PUBLIC, cb_get);
    vm.reg_method("Ljava/nio/CharBuffer;", "put", "(IC)Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_put_at);
    vm.reg_method("Ljava/nio/CharBuffer;", "put", "(C)Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_put_at);
    vm.reg_method("Ljava/nio/CharBuffer;", "array", "()[C", ACC_PUBLIC, cb_array);
    vm.reg_method("Ljava/nio/CharBuffer;", "arrayOffset", "()I", ACC_PUBLIC, cb_array_offset);
    vm.reg_method("Ljava/nio/CharBuffer;", "hasArray", "()Z", ACC_PUBLIC, cb_has_array);
    vm.reg_method("Ljava/nio/CharBuffer;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, cb_to_string);
    vm.reg_method("Ljava/nio/CharBuffer;", "charAt", "(I)C", ACC_PUBLIC, cb_char_at);
    vm.reg_method("Ljava/nio/CharBuffer;", "length", "()I", ACC_PUBLIC, cb_length);
    vm.reg_method("Ljava/nio/CharBuffer;", "subSequence", "(II)Ljava/lang/CharSequence;", ACC_PUBLIC, cb_subsequence);
    vm.reg_method("Ljava/nio/CharBuffer;", "subSequence", "(II)Ljava/nio/CharBuffer;", ACC_PUBLIC, cb_subsequence);
    vm.reg_method("Ljava/nio/CharBuffer;", "read", "(Ljava/nio/CharBuffer;)I", ACC_PUBLIC, zero_i);

    // CoderResult / CodingErrorAction / exceptions
    vm.reg_class("Ljava/nio/charset/CoderResult;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/nio/charset/CoderResult;", "kind", "Ljava/lang/String;");
    vm.reg_static_field("Ljava/nio/charset/CoderResult;", "UNDERFLOW", "Ljava/nio/charset/CoderResult;");
    vm.reg_static_field("Ljava/nio/charset/CoderResult;", "OVERFLOW", "Ljava/nio/charset/CoderResult;");
    let uf = coder_result(vm, "underflow").unwrap_or(0);
    let of = coder_result(vm, "overflow").unwrap_or(0);
    let _ = vm.set_static_field("Ljava/nio/charset/CoderResult;", "UNDERFLOW", Val::Ref(uf));
    let _ = vm.set_static_field("Ljava/nio/charset/CoderResult;", "OVERFLOW", Val::Ref(of));
    vm.reg_method("Ljava/nio/charset/CoderResult;", "isUnderflow", "()Z", ACC_PUBLIC, cr_is_underflow);
    vm.reg_method("Ljava/nio/charset/CoderResult;", "isOverflow", "()Z", ACC_PUBLIC, cr_is_overflow);
    vm.reg_method("Ljava/nio/charset/CoderResult;", "throwException", "()V", ACC_PUBLIC, cr_throw_exception);
    vm.reg_method("Ljava/nio/charset/CoderResult;", "malformedForLength", "(I)Ljava/nio/charset/CoderResult;", ACC_PUBLIC | ACC_STATIC, cr_is_overflow);

    vm.reg_class("Ljava/nio/charset/CodingErrorAction;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    for a in ["REPORT", "IGNORE", "REPLACE"] {
        vm.reg_static_field("Ljava/nio/charset/CodingErrorAction;", a, "Ljava/nio/charset/CodingErrorAction;");
        let o = vm.alloc_obj("Ljava/nio/charset/CodingErrorAction;").unwrap_or(0);
        let _ = vm.set_static_field("Ljava/nio/charset/CodingErrorAction;", a, Val::Ref(o));
    }
    for e in ["Ljava/nio/charset/CharacterCodingException;", "Ljava/nio/charset/MalformedInputException;", "Ljava/nio/charset/UnmappableCharacterException;"] {
        vm.reg_class(e, Some("Ljava/io/IOException;"), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, noop);
        vm.reg_method(e, "<init>", "(I)V", ACC_PUBLIC, noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
    }
    vm.reg_method("Ljava/nio/charset/CharacterCodingException;", "<init>", "()V", ACC_PUBLIC, noop);

    // CharsetDecoder
    vm.reg_class("Ljava/nio/charset/CharsetDecoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/charset/CharsetDecoder;", "cs", "Ljava/nio/charset/Charset;");
    vm.reg_inst_field("Ljava/nio/charset/CharsetDecoder;", "replace", "I");
    vm.reg_inst_field("Ljava/nio/charset/CharsetDecoder;", "stateful", "B");
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "charset", "()Ljava/nio/charset/Charset;", ACC_PUBLIC, decoder_charset);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "onMalformedInput", "(Ljava/nio/charset/CodingErrorAction;)Ljava/nio/charset/CharsetDecoder;", ACC_PUBLIC, decoder_identity);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "onUnmappableCharacter", "(Ljava/nio/charset/CodingErrorAction;)Ljava/nio/charset/CharsetDecoder;", ACC_PUBLIC, decoder_identity);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "replaceWith", "(Ljava/lang/String;)Ljava/nio/charset/CharsetDecoder;", ACC_PUBLIC, decoder_identity);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "reset", "()Ljava/nio/charset/CharsetDecoder;", ACC_PUBLIC, decoder_reset);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "decode", "(Ljava/nio/ByteBuffer;Ljava/nio/CharBuffer;Z)Ljava/nio/charset/CoderResult;", ACC_PUBLIC, decoder_decode3);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "decode", "(Ljava/nio/ByteBuffer;)Ljava/nio/CharBuffer;", ACC_PUBLIC, decoder_decode1);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "malformedInputAction", "()Ljava/nio/charset/CodingErrorAction;", ACC_PUBLIC, zero_i);
    vm.reg_method("Ljava/nio/charset/CharsetDecoder;", "unmappableCharacterAction", "()Ljava/nio/charset/CodingErrorAction;", ACC_PUBLIC, zero_i);

    // CharsetEncoder
    vm.reg_class("Ljava/nio/charset/CharsetEncoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/nio/charset/CharsetEncoder;", "cs", "Ljava/nio/charset/Charset;");
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "charset", "()Ljava/nio/charset/Charset;", ACC_PUBLIC, encoder_charset);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "onMalformedInput", "(Ljava/nio/charset/CodingErrorAction;)Ljava/nio/charset/CharsetEncoder;", ACC_PUBLIC, encoder_identity);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "onUnmappableCharacter", "(Ljava/nio/charset/CodingErrorAction;)Ljava/nio/charset/CharsetEncoder;", ACC_PUBLIC, encoder_identity);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "maxBytesPerChar", "()F", ACC_PUBLIC, encoder_max_bytes);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "canEncode", "(C)Z", ACC_PUBLIC, encoder_can_encode);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "canEncode", "(Ljava/lang/CharSequence;)Z", ACC_PUBLIC, encoder_can_encode);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "encode", "(Ljava/nio/CharBuffer;Ljava/nio/ByteBuffer;Z)Ljava/nio/charset/CoderResult;", ACC_PUBLIC, encoder_encode3);
    vm.reg_method("Ljava/nio/charset/CharsetEncoder;", "encode", "(Ljava/nio/CharBuffer;)Ljava/nio/ByteBuffer;", ACC_PUBLIC, encoder_encode1);

    // Charset extra methods
    vm.reg_method("Ljava/nio/charset/Charset;", "newDecoder", "()Ljava/nio/charset/CharsetDecoder;", ACC_PUBLIC, charset_new_decoder);
    vm.reg_method("Ljava/nio/charset/Charset;", "newEncoder", "()Ljava/nio/charset/CharsetEncoder;", ACC_PUBLIC, charset_new_encoder);
    vm.reg_method("Ljava/nio/charset/Charset;", "displayName", "()Ljava/lang/String;", ACC_PUBLIC, charset_display_name);
    vm.reg_method("Ljava/nio/charset/Charset;", "isSupported", "(Ljava/lang/String;)Z", ACC_PUBLIC | ACC_STATIC, charset_is_supported);
    vm.reg_method("Ljava/nio/charset/Charset;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, charset_equals);
    vm.reg_method("Ljava/nio/charset/Charset;", "encode", "(Ljava/lang/String;)Ljava/nio/ByteBuffer;", ACC_PUBLIC, zero_i);
}

fn buf_elem_size(vm: &Vm, r: u32) -> usize {
    match vm.class_of(r).map(String::from).unwrap_or_default().as_str() {
        "Ljava/nio/ShortBuffer;" => 2,
        "Ljava/nio/IntBuffer;" | "Ljava/nio/FloatBuffer;" => 4,
        "Ljava/nio/LongBuffer;" | "Ljava/nio/DoubleBuffer;" => 8,
        _ => 4,
    }
}
fn make_typed_view(vm: &mut Vm, src: u32, target: &str) -> Result<Val, VmError> {
    let esz = match target { "Ljava/nio/ShortBuffer;" => 2usize, "Ljava/nio/LongBuffer;" | "Ljava/nio/DoubleBuffer;" => 8, _ => 4 };
    let hb = vm.get_instance_field(src, "hb").unwrap_or(Val::Ref(0));
    let byte_pos = buf_pos(vm, src);
    let byte_lim = buf_lim(vm, src);
    let byte_cap = buf_cap(vm, src);
    let little = if buf_little(vm, src) { 1 } else { 0 };
    let o = vm.alloc_obj(target)?;
    vm.set_instance_field(o, "hb", hb)?;
    vm.set_instance_field(o, "off", Val::Int(byte_pos as i32))?;
    vm.set_instance_field(o, "pos", Val::Int(0))?;
    let rem = byte_lim.saturating_sub(byte_pos) / esz;
    vm.set_instance_field(o, "lim", Val::Int(rem as i32))?;
    vm.set_instance_field(o, "cap", Val::Int((byte_cap.saturating_sub(byte_pos) / esz) as i32))?;
    vm.set_instance_field(o, "little", Val::Int(little))?;
    Ok(Val::Ref(o))
}
fn buf_as_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { make_typed_view(vm, args[0].as_ref(), "Ljava/nio/IntBuffer;") }
fn buf_as_short(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { make_typed_view(vm, args[0].as_ref(), "Ljava/nio/ShortBuffer;") }
fn buf_as_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { make_typed_view(vm, args[0].as_ref(), "Ljava/nio/LongBuffer;") }
fn buf_as_float(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { make_typed_view(vm, args[0].as_ref(), "Ljava/nio/FloatBuffer;") }
fn buf_as_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { make_typed_view(vm, args[0].as_ref(), "Ljava/nio/DoubleBuffer;") }
fn typed_byte_off(vm: &Vm, r: u32) -> usize { vm.get_instance_field(r, "off").map(|v| v.as_int().max(0) as usize).unwrap_or(0) }
fn typed_elem(vm: &Vm, r: u32, idx: usize) -> Vec<u8> {
    let esz = buf_elem_size(vm, r);
    let off = typed_byte_off(vm, r) + idx * esz;
    let data = buf_bytes(vm, r);
    let mut out = vec![0u8; esz];
    for i in 0..esz { out[i] = data.get(off + i).copied().unwrap_or(0); }
    out
}
fn typed_put_elem(vm: &mut Vm, r: u32, idx: usize, val: &[u8]) -> Result<(), VmError> {
    let esz = buf_elem_size(vm, r);
    let off = typed_byte_off(vm, r) + idx * esz;
    for (i, b) in val.iter().enumerate() { set_buf_byte(vm, r, off + i, *b)?; }
    Ok(())
}
fn typed_decode(vm: &Vm, r: u32, bytes: &[u8]) -> Val {
    let little = buf_little(vm, r);
    match buf_elem_size(vm, r) {
        2 => { let a = [bytes[0], bytes[1]]; Val::Int((if little { i16::from_le_bytes(a) } else { i16::from_be_bytes(a) }) as i32) }
        4 => {
            let cls = vm.class_of(r).map(String::from).unwrap_or_default();
            let a = [bytes[0], bytes[1], bytes[2], bytes[3]];
            let u = if little { u32::from_le_bytes(a) } else { u32::from_be_bytes(a) };
            if cls == "Ljava/nio/FloatBuffer;" { Val::Float(f32::from_bits(u)) } else { Val::Int(u as i32) }
        }
        _ => {
            let cls = vm.class_of(r).map(String::from).unwrap_or_default();
            let a = [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]];
            let u = if little { u64::from_le_bytes(a) } else { u64::from_be_bytes(a) };
            if cls == "Ljava/nio/DoubleBuffer;" { Val::Double(f64::from_bits(u)) } else { Val::Long(u as i64) }
        }
    }
}
fn typed_encode(vm: &Vm, r: u32, v: Val) -> Vec<u8> {
    let little = buf_little(vm, r);
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    match buf_elem_size(vm, r) {
        2 => { let x = v.as_int() as u16; if little { x.to_le_bytes().to_vec() } else { x.to_be_bytes().to_vec() } }
        4 => {
            let x = if cls == "Ljava/nio/FloatBuffer;" { v.as_float().to_bits() } else { v.as_int() as u32 };
            if little { x.to_le_bytes().to_vec() } else { x.to_be_bytes().to_vec() }
        }
        _ => {
            let x = if cls == "Ljava/nio/DoubleBuffer;" { v.as_double().to_bits() } else { v.as_long() as u64 };
            if little { x.to_le_bytes().to_vec() } else { x.to_be_bytes().to_vec() }
        }
    }
}
fn buf_typed_duplicate(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let src = a[0].as_ref();
    let cls = vm.class_of(src).map(String::from).unwrap_or_default();
    let o = vm.alloc_obj(&cls)?;
    for f in ["hb", "off", "pos", "lim", "cap", "little"] {
        if let Ok(v) = vm.get_instance_field(src, f) { let _ = vm.set_instance_field(o, f, v); }
    }
    Ok(Val::Ref(o))
}
fn buf_typed_get(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r);
    if pos >= buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferUnderflowException;", "buffer underflow")); }
    let bytes = typed_elem(vm, r, pos);
    vm.set_instance_field(r, "pos", Val::Int((pos + 1) as i32))?;
    Ok(typed_decode(vm, r, &bytes))
}
fn buf_typed_get_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    let bytes = typed_elem(vm, r, idx);
    Ok(typed_decode(vm, r, &bytes))
}
fn buf_typed_put(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let pos = buf_pos(vm, r);
    if pos >= buf_lim(vm, r) { return Err(vm.make_exception("Ljava/nio/BufferOverflowException;", "buffer overflow")); }
    let bytes = typed_encode(vm, r, a.get(1).copied().unwrap_or(Val::Int(0)));
    typed_put_elem(vm, r, pos, &bytes)?;
    vm.set_instance_field(r, "pos", Val::Int((pos + 1) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_typed_put_at(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let idx = a[1].as_int().max(0) as usize;
    let bytes = typed_encode(vm, r, a.get(2).copied().unwrap_or(Val::Int(0)));
    typed_put_elem(vm, r, idx, &bytes)?;
    Ok(Val::Ref(r))
}
fn buf_typed_get_arr(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let arr = a[1].as_ref();
    let n = match vm.obj(arr)?.data { ObjData::Array(ref v) => v.len(), _ => 0 };
    let pos = buf_pos(vm, r);
    let cnt = n.min(buf_lim(vm, r).saturating_sub(pos));
    for i in 0..cnt {
        let bytes = typed_elem(vm, r, pos + i);
        let v = typed_decode(vm, r, &bytes);
        if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + cnt) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_typed_get_arr_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let arr = a[1].as_ref();
    let off = a[2].as_int().max(0) as usize; let len = a[3].as_int().max(0) as usize;
    let pos = buf_pos(vm, r);
    let cnt = len.min(buf_lim(vm, r).saturating_sub(pos));
    for i in 0..cnt {
        let bytes = typed_elem(vm, r, pos + i);
        let v = typed_decode(vm, r, &bytes);
        if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { if off + i < av.len() { av[off + i] = v; } }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + cnt) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_typed_put_arr(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let arr = a[1].as_ref();
    let vals: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref v) => v.clone(), _ => Vec::new() };
    let pos = buf_pos(vm, r);
    let cnt = vals.len().min(buf_lim(vm, r).saturating_sub(pos));
    for i in 0..cnt {
        let bytes = typed_encode(vm, r, vals[i]);
        typed_put_elem(vm, r, pos + i, &bytes)?;
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + cnt) as i32))?;
    Ok(Val::Ref(r))
}
fn buf_typed_put_arr_range(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref(); let arr = a[1].as_ref();
    let off = a[2].as_int().max(0) as usize; let len = a[3].as_int().max(0) as usize;
    let vals: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref v) => v.clone(), _ => Vec::new() };
    let pos = buf_pos(vm, r);
    let cnt = len.min(buf_lim(vm, r).saturating_sub(pos)).min(vals.len().saturating_sub(off));
    for i in 0..cnt {
        let bytes = typed_encode(vm, r, vals[off + i]);
        typed_put_elem(vm, r, pos + i, &bytes)?;
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + cnt) as i32))?;
    Ok(Val::Ref(r))
}

fn file_list_files_filter(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let filt = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let names = vm.host.fs_list(&p);
    let mut out: Vec<Val> = Vec::new();
    for n in names.iter() {
        let f = vm.alloc_obj("Ljava/io/File;")?;
        let child = if p.ends_with('/') { format!("{}{}", p, n) } else { format!("{}/{}", p, n) };
        let s = vm.alloc_string(&child);
        vm.set_instance_field(f, "path", Val::Ref(s))?;
        if filt != 0 {
            let ns = vm.alloc_string(n);
            let ok = vm.invoke_virtual(filt, "accept(Ljava/io/File;Ljava/lang/String;)Z", &[Val::Ref(f), Val::Ref(ns)]).map(|v| v.as_int() != 0).unwrap_or(false);
            if !ok { continue; }
        }
        out.push(Val::Ref(f));
    }
    let arr = vm.alloc_array("[Ljava/io/File;", out.len(), Val::Ref(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { for (i, x) in out.iter().enumerate() { v[i] = *x; } }
    Ok(Val::Ref(arr))
}
fn file_list_files_ffilter(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let filt = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let names = vm.host.fs_list(&p);
    let mut out: Vec<Val> = Vec::new();
    for n in names.iter() {
        let f = vm.alloc_obj("Ljava/io/File;")?;
        let child = if p.ends_with('/') { format!("{}{}", p, n) } else { format!("{}/{}", p, n) };
        let s = vm.alloc_string(&child);
        vm.set_instance_field(f, "path", Val::Ref(s))?;
        if filt != 0 {
            let ok = vm.invoke_virtual(filt, "accept(Ljava/io/File;)Z", &[Val::Ref(f)]).map(|v| v.as_int() != 0).unwrap_or(false);
            if !ok { continue; }
        }
        out.push(Val::Ref(f));
    }
    let arr = vm.alloc_array("[Ljava/io/File;", out.len(), Val::Ref(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { for (i, x) in out.iter().enumerate() { v[i] = *x; } }
    Ok(Val::Ref(arr))
}
fn file_list_filter(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let filt = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let names = vm.host.fs_list(&p);
    let mut out: Vec<Val> = Vec::new();
    for n in names.iter() {
        if filt != 0 {
            let f = vm.alloc_obj("Ljava/io/File;")?;
            let child = if p.ends_with('/') { format!("{}{}", p, n) } else { format!("{}/{}", p, n) };
            let s = vm.alloc_string(&child);
            vm.set_instance_field(f, "path", Val::Ref(s))?;
            let ns = vm.alloc_string(n);
            let ok = vm.invoke_virtual(filt, "accept(Ljava/io/File;Ljava/lang/String;)Z", &[Val::Ref(f), Val::Ref(ns)]).map(|v| v.as_int() != 0).unwrap_or(false);
            if !ok { continue; }
        }
        let s = vm.alloc_string(n);
        out.push(Val::Ref(s));
    }
    let arr = vm.alloc_array("[Ljava/lang/String;", out.len(), Val::Ref(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { for (i, x) in out.iter().enumerate() { v[i] = *x; } }
    Ok(Val::Ref(arr))
}

fn file_to_path(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let p = file_path(vm, a[0].as_ref());
    let o = vm.alloc_obj("Ljava/nio/file/Path;")?;
    let s = vm.alloc_string(&p);
    vm.set_instance_field(o, "path", Val::Ref(s))?;
    Ok(Val::Ref(o))
}
fn nio_path_identity(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(a[0]) }
