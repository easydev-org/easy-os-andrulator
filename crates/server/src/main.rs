//! andrulator-server — easyos backend for the clean-room Android runtime.
//!
//! Runs as an easyos task: interprets the embedded boot framework DEX and app
//! DEX with the Rust VM, services native hooks (Log, View, Canvas) on the
//! easyos console, and prints `PHASE0_ANDROID_PASS` when the sample app
//! completes its render + log path.  No linuxserver, no Linux syscalls.

#![no_std]
#![no_main]
#![allow(unsafe_code)]

extern crate alloc;

use core::sync::atomic::{AtomicUsize, Ordering};
use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::{Host, Vm};
use easyrt as e;

mod embed { include!(concat!(env!("OUT_DIR"), "/embed.rs")); }

// Bump allocator over a static BSS heap: the VM allocates its objects in the
// Rust arena (no guest address space is involved), so no frames are needed.
struct Bump;
static mut HEAP: [u8; 16 << 20] = [0; 16 << 20];
static NEXT: AtomicUsize = AtomicUsize::new(0);
unsafe impl core::alloc::GlobalAlloc for Bump {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let align = if layout.align() < 16 { 16 } else { layout.align() };
        let base = core::ptr::addr_of_mut!(HEAP) as *mut u8;
        loop {
            let cur = NEXT.load(Ordering::Relaxed);
            let aligned = (cur + align - 1) & !(align - 1);
            let end = aligned + layout.size().max(1);
            if end > HEAP.len() { return core::ptr::null_mut(); }
            if NEXT.compare_exchange(cur, end, Ordering::SeqCst, Ordering::Relaxed).is_ok() {
                return base.add(aligned);
            }
        }
    }
    unsafe fn dealloc(&self, _p: *mut u8, _l: core::alloc::Layout) {}
    unsafe fn realloc(&self, p: *mut u8, l: core::alloc::Layout, new_size: usize) -> *mut u8 {
        let np = self.alloc(core::alloc::Layout::from_size_align(new_size.max(1), l.align()).unwrap_or(l));
        if !np.is_null() && !p.is_null() {
            core::ptr::copy_nonoverlapping(p, np, l.size().min(new_size));
        }
        np
    }
}
#[global_allocator]
static ALLOC: Bump = Bump;

fn put(s: &str) { e::console_write(s.as_bytes()); }
fn putn(mut v: u64) {
    let mut buf = [0u8; 20];
    let mut n = 0;
    if v == 0 { put("0"); return; }
    while v > 0 { buf[n] = b'0' + (v % 10) as u8; v /= 10; n += 1; }
    let mut out = [0u8; 20];
    for i in 0..n { out[i] = buf[n - 1 - i]; }
    e::console_write(&out[..n]);
}

/// Console + virtual framebuffer host for easyos.
struct EasyHost {
    fb: FramebufferHost,
}

impl Host for EasyHost {
    fn log(&mut self, tag: &str, msg: &str) {
        put("[andrulator] ");
        put(tag);
        put(": ");
        put(msg);
        put("\n");
        self.fb.log(tag, msg);
    }
    fn create_view(&mut self, w: i32, h: i32) -> i64 { self.fb.create_view(w, h) }
    fn render_view(&mut self, h: i64) -> bool { self.fb.render_view(h) }
    fn draw_rect(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32) { self.fb.draw_rect(h, l, t, r, b) }
}

fn main() -> ! {
    put("[andrulator] easyos boot\n");
    let boot = match Dex::parse(embed::BOOT_DEX) {
        Ok(d) => d,
        Err(err) => { put("[andrulator] boot dex parse error: "); put(&err.0); put("\n"); e::exit(2); }
    };
    put("[andrulator] boot.dex v"); put(&boot.version);
    put(" classes="); putn(boot.classes.len() as u64); put("\n");
    let app = match Dex::parse(embed::APP_DEX) {
        Ok(d) => d,
        Err(err) => { put("[andrulator] app dex parse error: "); put(&err.0); put("\n"); e::exit(2); }
    };
    put("[andrulator] app.dex v"); put(&app.version);
    put(" classes="); putn(app.classes.len() as u64); put("\n");
    let mut host = EasyHost { fb: FramebufferHost::new() };
    let (result, lines) = {
        let mut vm = Vm::new(&mut host, alloc::vec![boot, app]);
        let r = vm.run_main_class(embed::MAIN_CLASS);
        (r, vm.log_lines)
    };
    match result {
        Ok(()) => {
            let lit = fb_lit(&host.fb);
            let hash = fb_hash(&host.fb);
            let rendered = host.fb.rendered;
            let pass = lines.iter().any(|l| l.contains("PHASE0_ANDROID_PASS"));
            put("[andrulator] view="); putn(host.fb.view_w.max(0) as u64); put("x"); putn(host.fb.view_h.max(0) as u64);
            put(" rendered="); putn(rendered as u64);
            put(" lit="); putn(lit as u64);
            put(" fb_hash="); putn(hash);
            put("\n");
            if pass && rendered && lit > 0 {
                put("PHASE0_ANDROID_PASS\n");
                e::exit(0);
            } else {
                put("PHASE0_ANDROID_FAIL\n");
                e::exit(1);
            }
        }
        Err(err) => {
            put("[andrulator] vm error: "); put(&err.msg()); put("\n");
            put("PHASE0_ANDROID_FAIL\n");
            e::exit(1);
        }
    }
}

e::easy_entry!(main);
