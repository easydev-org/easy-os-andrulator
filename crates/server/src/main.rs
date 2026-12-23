//! andrulator-server — easyos backend for the clean-room Android runtime.
//!
//! Runs as an easyos task: installs an embedded APK (binary manifest +
//! resources.arsc + classes.dex) with our pure-Rust APK reader, loads our own
//! Kotlin `android.*` boot framework DEX, interprets the app with the Rust DEX
//! VM, services native hooks on the easyos console and prints
//! `PHASE1_ANDROID_PASS`.  No linuxserver, no Linux syscalls.

#![no_std]
#![no_main]
#![allow(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicUsize, Ordering};

use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::{Host, Vm, VmError};
use andrulator_apk::{parse_arsc, parse_axml, Apk, AxmlValue};
use easyrt as e;

mod embed { include!(concat!(env!("OUT_DIR"), "/embed.rs")); }

struct Bump;
// Small static heap; all Dex parsing/VM allocations come from untyped-backed
// SharedRegion growth arenas via the allocator below.
static mut HEAP: [u8; 2 << 20] = [0; 2 << 20];
static NEXT: AtomicUsize = AtomicUsize::new(0);
unsafe fn heap_grow() -> bool {
    if ARENA_N >= 32 { return false; }
    let pages: u64 = 4096;
    let rgn = match e::region_create_scatter(pages) { Some(r) => r, None => return false };
    let va = match e::region_map(rgn) { Some(v) => v, None => return false };
    ARENA_LIST[ARENA_N] = (va as *mut u8, (pages as usize) * 4096);
    ARENA_N += 1;
    true
}
static mut ARENA_LIST: [(*mut u8, usize); 32] = [(core::ptr::null_mut(), 0); 32];
static mut ARENA_N: usize = 0;
static mut ARENA_CUR: usize = 0;
static mut ARENA_OFF: usize = 0;

unsafe impl core::alloc::GlobalAlloc for Bump {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let align = if layout.align() < 16 { 16 } else { layout.align() };
        let size = layout.size().max(1);
        // Reference-counted heap growth: allocate from untyped-backed arenas.
        loop {
            if ARENA_CUR < ARENA_N {
                let (base, cap) = ARENA_LIST[ARENA_CUR];
                let off = (ARENA_OFF + align - 1) & !(align - 1);
                if off + size <= cap {
                    ARENA_OFF = off + size;
                    return base.add(off);
                }
                ARENA_CUR += 1;
                ARENA_OFF = 0;
                continue;
            }
            if !heap_grow() { return core::ptr::null_mut(); }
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


/// Switch to `top` (16-byte aligned heap stack) and call `f`, then restore rsp.
/// A static save slot keeps the old stack pointer out of the register allocator.
static mut OLD_RSP: usize = 0;
#[inline(never)]
unsafe fn call_on_stack(top: usize, f: extern "C" fn()) {
    let fval = f as usize;
    core::arch::asm!(
        "mov [rip + {slot}], rsp",
        "mov rsp, {top}",
        "call {f}",
        "mov rsp, [rip + {slot}]",
        slot = sym OLD_RSP,
        top = in(reg) top,
        f = in(reg) fval,
        clobber_abi("C"),
    );
}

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

struct EasyHost {
    fb: FramebufferHost,
    strings: alloc::collections::BTreeMap<u32, String>,
    colors: alloc::collections::BTreeMap<u32, u32>,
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
    fn draw_rect_color(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32, color: u32) { self.fb.draw_rect_color(h, l, t, r, b, color) }
    fn draw_circle_color(&mut self, h: i64, cx: i32, cy: i32, rad: i32, color: u32) { self.fb.draw_circle_color(h, cx, cy, rad, color) }
    fn clear_color(&mut self, h: i64, color: u32) { self.fb.clear_color(h, color) }
    fn set_frame(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32) { self.fb.set_frame(h, l, t, r, b) }
    fn set_color(&mut self, h: i64, color: u32) { self.fb.set_color(h, color) }
    fn draw_text(&mut self, h: i64, x: i32, y: i32, color: u32, text: &str) { self.fb.draw_text(h, x, y, color, text) }
    fn get_string(&mut self, id: u32) -> Option<String> { self.strings.get(&id).cloned() }
    fn get_color(&mut self, id: u32) -> Option<u32> { self.colors.get(&id).copied() }
    fn now_ms(&mut self) -> i64 { e::clock_millis() as i64 }
    fn sleep_ms(&mut self, ms: i64) {
        if ms > 0 {
            // easyos ticks are milliseconds (clock_millis), sleep in ms units.
            e::sleep(ms as u64);
        }
    }
    fn next_input(&mut self) -> Option<(i32, f32, f32)> { self.fb.next_input() }
}

fn fail(msg: &str) -> ! {
    put("[andrulator] ");
    put(msg);
    put("\nPHASE1_ANDROID_FAIL\n");
    e::exit(1);
}

fn main() -> ! {
    put("[andrulator] easyos boot\n");
    let boot_dex_data = embed::BOOT_DEX;
    let boot = match Dex::parse(boot_dex_data) {
        Ok(d) => d,
        Err(err) => fail(&err.0),
    };
    put("[andrulator] boot.dex v"); put(&boot.version);
    put(" classes="); putn(boot.classes.len() as u64); put("\n");

    let apk = match Apk::parse(embed::APP_APK.to_vec()) {
        Ok(a) => a,
        Err(err) => fail(&err.0),
    };
    put("[andrulator] apk entries="); putn(apk.entries.len() as u64); put("\n");

    // 1. manifest
    let manifest = match apk.read("AndroidManifest.xml") { Ok(m) => m, Err(e) => fail(&e.0) };
    let root = match parse_axml(&manifest) { Ok(r) => r, Err(e) => fail(&e.0) };
    let package = match root.attr("package").map(|a| &a.value) {
        Some(AxmlValue::String(s)) => s.clone(),
        _ => String::from("app"),
    };
    put("[andrulator] manifest package="); put(&package); put("\n");
    let app = match root.child("application") { Some(a) => a, None => fail("no <application>") };
    let mut activity_name = String::from(".MainActivity");
    if let Some(act) = app.children_named("activity").next() {
        if let Some(AxmlValue::String(s)) = act.attr("name").map(|a| &a.value) { activity_name = s.clone(); }
    }
    let full = if activity_name.starts_with('.') {
        alloc::format!("{}{}", package, activity_name)
    } else if activity_name.contains('.') {
        activity_name
    } else {
        alloc::format!("{}.{}", package, activity_name)
    };
    let main_class = alloc::format!("L{};", full.replace('.', "/"));
    put("[andrulator] launcher="); put(&main_class); put("\n");

    // 2. resources
    let mut strings: alloc::collections::BTreeMap<u32, String> = alloc::collections::BTreeMap::new();
    let mut colors: alloc::collections::BTreeMap<u32, u32> = alloc::collections::BTreeMap::new();
    match apk.read("resources.arsc") {
        Ok(arsc_data) => match parse_arsc(&arsc_data) {
            Ok(arsc) => {
                put("[andrulator] resources strings="); putn(arsc.strings.len() as u64);
                put(" packages="); putn(arsc.packages.len() as u64); put("\n");
                for p in arsc.packages.iter() {
                    for (id, v) in p.entries.iter() {
                        match v.res_type {
                            0x03 => { if let Some(s) = arsc.get_string(*id) { strings.insert(*id, s); } }
                            0x1c..=0x1f => { colors.insert(*id, v.data); }
                            _ => {}
                        }
                    }
                }
            }
            Err(e) => fail(&e.0),
        },
        Err(_) => {}
    }
    match app.attr("label").and_then(|a| match &a.value {
        AxmlValue::Ref(id) => arsc_label(&apk, *id),
        AxmlValue::String(s) => Some(s.clone()),
        _ => None,
    }) {
        Some(l) => { put("[andrulator] label="); put(&l); put("\n"); }
        None => {}
    }

    // 2b. vendored pure-language library DEX closure (third_party), loaded
    // between boot framework and app classes.
    // Vendored library DEX closure (third_party: kotlin-stdlib, compose runtime,
    // androidx collection, kotlinx-coroutines) travels in a SharedRegion named
    // "andru-db" (too large to embed in the task ELF: easyos spawn limit is
    // 8 MiB). Layout: [u32 ndex][u32 offsets...][u32 sizes...][payloads...].
    let mut dexs: Vec<Dex> = vec![boot];
    let mut db_loaded = false;
    if let Some(slot) = e::cap_slot_named(e::CAP_REGION, b"andru-db") {
        if let Some(va) = e::region_map(slot) {
            let base = va as *const u8;
            let rd32 = |o: usize| -> u32 { unsafe { core::ptr::read_unaligned(base.add(o) as *const u32) } };
            let n = rd32(0) as usize;
            put("[andrulator] db dexs="); putn(n as u64); put("\n");
            db_loaded = true;
            for i in 0..n {
                let off = rd32(4 + i * 4) as usize;
                let len = rd32(4 + n * 4 + i * 4) as usize;
                let raw = unsafe { core::slice::from_raw_parts(base.add(off), len) };
                match Dex::parse(raw) {
                    Ok(d) => {
                        put("[andrulator] extra"); putn(i as u64); put(".dex classes="); putn(d.classes.len() as u64);
                        put(" methods="); putn(d.methods.len() as u64); put("\n");
                        dexs.push(d);
                    }
                    Err(e) => fail(&e.0),
                }
            }
        } else { fail("db region map failed"); }
    }
    if !db_loaded {
        for raw in embed::EXTRA_DEXS.iter() {
            if raw.is_empty() { continue; }
            match Dex::parse(raw) {
                Ok(d) => { dexs.push(d); }
                Err(e) => fail(&e.0),
            }
        }
    }
    let mut names: Vec<String> = apk.entries.iter()
        .filter(|en| en.name.starts_with("classes") && en.name.ends_with(".dex"))
        .map(|en| en.name.clone()).collect();
    names.sort();
    for n in names.iter() {
        match apk.read(n) {
            Ok(d) => match Dex::parse(&d) {
                Ok(parsed) => {
                    put("[andrulator] "); put(n); put(" classes="); putn(parsed.classes.len() as u64);
                    put(" methods="); putn(parsed.methods.len() as u64); put("\n");
                    dexs.push(parsed);
                }
                Err(e) => fail(&e.0),
            },
            Err(e) => fail(&e.0),
        }
    }

    // 4. run on a heap-allocated stack: the deep DEX interpreter recursion for
    // real Compose UI exceeds the 128 KiB fixed task user stack (the kernel
    // stack size per task cannot be changed from the runtime).
    struct VmJob {
        host: EasyHost,
        dexs: Vec<Dex>,
        main_class: String,
        package: String,
        activities: Vec<String>,
        res: Result<(), VmError>,
        exc: String,
        lines: Vec<String>,
    }
    static mut JOB: *mut VmJob = core::ptr::null_mut();
    extern "C" fn vm_entry() {
        unsafe {
            let job = &mut *JOB;
            let mut vm = Vm::new(&mut job.host, core::mem::take(&mut job.dexs));
            vm.package_name = job.package.clone();
            vm.activities = job.activities.clone();
            vm.step_limit = 3_000_000_000;
            let r = vm.run_main_class(&job.main_class);
            if let Err(VmError::Throw(ex)) = &r { job.exc = vm.exc_message(*ex); }
            job.res = r;
            job.lines = core::mem::take(&mut vm.log_lines);
        }
    }
    let act_names: Vec<String> = { let mut v = Vec::new(); if root.child("application").is_some() { v.push(full.clone()); } v };
    let job = alloc::boxed::Box::new(VmJob {
        host: EasyHost { fb: FramebufferHost::new(), strings, colors },
        dexs,
        main_class,
        package: package.clone(),
        activities: act_names,
        res: Ok(()),
        exc: String::new(),
        lines: Vec::new(),
    });
    let job_ptr = alloc::boxed::Box::into_raw(job);
    unsafe {
        JOB = job_ptr;
        let stack_size: usize = 2 << 20;
        let stack = alloc::vec![0u8; stack_size];
        let top = ((stack.as_ptr() as usize) + stack_size) & !0xf;
        call_on_stack(top, vm_entry);
    }
    let job = unsafe { *alloc::boxed::Box::from_raw(job_ptr) };
    let mut host = job.host;
    let mut exc = job.exc;
    let res = job.res;
    let lines = job.lines;
    match res {
        Ok(()) => {
            let lit = fb_lit(&host.fb);
            let hash = fb_hash(&host.fb);
            let rendered = host.fb.rendered;
            let render_pass = lines.iter().any(|l| l.contains("PHASE6_RENDER_PASS"));
            let phase7_pass = lines.iter().any(|l| l.contains("PHASE7_COMPOSE_PASS"));
            let phase8_pass = lines.iter().any(|l| l.contains("PHASE8_LIFECYCLE_PASS"));
            let ui_pass = lines.iter().any(|l| l.contains("PHASE5_UI_PASS"));
            let compose_pass = lines.iter().any(|l| l.contains("PHASE4_COMPOSE_PASS"));
            let pass = compose_pass || lines.iter().any(|l| l.contains("PHASE1_ANDROID_PASS") || l.contains("PHASE1_STDLIB_PASS") || l.contains("PHASE3_COMPOSE_PASS"));
            put("[andrulator] view="); putn(host.fb.view_w.max(0) as u64); put("x"); putn(host.fb.view_h.max(0) as u64);
            put(" rendered="); putn(rendered as u64); put(" lit="); putn(lit as u64);
            put(" fb_hash="); putn(hash); put("\n");
            if phase8_pass && rendered && lit > 0 {
                put("PHASE8_ANDROID_PASS\n");
                e::exit(0);
            }
            if phase7_pass && rendered && lit > 0 {
                put("PHASE7_ANDROID_PASS\n");
                e::exit(0);
            }
            if render_pass || ui_pass || compose_pass || (pass && rendered && lit > 0) {
                if render_pass {
                    put("PHASE6_ANDROID_PASS\n");
                } else if ui_pass {
                    put("PHASE5_ANDROID_PASS\n");
                } else if compose_pass {
                    put("PHASE4_ANDROID_PASS\n");
                } else if lines.iter().any(|l| l.contains("PHASE3_COMPOSE_PASS")) {
                    put("PHASE3_ANDROID_PASS\n");
                } else if lines.iter().any(|l| l.contains("PHASE1_STDLIB_PASS")) {
                    put("PHASE2_ANDROID_PASS\n");
                } else {
                    put("PHASE1_ANDROID_PASS\n");
                }
                e::exit(0);
            } else {
                put("PHASE1_ANDROID_FAIL\n");
                e::exit(1);
            }
        }
        Err(err) => {
            if exc.is_empty() { put("[andrulator] vm error: "); put(&err.msg()); put("\n"); }
            else { put("[andrulator] vm exception: "); put(&exc); put("\n"); }
            put("PHASE1_ANDROID_FAIL\n");
            e::exit(1);
        }
    }
}

/// Resolve an application label reference from resources.arsc (synced with
/// data in Host; done before VM setup).
fn arsc_label(apk: &Apk, id: u32) -> Option<String> {
    let data = apk.read("resources.arsc").ok()?;
    let arsc = parse_arsc(&data).ok()?;
    arsc.get_string(id)
}

e::easy_entry!(main);
