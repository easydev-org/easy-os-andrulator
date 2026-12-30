//! Host probe for the Android ELF64 loader: loads a .so, runs its constructors, and calls
//! exported C functions.
use andrelf::Resolver;

extern "C" {
    fn puts(s: *const i8) -> i32;
    fn strlen(s: *const i8) -> usize;
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
    fn printf(fmt: *const i8, ...) -> i32;
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 { eprintln!("usage: load_so <lib.so> [symbol args...]"); std::process::exit(2); }
    let mut r = Resolver::new();
    r.add_host("puts", puts as usize);
    r.add_host("strlen", strlen as usize);
    r.add_host("malloc", malloc as usize);
    r.add_host("free", free as usize);
    r.add_host("printf", printf as usize);
    r.search_dirs.push(std::path::Path::new(&args[1]).parent().unwrap_or(std::path::Path::new(".")).to_string_lossy().into_owned());
    let idx = match andrelf::load(&mut r, &args[1]) {
        Ok(i) => i,
        Err(e) => { eprintln!("ANDRELF_LOAD_FAIL {}", e); std::process::exit(1); }
    };
    let img = &r.loaded[idx];
    println!("ANDRELF_LOADED so={} base={:#x} exports={} unresolved={:?}", img.soname, img.base, img.exports.len(), img.unresolved);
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
    println!("ANDRELF_HOST_PASS");
}
