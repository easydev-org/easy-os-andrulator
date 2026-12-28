//! Host-side (Linux) harness for the andrulator VM: feeds DEX files to the
//! Rust VM and prints decoded results.  This is a test tool only; the product
//! runtime target is easyos.

use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::run_app;

// Reuse apkrun's host filesystem + SQLite provider so ABI clients exercise
// the same File/SQLite behavior as the APK runner.
#[path = "../../apkrun/src/hostfs.rs"]
mod hostfs;

/// Load Android framework resources (framework-res.apk) into the host resource
/// table so android.R.* strings/colors/dimens/arrays/styles resolve for ABI
/// clients without an app resources.arsc.
fn load_framework_res(res: &mut andrulator::android::ResData) {
    let mut paths: Vec<String> = Vec::new();
    if let Ok(p) = std::env::var("ANDR_FRAMEWORK_RES") { if !p.is_empty() { paths.push(p); } }
    paths.push(String::from("/root/work/android/sysroot/system/system/framework/framework-res.apk"));
    paths.push(String::from("/system/framework/framework-res.apk"));
    paths.push(String::from("/root/work/android/sysroot/system/system/framework/framework-res.apk"));
    let mut arsc = None;
    for p in paths {
        if let Ok(data) = std::fs::read(&p) {
            if let Ok(apk) = andrulator_apk::Apk::parse(data) {
                if let Ok(d) = apk.read("resources.arsc") {
                    if let Ok(t) = andrulator_apk::parse_arsc(&d) { arsc = Some(t); break; }
                }
            }
        }
    }
    let arsc = match arsc { Some(t) => t, None => return };
    for s in arsc.strings.iter() { res.raw_strings.push(s.clone()); }
    let resolve = |id: u32| -> (u8, u32, String) {
        let mut cur = id;
        for _ in 0..8 {
            match arsc.get_entry(cur) {
                Some(e) => {
                    if e.res_type == 1 && e.data != cur && e.data != 0 { cur = e.data; continue; }
                    let sv = if e.res_type == 3 { arsc.strings.get(e.data as usize).cloned().unwrap_or_default() } else { String::new() };
                    return (e.res_type, e.data, sv);
                }
                None => break,
            }
        }
        (0, 0, String::new())
    };
    // framework-res.apk bundles multiple config-split packages; use only the
    // primary package (id 1) whose type_names are the real resource types.
    for p in arsc.packages.iter() {
        if p.name != "android" || p.id != 1 { continue; }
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
                res.values.insert(*id, (t, d, s));
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: hosttest [--main CLASS] [--static CLASS] <dex>...");
        std::process::exit(2);
    }
    let mut main_class = String::from("Lapp/MainActivity;");
    let mut static_class: Option<String> = None;
    let mut dex_paths: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--main" && i + 1 < args.len() {
            main_class = args[i + 1].clone();
            i += 2;
        } else if args[i] == "--static" && i + 1 < args.len() {
            static_class = Some(args[i + 1].replace('.', "/"));
            i += 2;
        } else {
            dex_paths.push(args[i].clone());
            i += 1;
        }
    }
    let mut dexs = Vec::new();
    for p in &dex_paths {
        let data = std::fs::read(p).expect("read dex");
        match Dex::parse(&data) {
            Ok(mut d) => {
                println!("dex {}: v{} strings={} types={} classes={} methods={}", p, d.version, d.strings.len(), d.types.len(), d.classes.len(), d.methods.len());
                // Same convention as apkrun: the generated ABI overlay DEX is
                // recognized by file name and merged as the SDK declaration
                // layer (overlay=true: bodies route to generic stub, SDK shape
                // and members are merged into hand framework classes).
                if p.ends_with("overlay.dex") || p.ends_with("abi_overlay.dex") { d.overlay = true; }
                dexs.push(d);
            }
            Err(e) => { eprintln!("parse {} failed: {:?}", p, e); std::process::exit(1); }
        }
    }
    let mut host = FramebufferHost::new();
    {
        let data_root = std::env::var("ANDR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/tmp/andr_data"));
        host.fs = Some(Box::new(hostfs::HostFsSqlite::new(data_root)));
        let data_root2 = std::env::var("ANDR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/tmp/andr_data"));
        host.sqlite = Some(Box::new(hostfs::HostFsSqlite::new(data_root2)));
        load_framework_res(&mut host.res);
    }
    let mut vm = andrulator::vm::Vm::new(&mut host, dexs);
    vm.trace = std::env::var("ANDR_TRACE").is_ok();
    if let Some(sc) = static_class {
        // ABI client mode: run `public static void main(String[])` on a
        // plain class and report the console lines / exception.
        let desc = format!("L{};", sc);
        let arr = match vm.alloc_array("[Ljava/lang/String;", 0, andrulator::vm::Val::Ref(0)) {
            Ok(a) => a, Err(e) => { eprintln!("vm error: {}", e.msg()); std::process::exit(1); }
        };
        let res = vm.invoke_static(&desc, "main([Ljava/lang/String;)V", &[andrulator::vm::Val::Ref(arr)]);
        if vm.trace { for l in &vm.log_lines { eprintln!("{}", l); } }
        let err_msg = match &res {
            Err(andrulator::vm::VmError::Throw(ex)) => Some(vm.exc_message(*ex)),
            Err(e) => Some(e.msg()),
            Ok(_) => None,
        };
        drop(vm);
        match res {
            Ok(_) => {
                for l in &host.logs { println!("log {}", l); }
                println!("ABI_CLIENT_PASS {}", sc);
            }
            Err(_) => { eprintln!("vm error: {}", err_msg.unwrap_or_default()); std::process::exit(1); }
        }
        return;
    }
    let res = vm.run_main_class(&main_class);
    if vm.trace || res.is_err() {
        for l in &vm.log_lines { eprintln!("{}", l); }
    }
    drop(vm);
    match res {
        Ok(()) => {
            for l in &host.logs { println!("log {}", l); }
            println!("view {}x{} rendered={} lit_pixels={} fb_hash={:016x}", host.view_w, host.view_h, host.rendered, fb_lit(&host), fb_hash(&host));
            if host.logs.iter().any(|l| l.contains("PHASE0_ANDROID_PASS")) && host.rendered && fb_lit(&host) > 0 {
                println!("PHASE0_HOST_PASS");
            } else {
                println!("PHASE0_HOST_FAIL");
                std::process::exit(1);
            }
        }
        Err(e) => { eprintln!("vm error: {}", e.msg()); std::process::exit(1); }
    }
}
