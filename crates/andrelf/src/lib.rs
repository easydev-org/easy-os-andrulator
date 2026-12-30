//! Android ELF64 shared-object loader (Android analogue of darwulator's `crates/loader` + `crates/dyld`).
//!
//! Scope: x86_64 ELF64 `ET_DYN` shared objects (`lib/<abi>/*.so`).  Maps `PT_LOAD` segments into
//! the current address space, applies dynamic relocations (RELATIVE / GLOB_DAT / JUMP_SLOT / 64 /
//! IRELATIVE), records TLS info, runs `DT_INIT` + `DT_INIT_ARRAY`, and resolves imports from an
//! explicit host symbol table (our Rust bionic/libc ABI) or previously loaded images.
//!
//! On Linux this uses raw `mmap`/`mprotect`.  On easyos the same parser feeds the ring-3 backend
//! (VSpace/Frame mapping).  No AOSP binaries are used.

use std::collections::HashMap;
use std::ffi::CString;

mod elf;
pub mod tls_runtime;
pub use tls_runtime::tls_get_addr;
pub use elf::{Elf64, ElfError, ProgramHeader, Reloc, SectionHeader, Symbol};

#[derive(Clone)]
pub struct Image {
    pub path: String,
    pub soname: String,
    /// base address of the reserved mapping (segments live at `base + (vaddr - min_vaddr)`)
    pub base: usize,
    pub min_vaddr: usize,
    pub map_len: usize,
    pub entry: usize,
    pub exports: HashMap<String, usize>,
    pub unresolved: Vec<String>,
    pub tls: Option<TlsInfo>,
    pub init_done: bool,
}

#[derive(Debug, Clone)]
pub struct TlsInfo {
    pub init_image: Vec<u8>,
    pub mem_size: usize,
    pub align: usize,
    pub module_id: usize,
}

#[derive(Debug, Clone)]
pub struct LoadError(pub String);
static UNRESOLVED_LOG: std::sync::OnceLock<std::sync::Mutex<Vec<String>>> = std::sync::OnceLock::new();
/// Take the unresolved symbols recorded by the most recent failed `load`/`load_bytes`.
pub fn take_unresolved() -> Vec<String> { UNRESOLVED_LOG.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock().unwrap().drain(..).collect() }
impl std::fmt::Display for LoadError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) } }
impl std::error::Error for LoadError {}
fn err<T>(m: impl Into<String>) -> Result<T, LoadError> { Err(LoadError(m.into())) }

extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
    fn mprotect(addr: *mut u8, len: usize, prot: i32) -> i32;
    fn munmap(addr: *mut u8, len: usize) -> i32;
    fn memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8;
    fn memset(dst: *mut u8, c: i32, n: usize) -> *mut u8;
}
const PROT_NONE: i32 = 0;
const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const PROT_EXEC: i32 = 4;
const MAP_PRIVATE: i32 = 0x02;
const MAP_ANONYMOUS: i32 = 0x20;
const MAP_FIXED_NOREPLACE: i32 = 0x100000;

/// Host-provided symbols (Rust bionic/libc ABI) + already-loaded images.
pub struct Resolver {
    pub host_symbols: HashMap<String, usize>,
    pub search_dirs: Vec<String>,
    /// In-memory shared objects (e.g. `lib/x86_64/*.so` extracted from an APK).
    pub memory_libs: HashMap<String, Vec<u8>>,
    pub loaded: Vec<Image>,
}

impl Resolver {
    pub fn new() -> Self { Resolver { host_symbols: HashMap::new(), search_dirs: Vec::new(), memory_libs: HashMap::new(), loaded: Vec::new() } }
    pub fn add_host(&mut self, name: &str, addr: usize) { self.host_symbols.insert(name.to_string(), addr); }
    pub fn add_host_fn(&mut self, name: &str, f: usize) { self.add_host(name, f); }

    pub fn find_image(&self, soname: &str) -> Option<&Image> {
        self.loaded.iter().find(|i| i.soname == soname || i.path.ends_with(soname))
    }

    pub fn resolve(&self, name: &str) -> Option<usize> {
        if let Some(&a) = self.host_symbols.get(name) { return Some(a); }
        for img in self.loaded.iter().rev() {
            if let Some(&a) = img.exports.get(name) { return Some(a); }
        }
        None
    }
}

fn addr_of(base: usize, min_vaddr: usize, vaddr: u64) -> usize {
    base.wrapping_add((vaddr as usize).wrapping_sub(min_vaddr))
}
fn prot_of(flags: u32) -> i32 {
    let mut p = 0;
    if flags & 4 != 0 { p |= PROT_READ; }
    if flags & 2 != 0 { p |= PROT_WRITE; }
    if flags & 1 != 0 { p |= PROT_EXEC; }
    p
}

/// Load `path`, load its dependencies (depth-first), map segments, apply relocations, run
/// initializers.  Returns the image index in `resolver.loaded`.
pub fn load(resolver: &mut Resolver, path: &str) -> Result<usize, LoadError> {
    let bytes = std::fs::read(path).map_err(|e| LoadError(format!("read {}: {}", path, e)))?;
    load_bytes(resolver, path, &bytes)
}

/// Load a shared object from an in-memory image (e.g. an APK zip entry `lib/x86_64/libfoo.so`).
/// Dependencies are resolved from `resolver.memory_libs` first, then `search_dirs`.
pub fn load_bytes(resolver: &mut Resolver, path: &str, bytes: &[u8]) -> Result<usize, LoadError> {
    let elf = Elf64::parse(bytes).map_err(|e| LoadError(format!("{}: {}", path, e)))?;
    let soname = elf.soname().unwrap_or_else(|| path.rsplit('/').next().unwrap_or(path).to_string());

    // Dependencies first so their exports are available for relocation.
    for lib in elf.needed() {
        if is_host_lib(&lib) || resolver.find_image(&lib).is_some() { continue; }
        if let Some(mem) = resolver.memory_libs.get(&lib).cloned() {
            load_bytes(resolver, &lib, &mem)?;
            continue;
        }
        let mut found = None;
        for d in &resolver.search_dirs {
            let p = format!("{}/{}", d.trim_end_matches('/'), lib);
            if std::path::Path::new(&p).exists() { found = Some(p); break; }
        }
        if let Some(p) = found { load(resolver, &p)?; }
    }

    let min_vaddr = elf.load_bias() as usize;
    let map_len = elf.map_len();
    let want = min_vaddr as *mut u8;
    // Reserve writable so segment contents/relocations can be copied before final protections.
    let r = unsafe { mmap(want, map_len, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0) };
    let base = if r == usize::MAX as *mut u8 {
        // Requested address occupied: let the kernel choose and slide the image.
        let r2 = unsafe { mmap(std::ptr::null_mut(), map_len, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0) };
        if r2 == usize::MAX as *mut u8 { return err("mmap reservation failed"); }
        r2 as usize
    } else if r as usize != min_vaddr {
        // Kernel honoured a non-fixed request at another address.
        r as usize
    } else {
        r as usize
    };
    if base == usize::MAX { return err("mmap returned MAP_FAILED"); }

    // Copy segment contents.
    for ph in elf.loads() {
        let dst = addr_of(base, min_vaddr, ph.vaddr) as *mut u8;
        let off = ph.offset as usize;
        let filesz = ph.filesz as usize;
        let memsz = ph.memsz as usize;
        if off + filesz > bytes.len() { let _ = unsafe { munmap(base as *mut u8, map_len) }; return err("segment out of file range"); }
        unsafe {
            if filesz > 0 { memcpy(dst, bytes.as_ptr().add(off), filesz); }
            if memsz > filesz { memset(dst.add(filesz), 0, memsz - filesz); }
        }
    }
    for ph in elf.loads() {
        let dst = addr_of(base, min_vaddr, ph.vaddr) as usize;
        let page = elf.page_align;
        let aligned = dst & !(page - 1);
        let end = (dst + ph.memsz as usize + page - 1) & !(page - 1);
        unsafe { mprotect(aligned as *mut u8, end - aligned, prot_of(ph.flags)); }
    }

    // Exports (defined, non-local symbols).
    let mut exports = HashMap::new();
    for s in elf.defined_symbols() {
        if s.value == 0 { continue; }
        let addr = addr_of(base, min_vaddr, s.value);
        exports.insert(s.name.clone(), addr);
    }

    // Relocations.
    let mut unresolved: Vec<String> = Vec::new();
    for r in elf.relocations() {
        let target = addr_of(base, min_vaddr, r.offset) as *mut u64;
        let val: u64 = match r.kind {
            elf::R_X86_64_RELATIVE => addr_of(base, min_vaddr, r.addend) as u64,
            elf::R_X86_64_DTPMOD64 => resolver.loaded.len() as u64,
            elf::R_X86_64_DTPOFF64 => {
                // static TLS offset: module block starts at 0, symbol at addend/symbol value
                r.addend
            }
            elf::R_X86_64_IRELATIVE => {
                let f: extern "C" fn() -> usize = unsafe { std::mem::transmute(addr_of(base, min_vaddr, r.addend)) };
                f() as u64
            }
            elf::R_X86_64_GLOB_DAT | elf::R_X86_64_JUMP_SLOT | elf::R_X86_64_64 | elf::R_X86_64_COPY => {
                let name = r.symbol.as_deref().unwrap_or("");
                let resolved = exports.get(name).copied().or_else(|| resolver.resolve(name));
                match resolved {
                    Some(a) => {
                        let v = if r.kind == elf::R_X86_64_64 { a.wrapping_add(r.addend as usize) } else { a };
                        v as u64
                    }
                    None => {
                        // weak symbols resolve to 0; record strong unresolved for diagnostics
                        if r.sym_weak() != Some(true) && !name.is_empty() { unresolved.push(name.to_string()); }
                        0
                    }
                }
            }
            _ => continue,
        };
        unsafe { *target = val; }
    }

    // Android's linker fails `dlopen` when strong imports cannot be resolved (weak imports bind
    // to 0).  Do the same: reject the image instead of leaving null pointers that crash later.
    if !unresolved.is_empty() {
        let _ = unsafe { munmap(base as *mut u8, map_len) };
        { let mut g = UNRESOLVED_LOG.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock().unwrap(); *g = unresolved.clone(); }
        return Err(LoadError(format!("{}: {} unresolved symbol(s), e.g. {:?}", soname, unresolved.len(), &unresolved[..unresolved.len().min(4)])));
    }

    let tls = elf.tls_segment().map(|t| {
        let filesz = t.filesz as usize;
        let init = if t.offset as usize + filesz <= bytes.len() { bytes[t.offset as usize..t.offset as usize + filesz].to_vec() } else { Vec::new() };
        let id = resolver.loaded.len() as u64;
        tls_runtime::register_module(id, init.clone(), t.memsz as usize, t.align.max(1) as usize);
        TlsInfo { init_image: init, mem_size: t.memsz as usize, align: t.align.max(1) as usize, module_id: resolver.loaded.len() }
    });

    let entry = elf.entry_addr().map(|e| addr_of(base, min_vaddr, e as u64)).unwrap_or(0);
    let idx = resolver.loaded.len();
    resolver.loaded.push(Image { path: path.to_string(), soname: soname.clone(), base, min_vaddr, map_len, entry, exports, unresolved, tls, init_done: false });

    // Initializers: DT_INIT then DT_INIT_ARRAY entries in order.
    if let Some(init) = elf.init_addr() {
        let f: extern "C" fn() = unsafe { std::mem::transmute(addr_of(base, min_vaddr, init as u64)) };
        f();
    }
    // Read the relocated init_array from mapped memory (file bytes still hold pre-relocation
    // addends/zeros; RELATIVE relocations applied above fill in base+addend).
    for (off_in_arr, _file_val) in elf.init_array().into_iter().enumerate() {
        let slot_va = elf.dynamic.init_array.unwrap_or(0) + (off_in_arr as u64) * 8;
        let slot = addr_of(base, min_vaddr, slot_va) as *const u64;
        let a = unsafe { *slot };
        if a == 0 { continue; }
        // `a` is already an absolute address written by the RELATIVE relocation.
        let f: extern "C" fn() = unsafe { std::mem::transmute(a as usize) };
        f();
    }
    resolver.loaded[idx].init_done = true;

    if !resolver.loaded[idx].unresolved.is_empty() {
        // Do not fail hard yet: report unresolved imports so the caller can decide.
        let _ = &resolver.loaded[idx].unresolved;
    }
    Ok(idx)
}

fn is_host_lib(lib: &str) -> bool {
    let base = lib.rsplit('/').next().unwrap_or(lib);
    base.starts_with("libc.so") || base.starts_with("libm.so") || base.starts_with("libdl.so")
        || base.starts_with("liblog.so") || base.starts_with("libz.so") || base.starts_with("libandroid.so")
        || base.starts_with("libc++_shared") || base.starts_with("libopenmax") || base.starts_with("libEGL")
        || base.starts_with("libGLES")
}

/// dlsym-equivalent lookup across loaded images and host symbols.
pub fn dlsym(resolver: &Resolver, name: &str) -> Option<usize> { resolver.resolve(name) }

/// Look up an exported symbol in a specific loaded image.
pub fn lookup(resolver: &Resolver, image_idx: usize, name: &str) -> Option<usize> {
    resolver.loaded.get(image_idx).and_then(|i| i.exports.get(name).copied())
}

pub fn cstring_ptr(name: &str) -> CString { CString::new(name).unwrap() }
