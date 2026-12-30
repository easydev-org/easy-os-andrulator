//! Host probe for the Android ELF64 loader: loads a .so, runs its constructors, and calls
//! exported C functions.
use andrelf::Resolver;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 { eprintln!("usage: load_so <lib.so> [symbol args...]"); std::process::exit(2); }
    let mut r = Resolver::new();
    andrebionic::register(&mut r);
    r.search_dirs.push(std::path::Path::new(&args[1]).parent().unwrap_or(std::path::Path::new(".")).to_string_lossy().into_owned());
    let idx = match andrelf::load(&mut r, &args[1]) {
        Ok(i) => i,
        Err(e) => { eprintln!("ANDRELF_LOAD_FAIL {}", e); if std::env::var("ANDRELF_ALL_UNRESOLVED").is_ok() { for u in andrelf::take_unresolved() { println!("UNRESOLVED {}", u); } } std::process::exit(1); }
    };
    let img = &r.loaded[idx];
    println!("ANDRELF_LOADED so={} base={:#x} exports={} unresolved={:?}", img.soname, img.base, img.exports.len(), img.unresolved);
    if std::env::var("ANDRELF_ALL_UNRESOLVED").is_ok() {
        for u in &img.unresolved { println!("UNRESOLVED {}", u); }
    }
    if let Some(&a) = img.exports.get("hello_add") {
        let f: extern "C" fn(i32, i32) -> i32 = unsafe { std::mem::transmute(a) };
        println!("ANDRELF_CALL hello_add(20,22)={}", f(20, 22));
    }
    if let Some(&a) = img.exports.get("hello_greet") {
        let f: extern "C" fn() -> *const i8 = unsafe { std::mem::transmute(a) };
        let p = f();
        let s = unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy();
        println!("ANDRELF_CALL hello_greet={}", s);
    }
    if let Some(&a) = img.exports.get("gles_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_draw_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_DRAW_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_tex_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_TEX_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_depth_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_DEPTH_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_shader_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_SHADER_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_func_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_FUNC_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("gles_array_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_ARRAY_PROBE={}", f());
    }
    for (name, key) in [("gles_bilinear_probe", "GLES_BILINEAR_PROBE"), ("gles_matmul_probe", "GLES_MATMUL_PROBE"), ("gles_sampler_array_probe", "GLES_SAMPLER_ARRAY_PROBE")] {
        if let Some(&a) = img.exports.get(name) { let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) }; println!("{}={}", key, f()); }
    }
    if let Some(&a) = img.exports.get("vk_so_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("VK_SO_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("real_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        println!("GLES_REAL_PROBE={}", f());
    }
    if let Some(&a) = img.exports.get("bionic_probe") {
        let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(a) };
        let v = f();
        println!("BIONIC_PROBE={}", v);
    }
    println!("ANDRELF_HOST_PASS");
}
