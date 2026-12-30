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

pub mod gles_real;
pub mod vulkan_min;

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
    r.add_host("pthread_self", bionic_pthread_self_real as usize);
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
    r.add_host("sched_getaffinity", bionic_sched_getaffinity as usize);
    r.add_host("waitpid", bionic_waitpid as usize);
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
    r.add_host("asin", host_libm::asin as usize);
    r.add_host("acos", host_libm::acos as usize);
    r.add_host("tan", host_libm::tan as usize);
    r.add_host("tanh", host_libm::tanh as usize);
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
    // locale-suffixed ctype aliases (glibc/musl exports *_l; Android bionic folds them into ctype.h)
    r.add_host("isdigit_l", host_extra::isdigit as usize);
    r.add_host("isxdigit", host_extra::isxdigit as usize);
    r.add_host("isxdigit_l", host_extra::isxdigit as usize);
    r.add_host("islower_l", host_extra::islower as usize);
    r.add_host("isupper_l", host_extra::isupper as usize);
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
    // NDK libs commonly imported by Flutter/RN/Dart engines
    r.add_host("stdin", (&raw mut bionic_stdin) as usize);
    r.add_host("stdout", (&raw mut bionic_stdout) as usize);
    r.add_host("stderr", (&raw mut bionic_stderr) as usize);
    r.add_host("__gnu_strerror_r", host_ndk::strerror_r as usize);
    r.add_host("__write_chk", bionic_write_chk as usize);
    r.add_host("__fwrite_chk", bionic_fwrite_chk as usize);
    r.add_host("__memcpy_chk", host_ndk::__memcpy_chk as usize);
    r.add_host("__memmove_chk", host_ndk::__memmove_chk as usize);
    r.add_host("__memset_chk", host_ndk::__memset_chk as usize);
    r.add_host("__strcpy_chk", host_ndk::__strcpy_chk as usize);
    r.add_host("__strcat_chk", host_ndk::__strcat_chk as usize);
    r.add_host("__strncat_chk", host_ndk::__strncat_chk as usize);
    r.add_host("__vsnprintf_chk", host_ndk::__vsnprintf_chk as usize);
    r.add_host("__vsprintf_chk", host_ndk::__vsprintf_chk as usize);
    r.add_host("__snprintf_chk", host_ndk::__snprintf_chk as usize);
    r.add_host("__sprintf_chk", host_ndk::__sprintf_chk as usize);
    r.add_host("__open_2", host_ndk::__open_2 as usize);
    r.add_host("__openat_2", host_ndk::__openat_2 as usize);
    r.add_host("__read_chk", host_ndk::__read_chk as usize);
    r.add_host("__pread_chk", host_ndk::__pread_chk as usize);
    r.add_host("__poll_chk", host_ndk::__poll_chk as usize);
    r.add_host("__readlink_chk", host_ndk::__readlink_chk as usize);
    r.add_host("__fgets_chk", host_ndk::__fgets_chk as usize);
    r.add_host("__strncpy_chk", host_ndk::__strncpy_chk as usize);
    r.add_host("__strchr_chk", bionic_strchr_chk as usize);
    r.add_host("__getcwd_chk", host_ndk::__getcwd_chk as usize);
    r.add_host("__strlcat_chk", host_ndk::__strlcat_chk as usize);
    r.add_host("__strlcpy_chk", host_ndk::__strlcpy_chk as usize);
    r.add_host("_exit", bionic_exit as usize);
    r.add_host("exit", bionic_exit as usize);
    r.add_host("getrusage", host_ndk::getrusage as usize);
    r.add_host("malloc_usable_size", host_ndk::malloc_usable_size as usize);
    r.add_host("pthread_detach", bionic_pthread_detach as usize);
    r.add_host("pthread_getattr_np", host_ndk::pthread_getattr_np as usize);
    r.add_host("pthread_getschedparam", host_ndk::pthread_getschedparam as usize);
    r.add_host("pthread_setname_np", bionic_pthread_setname_np as usize);
    r.add_host("sched_setaffinity", host_ndk::sched_setaffinity as usize);
    r.add_host("prctl", host_ndk::prctl as usize);
    r.add_host("close_range", bionic_ret0 as usize);
    r.add_host("epoll_create1", host_ndk::epoll_create1 as usize);
    r.add_host("epoll_ctl", host_ndk::epoll_ctl as usize);
    r.add_host("epoll_wait", host_ndk::epoll_wait as usize);
    r.add_host("inotify_init1", host_ndk::inotify_init1 as usize);
    r.add_host("inotify_add_watch", host_ndk::inotify_add_watch as usize);
    r.add_host("inotify_rm_watch", host_ndk::inotify_rm_watch as usize);
    r.add_host("timerfd_create", host_ndk::timerfd_create as usize);
    r.add_host("timerfd_settime", host_ndk::timerfd_settime as usize);
    r.add_host("eventfd", host_ndk::eventfd as usize);
    r.add_host("fork", host_ndk::fork as usize);
    r.add_host("execvp", bionic_retm1 as usize);
    r.add_host("wait", host_ndk::wait as usize);
    r.add_host("kill", host_ndk::kill as usize);
    r.add_host("getifaddrs", host_ndk::getifaddrs as usize);
    r.add_host("freeifaddrs", host_ndk::freeifaddrs as usize);
    r.add_host("if_nametoindex", host_ndk::if_nametoindex as usize);
    r.add_host("getnameinfo", host_ndk::getnameinfo as usize);
    r.add_host("getaddrinfo", host_ndk::getaddrinfo as usize);
    r.add_host("freeaddrinfo", host_ndk::freeaddrinfo as usize);
    r.add_host("gai_strerror", host_ndk::gai_strerror as usize);
    r.add_host("recvfrom", host_ndk::recvfrom as usize);
    r.add_host("sendto", host_ndk::sendto as usize);
    r.add_host("recvmsg", host_ndk::recvmsg as usize);
    r.add_host("sendmsg", host_ndk::sendmsg as usize);
    r.add_host("accept4", host_ndk::accept4 as usize);
    r.add_host("socketpair", host_ndk::socketpair as usize);
    r.add_host("inet_pton", host_ndk::inet_pton as usize);
    r.add_host("inet_ntop", host_ndk::inet_ntop as usize);
    r.add_host("gethostname", host_ndk::gethostname as usize);
    r.add_host("openat", host_ndk::openat as usize);
    r.add_host("fstatat64", host_ndk::fstatat64 as usize);
    r.add_host("lstat64", host_ndk::lstat64 as usize);
    r.add_host("lseek64", host_ndk::lseek64 as usize);
    r.add_host("ftruncate64", host_ndk::ftruncate64 as usize);
    r.add_host("ftello", host_ndk::ftello as usize);
    r.add_host("fseeko", host_ndk::fseeko as usize);
    r.add_host("mkstemp", host_ndk::mkstemp as usize);
    r.add_host("utimensat", host_ndk::utimensat as usize);
    r.add_host("renameat", host_ndk::renameat as usize);
    r.add_host("unlinkat", host_ndk::unlinkat as usize);
    r.add_host("symlinkat", host_ndk::symlinkat as usize);
    r.add_host("mkdirat", host_ndk::mkdirat as usize);
    r.add_host("faccessat", host_ndk::faccessat as usize);
    r.add_host("readlinkat", host_ndk::readlinkat as usize);
    r.add_host("sendfile64", host_ndk::sendfile64 as usize);
    r.add_host("sendfile", host_ndk::sendfile64 as usize);
    r.add_host("fstatat", host_ndk::fstatat64 as usize);
    r.add_host("epoll_create", bionic_epoll_create as usize);
    r.add_host("inotify_init", bionic_inotify_init as usize);
    r.add_host("if_indextoname", bionic_if_indextoname as usize);
    r.add_host("__strncpy_chk2", bionic_strncpy_chk2 as usize);
    r.add_host("getwc", host_ndk::getwc as usize);
    r.add_host("ungetwc", host_ndk::ungetwc as usize);
    r.add_host("fputwc", host_ndk::fputwc as usize);
    r.add_host("newlocale", host_ndk::newlocale as usize);
    r.add_host("uselocale", host_ndk::uselocale as usize);
    r.add_host("freelocale", host_ndk::freelocale as usize);
    r.add_host("setlocale", host_ndk::setlocale as usize);
    r.add_host("wcrtomb", host_ndk::wcrtomb as usize);
    r.add_host("mbrtowc", host_ndk::mbrtowc as usize);
    r.add_host("mbtowc", host_ndk::mbtowc as usize);
    r.add_host("mbsrtowcs", host_ndk::mbsrtowcs as usize);
    r.add_host("mbsnrtowcs", host_ndk::mbsnrtowcs as usize);
    r.add_host("wcsnrtombs", host_ndk::wcsnrtombs as usize);
    r.add_host("btowc", host_ndk::btowc as usize);
    r.add_host("wctomb", host_ndk::wctomb as usize);
    r.add_host("mbrlen", host_ndk::mbrlen as usize);
    r.add_host("__ctype_get_mb_cur_max", bionic_mb_cur_max as usize);
    r.add_host("strftime_l", host_ndk::strftime_l as usize);
    r.add_host("strtold_l", host_ndk::strtold_l as usize);
    r.add_host("localeconv", host_ndk::localeconv as usize);
    r.add_host("vsscanf", host_ndk::vsscanf as usize);
    r.add_host("vsprintf", host_ndk::vsprintf as usize);
    r.add_host("__vsprintf_chk", host_ndk::__vsprintf_chk as usize);
    r.add_host("fscanf", host_ndk::fscanf as usize);
    r.add_host("getc", host_ndk::getc as usize);
    r.add_host("ungetc", host_ndk::ungetc as usize);
    r.add_host("setbuf", host_ndk::setbuf as usize);
    r.add_host("rewind", host_ndk::rewind as usize);
    r.add_host("clearerr", host_ndk::clearerr as usize);
    r.add_host("remove", host_ndk::remove as usize);
    r.add_host("symlink", host_ndk::symlink as usize);
    r.add_host("link", host_ndk::link as usize);
    r.add_host("pathconf", host_ndk::pathconf as usize);
    r.add_host("statvfs", host_ndk::statvfs as usize);
    r.add_host("fdopendir", host_ndk::fdopendir as usize);
    r.add_host("rewinddir", host_ndk::rewinddir as usize);
    r.add_host("fchmodat", host_ndk::fchmodat as usize);
    r.add_host("fdatasync", host_ndk::fdatasync as usize);
    r.add_host("posix_fadvise", host_ndk::posix_fadvise as usize);
    r.add_host("posix_madvise", host_ndk::posix_madvise as usize);
    r.add_host("prctl2", host_ndk::prctl as usize);
    r.add_host("clock", host_ndk::clock as usize);
    r.add_host("localetime", host_ndk::localtime as usize);
    r.add_host("localtime_r", host_ndk::localtime_r as usize);
    r.add_host("gmtime_r", host_ndk::gmtime_r as usize);
    r.add_host("gettimeofday", host_ndk::gettimeofday as usize);
    r.add_host("nanosleep", host_ndk::nanosleep as usize);
    r.add_host("sysconf", host_ndk::sysconf as usize);
    r.add_host("getpagesize", host_ndk::getpagesize as usize);
    r.add_host("dladdr", host_ndk::dladdr as usize);
    r.add_host("dlopen", host_ndk::dlopen as usize);
    r.add_host("dlsym", host_ndk::dlsym as usize);
    r.add_host("dlclose", host_ndk::dlclose as usize);
    r.add_host("dlerror", host_ndk::dlerror as usize);
    r.add_host("getenv", host_ndk::getenv as usize);
    r.add_host("setenv", host_ndk::setenv as usize);
    r.add_host("unsetenv", host_ndk::unsetenv as usize);
    r.add_host("putenv", host_ndk::putenv as usize);
    r.add_host("environ", host_ndk::environ as usize);
    r.add_host("rand", host_ndk::rand as usize);
    r.add_host("srand", host_ndk::srand as usize);
    r.add_host("qsort", host_ndk::qsort as usize);
    r.add_host("bsearch", host_ndk::bsearch as usize);
    r.add_host("atoi", host_ndk::atoi as usize);
    r.add_host("atof", host_ndk::atof as usize);
    r.add_host("atoll", host_ndk::atoll as usize);
    r.add_host("strtol", host_ndk::strtol as usize);
    r.add_host("strtoul", host_ndk::strtoul as usize);
    r.add_host("strtoll", host_ndk::strtoll as usize);
    r.add_host("strtoull", host_ndk::strtoull as usize);
    r.add_host("strtod", host_ndk::strtod as usize);
    r.add_host("strtof", host_ndk::strtof as usize);
    r.add_host("strcasestr", host_ndk::strcasestr as usize);
    r.add_host("strsep", host_ndk::strsep as usize);
    r.add_host("strlcpy", host_ndk::strlcpy as usize);
    r.add_host("memrchr", host_ndk::memrchr as usize);
    r.add_host("getline", host_ndk::getline as usize);
    r.add_host("tsearch", host_ndk::tsearch as usize);
    r.add_host("tfind", host_ndk::tfind as usize);
    r.add_host("twalk", host_ndk::twalk as usize);
    r.add_host("tdelete", host_ndk::tdelete as usize);
    r.add_host("tdestroy", host_ndk::tdestroy as usize);
    r.add_host("wcwidth", host_ndk::wcwidth as usize);
    r.add_host("iswspace", host_ndk::iswspace as usize);
    r.add_host("fmodf", host_ndk::fmodf as usize);
    r.add_host("powf", host_ndk::powf as usize);
    r.add_host("sqrtf", host_ndk::sqrtf as usize);
    r.add_host("fabsf", host_ndk::fabsf as usize);
    r.add_host("sinf", host_ndk::sinf as usize);
    r.add_host("cosf", host_ndk::cosf as usize);
    r.add_host("tanf", host_ndk::tanf as usize);
    r.add_host("sinhf", host_ndk::sinhf as usize);
    r.add_host("coshf", host_ndk::coshf as usize);
    r.add_host("tanhf", host_ndk::tanhf as usize);
    r.add_host("asinf", host_ndk::asinf as usize);
    r.add_host("acosf", host_ndk::acosf as usize);
    r.add_host("atanf", host_ndk::atanf as usize);
    r.add_host("atan2f", host_ndk::atan2f as usize);
    r.add_host("expf", host_ndk::expf as usize);
    r.add_host("exp2", host_ndk::exp2 as usize);
    r.add_host("exp2f", host_ndk::exp2f as usize);
    r.add_host("logf", host_ndk::logf as usize);
    r.add_host("log2f", host_ndk::log2f as usize);
    r.add_host("log10f", host_ndk::log10f as usize);
    r.add_host("lrint", host_ndk::lrint as usize);
    r.add_host("lroundf", host_ndk::lroundf as usize);
    r.add_host("llround", host_ndk::llround as usize);
    r.add_host("llroundf", host_ndk::llroundf as usize);
    r.add_host("roundf", host_ndk::roundf as usize);
    r.add_host("trunc", host_ndk::trunc as usize);
    r.add_host("cbrt", host_ndk::cbrt as usize);
    r.add_host("cbrtf", host_ndk::cbrtf as usize);
    r.add_host("hypot", host_ndk::hypot as usize);
    r.add_host("hypotf", host_ndk::hypotf as usize);
    r.add_host("fma", host_ndk::fma as usize);
    r.add_host("fmaf", host_ndk::fmaf as usize);
    r.add_host("sincosf", host_ndk::sincosf as usize);
    r.add_host("scalbnf", host_ndk::scalbnf as usize);
    r.add_host("ilogbf", host_ndk::ilogbf as usize);
    r.add_host("remainder", host_ndk::remainder as usize);
    r.add_host("modff", host_ndk::modff as usize);
    r.add_host("nextafterf", host_ndk::nextafterf as usize);
    r.add_host("erff", host_ndk::erff as usize);
    r.add_host("acosh", host_ndk::acosh as usize);
    r.add_host("asinh", host_ndk::asinh as usize);
    r.add_host("atanh", host_ndk::atanh as usize);
    // NDK platform (libandroid / liblog / libEGL / GLES): stub for now, real impl in A6
    r.add_host("__android_log_vprint", bionic_log_print as usize);
    r.add_host("__android_log_assert", bionic_log_assert as usize);
    r.add_host("__system_property_find", bionic_ret0 as usize);
    register_gles(r);
    register_vulkan(r);
    register_libandroid(r);
    r.add_host("eventfd_read", bionic_eventfd_read as usize);
    r.add_host("eventfd_write", bionic_eventfd_write as usize);
    r.add_host("ANativeWindow_setBuffersGeometry", bionic_anw_set_buffers_geometry as usize);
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
            // `%.*s` (precision from varargs, then the string) is used by Flutter's logging.
            if c == b'.' && i + 3 < b.len() && b[i + 2] == b'*' && b[i + 3] == b's' {
                if ai + 1 < args.len() {
                    let prec = args[ai] as i32; let p = args[ai + 1] as *const i8; ai += 2;
                    if p.is_null() { out.push_str("(null)"); } else {
                        let full = unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned();
                        if prec >= 0 && (prec as usize) < full.len() { out.push_str(&full[..prec as usize]); } else { out.push_str(&full); }
                    }
                }
                i += 4; continue;
            }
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
/// bionic `pthread_detach(pthread_t)`: `pthread_create` hands out our synthetic TID, so the host
/// glibc `pthread_detach` would dereference a bogus thread pointer.  Dropping the stored
/// `JoinHandle` detaches the Rust thread (its resources are reclaimed on exit).
#[no_mangle] pub extern "C" fn bionic_pthread_detach(thread: usize) -> i32 {
    if let Some(jh) = joins().lock().unwrap().remove(&thread) { drop(jh); }
    0
}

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
/// `sched_getaffinity(pid, cpusetsize, mask)`: report all CPUs in the mask (host has 1..N cores).
#[no_mangle] pub extern "C" fn bionic_sched_getaffinity(_pid: i32, cpusetsize: usize, mask: *mut u8) -> i32 {
    if mask.is_null() || cpusetsize == 0 { return -1; }
    let n = cpusetsize.min(8);
    unsafe { core::ptr::write_bytes(mask, 0, cpusetsize); *mask = 0xff; for i in 1..n { *mask.add(i) = 0; } }
    0
}
/// `waitpid(pid, status, options)`: no child processes to reap in this runtime -> ECHILD (-1).
#[no_mangle] pub extern "C" fn bionic_waitpid(_pid: i32, _status: *mut i32, _options: i32) -> i32 { -1 }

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
        pub fn islower(); pub fn isalnum(); pub fn isxdigit();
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
mod host_ndk {
    extern "C" {
        pub fn strerror_r(); pub fn write(); pub fn fwrite(); pub fn __memcpy_chk(); pub fn __memmove_chk(); pub fn __memset_chk();
        pub fn __strcpy_chk(); pub fn __strcat_chk(); pub fn __strncat_chk(); pub fn __vsnprintf_chk(); pub fn __vsprintf_chk();
        pub fn __snprintf_chk(); pub fn __sprintf_chk(); pub fn __open_2(); pub fn __openat_2(); pub fn __read_chk(); pub fn __pread_chk();
        pub fn __poll_chk(); pub fn __readlink_chk(); pub fn __fgets_chk(); pub fn __strncpy_chk(); pub fn __strchr_chk(); pub fn __getcwd_chk();
        pub fn __strlcat_chk(); pub fn __strlcpy_chk(); pub fn getrusage(); pub fn malloc_usable_size(); pub fn pthread_detach();
        pub fn pthread_getattr_np(); pub fn pthread_getschedparam(); pub fn pthread_setname_np(); pub fn sched_setaffinity(); pub fn prctl();
        pub fn ret0(); pub fn epoll_create1(); pub fn epoll_ctl(); pub fn epoll_wait(); pub fn inotify_init1(); pub fn inotify_add_watch(); pub fn inotify_rm_watch();
        pub fn timerfd_create(); pub fn timerfd_settime(); pub fn eventfd(); pub fn fork(); pub fn retm1(); pub fn wait(); pub fn kill();
        pub fn getifaddrs(); pub fn freeifaddrs(); pub fn if_nametoindex(); pub fn getnameinfo(); pub fn getaddrinfo(); pub fn freeaddrinfo(); pub fn gai_strerror();
        pub fn recvfrom(); pub fn sendto(); pub fn recvmsg(); pub fn sendmsg(); pub fn accept4(); pub fn socketpair(); pub fn inet_pton(); pub fn inet_ntop(); pub fn gethostname();
        pub fn openat(); pub fn fstatat64(); pub fn lstat64(); pub fn lseek64(); pub fn ftruncate64(); pub fn ftello(); pub fn fseeko(); pub fn mkstemp(); pub fn utimensat();
        pub fn renameat(); pub fn unlinkat(); pub fn symlinkat(); pub fn mkdirat(); pub fn faccessat(); pub fn readlinkat(); pub fn sendfile64();
        pub fn getwc(); pub fn ungetwc(); pub fn fputwc(); pub fn newlocale(); pub fn uselocale(); pub fn freelocale(); pub fn setlocale(); pub fn wcrtomb(); pub fn mbrtowc(); pub fn mbtowc();
        pub fn mbsrtowcs(); pub fn mbsnrtowcs(); pub fn wcsnrtombs(); pub fn btowc(); pub fn wctomb(); pub fn mbrlen(); pub fn mb_cur_max(); pub fn strftime_l(); pub fn strtold_l(); pub fn localeconv();
        pub fn vsscanf(); pub fn vsprintf(); pub fn fscanf(); pub fn getc(); pub fn ungetc(); pub fn setbuf(); pub fn rewind(); pub fn clearerr(); pub fn remove(); pub fn symlink(); pub fn link();
        pub fn pathconf(); pub fn statvfs(); pub fn fdopendir(); pub fn rewinddir(); pub fn fchmodat(); pub fn fdatasync(); pub fn posix_fadvise(); pub fn posix_madvise(); pub fn clock();
        pub fn localtime(); pub fn localtime_r(); pub fn gmtime_r(); pub fn gettimeofday(); pub fn nanosleep(); pub fn sysconf(); pub fn getpagesize();
        pub fn dladdr(); pub fn dlopen(); pub fn dlsym(); pub fn dlclose(); pub fn dlerror(); pub fn getenv(); pub fn setenv(); pub fn unsetenv(); pub fn putenv(); pub fn environ();
        pub fn rand(); pub fn srand(); pub fn qsort(); pub fn bsearch(); pub fn atoi(); pub fn atof(); pub fn atoll(); pub fn strtol(); pub fn strtoul(); pub fn strtoll(); pub fn strtoull(); pub fn strtod(); pub fn strtof();
        pub fn strcasestr(); pub fn strsep(); pub fn strlcpy(); pub fn memrchr(); pub fn getline(); pub fn tsearch(); pub fn tfind(); pub fn twalk(); pub fn tdelete(); pub fn tdestroy(); pub fn wcwidth(); pub fn iswspace();
        pub fn fmodf(); pub fn powf(); pub fn sqrtf(); pub fn fabsf(); pub fn sinf(); pub fn cosf(); pub fn tanf(); pub fn sinhf(); pub fn coshf(); pub fn tanhf(); pub fn asinf(); pub fn acosf(); pub fn atanf(); pub fn atan2f();
        pub fn expf(); pub fn exp2(); pub fn exp2f(); pub fn logf(); pub fn log2f(); pub fn log10f(); pub fn lrint(); pub fn lroundf(); pub fn llround(); pub fn llroundf(); pub fn roundf(); pub fn trunc(); pub fn cbrt(); pub fn cbrtf();
        pub fn hypot(); pub fn hypotf(); pub fn fma(); pub fn fmaf(); pub fn sincosf(); pub fn scalbnf(); pub fn ilogbf(); pub fn remainder(); pub fn modff(); pub fn nextafterf(); pub fn erff(); pub fn acosh(); pub fn asinh(); pub fn atanh();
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
        pub fn round(); pub fn asin(); pub fn acos(); pub fn tan(); pub fn tanh();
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


#[no_mangle] pub extern "C" fn bionic_epoll_create(_size: i32) -> i32 { -1 }
#[no_mangle] pub extern "C" fn bionic_inotify_init() -> i32 { -1 }
#[no_mangle] pub extern "C" fn bionic_if_indextoname(_idx: u32, _name: *mut i8) -> *mut i8 { core::ptr::null_mut() }
#[no_mangle] pub extern "C" fn bionic_strncpy_chk2(dst: *mut u8, src: *const u8, n: usize, dstlen: usize, srclen: usize) -> *mut u8 {
    // bionic __strncpy_chk2(dst, src, n, dstlen, srclen): copies min(n, srclen+1) bytes then pads.
    if dst.is_null() || src.is_null() { return dst; }
    let lim = n.min(dstlen).min(srclen.saturating_add(1));
    unsafe {
        let mut i = 0usize;
        while i < lim { let c = *src.add(i); *dst.add(i) = c; if c == 0 { break; } i += 1; }
        while i < n.min(dstlen) { *dst.add(i) = 0; i += 1; }
    }
    dst
}

#[no_mangle] pub extern "C" fn bionic_abort() -> ! {
    let sp: usize;
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) sp); }
    let _ = sp;
    eprintln!("[andrebionic] abort() called");
    let _ = sp;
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


/// glibc/musl stdin/stdout/stderr placeholders (FILE* values are never dereferenced by JNI code
/// that only passes them to fprintf).
#[no_mangle] pub static mut bionic_stdin: usize = 0;
#[no_mangle] pub static mut bionic_stdout: usize = 1;
#[no_mangle] pub static mut bionic_stderr: usize = 2;

#[no_mangle] pub extern "C" fn bionic_exit(code: i32) -> ! { std::process::exit(code) }
#[no_mangle] pub extern "C" fn bionic_mb_cur_max() -> usize { 4 }


/// FORTIFY `__write_chk(fd, buf, count, buflen)`.
#[no_mangle] pub extern "C" fn bionic_write_chk(fd: i32, buf: *const u8, count: usize, buflen: usize) -> isize {
    if count > buflen { return -1; }
    unsafe { write(fd, buf, count) }
}
/// FORTIFY `__fwrite_chk(ptr, size, nmemb, stream, buflen)`.
#[no_mangle] pub extern "C" fn bionic_fwrite_chk(ptr: *const u8, size: usize, nmemb: usize, stream: *mut u8, buflen: usize) -> usize {
    if size.saturating_mul(nmemb) > buflen { return 0; }
    extern "C" { fn fwrite(ptr: *const u8, size: usize, nmemb: usize, stream: *mut u8) -> usize; }
    unsafe { fwrite(ptr, size, nmemb, stream) }
}
/// FORTIFY `__strchr_chk(s, c, s_len)`.
#[no_mangle] pub extern "C" fn bionic_strchr_chk(s: *const i8, c: i32, _slen: usize) -> *const i8 {
    extern "C" { fn strchr(s: *const i8, c: i32) -> *const i8; }
    unsafe { strchr(s, c) }
}

#[no_mangle] pub extern "C" fn bionic_ret0() -> i64 { 0 }
#[no_mangle] pub extern "C" fn bionic_retm1() -> i64 { -1 }


// ---- EGL/GLES software layer (A6/A11): minimal EGL state + GL entry points (GL no-ops for now) ----
#[allow(non_snake_case)]
#[allow(unused_variables)]
mod gles_impl {
    use super::*;
    pub static mut FB_W: usize = 256;
    pub static mut FB_H: usize = 256;
    static mut CLEAR: [u8; 4] = [0, 0, 0, 255];
    static mut FB: Option<Vec<u8>> = None;
    static mut DEPTH: Option<Vec<f32>> = None;
    static mut DEPTH_TEST: bool = false;
    static mut DEPTH_FUNC: u32 = 0x0201; // GL_LESS
    static mut DEPTH_MASK: bool = true;
    static mut BLEND: bool = false;
    static mut BLEND_SRC: u32 = 1; // ONE
    static mut BLEND_DST: u32 = 0; // ZERO
    static mut TEX_W: usize = 0;
    static mut TEX_H: usize = 0;
    static mut TEX_DATA: Option<Vec<u8>> = None;
    static mut TEX_BOUND: u32 = 0;
    static mut TEX_ACTIVE: u32 = 0;
    // Texture objects (units 0..3 hold one texture each; sampler uniform value selects the unit).
    static mut TEX_UNITS: [Option<(usize, usize, Vec<u8>)>; 4] = [None, None, None, None];
    /// Per-unit filter mode: 0 = NEAREST (0x2600), 1 = LINEAR (0x2601) for MIN/MAG.
    static mut TEX_LINEAR: [bool; 4] = [false, false, false, false];
    static mut TEX_ACTIVE_UNIT: usize = 0;
    pub unsafe extern "C" fn glTexParameteri(_target: u32, pname: u32, param: i32) {
        // GL_TEXTURE_MIN_FILTER=0x2801, GL_TEXTURE_MAG_FILTER=0x2800
        if (pname == 0x2800 || pname == 0x2801) && TEX_ACTIVE_UNIT < 4 { TEX_LINEAR[TEX_ACTIVE_UNIT] = param == 0x2601; }
    }
    fn fb() -> &'static mut Vec<u8> {
        unsafe { if FB.is_none() { FB = Some(vec![0u8; FB_W * FB_H * 4]); } let p = &raw mut FB; (&mut *p).as_mut().unwrap() }
    }
    fn depth() -> &'static mut Vec<f32> {
        unsafe { if DEPTH.is_none() { DEPTH = Some(vec![1.0f32; FB_W * FB_H]); } let p = &raw mut DEPTH; (&mut *p).as_mut().unwrap() }
    }
    pub unsafe extern "C" fn glClearColor(r: f32, g: f32, b: f32, a: f32) {
        CLEAR = [(r.clamp(0.0,1.0)*255.0) as u8, (g.clamp(0.0,1.0)*255.0) as u8, (b.clamp(0.0,1.0)*255.0) as u8, (a.clamp(0.0,1.0)*255.0) as u8];
    }
    pub unsafe extern "C" fn glClear(_mask: u32) {
        if _mask & 0x4000 != 0 { let f = fb(); for px in f.chunks_mut(4) { px.copy_from_slice(&CLEAR); } }
        if _mask & 0x0100 != 0 { let d = depth(); for z in d.iter_mut() { *z = 1.0; } }
    }
    pub unsafe extern "C" fn glEnable(cap: u32) { match cap { 0x0B71 => DEPTH_TEST = true, 0x0BE2 => BLEND = true, _ => {} } }
    pub unsafe extern "C" fn glDisable(cap: u32) { match cap { 0x0B71 => DEPTH_TEST = false, 0x0BE2 => BLEND = false, _ => {} } }
    pub unsafe extern "C" fn glDepthFunc(f: u32) { DEPTH_FUNC = f; }
    pub unsafe extern "C" fn glDepthMask(flag: u8) { DEPTH_MASK = flag != 0; }
    pub unsafe extern "C" fn glBlendFunc(sf: u32, df: u32) { BLEND_SRC = sf; BLEND_DST = df; }
    pub unsafe extern "C" fn glActiveTexture(unit: u32) { TEX_ACTIVE = unit; if unit >= 0x84C0 { TEX_ACTIVE_UNIT = (unit - 0x84C0) as usize; } }
    pub unsafe extern "C" fn glBindTexture(_target: u32, id: u32) { TEX_BOUND = id; }
    pub unsafe extern "C" fn glTexImage2D(_target: u32, _level: i32, _internal: i32, w: i32, h: i32, _border: i32, format: u32, ty: u32, data: *const u8) {
        if data.is_null() || w <= 0 || h <= 0 { return; }
        let (w, h) = (w as usize, h as usize);
        let bpp = match format { 0x1907 /* RGB */ => 3, _ => 4 };
        let mut rgba = vec![0u8; w * h * 4];
        for i in 0..w * h {
            let s = i * bpp;
            let d = i * 4;
            let (r, g, b, a) = match bpp {
                3 => (*data.add(s), *data.add(s + 1), *data.add(s + 2), 255u8),
                _ => (*data.add(s), *data.add(s + 1), *data.add(s + 2), *data.add(s + 3)),
            };
            rgba[d] = r; rgba[d + 1] = g; rgba[d + 2] = b; rgba[d + 3] = a;
        }
        let _ = ty;
        TEX_W = w; TEX_H = h; TEX_DATA = Some(rgba.clone());
        // Current texture unit = TEX_ACTIVE - GL_TEXTURE0 (0x84C0)
        let u = TEX_ACTIVE.saturating_sub(0x84C0) as usize;
        if u < 4 { TEX_UNITS[u] = Some((w, h, rgba)); }
    }
    /// Sample texture unit `unit` (0..3) at (u,v); unit None => current single texture (legacy path).
    fn tex_sample_unit(unit: usize, u: f32, v: f32) -> [f32; 4] {
        unsafe {
            let (w, h, data) = match TEX_UNITS.get(unit).and_then(|t| t.as_ref()) {
                Some((w, h, d)) => (*w, *h, d),
                None => return tex_sample(u, v),
            };
            let linear = TEX_LINEAR.get(unit).copied().unwrap_or(false);
            let fx = (u * w as f32) - 0.5; let fy = (v * h as f32) - 0.5;
            if !linear {
                let x = ((u * w as f32).floor() as i32).rem_euclid(w as i32) as usize;
                let y = ((v * h as f32).floor() as i32).rem_euclid(h as i32) as usize;
                let o = (y * w + x) * 4;
                return [data[o] as f32 / 255.0, data[o + 1] as f32 / 255.0, data[o + 2] as f32 / 255.0, data[o + 3] as f32 / 255.0];
            }
            let x0 = fx.floor() as i32; let y0 = fy.floor() as i32;
            let tx = fx - x0 as f32; let ty = fy - y0 as f32;
            let mut out = [0.0f32; 4];
            for (dx, dy, wgt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
                let x = (x0 + dx).rem_euclid(w as i32) as usize;
                let y = (y0 + dy).rem_euclid(h as i32) as usize;
                let o = (y * w + x) * 4;
                for c in 0..4 { out[c] += (data[o + c] as f32 / 255.0) * wgt; }
            }
            out
        }
    }
    fn tex_sample(u: f32, v: f32) -> [f32; 4] {
        unsafe {
            let (w, h) = (TEX_W, TEX_H);
            let data = match TEX_DATA.as_ref() { Some(d) if w > 0 && h > 0 => d, _ => return [1.0, 1.0, 1.0, 1.0] };
            let x = ((u * w as f32).floor() as i32).rem_euclid(w as i32) as usize;
            let y = ((v * h as f32).floor() as i32).rem_euclid(h as i32) as usize;
            let o = (y * w + x) * 4;
            [data[o] as f32 / 255.0, data[o + 1] as f32 / 255.0, data[o + 2] as f32 / 255.0, data[o + 3] as f32 / 255.0]
        }
    }
    pub unsafe extern "C" fn glReadPixels(x: i32, y: i32, w: i32, h: i32, _fmt: u32, _ty: u32, data: *mut u8) {
        let f = fb();
        if data.is_null() { return; }
        let w = w.max(0) as usize; let h = h.max(0) as usize;
        for row in 0..h {
            let sy = (y.max(0) as usize + row).min(FB_H.saturating_sub(1));
            let sx = (x.max(0) as usize).min(FB_W.saturating_sub(1));
            let n = w.min(FB_W - sx);
            let src = sy * FB_W * 4 + sx * 4;
            if src + n * 4 <= f.len() {
                core::ptr::copy_nonoverlapping(f.as_ptr().add(src), data.add(row * w * 4), n * 4);
            }
        }
    }
    pub unsafe extern "C" fn glViewport(x: i32, y: i32, w: i32, h: i32) {
        if w > 0 && h > 0 && (w as usize) * (h as usize) <= 1024 * 1024 { FB_W = w as usize; FB_H = h as usize; FB = Some(vec![0u8; FB_W * FB_H * 4]); DEPTH = Some(vec![1.0f32; FB_W * FB_H]); }
        let _ = (x, y);
    }
    // ---- minimal programmable pipeline state for software rasterisation ----
    struct AttrPtr { size: i32, ty: u32, norm: bool, stride: i32, ptr: *const u8, enabled: bool }
    static mut ATTRS: [AttrPtr; 4] = [
        AttrPtr { size: 0, ty: 0, norm: false, stride: 0, ptr: core::ptr::null(), enabled: false },
        AttrPtr { size: 0, ty: 0, norm: false, stride: 0, ptr: core::ptr::null(), enabled: false },
        AttrPtr { size: 0, ty: 0, norm: false, stride: 0, ptr: core::ptr::null(), enabled: false },
        AttrPtr { size: 0, ty: 0, norm: false, stride: 0, ptr: core::ptr::null(), enabled: false },
    ];
    static mut UNIFORM: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    pub unsafe extern "C" fn glVertexAttribPointer(index: u32, size: i32, ty: u32, normalized: u8, stride: i32, ptr: *const u8) {
        if (index as usize) < 4 { ATTRS[index as usize] = AttrPtr { size, ty, norm: normalized != 0, stride, ptr, enabled: ATTRS[index as usize].enabled }; }
    }
    pub unsafe extern "C" fn glEnableVertexAttribArray(index: u32) { if (index as usize) < 4 { ATTRS[index as usize].enabled = true; } }
    pub unsafe extern "C" fn glDisableVertexAttribArray(index: u32) { if (index as usize) < 4 { ATTRS[index as usize].enabled = false; } }
    pub unsafe extern "C" fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32) { UNIFORM = [x, y, z, w]; set_uniform(loc, [x, y, z, w], 4); }
    fn read_attr(a: &AttrPtr, i: usize, comps: usize) -> [f32; 4] {
        let mut out = [0.0f32; 4];
        if a.ptr.is_null() || a.size <= 0 { return out; }
        let stride = if a.stride > 0 { a.stride as usize } else { a.size as usize * 4 };
        let base = unsafe { a.ptr.add(i * stride) };
        for c in 0..comps.min(a.size as usize) {
            out[c] = unsafe { *(base.add(c * 4) as *const f32) };
        }
        out
    }
    pub unsafe extern "C" fn glDrawArrays(mode: u32, first: i32, count: i32) {
        // mode 4 = GL_TRIANGLES; attribute 0 = 2D/3D position (NDC), attribute 1 = RGBA colour if enabled else UNIFORM.
        if mode != 4 || count < 3 { return; }
        let pos = &ATTRS[0];
        let col = &ATTRS[1];
        if pos.ptr.is_null() || !pos.enabled { return; }
        let f = fb();
        let w = FB_W as i32; let h = FB_H as i32;
        let mut t = 0usize;
        while t + 3 <= count as usize {
            let prog_opt: Option<Prog> = { let p = &raw const PROGS; if CUR_PROG != 0 { unsafe { (&*p).as_ref().and_then(|ps| ps.iter().find(|pr| pr.id == CUR_PROG && pr.linked).cloned()) } } else { None } };
            let mut v = [[0.0f32; 4]; 3];
            for k in 0..3 { v[k] = read_attr(pos, first as usize + t + k, pos.size.max(2) as usize); }
            // Per-vertex UV attribute (attribute 2 unless the program binds a_texcoord to another index).
            let mut vtx_uv = [[0.0f32; 2]; 3];
            {
                let uv_idx = prog_opt.as_ref().and_then(|pr| pr.attribs.iter().find(|(n, _)| n == "a_texcoord" || n == "a_uv" || n == "texcoord").map(|(_, i)| *i as usize)).unwrap_or(2).min(3);
                for k in 0..3 { let tuv = read_attr(&ATTRS[uv_idx], first as usize + t + k, 2); vtx_uv[k] = [tuv[0], tuv[1]]; }
            }
            // Programmable path: if a linked GLSL program is current, run its vertex body (statements,
            // functions, loops, mat4 uniforms) seeded with attributes/uniforms, yielding gl_Position.
            // varyings produced by the vertex stage (name -> [v0, v1, v2]) for fragment interpolation
            let mut varyings: Vec<(String, [Val; 3])> = Vec::new();
            if let Some(pr) = &prog_opt {
                if !pr.vs_body.trim().is_empty() && pr.pos.is_some() {
                    for k in 0..3 {
                        let vi = first as usize + t + k;
                        let mut seeds: Vec<(String, Val)> = Vec::new();
                        for (nm, v) in pr.uniforms.iter() { seeds.push((nm.clone(), Val::of(*v, 4))); }
                        for (nm, idx) in pr.attribs.iter() {
                            let a = &ATTRS[(*idx as usize).min(3)];
                            let vals = read_attr(a, vi, a.size.max(2) as usize);
                            seeds.push((nm.clone(), Val::of(vals, a.size.max(1) as u8)));
                        }
                        // conventional attribute names used by simple shaders (only if not bound by name)
                        let has = |nm: &str| pr.attribs.iter().any(|(a, _)| a == nm);
                        if !has("a_position") { seeds.push((String::from("a_position"), Val::of(v[k], 2))); }
                        if !has("position") { seeds.push((String::from("position"), Val::of(v[k], 2))); }
                        if !has("a_texcoord") { seeds.push((String::from("a_texcoord"), Val::of([vtx_uv[k][0], vtx_uv[k][1], 0.0, 1.0], 2))); }
                        if !has("a_color") { let tc = read_attr(&ATTRS[1], vi, 4); seeds.push((String::from("a_color"), Val::of([tc[0], tc[1], tc[2], tc[3]], 4))); }
                        let out = run_stage(pr, &pr.vs_body, seeds);
                        if let Some((_, pv)) = out.0.iter().rev().find(|(n, _)| n == "gl_Position") {
                            let vv = pv.v;
                            v[k] = [vv[0], vv[1], if pv.n >= 3 { vv[2] } else { 0.0 }, 1.0];
                        }
                        // collect varying outputs (names starting with "v_" and declared non-uniform)
                        for (nm, val) in out.0.iter() {
                            if nm.starts_with("v_") && !pr.uniforms.iter().any(|(u, _)| u == nm) {
                                if let Some((_, arr)) = varyings.iter_mut().find(|(n, _)| n == nm) { arr[k] = *val; }
                                else { let mut arr = [Val::s(0.0); 3]; arr[k] = *val; varyings.push((nm.clone(), arr)); }
                            }
                        }
                    }
                }
            }
            // NDC -> pixel: x*0.5+0.5 .. *W ; y flipped (NDC +1 top)
            let mut p = [[0.0f32; 2]; 3];
            let mut z = [0.0f32; 3];
            let mut uv = [[0.0f32; 2]; 3];
            for k in 0..3 {
                p[k][0] = (v[k][0] * 0.5 + 0.5) * w as f32; p[k][1] = (0.5 - v[k][1] * 0.5) * h as f32;
                z[k] = if pos.size >= 3 { (v[k][2] * 0.5 + 0.5).clamp(0.0, 1.0) } else { 0.5 };
                if ATTRS[2].enabled && !ATTRS[2].ptr.is_null() { let tc = read_attr(&ATTRS[2], first as usize + t + k, 2); uv[k] = [tc[0], tc[1]]; }
            }
            let use_tex = TEX_BOUND != 0 && TEX_DATA.is_some() && ATTRS[2].enabled && !ATTRS[2].ptr.is_null();
            let mut col0 = [UNIFORM[0], UNIFORM[1], UNIFORM[2], UNIFORM[3]];
            if col.enabled && !col.ptr.is_null() {
                let c = read_attr(col, first as usize + t, 4);
                col0 = [c[0], c[1], c[2], c[3]];
            }
            let minx = p[0][0].min(p[1][0]).min(p[2][0]).floor().max(0.0) as i32;
            let maxx = p[0][0].max(p[1][0]).max(p[2][0]).ceil().min(w as f32 - 1.0) as i32;
            let miny = p[0][1].min(p[1][1]).min(p[2][1]).floor().max(0.0) as i32;
            let maxy = p[0][1].max(p[1][1]).max(p[2][1]).ceil().min(h as f32 - 1.0) as i32;
            let edge = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0]);
            let area = edge(p[0], p[1], p[2]);
            if area.abs() < 1e-6 { t += 3; continue; }
            let px = [col0[0].clamp(0.0, 1.0) * 255.0, col0[1].clamp(0.0, 1.0) * 255.0, col0[2].clamp(0.0, 1.0) * 255.0, col0[3].clamp(0.0, 1.0) * 255.0];
            let dfn = DEPTH_FUNC;
            // Pixel centres 0.5/1.5/... are never exactly on an edge if we use a tiny epsilon bias
            // toward the triangle interior; top-left fill rule approximation: shift centre by -1/64.
            for y in miny..=maxy {
                for x in minx..=maxx {
                    let c = [x as f32 + 0.5 - 1.0/64.0, y as f32 + 0.5 - 1.0/64.0];
                    let w0 = edge(p[1], p[2], c) / area;
                    let w1 = edge(p[2], p[0], c) / area;
                    let w2 = edge(p[0], p[1], c) / area;
                    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                        let pix = (y as usize) * FB_W + x as usize;
                        let zz = w0 * z[0] + w1 * z[1] + w2 * z[2];
                        let d = depth();
                        let pass = if DEPTH_TEST {
                            let cur = d[pix];
                            match dfn { 0x0200 => zz < cur, 0x0201 => zz <= cur, 0x0202 => zz == cur, 0x0203 => zz > cur, 0x0204 => zz >= cur, 0x0205 => zz != cur, 0x0206 => true, 0x0207 => false, _ => zz <= cur }
                        } else { true };
                        if !pass { continue; }
                        let mut rgba = col0;
                        let uu = w0 * uv[0][0] + w1 * uv[1][0] + w2 * uv[2][0];
                        let vv = w0 * uv[0][1] + w1 * uv[1][1] + w2 * uv[2][1];
                        if use_tex {
                            let t = tex_sample(uu, vv);
                            rgba = [rgba[0] * t[0], rgba[1] * t[1], rgba[2] * t[2], rgba[3] * t[3]];
                        }
                        // Programmable fragment stage: run the fragment body (statements/functions/loops)
                        // with uniforms, varyings (v_*), attributes' interpolated colour/uv and gl_FragCoord;
                        // the result is gl_FragColor (or the first declared varying).
                        if let Some(pr) = &prog_opt {
                            if !pr.fs_body.trim().is_empty() {
                                let uniforms = pr.uniforms.clone();
                                let col_v = [col0[0], col0[1], col0[2], col0[3]];
                                let mut seeds: Vec<(String, Val)> = Vec::new();
                                for (nm, uv4) in uniforms.iter() { seeds.push((nm.clone(), Val::of(*uv4, 4))); }
                                seeds.push((String::from("gl_FragCoord"), Val::of([x as f32, y as f32, 0.0, 1.0], 4)));
                                // interpolated varyings from the vertex stage
                                let mut have_uv = false; let mut have_col = false;
                                for (nm, arr) in varyings.iter() {
                                    let i0 = arr[0].v; let i1 = arr[1].v; let i2 = arr[2].v;
                                    let mut out = [0.0f32; 4];
                                    for c in 0..4 { out[c] = w0 * i0[c] + w1 * i1[c] + w2 * i2[c]; }
                                    seeds.push((nm.clone(), Val::of(out, arr[0].n)));
                                    if nm == "v_uv" { have_uv = true; }
                                    if nm == "v_color" { have_col = true; }
                                }
                                let mut uu2 = uu; let mut vv2 = vv;
                                if have_uv {
                                    for (nm, arr) in varyings.iter() {
                                        if nm == "v_uv" {
                                            let i0 = arr[0].v; let i1 = arr[1].v; let i2 = arr[2].v;
                                            uu2 = w0 * i0[0] + w1 * i1[0] + w2 * i2[0];
                                            vv2 = w0 * i0[1] + w1 * i1[1] + w2 * i2[1];
                                        }
                                    }
                                } else { seeds.push((String::from("v_uv"), Val::of([uu, vv, 0.0, 1.0], 4))); }
                                if !have_col { seeds.push((String::from("v_color"), Val::of(col_v, 4))); }
                                // texture2D default uv uses the interpolated varying in the eval fallback
                                let uu = uu2; let vv = vv2;
                                // attributes are also accessible in the fragment stage in this simple model
                                seeds.push((String::from("a_color"), Val::of(col_v, 4)));
                                seeds.push((String::from("a_texcoord"), Val::of([uu, vv, 0.0, 1.0], 2)));
                                let out = run_stage(pr, &pr.fs_body, seeds);
                                let chosen = out.0.iter().rev().find(|(n, _)| n == "gl_FragColor").or_else(|| out.0.iter().rev().find(|(n, _)| n == "fragColor"));
                                if let Some((_, ov)) = chosen {
                                    rgba = [ov.v[0], ov.v[1], ov.v[2], if ov.n >= 4 { ov.v[3] } else { 1.0 }];
                                                                    }
                            } else if let Some(fe) = &pr.frag {
                                let uniforms = pr.uniforms.clone();
                                let col_v = [col0[0], col0[1], col0[2], col0[3]];
                                let env = |n: &str| -> Option<Val> {
                                    if let Some((_, uv4)) = uniforms.iter().find(|(u, _)| u == n) { return Some(Val::of(*uv4, 4)); }
                                    match n {
                                        "gl_FragCoord" => Some(Val::of([x as f32, y as f32, 0.0, 1.0], 4)),
                                        "v_color" | "color" | "vColor" => Some(Val::of(col_v, 4)),
                                        "v_uv" | "uv" | "vUV" | "texcoord" | "vTexCoord" => Some(Val::of([uu, vv, 0.0, 1.0], 4)),
                                        _ => None,
                                    }
                                };
                                let out = eval(fe, &env);
                                rgba = [out.v[0], out.v[1], out.v[2], if out.n >= 4 { out.v[3] } else { 1.0 }];
                            }
                        }
                        let o = pix * 4;
                        if o + 4 <= f.len() {
                            let (mut sr, mut sg, mut sb, mut sa) = (rgba[0].clamp(0.0,1.0), rgba[1].clamp(0.0,1.0), rgba[2].clamp(0.0,1.0), rgba[3].clamp(0.0,1.0));
                            if BLEND {
                                let (dr, dg, db, da) = (f[o] as f32 / 255.0, f[o+1] as f32 / 255.0, f[o+2] as f32 / 255.0, f[o+3] as f32 / 255.0);
                                // GL blend factors: 0=ZERO, 1=ONE, 0x300=SRC_COLOR, 0x301=ONE_MINUS_SRC_COLOR,
                                // 0x302=SRC_ALPHA, 0x303=ONE_MINUS_SRC_ALPHA, 0x304=DST_ALPHA, 0x305=ONE_MINUS_DST_ALPHA.
                                let fac = |f: u32, cs: f32, cd: f32, as_: f32, ad: f32| match f {
                                    0 => 0.0, 1 => 1.0, 0x0300 => cs, 0x0301 => 1.0 - cs,
                                    0x0302 => as_, 0x0303 => 1.0 - as_, 0x0304 => ad, 0x0305 => 1.0 - ad, _ => 1.0 };
                                let s_mul = fac(BLEND_SRC, sr, dr, sa, da);
                                let d_mul = fac(BLEND_DST, sr, dr, sa, da);
                                sr = sr * s_mul + dr * d_mul; sg = sg * s_mul + dg * d_mul; sb = sb * s_mul + db * d_mul; sa = sa * s_mul + da * d_mul;
                            }
                            if !DEPTH_TEST || DEPTH_MASK { d[pix] = zz; }
                            f[o] = (sr.clamp(0.0,1.0) * 255.0) as u8; f[o+1] = (sg.clamp(0.0,1.0) * 255.0) as u8; f[o+2] = (sb.clamp(0.0,1.0) * 255.0) as u8; f[o+3] = (sa.clamp(0.0,1.0) * 255.0) as u8;
                        }
                    }
                }
            }
            t += 3;
        }
    }
    // ---- minimal GLSL subset: uniform declarations + gl_FragColor / gl_Position expressions ----
    #[derive(Clone, Debug)]
    enum Expr { Num(f32), Ident(String), Swz(Box<Expr>, u8), Field(Box<Expr>, String), Index(Box<Expr>, Box<Expr>), Call(String, Vec<Expr>), Bin(char, Box<Expr>, Box<Expr>), Cmp(&'static str, Box<Expr>, Box<Expr>), Neg(Box<Expr>), Assign(String, Box<Expr>), AssignIdx(String, Box<Expr>, Box<Expr>), AssignField(String, String, Box<Expr>), Mat(Box<[f32; 16]>) }
    #[derive(Clone, Debug)]
    struct GlslFn { name: String, ret: String, params: Vec<(String, String)>, body: String }
    #[derive(Clone)]
    struct GlslProg { funcs: Vec<GlslFn>, fs_body: String, vs_body: String, uniforms: Vec<String> }
    #[derive(Clone, Copy)]
    struct Val { v: [f32; 4], n: u8 } // n = number of meaningful components (1..4)
    impl Val {
        fn s(x: f32) -> Val { Val { v: [x, x, x, x], n: 1 } }
        fn of(v: [f32; 4], n: u8) -> Val { Val { v, n } }
    }
    #[derive(Clone)]
    struct Shader { id: u32, ty: u32, src: String, compiled: bool }
    #[derive(Clone)]
    struct Prog {
        id: u32, vs: u32, fs: u32, linked: bool,
        uniforms: Vec<(String, [f32; 4])>,
        mats: Vec<(String, [f32; 16])>,
        samplers: Vec<String>,
        sampler_arrays: Vec<(String, usize)>,
        uniform_arrays: Vec<(String, Vec<Val>)>,
        attribs: Vec<(String, u32)>,
        frag: Option<Expr>, pos: Option<Expr>,
        vs_body: String, fs_body: String,
        funcs: Vec<GlslFn>,
    }
    static mut STRUCT_DEFS: Option<Vec<(String, Vec<(String, String)>)>> = None;
    fn struct_defs() -> &'static mut Vec<(String, Vec<(String, String)>)> { unsafe { if STRUCT_DEFS.is_none() { STRUCT_DEFS = Some(Vec::new()); } let p = &raw mut STRUCT_DEFS; (&mut *p).as_mut().unwrap() } }
    /// Parse `struct Name { type field; type field; };` definitions from a shader source.
    fn scan_structs(src: &str) {
        let b = src.as_bytes();
        let mut i = 0;
        while let Some(pos) = src[i..].find("struct ") {
            let start = i + pos + 7;
            let mut j = start;
            while j < b.len() && is_ident(b[j]) { j += 1; }
            let name = src[start..j].trim().to_string();
            let k = skip_ws(b, j);
            if k < b.len() && b[k] == b'{' {
                let mut depth = 1; let mut m = k + 1;
                while m < b.len() && depth > 0 { if b[m] == b'{' { depth += 1; } else if b[m] == b'}' { depth -= 1; } m += 1; }
                let body = &src[k+1..m.saturating_sub(1)];
                let mut fields = Vec::new();
                for decl in body.split(';') {
                    let toks: Vec<&str> = decl.split_whitespace().collect();
                    if toks.len() >= 2 { fields.push((toks[..toks.len()-1].join(" "), toks[toks.len()-1].to_string())); }
                }
                if !struct_defs().iter().any(|(n, _)| *n == name) { struct_defs().push((name, fields)); }
                i = m;
                continue;
            }
            i = start;
        }
    }
    static mut SHADERS: Option<Vec<Shader>> = None;
    static mut PROGS: Option<Vec<Prog>> = None;
    static mut CUR_PROG: u32 = 0;
    fn shaders() -> &'static mut Vec<Shader> { unsafe { if SHADERS.is_none() { SHADERS = Some(Vec::new()); } let p = &raw mut SHADERS; (&mut *p).as_mut().unwrap() } }
    fn progs() -> &'static mut Vec<Prog> { unsafe { if PROGS.is_none() { PROGS = Some(Vec::new()); } let p = &raw mut PROGS; (&mut *p).as_mut().unwrap() } }

    fn strip_comments(src: &str) -> String {
        let b = src.as_bytes(); let mut out = String::new(); let mut i = 0;
        while i < b.len() {
            if i + 1 < b.len() && b[i] == b'/' && b[i+1] == b'/' { while i < b.len() && b[i] != b'\n' { i += 1; } }
            else if i + 1 < b.len() && b[i] == b'/' && b[i+1] == b'*' { i += 2; while i + 1 < b.len() && !(b[i] == b'*' && b[i+1] == b'/') { i += 1; } i += 2; }
            else { out.push(b[i] as char); i += 1; }
        }
        out
    }
    fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }
    /// Parse an expression starting at byte `i`; returns (expr, next index).
    fn parse_expr(src: &[u8], i: usize) -> Option<(Expr, usize)> {
        let (mut lhs, mut j) = parse_or(src, i)?;
        loop {
            let k = skip_ws(src, j);
            if k + 1 < src.len() && ((src[k] == b'&' && src[k+1] == b'&') || (src[k] == b'|' && src[k+1] == b'|')) {
                let op: &'static str = if src[k] == b'&' { "&&" } else { "||" };
                let (rhs, m) = parse_or(src, k + 2)?;
                lhs = Expr::Cmp(op, Box::new(lhs), Box::new(rhs)); j = m;
            } else { return Some((lhs, j)); }
        }
    }
    fn parse_or(src: &[u8], i: usize) -> Option<(Expr, usize)> {
        let (mut lhs, mut j) = parse_add(src, i)?;
        loop {
            let k = skip_ws(src, j);
            if k >= src.len() { return Some((lhs, j)); }
            // comparison operators: < <= > >= == != (return 1.0/0.0)
            let (op, len): (&str, usize) = if k + 1 < src.len() && src[k] == b'<' && src[k+1] == b'=' { ("<=", 2) }
                else if k + 1 < src.len() && src[k] == b'>' && src[k+1] == b'=' { (">=", 2) }
                else if k + 1 < src.len() && src[k] == b'=' && src[k+1] == b'=' { ("==", 2) }
                else if k + 1 < src.len() && src[k] == b'!' && src[k+1] == b'=' { ("!=", 2) }
                else if src[k] == b'<' { ("<", 1) }
                else if src[k] == b'>' { (">", 1) }
                else { return Some((lhs, j)); };
            let (rhs, m) = parse_add(src, k + len)?;
            lhs = Expr::Cmp(op, Box::new(lhs), Box::new(rhs)); j = m;
        }
    }
    fn parse_add(src: &[u8], mut i: usize) -> Option<(Expr, usize)> {
        i = skip_ws(src, i);
        let (mut lhs, mut j) = parse_term(src, i)?;
        loop {
            j = skip_ws(src, j);
            if j < src.len() && (src[j] == b'+' || src[j] == b'-') {
                let op = src[j] as char;
                let (rhs, k) = parse_term(src, j + 1)?;
                lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs)); j = k;
            } else { return Some((lhs, j)); }
        }
    }
    fn parse_assign(src: &[u8], i: usize) -> Option<(Expr, usize)> {
        let i = skip_ws(src, i);
        // `name = expr`, `name[expr] = expr`, `name.field = expr`, or compound forms.
        let mut j = i;
        if j < src.len() && (src[j].is_ascii_alphabetic() || src[j] == b'_') {
            while j < src.len() && is_ident(src[j]) { j += 1; }
            let name = core::str::from_utf8(&src[i..j]).ok()?.to_string();
            let mut k = skip_ws(src, j);
            // index / field suffix
            let mut idx: Option<Expr> = None;
            let mut field: Option<String> = None;
            if k < src.len() && src[k] == b'[' {
                let mut m = k + 1; let mut depth = 1;
                while m < src.len() && depth > 0 { if src[m] == b'[' { depth += 1; } else if src[m] == b']' { depth -= 1; } m += 1; }
                let inner = core::str::from_utf8(&src[k+1..m.saturating_sub(1)]).unwrap_or("");
                idx = parse_expr(inner.as_bytes(), 0).map(|(e, _)| e);
                k = skip_ws(src, m);
                // optional field after index: arr[i].x
                if k < src.len() && src[k] == b'.' { let mut m2 = k + 1; while m2 < src.len() && is_ident(src[m2]) { m2 += 1; } field = Some(core::str::from_utf8(&src[k+1..m2]).unwrap_or("").to_string()); k = skip_ws(src, m2); }
            } else if k < src.len() && src[k] == b'.' {
                let mut m2 = k + 1; while m2 < src.len() && is_ident(src[m2]) { m2 += 1; }
                field = Some(core::str::from_utf8(&src[k+1..m2]).unwrap_or("").to_string()); k = skip_ws(src, m2);
            }
            let (op, rhs_at): (Option<char>, usize) = if k < src.len() && src[k] == b'=' && (k + 1 >= src.len() || src[k+1] != b'=') { (None, k + 1) }
                else if k + 1 < src.len() && (src[k] == b'+' || src[k] == b'-' || src[k] == b'*' || src[k] == b'/') && src[k+1] == b'=' { (Some(src[k] as char), k + 2) }
                else { (None, usize::MAX) };
            if rhs_at != usize::MAX {
                let (e, m) = parse_expr(src, rhs_at)?;
                let rhs = match op { Some(o) => { let cur = Expr::Ident(name.clone()); Box::new(Expr::Bin(o, Box::new(cur), Box::new(e))) } None => Box::new(e) };
                if let Some(ix) = idx { return Some((Expr::AssignIdx(name, Box::new(ix), rhs), m)); }
                if let Some(f) = field { return Some((Expr::AssignField(name, f, rhs), m)); }
                return Some((Expr::Assign(name, rhs), m));
            }
        }
        parse_expr(src, i)
    }
    fn skip_ws(src: &[u8], mut i: usize) -> usize { while i < src.len() && (src[i] == b' ' || src[i] == b'\t' || src[i] == b'\n' || src[i] == b'\r') { i += 1; } i }
    fn parse_term(src: &[u8], mut i: usize) -> Option<(Expr, usize)> {
        let (mut lhs, mut j) = parse_factor(src, i)?;
        loop {
            j = skip_ws(src, j);
            if j < src.len() && (src[j] == b'*' || src[j] == b'/') {
                let op = src[j] as char;
                let (rhs, k) = parse_factor(src, j + 1)?;
                lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs)); j = k;
            } else { return Some((lhs, j)); }
        }
    }
    fn parse_factor(src: &[u8], i: usize) -> Option<(Expr, usize)> {
        let i = skip_ws(src, i);
        if i >= src.len() { return None; }
        let c = src[i];
        if c == b'-' { let (e, j) = parse_factor(src, i + 1)?; return Some((Expr::Neg(Box::new(e)), j)); }
        if c == b'+' { return parse_factor(src, i + 1); }
        if c == b'(' { let (e, j) = parse_expr(src, i + 1)?; let j = skip_ws(src, j); if j < src.len() && src[j] == b')' { return Some((e, j + 1)); } return None; }
        if c.is_ascii_digit() || c == b'.' {
            let mut j = i; while j < src.len() && (src[j].is_ascii_digit() || src[j] == b'.') { j += 1; }
            let v: f32 = core::str::from_utf8(&src[i..j]).ok()?.parse().ok()?;
            return Some((Expr::Num(v), j));
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let mut j = i; while j < src.len() && is_ident(src[j]) { j += 1; }
            let name = core::str::from_utf8(&src[i..j]).ok()?.to_string();
            let mut k = skip_ws(src, j);
            if k < src.len() && src[k] == b'(' {
                let mut args = Vec::new(); let mut p = k + 1;
                loop {
                    p = skip_ws(src, p);
                    if p < src.len() && src[p] == b')' { p += 1; break; }
                    let (a, q) = parse_expr(src, p)?; args.push(a); p = skip_ws(src, q);
                    if p < src.len() && src[p] == b',' { p += 1; continue; }
                    if p < src.len() && src[p] == b')' { p += 1; break; }
                    return None;
                }
                return Some((Expr::Call(name, args), p));
            }
            let mut e = Expr::Ident(name);
            // postfix: `.field`/`.swizzle` and `[index]` (one or more, left to right)
            loop {
                let k2 = skip_ws(src, k);
                if k2 < src.len() && src[k2] == b'.' && k2 + 1 < src.len() && is_ident(src[k2+1]) {
                    let mut m = k2 + 1; while m < src.len() && is_ident(src[m]) { m += 1; }
                    let nm = core::str::from_utf8(&src[k2+1..m]).unwrap_or("").to_string();
                    e = Expr::Field(Box::new(e), nm); k = m;
                } else if k2 < src.len() && src[k2] == b'[' {
                    let mut m = k2 + 1; let mut depth = 1;
                    while m < src.len() && depth > 0 { if src[m] == b'[' { depth += 1; } else if src[m] == b']' { depth -= 1; } m += 1; }
                    let inner = core::str::from_utf8(&src[k2+1..m.saturating_sub(1)]).unwrap_or("");
                    let (ix, _) = parse_expr(inner.as_bytes(), 0)?;
                    e = Expr::Index(Box::new(e), Box::new(ix)); k = m;
                } else { break; }
            }
            return Some((e, k));
        }
        None
    }
    /// Find `lhs_name = <expr>` (first assignment) inside the shader source.
    fn find_assign(src: &str, name: &str) -> Option<Expr> {
        let bytes = src.as_bytes();
        let mut i = 0;
        while let Some(pos) = src[i..].find(name) {
            let start = i + pos;
            let mut j = start + name.len();
            j = skip_ws(bytes, j);
            // skip array suffix [0]
            if j < bytes.len() && bytes[j] == b'[' { while j < bytes.len() && bytes[j] != b']' { j += 1; } j = skip_ws(bytes, j + 1); }
            if j < bytes.len() && bytes[j] == b'=' && (j + 1 >= bytes.len() || bytes[j+1] != b'=') {
                if let Some((e, _)) = parse_expr(bytes, j + 1) { return Some(e); }
            }
            i = start + name.len();
        }
        None
    }
    fn collect_uniforms(src: &str) -> Vec<(String, [f32; 4])> {
        let mut out = Vec::new();
        for line in src.split(|c| c == ';' || c == '\n') {
            let l = line.trim();
            if !l.starts_with("uniform") { continue; }
            let toks: Vec<&str> = l.split_whitespace().collect();
            if toks.len() >= 3 {
                let ty = toks[1];
                if ty == "sampler2D" || ty == "samplerCube" || ty == "samplerExternalOES" { continue; }
                let name = toks[toks.len()-1].trim_matches(|c| c == ';' || c == ' ').trim_end_matches("[0]").to_string();
                if name.is_empty() { continue; }
                // flatten any comma-separated declarations
                let init = [0.0f32, 0.0, 0.0, 1.0];
                out.push((name, init));
            }
        }
        out
    }
    fn eval(e: &Expr, env: &dyn Fn(&str) -> Option<Val>) -> Val {
        match e {
            Expr::Num(x) => Val::s(*x),
            Expr::Ident(n) => env(n).unwrap_or(Val::s(0.0)),
            Expr::Swz(inner, code) => {
                let c = *code; let cnt = (c >> 6) as u8; let mask = c & 0x3f;
                let v = eval(inner, env); let mut out = [0.0f32; 4];
                for k in 0..cnt.min(4) as usize { let idx = ((mask >> (2 * k)) & 3) as usize; out[k] = if idx < v.n as usize || true { v.v[idx] } else { 0.0 }; }
                Val::of(out, cnt.max(1))
            }
            Expr::Call(name, args) => {
                if name == "texture2D" || name == "texture" {
                    let uv = args.get(1).map(|a| eval(a, env)).unwrap_or(Val::s(0.0));
                    let t = tex_sample(uv.v[0], uv.v[1]);
                    return Val::of(t, 4);
                }
                let comps: usize = match name.as_str() { "vec2"|"ivec2"|"bvec2" => 2, "vec3"|"ivec3"|"bvec3" => 3, "vec4"|"ivec4"|"bvec4" => 4, _ => 0 };
                if comps > 0 {
                    let mut out = [0.0f32; 4]; let mut k = 0usize;
                    for a in args { let v = eval(a, env); for c in 0..v.n as usize { if k < comps && k < 4 { out[k] = v.v[c]; } k += 1; } }
                    return Val::of(out, comps as u8);
                }
                if name == "abs" { let a = args.get(0).map(|a| eval(a, env)).unwrap_or(Val::s(0.0)); return Val::of([a.v[0].abs(), a.v[1].abs(), a.v[2].abs(), a.v[3].abs()], a.n); }
                if name == "clamp" { let a = args.get(0).map(|a| eval(a, env)).unwrap_or(Val::s(0.0)); let lo = args.get(1).map(|a| eval(a, env)).unwrap_or(Val::s(0.0)); let hi = args.get(2).map(|a| eval(a, env)).unwrap_or(Val::s(1.0)); return Val::of([a.v[0].clamp(lo.v[0], hi.v[0]), a.v[1].clamp(lo.v[1], hi.v[1]), a.v[2].clamp(lo.v[2], hi.v[2]), a.v[3].clamp(lo.v[3], hi.v[3])], a.n); }
                // unknown function: first arg or zero
                args.get(0).map(|a| eval(a, env)).unwrap_or(Val::s(0.0))
            }
            Expr::Neg(a) => { let v = eval(a, env); Val::of([-v.v[0], -v.v[1], -v.v[2], -v.v[3]], v.n) }
            Expr::Cmp(op, l, r) => { let a = eval(l, env); let b = eval(r, env); let x = a.v[0]; let y = b.v[0]; let t = match *op { "<" => x < y, "<=" => x <= y, ">" => x > y, ">=" => x >= y, "==" => x == y, "!=" => x != y, "&&" => x != 0.0 && y != 0.0, _ => x != 0.0 || y != 0.0 }; Val::s(if t { 1.0 } else { 0.0 }) }
            Expr::Assign(name, e) => { let v = eval(e, env); let _ = name; v }
            Expr::Mat(m) => Val::of([m[0], m[1], m[2], m[3]], 4),
            Expr::AssignIdx(name, i, e) => { let _ = (name, eval(i, env)); eval(e, env) }
            Expr::AssignField(name, f, e) => { let _ = (name, f); eval(e, env) }
            Expr::Field(inner, f) => { let v = eval(inner, env); let mut out = [0.0f32; 4]; let mut cnt = 0u8; for (k, ch) in f.chars().enumerate() { let i = match ch { 'x'|'r' => 0, 'y'|'g' => 1, 'z'|'b' => 2, _ => 3 }; if k < 4 && f.len() <= 4 && f.chars().all(|c| b"xyzwrgba".contains(&(c as u8))) { out[k] = v.v[i]; cnt += 1; } } if cnt > 0 { Val::of(out, cnt) } else { v } }
            Expr::Index(inner, i) => { let v = eval(inner, env); let idx = eval(i, env).v[0].max(0.0) as usize; Val::of([v.v[idx & 3], 0.0, 0.0, 0.0], 1) }
            Expr::Bin(op, l, r) => {
                let a = eval(l, env); let b = eval(r, env);
                let n = a.n.max(b.n);
                // matrix * vector: `a` is a 4x4 stored in [16] (n=16) — handled through the Mat variant below
                let f = |x: f32, y: f32| match op { '+' => x + y, '-' => x - y, '*' => x * y, _ => if y != 0.0 { x / y } else { 0.0 } };
                Val::of([f(a.v[0], b.v[0]), f(a.v[1], b.v[1]), f(a.v[2], b.v[2]), f(a.v[3], b.v[3])], n)
            }
        }
    }


    // ---- statement interpreter: multi-statement shader bodies with local vars, if/else, for/while, user functions ----
    #[derive(Clone, Debug)]
    enum Stmt { Decl(String, Option<Expr>), DeclArr(String, i32, Option<Expr>), DeclStruct(String, String), Expr(Expr), If(Expr, Vec<Stmt>, Vec<Stmt>), For(Option<Expr>, Option<Expr>, Option<Expr>, Vec<Stmt>), While(Expr, Vec<Stmt>), Return(Option<Expr>), Break, Continue }
    struct Interp<'a> {
        funcs: &'a [GlslFn],
        mats: &'a [(String, [f32; 16])],
        vars: Vec<(String, Val)>,
        arrs: Vec<(String, Vec<Val>)>,
        structs: Vec<(String, Vec<(String, Val)>)>,
        uniforms: &'a [(String, [f32; 4])],
        samplers: &'a [String],
        tmats: Vec<(String, [f32; 16])>,
        depth: usize,
        break_flag: bool, continue_flag: bool, return_flag: bool, ret_val: Option<Val>,
    }
    impl<'a> Interp<'a> {
        /// Evaluate an array constructor expression `vec4[N](a, b, c)` or `T[N](...)` to its elements.
        fn eval_array(&mut self, e: &Expr) -> Option<(usize, Vec<Val>)> {
            if let Expr::Call(name, args) = e {
                if let Some(bracket) = name.find('[') {
                    let n: usize = name[bracket+1..].trim_end_matches(']').parse().ok()?;
                    let mut vals: Vec<Val> = args.iter().map(|a| self.eval_expr(a)).collect();
                    while vals.len() < n { vals.push(Val::s(0.0)); }
                    vals.truncate(n);
                    return Some((n, vals));
                }
            }
            None
        }
        fn get(&self, n: &str) -> Option<Val> {
            if let Some((_, v)) = self.vars.iter().rev().find(|(k, _)| k == n) { return Some(*v); }
            None
        }
        fn set(&mut self, n: &str, v: Val) { if let Some((_, slot)) = self.vars.iter_mut().rev().find(|(k, _)| k == n) { *slot = v; } else { self.vars.push((n.to_string(), v)); } }
        fn eval_expr(&mut self, e: &Expr) -> Val {
            // Assign needs mutation, so intercept it here (eval() is pure for sub-expressions).
            if let Expr::Assign(name, rhs) = e {
                // `mat4 M = A * B;` / `M = A * B;` keeps the 4x4 product as a temp matrix so a
                // following `M * vec4` works (the value returned is still the product's column 0).
                let is_mat_rhs = matches!(rhs.as_ref(), Expr::Bin('*', _, _)) && self.get(name).is_none() && !self.vars.iter().any(|(k, _)| k == name) && {
                    let both_mat = |e: &Expr| matches!(e, Expr::Mat(_)) || matches!(e, Expr::Ident(n) if self.mats.iter().any(|(m, _)| m == n) || self.tmats.iter().any(|(m, _)| m == n));
                    match rhs.as_ref() { Expr::Bin('*', a, b) => both_mat(a) && both_mat(b), _ => false }
                };
                if is_mat_rhs {
                    let mat_val = |e: &Expr| -> Option<[f32; 16]> {
                        match e {
                            Expr::Mat(m) => Some(**m),
                            Expr::Ident(n) => self.mats.iter().find(|(m, _)| m == n).map(|(_, v)| *v).or_else(|| self.tmats.iter().find(|(m, _)| m == n).map(|(_, v)| *v)),
                            _ => None,
                        }
                    };
                    if let Expr::Bin(_, a, b) = rhs.as_ref() {
                        if let (Some(ma), Some(mb)) = (mat_val(a), mat_val(b)) {
                            let mut out = [0.0f32; 16];
                            // column-major (GL layout): C[col*4+row] = sum_k A[k*4+row] * B[col*4+k]
                            for row in 0..4 { for col in 0..4 { let mut s = 0.0f32; for k in 0..4 { s += ma[k*4+row] * mb[col*4+k]; } out[col*4+row] = s; } }
                            if let Some((_, slot)) = self.tmats.iter_mut().find(|(m, _)| m == name) { *slot = out; }
                            else { self.tmats.push((name.clone(), out)); }
                            return Val::of([out[0], out[1], out[2], out[3]], 4);
                        }
                    }
                }
                let v = self.eval_expr(rhs);
                self.set(name, v);
                return v;
            }
            if let Expr::AssignIdx(name, idx, rhs) = e {
                let i = self.eval_expr(idx).v[0].max(0.0) as usize;
                let v = self.eval_expr(rhs);
                if let Some((_, a)) = self.arrs.iter_mut().rev().find(|(k, _)| k == name) {
                    if i < a.len() { a[i] = v; }
                }
                // GLSL array assignment expressions are void; returning the value is convenient.
                return v;
            }
            if let Expr::AssignField(name, field, rhs) = e {
                let v = self.eval_expr(rhs);
                let mut hit = false;
                if let Some((_, f)) = self.structs.iter_mut().rev().find(|(k, _)| k == name) {
                    if let Some((_, slot)) = f.iter_mut().find(|(fnm, _)| fnm == field) { *slot = v; hit = true; }
                }
                
                return v;
            }
            if let Expr::Field(inner, field) = e {
                // struct field access: ident.field ; swizzle on vectors
                if let Expr::Ident(n) = inner.as_ref() {
                    if let Some((_, f)) = self.structs.iter().rev().find(|(k, _)| k == n) {
                        if let Some((_, v)) = f.iter().find(|(fnm, _)| fnm == field) {
                            
                            return *v;
                        }
                    }
                    
                }
                // vector swizzle
                let v = self.eval_expr(inner);
                if field.chars().all(|c| b"xyzwrgba".contains(&(c as u8))) && field.len() <= 4 {
                    let mut out = [0.0f32; 4]; let mut cnt = 0u8;
                    for (k, ch) in field.chars().enumerate() { let i = match ch { 'x'|'r' => 0, 'y'|'g' => 1, 'z'|'b' => 2, _ => 3 }; if k < 4 { out[k] = v.v[i]; } cnt += 1; }
                    
                    return Val::of(out, cnt.max(1));
                }
                return v;
            }
            if let Expr::Index(inner, idx) = e {
                let i = self.eval_expr(idx).v[0].max(0.0) as usize;
                if let Expr::Ident(n) = inner.as_ref() {
                    if let Some((_, a)) = self.arrs.iter().rev().find(|(k, _)| k == n) { return a.get(i).copied().unwrap_or(Val::s(0.0)); }
                }
                let v = self.eval_expr(inner); return Val::of([v.v[i & 3], 0.0, 0.0, 0.0], 1);
            }
            // Function calls to user functions need &mut self; handle Call/Ident directly below.
            match e {
                Expr::Bin(op, l, r) if *op == '*' => {
                    // Resolve a mat4 expression: a mat4 uniform, a temp matrix, or a literal Expr::Mat.
                    let find_mat = |this: &Self, e: &Expr| -> Option<[f32; 16]> {
                        match e {
                            Expr::Mat(m) => Some(**m),
                            Expr::Ident(n) => this.mats.iter().find(|(m, _)| m == n).map(|(_, v)| *v)
                                .or_else(|| this.tmats.iter().find(|(m, _)| m == n).map(|(_, v)| *v)),
                            _ => None,
                        }
                    };
                    // mat4 * mat4 → 4x4 product, stashed in tmats["__mm<k>"] and returned as column 0
                    if let (Some(a), Some(b)) = (find_mat(self, l), find_mat(self, r)) {
                        let mut out = [0.0f32; 16];
                        // column-major (GL layout): C[col*4+row] = sum_k A[k*4+row] * B[col*4+k]
                        for row in 0..4 { for col in 0..4 { let mut s = 0.0f32; for k in 0..4 { s += a[k*4+row] * b[col*4+k]; } out[col*4+row] = s; } }
                        let key = format!("__mm{}", self.tmats.len());
                        self.tmats.push((key, out));
                        return Val::of([out[0], out[1], out[2], out[3]], 4);
                    }
                    // matrix * vector / vector * matrix (declared mat4 uniform or temp matrix)
                    let mat_side = match (l.as_ref(), r.as_ref()) {
                        (Expr::Ident(n), _) => find_mat(self, l).map(|v| (v, true)),
                        (_, Expr::Ident(n)) => find_mat(self, r).map(|v| (v, false)),
                        _ => None,
                    };
                    if let Some((m, is_left)) = mat_side {
                        let vec = if is_left { self.eval_expr(r) } else { self.eval_expr(l) };
                        let x = [vec.v[0], vec.v[1], vec.v[2], if vec.n >= 4 { vec.v[3] } else { 1.0 }];
                        let mut out = [0.0f32; 4];
                        for row in 0..4 {
                            // column-major mat4: out[r] = sum_c M[c*4+r] * x[c]
                            let rowmajor = |r: usize| m[r*4]*x[0] + m[r*4+1]*x[1] + m[r*4+2]*x[2] + m[r*4+3]*x[3];
                            let colmajor = |r: usize| m[0*4+r]*x[0] + m[1*4+r]*x[1] + m[2*4+r]*x[2] + m[3*4+r]*x[3];
                            out[row] = if is_left { colmajor(row) } else { rowmajor(row) };
                        }
                        return Val::of(out, 4);
                    }
                    let a = self.eval_expr(l); let b = self.eval_expr(r); let n = a.n.max(b.n);
                    Val::of([a.v[0]*b.v[0], a.v[1]*b.v[1], a.v[2]*b.v[2], a.v[3]*b.v[3]], n)
                }
                Expr::Bin(op, l, r) => {
                    let a = self.eval_expr(l); let b = self.eval_expr(r); let n = a.n.max(b.n);
                    let f = |x: f32, y: f32| match op { '+' => x + y, '-' => x - y, '*' => x * y, _ => if y != 0.0 { x / y } else { 0.0 } };
                    Val::of([f(a.v[0], b.v[0]), f(a.v[1], b.v[1]), f(a.v[2], b.v[2]), f(a.v[3], b.v[3])], n)
                }
                Expr::Neg(a) => { let v = self.eval_expr(a); Val::of([-v.v[0], -v.v[1], -v.v[2], -v.v[3]], v.n) }
                Expr::Cmp(op, l, r) => { let a = self.eval_expr(l); let b = self.eval_expr(r); let x = a.v[0]; let y = b.v[0]; let t = match *op { "<" => x < y, "<=" => x <= y, ">" => x > y, ">=" => x >= y, "==" => x == y, "!=" => x != y, "&&" => x != 0.0 && y != 0.0, _ => x != 0.0 || y != 0.0 }; Val::s(if t { 1.0 } else { 0.0 }) }
                Expr::Swz(inner, code) => { let v = self.eval_expr(inner); let c = *code; let cnt = (c >> 6) as u8; let mask = c & 0x3f; let mut out = [0.0f32; 4]; for k in 0..cnt.min(4) as usize { out[k] = v.v[((mask >> (2 * k)) & 3) as usize]; } Val::of(out, cnt.max(1)) }
                Expr::Ident(n) => self.get(n).unwrap_or(Val::s(0.0)),
                Expr::Num(x) => Val::s(*x),
                Expr::Call(name, args) => {
                    if let Some(f) = self.funcs.iter().find(|f| &f.name == name).cloned() {
                        let mut vals: Vec<Val> = args.iter().map(|a| self.eval_expr(a)).collect();
                        let mut child = Interp { funcs: self.funcs, mats: self.mats, vars: Vec::new(), arrs: Vec::new(), structs: Vec::new(), uniforms: self.uniforms, samplers: self.samplers, tmats: Vec::new(), depth: self.depth + 1, break_flag: false, continue_flag: false, return_flag: false, ret_val: None };
                        for (i, (pname, _pty)) in f.params.iter().enumerate() { let v = vals.get(i).copied().unwrap_or(Val::s(0.0)); child.vars.push((pname.clone(), v)); }
                        let stmts = parse_stmts(&f.body);
                        child.exec(&stmts);
                        let out = child.ret_val.unwrap_or(Val::s(0.0));
                        return out;
                    }
                    // texture2D(sampler_unit, uv): sampler argument is an identifier declared as a
                    // sampler uniform; its uniform value (set with glUniform1i) selects the texture unit.
                    if name == "texture2D" || name == "texture" {
                        let unit = match args.get(0) {
                            Some(Expr::Ident(sn)) => {
                                let sn = sn.clone();
                                // glUniform1i(sampler_loc, unit) stores the raw unit number in the sampler's
                                // uniform slot; fall back to 100+idx (old convention) if unset.
                                let u = self.get(&sn).map(|v| v.v[0] as usize).unwrap_or(100);
                                if u >= 100 { let idx = self.samplers.iter().position(|s| *s == sn).unwrap_or(0); idx } else { u.min(3) }
                            }
                            Some(Expr::Index(inner, idx)) => {
                                let k = self.eval_expr(idx).v[0].max(0.0) as usize;
                                if let Expr::Ident(sn) = inner.as_ref() {
                                    let key = format!("{}[{}]", sn, k);
                                    self.uniforms.iter().find(|(u, _)| *u == key).map(|(_, v)| v[0].max(0.0) as usize).unwrap_or(0).min(3)
                                } else { 0 }
                            }
                            _ => 0,
                        };
                        let uv = args.get(1).map(|a| self.eval_expr(a)).unwrap_or(Val::s(0.0));
                        let t = tex_sample_unit(unit, uv.v[0], uv.v[1]);
                        return Val::of(t, 4);
                    }
                    // Built-in constructors and math functions are evaluated from the already
                    // self.eval_expr'd argument values (the pure `eval` cannot see struct fields /
                    // array elements / locals that live in the Interp state).
                    let vals: Vec<Val> = args.iter().map(|a| self.eval_expr(a)).collect();
                    let comps: usize = match name.as_str() { "vec2"|"ivec2"|"bvec2" => 2, "vec3"|"ivec3"|"bvec3" => 3, "vec4"|"ivec4"|"bvec4" => 4, _ => 0 };
                    if comps > 0 {
                        let mut out = [0.0f32; 4]; let mut k = 0usize;
                        for v in vals.iter() { for c in 0..v.n as usize { if k < comps && k < 4 { out[k] = v.v[c]; } k += 1; } }
                        // vecN(scalar) splat: a single 1-component arg fills all components
                        if vals.len() == 1 && vals[0].n == 1 { for c in 0..comps { out[c] = vals[0].v[0]; } }
                        return Val::of(out, comps as u8);
                    }
                    if name == "abs" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].abs(), a.v[1].abs(), a.v[2].abs(), a.v[3].abs()], a.n); }
                    if name == "clamp" {
                        let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let lo = vals.get(1).copied().unwrap_or(Val::s(0.0)); let hi = vals.get(2).copied().unwrap_or(Val::s(1.0));
                        return Val::of([a.v[0].clamp(lo.v[0], hi.v[0]), a.v[1].clamp(lo.v[1], hi.v[1]), a.v[2].clamp(lo.v[2], hi.v[2]), a.v[3].clamp(lo.v[3], hi.v[3])], a.n);
                    }
                    if name == "mix" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let b = vals.get(1).copied().unwrap_or(Val::s(0.0)); let t = vals.get(2).map(|v| v.v[0]).unwrap_or(0.0); return Val::of([a.v[0]*(1.0-t)+b.v[0]*t, a.v[1]*(1.0-t)+b.v[1]*t, a.v[2]*(1.0-t)+b.v[2]*t, a.v[3]*(1.0-t)+b.v[3]*t], a.n); }
                    if name == "dot" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let b = vals.get(1).copied().unwrap_or(Val::s(0.0)); return Val::s((0..a.n.min(b.n) as usize).map(|i| a.v[i]*b.v[i]).sum()); }
                    if name == "sqrt" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].max(0.0).sqrt(), a.v[1].max(0.0).sqrt(), a.v[2].max(0.0).sqrt(), a.v[3].max(0.0).sqrt()], a.n); }
                    if name == "sin" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].sin(), a.v[1].sin(), a.v[2].sin(), a.v[3].sin()], a.n); }
                    if name == "cos" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].cos(), a.v[1].cos(), a.v[2].cos(), a.v[3].cos()], a.n); }
                    if name == "floor" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].floor(), a.v[1].floor(), a.v[2].floor(), a.v[3].floor()], a.n); }
                    if name == "fract" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].fract(), a.v[1].fract(), a.v[2].fract(), a.v[3].fract()], a.n); }
                    if name == "mod" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let b = vals.get(1).copied().unwrap_or(Val::s(1.0)); let f = |x: f32, y: f32| if y != 0.0 { x - y * (x / y).floor() } else { 0.0 }; return Val::of([f(a.v[0], b.v[0]), f(a.v[1], b.v[1]), f(a.v[2], b.v[2]), f(a.v[3], b.v[3])], a.n); }
                    if name == "min" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let b = vals.get(1).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].min(b.v[0]), a.v[1].min(b.v[1]), a.v[2].min(b.v[2]), a.v[3].min(b.v[3])], a.n); }
                    if name == "max" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let b = vals.get(1).copied().unwrap_or(Val::s(0.0)); return Val::of([a.v[0].max(b.v[0]), a.v[1].max(b.v[1]), a.v[2].max(b.v[2]), a.v[3].max(b.v[3])], a.n); }
                    if name == "pow" { let a = vals.get(0).copied().unwrap_or(Val::s(1.0)); let b = vals.get(1).copied().unwrap_or(Val::s(1.0)); return Val::of([a.v[0].powf(b.v[0]), a.v[1].powf(b.v[1]), a.v[2].powf(b.v[2]), a.v[3].powf(b.v[3])], a.n); }
                    if name == "length" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let s: f32 = (0..a.n as usize).map(|i| a.v[i]*a.v[i]).sum(); return Val::s(s.sqrt()); }
                    if name == "normalize" { let a = vals.get(0).copied().unwrap_or(Val::s(0.0)); let s: f32 = (0..a.n as usize).map(|i| a.v[i]*a.v[i]).sum::<f32>().sqrt(); let inv = if s > 0.0 { 1.0/s } else { 0.0 }; return Val::of([a.v[0]*inv, a.v[1]*inv, a.v[2]*inv, a.v[3]*inv], a.n); }
                    vals.get(0).copied().unwrap_or(Val::s(0.0))
                }
                _ => { let env = |n: &str| self.get(n); eval(e, &env) }
            }
        }
        fn exec(&mut self, stmts: &[Stmt]) {
            for st in stmts {
                if self.return_flag || self.break_flag || self.continue_flag { break; }
                match st {
                    Stmt::Decl(n, init) => {
                        // `mat4 m = A * B;` : evaluate the product and keep it as a temp matrix so a
                        // following `m * vec4(...)` works.
                        let mut handled = false;
                        if let Some(Expr::Bin('*', a, b)) = init.as_ref() {
                            let mat_val = |this: &Self, e: &Expr| -> Option<[f32; 16]> {
                                match e {
                                    Expr::Mat(m) => Some(**m),
                                    Expr::Ident(nm) => this.mats.iter().find(|(m, _)| m == nm).map(|(_, v)| *v)
                                        .or_else(|| this.tmats.iter().find(|(m, _)| m == nm).map(|(_, v)| *v)),
                                    _ => None,
                                }
                            };
                            if let (Some(ma), Some(mb)) = (mat_val(self, a), mat_val(self, b)) {
                                let mut out = [0.0f32; 16];
                                // column-major (GL layout): C[col*4+row] = sum_k A[k*4+row] * B[col*4+k]
                                for row in 0..4 { for col in 0..4 { let mut s = 0.0f32; for k in 0..4 { s += ma[k*4+row] * mb[col*4+k]; } out[col*4+row] = s; } }
                                if let Some((_, slot)) = self.tmats.iter_mut().find(|(m, _)| m == n) { *slot = out; }
                                else { self.tmats.push((n.clone(), out)); }
                                self.vars.push((n.clone(), Val::of([out[0], out[1], out[2], out[3]], 4)));
                                handled = true;
                            }
                        }
                        if !handled { let v = init.as_ref().map(|e| self.eval_expr(e)).unwrap_or(Val::s(0.0)); self.vars.push((n.clone(), v)); }
                    }
                    Stmt::DeclArr(n, size, init) => {
                        let mut a = vec![Val::s(0.0); (*size).max(1) as usize];
                        if let Some(e) = init { if let Some((_, vals)) = self.eval_array(e) { for (i, v) in vals.into_iter().enumerate() { if i < a.len() { a[i] = v; } } } }
                        self.arrs.push((n.clone(), a));
                    }
                    Stmt::DeclStruct(n, ty) => { let fields = struct_defs().iter().find(|(s, _)| s == ty).map(|(_, f)| f.clone()).unwrap_or_default(); let pairs: Vec<(String, Val)> = fields.iter().map(|(_, fname)| (fname.clone(), Val::s(0.0))).collect();  self.structs.push((n.clone(), pairs)); }
                    Stmt::Expr(e) => { self.eval_expr(e); }
                    Stmt::If(cond, a, b) => { let c = self.eval_expr(cond); if c.v[0] != 0.0 || (c.n > 1 && (c.v[0] != 0.0 || c.v[1] != 0.0 || c.v[2] != 0.0 || c.v[3] != 0.0)) { self.exec(a); } else { self.exec(b); } }
                    Stmt::For(init, cond, step, body) => {
                        if let Some(i) = init { self.eval_expr(i); }
                        let mut guard = 0;
                        loop {
                            if let Some(c) = cond { let v = self.eval_expr(c); if v.v[0] == 0.0 { break; } }
                            self.exec(body);
                            if self.return_flag { break; }
                            if self.break_flag { self.break_flag = false; break; }
                            self.continue_flag = false;
                            if let Some(s) = step { self.eval_expr(s); }
                            guard += 1; if guard > 100000 { break; }
                        }
                    }
                    Stmt::While(cond, body) => {
                        let mut guard = 0;
                        loop {
                            let v = self.eval_expr(cond); if v.v[0] == 0.0 { break; }
                            self.exec(body);
                            if self.return_flag { break; }
                            if self.break_flag { self.break_flag = false; break; }
                            self.continue_flag = false;
                            guard += 1; if guard > 100000 { break; }
                        }
                    }
                    Stmt::Return(e) => { self.ret_val = Some(e.as_ref().map(|x| self.eval_expr(x)).unwrap_or(Val::s(0.0))); self.return_flag = true; }
                    Stmt::Break => { self.break_flag = true; }
                    Stmt::Continue => { self.continue_flag = true; }
                }
            }
        }
    }

    /// Run a shader stage body through the statement interpreter with seeded variables
    /// (uniforms, attributes, varyings, gl_FragCoord) and return the resulting variables.
    fn run_stage(prog: &Prog, body: &str, seeds: Vec<(String, Val)>) -> (Vec<(String, Val)>, Vec<(String, Vec<Val>)>, Vec<(String, Vec<(String, Val)>)>) {
        let mut it = Interp { funcs: &prog.funcs, mats: &prog.mats, vars: seeds, arrs: Vec::new(), structs: Vec::new(), uniforms: &prog.uniforms, samplers: &prog.samplers, tmats: Vec::new(), depth: 0, break_flag: false, continue_flag: false, return_flag: false, ret_val: None };
        let stmts = parse_stmts(body);
        
        // seed uniform arrays declared as `uniform vec4 name[N]` from prog.uniform_arrays
        for (nm, vals) in prog.uniform_arrays.iter() { it.arrs.push((nm.clone(), vals.clone())); }
        it.exec(&stmts);
        (it.vars, it.arrs, it.structs)
    }
    /// Split source into statements/brace blocks and parse to Stmt trees.
    fn parse_stmts(src: &str) -> Vec<Stmt> {
        let b = src.as_bytes();
        let mut pos = 0usize;
        parse_block(b, &mut pos, false)
    }
    fn skip_ws2(b: &[u8], i: usize) -> usize { skip_ws(b, i) }
    fn match_word(b: &[u8], i: usize, w: &str) -> bool {
        let wb = w.as_bytes();
        if i + wb.len() > b.len() || &b[i..i + wb.len()] != wb { return false; }
        if i + wb.len() < b.len() && is_ident(b[i + wb.len()]) { return false; }
        true
    }
    fn parse_block(b: &[u8], pos: &mut usize, in_brace: bool) -> Vec<Stmt> {
        let mut out = Vec::new();
        loop {
            *pos = skip_ws(b, *pos);
            if *pos >= b.len() { break; }
            if b[*pos] == b'}' { if in_brace { *pos += 1; } break; }
            if b[*pos] == b';' { *pos += 1; continue; }
            // skip preprocessor lines
            if b[*pos] == b'#' { while *pos < b.len() && b[*pos] != b'\n' { *pos += 1; } continue; }
            if match_word(b, *pos, "else") { *pos += 4; continue; }
            if match_word(b, *pos, "return") {
                let mut p = skip_ws(b, *pos + 6);
                if p < b.len() && b[p] == b';' { out.push(Stmt::Return(None)); *pos = p + 1; continue; }
                if let Some((e, q)) = parse_assign(b, p) { out.push(Stmt::Return(Some(e))); let q = skip_ws(b, q); *pos = if q < b.len() && b[q] == b';' { q + 1 } else { q }; continue; }
                *pos += 6; continue;
            }
            if match_word(b, *pos, "break") { out.push(Stmt::Break); *pos += 5; if *pos < b.len() && b[*pos] == b';' { *pos += 1; } continue; }
            if match_word(b, *pos, "continue") { out.push(Stmt::Continue); *pos += 8; if *pos < b.len() && b[*pos] == b';' { *pos += 1; } continue; }
            if match_word(b, *pos, "if") {
                let mut p = skip_ws(b, *pos + 2);
                if p < b.len() && b[p] == b'(' { let mut depth = 0; while p < b.len() { if b[p] == b'(' { depth += 1; } else if b[p] == b')' { depth -= 1; if depth == 0 { p += 1; break; } } p += 1; } }
                let toks_start = skip_ws(b, *pos + 2) + 1;
                let cond_end = p.saturating_sub(1);
                let cond = parse_assign(b, toks_start).map(|(e, _)| e).unwrap_or(Expr::Num(1.0));
                let _ = cond_end;
                // then-branch
                p = skip_ws(b, p);
                let then_stmts = if p < b.len() && b[p] == b'{' { p += 1; parse_block(b, &mut p, true) } else { let mut q = p; let s = parse_one_stmt(b, &mut q); q = q.max(p); p = q; s };
                let mut p2 = skip_ws(b, p);
                let else_stmts = if match_word(b, p2, "else") { p2 = skip_ws(b, p2 + 4); if p2 < b.len() && b[p2] == b'{' { p2 += 1; parse_block(b, &mut p2, true) } else { parse_one_stmt(b, &mut p2) } } else { Vec::new() };
                out.push(Stmt::If(cond, then_stmts, else_stmts));
                *pos = p2;
                continue;
            }
            if match_word(b, *pos, "for") || match_word(b, *pos, "while") {
                let is_for = match_word(b, *pos, "for");
                let mut p = skip_ws(b, *pos + if is_for { 3 } else { 5 });
                if p < b.len() && b[p] == b'(' { let mut depth = 0; while p < b.len() { if b[p] == b'(' { depth += 1; } else if b[p] == b')' { depth -= 1; if depth == 0 { p += 1; break; } } p += 1; } }
                let inner_start = skip_ws(b, *pos + if is_for { 3 } else { 5 }) + 1;
                let inner_end = p.saturating_sub(1);
                let inner = core::str::from_utf8(&b[inner_start..inner_end]).unwrap_or("");
                let body_start = { let mut q = skip_ws(b, p); if q < b.len() && b[q] == b'{' { q + 1 } else { q } };
                let mut q = body_start;
                let body = if body_start > 0 && b[body_start - 1] == b'{' { parse_block(b, &mut q, true) } else { parse_one_stmt(b, &mut q) };
                *pos = q;
                if is_for {
                    let parts: Vec<&str> = inner.split(';').collect();
                    let strip_decl = |s: &str| -> String {
                        let t = s.trim();
                        let toks: Vec<&str> = t.split_whitespace().collect();
                        if toks.len() >= 2 && is_glsl_type(toks[0]) { toks[1..].join(" ") } else { t.to_string() }
                    };
                    let init_txt = parts.get(0).map(|s| strip_decl(s)).unwrap_or_default();
                    let init = parse_assign(init_txt.as_bytes(), 0).map(|(e, _)| e);
                    let cond = parts.get(1).and_then(|s| parse_assign(s.trim().as_bytes(), 0)).map(|(e, _)| e);
                    let step_txt = parts.get(2).map(|s| s.trim().to_string()).unwrap_or_default();
                    let step = if step_txt.ends_with("++") {
                        let nm = step_txt.trim_end_matches("++").trim().to_string();
                        Some(Expr::Assign(nm.clone(), Box::new(Expr::Bin('+', Box::new(Expr::Ident(nm)), Box::new(Expr::Num(1.0))))))
                    } else if step_txt.ends_with("--") {
                        let nm = step_txt.trim_end_matches("--").trim().to_string();
                        Some(Expr::Assign(nm.clone(), Box::new(Expr::Bin('-', Box::new(Expr::Ident(nm)), Box::new(Expr::Num(1.0))))))
                    } else { parse_assign(step_txt.as_bytes(), 0).map(|(e, _)| e) };
                    out.push(Stmt::For(init, cond, step, body));
                } else {
                    let cond = parse_assign(inner.as_bytes(), 0).map(|(e, _)| e).unwrap_or(Expr::Num(1.0));
                    out.push(Stmt::While(cond, body));
                }
                continue;
            }
            // block or declaration or expression statement
            if b[*pos] == b'{' { *pos += 1; let s = parse_block(b, pos, true); out.push(Stmt::If(Expr::Num(1.0), s, Vec::new())); continue; }
            let start = *pos;
            let stmts = parse_one_stmt(b, pos);
            let _ = start;
            out.extend(stmts);
        }
        // drop trailing empty/duplicate harmless
        out
    }
    fn parse_one_stmt(b: &[u8], pos: &mut usize) -> Vec<Stmt> {
        *pos = skip_ws(b, *pos);
        if *pos >= b.len() { return Vec::new(); }
        // find end of statement: ';' at depth 0, or a '{' block
        let start = *pos;
        let mut p = start;
        let mut depth = 0i32;
        while p < b.len() {
            let c = b[p];
            if c == b'(' || c == b'[' { depth += 1; }
            else if c == b')' || c == b']' { depth -= 1; }
            else if depth == 0 && c == b';' { break; }
            else if depth == 0 && c == b'{' {
                // function definition or bare block: parse it as raw body for `parse_body_text` (functions handled separately)
                let mut q = p + 1; let mut d = 1; while q < b.len() && d > 0 { if b[q] == b'{' { d += 1; } else if b[q] == b'}' { d -= 1; } q += 1; }
                p = q; break;
            }
            p += 1;
        }
        let text = core::str::from_utf8(&b[start..p]).unwrap_or("").trim();
        *pos = if p < b.len() && b[p] == b';' { p + 1 } else { p };
        if text.is_empty() { return Vec::new(); }
        // declaration: `<type> <name> [= expr]` where type is float/int/vecN/matN/bool
        let toks: Vec<&str> = text.split_whitespace().collect();
        let is_type = |t: &str| matches!(t, "float"|"int"|"bool"|"vec2"|"vec3"|"vec4"|"ivec2"|"ivec3"|"ivec4"|"mat2"|"mat3"|"mat4"|"mediump"|"highp"|"lowp"|"const"|"precision"|"uniform"|"varying"|"attribute"|"sampler2D"|"samplerCube");
        // struct definition (should have been stripped by extract_funcs/scan; ignore defensively)
        if text.starts_with("struct ") { return Vec::new(); }
        // array declaration: `vec4 colors[4] = vec4[4](...)` / `float w[3]`
        if toks.len() >= 2 && is_type(toks[0]) {
            let head = text.split('=').next().unwrap_or(text).trim();
            let eq = text.find('=');
            let rhs = eq.map(|i| text[i+1..].trim());
            if let Some(lb) = head.find('[') {
                if let Some(rb) = head[lb..].find(']') {
                    let nm = head[..lb].split_whitespace().last().unwrap_or("").to_string();
                    let n: i32 = head[lb+1..lb+rb].trim().parse().unwrap_or(0);
                    let init = rhs.and_then(|r| parse_assign(r.as_bytes(), 0)).map(|(e, _)| e);
                    if !nm.is_empty() && n > 0 { return vec![Stmt::DeclArr(nm, n, init)]; }
                }
            }
        }
        // struct-typed local variable: `<StructName> <name>`
        if toks.len() == 2 && struct_defs().iter().any(|(sn, _)| sn == toks[0]) {
            let nm = toks[1].trim_matches(|c| c == ';' || c == ',').to_string();
            if !nm.is_empty() { return vec![Stmt::DeclStruct(nm, toks[0].to_string())]; }
        }
        if toks.iter().any(|t| is_type(t)) && (toks.len() >= 2) {
            // skip declarations like `precision mediump float` / `uniform ...`
            let is_decl = toks.len() >= 2 && is_type(toks[0]) && !toks[1].starts_with('(');
            // find name = the last identifier before '=' or ';'
            let eq = text.find('=');
            let (lhs, rhs) = match eq { Some(i) => (text[..i].trim(), Some(text[i+1..].trim())), None => (text.trim(), None) };
            let lname = lhs.split_whitespace().last().unwrap_or("").trim_matches(|c| c == ',' || c == ';');
            if lname.is_empty() || lname == "float" || lname == "int" || lname == "bool" || lname == "mediump" || lname == "highp" || lname == "lowp" { return Vec::new(); }
            // skip `uniform`/`varying`/`attribute` declarations (handled by collect_uniforms / attribute binding)
            if toks[0] == "uniform" || toks[0] == "varying" || toks[0] == "attribute" || toks[0] == "precision" || toks[0] == "const" { return Vec::new(); }
            let init = rhs.and_then(|r| parse_assign(r.as_bytes(), 0)).map(|(e, _)| e);
            if !is_decl { return Vec::new(); }
            // handle `float x = ...` and comma lists minimally
            return vec![Stmt::Decl(lname.to_string(), init)];
        }
        if let Some((e, _)) = parse_assign(text.as_bytes(), 0) { return vec![Stmt::Expr(e)]; }
        Vec::new()
    }
    /// Extract function definitions `ret name(params) { body }` from a shader source, returning their
    /// bodies (the source with function bodies removed) and the function list.
    fn extract_funcs(src: &str, is_vertex: bool) -> (Vec<GlslFn>, String, String) {
        let b = src.as_bytes();
        let mut funcs: Vec<GlslFn> = Vec::new();
        let mut main_body = String::new();
        let mut i = 0usize;
        let mut stripped = String::new();
        while i < b.len() {
            // find a `{`
            if b[i] == b'{' {
                // find matching '}'
                let mut j = i + 1; let mut d = 1;
                while j < b.len() && d > 0 { if b[j] == b'{' { d += 1; } else if b[j] == b'}' { d -= 1; } j += 1; }
                // signature before '{' (from previous ';' or '}' or start)
                let mut k = i;
                while k > 0 && b[k-1] != b';' && b[k-1] != b'}' && b[k-1] != b'\n' { k -= 1; }
                let sig = core::str::from_utf8(&b[k..i]).unwrap_or("").trim();
                let body = core::str::from_utf8(&b[i+1..j.saturating_sub(1)]).unwrap_or("").to_string();
                // is it a function? sig like `vec4 fn(vec2 a, float b)` or `void main()`
                if let (Some(lp), Some(rp)) = (sig.find('('), sig.rfind(')')) {
                    let before = sig[..lp].trim();
                    let name = before.split_whitespace().last().unwrap_or("").to_string();
                    let ret = before.split_whitespace().next().unwrap_or("").to_string();
                    let params_txt = &sig[lp+1..rp];
                    let mut params = Vec::new();
                    for pt in params_txt.split(',') {
                        let pt = pt.trim(); if pt.is_empty() { continue; }
                        let toks: Vec<&str> = pt.split_whitespace().collect();
                        if toks.len() >= 2 { params.push((toks[toks.len()-1].to_string(), toks[..toks.len()-1].join(" "))); }
                    }
                    if name == "main" { main_body = body.clone(); stripped.push_str(&format!("{{}}\n")); }
                    else if !name.is_empty() && is_glsl_type(&ret) { funcs.push(GlslFn { name, ret, params, body: body.clone() }); stripped.push_str(&format!("{}\n", sig)); }
                    else { stripped.push_str(&format!("{}\n", sig)); }
                }
                i = j;
                continue;
            }
            stripped.push(b[i] as char);
            i += 1;
        }
        if main_body.is_empty() { main_body = stripped.clone(); }
        let _ = is_vertex;
        (funcs, main_body, stripped)
    }
    fn is_glsl_type(t: &str) -> bool { matches!(t, "float"|"int"|"bool"|"vec2"|"vec3"|"vec4"|"ivec2"|"ivec3"|"ivec4"|"mat2"|"mat3"|"mat4"|"void") }

    pub unsafe extern "C" fn glCreateShader(ty: u32) -> u32 { let id = (shaders().len() + 1) as u32; shaders().push(Shader { id, ty, src: String::new(), compiled: false }); id }
    pub unsafe extern "C" fn glShaderSource(shader: u32, count: i32, strings: *const *const i8, _lengths: *const i32) {
        if strings.is_null() { return; }
        let mut src = String::new();
        for i in 0..count.max(0) as usize {
            let p = *strings.add(i);
            if p.is_null() { continue; }
            src.push_str(&core::ffi::CStr::from_ptr(p).to_string_lossy());
        }
        if let Some(sh) = shaders().iter_mut().find(|s| s.id == shader) { sh.src = src; }
    }
    pub unsafe extern "C" fn glCompileShader(shader: u32) { if let Some(sh) = shaders().iter_mut().find(|s| s.id == shader) { sh.compiled = true; } }
    pub unsafe extern "C" fn glGetShaderiv(shader: u32, pname: u32, out: *mut i32) {
        if out.is_null() { return; }
        let sh = shaders().iter().find(|s| s.id == shader);
        *out = match pname { 0x8B81 /* COMPILE_STATUS */ => if sh.map(|s| s.compiled).unwrap_or(false) { 1 } else { 0 }, 0x8B84 /* INFO_LOG_LENGTH */ => 1, _ => 0 };
    }
    pub unsafe extern "C" fn glGetShaderInfoLog(_shader: u32, _bufsize: i32, _length: *mut i32, info: *mut i8) { if !info.is_null() { *info = 0; } }
    pub unsafe extern "C" fn glCreateProgram() -> u32 { let id = (progs().len() + 1) as u32; progs().push(Prog { id, vs: 0, fs: 0, linked: false, uniforms: Vec::new(), mats: Vec::new(), samplers: Vec::new(), sampler_arrays: Vec::new(), uniform_arrays: Vec::new(), attribs: Vec::new(), frag: None, pos: None, vs_body: String::new(), fs_body: String::new(), funcs: Vec::new() }); id }
    pub unsafe extern "C" fn glAttachShader(prog: u32, shader: u32) {
        let ty = shaders().iter().find(|s| s.id == shader).map(|s| s.ty).unwrap_or(0);
        if let Some(p) = progs().iter_mut().find(|p| p.id == prog) { if ty == 0x8B31 { p.vs = shader; } else if ty == 0x8B30 { p.fs = shader; } }
    }
    pub unsafe extern "C" fn glBindAttribLocation(prog: u32, index: u32, name: *const i8) {
        if name.is_null() { return; }
        let n = core::ffi::CStr::from_ptr(name).to_string_lossy().into_owned();
        if let Some(p) = progs().iter_mut().find(|p| p.id == prog) { p.attribs.push((n, index)); }
    }
    fn collect_uniform_types(src: &str) -> Vec<(String, bool)> {
        // (name, is_mat4)
        let mut out = Vec::new();
        for line in src.split(|c| c == ';' || c == '\n') {
            let l = line.trim();
            if !l.starts_with("uniform") { continue; }
            let toks: Vec<&str> = l.split_whitespace().collect();
            if toks.len() < 3 { continue; }
            let ty = toks[1];
            if ty.starts_with("sampler") { continue; }
            let name = toks[toks.len()-1].trim_matches(|c| c == ';' || c == ' ').trim_end_matches("[0]").to_string();
            if name.is_empty() { continue; }
            out.push((name, ty == "mat4"));
        }
        out
    }
    pub unsafe extern "C" fn glLinkProgram(prog: u32) {
        let (vs_src, fs_src) = {
            let p = match progs().iter().find(|p| p.id == prog) { Some(p) => p.clone(), None => return };
            (shaders().iter().find(|s| s.id == p.vs).map(|s| s.src.clone()).unwrap_or_default(),
             shaders().iter().find(|s| s.id == p.fs).map(|s| s.src.clone()).unwrap_or_default())
        };
        let vs_c = strip_comments(&vs_src); let fs_c = strip_comments(&fs_src);
        scan_structs(&vs_c); scan_structs(&fs_c);
        let (mut vfuncs, vmain, _) = extract_funcs(&vs_c, true);
        let (ffuncs, fmain, _) = extract_funcs(&fs_c, false);
        vfuncs.extend(ffuncs);
        // uniforms (vec/scalar) and matrices in declaration order; fs declarations first so a
        // fragment-only uniform keeps its index
        let mut uniforms: Vec<(String, [f32; 4])> = Vec::new();
        let mut mats: Vec<(String, [f32; 16])> = Vec::new();
        for src in [&fs_c, &vs_c] {
            for (name, is_mat) in collect_uniform_types(src) {
                if is_mat { if !mats.iter().any(|(m, _)| *m == name) { let mut m = [0.0f32; 16]; for i in 0..4 { m[i * 4 + i] = 1.0; } mats.push((name, m)); } }
                else if !uniforms.iter().any(|(u, _)| *u == name) { uniforms.push((name, [0.0f32, 0.0, 0.0, 1.0])); }
            }
        }
        // sampler uniforms: `uniform sampler2D name;` / `uniform sampler2D name[N];` (declaration order)
        let mut samplers: Vec<String> = Vec::new();
        let mut sampler_arrays: Vec<(String, usize)> = Vec::new();
        for src in [&fs_c, &vs_c] {
            for line in src.split(|c| c == ';' || c == '\n') {
                let l = line.trim();
                if !l.starts_with("uniform") { continue; }
                let toks: Vec<&str> = l.split_whitespace().collect();
                if toks.len() < 3 { continue; }
                if toks[1].starts_with("sampler") {
                    let raw = toks[toks.len()-1].trim_matches(|c| c == ';' || c == ' ').to_string();
                    if let (Some(lb), Some(rb)) = (raw.find('['), raw.find(']')) {
                        let name = raw[..lb].to_string();
                        let n: usize = raw[lb+1..rb].trim().parse().unwrap_or(0);
                        if n > 0 && !name.is_empty() && !sampler_arrays.iter().any(|(nm, _)| *nm == name) { sampler_arrays.push((name, n)); }
                    } else if !raw.is_empty() && !samplers.contains(&raw) { samplers.push(raw); }
                }
            }
        }
        // uniform arrays: `uniform vec4 name[N];` with default zero values (set via glUniform4fv with count)
        let mut uniform_arrays: Vec<(String, Vec<Val>)> = Vec::new();
        for src in [&fs_c, &vs_c] {
            for line in src.split(|c| c == ';' || c == '\n') {
                let l = line.trim();
                if !l.starts_with("uniform") { continue; }
                if l.split_whitespace().nth(1).map(|t| t.starts_with("sampler")).unwrap_or(false) { continue; }
                if let Some(lb) = l.find('[') {
                    if let Some(rb) = l[lb..].find(']') {
                        let n: usize = l[lb+1..lb+rb].trim().parse().unwrap_or(0);
                        let head = &l[..lb];
                        let name = head.split_whitespace().last().unwrap_or("").to_string();
                        if n > 0 && !name.is_empty() && !uniform_arrays.iter().any(|(nm, _)| *nm == name) {
                            uniform_arrays.push((name, vec![Val::s(0.0); n]));
                        }
                    }
                }
            }
        }
        let frag = find_assign(&fs_c, "gl_FragColor").or_else(|| find_assign(&fs_c, "fragColor"));
        let pos = find_assign(&vs_c, "gl_Position");
        if let Some(p) = progs().iter_mut().find(|p| p.id == prog) {
            p.linked = true; p.uniforms = uniforms; p.mats = mats; p.samplers = samplers; p.sampler_arrays = sampler_arrays; p.uniform_arrays = uniform_arrays; p.frag = frag; p.pos = pos;
            p.vs_body = vmain; p.fs_body = fmain; p.funcs = vfuncs;
        }
    }
    pub unsafe extern "C" fn glGetProgramiv(prog: u32, pname: u32, out: *mut i32) {
        if out.is_null() { return; }
        let p = progs().iter().find(|p| p.id == prog);
        *out = match pname { 0x8B82 /* LINK_STATUS */ => if p.map(|p| p.linked).unwrap_or(false) { 1 } else { 0 }, 0x8B84 => 1, 0x8B86 /* ACTIVE_UNIFORMS */ => p.map(|p| (p.uniforms.len() + p.mats.len()) as i32).unwrap_or(0), 0x8B89 /* ACTIVE_ATTRIBUTES */ => p.map(|p| p.attribs.len() as i32).unwrap_or(0), _ => 0 };
    }
    pub unsafe extern "C" fn glGetProgramInfoLog(_p: u32, _b: i32, _l: *mut i32, info: *mut i8) { if !info.is_null() { *info = 0; } }
    pub unsafe extern "C" fn glUseProgram(prog: u32) { CUR_PROG = prog; }
    pub unsafe extern "C" fn glGetAttribLocation(prog: u32, name: *const i8) -> i32 {
        if name.is_null() { return -1; }
        let n = core::ffi::CStr::from_ptr(name).to_string_lossy().into_owned();
        progs().iter().find(|p| p.id == prog).and_then(|p| p.attribs.iter().find(|(a, _)| *a == n)).map(|(_, i)| *i as i32).unwrap_or(-1)
    }
    pub unsafe extern "C" fn glGetUniformLocation(prog: u32, name: *const i8) -> i32 {
        if name.is_null() { return -1; }
        let raw = core::ffi::CStr::from_ptr(name).to_string_lossy().into_owned();
        let base = raw.split('[').next().unwrap_or(&raw).to_string();
        if let Some(p) = progs().iter().find(|p| p.id == prog) {
            if let Some(i) = p.uniforms.iter().position(|(u, _)| *u == base) { return i as i32; }
            if let Some(i) = p.mats.iter().position(|(u, _)| *u == base) { return 1000 + i as i32; }
            if let Some(i) = p.samplers.iter().position(|s| *s == base) { return 2000 + i as i32; }
            if let Some(i) = p.sampler_arrays.iter().position(|(u, _)| *u == base) { return 4000 + i as i32; }
            if let Some(i) = p.uniform_arrays.iter().position(|(u, _)| *u == base) { return 3000 + i as i32; }
        }
        -1
    }
    fn set_uniform(loc: i32, v: [f32; 4], n: u8) {
        unsafe {
            if CUR_PROG == 0 { return; }
            let p = &raw mut PROGS;
            if let Some(ps) = (&mut *p).as_mut() {
                if let Some(pr) = ps.iter_mut().find(|pr| pr.id == CUR_PROG) {
                    if loc >= 1000 { return; }
                    if loc >= 0 && (loc as usize) < pr.uniforms.len() {
                        let u = &mut pr.uniforms[loc as usize].1;
                        if n == 1 { *u = [v[0], v[0], v[0], v[0]]; } else { for k in 0..n as usize { u[k] = v[k]; } if n < 4 { for k in n as usize..4 { u[k] = 1.0; } } }
                    }
                }
            }
        }
    }
    pub unsafe extern "C" fn glUniform1f(loc: i32, x: f32) { set_uniform(loc, [x, x, x, x], 1); }
    pub unsafe extern "C" fn glUniform1i(loc: i32, x: i32) {
        // sampler uniform: glUniform1i(sampler_loc, unit) -> store unit as value
        unsafe {
            if CUR_PROG != 0 {
                let p = &raw mut PROGS;
                if let Some(ps) = (&mut *p).as_mut() {
                    if let Some(pr) = ps.iter_mut().find(|pr| pr.id == CUR_PROG) {
                        if loc >= 2000 {
                            let idx = (loc - 2000) as usize;
                            if let Some(sn) = pr.samplers.get(idx).cloned() {
                                // store the texture unit in the uniforms vector under the sampler name
                                if let Some((_, slot)) = pr.uniforms.iter_mut().find(|(u, _)| *u == sn) { *slot = [x as f32, 0.0, 0.0, 1.0]; }
                                else { pr.uniforms.push((sn, [x as f32, 0.0, 0.0, 1.0])); }
                            }
                            return;
                        }
                        if loc >= 3000 { let _ = (loc, x); return; }
                    }
                }
            }
        }
        set_uniform(loc, [x as f32, x as f32, x as f32, x as f32], 1);
    }
    pub unsafe extern "C" fn glUniform2f(loc: i32, x: f32, y: f32) { set_uniform(loc, [x, y, 0.0, 1.0], 2); }
    pub unsafe extern "C" fn glUniform3f(loc: i32, x: f32, y: f32, z: f32) { set_uniform(loc, [x, y, z, 1.0], 3); }
    pub unsafe extern "C" fn glUniform2fv(loc: i32, v: *const f32) { if !v.is_null() { set_uniform(loc, [*v, *v.add(1), 0.0, 1.0], 2); } }
    pub unsafe extern "C" fn glUniform3fv(loc: i32, v: *const f32) { if !v.is_null() { set_uniform(loc, [*v, *v.add(1), *v.add(2), 1.0], 3); } }
    pub unsafe extern "C" fn glUniform1fv(loc: i32, v: *const f32) { if !v.is_null() { set_uniform(loc, [*v, *v, *v, *v], 1); } }
    pub unsafe extern "C" fn glUniform4fv(loc: i32, count: i32, v: *const f32) {
        if v.is_null() { return; }
        unsafe {
            if CUR_PROG != 0 {
                let p = &raw mut PROGS;
                if let Some(ps) = (&mut *p).as_mut() {
                    if let Some(pr) = ps.iter_mut().find(|pr| pr.id == CUR_PROG) {
                        if loc >= 3000 {
                            let idx = (loc - 3000) as usize;
                            if let Some((_, arr)) = pr.uniform_arrays.get_mut(idx) {
                                for k in 0..count.max(0).min(arr.len() as i32) as usize {
                                    let o = k * 4;
                                    arr[k] = Val::of([*v.add(o), *v.add(o+1), *v.add(o+2), *v.add(o+3)], 4);
                                }
                            }
                            return;
                        }
                    }
                }
            }
        }
        set_uniform(loc, [*v, *v.add(1), *v.add(2), *v.add(3)], 4);
    }
    pub unsafe extern "C" fn glUniformMatrix4fv(loc: i32, _count: i32, _transpose: u8, v: *const f32) {
        if v.is_null() { return; }
        unsafe {
            if CUR_PROG == 0 || loc < 1000 { return; }
            let idx = (loc - 1000) as usize;
            let p = &raw mut PROGS;
            if let Some(ps) = (&mut *p).as_mut() {
                if let Some(pr) = ps.iter_mut().find(|pr| pr.id == CUR_PROG) {
                    if idx < pr.mats.len() {
                        for k in 0..16 { pr.mats[idx].1[k] = *v.add(k); }
                    }
                }
            }
        }
    }

    pub unsafe extern "C" fn eglChooseConfig(_d: usize, _attribs: *const i32, configs: *mut usize, config_size: i32, num: *mut i32) -> u32 { if !num.is_null() { *num = 1; } if !configs.is_null() && config_size > 0 { *configs = 0xE6100002; } 1 }
    pub unsafe extern "C" fn eglCreateContext(_d: usize, _c: usize, _share: usize, _attribs: *const i32) -> usize { 0xE6100003 }
    pub unsafe extern "C" fn eglCreateImageKHR(_d: usize, _c: usize, _t: u32, _b: usize, _a: *const i32) -> usize { 0xE6100006 }
    pub unsafe extern "C" fn eglCreatePbufferSurface(_d: usize, _c: usize, _attribs: *const i32) -> usize { 0xE6100005 }
    pub unsafe extern "C" fn eglCreateWindowSurface(_d: usize, _c: usize, _w: usize, _attribs: *const i32) -> usize { 0xE6100004 }
    pub unsafe extern "C" fn eglDestroyContext(_d: usize, _c: usize) -> u32 { 1 }
    pub unsafe extern "C" fn eglDestroyImageKHR(_d: usize, _i: usize) -> u32 { 1 }
    pub unsafe extern "C" fn eglDestroySurface(_d: usize, _s: usize) -> u32 { 1 }
    pub unsafe extern "C" fn eglGetCurrentContext() -> usize { 0xE6100003 }
    pub unsafe extern "C" fn eglGetCurrentDisplay() -> usize { 0xE6100001 }
    pub unsafe extern "C" fn eglGetCurrentSurface(_r: i32) -> usize { 0xE6100004 }
    pub unsafe extern "C" fn eglGetDisplay(_d: usize) -> usize { 0xE6100001 }
    pub unsafe extern "C" fn eglGetError() -> i32 { 0x3000 }
    pub unsafe extern "C" fn eglGetProcAddress() -> i64 { 0 }
    pub unsafe extern "C" fn eglInitialize(_d: usize, maj: *mut i32, min: *mut i32) -> u32 { if !maj.is_null() { *maj = 1; } if !min.is_null() { *min = 4; } 1 }
    pub unsafe extern "C" fn eglMakeCurrent(_d: usize, _draw: usize, _read: usize, _ctx: usize) -> u32 { 1 }
    pub unsafe extern "C" fn eglQueryString(_d: usize, name: i32) -> *const i8 { match name { 0x3055 => b"EGL_KHR_image\0".as_ptr() as *const i8, 0x3053 => b"1.4 easyos-eGL\0".as_ptr() as *const i8, 0x3054 => b"easyos EGL\0".as_ptr() as *const i8, _ => b"\0".as_ptr() as *const i8 } }
    pub unsafe extern "C" fn eglQuerySurface(_d: usize, _s: usize, attr: i32, val: *mut i32) -> u32 { if !val.is_null() { *val = match attr { 0x3057 => 360, 0x3056 => 640, _ => 0 }; } 1 }
    pub unsafe extern "C" fn eglSwapBuffers(_d: usize, _s: usize) -> u32 { 1 }
    pub unsafe extern "C" fn eglTerminate(_d: usize) -> u32 { 1 }
    pub unsafe extern "C" fn glBindBuffer() -> i64 { 0 }
    pub unsafe extern "C" fn glBindFramebuffer() -> i64 { 0 }
    pub unsafe extern "C" fn glBindRenderbuffer() -> i64 { 0 }
    pub unsafe extern "C" fn glBlendColor() -> i64 { 0 }
    pub unsafe extern "C" fn glBlendEquation() -> i64 { 0 }
    pub unsafe extern "C" fn glBufferData() -> i64 { 0 }
    pub unsafe extern "C" fn glBufferSubData() -> i64 { 0 }
    pub unsafe extern "C" fn glCheckFramebufferStatus(_t: u32) -> u32 { 0x8CD5 }
    pub unsafe extern "C" fn glClearStencil() -> i64 { 0 }
    pub unsafe extern "C" fn glColorMask() -> i64 { 0 }
    pub unsafe extern "C" fn glCompressedTexImage2D() -> i64 { 0 }
    pub unsafe extern "C" fn glCompressedTexSubImage2D() -> i64 { 0 }
    pub unsafe extern "C" fn glCopyTexSubImage2D() -> i64 { 0 }
    pub unsafe extern "C" fn glCullFace() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteBuffers() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteFramebuffers() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteProgram() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteRenderbuffers() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteShader() -> i64 { 0 }
    pub unsafe extern "C" fn glDeleteTextures() -> i64 { 0 }
    pub unsafe extern "C" fn glDrawElements() -> i64 { 0 }
    pub unsafe extern "C" fn glEGLImageTargetTexture2DOES() -> i64 { 0 }
    pub unsafe extern "C" fn glFinish() -> i64 { 0 }
    pub unsafe extern "C" fn glFlush() -> i64 { 0 }
    pub unsafe extern "C" fn glFramebufferRenderbuffer() -> i64 { 0 }
    pub unsafe extern "C" fn glFramebufferTexture2D() -> i64 { 0 }
    pub unsafe extern "C" fn glFrontFace() -> i64 { 0 }
    pub unsafe extern "C" fn glGenBuffers(n: i32, buffers: *mut u32) { for i in 0..n.max(0) as usize { if !buffers.is_null() { *buffers.add(i) = (i + 1) as u32; } } }
    pub unsafe extern "C" fn glGenFramebuffers(n: i32, fb: *mut u32) { for i in 0..n.max(0) as usize { if !fb.is_null() { *fb.add(i) = (i + 1) as u32; } } }
    pub unsafe extern "C" fn glGenRenderbuffers(n: i32, rb: *mut u32) { for i in 0..n.max(0) as usize { if !rb.is_null() { *rb.add(i) = (i + 1) as u32; } } }
    pub unsafe extern "C" fn glGenTextures(n: i32, textures: *mut u32) { for i in 0..n.max(0) as usize { if !textures.is_null() { *textures.add(i) = (i + 1) as u32; } } }
    pub unsafe extern "C" fn glGenerateMipmap() -> i64 { 0 }
    pub unsafe extern "C" fn glGetBufferParameteriv() -> i64 { 0 }
    pub unsafe extern "C" fn glGetError() -> i32 { 0 }
    pub unsafe extern "C" fn glGetFramebufferAttachmentParameteriv() -> i64 { 0 }
    pub unsafe extern "C" fn glGetIntegerv(pname: u32, data: *mut i32) { if !data.is_null() { let v = match pname { 0x0D33 => 4096, 0x0D3A => 4096, 0x8B8D => 1, 0x8B8C => 0, _ => 16 }; *data = v; } }
    pub unsafe extern "C" fn glGetRenderbufferParameteriv() -> i64 { 0 }
    pub unsafe extern "C" fn glGetShaderPrecisionFormat() -> i64 { 0 }
    pub unsafe extern "C" fn glGetString(name: u32) -> *const i8 { match name { 0x1F02 => b"OpenGL ES 3.0 easyos\0".as_ptr() as *const i8, 0x1F01 => b"easyos GLES\0".as_ptr() as *const i8, 0x1F00 => b"easyos\0".as_ptr() as *const i8, _ => b"\0".as_ptr() as *const i8 } }
    pub unsafe extern "C" fn glIsTexture() -> i64 { 0 }
    pub unsafe extern "C" fn glLineWidth() -> i64 { 0 }
    pub unsafe extern "C" fn glPixelStorei() -> i64 { 0 }
    pub unsafe extern "C" fn glRenderbufferStorage() -> i64 { 0 }
    pub unsafe extern "C" fn glScissor() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilFunc() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilFuncSeparate() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilMask() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilMaskSeparate() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilOp() -> i64 { 0 }
    pub unsafe extern "C" fn glStencilOpSeparate() -> i64 { 0 }
    pub unsafe extern "C" fn glTexParameterf() -> i64 { 0 }
    pub unsafe extern "C" fn glTexParameterfv() -> i64 { 0 }
    pub unsafe extern "C" fn glTexParameteriv() -> i64 { 0 }
    pub unsafe extern "C" fn glTexSubImage2D() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform1iv(loc: i32, count: i32, v: *const i32) {
        if v.is_null() { return; }
        unsafe {
            if CUR_PROG == 0 { return; }
            let p = &raw mut PROGS;
            if let Some(ps) = (&mut *p).as_mut() {
                if let Some(pr) = ps.iter_mut().find(|pr| pr.id == CUR_PROG) {
                    if loc >= 4000 {
                        let idx = (loc - 4000) as usize;
                        if let Some((name, n)) = pr.sampler_arrays.get(idx).cloned() {
                            for k in 0..count.max(0).min(n as i32) as usize {
                                let unit = *v.add(k);
                                let key = format!("{}[{}]", name, k);
                                if let Some((_, slot)) = pr.uniforms.iter_mut().find(|(u, _)| *u == key) { *slot = [unit as f32, 0.0, 0.0, 1.0]; }
                                else { pr.uniforms.push((key, [unit as f32, 0.0, 0.0, 1.0])); }
                            }
                        }
                        return;
                    }
                    if loc >= 3000 {
                        let idx = (loc - 3000) as usize;
                        if let Some((_, arr)) = pr.uniform_arrays.get_mut(idx) {
                            for k in 0..count.max(0).min(arr.len() as i32) as usize { arr[k] = Val::s(*v.add(k) as f32); }
                        }
                        return;
                    }
                }
            }
        }
        for k in 0..count.max(0).min(1) as usize { let _ = k; }
        let vals = std::slice::from_raw_parts(v, 1);
        set_uniform(loc, [vals[0] as f32; 4], 1);
    }
    pub unsafe extern "C" fn glUniform2i() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform2iv() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform3i() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform3iv() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform4i() -> i64 { 0 }
    pub unsafe extern "C" fn glUniform4iv() -> i64 { 0 }
    pub unsafe extern "C" fn glUniformMatrix2fv() -> i64 { 0 }
    pub unsafe extern "C" fn glUniformMatrix3fv() -> i64 { 0 }
    pub unsafe extern "C" fn glVertexAttrib1f() -> i64 { 0 }
    pub unsafe extern "C" fn glVertexAttrib2fv() -> i64 { 0 }
    pub unsafe extern "C" fn glVertexAttrib3fv() -> i64 { 0 }
    pub unsafe extern "C" fn glVertexAttrib4fv() -> i64 { 0 }
}
#[allow(unused_imports)] use gles_impl as _gles;
fn register_gles(r: &mut Resolver) {
    // Real GPU backend (A6 P0): opt in with ANDR_GL_REAL=1; falls back to the software
    // rasteriser (gles_impl) when libEGL/libGLESv2 or a headless display is unavailable.
    if std::env::var("ANDR_GL_REAL").is_ok() && gles_real::init() {
        register_gles_real(r);
        return;
    }
    r.add_host("eglChooseConfig", gles_impl::eglChooseConfig as usize);
    r.add_host("eglCreateContext", gles_impl::eglCreateContext as usize);
    r.add_host("eglCreateImageKHR", gles_impl::eglCreateImageKHR as usize);
    r.add_host("eglCreatePbufferSurface", gles_impl::eglCreatePbufferSurface as usize);
    r.add_host("eglCreateWindowSurface", gles_impl::eglCreateWindowSurface as usize);
    r.add_host("eglDestroyContext", gles_impl::eglDestroyContext as usize);
    r.add_host("eglDestroyImageKHR", gles_impl::eglDestroyImageKHR as usize);
    r.add_host("eglDestroySurface", gles_impl::eglDestroySurface as usize);
    r.add_host("eglGetCurrentContext", gles_impl::eglGetCurrentContext as usize);
    r.add_host("eglGetCurrentDisplay", gles_impl::eglGetCurrentDisplay as usize);
    r.add_host("eglGetCurrentSurface", gles_impl::eglGetCurrentSurface as usize);
    r.add_host("eglGetDisplay", gles_impl::eglGetDisplay as usize);
    r.add_host("eglGetError", gles_impl::eglGetError as usize);
    r.add_host("eglGetProcAddress", gles_impl::eglGetProcAddress as usize);
    r.add_host("eglInitialize", gles_impl::eglInitialize as usize);
    r.add_host("eglMakeCurrent", gles_impl::eglMakeCurrent as usize);
    r.add_host("eglQueryString", gles_impl::eglQueryString as usize);
    r.add_host("eglQuerySurface", gles_impl::eglQuerySurface as usize);
    r.add_host("eglSwapBuffers", gles_impl::eglSwapBuffers as usize);
    r.add_host("eglTerminate", gles_impl::eglTerminate as usize);
    r.add_host("glActiveTexture", gles_impl::glActiveTexture as usize);
    r.add_host("glAttachShader", gles_impl::glAttachShader as usize);
    r.add_host("glBindAttribLocation", gles_impl::glBindAttribLocation as usize);
    r.add_host("glBindBuffer", gles_impl::glBindBuffer as usize);
    r.add_host("glBindFramebuffer", gles_impl::glBindFramebuffer as usize);
    r.add_host("glBindRenderbuffer", gles_impl::glBindRenderbuffer as usize);
    r.add_host("glBindTexture", gles_impl::glBindTexture as usize);
    r.add_host("glBlendColor", gles_impl::glBlendColor as usize);
    r.add_host("glBlendEquation", gles_impl::glBlendEquation as usize);
    r.add_host("glBlendFunc", gles_impl::glBlendFunc as usize);
    r.add_host("glBufferData", gles_impl::glBufferData as usize);
    r.add_host("glBufferSubData", gles_impl::glBufferSubData as usize);
    r.add_host("glCheckFramebufferStatus", gles_impl::glCheckFramebufferStatus as usize);
    r.add_host("glClear", gles_impl::glClear as usize);
    r.add_host("glClearColor", gles_impl::glClearColor as usize);
    r.add_host("glClearStencil", gles_impl::glClearStencil as usize);
    r.add_host("glColorMask", gles_impl::glColorMask as usize);
    r.add_host("glCompileShader", gles_impl::glCompileShader as usize);
    r.add_host("glCompressedTexImage2D", gles_impl::glCompressedTexImage2D as usize);
    r.add_host("glCompressedTexSubImage2D", gles_impl::glCompressedTexSubImage2D as usize);
    r.add_host("glCopyTexSubImage2D", gles_impl::glCopyTexSubImage2D as usize);
    r.add_host("glCreateProgram", gles_impl::glCreateProgram as usize);
    r.add_host("glCreateShader", gles_impl::glCreateShader as usize);
    r.add_host("glCullFace", gles_impl::glCullFace as usize);
    r.add_host("glDeleteBuffers", gles_impl::glDeleteBuffers as usize);
    r.add_host("glDeleteFramebuffers", gles_impl::glDeleteFramebuffers as usize);
    r.add_host("glDeleteProgram", gles_impl::glDeleteProgram as usize);
    r.add_host("glDeleteRenderbuffers", gles_impl::glDeleteRenderbuffers as usize);
    r.add_host("glDeleteShader", gles_impl::glDeleteShader as usize);
    r.add_host("glDeleteTextures", gles_impl::glDeleteTextures as usize);
    r.add_host("glDepthMask", gles_impl::glDepthMask as usize);
    r.add_host("glDepthFunc", gles_impl::glDepthFunc as usize);
    r.add_host("glDisable", gles_impl::glDisable as usize);
    r.add_host("glDisableVertexAttribArray", gles_impl::glDisableVertexAttribArray as usize);
    r.add_host("glDrawArrays", gles_impl::glDrawArrays as usize);
    r.add_host("glDrawElements", gles_impl::glDrawElements as usize);
    r.add_host("glEGLImageTargetTexture2DOES", gles_impl::glEGLImageTargetTexture2DOES as usize);
    r.add_host("glEnable", gles_impl::glEnable as usize);
    r.add_host("glEnableVertexAttribArray", gles_impl::glEnableVertexAttribArray as usize);
    r.add_host("glFinish", gles_impl::glFinish as usize);
    r.add_host("glFlush", gles_impl::glFlush as usize);
    r.add_host("glFramebufferRenderbuffer", gles_impl::glFramebufferRenderbuffer as usize);
    r.add_host("glFramebufferTexture2D", gles_impl::glFramebufferTexture2D as usize);
    r.add_host("glFrontFace", gles_impl::glFrontFace as usize);
    r.add_host("glGenBuffers", gles_impl::glGenBuffers as usize);
    r.add_host("glGenFramebuffers", gles_impl::glGenFramebuffers as usize);
    r.add_host("glGenRenderbuffers", gles_impl::glGenRenderbuffers as usize);
    r.add_host("glGenTextures", gles_impl::glGenTextures as usize);
    r.add_host("glGenerateMipmap", gles_impl::glGenerateMipmap as usize);
    r.add_host("glGetBufferParameteriv", gles_impl::glGetBufferParameteriv as usize);
    r.add_host("glGetError", gles_impl::glGetError as usize);
    r.add_host("glGetFramebufferAttachmentParameteriv", gles_impl::glGetFramebufferAttachmentParameteriv as usize);
    r.add_host("glGetIntegerv", gles_impl::glGetIntegerv as usize);
    r.add_host("glGetProgramInfoLog", gles_impl::glGetProgramInfoLog as usize);
    r.add_host("glGetProgramiv", gles_impl::glGetProgramiv as usize);
    r.add_host("glGetRenderbufferParameteriv", gles_impl::glGetRenderbufferParameteriv as usize);
    r.add_host("glGetShaderInfoLog", gles_impl::glGetShaderInfoLog as usize);
    r.add_host("glGetShaderPrecisionFormat", gles_impl::glGetShaderPrecisionFormat as usize);
    r.add_host("glGetShaderiv", gles_impl::glGetShaderiv as usize);
    r.add_host("glGetString", gles_impl::glGetString as usize);
    r.add_host("glGetUniformLocation", gles_impl::glGetUniformLocation as usize);
    r.add_host("glGetAttribLocation", gles_impl::glGetAttribLocation as usize);
    r.add_host("glIsTexture", gles_impl::glIsTexture as usize);
    r.add_host("glLineWidth", gles_impl::glLineWidth as usize);
    r.add_host("glLinkProgram", gles_impl::glLinkProgram as usize);
    r.add_host("glPixelStorei", gles_impl::glPixelStorei as usize);
    r.add_host("glReadPixels", gles_impl::glReadPixels as usize);
    r.add_host("glRenderbufferStorage", gles_impl::glRenderbufferStorage as usize);
    r.add_host("glScissor", gles_impl::glScissor as usize);
    r.add_host("glShaderSource", gles_impl::glShaderSource as usize);
    r.add_host("glStencilFunc", gles_impl::glStencilFunc as usize);
    r.add_host("glStencilFuncSeparate", gles_impl::glStencilFuncSeparate as usize);
    r.add_host("glStencilMask", gles_impl::glStencilMask as usize);
    r.add_host("glStencilMaskSeparate", gles_impl::glStencilMaskSeparate as usize);
    r.add_host("glStencilOp", gles_impl::glStencilOp as usize);
    r.add_host("glStencilOpSeparate", gles_impl::glStencilOpSeparate as usize);
    r.add_host("glTexImage2D", gles_impl::glTexImage2D as usize);
    r.add_host("glTexParameterf", gles_impl::glTexParameterf as usize);
    r.add_host("glTexParameterfv", gles_impl::glTexParameterfv as usize);
    r.add_host("glTexParameteri", gles_impl::glTexParameteri as usize);
    r.add_host("glTexParameteriv", gles_impl::glTexParameteriv as usize);
    r.add_host("glTexSubImage2D", gles_impl::glTexSubImage2D as usize);
    r.add_host("glUniform1f", gles_impl::glUniform1f as usize);
    r.add_host("glUniform1fv", gles_impl::glUniform1fv as usize);
    r.add_host("glUniform1i", gles_impl::glUniform1i as usize);
    r.add_host("glUniform1iv", gles_impl::glUniform1iv as usize);
    r.add_host("glUniform2f", gles_impl::glUniform2f as usize);
    r.add_host("glUniform2fv", gles_impl::glUniform2fv as usize);
    r.add_host("glUniform2i", gles_impl::glUniform2i as usize);
    r.add_host("glUniform2iv", gles_impl::glUniform2iv as usize);
    r.add_host("glUniform3f", gles_impl::glUniform3f as usize);
    r.add_host("glUniform3fv", gles_impl::glUniform3fv as usize);
    r.add_host("glUniform3i", gles_impl::glUniform3i as usize);
    r.add_host("glUniform3iv", gles_impl::glUniform3iv as usize);
    r.add_host("glUniform4f", gles_impl::glUniform4f as usize);
    r.add_host("glUniform4fv", gles_impl::glUniform4fv as usize);
    r.add_host("glUniform4i", gles_impl::glUniform4i as usize);
    r.add_host("glUniform4iv", gles_impl::glUniform4iv as usize);
    r.add_host("glUniformMatrix2fv", gles_impl::glUniformMatrix2fv as usize);
    r.add_host("glUniformMatrix3fv", gles_impl::glUniformMatrix3fv as usize);
    r.add_host("glUniformMatrix4fv", gles_impl::glUniformMatrix4fv as usize);
    r.add_host("glUseProgram", gles_impl::glUseProgram as usize);
    r.add_host("glVertexAttrib1f", gles_impl::glVertexAttrib1f as usize);
    r.add_host("glVertexAttrib2fv", gles_impl::glVertexAttrib2fv as usize);
    r.add_host("glVertexAttrib3fv", gles_impl::glVertexAttrib3fv as usize);
    r.add_host("glVertexAttrib4fv", gles_impl::glVertexAttrib4fv as usize);
    r.add_host("glVertexAttribPointer", gles_impl::glVertexAttribPointer as usize);
    r.add_host("glViewport", gles_impl::glViewport as usize);
}

// ---- libandroid (NDK) minimal: ALooper / AAssetManager / ANativeWindow ----
#[allow(non_snake_case)]
pub mod libandroid_min {
    use super::*;
    // ---- AAssetManager backed by the loaded APK's zip entries ----
    // Flutter's APKAssetProvider opens "assets/flutter_assets/<asset>" via AAssetManager_open; the
    // apkrun host registers a zip-entry reader (`set_asset_reader`) that returns the file bytes.
    pub type AssetReader = fn(&str) -> Option<Vec<u8>>;
    static ASSET_READER: std::sync::OnceLock<AssetReader> = std::sync::OnceLock::new();
    pub fn set_asset_reader(f: AssetReader) { let _ = ASSET_READER.set(f); }
    static mut FAKE_ASSET_MGR: u64 = 0x3000;
    pub struct AAsset { data: Vec<u8> }
    pub unsafe extern "C" fn AAssetManager_fromJava(_env: *mut u8, _mgr: *mut u8) -> *mut u8 { &raw mut FAKE_ASSET_MGR as *mut u8 }
    pub unsafe extern "C" fn AAssetManager_open(_mgr: *mut u8, name: *const i8, _mode: i32) -> *mut u8 {
        if name.is_null() { return core::ptr::null_mut(); }
        let n = std::ffi::CStr::from_ptr(name).to_string_lossy().into_owned();
        let bytes = match ASSET_READER.get() { Some(f) => f(&n), None => None };
        if let Some(b) = bytes {
            let a = Box::new(AAsset { data: b });
            return Box::into_raw(a) as *mut u8;
        }
        core::ptr::null_mut()
    }
    pub unsafe extern "C" fn AAsset_close(a: *mut u8) { if !a.is_null() { drop(Box::from_raw(a as *mut AAsset)); } }
    pub unsafe extern "C" fn AAsset_getLength(a: *mut u8) -> i64 { if a.is_null() { return 0; } (*(a as *const AAsset)).data.len() as i64 }
    pub unsafe extern "C" fn AAsset_getBuffer(a: *mut u8) -> *const u8 { if a.is_null() { return core::ptr::null(); } (*(a as *const AAsset)).data.as_ptr() }
    pub unsafe extern "C" fn AAsset_isAllocated(_a: *mut u8) -> i32 { 1 }
    pub unsafe extern "C" fn AAsset_read(a: *mut u8, buf: *mut u8, count: usize) -> i32 {
        if a.is_null() || buf.is_null() { return -1; }
        let d = &(*(a as *const AAsset)).data;
        // AAsset_read uses the whole buffer (Flutter uses AAsset_getBuffer + getLength for AASSET_MODE_BUFFER).
        let n = count.min(d.len());
        core::ptr::copy_nonoverlapping(d.as_ptr(), buf, n);
        n as i32
    }

    // ---- real ALooper (needed by fml::MessageLoopAndroid: addFd(timerfd) + pollOnce(-1)) ----
    // A per-thread looper is a heap-allocated `Looper` (returned as *mut u8).  addFd records the
    // fd with its callback; pollOnce blocks in poll(2) until an fd is ready (or the timeout
    // expires / wake) and invokes the callback for callback-fds.  This is what lets Flutter's
    // task-runner threads run (timerfd rearm -> ALooper_pollOnce -> OnEventFired ->
    // RunExpiredTasksNow).
    #[repr(C)] pub struct PollFd { fd: i32, events: i16, revents: i16 }
    extern "C" { fn poll(fds: *mut PollFd, nfds: usize, timeout: i32) -> i32; }
    pub struct LooperEntry { fd: i32, ident: i32, events: i32, cb: *const u8, data: *mut u8 }
    pub struct Looper { entries: Vec<LooperEntry>, wake: bool }
    thread_local! { static TLS_LOOPER: std::cell::RefCell<*mut Looper> = std::cell::RefCell::new(core::ptr::null_mut()); }
    pub const ALOOPER_POLL_WAKE: i32 = -1;
    pub const ALOOPER_POLL_CALLBACK: i32 = -2;
    pub const ALOOPER_POLL_TIMEOUT: i32 = -3;
    pub const ALOOPER_POLL_ERROR: i32 = -4;
    pub const ALOOPER_EVENT_INPUT: i32 = 1;
    pub const ALOOPER_EVENT_OUTPUT: i32 = 2;
    pub const ALOOPER_EVENT_ERROR: i32 = 4;
    pub const ALOOPER_EVENT_HANGUP: i32 = 8;
    pub const ALOOPER_EVENT_INVALID: i32 = 16;

    pub unsafe extern "C" fn ALooper_forThread() -> *mut u8 { TLS_LOOPER.with(|c| *c.borrow()) as *mut u8 }
    pub unsafe extern "C" fn ALooper_prepare(_opts: i32) -> *mut u8 {
        TLS_LOOPER.with(|c| {
            let mut p = c.borrow_mut();
            if p.is_null() {
                let b = Box::new(Looper { entries: Vec::new(), wake: false });
                *p = Box::into_raw(b);
            }
            *p as *mut u8
        })
    }
    pub unsafe extern "C" fn ALooper_acquire(_l: *mut u8) { }
    pub unsafe extern "C" fn ALooper_release(_l: *mut u8) { }
    pub unsafe extern "C" fn ALooper_addFd(l: *mut u8, fd: i32, ident: i32, events: i32, cb: *const u8, data: *mut u8) -> i32 {
        if l.is_null() { return -1; }
        let lp = &mut *(l as *mut Looper);
        lp.entries.push(LooperEntry { fd, ident, events, cb, data });
        if std::env::var("ANDR_LOOPER_TRACE").is_ok() { eprintln!("[libandroid] ALooper_addFd fd={} ident={} events={} cb={:?}", fd, ident, events, cb); }
        1
    }
    pub unsafe extern "C" fn ALooper_removeFd(l: *mut u8, fd: i32) -> i32 {
        if l.is_null() { return 0; }
        let lp = &mut *(l as *mut Looper);
        let before = lp.entries.len();
        lp.entries.retain(|e| e.fd != fd);
        if lp.entries.len() != before { 1 } else { 0 }
    }
    unsafe fn looper_poll(l: *mut Looper, timeout: i32, out_fd: *mut i32, out_events: *mut i32, out_data: *mut *mut u8) -> i32 {
        let lp = &mut *l;
        loop {
            if lp.wake { lp.wake = false; return ALOOPER_POLL_WAKE; }
            let n = lp.entries.len();
            let mut fds: Vec<PollFd> = Vec::with_capacity(n);
            for e in lp.entries.iter() {
                let mut ev: i16 = 0;
                if e.events & ALOOPER_EVENT_INPUT != 0 { ev |= 0x001; }  // POLLIN
                if e.events & ALOOPER_EVENT_OUTPUT != 0 { ev |= 0x004; } // POLLOUT
                if e.events & ALOOPER_EVENT_ERROR != 0 { ev |= 0x008; }  // POLLERR
                if e.events & ALOOPER_EVENT_HANGUP != 0 { ev |= 0x010; } // POLLHUP
                fds.push(PollFd { fd: e.fd, events: ev, revents: 0 });
            }
            let t = if timeout < 0 { -1 } else { timeout };
            let r = poll(fds.as_mut_ptr(), n, t);
            if r < 0 { return ALOOPER_POLL_ERROR; }
            if r == 0 { return ALOOPER_POLL_TIMEOUT; }
            // deliver to all ready entries; prefer returning the first callback result
            let mut ret: i32 = ALOOPER_POLL_TIMEOUT;
            let mut i = 0;
            while i < n {
                let re = fds[i].revents;
                if re != 0 {
                    let e = &lp.entries[i];
                    let mut aev: i32 = 0;
                    if re & 0x001 != 0 { aev |= ALOOPER_EVENT_INPUT; }
                    if re & 0x004 != 0 { aev |= ALOOPER_EVENT_OUTPUT; }
                    if re & 0x008 != 0 { aev |= ALOOPER_EVENT_ERROR; }
                    if re & 0x010 != 0 { aev |= ALOOPER_EVENT_HANGUP; }
                    if re & 0x020 != 0 { aev |= ALOOPER_EVENT_INVALID; }
                    if e.ident == ALOOPER_POLL_CALLBACK && !e.cb.is_null() {
                        let cb: extern "C" fn(i32, i32, *mut u8) -> i32 = core::mem::transmute(e.cb);
                        let cc = cb(e.fd, aev, e.data);
                        if cc == 0 { lp.entries.remove(i); fds.remove(i); continue; }
                        if ret == ALOOPER_POLL_TIMEOUT { ret = ALOOPER_POLL_CALLBACK; }
                    } else {
                        if !out_fd.is_null() { *out_fd = e.fd; }
                        if !out_events.is_null() { *out_events = aev; }
                        if !out_data.is_null() { *out_data = e.data; }
                        return e.ident;
                    }
                }
                i += 1;
            }
            if ret != ALOOPER_POLL_TIMEOUT { return ret; }
            // all ready entries were callbacks that returned continue: loop again
        }
    }
    // NDK ABI note: ALooper_pollOnce/pollAll take (timeoutMillis, outFd, outEvents, outData)
    // only — they poll the *calling thread's* looper (no looper argument).
    pub unsafe extern "C" fn ALooper_pollOnce(timeout: i32, out_fd: *mut i32, out_events: *mut i32, out_data: *mut *mut u8) -> i32 {
        let l = {
            let p = TLS_LOOPER.with(|c| *c.borrow());
            if p.is_null() { ALooper_prepare(0) as *mut Looper } else { p }
        };
        looper_poll(l, timeout, out_fd, out_events, out_data)
    }
    pub unsafe extern "C" fn ALooper_pollAll(timeout: i32, out_fd: *mut i32, out_events: *mut i32, out_data: *mut *mut u8) -> i32 {
        ALooper_pollOnce(timeout, out_fd, out_events, out_data)
    }
    /// Pump the calling thread's ALooper once with a 0 timeout: invoke any ready fd callbacks
    /// (for fml::MessageLoopAndroid's timerfd -> OnEventFired -> RunExpiredTasksNow) and return
    /// the ALooper result (>=0 ident, -2 callback, -3 timeout).  Called from the andrulator main
    /// frame loop so the Flutter platform/UI task runner's MessageLoop makes progress.
    pub fn pump_current_looper() -> i32 {
        unsafe { ALooper_pollOnce(0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) }
    }
    pub unsafe extern "C" fn ALooper_wake(l: *mut u8) {
        if !l.is_null() { (*(l as *mut Looper)).wake = true; }
    }

    static mut FAKE_WINDOW: u64 = 0x2000;

    pub unsafe extern "C" fn ANativeWindow_fromSurface(_env: *mut u8, _surface: *mut u8) -> *mut u8 { &raw mut FAKE_WINDOW as *mut u8 }
    pub unsafe extern "C" fn ANativeWindow_release(_w: *mut u8) { }
    pub unsafe extern "C" fn ANativeWindow_lock(_w: *mut u8, _out: *mut u8, _dirty: *mut u8) -> i32 { -1 }
    pub unsafe extern "C" fn ANativeWindow_unlockAndPost(_w: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn ANativeWindow_getFormat(_w: *mut u8) -> i32 { 1 }
    pub unsafe extern "C" fn ANativeWindow_getWidth(_w: *mut u8) -> i32 { 360 }
    pub unsafe extern "C" fn ANativeWindow_getHeight(_w: *mut u8) -> i32 { 640 }

    // libc leftovers
    pub unsafe extern "C" fn sem_init(_s: *mut u8, _pshared: i32, _value: u32) -> i32 { 0 }
    pub unsafe extern "C" fn sem_destroy(_s: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn sem_wait(_s: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn sem_trywait(_s: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn sem_post(_s: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn ioctl(_fd: i32, _req: u64, _arg: u64) -> i32 { -1 }
    pub unsafe extern "C" fn setsid() -> i32 { 1 }
    pub unsafe extern "C" fn setpriority(_which: i32, _who: u32, _prio: i32) -> i32 { 0 }
    pub unsafe extern "C" fn sigemptyset(_set: *mut u64) -> i32 { if !_set.is_null() { *_set = 0; } 0 }
    pub unsafe extern "C" fn sigfillset(_set: *mut u64) -> i32 { if !_set.is_null() { *_set = !0; } 0 }
    pub unsafe extern "C" fn sigaddset(_set: *mut u64, sig: i32) -> i32 { if !_set.is_null() && sig > 0 && sig < 64 { *_set |= 1u64 << (sig - 1); } 0 }
    pub unsafe extern "C" fn pthread_condattr_init(_a: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn pthread_condattr_destroy(_a: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn pthread_condattr_setclock(_a: *mut u8, _c: i32) -> i32 { 0 }
    pub unsafe extern "C" fn pthread_attr_getstack(_a: *mut u8, _addr: *mut *mut u8, _size: *mut usize) -> i32 { if !_addr.is_null() { *_addr = core::ptr::null_mut(); } if !_size.is_null() { *_size = 1 << 20; } 0 }
    pub unsafe extern "C" fn iswlower_l(_c: u32, _l: *mut u8) -> i32 { 0 }
    pub unsafe extern "C" fn strtoll_l(_s: *const i8, _e: *mut *mut i8, _b: i32, _l: *mut u8) -> i64 { 0 }
    pub unsafe extern "C" fn strtoull_l(_s: *const i8, _e: *mut *mut i8, _b: i32, _l: *mut u8) -> u64 { 0 }
    pub unsafe extern "C" fn __cmsg_nxthdr(_m: *mut u8, _c: *mut u8) -> *mut u8 { core::ptr::null_mut() }
}

fn register_libandroid(r: &mut Resolver) {
    for (n, a) in [
        ("AAssetManager_fromJava", libandroid_min::AAssetManager_fromJava as usize),
        ("AAssetManager_open", libandroid_min::AAssetManager_open as usize),
        ("AAsset_close", libandroid_min::AAsset_close as usize),
        ("AAsset_getLength", libandroid_min::AAsset_getLength as usize),
        ("AAsset_getBuffer", libandroid_min::AAsset_getBuffer as usize),
        ("AAsset_isAllocated", libandroid_min::AAsset_isAllocated as usize),
        ("AAsset_read", libandroid_min::AAsset_read as usize),
        ("ALooper_forThread", libandroid_min::ALooper_forThread as usize),
        ("ALooper_prepare", libandroid_min::ALooper_prepare as usize),
        ("ALooper_acquire", libandroid_min::ALooper_acquire as usize),
        ("ALooper_release", libandroid_min::ALooper_release as usize),
        ("ALooper_addFd", libandroid_min::ALooper_addFd as usize),
        ("ALooper_removeFd", libandroid_min::ALooper_removeFd as usize),
        ("ALooper_pollOnce", libandroid_min::ALooper_pollOnce as usize),
        ("ALooper_pollAll", libandroid_min::ALooper_pollAll as usize),
        ("ALooper_wake", libandroid_min::ALooper_wake as usize),
        ("ANativeWindow_fromSurface", libandroid_min::ANativeWindow_fromSurface as usize),
        ("ANativeWindow_release", libandroid_min::ANativeWindow_release as usize),
        ("ANativeWindow_lock", libandroid_min::ANativeWindow_lock as usize),
        ("ANativeWindow_unlockAndPost", libandroid_min::ANativeWindow_unlockAndPost as usize),
        ("ANativeWindow_getFormat", libandroid_min::ANativeWindow_getFormat as usize),
        ("ANativeWindow_getWidth", libandroid_min::ANativeWindow_getWidth as usize),
        ("ANativeWindow_getHeight", libandroid_min::ANativeWindow_getHeight as usize),
        ("sem_init", libandroid_min::sem_init as usize),
        ("sem_destroy", libandroid_min::sem_destroy as usize),
        ("sem_wait", libandroid_min::sem_wait as usize),
        ("sem_trywait", libandroid_min::sem_trywait as usize),
        ("sem_post", libandroid_min::sem_post as usize),
        ("ioctl", libandroid_min::ioctl as usize),
        ("setsid", libandroid_min::setsid as usize),
        ("setpriority", libandroid_min::setpriority as usize),
        ("sigemptyset", libandroid_min::sigemptyset as usize),
        ("sigfillset", libandroid_min::sigfillset as usize),
        ("sigaddset", libandroid_min::sigaddset as usize),
        ("pthread_condattr_init", libandroid_min::pthread_condattr_init as usize),
        ("pthread_condattr_destroy", libandroid_min::pthread_condattr_destroy as usize),
        ("pthread_condattr_setclock", libandroid_min::pthread_condattr_setclock as usize),
        ("pthread_attr_getstack", libandroid_min::pthread_attr_getstack as usize),
        ("iswlower_l", libandroid_min::iswlower_l as usize),
        ("strtoll_l", libandroid_min::strtoll_l as usize),
        ("strtoull_l", libandroid_min::strtoull_l as usize),
        ("__cmsg_nxthdr", libandroid_min::__cmsg_nxthdr as usize),
    ] { r.add_host(n, a); }
}


/// Android NDK `eventfd_read(fd, value)` / `eventfd_write(fd, value)`.
#[no_mangle] pub extern "C" fn bionic_eventfd_read(_fd: i32, value: *mut u64) -> i32 { if !value.is_null() { unsafe { *value = 0; } } 0 }
#[no_mangle] pub extern "C" fn bionic_eventfd_write(_fd: i32, _value: u64) -> i32 { 0 }

#[no_mangle] pub extern "C" fn bionic_anw_set_buffers_geometry(_w: *mut u8, _width: i32, _height: i32, _format: i32) -> i32 { 0 }


/// Real glibc pthread_self() (Flutter/Dart pass this to glibc pthread_* APIs, so a fake TID
/// breaks them; bionic_pthread_self() remains the internal VM id for Java Thread).
#[no_mangle] pub extern "C" fn bionic_pthread_self_real() -> usize {
    extern "C" { fn pthread_self() -> usize; }
    unsafe { pthread_self() }
}
#[no_mangle] pub extern "C" fn bionic_pthread_setname_np(_thread: usize, _name: *const i8) -> i32 { 0 }


fn register_gles_real(r: &mut Resolver) {
    use gles_real as g;
    for (n, a) in [
        ("eglGetDisplay", g::eglGetDisplay as usize),
        ("eglInitialize", g::eglInitialize as usize),
        ("eglChooseConfig", g::eglChooseConfig as usize),
        ("eglCreateContext", g::eglCreateContext as usize),
        ("eglCreateWindowSurface", g::eglCreateWindowSurface as usize),
        ("eglCreatePbufferSurface", g::eglCreatePbufferSurface as usize),
        ("eglMakeCurrent", g::eglMakeCurrent as usize),
        ("eglSwapBuffers", g::eglSwapBuffers as usize),
        ("eglDestroyContext", g::eglDestroyContext as usize),
        ("eglDestroySurface", g::eglDestroySurface as usize),
        ("eglTerminate", g::eglTerminate as usize),
        ("eglGetError", g::eglGetError as usize),
        ("eglQueryString", g::eglQueryString as usize),
        ("eglQuerySurface", g::eglQuerySurface as usize),
        ("eglGetCurrentContext", g::eglGetCurrentContext as usize),
        ("eglGetCurrentDisplay", g::eglGetCurrentDisplay as usize),
        ("eglGetCurrentSurface", g::eglGetCurrentSurface as usize),
        ("eglGetProcAddress", g::eglGetProcAddress as usize),
        ("eglCreateImageKHR", g::eglCreateImageKHR as usize),
        ("eglDestroyImageKHR", g::eglDestroyImageKHR as usize),
        ("glGetString", g::glGetString as usize),
        ("glGetError", g::glGetError as usize),
        ("glClearColor", g::glClearColor as usize),
        ("glClear", g::glClear as usize),
        ("glViewport", g::glViewport as usize),
        ("glReadPixels", g::glReadPixels as usize),
        ("glCreateShader", g::glCreateShader as usize),
        ("glShaderSource", g::glShaderSource as usize),
        ("glCompileShader", g::glCompileShader as usize),
        ("glGetShaderiv", g::glGetShaderiv as usize),
        ("glGetShaderInfoLog", g::glGetShaderInfoLog as usize),
        ("glCreateProgram", g::glCreateProgram as usize),
        ("glAttachShader", g::glAttachShader as usize),
        ("glBindAttribLocation", g::glBindAttribLocation as usize),
        ("glLinkProgram", g::glLinkProgram as usize),
        ("glGetProgramiv", g::glGetProgramiv as usize),
        ("glGetProgramInfoLog", g::glGetProgramInfoLog as usize),
        ("glUseProgram", g::glUseProgram as usize),
        ("glGetUniformLocation", g::glGetUniformLocation as usize),
        ("glGetAttribLocation", g::glGetAttribLocation as usize),
        ("glUniform1f", g::glUniform1f as usize),
        ("glUniform1i", g::glUniform1i as usize),
        ("glUniform2f", g::glUniform2f as usize),
        ("glUniform3f", g::glUniform3f as usize),
        ("glUniform4f", g::glUniform4f as usize),
        ("glUniform1fv", g::glUniform1fv as usize),
        ("glUniform2fv", g::glUniform2fv as usize),
        ("glUniform3fv", g::glUniform3fv as usize),
        ("glUniform4fv", g::glUniform4fv as usize),
        ("glUniformMatrix4fv", g::glUniformMatrix4fv as usize),
        ("glVertexAttribPointer", g::glVertexAttribPointer as usize),
        ("glEnableVertexAttribArray", g::glEnableVertexAttribArray as usize),
        ("glDisableVertexAttribArray", g::glDisableVertexAttribArray as usize),
        ("glDrawArrays", g::glDrawArrays as usize),
        ("glGenTextures", g::glGenTextures as usize),
        ("glDeleteTextures", g::glDeleteTextures as usize),
        ("glBindTexture", g::glBindTexture as usize),
        ("glActiveTexture", g::glActiveTexture as usize),
        ("glTexImage2D", g::glTexImage2D as usize),
        ("glTexParameteri", g::glTexParameteri as usize),
        ("glEnable", g::glEnable as usize),
        ("glDisable", g::glDisable as usize),
        ("glDepthFunc", g::glDepthFunc as usize),
        ("glDepthMask", g::glDepthMask as usize),
        ("glBlendFunc", g::glBlendFunc as usize),
        ("glFinish", g::glFinish as usize),
        ("glFlush", g::glFlush as usize),
        ("glGetIntegerv", g::glGetIntegerv as usize),
        ("glScissor", g::glScissor as usize),
        ("glPixelStorei", g::glPixelStorei as usize),
        ("glBindBuffer", g::glBindBuffer as usize),
        ("glBindFramebuffer", g::glBindFramebuffer as usize),
        ("glBindRenderbuffer", g::glBindRenderbuffer as usize),
        ("glBlendEquation", g::glBlendEquation as usize),
        ("glBufferData", g::glBufferData as usize),
        ("glBufferSubData", g::glBufferSubData as usize),
        ("glCheckFramebufferStatus", g::glCheckFramebufferStatus as usize),
        ("glColorMask", g::glColorMask as usize),
        ("glDeleteBuffers", g::glDeleteBuffers as usize),
        ("glDeleteFramebuffers", g::glDeleteFramebuffers as usize),
        ("glDeleteProgram", g::glDeleteProgram as usize),
        ("glDeleteRenderbuffers", g::glDeleteRenderbuffers as usize),
        ("glDeleteShader", g::glDeleteShader as usize),
        ("glDrawElements", g::glDrawElements as usize),
        ("glFramebufferRenderbuffer", g::glFramebufferRenderbuffer as usize),
        ("glFramebufferTexture2D", g::glFramebufferTexture2D as usize),
        ("glGenBuffers", g::glGenBuffers as usize),
        ("glGenFramebuffers", g::glGenFramebuffers as usize),
        ("glGenRenderbuffers", g::glGenRenderbuffers as usize),
        ("glGenerateMipmap", g::glGenerateMipmap as usize),
        ("glGetBufferParameteriv", g::glGetBufferParameteriv as usize),
        ("glGetRenderbufferParameteriv", g::glGetRenderbufferParameteriv as usize),
        ("glGetShaderPrecisionFormat", g::glGetShaderPrecisionFormat as usize),
        ("glIsTexture", g::glIsTexture as usize),
        ("glRenderbufferStorage", g::glRenderbufferStorage as usize),
        ("glTexParameterf", g::glTexParameterf as usize),
        ("glTexParameterfv", g::glTexParameterfv as usize),
        ("glTexParameteriv", g::glTexParameteriv as usize),
        ("glTexSubImage2D", g::glTexSubImage2D as usize),
        ("glUniform1iv", g::glUniform1iv as usize),
        ("glUniform2i", g::glUniform2i as usize),
        ("glUniform2iv", g::glUniform2iv as usize),
        ("glUniform3i", g::glUniform3i as usize),
        ("glUniform3iv", g::glUniform3iv as usize),
        ("glUniform4i", g::glUniform4i as usize),
        ("glUniform4iv", g::glUniform4iv as usize),
        ("glUniformMatrix2fv", g::glUniformMatrix2fv as usize),
        ("glUniformMatrix3fv", g::glUniformMatrix3fv as usize),
        ("glBlendColor", g::glBlendColor as usize),
        ("glClearStencil", g::glClearStencil as usize),
        ("glCompressedTexImage2D", g::glCompressedTexImage2D as usize),
        ("glCompressedTexSubImage2D", g::glCompressedTexSubImage2D as usize),
        ("glCopyTexSubImage2D", g::glCopyTexSubImage2D as usize),
        ("glCullFace", g::glCullFace as usize),
        ("glEGLImageTargetTexture2DOES", g::glEGLImageTargetTexture2DOES as usize),
        ("glFrontFace", g::glFrontFace as usize),
        ("glGetFramebufferAttachmentParameteriv", g::glGetFramebufferAttachmentParameteriv as usize),
        ("glLineWidth", g::glLineWidth as usize),
        ("glStencilFunc", g::glStencilFunc as usize),
        ("glStencilFuncSeparate", g::glStencilFuncSeparate as usize),
        ("glStencilMask", g::glStencilMask as usize),
        ("glStencilMaskSeparate", g::glStencilMaskSeparate as usize),
        ("glStencilOp", g::glStencilOp as usize),
        ("glStencilOpSeparate", g::glStencilOpSeparate as usize),
        ("glVertexAttrib1f", g::glVertexAttrib1f as usize),
        ("glVertexAttrib2fv", g::glVertexAttrib2fv as usize),
        ("glVertexAttrib3fv", g::glVertexAttrib3fv as usize),
        ("glVertexAttrib4fv", g::glVertexAttrib4fv as usize),
    ] { r.add_host(n, a); }
}


/// P2: register the minimal Vulkan entry points (dlopen libvulkan.so.1) so real APKs that import
/// `libvulkan.so` symbols resolve through the Android ELF loader.
fn register_vulkan(r: &mut Resolver) {
    use vulkan_min as v;
    for (n, a) in [
        ("vkGetInstanceProcAddr", v::vkGetInstanceProcAddr as usize),
        ("vkGetDeviceProcAddr", v::vkGetDeviceProcAddr as usize),
        ("vkCreateInstance", v::vkCreateInstance as usize),
        ("vkDestroyInstance", v::vkDestroyInstance as usize),
        ("vkEnumeratePhysicalDevices", v::vkEnumeratePhysicalDevices as usize),
        ("vkGetPhysicalDeviceProperties", v::vkGetPhysicalDeviceProperties as usize),
        ("vkGetPhysicalDeviceFeatures", v::vkGetPhysicalDeviceFeatures as usize),
        ("vkGetPhysicalDeviceQueueFamilyProperties", v::vkGetPhysicalDeviceQueueFamilyProperties as usize),
        ("vkGetPhysicalDeviceMemoryProperties", v::vkGetPhysicalDeviceMemoryProperties as usize),
        ("vkGetPhysicalDeviceFormatProperties", v::vkGetPhysicalDeviceFormatProperties as usize),
        ("vkEnumerateDeviceExtensionProperties", v::vkEnumerateDeviceExtensionProperties as usize),
        ("vkEnumerateInstanceExtensionProperties", v::vkEnumerateInstanceExtensionProperties as usize),
        ("vkEnumerateInstanceLayerProperties", v::vkEnumerateInstanceLayerProperties as usize),
        ("vkCreateDevice", v::vkCreateDevice as usize),
        ("vkDestroyDevice", v::vkDestroyDevice as usize),
        ("vkGetDeviceQueue", v::vkGetDeviceQueue as usize),
        ("vkDeviceWaitIdle", v::vkDeviceWaitIdle as usize),
        ("vkQueueWaitIdle", v::vkQueueWaitIdle as usize),
        ("vkQueueSubmit", v::vkQueueSubmit as usize),
        ("vkCreateCommandPool", v::vkCreateCommandPool as usize),
        ("vkDestroyCommandPool", v::vkDestroyCommandPool as usize),
        ("vkAllocateCommandBuffers", v::vkAllocateCommandBuffers as usize),
        ("vkFreeCommandBuffers", v::vkFreeCommandBuffers as usize),
        ("vkBeginCommandBuffer", v::vkBeginCommandBuffer as usize),
        ("vkEndCommandBuffer", v::vkEndCommandBuffer as usize),
        ("vkResetCommandBuffer", v::vkResetCommandBuffer as usize),
        ("vkCreateBuffer", v::vkCreateBuffer as usize),
        ("vkDestroyBuffer", v::vkDestroyBuffer as usize),
        ("vkGetBufferMemoryRequirements", v::vkGetBufferMemoryRequirements as usize),
        ("vkBindBufferMemory", v::vkBindBufferMemory as usize),
        ("vkCreateImage", v::vkCreateImage as usize),
        ("vkDestroyImage", v::vkDestroyImage as usize),
        ("vkGetImageMemoryRequirements", v::vkGetImageMemoryRequirements as usize),
        ("vkBindImageMemory", v::vkBindImageMemory as usize),
        ("vkAllocateMemory", v::vkAllocateMemory as usize),
        ("vkFreeMemory", v::vkFreeMemory as usize),
        ("vkMapMemory", v::vkMapMemory as usize),
        ("vkUnmapMemory", v::vkUnmapMemory as usize),
        ("vkCreateFence", v::vkCreateFence as usize),
        ("vkDestroyFence", v::vkDestroyFence as usize),
        ("vkWaitForFences", v::vkWaitForFences as usize),
        ("vkResetFences", v::vkResetFences as usize),
        ("vkCreateSemaphore", v::vkCreateSemaphore as usize),
        ("vkDestroySemaphore", v::vkDestroySemaphore as usize),
        ("vkCreateEvent", v::vkCreateEvent as usize),
        ("vkDestroyEvent", v::vkDestroyEvent as usize),
        ("vkCreateShaderModule", v::vkCreateShaderModule as usize),
        ("vkDestroyShaderModule", v::vkDestroyShaderModule as usize),
        ("vkCreatePipelineLayout", v::vkCreatePipelineLayout as usize),
        ("vkDestroyPipelineLayout", v::vkDestroyPipelineLayout as usize),
        ("vkCreateRenderPass", v::vkCreateRenderPass as usize),
        ("vkDestroyRenderPass", v::vkDestroyRenderPass as usize),
        ("vkCreateFramebuffer", v::vkCreateFramebuffer as usize),
        ("vkDestroyFramebuffer", v::vkDestroyFramebuffer as usize),
        ("vkCreateImageView", v::vkCreateImageView as usize),
        ("vkDestroyImageView", v::vkDestroyImageView as usize),
        ("vkCreateSampler", v::vkCreateSampler as usize),
        ("vkDestroySampler", v::vkDestroySampler as usize),
        ("vkCreateGraphicsPipelines", v::vkCreateGraphicsPipelines as usize),
        ("vkDestroyPipeline", v::vkDestroyPipeline as usize),
        ("vkCreateDescriptorSetLayout", v::vkCreateDescriptorSetLayout as usize),
        ("vkDestroyDescriptorSetLayout", v::vkDestroyDescriptorSetLayout as usize),
        ("vkCreateDescriptorPool", v::vkCreateDescriptorPool as usize),
        ("vkDestroyDescriptorPool", v::vkDestroyDescriptorPool as usize),
        ("vkAllocateDescriptorSets", v::vkAllocateDescriptorSets as usize),
        ("vkUpdateDescriptorSets", v::vkUpdateDescriptorSets as usize),
        ("vkCreatePipelineCache", v::vkCreatePipelineCache as usize),
        ("vkDestroyPipelineCache", v::vkDestroyPipelineCache as usize),
        ("vkCreateBufferView", v::vkCreateBufferView as usize),
        ("vkDestroyBufferView", v::vkDestroyBufferView as usize),
        ("vkCmdPipelineBarrier", v::vkCmdPipelineBarrier as usize),
        ("vkCmdCopyBuffer", v::vkCmdCopyBuffer as usize),
        ("vkCmdCopyBufferToImage", v::vkCmdCopyBufferToImage as usize),
        ("vkCmdCopyImageToBuffer", v::vkCmdCopyImageToBuffer as usize),
        ("vkCmdBeginRenderPass", v::vkCmdBeginRenderPass as usize),
        ("vkCmdEndRenderPass", v::vkCmdEndRenderPass as usize),
        ("vkCmdBindPipeline", v::vkCmdBindPipeline as usize),
        ("vkCmdDraw", v::vkCmdDraw as usize),
        ("vkCmdDrawIndexed", v::vkCmdDrawIndexed as usize),
        ("vkCmdSetViewport", v::vkCmdSetViewport as usize),
        ("vkCmdSetScissor", v::vkCmdSetScissor as usize),
        ("vkCmdBindVertexBuffers", v::vkCmdBindVertexBuffers as usize),
        ("vkCmdBindIndexBuffer", v::vkCmdBindIndexBuffer as usize),
        ("vkCmdBindDescriptorSets", v::vkCmdBindDescriptorSets as usize),
        ("vkCmdPushConstants", v::vkCmdPushConstants as usize),
        ("vkCmdClearColorImage", v::vkCmdClearColorImage as usize),
    ] { r.add_host(n, a); }
}
