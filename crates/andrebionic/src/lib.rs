//! bionic/libc ABI symbol table for Android native `.so` files (A1).
//!
//! Android `.so` files import `malloc`, `memcpy`, `__android_log_print`, `__cxa_atexit`,
//! `__errno`, `pthread_*`, ... from `libc.so`/`liblog.so`/`libc++_shared.so`.  We do NOT link
//! AOSP's bionic; instead each name is mapped to a Rust `extern "C"` wrapper (which on the host
//! can forward to libc, and on easyos forwards to our syscall host) and inserted into the
//! `andrelf::Resolver` symbol table.  The wrappers use private `bionic_*` Rust names so they
//! never interpose on the host process's own libc symbols.
//!
//! `register(resolver)` installs the table; `missing()` reports the ABI names a given .so still
//! needs (useful for driving bionic growth from real APKs).

use andrelf::Resolver;

/// Host libc's *_chk symbols (x86_64 Linux) used for direct mapping in the host probe; on easyos
/// these are replaced by bionic-native implementations.
mod host_strtol {
    extern "C" {
        pub fn strtol();
        pub fn strtoul();
        pub fn strtoll();
        pub fn strtoull();
        pub fn strtod();
    }
}

mod host_chk {
    extern "C" {
        pub fn __strcat_chk();
        pub fn __strcpy_chk();
        pub fn __snprintf_chk();
        pub fn __sprintf_chk();
        pub fn __memcpy_chk();
        pub fn __memmove_chk();
        pub fn __memset_chk();
        pub fn __strncat_chk();
    }
    pub use __strcat_chk as strcat_chk;
    pub use __strcpy_chk as strcpy_chk;
    pub use __snprintf_chk as snprintf_chk;
    pub use __sprintf_chk as sprintf_chk;
    pub use __memcpy_chk as memcpy_chk;
    pub use __memmove_chk as memmove_chk;
    pub use __memset_chk as memset_chk;
    pub use __strncat_chk as strncat_chk;
}

extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn calloc(n: usize, s: usize) -> *mut u8;
    fn realloc(p: *mut u8, n: usize) -> *mut u8;
    fn free(p: *mut u8);
    fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn memmove(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn memset(d: *mut u8, c: i32, n: usize) -> *mut u8;
    fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32;
    fn strlen(s: *const i8) -> usize;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn strncmp(a: *const i8, b: *const i8, n: usize) -> i32;
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn strncpy(d: *mut i8, s: *const i8, n: usize) -> *mut i8;
    fn strcat(d: *mut i8, s: *const i8) -> *mut i8;
    fn strchr(s: *const i8, c: i32) -> *const i8;
    fn strstr(h: *const i8, n: *const i8) -> *const i8;
    fn atoi(s: *const i8) -> i32;
    fn atol(s: *const i8) -> i64;
    fn printf(fmt: *const i8, ...) -> i32;
    fn snprintf(buf: *mut i8, n: usize, fmt: *const i8, ...) -> i32;
    fn puts(s: *const i8) -> i32;
    fn abort() -> !;
    fn __errno_location() -> *mut i32;
    fn write(fd: i32, buf: *const u8, n: usize) -> isize;
}

#[inline]
fn h_addr(p: *mut u8) -> usize { p as usize }

/// Wrappers registered under bionic names.  Using distinct Rust symbols keeps the host binary's
/// libc untouched while the ELF relocation binds the `.so` directly to these functions.
pub fn register(r: &mut Resolver) {
    r.add_host("malloc", bionic_malloc as usize);
    r.add_host("calloc", bionic_calloc as usize);
    r.add_host("realloc", bionic_realloc as usize);
    r.add_host("free", bionic_free as usize);
    r.add_host("memcpy", memcpy as usize);
    r.add_host("memmove", memmove as usize);
    r.add_host("memset", memset as usize);
    r.add_host("memcmp", memcmp as usize);
    r.add_host("strlen", strlen as usize);
    r.add_host("strcmp", strcmp as usize);
    r.add_host("strncmp", strncmp as usize);
    r.add_host("strcpy", strcpy as usize);
    r.add_host("strncpy", strncpy as usize);
    r.add_host("strcat", strcat as usize);
    r.add_host("strchr", strchr as usize);
    r.add_host("strstr", strstr as usize);
    r.add_host("atoi", atoi as usize);
    r.add_host("atol", atol as usize);
    r.add_host("strtol", host_strtol::strtol as usize);
    r.add_host("__isoc23_strtol", host_strtol::strtol as usize);
    r.add_host("strtoul", host_strtol::strtoul as usize);
    r.add_host("__isoc23_strtoul", host_strtol::strtoul as usize);
    r.add_host("strtoll", host_strtol::strtoll as usize);
    r.add_host("__isoc23_strtoll", host_strtol::strtoll as usize);
    r.add_host("strtoull", host_strtol::strtoull as usize);
    r.add_host("__isoc23_strtoull", host_strtol::strtoull as usize);
    r.add_host("strtod", host_strtol::strtod as usize);
    r.add_host("strtox", host_strtol::strtol as usize);
    r.add_host("printf", printf as usize);
    r.add_host("snprintf", snprintf as usize);
    r.add_host("puts", puts as usize);
    r.add_host("abort", abort as usize);
    r.add_host("write", write as usize);
    // bionic-specific
    r.add_host("__errno", bionic_errno as usize);
    r.add_host("__errno_location", __errno_location as usize);
    r.add_host("__sprintf_chk", printf as usize); // conservative fallback
    r.add_host("__stack_chk_fail", bionic_stack_chk_fail as usize);
    r.add_host("__stack_chk_guard", bionic_stack_chk_guard as usize);
    r.add_host("__cxa_atexit", bionic_cxa_atexit as usize);
    r.add_host("__cxa_finalize", bionic_cxa_finalize as usize);
    r.add_host("__android_log_print", bionic_log_print as usize);
    r.add_host("__android_log_write", bionic_log_write as usize);
    r.add_host("__android_log_assert", bionic_log_assert as usize);
    r.add_host("android_get_device_api_level", bionic_api_level as usize);
    r.add_host("android_get_application_target_sdk_version", bionic_api_level as usize);
    r.add_host("__system_property_get", bionic_system_property_get as usize);
    r.add_host("dlopen", bionic_dlopen_null as usize);
    r.add_host("dlsym", bionic_dlsym_null as usize);
    r.add_host("dlclose", bionic_ok as usize);
    r.add_host("dlerror", bionic_dlerror_null as usize);
    // pthread (host-backed; easyos backend swaps these for real TCB threads)
    r.add_host("pthread_create", bionic_pthread_create as usize);
    r.add_host("pthread_join", bionic_pthread_join as usize);
    r.add_host("pthread_self", bionic_pthread_self as usize);
    r.add_host("pthread_mutex_init", bionic_mutex_init as usize);
    r.add_host("pthread_mutex_lock", bionic_mutex_lock as usize);
    r.add_host("pthread_mutex_unlock", bionic_mutex_unlock as usize);
    r.add_host("pthread_mutex_destroy", bionic_mutex_destroy as usize);
    r.add_host("pthread_mutex_trylock", bionic_mutex_trylock as usize);
    r.add_host("pthread_cond_init", bionic_cond_init as usize);
    r.add_host("pthread_cond_wait", bionic_cond_wait as usize);
    r.add_host("pthread_cond_signal", bionic_cond_signal as usize);
    r.add_host("pthread_cond_broadcast", bionic_cond_broadcast as usize);
    r.add_host("pthread_cond_destroy", bionic_cond_destroy as usize);
    r.add_host("pthread_once", bionic_pthread_once as usize);
    r.add_host("pthread_key_create", bionic_key_create as usize);
    r.add_host("pthread_getspecific", bionic_getspecific as usize);
    r.add_host("pthread_setspecific", bionic_setspecific as usize);
    r.add_host("__cxa_thread_atexit_impl", bionic_ok as usize);
    r.add_host("__register_atfork", bionic_ok as usize);
    r.add_host("__tls_get_addr", andrelf::tls_get_addr as usize);
    r.add_host("__strcat_chk", host_chk::strcat_chk as usize);
    r.add_host("__strcpy_chk", host_chk::strcpy_chk as usize);
    r.add_host("__snprintf_chk", host_chk::snprintf_chk as usize);
    r.add_host("__sprintf_chk", host_chk::sprintf_chk as usize);
    r.add_host("__memcpy_chk", host_chk::memcpy_chk as usize);
    r.add_host("__memmove_chk", host_chk::memmove_chk as usize);
    r.add_host("__memset_chk", host_chk::memset_chk as usize);
    // stdio / stdlib / string / time / unistd / pthread extras commonly imported by NDK .so
    r.add_host("fopen", host_extra::fopen as usize);
    r.add_host("fclose", host_extra::fclose as usize);
    r.add_host("fread", host_extra::fread as usize);
    r.add_host("fwrite", host_extra::fwrite as usize);
    r.add_host("fseek", host_extra::fseek as usize);
    r.add_host("fseeko", host_extra::fseeko as usize);
    r.add_host("ftell", host_extra::ftell as usize);
    r.add_host("fflush", host_extra::fflush as usize);
    r.add_host("fileno", host_extra::fileno as usize);
    r.add_host("fprintf", host_extra::fprintf as usize);
    r.add_host("vfprintf", host_extra::vfprintf as usize);
    r.add_host("sprintf", host_extra::sprintf as usize);
    r.add_host("vsnprintf", host_extra::vsnprintf as usize);
    r.add_host("sscanf", host_extra::sscanf as usize);
    r.add_host("feof", host_extra::feof as usize);
    r.add_host("ferror", host_extra::ferror as usize);
    r.add_host("clearerr", host_extra::clearerr as usize);
    r.add_host("fputc", host_extra::fputc as usize);
    r.add_host("fgetc", host_extra::fgetc as usize);
    r.add_host("getenv", host_extra::getenv as usize);
    r.add_host("qsort", host_extra::qsort as usize);
    r.add_host("bsearch", host_extra::bsearch as usize);
    r.add_host("memchr", host_extra::memchr as usize);
    r.add_host("strrchr", host_extra::strrchr as usize);
    r.add_host("strncat", host_extra::strncat as usize);
    r.add_host("strdup", host_extra::strdup as usize);
    r.add_host("strndup", host_extra::strndup as usize);
    r.add_host("strtok", host_extra::strtok as usize);
    r.add_host("strcasecmp", host_extra::strcasecmp as usize);
    r.add_host("strncasecmp", host_extra::strncasecmp as usize);
    r.add_host("strerror", host_extra::strerror as usize);
    r.add_host("strerror_r", host_extra::strerror_r as usize);
    r.add_host("__strncat_chk", host_chk::strncat_chk as usize);
    r.add_host("time", host_extra::time as usize);
    r.add_host("gettimeofday", host_extra::gettimeofday as usize);
    r.add_host("clock_gettime", host_extra::clock_gettime as usize);
    r.add_host("nanosleep", host_extra::nanosleep as usize);
    r.add_host("usleep", host_extra::usleep as usize);
    r.add_host("sleep", host_extra::sleep as usize);
    r.add_host("fstat", host_extra::fstat as usize);
    r.add_host("fstat64", host_extra::fstat as usize);
    r.add_host("stat", host_extra::stat as usize);
    r.add_host("lstat", host_extra::lstat as usize);
    r.add_host("close", host_extra::close as usize);
    r.add_host("read", host_extra::read as usize);
    r.add_host("lseek", host_extra::lseek as usize);
    r.add_host("open", host_extra::open as usize);
    r.add_host("poll", host_extra::poll as usize);
    r.add_host("sched_yield", host_extra::sched_yield as usize);
    r.add_host("getauxval", host_extra::getauxval as usize);
    r.add_host("sysconf", host_extra::sysconf as usize);
    r.add_host("mmap", host_extra::mmap as usize);
    r.add_host("munmap", host_extra::munmap as usize);
    r.add_host("mprotect", host_extra::mprotect as usize);
    r.add_host("pthread_attr_init", host_extra::pthread_attr_init as usize);
    r.add_host("pthread_attr_setdetachstate", host_extra::pthread_attr_setdetachstate as usize);
    r.add_host("pthread_attr_destroy", host_extra::pthread_attr_destroy as usize);
    r.add_host("pthread_exit", host_extra::pthread_exit as usize);
    r.add_host("pthread_equal", host_extra::pthread_equal as usize);
    r.add_host("pthread_cond_timedwait", bionic_cond_wait as usize);
    r.add_host("exp", host_libm::exp as usize);
    r.add_host("log", host_libm::log as usize);
    r.add_host("pow", host_libm::pow as usize);
    r.add_host("sqrt", host_libm::sqrt as usize);
    r.add_host("sin", host_libm::sin as usize);
    r.add_host("cos", host_libm::cos as usize);
    r.add_host("floor", host_libm::floor as usize);
    r.add_host("ceil", host_libm::ceil as usize);
    r.add_host("fabs", host_libm::fabs as usize);
    r.add_host("fmod", host_libm::fmod as usize);
    r.add_host("round", host_libm::round as usize);
    r.add_host("__cxa_guard_acquire", bionic_guard_acquire as usize);
    r.add_host("__cxa_guard_release", bionic_guard_release as usize);
    r.add_host("__cxa_guard_abort", bionic_guard_release as usize);
    // libjnigraphics (AndroidBitmap_*)
    r.add_host("AndroidBitmap_getInfo", bionic_androidbitmap_fail as usize);
    r.add_host("AndroidBitmap_lockPixels", bionic_androidbitmap_fail as usize);
    r.add_host("AndroidBitmap_unlockPixels", bionic_androidbitmap_fail as usize);
    r.add_host("syscall", bionic_syscall_null as usize);
    r.add_host("gettid", bionic_gettid as usize);
    r.add_host("getpid", bionic_getpid as usize);
}

// ---- bionic-specific wrappers ----

#[no_mangle] pub extern "C" fn bionic_malloc(n: usize) -> *mut u8 { unsafe { malloc(n) } }
#[no_mangle] pub extern "C" fn bionic_calloc(n: usize, s: usize) -> *mut u8 { unsafe { calloc(n, s) } }
#[no_mangle] pub extern "C" fn bionic_realloc(p: *mut u8, n: usize) -> *mut u8 { unsafe { realloc(p, n) } }
#[no_mangle] pub extern "C" fn bionic_free(p: *mut u8) { unsafe { free(p) } }
#[no_mangle] pub extern "C" fn bionic_errno() -> *mut i32 { unsafe { __errno_location() } }
#[no_mangle] pub extern "C" fn bionic_stack_chk_fail() { eprintln!("[andrebionic] __stack_chk_fail"); unsafe { abort() } }
#[no_mangle] pub static bionic_stack_chk_guard: usize = 0x5a5a_5a5a_5a5a_5a5a;

type AtexitFn = extern "C" fn(*mut u8);
#[no_mangle] pub extern "C" fn bionic_cxa_atexit(_f: Option<AtexitFn>, _arg: *mut u8, _dso: *mut u8) -> i32 { 0 }
#[no_mangle] pub extern "C" fn bionic_cxa_finalize(_dso: *mut u8) { }

/// __android_log_print(prio, tag, fmt, ...) -> prints "[tag] fmt-rest" to stderr; returns 0.
#[no_mangle] pub extern "C" fn bionic_log_print(prio: i32, tag: *const i8, fmt: *const i8) -> i32 {
    let t = if tag.is_null() { String::from("?") } else { unsafe { std::ffi::CStr::from_ptr(tag) }.to_string_lossy().into_owned() };
    let f = if fmt.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(fmt) }.to_string_lossy().into_owned() };
    eprintln!("[ALOG p{} {}] {}", prio, t, f);
    0
}
#[no_mangle] pub extern "C" fn bionic_log_write(prio: i32, tag: *const i8, msg: *const i8) -> i32 {
    let t = if tag.is_null() { String::from("?") } else { unsafe { std::ffi::CStr::from_ptr(tag) }.to_string_lossy().into_owned() };
    let m = if msg.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(msg) }.to_string_lossy().into_owned() };
    eprintln!("[ALOG p{} {}] {}", prio, t, m);
    0
}
#[no_mangle] pub extern "C" fn bionic_log_assert(file: *const i8, line: i32, _fn: *const i8, msg: *const i8) {
    let f = if file.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(file) }.to_string_lossy().into_owned() };
    let m = if msg.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(msg) }.to_string_lossy().into_owned() };
    eprintln!("[andrebionic] assert {}:{}: {}", f, line, m);
    unsafe { abort() }
}
#[no_mangle] pub extern "C" fn bionic_api_level() -> i32 { 35 }

pub fn api_level() -> i32 { 35 }

/// __system_property_get: a handful of stable Android properties, then empty.
#[no_mangle] pub extern "C" fn bionic_system_property_get(name: *const i8, value: *mut i8) -> i32 {
    let n = if name.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned() };
    let v: &str = match n.as_str() {
        "ro.build.version.sdk" => "35",
        "ro.build.version.release" => "15",
        "ro.product.cpu.abi" => "x86_64",
        "ro.product.cpu.abi2" => "x86_64",
        "ro.product.model" => "easyos",
        "ro.product.manufacturer" => "easyos",
        "ro.debuggable" => "0",
        _ => "",
    };
    if value.is_null() { return 0; }
    let bytes = v.as_bytes();
    unsafe {
        for (i, b) in bytes.iter().enumerate() { *value.add(i) = *b as i8; }
        *value.add(bytes.len()) = 0;
    }
    bytes.len() as i32
}

#[no_mangle] pub extern "C" fn bionic_ok() -> i32 { 0 }
#[no_mangle] pub extern "C" fn bionic_dlopen_null(_name: *const i8, _flags: i32) -> *mut u8 { std::ptr::null_mut() }
#[no_mangle] pub extern "C" fn bionic_dlsym_null(_h: *mut u8, _name: *const i8) -> *mut u8 { std::ptr::null_mut() }
#[no_mangle] pub extern "C" fn bionic_dlerror_null() -> *const i8 { std::ptr::null() }
#[no_mangle] pub extern "C" fn bionic_syscall_null() -> i64 { -1 }

// ---- pthread (host-backed via std::thread; easyos backend swaps in real TCB threads) ----
use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

static NEXT_TID: AtomicUsize = AtomicUsize::new(1000);
static JOINS: OnceLock<Mutex<HashMap<usize, std::thread::JoinHandle<()>>>> = OnceLock::new();
fn joins() -> &'static Mutex<HashMap<usize, std::thread::JoinHandle<()>>> { JOINS.get_or_init(|| Mutex::new(HashMap::new())) }

thread_local! { static SELF_TID: usize = NEXT_TID.fetch_add(1, Ordering::Relaxed); }

#[no_mangle] pub extern "C" fn bionic_pthread_create(thread: *mut usize, _attr: *mut u8, start: extern "C" fn(*mut u8) -> *mut u8, arg: *mut u8) -> i32 {
    let f = start as usize;
    let a = arg as usize;
    let h = std::thread::Builder::new().spawn(move || {
        let func: extern "C" fn(*mut u8) -> *mut u8 = unsafe { std::mem::transmute(f) };
        func(a as *mut u8);
    });
    match h {
        Ok(jh) => {
            let tid = NEXT_TID.fetch_add(1, Ordering::Relaxed);
            joins().lock().unwrap().insert(tid, jh);
            if !thread.is_null() { unsafe { *thread = tid; } }
            0
        }
        Err(_) => 11,
    }
}
#[no_mangle] pub extern "C" fn bionic_pthread_join(thread: usize, ret: *mut *mut u8) -> i32 {
    let jh = joins().lock().unwrap().remove(&thread);
    if let Some(jh) = jh { let _ = jh.join(); }
    if !ret.is_null() { unsafe { *ret = std::ptr::null_mut(); } }
    0
}
#[no_mangle] pub extern "C" fn bionic_pthread_self() -> usize { SELF_TID.with(|t| *t) }

/// bionic `pthread_mutex_t` / `pthread_rwlock_t` / `pthread_cond_t` live in caller-provided
/// memory (40 bytes on x86_64).  We use the first 4 bytes as a word-sized futex-style lock
/// (0 = unlocked, 1 = locked); busy-wait with yield is fine for host tests and is replaced by
/// the kernel futex on the easyos backend.
fn lock_word(m: *mut u8) -> &'static AtomicI32 { unsafe { &*(m as *const AtomicI32) } }

#[no_mangle] pub extern "C" fn bionic_mutex_init(m: *mut u8, _a: *mut u8) -> i32 {
    if !m.is_null() { lock_word(m).store(0, Ordering::Release); }
    0
}
#[no_mangle] pub extern "C" fn bionic_mutex_lock(m: *mut u8) -> i32 {
    if m.is_null() { return 22; }
    let w = lock_word(m);
    loop {
        if w.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_ok() { return 0; }
        std::thread::yield_now();
    }
}
#[no_mangle] pub extern "C" fn bionic_mutex_trylock(m: *mut u8) -> i32 {
    if m.is_null() { return 22; }
    if lock_word(m).compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_ok() { 0 } else { 16 }
}
#[no_mangle] pub extern "C" fn bionic_mutex_unlock(m: *mut u8) -> i32 {
    if !m.is_null() { lock_word(m).store(0, Ordering::Release); }
    0
}
#[no_mangle] pub extern "C" fn bionic_mutex_destroy(_m: *mut u8) -> i32 { 0 }
#[no_mangle] pub extern "C" fn bionic_cond_init(c: *mut u8, _a: *mut u8) -> i32 {
    if !c.is_null() { unsafe { *(c as *mut std::sync::Condvar) = std::sync::Condvar::new(); } }
    0
}
#[no_mangle] pub extern "C" fn bionic_cond_wait(c: *mut u8, m: *mut u8) -> i32 {
    if c.is_null() || m.is_null() { return 22; }
    // Simple cooperative wait: unlock, spin on a generation word while yielding, relock.
    let w = lock_word(m);
    let gen = unsafe { &*(c as *const AtomicI32) };
    let g = gen.load(Ordering::Acquire);
    w.store(0, Ordering::Release);
    while gen.load(Ordering::Acquire) == g { std::thread::yield_now(); }
    let _ = bionic_mutex_lock(m);
    0
}
#[no_mangle] pub extern "C" fn bionic_cond_signal(c: *mut u8) -> i32 {
    if !c.is_null() { unsafe { (*(c as *const AtomicI32)).fetch_add(1, Ordering::Release); } }
    0
}
#[no_mangle] pub extern "C" fn bionic_cond_broadcast(c: *mut u8) -> i32 { bionic_cond_signal(c) }
#[no_mangle] pub extern "C" fn bionic_cond_destroy(_c: *mut u8) -> i32 { 0 }

#[no_mangle] pub extern "C" fn bionic_pthread_once(ctrl: *mut i32, init: extern "C" fn()) {
    if ctrl.is_null() { init(); return; }
    let w = unsafe { &*(ctrl as *const AtomicI32) };
    if w.compare_exchange(0, 2, Ordering::Acquire, Ordering::Relaxed).is_ok() {
        init();
        w.store(1, Ordering::Release);
    } else {
        while w.load(Ordering::Acquire) != 1 { std::thread::yield_now(); }
    }
}
static KEY_NEXT: AtomicI32 = AtomicI32::new(1);
#[no_mangle] pub extern "C" fn bionic_key_create(key: *mut u32, _dtor: *mut u8) -> i32 {
    if !key.is_null() { unsafe { *key = KEY_NEXT.fetch_add(1, Ordering::Relaxed) as u32; } }
    0
}
thread_local! { static KEY_VALUES: std::cell::RefCell<HashMap<u32, usize>> = std::cell::RefCell::new(HashMap::new()); }
#[no_mangle] pub extern "C" fn bionic_getspecific(key: u32) -> *mut u8 {
    KEY_VALUES.with(|m| m.borrow().get(&key).copied().unwrap_or(0) as *mut u8)
}
#[no_mangle] pub extern "C" fn bionic_setspecific(key: u32, v: *mut u8) -> i32 {
    KEY_VALUES.with(|m| { m.borrow_mut().insert(key, v as usize); });
    0
}
#[no_mangle] pub extern "C" fn bionic_gettid() -> i32 { bionic_pthread_self() as i32 }
#[no_mangle] pub extern "C" fn bionic_getpid() -> i32 { std::process::id() as i32 }

#[allow(dead_code)]
fn _use(p: *mut u8) -> usize { h_addr(p) }


mod host_extra {
    extern "C" {
        pub fn fopen();
        pub fn fclose();
        pub fn fread();
        pub fn fwrite();
        pub fn fseek();
        pub fn fseeko();
        pub fn ftell();
        pub fn fflush();
        pub fn fileno();
        pub fn fprintf();
        pub fn vfprintf();
        pub fn sprintf();
        pub fn vsnprintf();
        pub fn sscanf();
        pub fn feof();
        pub fn ferror();
        pub fn clearerr();
        pub fn fputc();
        pub fn fgetc();
        pub fn getenv();
        pub fn qsort();
        pub fn bsearch();
        pub fn memchr();
        pub fn strrchr();
        pub fn strncat();
        pub fn strdup();
        pub fn strndup();
        pub fn strtok();
        pub fn strcasecmp();
        pub fn strncasecmp();
        pub fn strerror();
        pub fn strerror_r();
        pub fn time();
        pub fn gettimeofday();
        pub fn clock_gettime();
        pub fn nanosleep();
        pub fn usleep();
        pub fn sleep();
        pub fn fstat();
        pub fn stat();
        pub fn lstat();
        pub fn close();
        pub fn read();
        pub fn lseek();
        pub fn open();
        pub fn poll();
        pub fn sched_yield();
        pub fn getauxval();
        pub fn sysconf();
        pub fn mmap();
        pub fn munmap();
        pub fn mprotect();
        pub fn pthread_attr_init();
        pub fn pthread_attr_setdetachstate();
        pub fn pthread_attr_destroy();
        pub fn pthread_exit();
        pub fn pthread_equal();
    }
}
mod host_libm {
    extern "C" {
        pub fn exp();
        pub fn log();
        pub fn pow();
        pub fn sqrt();
        pub fn sin();
        pub fn cos();
        pub fn floor();
        pub fn ceil();
        pub fn fabs();
        pub fn fmod();
        pub fn round();
    }
}

#[no_mangle] pub extern "C" fn bionic_guard_acquire(_g: *mut i64) -> i32 { 1 }
#[no_mangle] pub extern "C" fn bionic_guard_release(_g: *mut i64) { }
#[no_mangle] pub extern "C" fn bionic_androidbitmap_fail() -> i32 { -3 }
