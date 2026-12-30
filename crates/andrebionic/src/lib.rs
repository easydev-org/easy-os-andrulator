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
        pub fn __vsnprintf_chk();
        pub fn __read_chk();
        pub fn __open_2();
        pub fn vasprintf();
        pub fn posix_memalign();
        pub fn dl_iterate_phdr();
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
    r.add_host("abort", bionic_abort as usize);
    r.add_host("write", write as usize);
    // bionic-specific
    r.add_host("__errno", bionic_errno as usize);
    r.add_host("__errno_location", __errno_location as usize);
    r.add_host("__sprintf_chk", printf as usize); // conservative fallback
    r.add_host("__stack_chk_fail", bionic_stack_chk_fail as usize);
    r.add_host("__stack_chk_guard", bionic_stack_chk_guard as usize);
    r.add_host("__cxa_atexit", bionic_cxa_atexit as usize);
    r.add_host("__cxa_finalize", bionic_cxa_finalize as usize);
    r.add_host("__android_log_print", bionic_log_print_fmt as usize);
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
    // more libc/stdio/unistd/errno/string helpers imported by real NDK .so
    // (conscrypt_jni, pl_droidsonroids_gif, openssl) — resolved to host libc where safe.
    r.add_host("asprintf", host_extra::asprintf as usize);
    r.add_host("pipe", host_extra::pipe as usize);
    r.add_host("fcntl", host_extra::fcntl as usize);
    r.add_host("fgets", host_extra::fgets as usize);
    r.add_host("fputs", host_extra::fputs as usize);
    r.add_host("madvise", host_extra::madvise as usize);
    r.add_host("perror", host_extra::perror as usize);
    r.add_host("inet_ntop", host_extra::inet_ntop as usize);
    r.add_host("recv", host_extra::recv as usize);
    r.add_host("send", host_extra::send as usize);
    r.add_host("socket", host_extra::socket as usize);
    r.add_host("connect", host_extra::connect as usize);
    r.add_host("bind", host_extra::bind as usize);
    r.add_host("listen", host_extra::listen as usize);
    r.add_host("accept", host_extra::accept as usize);
    r.add_host("setsockopt", host_extra::setsockopt as usize);
    r.add_host("getsockopt", host_extra::getsockopt as usize);
    r.add_host("getsockname", host_extra::getsockname as usize);
    r.add_host("getpeername", host_extra::getpeername as usize);
    r.add_host("shutdown", host_extra::shutdown as usize);
    r.add_host("dup", host_extra::dup as usize);
    r.add_host("dup2", host_extra::dup2 as usize);
    r.add_host("pipe2", host_extra::pipe as usize);
    r.add_host("eventfd", host_extra::eventfd as usize);
    r.add_host("unlink", host_extra::unlink as usize);
    r.add_host("mkdir", host_extra::mkdir as usize);
    r.add_host("rmdir", host_extra::rmdir as usize);
    r.add_host("rename", host_extra::rename as usize);
    r.add_host("access", host_extra::access as usize);
    r.add_host("getcwd", host_extra::getcwd as usize);
    r.add_host("chdir", host_extra::chdir as usize);
    r.add_host("readlink", host_extra::readlink as usize);
    r.add_host("realpath", host_extra::realpath as usize);
    r.add_host("getpid", bionic_getpid as usize);
    r.add_host("getppid", host_extra::getppid as usize);
    r.add_host("getuid", host_extra::getuid as usize);
    r.add_host("geteuid", host_extra::geteuid as usize);
    r.add_host("isatty", host_extra::isatty as usize);
    r.add_host("strtod", host_extra::strtod as usize);
    r.add_host("strtof", host_extra::strtof as usize);
    r.add_host("ldexp", host_extra::ldexp as usize);
    r.add_host("frexp", host_extra::frexp as usize);
    r.add_host("modf", host_extra::modf as usize);
    r.add_host("atan", host_extra::atan as usize);
    r.add_host("atan2", host_extra::atan2 as usize);
    r.add_host("log10", host_extra::log10 as usize);
    r.add_host("log2", host_extra::log2 as usize);
    r.add_host("sinh", host_extra::sinh as usize);
    r.add_host("cosh", host_extra::cosh as usize);
    r.add_host("tanh", host_extra::tanh as usize);
    r.add_host("toupper", host_extra::toupper as usize);
    r.add_host("tolower", host_extra::tolower as usize);
    r.add_host("isalpha", host_extra::isalpha as usize);
    r.add_host("isdigit", host_extra::isdigit as usize);
    r.add_host("isspace", host_extra::isspace as usize);
    r.add_host("isupper", host_extra::isupper as usize);
    r.add_host("islower", host_extra::islower as usize);
    r.add_host("isalnum", host_extra::isalnum as usize);
    r.add_host("pthread_rwlock_rdlock", host_extra::pthread_rwlock_rdlock as usize);
    r.add_host("pthread_rwlock_wrlock", host_extra::pthread_rwlock_wrlock as usize);
    r.add_host("pthread_rwlock_unlock", host_extra::pthread_rwlock_unlock as usize);
    r.add_host("pthread_rwlock_init", host_extra::pthread_rwlock_init as usize);
    r.add_host("pthread_rwlock_destroy", host_extra::pthread_rwlock_destroy as usize);
    r.add_host("pthread_kill", host_extra::pthread_kill as usize);
    r.add_host("pthread_sigmask", host_extra::pthread_sigmask as usize);
    r.add_host("sigaction", host_extra::sigaction as usize);
    r.add_host("signal", host_extra::signal as usize);
    r.add_host("raise", host_extra::raise as usize);
    r.add_host("kill", host_extra::kill as usize);
    r.add_host("strnlen", host_extra::strnlen as usize);
    r.add_host("strspn", host_extra::strspn as usize);
    r.add_host("strcspn", host_extra::strcspn as usize);
    r.add_host("strpbrk", host_extra::strpbrk as usize);
    r.add_host("strtok_r", host_extra::strtok_r as usize);
    r.add_host("stpcpy", host_extra::stpcpy as usize);
    r.add_host("__strlen_chk", strnlen_chk as usize);
    r.add_host("fdopen", host_extra::fdopen as usize);
    r.add_host("popen", host_extra::popen as usize);
    r.add_host("pclose", host_extra::pclose as usize);
    r.add_host("setbuf", host_extra::setbuf as usize);
    r.add_host("setvbuf", host_extra::setvbuf as usize);
    r.add_host("tmpfile", host_extra::tmpfile as usize);
    r.add_host("fchmod", host_extra::fchmod as usize);
    r.add_host("chmod", host_extra::chmod as usize);
    r.add_host("fsync", host_extra::fsync as usize);
    r.add_host("ftruncate", host_extra::ftruncate as usize);
    r.add_host("truncate", host_extra::truncate as usize);
    r.add_host("pread", host_extra::pread as usize);
    r.add_host("pwrite", host_extra::pwrite as usize);
    r.add_host("readv", host_extra::readv as usize);
    r.add_host("writev", host_extra::writev as usize);
    r.add_host("mmap", host_extra::mmap as usize);
    r.add_host("msync", host_extra::msync as usize);
    r.add_host("mremap", host_extra::mremap as usize);
    r.add_host("mlock", host_extra::mlock as usize);
    r.add_host("munlock", host_extra::munlock as usize);
    r.add_host("getpagesize", host_extra::getpagesize as usize);
    r.add_host("sysconf", host_extra::sysconf as usize);
    r.add_host("clock", host_extra::clock as usize);
    r.add_host("gettimeofday", host_extra::gettimeofday as usize);
    r.add_host("localtime", host_extra::localtime as usize);
    r.add_host("gmtime", host_extra::gmtime as usize);
    r.add_host("mktime", host_extra::mktime as usize);
    r.add_host("strftime", host_extra::strftime as usize);
    r.add_host("tzset", host_extra::tzset as usize);
    r.add_host("setenv", host_extra::setenv as usize);
    r.add_host("unsetenv", host_extra::unsetenv as usize);
    r.add_host("putenv", host_extra::putenv as usize);
    r.add_host("__register_atfork", bionic_ok as usize);
    r.add_host("__cxa_thread_atexit_impl", bionic_ok as usize);
    r.add_host("__vsnprintf_chk", host_chk::__vsnprintf_chk as usize);
    r.add_host("__read_chk", host_chk::__read_chk as usize);
    r.add_host("__open_2", host_chk::__open_2 as usize);
    r.add_host("vasprintf", host_chk::vasprintf as usize);
    r.add_host("posix_memalign", host_chk::posix_memalign as usize);
    r.add_host("dl_iterate_phdr", host_chk::dl_iterate_phdr as usize);
    r.add_host("pthread_key_delete", bionic_key_delete as usize);
    r.add_host("android_set_abort_message", bionic_set_abort_message as usize);
    r.add_host("openlog", bionic_ok as usize);
    r.add_host("syslog", bionic_ok as usize);
    r.add_host("closelog", bionic_ok as usize);
    r.add_host("__assert2", bionic_assert2 as usize);
    r.add_host("__sF", (&raw mut bionic_sF) as usize);
    // libc++_shared / wide-char / dirent / GL shims needed by VLC (vlcjni/libvlc)
    r.add_host("wcslen", host_extra::wcslen as usize);
    r.add_host("wmemchr", host_extra::wmemchr as usize);
    r.add_host("wmemcmp", host_extra::wmemcmp as usize);
    r.add_host("wmemcpy", host_extra::wmemcpy as usize);
    r.add_host("wmemmove", host_extra::wmemmove as usize);
    r.add_host("wmemset", host_extra::wmemset as usize);
    r.add_host("strtold", host_extra::strtold as usize);
    r.add_host("wcstol", host_extra::wcstol as usize);
    r.add_host("wcstoul", host_extra::wcstoul as usize);
    r.add_host("wcstoll", host_extra::wcstoll as usize);
    r.add_host("wcstoull", host_extra::wcstoull as usize);
    r.add_host("wcstof", host_extra::wcstof as usize);
    r.add_host("wcstod", host_extra::wcstod as usize);
    r.add_host("wcstold", host_extra::wcstold as usize);
    r.add_host("swprintf", host_extra::swprintf as usize);
    r.add_host("vswprintf", host_extra::vswprintf as usize);
    r.add_host("longjmp", host_extra::longjmp as usize);
    r.add_host("_longjmp", host_extra::longjmp as usize);
    r.add_host("siglongjmp", host_extra::longjmp as usize);
    r.add_host("setjmp", host_extra::setjmp as usize);
    r.add_host("_setjmp", host_extra::setjmp as usize);
    r.add_host("sigsetjmp", host_extra::setjmp as usize);
    r.add_host("pthread_mutexattr_init", host_extra::pthread_mutexattr_init as usize);
    r.add_host("pthread_mutexattr_destroy", host_extra::pthread_mutexattr_destroy as usize);
    r.add_host("pthread_mutexattr_settype", host_extra::pthread_mutexattr_settype as usize);
    r.add_host("pthread_mutexattr_gettype", host_extra::pthread_mutexattr_gettype as usize);
    r.add_host("pthread_attr_setstacksize", host_extra::pthread_attr_setstacksize as usize);
    r.add_host("pthread_attr_setscope", host_extra::pthread_attr_setscope as usize);
    r.add_host("opendir", host_extra::opendir as usize);
    r.add_host("readdir", host_extra::readdir as usize);
    r.add_host("closedir", host_extra::closedir as usize);
    r.add_host("select", host_extra::select as usize);
    r.add_host("__FD_SET_chk", bionic_fdset_chk as usize);
    r.add_host("__FD_ISSET_chk", bionic_fdisset_chk as usize);
    r.add_host("syscall", bionic_syscall as usize);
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
    // Android's __android_log_print is variadic; on x86_64 the first varargs arrive in rcx/r8/r9
    // and then on the stack.  Format the common %s/%d/%u/%ld/%p specifiers so diagnostics are legible.
    let t = if tag.is_null() { String::from("?") } else { unsafe { std::ffi::CStr::from_ptr(tag) }.to_string_lossy().into_owned() };
    let f = if fmt.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(fmt) }.to_string_lossy().into_owned() };
    eprintln!("[ALOG p{} {}] {}", prio, t, f);
    0
}
#[no_mangle] pub extern "C" fn bionic_log_print_fmt(prio: i32, tag: *const i8, fmt: *const i8, a1: u64, a2: u64, a3: u64, a4: u64) -> i32 {
    let t = if tag.is_null() { String::from("?") } else { unsafe { std::ffi::CStr::from_ptr(tag) }.to_string_lossy().into_owned() };
    let f = if fmt.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(fmt) }.to_string_lossy().into_owned() };
    let args = [a1, a2, a3, a4];
    let mut ai = 0usize;
    let mut out = String::new();
    let b = f.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'%' && i + 1 < b.len() {
            let c = b[i + 1];
            match c as char {
                's' => {
                    if ai < args.len() { let p = args[ai] as *const i8; ai += 1;
                        if p.is_null() { out.push_str("(null)"); } else { out.push_str(&unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy()); } }
                }
                'd' | 'i' => { if ai < args.len() { out.push_str(&(args[ai] as i32).to_string()); ai += 1; } }
                'u' => { if ai < args.len() { out.push_str(&(args[ai] as u32).to_string()); ai += 1; } }
                'l' if i + 2 < b.len() && (b[i + 2] == b'd' || b[i + 2] == b'x') => {
                    if ai < args.len() { let v = args[ai]; ai += 1;
                        if b[i + 2] == b'd' { out.push_str(&(v as i64).to_string()); } else { out.push_str(&format!("{:x}", v)); } }
                    i += 1;
                }
                'x' => { if ai < args.len() { out.push_str(&format!("{:x}", args[ai])); ai += 1; } }
                'p' => { if ai < args.len() { out.push_str(&format!("0x{:x}", args[ai])); ai += 1; } }
                '%' => out.push('%'),
                _ => { out.push('%'); out.push(c as char); }
            }
            i += 2;
        } else { out.push(b[i] as char); i += 1; }
    }
    eprintln!("[ALOG p{} {}] {}", prio, t, out);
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

extern "C" {
    fn getrandom(buf: *mut u8, len: usize, flags: u32) -> isize;
}

/// Variadic `syscall(number, ...)` for the few raw syscalls NDK libraries make directly.
/// x86_64 numbers: 318=getrandom, 186=gettid, 39=getpid, 228=clock_gettime, 96=gettimeofday,
/// 202=futex, 158=arch_prctl, 262=openat? (not implemented), 334=rseq.
#[no_mangle] pub extern "C" fn bionic_syscall(num: i64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> i64 {
    let _ = (a4, a5, a6);
    match num {
        318 => { // getrandom(buf, buflen, flags)
            let r = unsafe { getrandom(a1 as *mut u8, a2 as usize, a3 as u32) };
            if r < 0 { -1 } else { r as i64 }
        }
        186 => bionic_pthread_self() as i64, // gettid
        39 => std::process::id() as i64,     // getpid
        110 => std::process::id() as i64,    // getppid (best effort)
        60 => std::process::id() as i64,     // getuid
        107 => std::process::id() as i64,    // geteuid
        228 => { // clock_gettime(clk_id, tp)
            let tp = a2 as *mut i64;
            if !tp.is_null() {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                unsafe { *tp = now.as_secs() as i64; *tp.add(1) = now.subsec_nanos() as i64; }
            }
            0
        }
        96 => { // gettimeofday(tv, tz)
            let tv = a1 as *mut i64;
            if !tv.is_null() {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                unsafe { *tv = now.as_secs() as i64; *tv.add(1) = now.subsec_micros() as i64; }
            }
            0
        }
        202 => { // futex: degrade to 0 (woken) for ease
            0
        }
        158 => 0, // arch_prctl
        _ => { eprintln!("[andrebionic] unhandled syscall {} args={:#x},{:#x},{:#x}", num, a1, a2, a3); -1 }
    }
}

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

/// bionic `pthread_once`: returns 0 on success (BoringSSL abort()s if the return value is non-zero).
#[no_mangle] pub extern "C" fn bionic_pthread_once(ctrl: *mut i32, init: extern "C" fn()) -> i32 {
    if ctrl.is_null() { init(); return 0; }
    let w = unsafe { &*(ctrl as *const AtomicI32) };
    if w.compare_exchange(0, 2, Ordering::Acquire, Ordering::Relaxed).is_ok() {
        init();
        w.store(1, Ordering::Release);
    } else {
        while w.load(Ordering::Acquire) != 1 { std::thread::yield_now(); }
    }
    0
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
        pub fn fopen(); pub fn fclose(); pub fn fread(); pub fn fwrite(); pub fn fseek(); pub fn fseeko();
        pub fn ftell(); pub fn fflush(); pub fn fileno(); pub fn fprintf(); pub fn vfprintf(); pub fn sprintf();
        pub fn vsnprintf(); pub fn sscanf(); pub fn feof(); pub fn ferror(); pub fn clearerr(); pub fn fputc();
        pub fn fgetc(); pub fn getenv(); pub fn qsort(); pub fn bsearch(); pub fn memchr(); pub fn strrchr();
        pub fn strncat(); pub fn strdup(); pub fn strndup(); pub fn strtok(); pub fn strcasecmp(); pub fn strncasecmp();
        pub fn strerror(); pub fn strerror_r(); pub fn time(); pub fn gettimeofday(); pub fn clock_gettime();
        pub fn nanosleep(); pub fn usleep(); pub fn sleep(); pub fn fstat(); pub fn stat(); pub fn lstat();
        pub fn close(); pub fn read(); pub fn lseek(); pub fn open(); pub fn poll(); pub fn sched_yield();
        pub fn getauxval(); pub fn sysconf(); pub fn mmap(); pub fn munmap(); pub fn mprotect();
        pub fn pthread_attr_init(); pub fn pthread_attr_setdetachstate(); pub fn pthread_attr_destroy();
        pub fn pthread_exit(); pub fn pthread_equal();
        pub fn asprintf(); pub fn pipe(); pub fn fcntl(); pub fn fgets(); pub fn fputs(); pub fn madvise();
        pub fn perror(); pub fn inet_ntop(); pub fn recv(); pub fn send(); pub fn socket(); pub fn connect();
        pub fn bind(); pub fn listen(); pub fn accept(); pub fn setsockopt(); pub fn getsockopt();
        pub fn getsockname(); pub fn getpeername(); pub fn shutdown(); pub fn dup(); pub fn dup2(); pub fn eventfd();
        pub fn unlink(); pub fn mkdir(); pub fn rmdir(); pub fn rename(); pub fn access(); pub fn getcwd();
        pub fn chdir(); pub fn readlink(); pub fn realpath(); pub fn getppid(); pub fn getuid(); pub fn geteuid();
        pub fn isatty(); pub fn strtod(); pub fn strtof(); pub fn ldexp(); pub fn frexp(); pub fn modf();
        pub fn atan(); pub fn atan2(); pub fn log10(); pub fn log2(); pub fn sinh(); pub fn cosh(); pub fn tanh();
        pub fn toupper(); pub fn tolower(); pub fn isalpha(); pub fn isdigit(); pub fn isspace(); pub fn isupper();
        pub fn islower(); pub fn isalnum();
        pub fn pthread_rwlock_rdlock(); pub fn pthread_rwlock_wrlock(); pub fn pthread_rwlock_unlock();
        pub fn pthread_rwlock_init(); pub fn pthread_rwlock_destroy(); pub fn pthread_kill(); pub fn pthread_sigmask();
        pub fn sigaction(); pub fn signal(); pub fn raise(); pub fn kill();
        pub fn strnlen(); pub fn strspn(); pub fn strcspn(); pub fn strpbrk(); pub fn strtok_r(); pub fn stpcpy();
        pub fn fdopen(); pub fn popen(); pub fn pclose(); pub fn setbuf(); pub fn setvbuf(); pub fn tmpfile();
        pub fn fchmod(); pub fn chmod(); pub fn fsync(); pub fn ftruncate(); pub fn truncate();
        pub fn pread(); pub fn pwrite(); pub fn readv(); pub fn writev(); pub fn msync(); pub fn mremap();
        pub fn mlock(); pub fn munlock(); pub fn getpagesize(); pub fn clock(); pub fn localtime(); pub fn gmtime();
        pub fn mktime(); pub fn strftime(); pub fn tzset(); pub fn setenv(); pub fn unsetenv(); pub fn putenv();
        pub fn wcslen(); pub fn wmemchr(); pub fn wmemcmp(); pub fn wmemcpy(); pub fn wmemmove(); pub fn wmemset();
        pub fn strtold(); pub fn wcstol(); pub fn wcstoul(); pub fn wcstoll(); pub fn wcstoull(); pub fn wcstof(); pub fn wcstod(); pub fn wcstold();
        pub fn swprintf(); pub fn vswprintf(); pub fn longjmp(); pub fn _longjmp(); pub fn siglongjmp(); pub fn setjmp(); pub fn _setjmp();
        pub fn pthread_mutexattr_init(); pub fn pthread_mutexattr_destroy(); pub fn pthread_mutexattr_settype(); pub fn pthread_mutexattr_gettype();
        pub fn pthread_attr_setstacksize(); pub fn pthread_attr_setscope();
        pub fn opendir(); pub fn readdir(); pub fn closedir(); pub fn select();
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


/// Android's FORTIFY `__strlen_chk(s, maxlen)`: strlen must be < maxlen, else abort.
#[no_mangle] pub extern "C" fn strnlen_chk(s: *const i8, maxlen: usize) -> usize {
    let n = unsafe { strlen(s) };
    if n >= maxlen { eprintln!("[andrebionic] __strlen_chk buffer overflow ({} >= {})", n, maxlen); unsafe { abort() } }
    n
}


#[no_mangle] pub extern "C" fn bionic_abort() -> ! {
    let sp: usize;
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) sp); }
    let _ = sp;
    eprintln!("[andrebionic] abort() called");
    // walk up to a few words on stack to find return addresses (no symbols in the .so map)
    // (stack scan removed; use gdb/backtrace for the caller)
    unsafe { abort() }
}
#[no_mangle] pub extern "C" fn bionic_key_delete(_key: u32) -> i32 { 0 }
#[no_mangle] pub extern "C" fn bionic_set_abort_message(_msg: *const i8) { }
#[no_mangle] pub extern "C" fn bionic_assert2(_file: *const i8, _line: i32, _fn: *const i8, _msg: *const i8) {
    // Android's __assert2: log and abort.
    let f = if _file.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(_file) }.to_string_lossy().into_owned() };
    let m = if _msg.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(_msg) }.to_string_lossy().into_owned() };
    eprintln!("[andrebionic] __assert2 {}:{}: {}", f, _line, m);
    let _ = std::io::Write::write_all(&mut std::io::stderr(), b"[abort\n");
    let _ = std::io::Write::flush(&mut std::io::stderr());
    std::process::exit(90);
}
/// bionic's stdio FILE pool (`__sF[3]`); our host stdio uses glibc FILE*, so expose a small
/// table pointing at a host-opened stream?  Keep a zero page and override fopen-like calls
/// through host_extra, so this is only referenced for address comparisons.
#[no_mangle] pub static mut bionic_sF: [usize; 3] = [0; 3];


/// Android's `__FD_SET_chk(fd, fd_set*)` / `__FD_ISSET_chk(fd, fd_set*)` (bionic fortify wrappers over
/// the standard FD_* macros).  x86_64 glibc `fd_set` is an array of longs.
#[no_mangle] pub extern "C" fn bionic_fdset_chk(fd: i32, set: *mut u64) {
    if !set.is_null() && fd >= 0 && fd < 1024 { unsafe { *set.add((fd / 64) as usize) |= 1u64 << (fd % 64); } }
}
#[no_mangle] pub extern "C" fn bionic_fdisset_chk(fd: i32, set: *mut u64) -> i32 {
    if set.is_null() || fd < 0 || fd >= 1024 { return 0; }
    if unsafe { *set.add((fd / 64) as usize) } & (1u64 << (fd % 64)) != 0 { 1 } else { 0 }
}
