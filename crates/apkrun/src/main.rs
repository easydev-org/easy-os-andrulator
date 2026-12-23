//! Host-side APK runner: installs an APK (manifest + resources + classes.dex),
//! loads our boot framework DEX, and runs the launcher activity.  Test tool
//! for Linux iteration; the easyos server uses the same library code.

use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::{Host, ResHost, Vm};
use andrulator_apk::{parse_arsc, parse_axml, Apk, AxmlValue};

fn arg_str(root: &andrulator_apk::AxmlElement, path: &[&str]) -> Option<String> {
    let mut cur = root;
    for (i, p) in path.iter().enumerate() {
        if i + 1 == path.len() {
            // final: tag name; read android:name / label
            let child = cur.children.iter().find(|c| &c.name == p)?;
            return Some(child.name.clone());
        }
        cur = cur.children.iter().find(|c| &c.name == p)?;
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: apkrun <boot.dex> <app.apk> [--trace]");
        std::process::exit(2);
    }
    let boot_data = std::fs::read(&args[1]).expect("read boot dex");
    let boot = Dex::parse(&boot_data).expect("parse boot dex");
    let apk_data = std::fs::read(&args[2]).expect("read apk");
    let apk = Apk::parse(apk_data).expect("parse apk");
    println!("apk entries: {:?}", apk.entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>());

    // 1. manifest
    let manifest = apk.read("AndroidManifest.xml").expect("AndroidManifest.xml");
    let root = parse_axml(&manifest).expect("parse AndroidManifest.xml");
    let package = match root.attr("package").map(|a| &a.value) {
        Some(AxmlValue::String(s)) => s.clone(),
        _ => String::from("app"),
    };
    println!("manifest: package={} root={}", package, root.name);
    let app = root.child("application").expect("application element");
    // 2. resources.arsc
    let arsc_data = apk.read("resources.arsc").expect("resources.arsc");
    let arsc = parse_arsc(&arsc_data).expect("parse resources.arsc");
    println!("resources: strings={} packages={}", arsc.strings.len(), arsc.packages.len());
    // app label: attr label is a Ref to a string resource
    let label = app.attr("label").and_then(|a| match &a.value {
        AxmlValue::Ref(id) => arsc.get_string(*id),
        AxmlValue::String(s) => Some(s.clone()),
        _ => None,
    });
    println!("application label: {:?}", label);
    // activities
    let mut activities: Vec<String> = Vec::new();
    for act in app.children_named("activity") {
        let name = act.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
        let full = if name.starts_with('.') { format!("{}{}", package, name) } else if name.contains('.') { name } else { format!("{}.{}", package, name) };
        println!("activity: {} exported={:?}", full, act.attr("exported").map(|a| format!("{:?}", a.value)));
        activities.push(full);
    }
    // resolve resource maps for the Host
    let mut strings = std::collections::BTreeMap::new();
    let mut colors = std::collections::BTreeMap::new();
    for p in &arsc.packages {
        for (id, v) in &p.entries {
            match v.res_type {
                0x03 => { if let Some(s) = arsc.get_string(*id) { strings.insert(*id, s); } }
                0x1c..=0x1f => { colors.insert(*id, v.data); }
                _ => {}
            }
        }
    }
    // 3. DEX from APK
    let mut dexs = vec![boot];
    let mut dex_names: Vec<String> = apk.entries.iter().filter(|e| e.name.starts_with("classes") && e.name.ends_with(".dex")).map(|e| e.name.clone()).collect();
    dex_names.sort();
    for n in &dex_names {
        let d = apk.read(n).expect("classes dex");
        let parsed = Dex::parse(&d).expect("parse classes dex");
        println!("dex {}: classes={} methods={}", n, parsed.classes.len(), parsed.methods.len());
        dexs.push(parsed);
    }
    // optional extra DEX (e.g. vendored kotlin-stdlib) before app classes
    if let Ok(extra) = std::env::var("ANDR_EXTRA_DEX") {
        for p in extra.split(':') {
            if p.is_empty() { continue; }
            match std::fs::read(p) {
                Ok(d) => match Dex::parse(&d) {
                    Ok(parsed) => {
                        println!("extra dex {}: classes={} methods={}", p, parsed.classes.len(), parsed.methods.len());
                        dexs.insert(1, parsed);
                    }
                    Err(e) => { eprintln!("extra dex parse failed: {:?}", e); std::process::exit(1); }
                },
                Err(e) => { eprintln!("extra dex read failed: {}", e); std::process::exit(1); }
            }
        }
    }
    // 4. run launcher activity
    let main_class = format!("L{};", activities.first().cloned().unwrap_or_else(|| format!("{}.MainActivity", package)).replace('.', "/"));
    println!("launching {}", main_class);
    let mut host = FramebufferHost::new();
    let trace = args.iter().any(|a| a == "--trace");
    let mut exc_msg = String::new();
    let (res, lines) = {
        let mut rh = ResHost { inner: &mut host, strings, colors };
        let mut vm = Vm::new(&mut rh, dexs);
        vm.package_name = package.clone();
        vm.activities = activities.clone();
        vm.trace = trace;
        if let Ok(m) = std::env::var("ANDR_TRACE_MATCH") { vm.trace_match = Some(m); }
        if let Ok(v) = std::env::var("ANDR_STEP_LIMIT") { if let Ok(n) = v.parse::<u64>() { vm.step_limit = n; } }
        let r = vm.run_main_class(&main_class);
        if let Err(andrulator::vm::VmError::Throw(ex)) = &r { exc_msg = vm.exc_message(*ex); }
        (r, vm.log_lines)
    };
    for l in &lines { if trace || res.is_err() { eprintln!("{}", l); } }
    match res {
        Ok(()) => {
            println!("label={:?}", label);
            for l in &host.logs { println!("log {}", l); }
            println!("view {}x{} rendered={} lit_pixels={} fb_hash={:016x}", host.view_w, host.view_h, host.rendered, fb_lit(&host), fb_hash(&host));
            let phase8 = host.logs.iter().any(|l| l.contains("PHASE8_LIFECYCLE_PASS"));
            if phase8 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE8_HOST_PASS"); } else { println!("PHASE8_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let pass = host.logs.iter().any(|l| l.contains("PHASE1_ANDROID_PASS")) || host.logs.iter().any(|l| l.contains("PHASE0_ANDROID_PASS")) || host.logs.iter().any(|l| l.contains("PHASE1_STDLIB_PASS")) || host.logs.iter().any(|l| l.contains("PHASE3_COMPOSE_PASS")) || host.logs.iter().any(|l| l.contains("PHASE4_COMPOSE_PASS")) || host.logs.iter().any(|l| l.contains("PHASE6_RENDER_PASS")) || host.logs.iter().any(|l| l.contains("PHASE7_COMPOSE_PASS"));
            let phase7 = host.logs.iter().any(|l| l.contains("PHASE7_COMPOSE_PASS"));
            let compose_only = host.logs.iter().any(|l| l.contains("PHASE4_COMPOSE_PASS")) || host.logs.iter().any(|l| l.contains("PHASE3_COMPOSE_PASS"));
            if phase7 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE7_HOST_PASS"); } else { println!("PHASE7_HOST_FAIL"); std::process::exit(1); }
            } else if pass && (compose_only || (host.rendered && fb_lit(&host) > 0)) { println!("PHASE1_HOST_PASS"); } else { println!("PHASE1_HOST_FAIL"); std::process::exit(1); }
        }
        Err(e) => {
            if exc_msg.is_empty() { eprintln!("vm error: {}", e.msg()); } else { eprintln!("vm exception: {}", exc_msg); }
            std::process::exit(1);
        }
    }
}
