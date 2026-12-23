use std::io::Write;

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let boot = std::env::var("ANDR_BOOT_DEX").unwrap_or_else(|_| "tests/phase0/out/boot.dex".into());
    let app = std::env::var("ANDR_APP_APK").unwrap_or_else(|_| "tests/phase1/out/app-unsigned.apk".into());
    let mainc = std::env::var("ANDR_MAIN_CLASS").unwrap_or_else(|_| "Lapp/MainActivity;".into());
    println!("cargo:rerun-if-env-changed=ANDR_BOOT_DEX");
    println!("cargo:rerun-if-env-changed=ANDR_APP_APK");
    println!("cargo:rerun-if-env-changed=ANDR_MAIN_CLASS");
    println!("cargo:rerun-if-changed={}", boot);
    println!("cargo:rerun-if-changed={}", app);
    let mut f = std::fs::File::create(format!("{}/embed.rs", out)).unwrap();
    let boot_abs = std::fs::canonicalize(&boot).unwrap_or_else(|_| std::path::PathBuf::from(&boot));
    let app_abs = std::fs::canonicalize(&app).unwrap_or_else(|_| std::path::PathBuf::from(&app));
    writeln!(f, "pub static BOOT_DEX: &[u8] = include_bytes!({:?});", boot_abs.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP_APK: &[u8] = include_bytes!({:?});", app_abs.to_string_lossy()).unwrap();
    match std::env::var("ANDR_STDLIB_DEX") {
        Ok(p) if !p.is_empty() => {
            let abs = std::fs::canonicalize(&p).unwrap_or_else(|_| std::path::PathBuf::from(&p));
            writeln!(f, "pub static STDLIB_DEX: &[u8] = include_bytes!({:?});", abs.to_string_lossy()).unwrap();
        }
        _ => { writeln!(f, "pub static STDLIB_DEX: &[u8] = &[];").unwrap(); }
    }
    let in_region = std::env::var("ANDR_EXTRA_DEX_IN_REGION").map(|v| v == "1").unwrap_or(false);
    let extras: Vec<String> = if in_region {
        Vec::new()
    } else {
        std::env::var("ANDR_EXTRA_DEX").unwrap_or_default()
            .split(':').filter(|s| !s.is_empty()).map(|s| {
                let abs = std::fs::canonicalize(s).unwrap_or_else(|_| std::path::PathBuf::from(s));
                abs.to_string_lossy().into_owned()
            }).collect()
    };
    if extras.is_empty() {
        writeln!(f, "pub static EXTRA_DEXS: &[&[u8]] = &[];").unwrap();
    } else {
        let items = extras.iter().map(|p| format!("include_bytes!({:?})", p)).collect::<Vec<_>>().join(", ");
        writeln!(f, "pub static EXTRA_DEXS: &[&[u8]] = &[{}];", items).unwrap();
    }
    writeln!(f, "pub const MAIN_CLASS: &str = {:?};", mainc).unwrap();
    match std::env::var("ANDR_APP2_APK") {
        Ok(p) if !p.is_empty() => {
            println!("cargo:rerun-if-env-changed=ANDR_APP2_APK");
            println!("cargo:rerun-if-changed={}", p);
            let abs = std::fs::canonicalize(&p).unwrap_or_else(|_| std::path::PathBuf::from(&p));
            writeln!(f, "pub static APP2_APK: &[u8] = include_bytes!({:?});", abs.to_string_lossy()).unwrap();
        }
        _ => { writeln!(f, "pub static APP2_APK: &[u8] = &[];").unwrap(); }
    }
}
