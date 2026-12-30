//! Host-side APK runner: installs an APK (manifest + resources + classes.dex),
//! loads our boot framework DEX, and runs the launcher activity.  Test tool
//! for Linux iteration; the easyos server uses the same library code.

mod hostfs;
mod hostnet;
mod nativelib;
mod apksig;
mod harfbuzz;
mod mediadecode;
mod videodecode;
mod vulkan_probe;
mod jarverify;
use andrulator::android::{fb_hash, fb_lit, FramebufferHost};
use andrulator::dex::Dex;
use andrulator::vm::{Val, Host, ResHost, Vm};
use andrulator_apk::{parse_arsc, parse_axml, Apk, AxmlValue};

static mut APKRUN_T0: Option<std::time::Instant> = None;
fn apkrun_init_clock() { unsafe { APKRUN_T0 = Some(std::time::Instant::now()); } }
fn apkrun_now_ms() -> i64 {
    unsafe { match APKRUN_T0 { Some(t) => t.elapsed().as_millis() as i64, None => 0 } }
}
fn apkrun_wall_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
fn apkrun_sleep(ms: i64) {
    if ms > 0 { std::thread::sleep(std::time::Duration::from_millis(ms as u64)); }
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
        out.push_str(&format!("{}", depth));
        out.push('\u{1}');
        out.push_str(&el.name);
        out.push('\u{1}');
        let mut first = true;
        for a in el.attrs.iter() {
            let val = match &a.value {
                andrulator_apk::AxmlValue::String(s) => format!("{}", esc(s)),
                andrulator_apk::AxmlValue::Ref(id) => format!("@{}", id),
                andrulator_apk::AxmlValue::Bool(b) => format!("{}", b),
                andrulator_apk::AxmlValue::Int(i) => format!("{}", i),
                andrulator_apk::AxmlValue::Float(f) => format!("{}", f),
                andrulator_apk::AxmlValue::Null => String::new(),
            };
            // Preserve the raw Res_value type so the framework TypedArray can
            // distinguish floats, dimensions, colors and plain strings.
            let val = format!("{}\u{4}{}", val, a.vtype);
            // numeric key for attribute resource ids (used by TypedArray /
            // android:* and app:* attributes)
            if a.res_id != 0 {
                if !first { out.push('\u{2}'); }
                first = false;
                out.push_str(&format!("{}={}", a.res_id, val));
            }
            // named key for every attribute (used by getAttributeValue(ns, name))
            if !a.name.is_empty() {
                if !first { out.push('\u{2}'); }
                first = false;
                out.push_str(&format!("@{}={}", a.name, val));
            }
        }
        out.push('\n');
        for c in el.children.iter() { walk(c, depth + 1, out); }
    }
    let mut out = String::new();
    walk(root, 0, &mut out);
    out
}

/// Flat framework string/color maps (android.R.string.*, android.R.color.*)
/// built once from framework-res.apk so apps referencing framework resource
/// ids directly (e.g. android.R.string.ok) resolve them.
fn framework_maps() -> &'static (std::collections::BTreeMap<u32, String>, std::collections::BTreeMap<u32, u32>) {
    use std::sync::OnceLock;
    static FM: OnceLock<(std::collections::BTreeMap<u32, String>, std::collections::BTreeMap<u32, u32>)> = OnceLock::new();
    FM.get_or_init(|| {
        let mut strings = std::collections::BTreeMap::new();
        let mut colors = std::collections::BTreeMap::new();
        if let Some(ft) = framework_res() {
            for p in ft.packages.iter() {
                for (id, e) in p.full.iter() {
                    if *id < 0x0100_0000 || *id >= 0x0200_0000 { continue; }
                    match e.res_type {
                        andrulator_apk::TYPE_STRING => {
                            if let Some(s) = ft.get_string(*id) { strings.insert(*id, s); }
                        }
                        0x1c..=0x1f => { colors.insert(*id, e.data); }
                        andrulator_apk::TYPE_REFERENCE => {
                            if let Some(s) = ft.get_string(*id) {
                                if s.starts_with('#') || s.starts_with("res/") || !s.is_empty() {
                                    // Only treat non-file strings as strings; color XML paths are skipped.
                                    if !s.starts_with("res/") { strings.insert(*id, s); }
                                }
                            }
                            let mut cur = e.data;
                            for _ in 0..8 {
                                match ft.get_entry(cur) {
                                    Some(fe) if fe.res_type == andrulator_apk::TYPE_REFERENCE && fe.data != cur => { cur = fe.data; }
                                    Some(fe) if (0x1c..=0x1f).contains(&fe.res_type) => { colors.insert(*id, fe.data); break; }
                                    _ => break,
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        (strings, colors)
    })
}

fn parse_hex_color(s: &str) -> Option<u32> {
    let t = s.trim().strip_prefix('#')?;
    u32::from_str_radix(t, 16).ok().map(|v| match t.len() {
        3 => {
            let r = (v >> 8) & 0xf; let g = (v >> 4) & 0xf; let b = v & 0xf;
            0xff00_0000 | (r << 20) | (r << 16) | (g << 12) | (g << 8) | (b << 4) | b
        }
        6 => 0xff00_0000 | v,
        8 => v,
        _ => v,
    })
}

/// Parsed Android framework resources (framework-res.apk). Used to resolve
/// references into package 0x01 (android.R.*) that apps inherit from the
/// platform theme/layouts. Loaded lazily from ANDR_FRAMEWORK_RES or the
/// sysroot path; absent on hosts without it (falls back to the small builtin
/// color/string table in the VM).
fn framework_res() -> Option<&'static andrulator_apk::ResTable> {
    use std::sync::OnceLock;
    static FR: OnceLock<Option<andrulator_apk::ResTable>> = OnceLock::new();
    FR.get_or_init(|| {
        let mut paths: Vec<String> = Vec::new();
        if let Ok(p) = std::env::var("ANDR_FRAMEWORK_RES") { if !p.is_empty() { paths.push(p); } }
        paths.push(String::from("/root/work/android/sysroot/system/system/framework/framework-res.apk"));
        paths.push(String::from("/system/framework/framework-res.apk"));
        for p in paths {
            let data = match std::fs::read(&p) { Ok(d) => d, Err(_) => continue };
            let apk = match Apk::parse(data) { Ok(a) => a, Err(_) => continue };
            let arsc_data = match apk.read("resources.arsc") { Ok(d) => d, Err(_) => continue };
            if let Ok(t) = parse_arsc(&arsc_data) { return Some(t); }
        }
        None
    }).as_ref()
}

fn fill_res_data(res: &mut andrulator::android::ResData, apk: &Apk, arsc: &andrulator_apk::ResTable, manifest_root: &andrulator_apk::AxmlElement) {
    let fw = framework_res();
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
                None => {
                    // Reference into the Android framework package
                    // (android.R.*): resolve through framework-res.apk when
                    // available, else keep the reference for the VM fallback.
                    if cur >= 0x0100_0000 && cur < 0x0200_0000 {
                        // Preserve the established builtin fallback colors (the
                        // 11-APK corpus baselines depend on them); use the real
                        // framework table for everything else.
                        if andrulator::java::framework_color(cur).is_some() {
                            return (andrulator_apk::TYPE_REFERENCE, cur, String::new());
                        }
                        if let Some(ft) = fw {
                            let mut fcur = cur;
                            for _ in 0..8 {
                                match ft.get_entry(fcur) {
                                    Some(fe) => {
                                        if fe.res_type == andrulator_apk::TYPE_REFERENCE && fe.data != fcur {
                                            if fe.data == 0 { return (1, fcur, String::new()); }
                                            fcur = fe.data;
                                            continue;
                                        }
                                        let fs = if fe.res_type == andrulator_apk::TYPE_STRING {
                                            ft.strings.get(fe.data as usize).cloned().unwrap_or_default()
                                        } else { String::new() };
                                        return (fe.res_type, fe.data, fs);
                                    }
                                    None => break,
                                }
                            }
                        }
                        return (andrulator_apk::TYPE_REFERENCE, cur, String::new());
                    }
                    break;
                }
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
                if tname == "plurals" {
                    let mut plist: Vec<(u32, String)> = Vec::new();
                    for (a, v) in bag.items.iter() {
                        let sv = if v.res_type == andrulator_apk::TYPE_STRING {
                            arsc.strings.get(v.data as usize).cloned()
                        } else if v.res_type == andrulator_apk::TYPE_REFERENCE {
                            arsc.get_string(v.data)
                        } else { None };
                        if let Some(sv) = sv { plist.push((*a, sv)); }
                    }
                    res.plurals.insert(*id, plist);
                }
            } else {
                let (t, d, s) = resolve(*id);
                res.values.insert(*id, (t, d, s.clone()));
                if t == andrulator_apk::TYPE_STRING && s.starts_with("res/") {
                    if let Ok(bytes) = apk.read(&s) {
                        // Parse every Android binary XML (layouts, menus, xml,
                        // vector/animated drawables, ...) through the same
                        // structure so LayoutInflater and XmlResourceParser can
                        // both read it. Also register under resource aliases
                        // (e.g. @color/foo -> @color/bar xml) so getXml works.
                        if bytes.len() >= 8 && bytes[0] == 3 && bytes[1] == 0 {
                            if let Ok(lroot) = andrulator_apk::parse_axml(&bytes) {
                                let enc = encode_layout(&lroot);
                                res.layouts.insert(*id, enc.clone());
                                if d != 0 && d != *id { res.layouts.insert(d, enc); }
                            }
                        }
                        res.files.insert(*id, bytes);
                    }
                }
            }
        }
    }
    // Framework style bags (android:style/* from framework-res.apk): app theme
    // parent chains terminate at framework styles (e.g. Theme.Material.*), and
    // AppCompat validates windowActionBar/windowNoTitle flags inherited through
    // that chain. Only inline scalar items are merged (references/strings would
    // dangle because framework resource values are not loaded into the table).
    if let Some(ft) = fw {
        for p in ft.packages.iter() {
            for (id, e) in p.full.iter() {
                if *id < 0x0100_0000 || *id >= 0x0200_0000 { continue; }
                if res.bags.contains_key(id) { continue; }
                if let Some(bag) = &e.bag {
                    let items: Vec<(u32, u8, u32)> = bag.items.iter()
                        .filter(|(_, v)| v.res_type != andrulator_apk::TYPE_REFERENCE && v.res_type != andrulator_apk::TYPE_STRING)
                        .map(|(a, v)| (*a, v.res_type, v.data))
                        .collect();
                    if !items.is_empty() || bag.parent != 0 {
                        res.bags.insert(*id, (bag.parent, items));
                    }
                    if !res.info.contains_key(id) {
                        res.info.insert(*id, (String::from("style"), e.key.clone()));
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
    // APK assets (assets/...) for AssetManager.open/list.
    for e in apk.entries.iter() {
        if let Some(rel) = e.name.strip_prefix("assets/") {
            if rel.is_empty() || rel.ends_with('/') { continue; }
            if let Ok(bytes) = apk.read(&e.name) {
                res.assets.insert(String::from(rel), bytes);
            }
        }
    }
    // Non-asset APK entries (e.g. com/foo/res/pids.csv) as classpath resources
    // for Class.getResource / getResourceAsStream.
    for e in apk.entries.iter() {
        if e.name.starts_with("assets/") || e.name.starts_with("res/") || e.name.starts_with("META-INF/") || e.name.ends_with(".dex") || e.name == "resources.arsc" || e.name == "AndroidManifest.xml" { continue; }
        if e.name.ends_with('/') { continue; }
        if let Ok(bytes) = apk.read(&e.name) { res.class_resources.insert(e.name.clone(), bytes); }
    }
    // ServiceLoader provider configuration from META-INF/services/<interface>.
    for e in apk.entries.iter() {
        if let Some(iface) = e.name.strip_prefix("META-INF/services/") {
            if iface.is_empty() { continue; }
            if let Ok(bytes) = apk.read(&e.name) {
                let text = core::str::from_utf8(&bytes).unwrap_or("");
                let mut list: Vec<String> = Vec::new();
                for line in text.lines() {
                    let l = line.split('#').next().unwrap_or("").trim();
                    if !l.is_empty() { list.push(String::from(l)); }
                }
                res.services.insert(String::from(iface), list);
            }
        }
    }
}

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


/// Merge a base APK and a config split APK into one stored ZIP file (base entries + split entries
/// except manifest/resources.arsc, with split classesN.dex renamed to split<N>.dex).
fn merge_split_apk(base_path: &str, split_path: &str) -> Result<String, String> {
    let base_data = std::fs::read(base_path).map_err(|e| e.to_string())?;
    let split_data = std::fs::read(split_path).map_err(|e| e.to_string())?;
    let base = Apk::parse(base_data.clone()).map_err(|e| e.0)?;
    let split = Apk::parse(split_data.clone()).map_err(|e| e.0)?;
    let mut out: Vec<u8> = Vec::new();
    let mut cd: Vec<u8> = Vec::new();
    let mut n = 0u32;
    let mut add = |name: &str, data: &[u8], out: &mut Vec<u8>, cd: &mut Vec<u8>, n: &mut u32| {
        let off = out.len() as u32;
        let crc = andrulator_apk::crc32(data);
        let mut lh = Vec::with_capacity(30 + name.len());
        lh.extend_from_slice(b"PK\x03\x04");
        lh.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // version, flags, method=0, time, date
        lh.extend_from_slice(&crc.to_le_bytes());
        lh.extend_from_slice(&(data.len() as u32).to_le_bytes());
        lh.extend_from_slice(&(data.len() as u32).to_le_bytes());
        lh.extend_from_slice(&(name.len() as u16).to_le_bytes());
        lh.extend_from_slice(&0u16.to_le_bytes());
        lh.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&lh);
        out.extend_from_slice(data);
        cd.extend_from_slice(b"PK\x01\x02");
        cd.extend_from_slice(&[20, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // made-by, version, flags, method, time, date
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes()); // extra
        cd.extend_from_slice(&0u16.to_le_bytes()); // comment
        cd.extend_from_slice(&0u16.to_le_bytes()); // disk
        cd.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        cd.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        cd.extend_from_slice(&off.to_le_bytes());
        cd.extend_from_slice(name.as_bytes());
        *n += 1;
    };
    for e in base.entries.iter() {
        if e.name.ends_with('/') { continue; }
        if let Ok(d) = base.read(&e.name) { add(&e.name, &d, &mut out, &mut cd, &mut n); }
    }
    let mut sidx = 0usize;
    for e in split.entries.iter() {
        if e.name.ends_with('/') { continue; }
        if e.name == "AndroidManifest.xml" || e.name == "resources.arsc" || e.name.starts_with("META-INF/") { continue; }
        let mut name = e.name.clone();
        if name.starts_with("classes") && name.ends_with(".dex") { name = format!("split{}.dex", sidx); sidx += 1; }
        if let Ok(d) = split.read(&e.name) { add(&name, &d, &mut out, &mut cd, &mut n); }
    }
    let cd_off = out.len() as u32;
    let cd_size = cd.len() as u32;
    out.extend_from_slice(&cd);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(n as u16).to_le_bytes());
    out.extend_from_slice(&(n as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    let p = std::env::temp_dir().join(format!("andr_split_{}.apk", std::process::id()));
    std::fs::write(&p, &out).map_err(|e| e.to_string())?;
    println!("split: base={} split={} entries={}", base_path, split_path, n);
    Ok(p.to_string_lossy().into_owned())
}


/// Run a single Android Service in this process (child process for cross-app startService):
/// allocate the Service class, set its packageName, run onCreate + onStartCommand(intent,0,1),
/// print `[svcproc] pid=... pkg=... cls=...` plus its log lines.
fn run_service_child(boot_path: &str, apk_path: &str, svc: &str) -> i32 {
    let (pkg, cls) = svc.split_once('/').unwrap_or(("app", svc));
    let apk_data = std::fs::read(apk_path).expect("child read apk");
    let apk = Apk::parse(apk_data).expect("child parse apk");
    let manifest = apk.read("AndroidManifest.xml").expect("manifest");
    let root = parse_axml(&manifest).expect("manifest");
    let arsc_data = apk.read("resources.arsc").expect("resources.arsc");
    let arsc = parse_arsc(&arsc_data).expect("resources.arsc");
    let mut strings = std::collections::BTreeMap::new();
    let mut colors = std::collections::BTreeMap::new();
    for p in &arsc.packages { for (id, v) in &p.entries { match v.res_type { 0x03 => { if let Some(st) = arsc.get_string(*id) { strings.insert(*id, st); } } 0x1c..=0x1f => { colors.insert(*id, v.data); } _ => {} } } }
    let boot_data = std::fs::read(boot_path).expect("child boot dex");
    let mut dexs = vec![Dex::parse(&boot_data).expect("parse boot dex")];
    let mut dex_names: Vec<String> = apk.entries.iter().filter(|e| e.name.starts_with("classes") && e.name.ends_with(".dex")).map(|e| e.name.clone()).collect();
    dex_names.sort();
    for n in &dex_names { let d = apk.read(n).expect("classes dex"); dexs.push(Dex::parse(&d).expect("parse classes dex")); }
    push_extra_dexs(boot_path, &mut dexs, true);
    let mut host = FramebufferHost::new();
    apkrun_init_clock();
    host.clock_hook = Some(apkrun_now_ms);
    host.wall_hook = Some(apkrun_wall_ms);
    host.sleep_hook = Some(apkrun_sleep);
    host.debug_hook = Some(apkrun_debug);
    {
        let mut res = andrulator::android::ResData::new();
        fill_res_data(&mut res, &apk, &arsc, &root);
        let (fstr, fcol) = framework_maps();
        for (id, v) in fstr.iter() { strings.entry(*id).or_insert_with(|| v.clone()); }
        for (id, v) in fcol.iter() { colors.entry(*id).or_insert(*v); }
        host.res = res;
    }
    {
        let mut libs: Vec<(String, Vec<u8>)> = Vec::new();
        for e in apk.entries.iter() {
            if e.name.starts_with("lib/x86_64/") && e.name.ends_with(".so") {
                if let Some(so) = e.name.rsplit('/').next() { if let Ok(bytes) = apk.read(&e.name) { libs.push((String::from(so), bytes)); } }
            }
        }
        if !libs.is_empty() { host.native_lib = Some(Box::new(nativelib::HostNativeLib::new(libs))); }
    }
    let full = if cls.starts_with('.') { format!("{}{}", pkg, cls) } else if cls.contains('.') { cls.to_string() } else { format!("{}.{}", pkg, cls) };
    let desc = format!("L{};", full.replace('.', "/"));
    let mut exc_msg = String::new();
    let mut child_pid: i32 = 0;
    let (res, logs) = {
        let mut rh = ResHost { inner: &mut host, strings, colors };
        let mut vm = Vm::new(&mut rh, dexs);
        let _vm_guard = andrulator::jni::install_vm(&mut vm);
        vm.package_name = pkg.to_string();
        child_pid = std::process::id() as i32;
        let r = (|| -> Result<(), andrulator::vm::VmError> {
            vm.ensure_hierarchy(&desc)?;
            let obj = vm.alloc_obj(&desc)?;
            vm.invoke_virtual(obj, "<init>()V", &[])?;
            // attach the application/context identity (packageName is a Context field)
            let js = vm.alloc_string(pkg);
            let _ = vm.set_instance_field(obj, "packageName", Val::Ref(js));
            vm.invoke_virtual(obj, "onCreate()V", &[])?;
            let intent = vm.alloc_obj("Landroid/content/Intent;")?;
            let _ = vm.invoke_virtual(intent, "<init>()V", &[]);
            if let Ok(extra) = std::env::var("ANDR_SERVICE_JOB") {
                if !extra.is_empty() {
                    let k = vm.alloc_string("job"); let vs = vm.alloc_string(&extra);
                    let _ = vm.invoke_virtual(intent, "putExtra(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[Val::Ref(k), Val::Ref(vs)]);
                }
            }
            vm.invoke_virtual(obj, "onStartCommand(Landroid/content/Intent;II)I", &[Val::Ref(intent), Val::Int(0), Val::Int(1)])?;
            Ok(())
        })();
        if let Err(andrulator::vm::VmError::Throw(ex)) = &r { exc_msg = vm.exc_message(*ex); }
        (r, vm.log_lines.clone())
    };
    println!("[svcproc] pid={} pkg={} cls={}", child_pid, pkg, full);
    for l in &logs { println!("[svcproc:{}] {}", child_pid, l); }
    for l in host.logs.iter() { println!("log {}", l); }
    match res { Ok(()) => 0, Err(e) => { eprintln!("[svcproc] error: {}", if exc_msg.is_empty() { e.msg() } else { exc_msg }); 1 } }
}

/// Spawn a separate OS process (`apkrun <boot> <apk>` with ANDR_RUN_SERVICE) for a cross-app
/// startService request, wait for it, and echo its output (real multi-process IPC delivery).
fn spawn_service_process(comp: &str, intent: &str) -> Option<String> {
    let cur_pkg = std::env::var("ANDR_CURRENT_PKG").unwrap_or_default();
    // component forms: "pkg/pkg.Cls" or "pkg/.Cls"
    let mut pkg = comp.split('/').next().unwrap_or("").to_string();
    let mut cls = comp.split('/').nth(1).unwrap_or("").to_string();
    if pkg.starts_with("ComponentInfo{") { pkg = pkg.trim_start_matches("ComponentInfo{").trim_end_matches('}').to_string(); }
    if cls.is_empty() { cls = String::from(".MainService"); }
    if cls.starts_with('.') { cls = format!("{}{}", pkg, cls); }
    if cls.contains('/') { let (p2, c2) = cls.split_once('/').unwrap(); pkg = p2.to_string(); cls = c2.to_string(); }
    if pkg.is_empty() || pkg.starts_with("app.beta") == false { return None; }
    let argv0 = std::env::args().next().unwrap_or_else(|| String::from("apkrun"));
    let boot = std::env::args().nth(1).unwrap_or_default();
    // find the target APK: through the child install registry (ANDROID_APK_<pkg>) or sibling of cwd
    let apk_path = std::env::var(format!("ANDR_APK_{}", pkg.replace('.', "_"))).or_else(|_| std::env::var("ANDR_APP2")).ok()?;
    if !std::path::Path::new(&apk_path).exists() { return None; }
    let job = intent.split("job=").nth(1).and_then(|r| r.split(|c| c == ' ' || c == '}').next()).unwrap_or("").to_string();
    let out = std::process::Command::new(&argv0).args([&boot, &apk_path]).env("ANDR_RUN_SERVICE", format!("{}/{}", pkg, cls)).env("ANDR_SERVICE_JOB", &job).env("ANDR_NO_NET", "1").output().ok()?;
    let so = String::from_utf8_lossy(&out.stdout);
    for l in so.lines() { if l.starts_with("[svcproc") { println!("{}", l); } }
    let err = String::from_utf8_lossy(&out.stderr);
    for l in err.lines() { if l.contains("[svcproc]") { println!("{}", l); } }
    let ok = so.contains("SVC_OK");
    Some(format!("spawned:pid={}:{}", out.status.code().unwrap_or(-1), if ok { "SVC_OK" } else { "no-ok" }))
}


/// Binder child mode: instantiate the target Binder (or class with onTransact), unmarshall the
/// incoming Parcel bytes (passed via file `<tmp>/req.bin`), call transact(code, data, reply, 0),
/// and write the reply Parcel bytes to `<tmp>/reply.bin`.  Environment: ANDR_BINDER_CODE,
/// ANDR_BINDER_REQ, ANDR_BINDER_REPLY.  Prints `[binderproc] pid=.. svc=.. code=.. ok=..`.
fn run_binder_child(boot_path: &str, apk_path: &str, svc: &str) -> i32 {
    let (pkg, cls) = svc.split_once('/').unwrap_or(("app", svc));
    let apk_data = std::fs::read(apk_path).expect("binder child read apk");
    let apk = Apk::parse(apk_data).expect("binder child parse apk");
    let manifest = apk.read("AndroidManifest.xml").expect("manifest");
    let root = parse_axml(&manifest).expect("manifest");
    let arsc_data = apk.read("resources.arsc").expect("resources.arsc");
    let arsc = parse_arsc(&arsc_data).expect("resources.arsc");
    let mut strings = std::collections::BTreeMap::new();
    let mut colors = std::collections::BTreeMap::new();
    for p in &arsc.packages { for (id, v) in &p.entries { match v.res_type { 0x03 => { if let Some(st) = arsc.get_string(*id) { strings.insert(*id, st); } } 0x1c..=0x1f => { colors.insert(*id, v.data); } _ => {} } } }
    let boot_data = std::fs::read(boot_path).expect("binder child boot dex");
    let mut dexs = vec![Dex::parse(&boot_data).expect("parse boot dex")];
    let mut dex_names: Vec<String> = apk.entries.iter().filter(|e| e.name.starts_with("classes") && e.name.ends_with(".dex")).map(|e| e.name.clone()).collect();
    dex_names.sort();
    for n in &dex_names { let d = apk.read(n).expect("classes dex"); dexs.push(Dex::parse(&d).expect("parse classes dex")); }
    push_extra_dexs(boot_path, &mut dexs, true);
    let mut host = FramebufferHost::new();
    apkrun_init_clock();
    host.clock_hook = Some(apkrun_now_ms); host.wall_hook = Some(apkrun_wall_ms); host.sleep_hook = Some(apkrun_sleep); host.debug_hook = Some(apkrun_debug);
    { let mut res = andrulator::android::ResData::new(); fill_res_data(&mut res, &apk, &arsc, &root); let (fstr, fcol) = framework_maps(); for (id, v) in fstr.iter() { strings.entry(*id).or_insert_with(|| v.clone()); } for (id, v) in fcol.iter() { colors.entry(*id).or_insert(*v); } host.res = res; }
    let full = if cls.starts_with('.') { format!("{}{}", pkg, cls) } else if cls.contains('.') { cls.to_string() } else { format!("{}.{}", pkg, cls) };
    let desc = format!("L{};", full.replace('.', "/"));
    let code: i32 = std::env::var("ANDR_BINDER_CODE").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let req_path = std::env::var("ANDR_BINDER_REQ").unwrap_or_default();
    let reply_path = std::env::var("ANDR_BINDER_REPLY").unwrap_or_default();
    let req = std::fs::read(&req_path).unwrap_or_default();
    let mut reply_bytes: Vec<u8> = Vec::new();
    let mut ok = false;
    let mut exc_msg = String::new();
    let logs;
    {
        let mut rh = ResHost { inner: &mut host, strings, colors };
        let mut vm = Vm::new(&mut rh, dexs);
        let _vm_guard = andrulator::jni::install_vm(&mut vm);
        vm.package_name = pkg.to_string();
        let r = (|| -> Result<(), andrulator::vm::VmError> {
            vm.ensure_hierarchy(&desc)?;
            let obj = vm.alloc_obj(&desc)?;
            vm.invoke_virtual(obj, "<init>()V", &[])?;
            let js = vm.alloc_string(pkg);
            let _ = vm.set_instance_field(obj, "packageName", Val::Ref(js));
            // Parcel: data + reply
            let pd = vm.alloc_obj("Landroid/os/Parcel;")?; vm.invoke_virtual(pd, "<init>()V", &[])?;
            let arr = vm.alloc_array("[B", req.len(), Val::Int(0))?;
            if let andrulator::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, b) in req.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); } }
            let _ = vm.invoke_virtual(pd, "unmarshall([B)V", &[Val::Ref(arr)]);
            let pr = vm.alloc_obj("Landroid/os/Parcel;")?; vm.invoke_virtual(pr, "<init>()V", &[])?;
            let rv = vm.invoke_virtual(obj, "transact(ILandroid/os/Parcel;Landroid/os/Parcel;I)Z", &[Val::Int(code), Val::Ref(pd), Val::Ref(pr), Val::Int(0)])?;
            ok = rv.as_int() != 0;
            if let Ok(rb) = vm.invoke_virtual(pr, "marshall()[B", &[]) {
                let rr = rb.as_ref();
                if let Ok(o) = vm.obj(rr) { if let andrulator::vm::ObjData::Array(ref a) = o.data { for v in a.iter() { reply_bytes.push((v.as_int() & 0xff) as u8); } } }
            }
            Ok(())
        })();
        if let Err(andrulator::vm::VmError::Throw(ex)) = &r { exc_msg = vm.exc_message(*ex); }
        logs = vm.log_lines.clone();
    }
    if !reply_path.is_empty() { let _ = std::fs::write(&reply_path, &reply_bytes); }
    println!("[binderproc] pid={} svc={} code={} ok={} req={} reply={}", std::process::id(), full, code, ok, req.len(), reply_bytes.len());
    for l in &logs { println!("[binderproc:{}] {}", std::process::id(), l); }
    let _ = host;
    if exc_msg.is_empty() && ok { 0 } else { if !exc_msg.is_empty() { eprintln!("[binderproc] error: {}", exc_msg); } 1 }
}

/// Client-side Binder bridge: spawns a separate apkrun OS process for the target service
/// (`ANDR_RUN_BINDER=pkg/cls`) with the marshalled Parcel bytes in a temp file, waits for it,
/// and returns the reply Parcel bytes written by the remote `transact()`.
fn spawn_binder_transact(service: &str, code: i32, data: &[u8]) -> Option<Vec<u8>> {
    let mut pkg = service.split('/').next().unwrap_or("").to_string();
    let mut cls = service.split('/').nth(1).unwrap_or("").to_string();
    if cls.is_empty() { return None; }
    if cls.starts_with('.') { cls = format!("{}{}", pkg, cls); }
    if pkg.is_empty() { return None; }
    let apk_path = std::env::var(format!("ANDR_APK_{}", pkg.replace('.', "_"))).or_else(|_| std::env::var("ANDR_APP2")).ok()?;
    if !std::path::Path::new(&apk_path).exists() { return None; }
    let argv0 = std::env::args().next().unwrap_or_else(|| String::from("apkrun"));
    let boot = std::env::args().nth(1).unwrap_or_default();
    let dir = std::env::temp_dir().join(format!("andr_binder_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let req = dir.join("req.bin"); let rep = dir.join("reply.bin");
    std::fs::write(&req, data).ok()?;
    let _ = std::fs::remove_file(&rep);
    let out = std::process::Command::new(&argv0).args([&boot, &apk_path])
        .env("ANDR_RUN_BINDER", format!("{}/{}", pkg, cls))
        .env("ANDR_BINDER_CODE", code.to_string())
        .env("ANDR_BINDER_REQ", &req).env("ANDR_BINDER_REPLY", &rep)
        .env("ANDR_NO_NET", "1").output().ok()?;
    let so = String::from_utf8_lossy(&out.stdout);
    for l in so.lines() { if l.starts_with("[binderproc") { println!("{}", l); } }
    let bytes = std::fs::read(&rep).unwrap_or_default();
    let _ = std::fs::remove_file(&req); let _ = std::fs::remove_file(&rep);
    if so.contains("ok=true") { Some(bytes) } else { None }
}


/// Run one binder transaction as a separate child process; returns the reply Parcel bytes.
fn binder_transact_one(argv0: &str, boot: &str, apk_path: &str, svc: &str, code: i32, data: &[u8], idx: usize) -> Option<Vec<u8>> {
    let tag = format!("{}_{}_{}", std::process::id(), idx, data.len());
    let dir = std::env::temp_dir().join(format!("andr_binder_{}", tag));
    let _ = std::fs::create_dir_all(&dir);
    let req = dir.join("req.bin"); let rep = dir.join("reply.bin");
    std::fs::write(&req, data).ok()?;
    let _ = std::fs::remove_file(&rep);
    let out = std::process::Command::new(argv0).args([boot, apk_path])
        .env("ANDR_RUN_BINDER", svc)
        .env("ANDR_BINDER_CODE", code.to_string())
        .env("ANDR_BINDER_REQ", &req).env("ANDR_BINDER_REPLY", &rep)
        .env("ANDR_NO_NET", "1").output().ok()?;
    let so = String::from_utf8_lossy(&out.stdout).into_owned();
    let ok = so.contains("ok=true");
    let bytes = std::fs::read(&rep).unwrap_or_default();
    let _ = std::fs::remove_file(&req); let _ = std::fs::remove_file(&rep);
    let _ = std::fs::remove_dir(&dir);
    if ok { Some(bytes) } else { None }
}

/// Concurrent batch: spawn one child process per transaction in parallel threads, wait for all.
fn spawn_binder_transact_batch(service: &str, codes: &[i32], datas: &[Vec<u8>]) -> Option<Vec<Option<Vec<u8>>>> {
    let pkg = service.split('/').next().unwrap_or("").to_string();
    let cls = service.split('/').nth(1).unwrap_or("").to_string();
    if pkg.is_empty() || cls.is_empty() { return None; }
    let apk_path = std::env::var(format!("ANDR_APK_{}", pkg.replace('.', "_"))).or_else(|_| std::env::var("ANDR_APP2")).ok()?;
    if !std::path::Path::new(&apk_path).exists() { return None; }
    let argv0 = std::env::args().next().unwrap_or_else(|| String::from("apkrun"));
    let boot = std::env::args().nth(1).unwrap_or_default();
    let mut handles = Vec::new();
    for (i, code) in codes.iter().enumerate() {
        let (a0, bt, ap, sv, c, d) = (argv0.clone(), boot.clone(), apk_path.clone(), service.to_string(), *code, datas.get(i).cloned().unwrap_or_default());
        handles.push(std::thread::spawn(move || binder_transact_one(&a0, &bt, &ap, &sv, c, &d, i)));
    }
    let mut out = Vec::new();
    for h in handles { out.push(h.join().ok().flatten()); }
    Some(out)
}
/// Read an APK zip entry (e.g. "assets/flutter_assets/shaders/ink_sparkle.frag") for Flutter's
/// NDK AAssetManager (APKAssetProvider).
fn apk_asset_read(name: &str) -> Option<Vec<u8>> {
    let path = std::env::var("ANDR_ASSET_APK").ok()?;
    let data = std::fs::read(path).ok()?;
    let apk = Apk::parse(data).ok()?;
    // Flutter's APKAssetProvider prefixes the asset directory ("flutter_assets"), so the name
    // arrives as e.g. "flutter_assets/shaders/ink_sparkle.frag" while the APK stores
    // "assets/flutter_assets/shaders/ink_sparkle.frag".  Try the common prefixes.
    let cands = [
        format!("assets/{}", name),
        format!("assets/flutter_assets/{}", name),
        format!("flutter_assets/{}", name),
        name.to_string(),
    ];
    if std::env::var("ANDR_ASSET_TRACE").is_ok() { eprintln!("[asset] open {:?}", name); }
    for c in cands.iter() {
        if let Ok(b) = apk.read(c) { if std::env::var("ANDR_ASSET_TRACE").is_ok() { eprintln!("[asset]   -> {} ({} bytes)", c, b.len()); } return Some(b); }
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: apkrun <boot.dex> <app.apk> [--trace]");
        std::process::exit(2);
    }
    // Split APK support: base APK (args[2]) + config split (ANDROID config.<abi>.<dpi>.apk).
    // The split's entries (dex/libs/resources) are merged into one in-memory APK file; its manifest
    // is ignored (config splits only add resources/native libs/density assets).
    let mut args = args;
    if let Ok(split_path) = std::env::var("ANDR_SPLIT_APK") {
        match merge_split_apk(&args[2], &split_path) {
            Ok(merged_path) => { args[2] = merged_path; }
            Err(e) => { eprintln!("split merge failed: {}", e); std::process::exit(1); }
        }
    }
    // A3 real multi-process: child service mode (`ANDR_RUN_SERVICE=pkg/cls`, `ANDR_SERVICE_INTENT=...`).
    // This process is a freshly spawned OS process (own PID, VM, native libs, data dir) that hosts
    // one Android Service and runs its onCreate → onStartCommand lifecycle.
    if let Ok(svc) = std::env::var("ANDR_RUN_SERVICE") {
        if !svc.is_empty() {
            std::process::exit(run_service_child(&args[1], &args[2], &svc));
        }
    }
    if let Ok(bnd) = std::env::var("ANDR_RUN_BINDER") {
        if !bnd.is_empty() {
            std::process::exit(run_binder_child(&args[1], &args[2], &bnd));
        }
    }
    if std::env::var("ANDR_GL_READBACK_TEST").is_ok() {
        // P1 self-test: real GPU clear + glReadPixels through andrebionic::gles_real, then fold the
        // readback into a FramebufferHost exactly like the normal host path does.
        use andrebionic::gles_real as gr;
        if !gr::init() { println!("GL_READBACK_TEST fail no_egl"); std::process::exit(1); }
        unsafe {
            gr::glViewport(0, 0, 64, 64);
            gr::glClearColor(0.2, 0.4, 0.6, 1.0);
            gr::glClear(0x4000);
            gr::glFinish();
            let mut px = [0u8; 64 * 64 * 4];
            gr::glReadPixels(0, 0, 64, 64, 0x1908, 0x1401, px.as_mut_ptr());
        }
        let mut host = FramebufferHost::new();
        host.w = 64; host.h = 64; host.pixels = vec![0u32; 64 * 64];
        host.gpu_readback_hook = Some(gr::take_readback);
        if let Some((rx, ry, rw, rh, rgba)) = host.gpu_readback_hook.and_then(|h| h()) {
            let mut lit = 0usize;
            for row in 0..rh as usize { for col in 0..rw as usize {
                let o = (row * rw as usize + col) * 4;
                let argb = ((rgba[o+3] as u32) << 24) | ((rgba[o] as u32) << 16) | ((rgba[o+1] as u32) << 8) | rgba[o+2] as u32;
                if rgba[o+3] != 0 { lit += 1; }
                let (dx, dy) = (rx as usize + col, ry as usize + row);
                if dx < host.w && dy < host.h { host.pixels[dy * host.w + dx] = argb; }
            }}
            host.rendered = lit > 0;
            let p0 = host.pixels[0];
            println!("gpu_readback {}x{} at ({},{}) lit={} px0=({},{},{}) fb_hash={:016x}", rw, rh, rx, ry, lit, (p0>>16)&255, (p0>>8)&255, p0&255, fb_hash(&host));
            if lit == 64 * 64 && fb_lit(&host) == 64 * 64 && ((p0>>16)&255) >= 48 && ((p0>>16)&255) <= 56 && ((p0>>8)&255) >= 99 && ((p0>>8)&255) <= 105 && (p0&255) >= 150 && (p0&255) <= 156 {
                println!("GL_READBACK_TEST pass"); std::process::exit(0);
            }
        }
        println!("GL_READBACK_TEST fail"); std::process::exit(1);
    }
    if std::env::var("ANDR_VULKAN_PROBE").is_ok() {
        match vulkan_probe::run() {
            Ok(msg) => { println!("VULKAN_PROBE ok {}", msg); std::process::exit(0); }
            Err(e) => { println!("VULKAN_PROBE fail {}", e); std::process::exit(1); }
        }
    }
    if let Ok(vp) = std::env::var("ANDR_VIDEO_PROBE") {
        if !vp.is_empty() {
            videodecode::init();
            match videodecode::decode_video_frames(&vp) {
                Some((w, h, frames)) => {
                    // First frame line (back-compat) + per-frame summary line for multi-frame clips.
                    let mut means: Vec<String> = Vec::new();
                    for rgba in frames.iter() {
                        let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
                        for px in rgba.chunks(4) { r += px[0] as u64; g += px[1] as u64; b += px[2] as u64; n += 1; }
                        means.push(format!("{},{},{}", r / n.max(1), g / n.max(1), b / n.max(1)));
                        if means.len() == 1 {
                            println!("VIDEO_DECODE w={} h={} mean_r={} mean_g={} mean_b={} bytes={}", w, h, r / n.max(1), g / n.max(1), b / n.max(1), rgba.len());
                        }
                    }
                    println!("VIDEO_FRAMES n={} means={}", frames.len(), means.join(" "));
                    std::process::exit(0);
                }
                None => { println!("VIDEO_DECODE_FAILED"); std::process::exit(1); }
            }
        }
    }
    let multi_apk2 = std::env::var("ANDR_APP2").ok();
    if let Some(apk2) = multi_apk2.as_deref() {
        let mut passes: usize = std::env::var("ANDR_PASSES").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
        if passes == 0 { passes = 2; }
        // Install both APKs into the persistent store, run passes of app1, then
        // run app2 once (if scheduled by app1) and print the multi-app verdict.
        std::process::exit(run_multi(&args[1], &args[2], apk2, passes));
    }
    let boot_data = std::fs::read(&args[1]).expect("read boot dex");
    let boot = Dex::parse(&boot_data).expect("parse boot dex");
    let apk_data = std::fs::read(&args[2]).expect("read apk");
    std::env::set_var("ANDR_ASSET_APK", &args[2]);
    let apk = Apk::parse(apk_data.clone()).expect("parse apk");
    // NDK AAssetManager backing for Flutter's APKAssetProvider (FragmentProgram assets etc.):
    // read any zip entry by name from the loaded APK.
    {
        andrebionic::libandroid_min::set_asset_reader(apk_asset_read);
    }
    println!("apk entries: {:?}", apk.entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>());
    if std::env::var("ANDR_APKSIG").is_ok() {
        match apksig::verify(&apk_data) {
            Some(Ok(s)) => println!("APKSIG scheme={} signers={} digest_ok={} certs={}", s.scheme, s.signers, s.digest_ok, s.cert_der.len()),
            Some(Err(e)) => println!("APKSIG invalid: {}", e),
            None => match apksig::verify_v1_summary(&apk_data) {
                None => println!("APKSIG unsigned"),
                Some((_, n, m, e)) => println!("APKSIG scheme=v1 entries={} manifest_ok={} entries_ok={}", n, m, e),
            },
        }
    }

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
    // application class (android:name on <application>)
    let mut application_class = String::new();
    for at in app.attrs.iter() {
        if at.res_id == 0x01010003 || at.name == "name" {
            if let AxmlValue::String(s) = &at.value { application_class = s.clone(); }
        }
    }
    // activities: prefer the MAIN/LAUNCHER activity as the entry point,
    // keeping the manifest declaration order for the remainder.
    let mut activities: Vec<String> = Vec::new();
    let mut launcher: Option<String> = None;
    let mut activity_meta: Vec<(String, String, String)> = Vec::new();
    let mut activity_themes: Vec<(String, u32)> = Vec::new();
    for act in app.children_named("activity") {
        let name = act.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
        let full = if name.starts_with('.') { format!("{}{}", package, name) } else if name.contains('.') { name } else { format!("{}.{}", package, name) };
        for md in act.children_named("meta-data") {
            let key = md.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
            if key.is_empty() { continue; }
            let val = if let Some(a) = md.attr("value") {
                match &a.value {
                    AxmlValue::String(v) => format!("S:{}", v),
                    AxmlValue::Int(v) => format!("I:{}", v),
                    AxmlValue::Bool(v) => format!("Z:{}", if *v { 1 } else { 0 }),
                    AxmlValue::Float(v) => format!("F:{}", v),
                    AxmlValue::Ref(v) => format!("R:{}", v),
                    _ => continue,
                }
            } else if let Some(a) = md.attr("resource") {
                match &a.value { AxmlValue::Ref(v) => format!("R:{}", v), _ => continue }
            } else { continue };
            activity_meta.push((full.clone(), key, val));
        }
        for a in act.attrs.iter() {
            if a.res_id == 0x01010000 || a.name == "theme" {
                if let AxmlValue::Ref(id) = a.value { activity_themes.push((full.clone(), id)); }
            }
        }
        let mut is_launcher = false;
        for f in act.children_named("intent-filter") {
            let has_main = f.children_named("action").any(|a| a.attr("name").map(|v| matches!(&v.value, AxmlValue::String(s) if s == "android.intent.action.MAIN")).unwrap_or(false));
            let has_launcher = f.children_named("category").any(|c| c.attr("name").map(|v| matches!(&v.value, AxmlValue::String(s) if s == "android.intent.category.LAUNCHER")).unwrap_or(false));
            if has_main && has_launcher { is_launcher = true; }
        }
        println!("activity: {} exported={:?} launcher={}", full, act.attr("exported").map(|a| format!("{:?}", a.value)), is_launcher);
        if is_launcher && launcher.is_none() { launcher = Some(full.clone()); }
        activities.push(full);
    }
    // ContentProviders: "pkg/class|authority|key=T:val;..."
    let mut providers: Vec<String> = Vec::new();
    for prov in app.children_named("provider") {
        let name = prov.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
        if name.is_empty() { continue; }
        let full = if name.starts_with('.') { format!("{}{}", package, name) } else if name.contains('.') { name } else { format!("{}.{}", package, name) };
        let auth = prov.attr("authorities").and_then(|a| match &a.value {
            AxmlValue::String(s) => Some(s.clone()),
            // android:authorities="@string/..." (resource reference): resolve
            // through the resource table so FileProvider gets a real authority.
            AxmlValue::Ref(id) => arsc.get_string(*id),
            _ => None,
        }).unwrap_or_default();
        let mut metas: Vec<String> = Vec::new();
        for md in prov.children_named("meta-data") {
            let key = md.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
            if key.is_empty() { continue; }
            let val = if let Some(a) = md.attr("value") {
                match &a.value {
                    AxmlValue::String(v) => format!("S:{}", v),
                    AxmlValue::Int(v) => format!("I:{}", v),
                    AxmlValue::Bool(v) => format!("Z:{}", if *v { 1 } else { 0 }),
                    AxmlValue::Float(v) => format!("F:{}", v),
                    AxmlValue::Ref(v) => format!("R:{}", v),
                    _ => continue,
                }
            } else if let Some(a) = md.attr("resource") {
                match &a.value { AxmlValue::Ref(v) => format!("R:{}", v), _ => continue }
            } else { continue };
            metas.push(format!("{}={}", key, val));
        }
        let grant = prov.attr("grantUriPermissions").map(|a| match &a.value { AxmlValue::Bool(b) => *b, _ => false }).unwrap_or(false);
        let exported = prov.attr("exported").map(|a| match &a.value { AxmlValue::Bool(b) => *b, _ => false }).unwrap_or(false);
        let flags = format!("{}{}", if grant { "g" } else { "" }, if exported { "e" } else { "" });
        providers.push(format!("{}/{}|{}|{}|{}", package, full, auth, metas.join(";"), flags));
    }
    // activity-alias entries with MAIN/LAUNCHER point at a target activity;
    // the target is the actual entry point (the alias is only a launcher shortcut).
    // Skip aliases/components disabled via android:enabled (literal false or a
    // bool resource resolving to false, e.g. LeakCanary's launcher icon).
    fn disabled_by_enabled_attr(arsc: &andrulator_apk::ResTable, el: &andrulator_apk::AxmlElement) -> bool {
        let mut val = match el.attr("enabled") { Some(a) => a.value.clone(), None => return false };
        let mut cur = match &val {
            AxmlValue::Ref(id) => *id,
            _ => 0,
        };
        if cur == 0 {
            // also check by resource id 0x0101000e
            if let Some(a) = el.attrs.iter().find(|a| a.res_id == 0x0101000e) {
                val = a.value.clone();
                if let AxmlValue::Ref(id) = &val { cur = *id; }
            }
        }
        for _ in 0..8 {
            if cur == 0 { break; }
            match arsc.get_entry(cur) {
                Some(e) => {
                    if e.res_type == andrulator_apk::TYPE_REFERENCE && e.data != 0 && e.data != cur { cur = e.data; continue; }
                    if e.res_type == 0x12 { return e.data == 0; }
                    return false;
                }
                None => break,
            }
        }
        matches!(val, AxmlValue::Bool(false))
    }
    for alias in app.children_named("activity-alias") {
        if disabled_by_enabled_attr(&arsc, alias) { continue; }
        let mut is_launcher = false;
        for f in alias.children_named("intent-filter") {
            let has_main = f.children_named("action").any(|a| a.attr("name").map(|v| matches!(&v.value, AxmlValue::String(s) if s == "android.intent.action.MAIN")).unwrap_or(false));
            let has_launcher = f.children_named("category").any(|c| c.attr("name").map(|v| matches!(&v.value, AxmlValue::String(s) if s == "android.intent.category.LAUNCHER")).unwrap_or(false));
            if has_main && has_launcher { is_launcher = true; }
        }
        if is_launcher {
            if let Some(t) = alias.attr("targetActivity").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }) {
                let full = if t.starts_with('.') { format!("{}{}", package, t) } else if t.contains('.') { t } else { format!("{}.{}", package, t) };
                launcher = Some(full);
            }
        }
    }
    if let Some(l) = &launcher {
        if let Some(pos) = activities.iter().position(|a| a == l) { activities.remove(pos); activities.insert(0, l.clone()); }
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
    // optional extra DEX (e.g. vendored kotlin-stdlib) + the ABI overlay DEX
    push_extra_dexs(&args[1], &mut dexs, false);
    // 4. run launcher activity
    let main_class = match std::env::var("ANDR_ACTIVITY") {
        Ok(a) if !a.is_empty() => format!("L{};", a.replace('.', "/")),
        _ => format!("L{};", activities.first().cloned().unwrap_or_else(|| format!("{}.MainActivity", package)).replace('.', "/")),
    };
    println!("launching {}", main_class);
    let mut host = FramebufferHost::new();
    if let Ok(v) = std::env::var("ANDR_DISPLAY") {
        // ANDR_DISPLAY=WxH or WxH@DPI (e.g. 360x640@320)
        let (wh, dpi) = match v.split_once('@') { Some((a, b)) => (a, b.parse::<i32>().ok()), None => (v.as_str(), None) };
        let mut it = wh.split('x');
        if let (Some(w), Some(h)) = (it.next().and_then(|x| x.parse::<usize>().ok()), it.next().and_then(|x| x.parse::<usize>().ok())) {
            host.set_size(w, h);
        }
        if let Some(d) = dpi { host.density_dpi = d; }
    }
    apkrun_init_clock();
    if std::env::var("ANDR_TEXT_LOG").is_ok() { host.text_log = true; }
    if std::env::var("ANDR_BINDER_PROC").is_ok() { host.binder_hook = Some(spawn_binder_transact); host.binder_batch_hook = Some(spawn_binder_transact_batch); }
    if std::env::var("ANDR_SERVICE_PROC").is_ok() && std::env::var("ANDR_APP2").is_ok() {
        std::env::set_var("ANDR_APK_app_beta", std::env::var("ANDR_APP2").unwrap());
        std::env::set_var("ANDR_CURRENT_PKG", &package);
        host.service_spawn_hook = Some(spawn_service_process);
    }
    host.prefs_load_hook = Some(apkrun_prefs_load);
    host.prefs_save_hook = Some(apkrun_prefs_save);
    host.clock_hook = Some(apkrun_now_ms);
    host.wall_hook = Some(apkrun_wall_ms);
    host.sleep_hook = Some(apkrun_sleep);
    host.debug_hook = Some(apkrun_debug);
    // A7: HarfBuzz shaping (FreeType hb_ft_font over DejaVuSans) for real glyph advances/kerning.
    // Default ON; `ANDR_NO_HARFBUZZ=1` falls back to the built-in TrueType metrics.
    if std::env::var("ANDR_NO_HARFBUZZ").is_err() && harfbuzz::init(andrulator::font::DEFAULT_TTF) {
        host.shape_hook = Some(harfbuzz::shape_measure);
    }
    if mediadecode::init() { host.media_decode_hook = Some(mediadecode::decode_audio); }
    if videodecode::init() { host.video_decode_hook = Some(videodecode::decode_video); host.video_frames_hook = Some(videodecode::decode_video_frames); host.extract_hook = Some(videodecode::extract_samples); }
    if std::env::var("ANDR_GL_REAL").is_ok() { host.gpu_readback_hook = Some(andrebionic::gles_real::take_readback); }
    host.pump_looper_hook = Some(andrebionic::libandroid_min::pump_current_looper);
    {
        let data_root = std::env::var("ANDR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/tmp/andr_data"));
        let fs = hostfs::HostFsSqlite::new(data_root);
        host.fs = Some(Box::new(fs));
        let data_root2 = std::env::var("ANDR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/tmp/andr_data"));
        host.sqlite = Some(Box::new(hostfs::HostFsSqlite::new(data_root2)));
        if std::env::var("ANDR_NO_NET").is_err() {
            host.net = Some(Box::new(hostnet::HostNet::new()));
        }
        // APK x86_64 native libraries for System.loadLibrary/JNI.
        let mut libs: Vec<(String, Vec<u8>)> = Vec::new();
        for e in apk.entries.iter() {
            if e.name.starts_with("lib/x86_64/") && e.name.ends_with(".so") {
                if let Some(so) = e.name.rsplit('/').next() {
                    if let Ok(bytes) = apk.read(&e.name) { libs.push((String::from(so), bytes)); }
                }
            }
        }
        if !libs.is_empty() { host.native_lib = Some(Box::new(nativelib::HostNativeLib::new(libs))); }
    }
    {
        let mut res = andrulator::android::ResData::new();
        fill_res_data(&mut res, &apk, &arsc, &root);
        // Build the flat string/color maps from the resolved resource values so
        // references (e.g. @string/app_name -> @string/app_name_full) resolve.
        for (id, (t, d, s)) in res.values.iter() {
            match *t {
                0x03 => { strings.insert(*id, s.clone()); }
                0x1c..=0x1f => { colors.insert(*id, *d); }
                // Framework references left symbolic (builtin fallback colors,
                // or framework-res entries): resolve into the flat maps.
                0x01 => {
                    if let Some(c) = andrulator::java::framework_color(*d) {
                        colors.insert(*id, c);
                    } else if let Some(ft) = framework_res() {
                        let mut fcur = *d;
                        for _ in 0..8 {
                            match ft.get_entry(fcur) {
                                Some(fe) if fe.res_type == 0x01 && fe.data != fcur => { fcur = fe.data; }
                                Some(fe) if (0x1c..=0x1f).contains(&fe.res_type) => { colors.insert(*id, fe.data); break; }
                                Some(fe) if fe.res_type == 0x03 => {
                                    if let Some(fs) = ft.strings.get(fe.data as usize) {
                                        if let Some(c) = parse_hex_color(fs) { colors.insert(*id, c); }
                                        else { strings.insert(*id, fs.clone()); }
                                    }
                                    break;
                                }
                                _ => break,
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let (fstr, fcol) = framework_maps();
        for (id, v) in fstr.iter() { strings.entry(*id).or_insert_with(|| v.clone()); }
        for (id, v) in fcol.iter() { colors.entry(*id).or_insert(*v); }
        host.res = res;
    }
    let trace = args.iter().any(|a| a == "--trace");
    if std::env::var("ANDR_RES_DEBUG").is_ok() {
        for (id, v) in host.res.values.iter() { println!("res {:#x} -> type={} data={} str={:?}", id, v.0, v.1, v.2); }
        for (id, v) in host.res.info.iter() { println!("info {:#x} -> {:?}", id, v); }
        for (id, l) in host.res.layouts.iter() { println!("layout {:#x}:\n{}", id, l); }
    }
    let mut exc_msg = String::new();
    let show_logs = std::env::var("ANDR_SHOW_LOGS").is_ok();
    let show_errors = std::env::var("ANDR_SHOW_ERRORS").is_ok();
    let (res, lines, stub_report) = {
        if std::env::var("ANDR_RES_DEBUG").is_ok() {
            for id in [0x7f020000u32, 0x7f020001, 0x7f020002] {
                eprintln!("[resdbg] {:#x} info={:?} val={:?} file={}", id, host.res.info.get(&id), host.res.values.get(&id), host.res.files.contains_key(&id));
            }
        }
        let mut rh = ResHost { inner: &mut host, strings, colors };
        let mut vm = Vm::new(&mut rh, dexs);
        let _vm_guard = andrulator::jni::install_vm(&mut vm);
        vm.package_name = package.clone();
        vm.application_class = application_class.clone();
        vm.activities = activities.clone();
        vm.activity_meta = activity_meta.clone();
        vm.activity_themes = activity_themes.clone();
        vm.providers = providers.clone();
        if std::env::var("ANDR_DUMP_TREE").is_ok() { vm.sys_props.insert("andr.dump.tree".into(), "1".into()); }
        if let Ok(v) = std::env::var("ANDR_WEBTAP") { vm.sys_props.insert("andr.webtap".into(), v); }
        if let Ok(v) = std::env::var("ANDR_NO_IME") { vm.sys_props.insert("andr.noime".into(), v); }
        if std::env::var("ANDR_META_DEBUG").is_ok() { eprintln!("[meta] {:?}", activity_meta); }
        vm.trace = trace;
        if let Ok(m) = std::env::var("ANDR_TRACE_MATCH") { vm.trace_match = Some(m); }
        if std::env::var("ANDR_THROW_TRACE").is_ok() { vm.throw_trace = true; }
        if std::env::var("ANDR_STUB_TRACE").is_ok() { vm.stub_trace = true; }
        if std::env::var("ANDR_INSN_TRACE").is_ok() { vm.insn_trace = true; }
        if std::env::var("ANDR_STAT_TRACE").is_ok() { vm.stat_trace = true; }
        if std::env::var("ANDR_PROFILE").is_ok() { vm.profile = true; }
        if let Ok(v) = std::env::var("ANDR_STAT_FROM") { if let Ok(n) = v.parse::<u64>() { vm.stat_from = n; } }
        if let Ok(v) = std::env::var("ANDR_STAT_EVERY") { if let Ok(n) = v.parse::<u64>() { if n > 0 { vm.stat_every = n; } } }
        if let Ok(v) = std::env::var("ANDR_TRACE_FROM") { if let Ok(n) = v.parse::<u64>() { vm.trace_from = n; } }
        if std::env::var("ANDR_COMPOSE_DBG").is_ok() { vm.compose_dbg = true; }
        if let Ok(v) = std::env::var("ANDR_STEP_LIMIT") { if let Ok(n) = v.parse::<u64>() { vm.step_limit = n; } }
        if let Ok(v) = std::env::var("ANDR_MAX_FRAMES") { if let Ok(n) = v.parse::<i32>() { vm.max_frames = n; } }
        if let Ok(v) = std::env::var("ANDR_TAPS") {
            for part in v.split(';') {
                let part = part.trim();
                if part.is_empty() { continue; }
                if let Some((fr, xy)) = part.split_once(':') {
                    if let Some((xs, ys)) = xy.split_once(',') {
                        if let (Ok(f), Ok(x), Ok(y)) = (fr.parse::<u32>(), xs.parse::<f32>(), ys.parse::<f32>()) {
                            vm.pending_taps.push((f, x, y));
                        }
                    }
                }
            }
        }
        if let Ok(v) = std::env::var("ANDR_TEXTS") {
            for part in v.split(';') {
                let part = part.trim();
                if part.is_empty() { continue; }
                if let Some((fr, rest)) = part.split_once(':') {
                    if let Some((id, text)) = rest.split_once(':') {
                        if let Ok(f) = fr.parse::<u32>() {
                            if let Ok(id) = id.parse::<i32>() {
                                vm.pending_texts.push((f, id, String::from(text)));
                            }
                        }
                    }
                }
            }
        }
        if let Ok(v) = std::env::var("ANDR_BACKS") {
            for part in v.split(';') {
                if let Ok(f) = part.trim().parse::<u32>() { vm.pending_backs.push(f); }
            }
        }
        let r = vm.run_main_class(&main_class);
        if vm.profile {
            let mut v: Vec<(&String, &u64)> = vm.profile_counts.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1));
            for (k, n) in v.iter().take(400) { eprintln!("PROF {:10} {:8} {}", n, vm.profile_calls.get(*k).copied().unwrap_or(0), k); }
        }
        if let Err(andrulator::vm::VmError::Throw(ex)) = &r { exc_msg = vm.exc_message(*ex); }
        let mut lines = vm.log_lines.clone();
        if std::env::var("ANDR_STUB_TRACE").is_ok() {
            for l in lines.iter() { if l.starts_with("[stub") || l.starts_with("[cnf]") { eprintln!("{}", l); } }
        }
        if show_errors || show_logs {
            for l in lines.iter() { if l.starts_with("[") { eprintln!("{}", l); } }
        }
        if !trace { lines.retain(|l| l.starts_with("CAUGHT ") || l.starts_with("castfail")); }
        if let Ok(p) = std::env::var("ANDR_STUB_DUMP") {
            if !p.is_empty() { let _ = std::fs::write(&p, vm.stub_dump_json()); }
        }
        (r, lines, vm.stub_report())
    };
    if show_logs { for l in &lines { eprintln!("{}", l); } }
    if trace { for l in &lines { eprintln!("{}", l); } }
    else if res.is_err() { for l in &lines { eprintln!("{}", l); } }
    match res {
        Ok(()) => {
            println!("label={:?}", label);
            for l in &host.logs { println!("log {}", l); }
            // P1: real-GPU readback from andrebionic::gles_real (last glReadPixels by app code) is
            // folded into the host framebuffer when the software rasteriser drew nothing.
            if let Some(rb) = host.gpu_readback_hook.and_then(|h| h()) {
                let (rx, ry, rw, rh, rgba) = rb;
                if rw > 0 && rh > 0 && rgba.len() >= (rw as usize) * (rh as usize) * 4 {
                    let mut lit = 0usize;
                    for row in 0..rh as usize {
                        for col in 0..rw as usize {
                            let o = (row * rw as usize + col) * 4;
                            let (r, g, b, a) = (rgba[o] as u32, rgba[o + 1] as u32, rgba[o + 2] as u32, rgba[o + 3] as u32);
                            let argb = (a << 24) | (r << 16) | (g << 8) | b;
                            if argb != 0 && a != 0 { lit += 1; }
                            let (dx, dy) = (rx as usize + col, ry as usize + row);
                            if dx < host.w && dy < host.h { host.pixels[dy * host.w + dx] = argb; }
                        }
                    }
                    if lit > 0 { host.rendered = true; }
                    println!("gpu_readback {}x{} at ({},{}) lit={}", rw, rh, rx, ry, lit);
                }
            }
            println!("view {}x{} rendered={} lit_pixels={} fb_hash={:016x}", host.view_w, host.view_h, host.rendered, fb_lit(&host), fb_hash(&host));
            for t in host.snapshot_texts() { println!("SNAP_TEXT {:?}", t); }
            if host.text_log { for l in &host.drawn_text { println!("{}", l); } }
            if std::env::var("ANDR_STUB_REPORT").is_ok() { for l in stub_report.iter() { println!("{}", l); } }
            if let Ok(path) = std::env::var("ANDR_DUMP_FB") {
                let mut out = format!("P3\n{} {}\n255\n", host.w, host.h);
                for p in host.pixels.iter() {
                    out.push_str(&format!("{} {} {} ", (p >> 16) & 255, (p >> 8) & 255, p & 255));
                }
                let _ = std::fs::write(&path, out);
                let mut uniq = std::collections::BTreeMap::new();
                for p in host.pixels.iter() { *uniq.entry(*p).or_insert(0usize) += 1; }
                let mut v: Vec<_> = uniq.into_iter().collect();
                v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
                for (c, n) in v.iter().take(12) { println!("fb color {:08x} x{}", c, n); }
            }
            let phase16 = host.logs.iter().any(|l| l.contains("PHASE16_LAYOUT_PASS"));
            if phase16 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE16_HOST_PASS"); } else { println!("PHASE16_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let phase15 = host.logs.iter().any(|l| l.contains("PHASE15_STUB_PASS"));
            if phase15 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE15_HOST_PASS"); } else { println!("PHASE15_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let phase14 = host.logs.iter().any(|l| l.contains("PHASE14_SERVICES_PASS"));
            if phase14 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE14_HOST_PASS"); } else { println!("PHASE14_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let phase13 = host.logs.iter().any(|l| l.contains("PHASE13_INTERP_PASS"));
            if phase13 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE13_HOST_PASS"); } else { println!("PHASE13_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let phase11 = host.logs.iter().any(|l| l.contains("PHASE11_GC_PASS"));
            if phase11 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE11_HOST_PASS"); } else { println!("PHASE11_HOST_FAIL"); std::process::exit(1); }
                return;
            }
            let phase10 = host.logs.iter().any(|l| l.contains("PHASE10_TEXT_PASS"));
            if phase10 {
                if host.rendered && fb_lit(&host) > 0 { println!("PHASE10_HOST_PASS"); } else { println!("PHASE10_HOST_FAIL"); std::process::exit(1); }
                return;
            }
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
            } else if pass && (compose_only || (host.rendered && fb_lit(&host) > 0)) { println!("PHASE1_HOST_PASS"); }
            else if std::env::var("ANDR_REALAPP").is_ok() || !host.logs.iter().any(|l| l.contains("PHASE")) {
                // Real-world APKs have no phase marker: report whether the
                // activity actually rendered pixels.
                if host.rendered && fb_lit(&host) > 0 { println!("REALAPP_RENDER_PASS"); }
                else { println!("REALAPP_RENDER_FAIL"); std::process::exit(1); }
            } else { println!("PHASE1_HOST_FAIL"); std::process::exit(1); }
        }
        Err(e) => {
            if std::env::var("ANDR_SHOW_LOGS").is_ok() { for l in &host.logs { println!("log {}", l); } for l in &lines { if l.starts_with("[") { println!("vmlog {}", l); } } }
            if host.text_log { for l in &host.drawn_text { println!("{}", l); } }
            if exc_msg.is_empty() { eprintln!("vm error: {}", e.msg()); } else { eprintln!("vm exception: {}", exc_msg); }
            for l in stub_report.iter() { println!("{}", l); }
            std::process::exit(1);
        }
    }
}


// ---------------- Phase 9: multi-app runner (host) ----------------
fn parse_manifest_summary(apk: &Apk) -> (String, String, Vec<String>, Vec<String>) {
    let manifest = apk.read("AndroidManifest.xml").expect("AndroidManifest.xml");
    let root = parse_axml(&manifest).expect("manifest");
    let package = match root.attr("package").map(|a| &a.value) { Some(AxmlValue::String(s)) => s.clone(), _ => String::from("app") };
    let app = root.child("application").expect("application");
    let label = app.attr("label").and_then(|a| match &a.value {
        AxmlValue::Ref(id) => apk.read("resources.arsc").ok().and_then(|d| parse_arsc(&d).ok()).and_then(|t| t.get_string(*id)),
        AxmlValue::String(s) => Some(s.clone()),
        _ => None,
    }).unwrap_or_else(|| package.clone());
    let mut acts: Vec<String> = Vec::new();
    for act in app.children_named("activity") {
        let name = act.attr("name").and_then(|a| match &a.value { AxmlValue::String(s) => Some(s.clone()), _ => None }).unwrap_or_default();
        let full = if name.starts_with('.') { format!("{}{}", package, name) } else if name.contains('.') { name } else { format!("{}.{}", package, name) };
        acts.push(full);
    }
    let mut perms: Vec<String> = Vec::new();
    for p in root.children_named("uses-permission") {
        if let Some(AxmlValue::String(s)) = p.attr("name").map(|a| &a.value) { perms.push(s.clone()); }
    }
    (package, label, acts, perms)
}

/// Disk-backed SharedPreferences hooks for apkrun: store the framework's
/// serialized prefs blob under $ANDR_DATA_DIR/data/user/0/<pkg>/shared_prefs/<name>.prefs
fn apkrun_prefs_path(pkg: &str, name: &str) -> std::path::PathBuf {
    let root = std::env::var("ANDR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/tmp/andr_data"));
    root.join("data").join("user").join("0").join(pkg).join("shared_prefs").join(format!("{}.prefs", name.replace('/', "_")))
}
fn apkrun_debug(msg: &str) { eprintln!("{}", msg); }
fn apkrun_prefs_load(pkg: &str, name: &str) -> Option<String> {
    std::fs::read_to_string(apkrun_prefs_path(pkg, name)).ok()
}
fn apkrun_prefs_save(pkg: &str, name: &str, data: &str) -> bool {
    let p = apkrun_prefs_path(pkg, name);
    if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
    std::fs::write(&p, data).is_ok()
}

fn registry_entry(pkg: &str, label: &str, acts: &[String], perms: &[String]) -> String {
    format!("{}|{}|1.0|{}|{}", pkg, label, acts.join(","), perms.join(","))
}


fn overlay_path_for(boot_path: &str) -> Option<String> {
    if let Ok(p) = std::env::var("ANDR_OVERLAY_DEX") {
        if p.is_empty() { return None; }
        return Some(p);
    }
    let p = std::path::Path::new(boot_path).with_file_name("overlay.dex");
    if p.is_file() { Some(p.to_string_lossy().into_owned()) } else { None }
}

fn load_extra_dex_into(path: &str, dexs: &mut Vec<Dex>, quiet: bool) {
    match std::fs::read(path) {
        Ok(d) => match Dex::parse(&d) {
            Ok(mut parsed) => {
                if !quiet {
                    println!("extra dex {}: classes={} methods={}", path, parsed.classes.len(), parsed.methods.len());
                }
                // ABI overlay DEX: declaration surface whose bodies delegate to
                // the VM generic Android stub.
                if path.ends_with("overlay.dex") || path.ends_with("abi_overlay.dex") { parsed.overlay = true; }
                dexs.push(parsed);
            }
            Err(e) => { eprintln!("extra dex parse failed {}: {:?}", path, e); std::process::exit(1); }
        },
        Err(e) => { eprintln!("extra dex read failed {}: {}", path, e); std::process::exit(1); }
    }
}

fn push_extra_dexs(boot_path: &str, dexs: &mut Vec<Dex>, quiet: bool) {
    let mut seen: Vec<String> = Vec::new();
    if let Ok(extra) = std::env::var("ANDR_EXTRA_DEX") {
        for p in extra.split(':') {
            if p.is_empty() || seen.iter().any(|x| x == p) { continue; }
            load_extra_dex_into(p, dexs, quiet);
            seen.push(p.to_string());
        }
    }
    if let Some(ov) = overlay_path_for(boot_path) {
        if !seen.iter().any(|x| x == &ov) {
            load_extra_dex_into(&ov, dexs, quiet);
        }
    }
}

fn run_one_app(boot_path: &str, apk: &Apk, pkg: &str, acts: &[String], registry: &[String], prefs: &mut Vec<(String, String, String)>, notifications: &mut Vec<(String, String)>, cross: &mut Vec<(String, String)>, service_reqs: &mut Vec<(String, String)>, trace: bool) -> Result<Vec<String>, String> {
    let manifest = apk.read("AndroidManifest.xml").expect("manifest");
    let root = parse_axml(&manifest).expect("manifest");
    let app = root.child("application").expect("application");
    let arsc_data = apk.read("resources.arsc").expect("resources.arsc");
    let arsc = parse_arsc(&arsc_data).expect("resources.arsc");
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
    // Also include reference-resolved strings/colors (resolved against the
    // app's own resources.arsc) so flat host lookups work for aliases.
    for p in &arsc.packages {
        for id in p.entries.keys() {
            if let Some(e) = arsc.get_entry(*id) {
                if e.res_type == andrulator_apk::TYPE_REFERENCE {
                    if let Some(s) = arsc.get_string(*id) { strings.entry(*id).or_insert(s); }
                    if let Some(v) = arsc.get_value(*id) { if (0x1c..=0x1f).contains(&v.res_type) { colors.entry(*id).or_insert(v.data); } }
                }
            }
        }
    }
    let boot_data = std::fs::read(boot_path).expect("boot dex");
    let mut dexs = vec![Dex::parse(&boot_data).expect("parse boot dex")];
    let mut dex_names: Vec<String> = apk.entries.iter().filter(|e| e.name.starts_with("classes") && e.name.ends_with(".dex")).map(|e| e.name.clone()).collect();
    dex_names.sort();
    for n in &dex_names {
        let d = apk.read(n).expect("classes dex");
        dexs.push(Dex::parse(&d).expect("parse classes dex"));
    }
    push_extra_dexs(boot_path, &mut dexs, true);
    let main_class = format!("L{};", acts.first().cloned().unwrap_or_else(|| format!("{}.MainActivity", pkg)).replace('.', "/"));
    let mut host = FramebufferHost::new();
    apkrun_init_clock();
    host.clock_hook = Some(apkrun_now_ms);
    host.wall_hook = Some(apkrun_wall_ms);
    host.sleep_hook = Some(apkrun_sleep);
    {
        let mut res = andrulator::android::ResData::new();
        fill_res_data(&mut res, apk, &arsc, &root);
        let (fstr, fcol) = framework_maps();
        for (id, v) in fstr.iter() { strings.entry(*id).or_insert_with(|| v.clone()); }
        for (id, v) in fcol.iter() { colors.entry(*id).or_insert(*v); }
        host.res = res;
    }
    host.prefs = prefs.clone();
    host.debug_hook = Some(apkrun_debug);
    if std::env::var("ANDR_SERVICE_PROC").is_ok() {
        std::env::set_var("ANDR_CURRENT_PKG", pkg);
        host.service_spawn_hook = Some(spawn_service_process);
    }
    if std::env::var("ANDR_BINDER_PROC").is_ok() { host.binder_hook = Some(spawn_binder_transact); host.binder_batch_hook = Some(spawn_binder_transact_batch); }
    {
        let mut libs: Vec<(String, Vec<u8>)> = Vec::new();
        for e in apk.entries.iter() {
            if e.name.starts_with("lib/x86_64/") && e.name.ends_with(".so") {
                if let Some(so) = e.name.rsplit('/').next() {
                    if let Ok(bytes) = apk.read(&e.name) { libs.push((String::from(so), bytes)); }
                }
            }
        }
        if !libs.is_empty() { host.native_lib = Some(Box::new(nativelib::HostNativeLib::new(libs))); }
    }
    let mut exc_msg = String::new();
    let (res, lines) = {
        let mut rh = ResHost { inner: &mut host, strings, colors };
        let mut vm = Vm::new(&mut rh, dexs);
        let _vm_guard = andrulator::jni::install_vm(&mut vm);
        vm.package_name = pkg.to_string();
        vm.activities = acts.to_vec();
        vm.installed_apps = registry.to_vec();
        vm.trace = trace;
        let r = vm.run_main_class(&main_class);
        if let Err(andrulator::vm::VmError::Throw(ex)) = &r { exc_msg = vm.exc_message(*ex); }
        (r, vm.log_lines)
    };
    for l in &lines { if trace || res.is_err() { eprintln!("{}", l); } }
    *prefs = host.prefs.clone();
    notifications.extend(host.notifications.iter().cloned());
    cross.extend(host.cross_requests.iter().cloned());
    service_reqs.extend(host.service_requests.iter().cloned());
    match res {
        Ok(()) => Ok(host.logs.clone()),
        Err(e) => Err(if exc_msg.is_empty() { e.msg() } else { exc_msg }),
    }
}

fn run_multi(boot_path: &str, apk1_path: &str, apk2_path: &str, passes: usize) -> i32 {
    let apk1 = Apk::parse(std::fs::read(apk1_path).expect("apk1")).expect("parse apk1");
    let apk2 = Apk::parse(std::fs::read(apk2_path).expect("apk2")).expect("parse apk2");
    let (p1, l1, a1, perm1) = parse_manifest_summary(&apk1);
    let (p2, l2, a2, perm2) = parse_manifest_summary(&apk2);
    let registry = vec![registry_entry(&p1, &l1, &a1, &perm1), registry_entry(&p2, &l2, &a2, &perm2)];
    println!("[multi] installed: {} ({}) and {} ({})", p1, l1, p2, l2);
    let trace = std::env::args().any(|a| a == "--trace");
    let mut prefs: Vec<(String, String, String)> = Vec::new();
    let mut notifications: Vec<(String, String)> = Vec::new();
    let mut cross: Vec<(String, String)> = Vec::new();
    let mut service_reqs: Vec<(String, String)> = Vec::new();
    let mut p14_pass = false;
    for pass in 1..=passes {
        match run_one_app(boot_path, &apk1, &p1, &a1, &registry, &mut prefs, &mut notifications, &mut cross, &mut service_reqs, trace) {
            Ok(logs) => {
                println!("[multi] pass {} app {} logs={}", pass, p1, logs.len());
                for l in logs.iter() { println!("  {}", l); if l.contains("PHASE14_SERVICES_PASS") { p14_pass = true; } }
            }
            Err(e) => { eprintln!("[multi] pass {} app {} failed: {}", pass, p1, e); return 1; }
        }
    }
    // If app1 scheduled app2, run app2 in its own package context.
    if p14_pass {
        println!("[multi] services scheduled: {:?}", service_reqs);
    } else if cross.iter().any(|(c, _)| c.starts_with(&format!("{}/", p2)) || c.starts_with(&format!("{}.", p2)) || *c == p2) {
        match run_one_app(boot_path, &apk2, &p2, &a2, &registry, &mut prefs, &mut notifications, &mut cross, &mut service_reqs, trace) {
            Ok(logs) => { println!("[multi] app {} logs={}", p2, logs.len()); for l in logs.iter() { println!("  {}", l); } }
            Err(e) => { eprintln!("[multi] app {} failed: {}", p2, e); return 1; }
        }
    }
    println!("[multi] prefs entries={} notifications={} cross={:?}", prefs.len(), notifications.len(), cross);
    let pass_ok = prefs.iter().any(|(p, n, d)| p == &p1 && n == "state" && d.contains("launch=2"));
    let notif_ok = notifications.iter().any(|(p, t)| p == &p1 && t.contains("hello"));
    if p14_pass {
        // ComponentName.flattenToString() yields the expanded class name
        // (pkg/pkg.Cls); accept both that and the short pkg/.Cls form.
        let cross_ok = service_reqs.iter().any(|(c, _)| {
            let short = c.replace("app.beta/app.beta.", "app.beta/.");
            short.contains("app.beta/.WorkerService")
        });
        if cross_ok { println!("PHASE14_HOST_PASS"); 0 } else { println!("PHASE14_HOST_FAIL"); 1 }
    } else if pass_ok && notif_ok { println!("PHASE9_MULTI_APP_PASS"); 0 } else { println!("PHASE9_MULTI_APP_FAIL"); 1 }
}
