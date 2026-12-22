//! Host-side (Linux) harness for the andrulator VM: feeds DEX files to the
//! Rust VM and prints decoded results.  This is a test tool only; the product
//! runtime target is easyos.

use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::run_app;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: hosttest [--main CLASS] <dex>...");
        std::process::exit(2);
    }
    let mut main_class = String::from("Lapp/MainActivity;");
    let mut dex_paths: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--main" && i + 1 < args.len() {
            main_class = args[i + 1].clone();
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
            Ok(d) => {
                println!("dex {}: v{} strings={} types={} classes={} methods={}", p, d.version, d.strings.len(), d.types.len(), d.classes.len(), d.methods.len());
                dexs.push(d);
            }
            Err(e) => { eprintln!("parse {} failed: {:?}", p, e); std::process::exit(1); }
        }
    }
    let mut host = FramebufferHost::new();
    let mut vm = andrulator::vm::Vm::new(&mut host, dexs);
    vm.trace = std::env::var("ANDR_TRACE").is_ok();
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
