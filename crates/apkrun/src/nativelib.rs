//! Host-side JNI native library provider for `apkrun`: loads APK `lib/x86_64/*.so` with
//! `andrelf` and resolves JNI symbols with `andrebionic`'s bionic ABI symbol table.

use andrulator::vm::NativeLibHost;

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
                        self.loaded_names.push(c.clone()); return true;
                    }
                    Err(e) => { if std::env::var("ANDR_NATIVE_TRACE").is_ok() { eprintln!("[nativelib] load {} failed: {}", c, e); } }
                }
            }
        }
        false
    }

    fn lookup(&mut self, name: &str) -> Option<usize> {
        andrelf::dlsym(&self.resolver, name)
    }

    fn is_loaded(&self, name: &str) -> bool {
        self.loaded_names.iter().any(|n| n == name)
    }
}
