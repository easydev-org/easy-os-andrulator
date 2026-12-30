//! Minimal integer TLS runtime (variant II) for Android `.so` files loaded by `andrelf`.
//!
//! Each TLS module is given a per-thread block on first access.  `__tls_get_addr` receives a
//! pointer to the `TlsIndex { module, offset }` pair that the linker's `R_X86_64_DTPMOD64`
//! relocation stored in the GOT, and returns a pointer into the calling thread's block.
//! The easyos backend replaces this with the per-thread TCB/TCB area.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

struct Module { init: Vec<u8>, size: usize, align: usize }
static MODULES: OnceLock<Mutex<HashMap<u64, Module>>> = OnceLock::new();
fn modules() -> &'static Mutex<HashMap<u64, Module>> { MODULES.get_or_init(|| Mutex::new(HashMap::new())) }

pub fn register_module(id: u64, init: Vec<u8>, size: usize, align: usize) {
    modules().lock().unwrap().insert(id, Module { init, size, align });
}

#[repr(C)]
pub struct TlsIndex { pub module: u64, pub offset: u64 }

thread_local! {
    static BLOCKS: std::cell::RefCell<HashMap<u64, (Vec<u8>, usize)>> = std::cell::RefCell::new(HashMap::new());
}

/// `__tls_get_addr(TlsIndex*) -> void*`
#[no_mangle]
pub extern "C" fn tls_get_addr(ti: *const TlsIndex) -> *mut u8 {
    if ti.is_null() { return std::ptr::null_mut(); }
    let (module, offset) = unsafe { ((*ti).module, (*ti).offset) };
    BLOCKS.with(|b| {
        let mut blocks = b.borrow_mut();
        if !blocks.contains_key(&module) {
            let m = modules().lock().unwrap();
            let (init, size, align) = match m.get(&module) {
                Some(m) => (m.init.clone(), m.size.max(1), m.align.max(8)),
                None => (Vec::new(), 64, 8),
            };
            let mut buf = vec![0u8; size + align];
            let base = buf.as_ptr() as usize;
            let aligned = (base + align - 1) & !(align - 1);
            let off = aligned - base;
            let n = init.len().min(size);
            buf[off..off + n].copy_from_slice(&init[..n]);
            // Return address of aligned region; we cannot return the Vec pointer directly after
            // moving it into the map, so store (buf, off) and return buf.ptr + off at call time.
            blocks.insert(module, (buf, off));
        }
        let (buf, off) = blocks.get(&module).unwrap();
        add_off(buf.as_ptr() as *mut u8, *off).wrapping_add(offset as usize)
    })
}

fn add_off(p: *mut u8, off: usize) -> *mut u8 { (p as usize + off) as *mut u8 }
