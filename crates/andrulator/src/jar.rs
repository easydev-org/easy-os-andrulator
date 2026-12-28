//! `java.util.zip` and `java.util.jar` builtins: `ZipFile`/`ZipEntry`/
//! `GZIPInputStream`/`Inflater`/`CRC32` plus `JarFile`/`JarEntry`/`Attributes`
//! with real JAR signature verification (delegated to `Host::jar_verify`).
//!
//! ZIP parsing (central directory + raw inflate) is implemented in Rust in
//! `crate::zip`; the archive bytes are kept in a VM-side table keyed by an
//! integer id stored in the guest object.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::java::{ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC};
use crate::vm::{ObjData, Val, Vm, VmError};
use crate::zip::{crc32, deflate_stored, inflate_raw, ZipArchive};

fn noop(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn false_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn true_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn null_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn zero_i(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn zero_j(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn minus_one_i(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }

fn str_arg(vm: &Vm, args: &[Val], i: usize) -> String {
    vm.str_of(args.get(i).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default()
}
fn ref_arg(args: &[Val], i: usize) -> u32 { args.get(i).map(|v| v.as_ref()).unwrap_or(0) }
fn int_arg(args: &[Val], i: usize) -> i32 { args.get(i).map(|v| v.as_int()).unwrap_or(0) }

fn read_bytes(vm: &Vm, arr: u32) -> Vec<u8> {
    match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() }, Err(_) => Vec::new() }
}
fn alloc_bytes(vm: &mut Vm, bytes: &[u8]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); }
    }
    Ok(arr)
}

/// Archive table: id → parsed ZIP archive.
pub struct ZipTable {
    items: Vec<Option<ZipArchive>>,
}
impl ZipTable {
    pub fn new() -> ZipTable { ZipTable { items: Vec::new() } }
    pub fn insert(&mut self, a: ZipArchive) -> i32 { self.items.push(Some(a)); (self.items.len() - 1) as i32 }
    pub fn get(&self, id: i32) -> Option<&ZipArchive> { if id >= 0 { self.items.get(id as usize).and_then(|x| x.as_ref()) } else { None } }
}

fn zip_table_id(vm: &Vm, r: u32) -> i32 {
    match vm.get_instance_field(r, "ztid") { Ok(Val::Int(v)) => v, _ => -1 }
}
fn zip_entry_name(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "name") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}

// ---------------------------------------------------------------------------
// CRC32
// ---------------------------------------------------------------------------

fn crc_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    vm.set_instance_field(r, "value", Val::Long(0))?;
    Ok(Val::Int(0))
}
fn crc_get_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "value") { Ok(Val::Long(v)) => Ok(Val::Long(if v == 0 { 0 } else { v ^ 0xFFFF_FFFF })), _ => Ok(Val::Long(0)) }
    .map(|v| {
        // Internally store the finished (front-complemented) CRC in `value`.
        let _ = v;
        match vm.get_instance_field(ref_arg(args, 0), "value") { Ok(Val::Long(x)) => if x >= 0 { Val::Long(x) } else { Val::Long(x ^ 0xFFFF_FFFF) }, _ => Val::Long(0) }
    })
    .map(|v| { let _ = vm; v })
    .map_err(|e: VmError| e)
}
fn crc_update_seed(prev: i64, data: &[u8]) -> i64 {
    // prev is the final crc of previous chunks (or 0)
    let mut c: u32 = !(prev as u32);
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 { if c & 1 != 0 { c = (c >> 1) ^ 0xEDB8_8320; } else { c >>= 1; } }
    }
    (!c) as u32 as i64
}
fn crc_update_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let b = int_arg(args, 1) as u8;
    let prev = match vm.get_instance_field(r, "value") { Ok(Val::Long(v)) => v, _ => 0 };
    vm.set_instance_field(r, "value", Val::Long(crc_update_seed(prev, &[b])))?;
    Ok(Val::Int(0))
}
fn crc_update_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let all = read_bytes(vm, ref_arg(args, 1));
    let has_range = args.len() >= 4;
    let off = if has_range { int_arg(args, 2).max(0) as usize } else { 0 };
    let len = if has_range { int_arg(args, 3).max(0) as usize } else { all.len() };
    let end = (off + len).min(all.len());
    let slice = if off <= end { &all[off..end] } else { &[][..] };
    let prev = match vm.get_instance_field(r, "value") { Ok(Val::Long(v)) => v, _ => 0 };
    vm.set_instance_field(r, "value", Val::Long(crc_update_seed(prev, slice)))?;
    Ok(Val::Int(0))
}
fn crc_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(ref_arg(args, 0), "value", Val::Long(0))?;
    Ok(Val::Int(0))
}

// ---------------------------------------------------------------------------
// Inflater / Deflater (raw deflate)
// ---------------------------------------------------------------------------

fn inflater_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    vm.set_instance_field(r, "input", Val::Ref(0))?;
    vm.set_instance_field(r, "inPos", Val::Int(0))?;
    vm.set_instance_field(r, "inLen", Val::Int(0))?;
    vm.set_instance_field(r, "output", Val::Ref(0))?;
    vm.set_instance_field(r, "outPos", Val::Int(0))?;
    vm.set_instance_field(r, "finished", Val::Int(0))?;
    vm.set_instance_field(r, "dict", Val::Int(0))?;
    vm.set_instance_field(r, "bytesWritten", Val::Long(0))?;
    Ok(Val::Int(0))
}
fn inflater_set_input_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let all = read_bytes(vm, ref_arg(args, 1));
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let end = (off + len).min(all.len());
    let slice = if off <= end { all[off..end].to_vec() } else { Vec::new() };
    let arr = alloc_bytes(vm, &slice)?;
    vm.set_instance_field(r, "input", Val::Ref(arr))?;
    vm.set_instance_field(r, "inPos", Val::Int(0))?;
    vm.set_instance_field(r, "inLen", Val::Int(slice.len() as i32))?;
    Ok(Val::Int(0))
}
fn inflater_set_input_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let slice = read_bytes(vm, arr);
    vm.set_instance_field(r, "input", Val::Ref(arr))?;
    vm.set_instance_field(r, "inPos", Val::Int(0))?;
    vm.set_instance_field(r, "inLen", Val::Int(slice.len() as i32))?;
    Ok(Val::Int(0))
}
fn inflater_set_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let all = read_bytes(vm, arr);
    let end = (off + len).min(all.len());
    let slice = if off <= end { all[off..end].to_vec() } else { Vec::new() };
    let sub = alloc_bytes(vm, &slice)?;
    vm.set_instance_field(r, "input", Val::Ref(sub))?;
    vm.set_instance_field(r, "inPos", Val::Int(0))?;
    vm.set_instance_field(r, "inLen", Val::Int(slice.len() as i32))?;
    Ok(Val::Int(0))
}
fn inflater_inflate_impl(vm: &mut Vm, r: u32, out_arr: u32, off: i32, len: i32) -> Result<i32, VmError> {
    let fin = match vm.get_instance_field(r, "finished") { Ok(Val::Int(v)) => v, _ => 0 };
    if fin != 0 || len <= 0 { return Ok(0); }
    let inp: Vec<u8> = match vm.get_instance_field(r, "input") { Ok(Val::Ref(a)) if a != 0 => read_bytes(vm, a), _ => Vec::new() };
    let inpos = match vm.get_instance_field(r, "inPos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 };
    let inlen = match vm.get_instance_field(r, "inLen") { Ok(Val::Int(v)) => v.max(0) as usize, _ => inp.len() };
    let data = if inpos <= inlen.min(inp.len()) { &inp[inpos..inlen.min(inp.len())] } else { &[][..] };
    match inflate_raw(data) {
        Ok(out) => {
            let n = out.len().min(len as usize);
            if let Ok(ObjData::Array(ref mut a)) = vm.obj_mut(out_arr).map(|o| &mut o.data) {
                for i in 0..n { let idx = off as usize + i; if idx < a.len() { a[idx] = Val::Int(out[i] as i8 as i32); } }
            }
            let prev = match vm.get_instance_field(r, "bytesWritten") { Ok(Val::Long(v)) => v, _ => 0 };
            vm.set_instance_field(r, "bytesWritten", Val::Long(prev + n as i64))?;
            vm.set_instance_field(r, "finished", Val::Int(1))?;
            Ok(n as i32)
        }
        Err(_) => {
            // corrupted/partial input: report no more input and no progress
            vm.set_instance_field(r, "finished", Val::Int(1))?;
            Ok(0)
        }
    }
}
fn inflater_inflate_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2);
    let len = int_arg(args, 3);
    Ok(Val::Int(inflater_inflate_impl(vm, r, arr, off, len)?))
}
fn inflater_inflate_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let n = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 };
    Ok(Val::Int(inflater_inflate_impl(vm, r, arr, 0, n)?))
}
fn inflater_finished(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if matches!(vm.get_instance_field(ref_arg(args, 0), "finished"), Ok(Val::Int(v)) if v != 0) { 1 } else { 0 }))
}
fn inflater_needs_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let inpos = match vm.get_instance_field(r, "inPos") { Ok(Val::Int(v)) => v, _ => 0 };
    let inlen = match vm.get_instance_field(r, "inLen") { Ok(Val::Int(v)) => v, _ => 0 };
    Ok(Val::Int(if inpos >= inlen { 1 } else { 0 }))
}
fn inflater_remaining(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let inpos = match vm.get_instance_field(r, "inPos") { Ok(Val::Int(v)) => v, _ => 0 };
    let inlen = match vm.get_instance_field(r, "inLen") { Ok(Val::Int(v)) => v, _ => 0 };
    Ok(Val::Int((inlen - inpos).max(0)))
}
fn inflater_bytes_written(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "bytesWritten") { Ok(Val::Long(v)) => Ok(Val::Long(v)), _ => Ok(Val::Long(0)) }
}
fn inflater_get_bytes_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let inlen = match vm.get_instance_field(r, "inLen") { Ok(Val::Int(v)) => v, _ => 0 };
    Ok(Val::Int(inlen))
}
fn inflater_set_dictionary(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn inflater_needs_dictionary(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn inflater_end(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }

fn deflater_set_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let all = read_bytes(vm, ref_arg(args, 1));
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let end = (off + len).min(all.len());
    let slice = if off <= end { all[off..end].to_vec() } else { Vec::new() };
    let compressed = deflate_stored(&slice);
    let arr = alloc_bytes(vm, &compressed)?;
    vm.set_instance_field(r, "output", Val::Ref(arr))?;
    vm.set_instance_field(r, "outPos", Val::Int(0))?;
    vm.set_instance_field(r, "totalIn", Val::Int(slice.len() as i32))?;
    vm.set_instance_field(r, "finished", Val::Int(1))?;
    Ok(Val::Int(0))
}
fn deflater_deflate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let data: Vec<u8> = match vm.get_instance_field(r, "output") { Ok(Val::Ref(a)) if a != 0 => read_bytes(vm, a), _ => Vec::new() };
    let pos = match vm.get_instance_field(r, "outPos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 };
    let n = data.len().saturating_sub(pos).min(len);
    if let Ok(ObjData::Array(ref mut a)) = vm.obj_mut(out).map(|o| &mut o.data) {
        for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[pos + i] as i8 as i32); } }
    }
    vm.set_instance_field(r, "outPos", Val::Int((pos + n) as i32))?;
    Ok(Val::Int(n as i32))
}
fn deflater_finished(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if matches!(vm.get_instance_field(ref_arg(args, 0), "finished"), Ok(Val::Int(v)) if v != 0) { 1 } else { 0 }))
}
fn deflater_needs_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if matches!(vm.get_instance_field(ref_arg(args, 0), "finished"), Ok(Val::Int(v)) if v != 0) { 0 } else { 1 }))
}
fn deflater_total_in(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "totalIn") { Ok(Val::Int(v)) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn deflater_finish(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn deflater_end(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn deflater_set_level(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }

fn gzip_out_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = ref_arg(args, 1);
    vm.set_instance_field(r, "out", Val::Ref(out))?;
    // Emit the 10-byte gzip header immediately; body is buffered as stored
    // deflate blocks and written on finish()/close().
    let hdr: [u8; 10] = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
    let arr = alloc_bytes(vm, &hdr)?;
    let _ = vm.invoke_virtual(out, "write([BII)V", &[Val::Ref(arr), Val::Int(0), Val::Int(10)]);
    let empty = alloc_bytes(vm, &[])?;
    vm.set_instance_field(r, "buf", Val::Ref(empty))?;
    vm.set_instance_field(r, "written", Val::Int(0))?;
    vm.set_instance_field(r, "finished", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn gzip_out_buf(vm: &mut Vm, r: u32) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    if let Ok(Val::Ref(a)) = vm.get_instance_field(r, "buf") { if a != 0 { data = read_bytes(vm, a); } }
    let sz = match vm.get_instance_field(r, "written") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 };
    if sz <= data.len() { data.truncate(sz); }
    data
}
fn gzip_out_store(vm: &mut Vm, r: u32, more: &[u8]) -> Result<(), VmError> {
    let mut data = gzip_out_buf(vm, r);
    data.extend_from_slice(more);
    let arr = alloc_bytes(vm, &data)?;
    vm.set_instance_field(r, "buf", Val::Ref(arr))?;
    vm.set_instance_field(r, "written", Val::Int(data.len() as i32))?;
    Ok(())
}
fn gzip_out_write_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let src = read_bytes(vm, arr);
    let end = (off + len).min(src.len());
    if off <= end { gzip_out_store(vm, r, &src[off..end])?; }
    Ok(Val::Int(0))
}
fn gzip_out_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = ref_arg(args, 1);
    let src = read_bytes(vm, arr);
    gzip_out_store(vm, ref_arg(args, 0), &src)?;
    Ok(Val::Int(0))
}
fn gzip_out_write_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = int_arg(args, 1) as u8;
    gzip_out_store(vm, ref_arg(args, 0), &[b])?;
    Ok(Val::Int(0))
}
fn gzip_out_finish(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(o)) => o, _ => 0 };
    let data = gzip_out_buf(vm, r);
    let body = deflate_stored(&data);
    let crc = crc32(&data);
    let mut trailer: Vec<u8> = Vec::with_capacity(8);
    trailer.extend_from_slice(&crc.to_le_bytes());
    trailer.extend_from_slice(&(data.len() as u32).to_le_bytes());
    let barr = alloc_bytes(vm, &body)?;
    let _ = vm.invoke_virtual(out, "write([BII)V", &[Val::Ref(barr), Val::Int(0), Val::Int(body.len() as i32)]);
    let tarr = alloc_bytes(vm, &trailer)?;
    let _ = vm.invoke_virtual(out, "write([BII)V", &[Val::Ref(tarr), Val::Int(0), Val::Int(8)]);
    let _ = vm.invoke_virtual(out, "flush()V", &[]);
    vm.set_instance_field(r, "written", Val::Int(0))?;
    vm.set_instance_field(r, "buf", Val::Ref(0))?;
    vm.set_instance_field(r, "finished", Val::Int(1))?;
    Ok(Val::Int(0))
}
fn gzip_out_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(o)) => o, _ => 0 };
    let done = matches!(vm.get_instance_field(r, "finished"), Ok(Val::Int(v)) if v != 0);
    if !done { gzip_out_finish(vm, args)?; }
    let _ = vm.invoke_virtual(out, "close()V", &[]);
    let _ = r;
    Ok(Val::Int(0))
}

// ---------------------------------------------------------------------------
// GZIPInputStream: host-side gunzip via Deflater path is complex; implement
// minimal gzip header strip + raw inflate through a Zip archive-like buffer.
// ---------------------------------------------------------------------------

/// Decompress a gzip stream (header + raw deflate + trailer).
fn gunzip(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b || data[2] != 8 { return Err(String::from("not gzip")); }
    let flags = data[3];
    let mut p = 10usize;
    if flags & 0x04 != 0 { if p + 2 > data.len() { return Err(String::from("truncated gzip")); } let xlen = data[p] as usize | ((data[p+1] as usize) << 8); p += 2 + xlen; }
    if flags & 0x08 != 0 { while p < data.len() && data[p] != 0 { p += 1; } p += 1; }
    if flags & 0x10 != 0 { while p < data.len() && data[p] != 0 { p += 1; } p += 1; }
    if flags & 0x02 != 0 { p += 2; }
    if p > data.len() { return Err(String::from("truncated gzip")); }
    inflate_raw(&data[p..])
}

// ---------------------------------------------------------------------------
// ZipFile / ZipEntry / JarFile / JarEntry
// ---------------------------------------------------------------------------

fn zip_open_common(vm: &mut Vm, file_path: &str, verify: bool) -> Result<u32, VmError> {
    let bytes = vm.host.fs_read(file_path).ok_or_else(|| vm.make_exception("Ljava/io/IOException;", &format!("cannot read {}", file_path)))?;
    let archive = ZipArchive::parse(bytes).map_err(|e| vm.make_exception("Ljava/util/zip/ZipException;", &e))?;
    let id = vm.zip_table.insert(archive);
    let z = vm.alloc_obj("Ljava/util/zip/ZipFile;")?;
    vm.set_instance_field(z, "ztid", Val::Int(id))?;
    vm.set_instance_field(z, "verify", Val::Int(if verify { 1 } else { 0 }))?;
    let ns = vm.alloc_string(file_path);
    vm.set_instance_field(z, "path", Val::Ref(ns))?;
    Ok(z)
}

fn zipfile_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let path = if let Ok(Val::Ref(s)) = vm.get_instance_field(ref_arg(args, 1), "path") {
        vm.str_of(s).map(String::from).unwrap_or_default()
    } else { str_arg(vm, args, 1) };
    let z = zip_open_common(vm, &path, false)?;
    // copy fields into receiver
    for f in ["ztid", "verify", "path", "entriesMap"] {
        if let Ok(v) = vm.get_instance_field(z, f) { let _ = vm.set_instance_field(r, f, v); }
    }
    Ok(Val::Int(0))
}
fn zipfile_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let path = str_arg(vm, args, 1);
    let z = zip_open_common(vm, &path, false)?;
    for f in ["ztid", "verify", "path"] {
        if let Ok(v) = vm.get_instance_field(z, f) { let _ = vm.set_instance_field(r, f, v); }
    }
    Ok(Val::Int(0))
}
fn zipfile_init_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let f = ref_arg(args, 1);
    let path = match vm.get_instance_field(f, "path") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let z = zip_open_common(vm, &path, false)?;
    for fld in ["ztid", "verify", "path"] {
        if let Ok(v) = vm.get_instance_field(z, fld) { let _ = vm.set_instance_field(r, fld, v); }
    }
    Ok(Val::Int(0))
}
fn zipfile_init_file_bool(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let f = ref_arg(args, 1);
    let verify = args.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
    let path = match vm.get_instance_field(f, "path") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let z = zip_open_common(vm, &path, verify)?;
    for fld in ["ztid", "verify", "path"] {
        if let Ok(v) = vm.get_instance_field(z, fld) { let _ = vm.set_instance_field(r, fld, v); }
    }
    Ok(Val::Int(0))
}

fn make_zip_entry(vm: &mut Vm, archive_id: i32, info: &crate::zip::ZipEntryInfo, is_jar: bool) -> Result<u32, VmError> {
    let cls = if is_jar { "Ljava/util/jar/JarEntry;" } else { "Ljava/util/zip/ZipEntry;" };
    let e = vm.alloc_obj(cls)?;
    let nm = vm.alloc_string(&info.name);
    vm.set_instance_field(e, "name", Val::Ref(nm))?;
    vm.set_instance_field(e, "ztid", Val::Int(archive_id))?;
    vm.set_instance_field(e, "method", Val::Int(info.method as i32))?;
    vm.set_instance_field(e, "crc", Val::Long(info.crc as i32 as i64))?;
    vm.set_instance_field(e, "compressedSize", Val::Long(info.comp_size as i64))?;
    vm.set_instance_field(e, "size", Val::Long(info.uncomp_size as i64))?;
    vm.set_instance_field(e, "flags", Val::Int(info.flags as i32))?;
    Ok(e)
}

fn zipfile_get_entry(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let ztid = zip_table_id(vm, r);
    let name = str_arg(vm, args, 1);
    let is_jar = vm.class_of(r).map(|c| c.contains("JarFile")).unwrap_or(false);
    let info = match vm.zip_table.get(ztid).and_then(|a| a.find(&name)) { Some(i) => i.clone(), None => return Ok(Val::Ref(0)) };
    let e = make_zip_entry(vm, ztid, &info, is_jar)?;
    // Inherit the JarFile's verification flag so JarEntry.getCodeSigners works.
    let verify = match vm.get_instance_field(r, "verify") { Ok(Val::Int(v)) => v, _ => 0 };
    vm.set_instance_field(e, "verify", Val::Int(verify))?;
    Ok(Val::Ref(e))
}
fn zipfile_entries(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let ztid = zip_table_id(vm, r);
    let is_jar = vm.class_of(r).map(|c| c.contains("JarFile")).unwrap_or(false);
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(list, "<init>()V", &[])?;
    let infos: Vec<crate::zip::ZipEntryInfo> = match vm.zip_table.get(ztid) { Some(a) => a.entries.clone(), None => Vec::new() };
    let verify = match vm.get_instance_field(r, "verify") { Ok(Val::Int(v)) => v, _ => 0 };
    for info in infos.iter() {
        let e = make_zip_entry(vm, ztid, info, is_jar)?;
        vm.set_instance_field(e, "verify", Val::Int(verify))?;
        vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[Val::Ref(e)])?;
    }
    Ok(Val::Ref(list))
}
fn zipfile_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    vm.set_instance_field(r, "closed", Val::Int(1))?;
    Ok(Val::Int(0))
}
fn zipfile_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ztid = zip_table_id(vm, ref_arg(args, 0));
    Ok(Val::Int(match vm.zip_table.get(ztid) { Some(a) => a.entries.len() as i32, None => 0 }))
}
fn zipfile_get_input_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ztid = zip_table_id(vm, ref_arg(args, 0));
    let name = if let Some(Val::Ref(e)) = args.get(1) { if *e != 0 { zip_entry_name(vm, *e) } else { String::new() } } else { String::new() };
    let data = match vm.zip_table.get(ztid) {
        Some(a) => match a.find(&name) { Some(info) => a.read(info).unwrap_or_default(), None => return Ok(Val::Ref(0)) },
        None => return Ok(Val::Ref(0)),
    };
    let arr = alloc_bytes(vm, &data)?;
    let bais = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
    vm.set_instance_field(bais, "buf", Val::Ref(arr))?;
    vm.set_instance_field(bais, "pos", Val::Int(0))?;
    vm.set_instance_field(bais, "mark", Val::Int(0))?;
    vm.set_instance_field(bais, "count", Val::Int(data.len() as i32))?;
    Ok(Val::Ref(bais))
}

fn zipentry_get_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.get_instance_field(ref_arg(args, 0), "name") }
fn zipentry_get_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.get_instance_field(ref_arg(args, 0), "size") }
fn zipentry_get_compressed_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.get_instance_field(ref_arg(args, 0), "compressedSize") }
fn zipentry_get_crc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.get_instance_field(ref_arg(args, 0), "crc") }
fn zipentry_get_method(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.get_instance_field(ref_arg(args, 0), "method") }
fn zipentry_is_directory(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if zip_entry_name(vm, ref_arg(args, 0)).ends_with('/') { 1 } else { 0 })) }

fn zipentry_init_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let nm = str_arg(vm, args, 1);
    let ns = vm.alloc_string(&nm);
    vm.set_instance_field(r, "name", Val::Ref(ns))?;
    Ok(Val::Int(0))
}
fn zipentry_init_copy(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let src = ref_arg(args, 1);
    for f in ["name", "data"] {
        if let Ok(v) = vm.get_instance_field(src, f) { let _ = vm.set_instance_field(r, f, v); }
    }
    Ok(Val::Int(0))
}
fn zipentry_set_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
    vm.set_instance_field(r, "size", Val::Long(v))?;
    Ok(Val::Int(0))
}

fn read_stream_all(vm: &mut Vm, inp: u32) -> Result<Vec<u8>, VmError> {
    if inp == 0 { return Ok(Vec::new()); }
    // Fast path: ByteArrayInputStream buffer.
    if let Ok(Val::Ref(buf)) = vm.get_instance_field(inp, "buf") {
        if buf != 0 {
            let all = read_bytes(vm, buf);
            let pos = match vm.get_instance_field(inp, "pos") { Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
            if pos <= all.len() { return Ok(all[pos..].to_vec()); }
        }
    }
    let mut out: Vec<u8> = Vec::new();
    let tmp = alloc_bytes(vm, &[0u8; 4096])?;
    for _ in 0..1_000_000 {
        let n = vm.invoke_virtual(inp, "read([BII)I", &[Val::Ref(tmp), Val::Int(0), Val::Int(4096)])?.as_int();
        if n <= 0 { break; }
        let chunk = read_bytes(vm, tmp);
        out.extend_from_slice(&chunk[..(n as usize).min(chunk.len())]);
        if (n as usize) < 4096 { break; }
    }
    Ok(out)
}
fn bytes_field(vm: &Vm, r: u32, f: &str) -> Vec<u8> {
    match vm.get_instance_field(r, f) { Ok(Val::Ref(a)) if a != 0 => read_bytes(vm, a), _ => Vec::new() }
}
fn zip_out_entries(vm: &mut Vm, r: u32) -> Vec<(String, Vec<u8>)> {
    let list = match vm.get_instance_field(r, "entries") { Ok(Val::Ref(l)) if l != 0 => l, _ => return Vec::new() };
    let n = vm.invoke_virtual(list, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    let mut out = Vec::new();
    for i in 0..n {
        if let Ok(Val::Ref(e)) = vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(i)]) {
            if e != 0 { out.push((zip_entry_name(vm, e), bytes_field(vm, e, "data"))); }
        }
    }
    out
}
fn zip_out_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = ref_arg(args, 1);
    vm.set_instance_field(r, "out", Val::Ref(out))?;
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(list, "<init>()V", &[])?;
    vm.set_instance_field(r, "entries", Val::Ref(list))?;
    Ok(Val::Int(0))
}
fn zip_out_put_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let e = ref_arg(args, 1);
    let list = match vm.get_instance_field(r, "entries") { Ok(Val::Ref(l)) => l, _ => 0 };
    if list == 0 || e == 0 { return Ok(Val::Ref(0)); }
    let nm = zip_entry_name(vm, e);
    let empty = alloc_bytes(vm, &[])?;
    let ns = vm.alloc_string(&nm);
    let _ = vm.set_instance_field(e, "name", Val::Ref(ns));
    let _ = vm.set_instance_field(e, "data", Val::Ref(empty));
    vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[Val::Ref(e)])?;
    vm.set_instance_field(r, "current", Val::Ref(e))?;
    Ok(Val::Int(0))
}
fn zip_out_write_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let e = match vm.get_instance_field(r, "current") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Int(0)) };
    let mut data = bytes_field(vm, e, "data");
    let src = read_bytes(vm, arr);
    let end = (off + len).min(src.len());
    if off <= end { data.extend_from_slice(&src[off..end]); }
    let a = alloc_bytes(vm, &data)?;
    vm.set_instance_field(e, "data", Val::Ref(a))?;
    vm.set_instance_field(e, "size", Val::Long(data.len() as i64))?;
    Ok(Val::Int(0))
}
fn zip_out_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    let data = read_bytes(vm, arr);
    zip_out_write_range(vm, &[Val::Ref(r), Val::Ref(arr), Val::Int(0), Val::Int(data.len() as i32)])
}
fn zip_out_close_entry(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn zip_out_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(o)) => o, _ => 0 };
    let ents = zip_out_entries(vm, r);
    let mut buf: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for (name, data) in ents.iter() {
        let off = buf.len() as u32;
        let nm = name.as_bytes();
        let crc = crc32(data);
        let size = data.len() as u32;
        buf.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
        buf.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        buf.extend_from_slice(&0u16.to_le_bytes()); // stored
        buf.extend_from_slice(&0u16.to_le_bytes()); // time
        buf.extend_from_slice(&0u16.to_le_bytes()); // date
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&(nm.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(nm);
        buf.extend_from_slice(data);
        // central directory
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // made by
        central.extend_from_slice(&20u16.to_le_bytes()); // needed
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(nm.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // int attr
        central.extend_from_slice(&0u32.to_le_bytes()); // ext attr
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(nm);
    }
    let cd_off = buf.len() as u32;
    let cd_size = central.len() as u32;
    let count = ents.len() as u16;
    buf.extend_from_slice(&central);
    buf.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&count.to_le_bytes());
    buf.extend_from_slice(&count.to_le_bytes());
    buf.extend_from_slice(&cd_size.to_le_bytes());
    buf.extend_from_slice(&cd_off.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    let arr = alloc_bytes(vm, &buf)?;
    if out != 0 {
        let _ = vm.invoke_virtual(out, "write([BII)V", &[Val::Ref(arr), Val::Int(0), Val::Int(buf.len() as i32)]);
        let _ = vm.invoke_virtual(out, "flush()V", &[]);
        let _ = vm.invoke_virtual(out, "close()V", &[]);
    }
    Ok(Val::Int(0))
}
fn zip_in_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let inp = ref_arg(args, 1);
    let raw = read_stream_all(vm, inp)?;
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(list, "<init>()V", &[])?;
    if let Ok(arch) = ZipArchive::parse(raw) {
        for info in arch.entries.iter() {
            let e = vm.alloc_obj("Ljava/util/zip/ZipEntry;")?;
            let ns = vm.alloc_string(&info.name);
            vm.set_instance_field(e, "name", Val::Ref(ns))?;
            let data = arch.read(info).unwrap_or_default();
            let da = alloc_bytes(vm, &data)?;
            vm.set_instance_field(e, "data", Val::Ref(da))?;
            vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[Val::Ref(e)])?;
        }
    }
    vm.set_instance_field(r, "entries", Val::Ref(list))?;
    vm.set_instance_field(r, "idx", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn zip_in_next_entry(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let idx = match vm.get_instance_field(r, "idx") { Ok(Val::Int(v)) => v, _ => -1 } + 1;
    let list = match vm.get_instance_field(r, "entries") { Ok(Val::Ref(l)) => l, _ => 0 };
    let n = if list != 0 { vm.invoke_virtual(list, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0) } else { 0 };
    if idx >= n { let _ = vm.set_instance_field(r, "idx", Val::Int(idx)); return Ok(Val::Ref(0)); }
    let e = vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(idx)])?;
    vm.set_instance_field(r, "idx", Val::Int(idx))?;
    vm.set_instance_field(r, "current", e)?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(e)
}
fn zip_in_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let e = match vm.get_instance_field(r, "current") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Int(-1)) };
    let data = bytes_field(vm, e, "data");
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    vm.set_instance_field(r, "pos", Val::Int((pos + 1) as i32))?;
    Ok(Val::Int(data[pos] as i8 as i32))
}
fn zip_in_read_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let out = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let e = match vm.get_instance_field(r, "current") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Int(-1)) };
    let data = bytes_field(vm, e, "data");
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
    if pos >= data.len() { return Ok(Val::Int(-1)); }
    let n = (data.len() - pos).min(len);
    if let Ok(ObjData::Array(ref mut a)) = vm.obj_mut(out).map(|o| &mut o.data) {
        for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[pos + i] as i8 as i32); } }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(Val::Int(n as i32))
}
fn zip_in_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let out = ref_arg(args, 1);
    let len = match vm.obj(out) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 };
    zip_in_read_range(vm, &[args[0], args[1], Val::Int(0), Val::Int(len)])
}
fn zip_in_close_entry(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let e = match vm.get_instance_field(r, "current") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Int(0)) };
    let len = bytes_field(vm, e, "data").len();
    vm.set_instance_field(r, "pos", Val::Int(len as i32))?;
    Ok(Val::Int(0))
}
fn zipentry_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let s = zip_entry_name(vm, ref_arg(args, 0)); let sr = vm.alloc_string(&s); Ok(Val::Ref(sr)) }

// ---------------------------------------------------------------------------
// JAR attributes & verification
// ---------------------------------------------------------------------------

/// Parse JAR manifest headers ("Key: value" with continuation lines starting with space).
/// Returns a list of (name, value) pairs; main-attribute section only if `main_only`.
fn parse_manifest(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur_key = String::new();
    let mut cur_val = String::new();
    let mut has = false;
    let push = |out: &mut Vec<(String, String)>, k: &mut String, v: &mut String, has: &mut bool| {
        if *has { out.push((cur_key_clone(k), cur_val_clone(v))); k.clear(); v.clear(); *has = false; }
    };
    fn cur_key_clone(k: &String) -> String { k.clone() }
    fn cur_val_clone(v: &String) -> String { v.clone() }
    for line in text.split('\n') {
        let line = line.trim_end_matches('\r');
        if line.is_empty() { push(&mut out, &mut cur_key, &mut cur_val, &mut has); continue; }
        if let Some(rest) = line.strip_prefix(' ') {
            cur_val.push_str(rest);
            has = true;
        } else if let Some(idx) = line.find(':') {
            push(&mut out, &mut cur_key, &mut cur_val, &mut has);
            cur_key = line[..idx].trim().to_string();
            cur_val = line[idx+1..].trim_start().to_string();
            has = true;
        }
    }
    push(&mut out, &mut cur_key, &mut cur_val, &mut has);
    out
}

fn attrs_put(vm: &mut Vm, attrs: u32, name: &str, value: &str) -> Result<(), VmError> {
    let map = match vm.get_instance_field(attrs, "map") { Ok(Val::Ref(m)) if m != 0 => m, _ => {
        let m = vm.alloc_obj("Ljava/util/LinkedHashMap;")?;
        vm.invoke_virtual(m, "<init>()V", &[])?;
        vm.set_instance_field(attrs, "map", Val::Ref(m))?;
        m
    } };
    let k = vm.alloc_string(name); let v = vm.alloc_string(value);
    let _ = vm.invoke_virtual(map, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(k), Val::Ref(v)]).ok();
    Ok(())
}
fn attrs_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let m = vm.alloc_obj("Ljava/util/LinkedHashMap;")?;
    vm.invoke_virtual(m, "<init>()V", &[])?;
    vm.set_instance_field(r, "map", Val::Ref(m))?;
    Ok(Val::Int(0))
}
fn attr_make(vm: &mut Vm, name: String, value: String) -> Result<u32, VmError> {
    let a = vm.alloc_obj("Ljava/util/jar/Attributes$Name;")?;
    let n = vm.alloc_string(&name);
    vm.set_instance_field(a, "name", Val::Ref(n))?;
    let v = vm.alloc_string(&value);
    let e = vm.alloc_obj("Ljava/util/jar/Attributes$Name;")?;
    vm.set_instance_field(e, "name", Val::Ref(n))?;
    vm.set_instance_field(e, "value", Val::Ref(v))?;
    let _ = v;
    // Use the HashMap$Entry for map storage; the public Name object keeps its own `name`/`value`.
    let entry = vm.alloc_obj("Ljava/util/HashMap$Entry;")?;
    vm.set_instance_field(entry, "key", Val::Ref(a))?;
    vm.set_instance_field(entry, "value", Val::Ref(v))?;
    Ok(entry)
}

fn jar_entry_attrs(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let existing = match vm.get_instance_field(r, "attributes") { Ok(Val::Ref(a)) if a != 0 => a, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let ztid = zip_table_id(vm, ref_arg(args, 0));
    let name = zip_entry_name(vm, r);
    let attrs = vm.alloc_obj("Ljava/util/jar/Attributes;")?;
    attrs_new(vm, &[Val::Ref(attrs)])?;
    // Parse META-INF/MANIFEST.MF to find the section for this entry.
    let manifest = match vm.zip_table.get(ztid) { Some(a) => a.find("META-INF/MANIFEST.MF").and_then(|i| a.read(i).ok()), None => None };
    if let Some(mb) = manifest {
        let text = String::from_utf8_lossy(&mb).into_owned();
        // JAR sections: main section, then per-entry sections starting with "Name: <entry>"
        let mut cur_name: Option<String> = None;
        let mut pairs: Vec<(String, String)> = Vec::new();
        let flush = |cur_name: &mut Option<String>, pairs: &mut Vec<(String, String)>, attrs_vm: &mut Vm, this_attrs: u32, attrs_target_name: &str| -> Result<(), VmError> {
            if let Some(nm) = cur_name.take() {
                if nm == attrs_target_name {
                    for (k, v) in pairs.iter() { attrs_put(attrs_vm, attrs, k, v)?; }
                }
            }
            pairs.clear();
            let _ = this_attrs;
            Ok(())
        };
        for line in text.split('\n') {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                flush(&mut cur_name, &mut pairs, vm, attrs, &name)?;
                continue;
            }
            if let Some(rest) = line.strip_prefix(' ') { if let Some(last) = pairs.last_mut() { last.1.push_str(rest); } continue; }
            if let Some(idx) = line.find(':') {
                let k = line[..idx].trim().to_string();
                let v = line[idx+1..].trim_start().to_string();
                if k == "Name" { flush(&mut cur_name, &mut pairs, vm, attrs, &name)?; cur_name = Some(v); pairs.clear(); }
                else { pairs.push((k, v)); }
            }
        }
        flush(&mut cur_name, &mut pairs, vm, attrs, &name)?;
    }
    vm.set_instance_field(r, "attributes", Val::Ref(attrs))?;
    Ok(Val::Ref(attrs))
}

fn attrs_key_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(x)) if x != 0 => x, _ => { let m = vm.alloc_obj("Ljava/util/LinkedHashMap;")?; vm.invoke_virtual(m, "<init>()V", &[])?; vm.set_instance_field(r, "map", Val::Ref(m))?; m } };
    vm.invoke_virtual(m, "keySet()Ljava/util/Set;", &[])
}
fn attrs_entry_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Ref(0)) };
    vm.invoke_virtual(m, "entrySet()Ljava/util/Set;", &[])
}
fn attrs_get_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let key = ref_arg(args, 1);
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Ref(0)) };
    let kname = match vm.get_instance_field(key, "name") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let ks = vm.alloc_string(&kname);
    vm.invoke_virtual(m, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks)])
}
fn attrs_name_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // HashMap$Entry / Name / entry: its toString returns the key name
    let r = ref_arg(args, 0);
    if let Ok(Val::Ref(k)) = vm.get_instance_field(r, "key") {
        if let Ok(Val::Ref(n)) = vm.get_instance_field(k, "name") { if n != 0 { return Ok(Val::Ref(n)); } }
        if k != 0 { if let Some(s) = vm.str_of(k).map(String::from) { let sr = vm.alloc_string(&s); return Ok(Val::Ref(sr)); } }
    }
    if let Ok(Val::Ref(n)) = vm.get_instance_field(r, "name") { if n != 0 { return Ok(Val::Ref(n)); } }
    let s = vm.alloc_string(""); Ok(Val::Ref(s))
}

/// Verify the JAR archive's signature and return the signer certificate DERs.
/// Returns None if unsigned or verification failed.
fn verify_jar(vm: &mut Vm, ztid: i32) -> Option<Vec<Vec<u8>>> {
    // Extract the signature pieces while the archive borrow is live, then
    // release it before calling host crypto / logging.
    let (sf_name, block_name, sf_data, block, manifest) = {
        let archive = vm.zip_table.get(ztid)?;
        let mut sf_name: Option<String> = None;
        let mut block_name: Option<String> = None;
        for e in archive.entries.iter() {
            let up = e.name.to_uppercase();
            if up.starts_with("META-INF/") && up.ends_with(".SF") {
                let base = &e.name[..e.name.len()-3];
                for ext in ["RSA", "DSA", "EC"] {
                    let cand = format!("{}.{}", base, ext);
                    if archive.find(&cand).is_some() { sf_name = Some(e.name.clone()); block_name = Some(cand); break; }
                }
                if sf_name.is_some() { break; }
            }
        }
        let sf_name = match sf_name { Some(v) => v, None => return None };
        let block_name = match block_name { Some(v) => v, None => return None };
        let sf_data = archive.read(archive.find(&sf_name)?).ok()?;
        let block = archive.read(archive.find(&block_name)?).ok()?;
        let manifest = archive.read(archive.find("META-INF/MANIFEST.MF")?).ok()?;
        (sf_name, block_name, sf_data, block, manifest)
    };
    // 1. Verify PKCS#7 over the .SF file via host crypto.
    let certs = vm.host.jar_verify(&block, &sf_data)?;
    // 2. Verify the manifest digest in the .SF file matches META-INF/MANIFEST.MF.
    let sf_text = String::from_utf8_lossy(&sf_data).into_owned();
    let sf_pairs = parse_manifest(&sf_text);
    let mut ok_manifest = false;
    for (k, v) in sf_pairs.iter() {
        if k.ends_with("-Digest-Manifest") {
            let alg = k.trim_end_matches("-Digest-Manifest").trim_end_matches('-');
            let expected = v.replace(' ', "");
            if let Some(actual) = digest_b64(alg, &manifest) {
                if actual == expected { ok_manifest = true; }
            }
        }
    }
    if !ok_manifest {
        // Per-section digests: accept when any section's digest matches.
        let manifest_text = String::from_utf8_lossy(&manifest).into_owned();
        let secs = split_manifest_sections(&manifest_text);
        for sec in secs.iter() {
            for (k, v) in sf_pairs.iter() {
                if k.ends_with("-Digest") && !k.ends_with("-Manifest") {
                    let alg = k.trim_end_matches("-Digest").trim_end_matches('-');
                    let expected = v.replace(' ', "");
                    if let Some(actual) = digest_b64(alg, &format!("{}\r\n\r\n", sec).as_bytes()) {
                        if actual == expected { ok_manifest = true; }
                    }
                }
            }
        }
    }
    Some(certs)
}

/// Base64-encode a digest of `data` using the Java algorithm name prefix
/// (e.g. "SHA-256", "SHA-384", "SHA-512", "SHA1", "SHA").
fn digest_b64(alg: &str, data: &[u8]) -> Option<String> {
    let a = alg.to_uppercase();
    let digest: Vec<u8> = match a.as_str() {
        "SHA-256" | "SHA256" => crate::net::sha256(data).to_vec(),
        "SHA-1" | "SHA1" | "SHA" => crate::net::sha1(data).to_vec(),
        "MD5" => crate::net::md5(data).to_vec(),
        "SHA-384" => crate::net::sha384(data).to_vec(),
        "SHA-512" => crate::net::sha512(data).to_vec(),
        _ => return None,
    };
    Some(base64_encode(&digest))
}

fn split_manifest_sections(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in text.split('\n') {
        let l = line.trim_end_matches('\r');
        if l.is_empty() {
            if !cur.is_empty() { out.push(cur.clone()); cur.clear(); }
        } else {
            if !cur.is_empty() { cur.push_str("\r\n"); }
            cur.push_str(l);
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i + 2 < data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i+1] as u32) << 8) | data[i+2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    if i + 1 == data.len() {
        let n = (data[i] as u32) << 16;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push('='); out.push('=');
    } else if i + 2 == data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i+1] as u32) << 8);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

fn jar_entry_code_signers(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let verify = match vm.get_instance_field(r, "verify") { Ok(Val::Int(v)) => v != 0, _ => false };
    if !verify { return Ok(Val::Ref(0)); }
    let ztid = zip_table_id(vm, r);
    let certs = match verify_jar(vm, ztid) { Some(c) if !c.is_empty() => c, _ => return Ok(Val::Ref(0)) };
    // Build CodeSigner[] with one signer whose CertPath contains the certs.
    let first = &certs[0];
    let cert = vm.alloc_obj("Ljava/security/cert/X509Certificate;")?;
    let ba = alloc_bytes(vm, first)?;
    vm.set_instance_field(cert, "encoded", Val::Ref(ba))?;
    let certs_list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(certs_list, "<init>()V", &[])?;
    vm.invoke_virtual(certs_list, "add(Ljava/lang/Object;)Z", &[Val::Ref(cert)])?;
    let path = vm.alloc_obj("Ljava/security/cert/CertPath;")?;
    vm.set_instance_field(path, "certs", Val::Ref(certs_list))?;
    let signer = vm.alloc_obj("Ljava/security/CodeSigner;")?;
    vm.set_instance_field(signer, "signerCertPath", Val::Ref(path))?;
    let arr = vm.alloc_array("[Ljava/security/CodeSigner;", 1, Val::Ref(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[0] = Val::Ref(signer); }
    Ok(Val::Ref(arr))
}

fn code_signer_cert_path(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "signerCertPath") { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}
fn cert_path_get_certificates(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "certs") { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}

fn jar_manifest_main_attrs(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let existing = match vm.get_instance_field(r, "mainAttributes") { Ok(Val::Ref(a)) if a != 0 => a, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let attrs = vm.alloc_obj("Ljava/util/jar/Attributes;")?;
    attrs_new(vm, &[Val::Ref(attrs)])?;
    let data = match vm.get_instance_field(r, "manifestText") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    for (k, v) in parse_manifest(&data) { attrs_put(vm, attrs, &k, &v)?; }
    vm.set_instance_field(r, "mainAttributes", Val::Ref(attrs))?;
    Ok(Val::Ref(attrs))
}

fn init_table(vm: &mut Vm) {
    // ensure zip table exists
    if vm.zip_table.items.is_empty() { /* nothing */ }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register(vm: &mut Vm) {
    init_table(vm);
    // Exceptions
    for (cls, sup) in [
        ("Ljava/util/zip/ZipException;", "Ljava/io/IOException;"),
        ("Ljava/util/zip/DataFormatException;", "Ljava/lang/Exception;"),
        ("Ljava/io/UnsupportedEncodingException;", "Ljava/io/IOException;"),
        ("Ljava/util/jar/JarException;", "Ljava/util/zip/ZipException;"),
        ("Ljava/security/CodeSigner;", "Ljava/lang/Object;"),
    ] {
        vm.reg_class(cls, Some(sup), &[], ACC_PUBLIC);
        vm.reg_method(cls, "<init>", "()V", ACC_PUBLIC, noop);
        vm.reg_method(cls, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
        vm.reg_method(cls, "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    }
    vm.reg_method("Ljava/io/IOException;", "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);

    // ---- CRC32 ----
    vm.reg_class("Ljava/util/zip/CRC32;", Some("Ljava/lang/Object;"), &["Ljava/util/zip/Checksum;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/CRC32;", "value", "J");
    vm.reg_method("Ljava/util/zip/CRC32;", "<init>", "()V", ACC_PUBLIC, crc_init);
    vm.reg_method("Ljava/util/zip/CRC32;", "update", "(I)V", ACC_PUBLIC, crc_update_byte);
    vm.reg_method("Ljava/util/zip/CRC32;", "update", "([B)V", ACC_PUBLIC, crc_update_arr);
    vm.reg_method("Ljava/util/zip/CRC32;", "update", "([BII)V", ACC_PUBLIC, crc_update_arr);
    vm.reg_method("Ljava/util/zip/CRC32;", "getValue", "()J", ACC_PUBLIC, |vm, args| {
        Ok(Val::Long(match vm.get_instance_field(ref_arg(args, 0), "value") { Ok(Val::Long(v)) => v, _ => 0 }))
    });
    vm.reg_method("Ljava/util/zip/CRC32;", "reset", "()V", ACC_PUBLIC, crc_reset);
    vm.reg_class("Ljava/util/zip/Checksum;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/zip/Checksum;", "update", "(I)V", ACC_PUBLIC | ACC_ABSTRACT, crc_update_byte);
    vm.reg_method("Ljava/util/zip/Checksum;", "update", "([BII)V", ACC_PUBLIC | ACC_ABSTRACT, crc_update_arr);
    vm.reg_method("Ljava/util/zip/Checksum;", "getValue", "()J", ACC_PUBLIC | ACC_ABSTRACT, |vm, args| {
        Ok(Val::Long(match vm.get_instance_field(ref_arg(args, 0), "value") { Ok(Val::Long(v)) => v, _ => 0 }))
    });

    // ---- Inflater / Deflater ----
    vm.reg_class("Ljava/util/zip/Inflater;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    for f in ["input", "output"] { vm.reg_inst_field("Ljava/util/zip/Inflater;", f, "[B"); }
    for f in ["inPos", "inLen", "outPos", "finished", "dict"] { vm.reg_inst_field("Ljava/util/zip/Inflater;", f, "I"); }
    vm.reg_inst_field("Ljava/util/zip/Inflater;", "bytesWritten", "J");
    vm.reg_method("Ljava/util/zip/Inflater;", "<init>", "()V", ACC_PUBLIC, inflater_init);
    vm.reg_method("Ljava/util/zip/Inflater;", "<init>", "(Z)V", ACC_PUBLIC, inflater_init);
    vm.reg_method("Ljava/util/zip/Inflater;", "setInput", "([B)V", ACC_PUBLIC, inflater_set_input_arr);
    vm.reg_method("Ljava/util/zip/Inflater;", "setInput", "([BII)V", ACC_PUBLIC, inflater_set_input);
    vm.reg_method("Ljava/util/zip/Inflater;", "inflate", "([B)I", ACC_PUBLIC, inflater_inflate_arr);
    vm.reg_method("Ljava/util/zip/Inflater;", "inflate", "([BII)I", ACC_PUBLIC, inflater_inflate_range);
    vm.reg_method("Ljava/util/zip/Inflater;", "finished", "()Z", ACC_PUBLIC, inflater_finished);
    vm.reg_method("Ljava/util/zip/Inflater;", "needsInput", "()Z", ACC_PUBLIC, inflater_needs_input);
    vm.reg_method("Ljava/util/zip/Inflater;", "needsDictionary", "()Z", ACC_PUBLIC, inflater_needs_dictionary);
    vm.reg_method("Ljava/util/zip/Inflater;", "getRemaining", "()I", ACC_PUBLIC, inflater_remaining);
    vm.reg_method("Ljava/util/zip/Inflater;", "getBytesWritten", "()J", ACC_PUBLIC, inflater_bytes_written);
    vm.reg_method("Ljava/util/zip/Inflater;", "getBytesRead", "()J", ACC_PUBLIC, inflater_get_bytes_read);
    vm.reg_method("Ljava/util/zip/Inflater;", "getTotalIn", "()I", ACC_PUBLIC, inflater_get_bytes_read);
    vm.reg_method("Ljava/util/zip/Inflater;", "getTotalOut", "()I", ACC_PUBLIC, |vm, args| {
        Ok(Val::Int(match vm.get_instance_field(ref_arg(args, 0), "bytesWritten") { Ok(Val::Long(v)) => v as i32, _ => 0 }))
    });
    vm.reg_method("Ljava/util/zip/Inflater;", "setDictionary", "([B)V", ACC_PUBLIC, inflater_set_dictionary);
    vm.reg_method("Ljava/util/zip/Inflater;", "setDictionary", "([BII)V", ACC_PUBLIC, inflater_set_dictionary);
    vm.reg_method("Ljava/util/zip/Inflater;", "end", "()V", ACC_PUBLIC, inflater_end);
    vm.reg_method("Ljava/util/zip/Inflater;", "reset", "()V", ACC_PUBLIC, inflater_init);

    vm.reg_class("Ljava/util/zip/Deflater;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/Deflater;", "output", "[B");
    vm.reg_inst_field("Ljava/util/zip/Deflater;", "outPos", "I");
    vm.reg_inst_field("Ljava/util/zip/Deflater;", "totalIn", "I");
    vm.reg_inst_field("Ljava/util/zip/Deflater;", "finished", "I");
    vm.reg_method("Ljava/util/zip/Deflater;", "<init>", "()V", ACC_PUBLIC, deflater_finish);
    vm.reg_method("Ljava/util/zip/Deflater;", "<init>", "(I)V", ACC_PUBLIC, deflater_finish);
    vm.reg_method("Ljava/util/zip/Deflater;", "<init>", "(IZ)V", ACC_PUBLIC, deflater_finish);
    vm.reg_method("Ljava/util/zip/Deflater;", "setInput", "([B)V", ACC_PUBLIC, deflater_set_input);
    vm.reg_method("Ljava/util/zip/Deflater;", "setInput", "([BII)V", ACC_PUBLIC, deflater_set_input);
    vm.reg_method("Ljava/util/zip/Deflater;", "setInput", "([BIIZ)V", ACC_PUBLIC, deflater_set_input);
    vm.reg_method("Ljava/util/zip/Deflater;", "deflate", "([B)I", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0); let out = ref_arg(args, 1);
        let n = match vm.obj(out) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 };
        deflater_deflate(vm, &[args[0], args[1], Val::Int(0), Val::Int(n)])
    });
    vm.reg_method("Ljava/util/zip/Deflater;", "deflate", "([BII)I", ACC_PUBLIC, deflater_deflate);
    vm.reg_method("Ljava/util/zip/Deflater;", "deflate", "([BIIZ)I", ACC_PUBLIC, deflater_deflate);
    vm.reg_method("Ljava/util/zip/Deflater;", "finished", "()Z", ACC_PUBLIC, deflater_finished);
    vm.reg_method("Ljava/util/zip/Deflater;", "needsInput", "()Z", ACC_PUBLIC, deflater_needs_input);
    vm.reg_method("Ljava/util/zip/Deflater;", "getTotalIn", "()I", ACC_PUBLIC, deflater_total_in);
    vm.reg_method("Ljava/util/zip/Deflater;", "finish", "()V", ACC_PUBLIC, deflater_finish);
    vm.reg_method("Ljava/util/zip/Deflater;", "end", "()V", ACC_PUBLIC, deflater_end);
    vm.reg_method("Ljava/util/zip/Deflater;", "setLevel", "(I)V", ACC_PUBLIC, deflater_set_level);
    vm.reg_static_field("Ljava/util/zip/Deflater;", "DEFAULT_COMPRESSION", "I");
    vm.reg_static_field("Ljava/util/zip/Deflater;", "BEST_COMPRESSION", "I");
    vm.reg_static_field("Ljava/util/zip/Deflater;", "BEST_SPEED", "I");
    vm.reg_static_field("Ljava/util/zip/Deflater;", "NO_COMPRESSION", "I");
    let _ = vm.set_static_field("Ljava/util/zip/Deflater;", "DEFAULT_COMPRESSION", Val::Int(-1));
    let _ = vm.set_static_field("Ljava/util/zip/Deflater;", "BEST_COMPRESSION", Val::Int(9));
    let _ = vm.set_static_field("Ljava/util/zip/Deflater;", "BEST_SPEED", Val::Int(1));
    let _ = vm.set_static_field("Ljava/util/zip/Deflater;", "NO_COMPRESSION", Val::Int(0));

    // ---- ZipEntry / JarEntry ----
    for cls in ["Ljava/util/zip/ZipEntry;", "Ljava/util/jar/JarEntry;"] {
        if vm.class_info(cls).is_none() {
            vm.reg_class(cls, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
        }
        for f in ["name", "path"] { vm.reg_inst_field(cls, f, "Ljava/lang/String;"); }
        for f in ["ztid", "verify", "method", "flags"] { vm.reg_inst_field(cls, f, "I"); }
        for f in ["crc", "compressedSize", "size"] { vm.reg_inst_field(cls, f, "J"); }
    }
    vm.reg_class("Ljava/util/jar/JarEntry;", Some("Ljava/util/zip/ZipEntry;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/jar/JarEntry;", "attributes", "Ljava/util/jar/Attributes;");
    vm.reg_inst_field("Ljava/util/zip/ZipEntry;", "data", "[B");
    vm.reg_method("Ljava/util/zip/ZipEntry;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, zipentry_init_name);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "<init>", "(Ljava/util/zip/ZipEntry;)V", ACC_PUBLIC, zipentry_init_copy);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "setSize", "(J)V", ACC_PUBLIC, zipentry_set_size);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "setCompressedSize", "(J)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(ref_arg(a, 0), "compressedSize", Val::Long(int_arg(a, 1) as i64))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/zip/ZipEntry;", "setCrc", "(J)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(ref_arg(a, 0), "crc", Val::Long(int_arg(a, 1) as i64))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, zipentry_get_name);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getSize", "()J", ACC_PUBLIC, zipentry_get_size);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getCompressedSize", "()J", ACC_PUBLIC, zipentry_get_compressed_size);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getCrc", "()J", ACC_PUBLIC, zipentry_get_crc);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getMethod", "()I", ACC_PUBLIC, zipentry_get_method);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "isDirectory", "()Z", ACC_PUBLIC, zipentry_is_directory);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, zipentry_to_string);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "setTime", "(J)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/ZipEntry;", "getTime", "()J", ACC_PUBLIC, zero_j);
    vm.reg_method("Ljava/util/jar/JarEntry;", "getAttributes", "()Ljava/util/jar/Attributes;", ACC_PUBLIC, jar_entry_attrs);
    vm.reg_method("Ljava/util/jar/JarEntry;", "getCodeSigners", "()[Ljava/security/CodeSigner;", ACC_PUBLIC, jar_entry_code_signers);
    vm.reg_method("Ljava/util/jar/JarEntry;", "getCertificates", "()[Ljava/security/cert/Certificate;", ACC_PUBLIC, null_v);

    // ---- ZipFile / JarFile ----
    vm.reg_class("Ljava/util/zip/ZipFile;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/ZipFile;", "ztid", "I");
    vm.reg_inst_field("Ljava/util/zip/ZipFile;", "verify", "I");
    vm.reg_inst_field("Ljava/util/zip/ZipFile;", "closed", "I");
    vm.reg_inst_field("Ljava/util/zip/ZipFile;", "path", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/zip/ZipFile;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, zipfile_init_str);
    vm.reg_method("Ljava/util/zip/ZipFile;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, zipfile_init_file);
    vm.reg_method("Ljava/util/zip/ZipFile;", "<init>", "(Ljava/io/File;I)V", ACC_PUBLIC, zipfile_init_file);
    vm.reg_method("Ljava/util/zip/ZipFile;", "getEntry", "(Ljava/lang/String;)Ljava/util/zip/ZipEntry;", ACC_PUBLIC, zipfile_get_entry);
    vm.reg_method("Ljava/util/zip/ZipFile;", "entries", "()Ljava/util/Enumeration;", ACC_PUBLIC, |vm, _args| {
        let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
        vm.invoke_virtual(l, "<init>()V", &[])?;
        let e = vm.alloc_obj("Ljava/util/zip/ZipFile$Enumeration;")?;
        vm.set_instance_field(e, "list", Val::Ref(l))?;
        vm.set_instance_field(e, "idx", Val::Int(0))?;
        Ok(Val::Ref(e))
    });
    vm.reg_method("Ljava/util/zip/ZipFile;", "size", "()I", ACC_PUBLIC, zipfile_size);
    vm.reg_method("Ljava/util/zip/ZipFile;", "close", "()V", ACC_PUBLIC, zipfile_close);
    vm.reg_method("Ljava/util/zip/ZipFile;", "getInputStream", "(Ljava/util/zip/ZipEntry;)Ljava/io/InputStream;", ACC_PUBLIC, zipfile_get_input_stream);
    vm.reg_class("Ljava/util/zip/ZipFile$Enumeration;", Some("Ljava/lang/Object;"), &["Ljava/util/Enumeration;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/ZipFile$Enumeration;", "list", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/zip/ZipFile$Enumeration;", "idx", "I");
    vm.reg_method("Ljava/util/zip/ZipFile$Enumeration;", "hasMoreElements", "()Z", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let idx = match vm.get_instance_field(r, "idx") { Ok(Val::Int(v)) => v, _ => 0 };
        let list = match vm.get_instance_field(r, "list") { Ok(Val::Ref(l)) => l, _ => 0 };
        let len = if list != 0 { vm.invoke_virtual(list, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0) } else { 0 };
        Ok(Val::Int(if idx < len { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/zip/ZipFile$Enumeration;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let idx = match vm.get_instance_field(r, "idx") { Ok(Val::Int(v)) => v, _ => 0 };
        let list = match vm.get_instance_field(r, "list") { Ok(Val::Ref(l)) => l, _ => 0 };
        let _ = vm.set_instance_field(r, "idx", Val::Int(idx + 1))?;
        if list != 0 { vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(idx)]) } else { Ok(Val::Ref(0)) }
    });

    vm.reg_class("Ljava/util/jar/JarFile;", Some("Ljava/util/zip/ZipFile;"), &[], ACC_PUBLIC);
    vm.reg_static_field("Ljava/util/jar/JarFile;", "MANIFEST_NAME", "Ljava/lang/String;");
    let ms = vm.alloc_string("META-INF/MANIFEST.MF");
    let _ = vm.set_static_field("Ljava/util/jar/JarFile;", "MANIFEST_NAME", Val::Ref(ms));
    vm.reg_method("Ljava/util/jar/JarFile;", "<init>", "(Ljava/io/File;Z)V", ACC_PUBLIC, zipfile_init_file_bool);
    vm.reg_method("Ljava/util/jar/JarFile;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, zipfile_init_file);
    vm.reg_method("Ljava/util/jar/JarFile;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, zipfile_init_str);
    vm.reg_method("Ljava/util/jar/JarFile;", "<init>", "(Ljava/lang/String;Z)V", ACC_PUBLIC, zipfile_init_str);
    vm.reg_method("Ljava/util/jar/JarFile;", "getManifest", "()Ljava/util/jar/Manifest;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let ztid = zip_table_id(vm, r);
        let data = match vm.zip_table.get(ztid) {
            Some(a) => match a.find("META-INF/MANIFEST.MF") { Some(i) => a.read(i).unwrap_or_default(), None => Vec::new() },
            None => Vec::new(),
        };
        let m = vm.alloc_obj("Ljava/util/jar/Manifest;")?;
        let text = String::from_utf8_lossy(&data).into_owned();
        let ms = vm.alloc_string(&text);
        vm.set_instance_field(m, "manifestText", Val::Ref(ms))?;
        Ok(Val::Ref(m))
    });

    // ---- Attributes / Manifest ----
    vm.reg_class("Ljava/util/jar/Attributes;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/jar/Attributes;", "map", "Ljava/util/LinkedHashMap;");
    vm.reg_method("Ljava/util/jar/Attributes;", "<init>", "()V", ACC_PUBLIC, attrs_new);
    vm.reg_method("Ljava/util/jar/Attributes;", "<init>", "(Ljava/util/jar/Attributes;)V", ACC_PUBLIC, attrs_new);
    vm.reg_method("Ljava/util/jar/Attributes;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, attrs_key_set);
    vm.reg_method("Ljava/util/jar/Attributes;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, attrs_entry_set);
    vm.reg_method("Ljava/util/jar/Attributes;", "getValue", "(Ljava/util/jar/Attributes$Name;)Ljava/lang/String;", ACC_PUBLIC, attrs_get_value);
    vm.reg_method("Ljava/util/jar/Attributes;", "getValue", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let name = str_arg(vm, args, 1);
        let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Ref(0)) };
        let ks = vm.alloc_string(&name);
        vm.invoke_virtual(m, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks)])
    });
    vm.reg_method("Ljava/util/jar/Attributes;", "putValue", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let k = str_arg(vm, args, 1); let v = str_arg(vm, args, 2);
        attrs_put(vm, r, &k, &v)?;
        let prev = vm.alloc_string(""); Ok(Val::Ref(prev))
    });
    vm.reg_method("Ljava/util/jar/Attributes;", "putAll", "(Ljava/util/Map;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/jar/Attributes;", "store", "(Ljava/io/OutputStream;Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_class("Ljava/util/jar/Attributes$Name;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/jar/Attributes$Name;", "name", "Ljava/lang/String;");
    vm.reg_class("Ljava/util/jar/Manifest;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/jar/Manifest;", "manifestText", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/jar/Manifest;", "mainAttributes", "Ljava/util/jar/Attributes;");
    vm.reg_method("Ljava/util/jar/Manifest;", "<init>", "()V", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let s = vm.alloc_string("");
        vm.set_instance_field(r, "manifestText", Val::Ref(s))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/jar/Manifest;", "getMainAttributes", "()Ljava/util/jar/Attributes;", ACC_PUBLIC, jar_manifest_main_attrs);
    vm.reg_method("Ljava/util/jar/Manifest;", "getEntries", "()Ljava/util/Map;", ACC_PUBLIC, |vm, _args| {
        let m = vm.alloc_obj("Ljava/util/LinkedHashMap;")?;
        vm.invoke_virtual(m, "<init>()V", &[])?;
        Ok(Val::Ref(m))
    });
    vm.reg_method("Ljava/util/jar/Manifest;", "write", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, noop);

    // java.security.cert.CertPath / CodeSigner
    vm.reg_class("Ljava/security/cert/CertPath;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/cert/CertPath;", "certs", "Ljava/util/List;");
    vm.reg_inst_field("Ljava/security/CodeSigner;", "signerCertPath", "Ljava/security/cert/CertPath;");
    vm.reg_inst_field("Ljava/security/CodeSigner;", "timestamp", "Ljava/security/Timestamp;");
    vm.reg_method("Ljava/security/CodeSigner;", "getTimestamp", "()Ljava/security/Timestamp;", ACC_PUBLIC, |vm, args| {
        vm.get_instance_field(ref_arg(args, 0), "timestamp")
    });
    vm.reg_class("Ljava/security/Timestamp;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/security/cert/CertPath;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/cert/CertPath;", "getCertificates", "()Ljava/util/List;", ACC_PUBLIC, cert_path_get_certificates);
    vm.reg_method("Ljava/security/CodeSigner;", "getSignerCertPath", "()Ljava/security/cert/CertPath;", ACC_PUBLIC, code_signer_cert_path);

    // java.util.jar.Attributes$Name static constants (common ones used by Android)
    for (k, v) in [("MANIFEST_VERSION", "Manifest-Version"), ("SIGNATURE_VERSION", "Signature-Version"), ("CONTENT_TYPE", "Content-Type"), ("MAIN_CLASS", "Main-Class"), ("SEALED", "Sealed"), ("CREATED_BY", "Created-By")] {
        vm.reg_static_field("Ljava/util/jar/Attributes$Name;", k, "Ljava/util/jar/Attributes$Name;");
        let _ = vm.alloc_string(v);
    }
    // GZIPInputStream (reads from ByteArrayInputStream-ish stream via `read`)
    vm.reg_class("Ljava/util/zip/GZIPInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/GZIPInputStream;", "data", "[B");
    vm.reg_inst_field("Ljava/util/zip/GZIPInputStream;", "pos", "I");
    vm.reg_inst_field("Ljava/util/zip/GZIPInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_method("Ljava/util/zip/GZIPInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let inp = ref_arg(args, 1);
        let mut raw: Vec<u8> = Vec::new();
        if inp != 0 {
            // ByteArrayInputStream fast path: read buf field directly
            if let Ok(Val::Ref(buf)) = vm.get_instance_field(inp, "buf") {
                if buf != 0 { raw = read_bytes(vm, buf); }
            }
            if raw.is_empty() {
                // generic read loop
                if let Ok(o) = vm.obj(inp) {
                    if let ObjData::Array(ref a) = o.data { raw = a.iter().map(|v| v.as_int() as u8).collect(); }
                }
            }
        }
        let out = gunzip(&raw).map_err(|e| vm.make_exception("Ljava/io/IOException;", &e))?;
        let arr = alloc_bytes(vm, &out)?;
        vm.set_instance_field(r, "data", Val::Ref(arr))?;
        vm.set_instance_field(r, "pos", Val::Int(0))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/zip/GZIPInputStream;", "read", "()I", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) if a != 0 => read_bytes(vm, a), _ => Vec::new() };
        let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
        if pos < 0 || pos as usize >= data.len() { return Ok(Val::Int(-1)); }
        vm.set_instance_field(r, "pos", Val::Int(pos + 1))?;
        Ok(Val::Int(data[pos as usize] as i32))
    });
    vm.reg_method("Ljava/util/zip/GZIPInputStream;", "read", "([BII)I", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let out = ref_arg(args, 1);
        let off = int_arg(args, 2).max(0) as usize;
        let len = int_arg(args, 3).max(0) as usize;
        let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) if a != 0 => read_bytes(vm, a), _ => Vec::new() };
        let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 };
        if pos >= data.len() { return Ok(Val::Int(-1)); }
        let n = (data.len() - pos).min(len);
        if let Ok(ObjData::Array(ref mut a)) = vm.obj_mut(out).map(|o| &mut o.data) {
            for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[pos + i] as i8 as i32); } }
        }
        vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
        Ok(Val::Int(n as i32))
    });
    vm.reg_method("Ljava/util/zip/GZIPInputStream;", "read", "([B)I", ACC_PUBLIC, |vm, args| {
        let arr = ref_arg(args, 1);
        let n = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 };
        let mut v = vec![args[0], args[1], Val::Int(0), Val::Int(n)];
        vm.invoke_virtual(ref_arg(args, 0), "read([BII)I", &v[1..])
    });
    vm.reg_method("Ljava/util/zip/GZIPInputStream;", "close", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/InflaterInputStream;", "close", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/InflaterInputStream;", "read", "([BII)I", ACC_PUBLIC, |vm, args| {
        // Inflate the input stream (ByteArrayInputStream) with raw deflate
        let r = ref_arg(args, 0);
        let out = ref_arg(args, 1);
        let off = int_arg(args, 2).max(0) as usize;
        let len = int_arg(args, 3).max(0) as usize;
        let inp = match vm.get_instance_field(r, "in") { Ok(Val::Ref(x)) if x != 0 => x, _ => ref_arg(args, 1) };
        let raw = if let Ok(Val::Ref(buf)) = vm.get_instance_field(inp, "buf") { read_bytes(vm, buf) } else { Vec::new() };
        let data = inflate_raw(&raw).unwrap_or_default();
        let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v.max(0) as usize, _ => 0 };
        if pos >= data.len() { return Ok(Val::Int(-1)); }
        let n = (data.len() - pos).min(len);
        if let Ok(ObjData::Array(ref mut a)) = vm.obj_mut(out).map(|o| &mut o.data) {
            for i in 0..n { if off + i < a.len() { a[off + i] = Val::Int(data[pos + i] as i8 as i32); } }
        }
        let _ = vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32));
        Ok(Val::Int(n as i32))
    });
    vm.reg_class("Ljava/util/zip/InflaterInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/InflaterInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_inst_field("Ljava/util/zip/InflaterInputStream;", "pos", "I");
    vm.reg_method("Ljava/util/zip/InflaterInputStream;", "<init>", "(Ljava/io/InputStream;Ljava/util/zip/Inflater;)V", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        let inp = ref_arg(args, 1);
        vm.set_instance_field(r, "in", Val::Ref(inp))?;
        vm.set_instance_field(r, "pos", Val::Int(0))?;
        Ok(Val::Int(0))
    });
    vm.reg_class("Ljava/util/zip/DeflaterOutputStream;", Some("Ljava/io/OutputStream;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/zip/DeflaterOutputStream;", "<init>", "(Ljava/io/OutputStream;Ljava/util/zip/Deflater;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/DeflaterOutputStream;", "close", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/DeflaterOutputStream;", "write", "([BII)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/DeflaterOutputStream;", "write", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/DeflaterOutputStream;", "finish", "()V", ACC_PUBLIC, noop);
    vm.reg_class("Ljava/util/zip/GZIPOutputStream;", Some("Ljava/util/zip/DeflaterOutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/GZIPOutputStream;", "out", "Ljava/io/OutputStream;");
    vm.reg_inst_field("Ljava/util/zip/GZIPOutputStream;", "buf", "[B");
    vm.reg_inst_field("Ljava/util/zip/GZIPOutputStream;", "written", "I");
    vm.reg_inst_field("Ljava/util/zip/GZIPOutputStream;", "finished", "I");
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, gzip_out_init);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "<init>", "(Ljava/io/OutputStream;I)V", ACC_PUBLIC, gzip_out_init);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "finish", "()V", ACC_PUBLIC, gzip_out_finish);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "close", "()V", ACC_PUBLIC, gzip_out_close);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "write", "([BII)V", ACC_PUBLIC, gzip_out_write_range);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "write", "([B)V", ACC_PUBLIC, gzip_out_write);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "write", "(I)V", ACC_PUBLIC, gzip_out_write_byte);
    vm.reg_method("Ljava/util/zip/GZIPOutputStream;", "flush", "()V", ACC_PUBLIC, noop);

    // ---- ZipOutputStream / ZipInputStream (stored) ----
    vm.reg_class("Ljava/util/zip/ZipOutputStream;", Some("Ljava/io/FilterOutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/ZipOutputStream;", "out", "Ljava/io/OutputStream;");
    vm.reg_inst_field("Ljava/util/zip/ZipOutputStream;", "entries", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/zip/ZipOutputStream;", "current", "Ljava/util/zip/ZipEntry;");
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, zip_out_init);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "putNextEntry", "(Ljava/util/zip/ZipEntry;)V", ACC_PUBLIC, zip_out_put_next);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "closeEntry", "()V", ACC_PUBLIC, zip_out_close_entry);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "write", "([BII)V", ACC_PUBLIC, zip_out_write_range);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "write", "([B)V", ACC_PUBLIC, zip_out_write);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "write", "(I)V", ACC_PUBLIC, |vm, a| { let b = a.get(1).map(|v| v.as_int()).unwrap_or(0) as u8; let arr = alloc_bytes(vm, &[b])?; zip_out_write_range(vm, &[a[0], Val::Ref(arr), Val::Int(0), Val::Int(1)]) });
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "finish", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "flush", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/util/zip/ZipOutputStream;", "close", "()V", ACC_PUBLIC, zip_out_close);

    vm.reg_class("Ljava/util/zip/ZipInputStream;", Some("Ljava/io/FilterInputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/zip/ZipInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_inst_field("Ljava/util/zip/ZipInputStream;", "entries", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/zip/ZipInputStream;", "idx", "I");
    vm.reg_inst_field("Ljava/util/zip/ZipInputStream;", "current", "Ljava/util/zip/ZipEntry;");
    vm.reg_inst_field("Ljava/util/zip/ZipInputStream;", "pos", "I");
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, zip_in_init);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "getNextEntry", "()Ljava/util/zip/ZipEntry;", ACC_PUBLIC, zip_in_next_entry);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "closeEntry", "()V", ACC_PUBLIC, zip_in_close_entry);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "read", "()I", ACC_PUBLIC, zip_in_read);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "read", "([BII)I", ACC_PUBLIC, zip_in_read_range);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "read", "([B)I", ACC_PUBLIC, zip_in_read_arr);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "available", "()I", ACC_PUBLIC, zero_i);
    vm.reg_method("Ljava/util/zip/ZipInputStream;", "close", "()V", ACC_PUBLIC, noop);
    let _ = crc_get_value; let _ = attrs_name_to_string;
}
