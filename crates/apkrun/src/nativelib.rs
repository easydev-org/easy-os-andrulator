//! Host-side JNI native library provider for `apkrun`: loads APK `lib/x86_64/*.so` with
//! `andrelf` and resolves JNI symbols with `andrebionic`'s bionic ABI symbol table.

use andrulator::vm::NativeLibHost;

/// Process-global registry of loaded native library handles, so Android's `dlopen`/`dlsym`
/// (used by Flutter to resolve `_kDartVmSnapshotData` from libapp.so etc.) can look up symbols
/// in libraries loaded through System.loadLibrary.
static DL_LIBS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, andrelf::Resolver)>>> = std::sync::OnceLock::new();
fn dl_libs() -> &'static std::sync::Mutex<Vec<(String, andrelf::Resolver)>> { DL_LIBS.get_or_init(|| std::sync::Mutex::new(Vec::new())) }

/// `dlopen(name, flags)` used by JNI `.so` code: load from the APK's in-memory libs into a
/// dedicated resolver and return a handle (the slot index + 1) to the global registry.
#[no_mangle] pub extern "C" fn apkrun_dlopen(name: *const i8, _flags: i32) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned() };
    if std::env::var("ANDR_DL_TRACE").is_ok() { eprintln!("[apkrun-dl] dlopen({:?})", n); }
    let mut r = andrelf::Resolver::new();
    andrebionic::register(&mut r);
    // seed memory libs from the most recent HostNativeLib's resolver memory (static snapshot)
    if let Ok(g) = MEMORY_LIBS.get_or_init(|| std::sync::Mutex::new(Vec::new())).lock() { for (k, v) in g.iter() { r.memory_libs.insert(k.clone(), v.clone()); } }
    let base = n.rsplit('/').next().unwrap_or(&n).to_string();
    let mut cands = vec![n.clone(), base.clone()];
    if !base.starts_with("lib") { cands.push(format!("lib{}.so", base)); }
    // dlopen of an already-loaded library returns the SAME image (refcounted handle), like
    // Android's linker.  Flutter calls dlopen("libapp.so") 4 times for the four Dart snapshot
    // symbols; each copy must resolve to one single load of libapp.so, otherwise code pointers
    // embedded in the Dart snapshot point into a different (unmapped/other) copy.
    {
        let g = dl_libs().lock().unwrap();
        for (i, (nm, _)) in g.iter().enumerate() {
            if cands.iter().any(|c| c == nm) {
                if std::env::var("ANDR_DL_TRACE").is_ok() { eprintln!("[apkrun-dl] dlopen({:?}) -> cached handle {}", n, i + 1); }
                return (i + 1) as *mut u8;
            }
        }
    }
    for c in cands {
        if let Some(bytes) = r.memory_libs.get(&c).cloned() {
            if andrelf::load_bytes(&mut r, &c, &bytes).is_ok() {
                let mut g = dl_libs().lock().unwrap();
                g.push((c, r));
                if std::env::var("ANDR_DL_TRACE").is_ok() { eprintln!("[apkrun-dl] dlopen -> handle {}", g.len()); }
                return (g.len()) as *mut u8;
            }
        }
    }
    std::ptr::null_mut()
}
#[no_mangle] pub extern "C" fn apkrun_dlsym(handle: *mut u8, name: *const i8) -> *mut u8 {
    let idx = handle as usize;
    let n = if name.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned() };
    if std::env::var("ANDR_DL_TRACE").is_ok() { eprintln!("[apkrun-dl] dlsym({:#x}, {:?})", idx, n); }
    let g = dl_libs().lock().unwrap();
    if idx == 0 {
        // RTLD_DEFAULT / RTLD_NEXT: search all
        for (_, r) in g.iter() { if let Some(a) = andrelf::dlsym(r, &n) { return a as *mut u8; } }
        return std::ptr::null_mut();
    }
    if idx <= g.len() {
        if let Some(a) = andrelf::dlsym(&g[idx - 1].1, &n) {
            if std::env::var("ANDR_DL_TRACE").is_ok() {
                let bytes = unsafe { std::slice::from_raw_parts(a as *const u8, 24.min(24)) };
                eprintln!("[apkrun-dl] dlsym({}, {:?}) -> {:#x} head={:02x?}", idx, n, a, &bytes[..8]);
            }
            return a as *mut u8;
        }
    }
    std::ptr::null_mut()
}
#[no_mangle] pub extern "C" fn apkrun_dlclose(_h: *mut u8) -> i32 { 0 }
#[no_mangle] pub extern "C" fn apkrun_dlerror() -> *const i8 { std::ptr::null() }

/// Snapshot of the APK's in-memory libs shared with apkrun_dlopen.
static MEMORY_LIBS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, Vec<u8>)>>> = std::sync::OnceLock::new();
pub fn set_memory_libs(libs: Vec<(String, Vec<u8>)>) {
    let g = MEMORY_LIBS.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    *g.lock().unwrap() = libs;
}

pub struct HostNativeLib {
    resolver: andrelf::Resolver,
    /// already loaded sonames (e.g. "libssl.so")
    loaded_names: Vec<String>,
}

impl HostNativeLib {
    /// `libs` maps soname (e.g. "libssl.so") to the raw .so file bytes extracted from the APK.
    pub fn new(libs: Vec<(String, Vec<u8>)>) -> Self {
        let mut r = andrelf::Resolver::new();
        andrebionic::register(&mut r);
        r.add_host("dlopen", apkrun_dlopen as usize);
        r.add_host("dlsym", apkrun_dlsym as usize);
        r.add_host("dlclose", apkrun_dlclose as usize);
        r.add_host("dlerror", apkrun_dlerror as usize);
        set_memory_libs(libs.clone());
        for (name, bytes) in libs {
            r.memory_libs.insert(name, bytes);
        }
        HostNativeLib { resolver: r, loaded_names: Vec::new() }
    }
}

impl NativeLibHost for HostNativeLib {
    fn load(&mut self, name: &str) -> bool {
        // name is a soname such as "libssl.so" or a System.loadLibrary argument.
        let mut cands: Vec<String> = Vec::new();
        cands.push(name.to_string());
        if !name.starts_with("lib") { cands.push(format!("lib{}.so", name)); }
        if !name.ends_with(".so") { cands.push(format!("{}.so", name)); }
        for c in &cands {
            if self.loaded_names.iter().any(|n| n == c) { return true; }
            if let Some(bytes) = self.resolver.memory_libs.get(c).cloned() {
                match andrelf::load_bytes(&mut self.resolver, c, &bytes) {
                    Ok(idx) => {
                        if std::env::var("ANDR_NATIVE_TRACE").is_ok() {
                            let img = &self.resolver.loaded[idx];
                            eprintln!("[nativelib] loaded {} base={:#x} unresolved={:?}", c, img.base, img.unresolved);
                        }
                        self.loaded_names.push(c.clone());
                        // Share the loaded image with the dlopen/dlsym registry (Android linker
                        // semantics: one image per soname).  Without this a later dlopen of the
                        // same lib (e.g. jnigen's dlopen("libdartjni.so") after
                        // System.loadLibrary("dartjni")) would load a second copy whose static
                        // TLS/global state is separate from the one System.loadLibrary initialised.
                        {
                            let mut g = dl_libs().lock().unwrap();
                            let already = g.iter().any(|(nm, _)| nm == c);
                            if !already {
                                let mut r = andrelf::Resolver::new();
                                andrebionic::register(&mut r);
                                r.loaded.push(self.resolver.loaded[idx].clone());
                                g.push((c.clone(), r));
                            }
                        }
                        return true;
                    }
                    Err(e) => { if std::env::var("ANDR_NATIVE_TRACE").is_ok() { eprintln!("[nativelib] load {} failed: {}", c, e); } }
                }
            }
        }
        false
    }

    fn lookup(&mut self, name: &str) -> Option<usize> {
        if let Some(a) = andrelf::dlsym(&self.resolver, name) { return Some(a); }
        // Also search libs loaded through dlopen (e.g. libdartjni.so loaded by jnigen before
        // System.loadLibrary, or vice versa).
        let g = dl_libs().lock().unwrap();
        for (_, r) in g.iter() { if let Some(a) = andrelf::dlsym(r, name) { return Some(a); } }
        None
    }

    fn is_loaded(&self, name: &str) -> bool {
        self.loaded_names.iter().any(|n| n == name)
    }
}
