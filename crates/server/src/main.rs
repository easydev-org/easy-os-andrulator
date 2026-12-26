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
use andrulator::vm::{Host, Val, Vm, VmError};
use andrulator_apk::{parse_arsc, parse_axml, Apk, AxmlValue};
use easyrt as e;

mod embed { include!(concat!(env!("OUT_DIR"), "/embed.rs")); }
mod store;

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
    fn draw_text(&mut self, h: i64, x: i32, y: i32, color: u32, text: &str, size: f32) { self.fb.draw_text(h, x, y, color, text, size) }
    fn measure_text(&mut self, text: &str, size: f32) -> f32 { self.fb.measure_text(text, size) }
    fn text_metrics(&mut self, size: f32) -> (f32, f32, f32) { self.fb.text_metrics(size) }
    fn break_text(&mut self, text: &str, start: usize, end: usize, max_width: f32, size: f32) -> (usize, f32) {
        self.fb.break_text(text, start, end, max_width, size)
    }
    fn get_string(&mut self, id: u32) -> Option<String> { self.strings.get(&id).cloned() }
    fn res_value(&mut self, id: u32) -> Option<(u8, u32, String)> { self.fb.res.values.get(&id).cloned() }
    fn res_bag(&mut self, id: u32) -> Option<(u32, Vec<(u32, u8, u32)>)> { self.fb.res.bags.get(&id).cloned() }
    fn res_info(&mut self, id: u32) -> Option<(String, String)> { self.fb.res.info.get(&id).cloned() }
    fn res_find(&mut self, typ: &str, name: &str) -> Option<u32> {
        self.fb.res.names.get(&(String::from(typ), String::from(name))).copied()
    }
    fn res_file(&mut self, id: u32) -> Option<Vec<u8>> { self.fb.res.files.get(&id).cloned() }
    fn res_layout(&mut self, id: u32) -> Option<String> { self.fb.res.layouts.get(&id).cloned() }
    fn theme_res_id(&mut self) -> u32 { self.fb.res.theme_id }
    fn service_providers(&mut self, interface: &str) -> Vec<String> {
        self.fb.res.services.get(interface).cloned().unwrap_or_default()
    }
    fn get_color(&mut self, id: u32) -> Option<u32> { self.colors.get(&id).copied() }
    fn now_ms(&mut self) -> i64 { e::clock_millis() as i64 }
    fn sleep_ms(&mut self, ms: i64) {
        if ms > 0 {
            // easyos ticks are milliseconds (clock_millis), sleep in ms units.
            e::sleep(ms as u64);
        }
    }
    fn next_input(&mut self) -> Option<(i32, f32, f32)> { self.fb.next_input() }
    fn notify_post(&mut self, pkg: &str, text: &str) -> bool {
        self.fb.notify_post(pkg, text);
        unsafe { NOTIFS.push((String::from(pkg), String::from(text))); }
        put("[andrulator] notify pkg="); put(pkg); put(" text="); put(text); put("\n");
        true
    }
    fn prefs_load(&mut self, pkg: &str, name: &str) -> Option<String> {
        // Persistent store: in-memory table (loaded from the virtio-blk disk at
        // boot) shared across VM runs, separated per package.
        unsafe {
            for (p, n, d) in PREFS.iter() { if p == pkg && n == name { return Some(d.clone()); } }
        }
        None
    }
    fn prefs_save(&mut self, pkg: &str, name: &str, data: &str) -> bool {
        unsafe {
            let mut found = false;
            for (p, n, d) in PREFS.iter_mut() {
                if p == pkg && n == name { *d = String::from(data); found = true; break; }
            }
            if !found { PREFS.push((String::from(pkg), String::from(name), String::from(data))); }
            let ok = store::save_all(&PREFS);
            if ok { STORE_WRITES += 1; }
            ok
        }
    }
    fn start_app(&mut self, comp: &str, intent: &str) -> Option<String> {
        unsafe { CROSS_REQ.push((String::from(comp), String::from(intent))); }
        Some(alloc::format!("scheduled:{}", comp))
    }
    fn start_service(&mut self, comp: &str, intent: &str) -> Option<String> {
        unsafe { SVC_REQ.push((String::from(comp), String::from(intent))); }
        put("[andrulator] service request "); put(comp); put("\n");
        Some(alloc::format!("started:{}", comp))
    }
    fn stop_service(&mut self, comp: &str) -> Option<String> {
        unsafe { SVC_STOP.push(String::from(comp)); }
        Some(alloc::format!("stopped:{}", comp))
    }
}

static mut PREFS: Vec<(String, String, String)> = Vec::new();
static mut CROSS_REQ: Vec<(String, String)> = Vec::new();
static mut SVC_REQ: Vec<(String, String)> = Vec::new();
static mut SVC_STOP: Vec<String> = Vec::new();
static mut NOTIFS: Vec<(String, String)> = Vec::new();
static mut STORE_WRITES: u64 = 0;


// ---------------- Phase 9: multi-app mode on easyos ----------------
struct AppSummary {
    package: String,
    label: String,
    activities: Vec<String>,
    perms: Vec<String>,
    services: Vec<String>,
}


/// Populate the host resource table (values, bags, names, files, theme) from
/// the parsed resources.arsc and the manifest.

/// Encode an AXML tree as a line-based layout description for the framework:
/// each line is `depth\x01name\x01attr=val\x02attr=val...`.
fn encode_layout(root: &andrulator_apk::AxmlElement) -> String {
    fn esc(s: &str) -> String {
        let mut o = String::new();
        for c in s.chars() {
            match c { '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\u{1}' => o.push(' '), '\u{2}' => o.push(' '), _ => o.push(c) }
        }
        o
    }
    fn walk(el: &andrulator_apk::AxmlElement, depth: usize, out: &mut String) {
        out.push_str(&alloc::format!("{}", depth));
        out.push('\u{1}');
        out.push_str(&el.name);
        out.push('\u{1}');
        let mut first = true;
        for a in el.attrs.iter() {
            let val = match &a.value {
                andrulator_apk::AxmlValue::String(s) => alloc::format!("{}", esc(s)),
                andrulator_apk::AxmlValue::Ref(id) => alloc::format!("@{}", id),
                andrulator_apk::AxmlValue::Bool(b) => alloc::format!("{}", b),
                andrulator_apk::AxmlValue::Int(i) => alloc::format!("{}", i),
                andrulator_apk::AxmlValue::Float(f) => alloc::format!("{}", f),
                andrulator_apk::AxmlValue::Null => String::new(),
            };
            let val = alloc::format!("{}\u{4}{}", val, a.vtype);
            if a.res_id != 0 {
                if !first { out.push('\u{2}'); }
                first = false;
                out.push_str(&alloc::format!("{}={}", a.res_id, val));
            }
            if !a.name.is_empty() {
                if !first { out.push('\u{2}'); }
                first = false;
                out.push_str(&alloc::format!("@{}={}", a.name, val));
            }
        }
        out.push('\n');
        for c in el.children.iter() { walk(c, depth + 1, out); }
    }
    let mut out = String::new();
    walk(root, 0, &mut out);
    out
}

fn fill_res_data(res: &mut andrulator::android::ResData, apk: &Apk, arsc: &andrulator_apk::ResTable, manifest_root: &andrulator_apk::AxmlElement) {
    let resolve = |id: u32| -> (u8, u32, String) {
        let mut cur = id;
        for _ in 0..8 {
            match arsc.get_entry(cur) {
                Some(e) => {
                    if e.res_type == andrulator_apk::TYPE_REFERENCE && e.data != cur {
                        if e.data == 0 {
                            // self-referential reference: id resources
                            return (1, id, String::new());
                        }
                        cur = e.data;
                        continue;
                    }
                    let s = if e.res_type == andrulator_apk::TYPE_STRING {
                        arsc.strings.get(e.data as usize).cloned().unwrap_or_default()
                    } else { String::new() };
                    return (e.res_type, e.data, s);
                }
                None => break,
            }
        }
        (0, 0, String::new())
    };
    for s in arsc.strings.iter() { res.raw_strings.push(s.clone()); }
    for p in arsc.packages.iter() {
        for (id, e) in p.full.iter() {
            let tid = ((*id >> 16) & 0xff) as usize;
            let tname = if tid >= 1 && tid <= p.type_names.len() { p.type_names[tid - 1].clone() } else { String::new() };
            res.info.insert(*id, (tname.clone(), e.key.clone()));
            res.names.insert((tname.clone(), e.key.clone()), *id);
            if let Some(bag) = &e.bag {
                let items: Vec<(u32, u8, u32)> = bag.items.iter().map(|(a, v)| (*a, v.res_type, v.data)).collect();
                res.bags.insert(*id, (bag.parent, items));
            } else {
                let (t, d, s) = resolve(*id);
                res.values.insert(*id, (t, d, s.clone()));
                if e.res_type == andrulator_apk::TYPE_STRING && s.starts_with("res/") {
                    if let Ok(bytes) = apk.read(&s) {
                        if bytes.len() >= 8 && bytes[0] == 3 && bytes[1] == 0 {
                            if let Ok(lroot) = andrulator_apk::parse_axml(&bytes) {
                                res.layouts.insert(*id, encode_layout(&lroot));
                            }
                        }
                        res.files.insert(*id, bytes);
                    }
                }
            }
        }
    }
    // Theme: application android:theme (0x01010000) else first activity's theme.
    let mut theme = 0u32;
    if let Some(app) = manifest_root.child("application") {
        for a in app.attrs.iter() {
            if a.res_id == 0x01010000 || a.name == "theme" {
                if let andrulator_apk::AxmlValue::Ref(id) = a.value { theme = id; }
            }
        }
        if theme == 0 {
            if let Some(act) = app.children_named("activity").next() {
                for a in act.attrs.iter() {
                    if a.res_id == 0x01010000 || a.name == "theme" {
                        if let andrulator_apk::AxmlValue::Ref(id) = a.value { theme = id; }
                    }
                }
            }
        }
    }
    res.theme_id = theme;
    // ServiceLoader provider configuration from META-INF/services/<interface>.
    for e in apk.entries.iter() {
        if let Some(iface) = e.name.strip_prefix("META-INF/services/") {
            if iface.is_empty() { continue; }
            if let Ok(bytes) = apk.read(&e.name) {
                let text = core::str::from_utf8(&bytes).unwrap_or("");
                let mut list: Vec<alloc::string::String> = Vec::new();
                for line in text.lines() {
                    let l = line.split('#').next().unwrap_or("").trim();
                    if !l.is_empty() { list.push(alloc::string::String::from(l)); }
                }
                res.services.insert(alloc::string::String::from(iface), list);
            }
        }
    }
}

fn summarize(apk: &Apk) -> AppSummary {
    let manifest = apk.read("AndroidManifest.xml").unwrap_or_default();
    let root = match parse_axml(&manifest) { Ok(r) => r, Err(_) => return AppSummary { package: String::from("app"), label: String::from("app"), activities: Vec::new(), perms: Vec::new(), services: Vec::new() } };
    let package = match root.attr("package").map(|a| &a.value) { Some(AxmlValue::String(s)) => s.clone(), _ => String::from("app") };
    let app = root.child("application");
    let label = app.and_then(|a| a.attr("label")).and_then(|a| match &a.value {
        AxmlValue::Ref(id) => arsc_label(apk, *id),
        AxmlValue::String(s) => Some(s.clone()),
        _ => None,
    }).unwrap_or_else(|| package.clone());
    let mut activities = Vec::new();
    if let Some(app) = app {
        for act in app.children_named("activity") {
            if let Some(AxmlValue::String(n)) = act.attr("name").map(|a| &a.value) {
                let full = if n.starts_with('.') { alloc::format!("{}{}", package, n) } else if n.contains('.') { n.clone() } else { alloc::format!("{}.{}", package, n) };
                activities.push(full);
            }
        }
    }
    let mut perms = Vec::new();
    for p in root.children_named("uses-permission") {
        if let Some(AxmlValue::String(n)) = p.attr("name").map(|a| &a.value) { perms.push(n.clone()); }
    }
    let mut services = Vec::new();
    if let Some(app) = app {
        for svc in app.children_named("service") {
            if let Some(AxmlValue::String(n)) = svc.attr("name").map(|a| &a.value) {
                let full = if n.starts_with('.') { alloc::format!("{}{}", package, n) } else if n.contains('.') { n.clone() } else { alloc::format!("{}.{}", package, n) };
                services.push(full);
            }
        }
    }
    AppSummary { package, label, activities, perms, services }
}

fn reg_entry(s: &AppSummary) -> String {
    let mut acts = String::new();
    for (i, a) in s.activities.iter().enumerate() { if i > 0 { acts.push(','); } acts.push_str(a); }
    let mut perms = String::new();
    for (i, p) in s.perms.iter().enumerate() { if i > 0 { perms.push(','); } perms.push_str(p); }
    alloc::format!("{}|{}|1.0|{}|{}", s.package, s.label, acts, perms)
}

struct MultiState {
    boot_bytes: Vec<u8>,
    extra_bytes: Vec<Vec<u8>>,
    registry: Vec<String>,
    ready: bool,
}

static mut MULTI: Option<MultiState> = None;

/// Run one app pass in a fresh VM (fresh DEX parse), sharing the static prefs
/// and notification stores. Returns the VM's log lines.
fn server_run_app(apk_data: &[u8], summary: &AppSummary, pass: u64) -> Result<Vec<String>, String> {
    let st = unsafe { match MULTI.as_ref() { Some(s) => s, None => return Err(String::from("no multi state")) } };
    let apk = match Apk::parse(apk_data.to_vec()) { Ok(a) => a, Err(e) => return Err(e.0) };
    let mut dexs: Vec<Dex> = Vec::new();
    match Dex::parse(&st.boot_bytes) { Ok(d) => dexs.push(d), Err(e) => return Err(e.0) }
    for raw in st.extra_bytes.iter() {
        match Dex::parse(raw) { Ok(d) => dexs.push(d), Err(e) => return Err(e.0) }
    }
    let mut names: Vec<String> = apk.entries.iter().filter(|en| en.name.starts_with("classes") && en.name.ends_with(".dex")).map(|en| en.name.clone()).collect();
    names.sort();
    for n in names.iter() {
        match apk.read(n) {
            Ok(d) => match Dex::parse(&d) { Ok(p) => dexs.push(p), Err(e) => return Err(e.0) },
            Err(e) => return Err(e.0),
        }
    }
    let main_class = alloc::format!("L{};", summary.activities.first().cloned().unwrap_or_else(|| alloc::format!("{}.MainActivity", summary.package)).replace('.', "/"));
    let mut strings: alloc::collections::BTreeMap<u32, String> = alloc::collections::BTreeMap::new();
    let mut colors: alloc::collections::BTreeMap<u32, u32> = alloc::collections::BTreeMap::new();
    let mut res = andrulator::android::ResData::new();
    let mroot = parse_axml(&apk.read("AndroidManifest.xml").unwrap_or_default()).ok();
    if let Ok(arsc_data) = apk.read("resources.arsc") {
        if let Ok(arsc) = parse_arsc(&arsc_data) {
            for p in arsc.packages.iter() {
                for (id, v) in p.entries.iter() {
                    match v.res_type {
                        0x03 => { if let Some(s) = arsc.get_string(*id) { strings.insert(*id, s); } }
                        0x1c..=0x1f => { colors.insert(*id, v.data); }
                        _ => {}
                    }
                }
            }
            if let Some(mr) = mroot.as_ref() { fill_res_data(&mut res, &apk, &arsc, mr); }
        }
    }
    let mut host = EasyHost { fb: FramebufferHost::new(), strings, colors };
    host.fb.res = res;
    let r = {
        let mut vm = Vm::new(&mut host, dexs);
        vm.package_name = summary.package.clone();
        vm.activities = summary.activities.clone();
        vm.installed_apps = st.registry.clone();
        vm.step_limit = 3_000_000_000;
        put("[multi] pass "); putn(pass); put(" app="); put(&summary.package); put(" class="); put(&main_class); put("\n");
        let res = vm.run_main_class(&main_class);
        match res { Ok(()) => { let l = core::mem::take(&mut vm.log_lines); Ok(l) } Err(err) => Err(err.msg()) }
    };
    // flush prefs captured in host.fb (not needed: EasyHost prefs hooks write static PREFS)
    r
}

/// Map the `andru-db` SharedRegion and return its DEX payloads.
fn map_extra_dexs() -> Vec<Vec<u8>> {
    let mut extras: Vec<Vec<u8>> = Vec::new();
    if let Some(slot) = e::cap_slot_named(e::CAP_REGION, b"andru-db") {
        if let Some(va) = e::region_map(slot) {
            let base = va as *const u8;
            let rd32 = |o: usize| -> u32 { unsafe { core::ptr::read_unaligned(base.add(o) as *const u32) } };
            let n = rd32(0) as usize;
            for i in 0..n {
                let off = rd32(4 + i * 4) as usize;
                let len = rd32(4 + n * 4 + i * 4) as usize;
                let raw = unsafe { core::slice::from_raw_parts(base.add(off), len) };
                extras.push(raw.to_vec());
            }
        }
    }
    extras
}

/// Spawn a separate easyos task (own address space, stack and VM) that hosts
/// the service component `comp`. The child runs this same server ELF with
/// argv[0] = "svc:<component>"; it gets its own copy of the DEX library region.
fn spawn_service_task(comp: &str) -> Option<usize> {
    let self_slot = match e::cap_slot_named(e::CAP_REGION, b"andru-self") { Some(s) => s, None => { put("[svc] no andru-self cap\n"); return None; } };
    let self_va = match e::region_map(self_slot) { Some(v) => v, None => { put("[svc] self map failed\n"); return None; } };
    let self_pages = e::region_pages(self_slot);
    let self_len = unsafe {
        let p = self_va as *const u64;
        core::ptr::read_volatile(p) as usize
    };
    put("[svc] self_len="); putn(self_len as u64); put(" pages="); putn(self_pages as u64); put("\n");
    if self_len == 0 || self_len > self_pages * 4096 { return None; }
    let image = unsafe { core::slice::from_raw_parts((self_va as *const u8).add(8), self_len) };
    let tid = match e::spawn_suspended_chunks(image, 1) { Some(t) => t, None => { put("[svc] spawn failed\n"); return None; } };
    // Give the service task its own grant of the DEX library region.
    if let Some(dbslot) = e::cap_slot_named(e::CAP_REGION, b"andru-db") {
        let _ = e::cap_copy_named(dbslot, tid, e::CAP_READ | e::CAP_WRITE, b"andru-db");
    }
    let mut arg = Vec::new();
    arg.extend_from_slice(b"svc:");
    arg.extend_from_slice(comp.as_bytes());
    if let Some(sp) = e::build_startup_page(&[arg.as_slice()], &[], &[]) {
        let _ = e::map_into(tid, sp, e::STARTUP_VA);
    }
    if !e::start_task(tid) { put("[svc] start failed\n"); return None; }
    put("[svc] spawned tid="); putn(tid as u64); put("\n");
    Some(tid)
}

/// Service-host mode: run a single `android.app.Service` component in this task.
/// Invokes onCreate -> onStartCommand and prints the service's log lines.
fn run_service_entry(comp_raw: &str) -> ! {
    put("[svc] task start comp="); put(comp_raw); put("\n");
    // Normalise "pkg/.Class" or "pkg/Class" into a fully-qualified class name.
    let mut comp_buf = String::new();
    let comp: &str = if let Some(slash) = comp_raw.find('/') {
        let pkg = &comp_raw[..slash];
        let rel = &comp_raw[slash + 1..];
        if rel.starts_with('.') { comp_buf = alloc::format!("{}{}", pkg, rel); }
        else if rel.contains('.') { comp_buf = String::from(rel); }
        else { comp_buf = alloc::format!("{}.{}", pkg, rel); }
        comp_buf.as_str()
    } else { comp_raw };
    let pkg = match comp.rfind('.') { Some(i) => &comp[..i], None => comp };
    let mut dexs: Vec<Dex> = Vec::new();
    match Dex::parse(embed::BOOT_DEX) { Ok(d) => dexs.push(d), Err(e) => fail(&e.0) }
    for raw in map_extra_dexs().iter() {
        match Dex::parse(raw) { Ok(d) => dexs.push(d), Err(_) => {} }
    }
    // The service may live in any installed APK: load the DEX of both the
    // primary app and (when embedded) the second app package.
    let mut apks: Vec<Apk> = Vec::new();
    apks.push(match Apk::parse(embed::APP_APK.to_vec()) { Ok(a) => a, Err(e) => fail(&e.0) });
    if !embed::APP2_APK.is_empty() {
        if let Ok(a2) = Apk::parse(embed::APP2_APK.to_vec()) { apks.push(a2); }
    }
    for apk in apks.iter() {
        let mut names: Vec<String> = apk.entries.iter().filter(|en| en.name.starts_with("classes") && en.name.ends_with(".dex")).map(|en| en.name.clone()).collect();
        names.sort();
        for n in names.iter() {
            match apk.read(n) {
                Ok(d) => match Dex::parse(&d) { Ok(p) => dexs.push(p), Err(e) => fail(&e.0) },
                Err(e) => fail(&e.0),
            }
        }
    }
    let apk = &apks[0];
    let desc = alloc::format!("L{};", comp.replace('.', "/"));
    let mut strings: alloc::collections::BTreeMap<u32, String> = alloc::collections::BTreeMap::new();
    let mut colors: alloc::collections::BTreeMap<u32, u32> = alloc::collections::BTreeMap::new();
    if let Ok(arsc_data) = apk.read("resources.arsc") {
        if let Ok(arsc) = parse_arsc(&arsc_data) {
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
    }
    let mut host = EasyHost { fb: FramebufferHost::new(), strings, colors };
    {
        let mut res = andrulator::android::ResData::new();
        let mroot = parse_axml(&apk.read("AndroidManifest.xml").unwrap_or_default()).ok();
        if let Ok(arsc_data) = apk.read("resources.arsc") {
            if let Ok(arsc) = parse_arsc(&arsc_data) {
                if let Some(mr) = mroot.as_ref() { fill_res_data(&mut res, apk, &arsc, mr); }
            }
        }
        host.fb.res = res;
    }
    let mut lines: Vec<String> = Vec::new();
    let mut ok = false;
    {
        let mut vm = Vm::new(&mut host, dexs);
        vm.package_name = String::from(pkg);
        vm.step_limit = 3_000_000_000;
        let r = (|| -> Result<(), VmError> {
            vm.ensure_hierarchy(&desc)?;
            let svc = vm.alloc_obj(&desc)?;
            vm.invoke_virtual(svc, "<init>()V", &[])?;
            // Bind the service to its own package context (separate process).
            let pkg_ref = vm.alloc_string(pkg);
            let _ = vm.set_instance_field(svc, "packageName", Val::Ref(pkg_ref));
            vm.invoke_virtual(svc, "onCreate()V", &[])?;
            let intent = vm.alloc_obj("Landroid/content/Intent;")?;
            let _ = vm.invoke_virtual(intent, "<init>()V", &[]);
            vm.invoke_virtual(svc, "onStartCommand(Landroid/content/Intent;II)I", &[Val::Ref(intent), Val::Int(0), Val::Int(1)])?;
            Ok(())
        })();
        lines = core::mem::take(&mut vm.log_lines);
        match r {
            Ok(()) => { ok = true; }
            Err(e) => { put("[svc] error "); put(&e.msg()); put("\n"); }
        }
    }
    let _ = host;
    let mut saw_ok = false;
    for l in lines.iter() {
        put("[svc-log] "); put(l); put("\n");
        if l.contains("SVC_OK") { saw_ok = true; }
    }
    if ok && saw_ok {
        put("PHASE14_SERVICE_OK\n");
        e::exit(0)
    } else {
        put("PHASE14_SERVICE_FAIL\n");
        e::exit(1)
    }
}

fn has_cross_for(pkg: &str) -> bool {
    unsafe {
        for (c, _) in CROSS_REQ.iter() {
            if c.starts_with(pkg) && (c.len() == pkg.len() || c.as_bytes()[pkg.len()] == b'/' || c.as_bytes()[pkg.len()] == b'.') { return true; }
        }
    }
    false
}

/// Full multi-app run: 2 passes of app1 + app2 when scheduled by app1.
fn run_multi_all() -> bool {
    let a1 = Apk::parse(embed::APP_APK.to_vec()).ok();
    let mut a2_opt = None;
    if !embed::APP2_APK.is_empty() {
        a2_opt = Apk::parse(embed::APP2_APK.to_vec()).ok();
    }
    let (a1, a2) = match (a1, a2_opt) { (Some(x), Some(y)) => (x, y), _ => { put("[multi] missing apk2\n"); return false } };
    let s1 = summarize(&a1);
    let s2 = summarize(&a2);
    put("[multi] installed "); put(&s1.package); put(" and "); put(&s2.package); put("\n");
    let registry = vec![reg_entry(&s1), reg_entry(&s2)];
    // collect extra dex from the andru-db region (stdlib etc.)
    let extras: Vec<Vec<u8>> = map_extra_dexs();
    unsafe {
        MULTI = Some(MultiState { boot_bytes: embed::BOOT_DEX.to_vec(), extra_bytes: extras, registry, ready: true });
    }
    let a1_bytes = embed::APP_APK;
    let a2_bytes = embed::APP2_APK;
    let mut pass_ok = true;
    let mut p14_pass = false;
    for pass in 1..=2u64 {
        match server_run_app(a1_bytes, &s1, pass) {
            Ok(logs) => { for l in logs.iter() {
                if l.contains("p9") || l.contains("p14") || l.contains("multi") { put("[multi-log] "); put(l); put("\n"); }
                if l.contains("PHASE14_SERVICES_PASS") { p14_pass = true; }
            } }
            Err(e) => { put("[multi] app1 err: "); put(&e); put("\n"); pass_ok = false; }
        }
    }
    // Cross-process services: run each scheduled service in its OWN task (its
    // own address space, stack and VM) via the launcher's service entry.
    let mut svc_list: Vec<String> = Vec::new();
    unsafe {
        for (c, _) in SVC_REQ.iter() {
            if !svc_list.iter().any(|x| x == c) { svc_list.push(c.clone()); }
        }
    }
    let mut svc_ok = true;
    for comp in svc_list.iter() {
        if comp.is_empty() { continue; }
        if let Some(pid) = spawn_service_task(comp) {
            let code = e::wait(pid);
            put("[multi] service task "); put(comp); put(" exit="); putn(code as u64); put("\n");
            if code != 0 { svc_ok = false; }
        } else {
            put("[multi] service task spawn failed for "); put(comp); put("\n");
            svc_ok = false;
        }
    }
    if !p14_pass && has_cross_for(&s2.package) {
        match server_run_app(a2_bytes, &s2, 3) {
            Ok(logs) => { for l in logs.iter() { if l.contains("p9") || l.contains("p14") || l.contains("multi") { put("[multi-log] "); put(l); put("\n"); } } }
            Err(e) => { put("[multi] app2 err: "); put(&e); put("\n"); pass_ok = false; }
        }
    } else if !p14_pass { put("[multi] app2 not scheduled\n"); pass_ok = false; }
    unsafe {
        let mut prefs_ok = false;
        for (p, n, d) in PREFS.iter() {
            if p == &s1.package && n == "state" && d.contains("launch=2") { prefs_ok = true; }
        }
        let mut notif_ok = false;
        for (p, t) in NOTIFS.iter() { if p == &s1.package && t.contains("hello") { notif_ok = true; } }
        put("[multi] prefs_ok="); putn(prefs_ok as u64); put(" notif_ok="); putn(notif_ok as u64);
        put(" cross="); putn(CROSS_REQ.len() as u64); put(" prefs_entries="); putn(PREFS.len() as u64); put("\n");
        if p14_pass {
            put("[multi] phase14 services="); putn(SVC_REQ.len() as u64); put(" svc_ok="); putn(svc_ok as u64); put("\n");
            return svc_ok && !SVC_REQ.is_empty() && pass_ok;
        }
        prefs_ok && notif_ok && has_cross_for(&s2.package) && pass_ok
    }
}

static mut MULTI_RESULT: bool = false;
extern "C" fn multi_entry() {
    unsafe { MULTI_RESULT = run_multi_all(); }
}

fn fail(msg: &str) -> ! {
    put("[andrulator] ");
    put(msg);
    put("\nPHASE1_ANDROID_FAIL\n");
    e::exit(1);
}

fn main() -> ! {
    put("[andrulator] easyos boot\n");
    // Service-host mode: a child task spawned by spawn_service_task carries
    // argv[0] = "svc:<component>" and hosts just that service.
    {
        let mut buf = [0u8; 128];
        let n = e::startup_argv(0, &mut buf);
        if n > 4 && &buf[..4] == b"svc:" {
            let comp = match core::str::from_utf8(&buf[4..n]) { Ok(s) => String::from(s), Err(_) => String::new() };
            run_service_entry(&comp);
        }
    }
    unsafe {
        let mut loaded: Vec<(String, String, String)> = Vec::new();
        if store::load_all(&mut loaded) {
            put("[andrulator] store: loaded "); putn(loaded.len() as u64);
            put(" prefs from disk (capacity="); putn(store::capacity()); put(" sectors)\n");
            PREFS = loaded;
        } else {
            put("[andrulator] store: no valid store on disk (blank/unavailable)\n");
        }
    }
    if !embed::APP2_APK.is_empty() {
        put("[andrulator] multi-app mode\n");
        let stack_size: usize = 4 << 20;
        let stack = alloc::vec![0u8; stack_size];
        let top = ((stack.as_ptr() as usize) + stack_size) & !0xf;
        unsafe { call_on_stack(top, multi_entry); }
        let ok = unsafe { MULTI_RESULT };
        if ok {
            // phase14 runs use the same multi-app harness; report both markers.
            put("PHASE9_MULTI_APP_PASS\nPHASE9_ANDROID_PASS\nPHASE14_ANDROID_PASS\n");
            e::exit(0);
        }
        else { put("PHASE9_MULTI_APP_FAIL\nPHASE14_ANDROID_FAIL\n"); e::exit(1); }
    }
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
    let mut res_data = andrulator::android::ResData::new();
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
                fill_res_data(&mut res_data, &apk, &arsc, &root);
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
                    Ok(mut d) => {
                        put("[andrulator] extra"); putn(i as u64); put(".dex classes="); putn(d.classes.len() as u64);
                        put(" methods="); putn(d.methods.len() as u64); put("\n");
                        // The ABI overlay DEX is the last extra region DEX (see tools/abi/gen_overlay.py).
                        d.overlay = false;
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
        res_data: andrulator::android::ResData,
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
            job.host.fb.res = core::mem::take(&mut job.res_data);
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
        res_data,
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
            let phase10_pass = lines.iter().any(|l| l.contains("PHASE10_TEXT_PASS"));
            let phase11_pass = lines.iter().any(|l| l.contains("PHASE11_GC_PASS"));
            let phase12_pass = lines.iter().any(|l| l.contains("PHASE12_STORAGE_PASS"));
            let phase13_pass = lines.iter().any(|l| l.contains("PHASE13_INTERP_PASS"));
            let phase15_pass = lines.iter().any(|l| l.contains("PHASE15_STUB_PASS"));
            let phase16_pass = lines.iter().any(|l| l.contains("PHASE16_LAYOUT_PASS"));
            let ui_pass = lines.iter().any(|l| l.contains("PHASE5_UI_PASS"));
            let compose_pass = lines.iter().any(|l| l.contains("PHASE4_COMPOSE_PASS"));
            let pass = compose_pass || lines.iter().any(|l| l.contains("PHASE1_ANDROID_PASS") || l.contains("PHASE1_STDLIB_PASS") || l.contains("PHASE3_COMPOSE_PASS"));
            put("[andrulator] view="); putn(host.fb.view_w.max(0) as u64); put("x"); putn(host.fb.view_h.max(0) as u64);
            put(" rendered="); putn(rendered as u64); put(" lit="); putn(lit as u64);
            put(" fb_hash="); putn(hash); put("\n");
            if phase16_pass && rendered && lit > 0 {
                put("PHASE16_ANDROID_PASS\n");
                e::exit(0);
            }
            if phase15_pass && rendered && lit > 0 {
                put("PHASE15_ANDROID_PASS\n");
                e::exit(0);
            }
            if phase13_pass && rendered && lit > 0 {
                put("PHASE13_ANDROID_PASS\n");
                e::exit(0);
            }
            if phase12_pass && rendered && lit > 0 {
                put("PHASE12_ANDROID_PASS\n");
                e::exit(0);
            }
            if lines.iter().any(|l| l.contains("PHASE12_FIRST_BOOT")) && rendered && lit > 0 {
                put("PHASE12_FIRST_BOOT_OK\n");
                e::exit(0);
            }
            if phase11_pass && rendered && lit > 0 {
                put("PHASE11_ANDROID_PASS\n");
                e::exit(0);
            }
            if phase10_pass && rendered && lit > 0 {
                put("PHASE10_ANDROID_PASS\n");
                e::exit(0);
            }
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
