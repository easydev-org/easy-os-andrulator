//! DEX interpreter and object model.
//!
//! Values live in a Rust-managed arena: references are small indices (never raw
//! pointers), so there is no guest address space, no mmap, no ELF loader and no
//! Linux syscall anywhere in this VM.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::dex::{ClassDef, CodeItem, Dex, MethodId, Proto};

pub type Ref = u32;
pub const NULL: Ref = 0;

#[derive(Debug, Clone)]
pub enum VmError {
    /// Uncaught guest exception (reference to a Throwable-like object).
    Throw(Ref),
    /// Fatal VM/runtime error with a diagnostic message.
    Fatal(String),
}

impl VmError {
    pub fn msg(&self) -> String {
        match self {
            VmError::Throw(_) => String::from("uncaught exception"),
            VmError::Fatal(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Val {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Ref(Ref),
}

impl Val {
    pub fn as_int(self) -> i32 {
        match self {
            Val::Int(v) => v,
            Val::Long(v) => v as i32,
            Val::Float(v) => v as i32,
            Val::Double(v) => v as i32,
            Val::Ref(r) => r as i32,
        }
    }
    pub fn as_long(self) -> i64 {
        match self {
            Val::Int(v) => v as i64,
            Val::Long(v) => v,
            Val::Float(v) => v as i64,
            Val::Double(v) => v as i64,
            Val::Ref(r) => r as i64,
        }
    }
    pub fn as_float(self) -> f32 {
        // DEX registers are untyped: a float constant loaded by const/high16
        // arrives as an Int holding the raw IEEE-754 bits, so reinterpret.
        match self {
            Val::Float(v) => v,
            Val::Int(v) => f32::from_bits(v as u32),
            Val::Long(v) => f32::from_bits(v as u32),
            Val::Double(v) => v as f32,
            Val::Ref(r) => f32::from_bits(r),
        }
    }
    pub fn as_double(self) -> f64 {
        match self {
            Val::Double(v) => v,
            Val::Float(v) => v as f64,
            Val::Int(v) => f64::from_bits(v as u32 as u64),
            Val::Long(v) => f64::from_bits(v as u64),
            Val::Ref(r) => f64::from_bits(r as u64),
        }
    }
    pub fn as_ref(self) -> Ref {
        match self {
            Val::Ref(r) => r,
            Val::Int(v) => v as u32,
            Val::Long(v) => v as u32,
            _ => NULL,
        }
    }
    pub fn default_for(desc: &str) -> Val {
        match desc {
            "J" => Val::Long(0),
            "F" => Val::Float(0.0),
            "D" => Val::Double(0.0),
            "L" | "[" => Val::Ref(NULL),
            _ => {
                if desc.starts_with('L') || desc.starts_with('[') { Val::Ref(NULL) } else { Val::Int(0) }
            }
        }
    }
}

/// Host services supplied by the environment (easyos backend, tests).
pub trait Host {
    fn display_width(&mut self) -> i32 { crate::android::FB_W as i32 }
    fn display_height(&mut self) -> i32 { crate::android::FB_H as i32 }
    fn display_density_dpi(&mut self) -> i32 { 160 }
    fn log(&mut self, tag: &str, msg: &str);
    fn create_view(&mut self, width: i32, height: i32) -> i64;
    fn render_view(&mut self, handle: i64) -> bool;
    fn draw_rect(&mut self, handle: i64, l: i32, t: i32, r: i32, b: i32);
    /// String resource lookup from the installed APK's resources.arsc.
    fn get_string(&mut self, _res_id: u32) -> Option<alloc::string::String> { None }
    /// Color resource lookup (ARGB).
    fn get_color(&mut self, _res_id: u32) -> Option<u32> { None }
    /// Monotonic millisecond clock for message queues / uptime APIs.
    fn now_ms(&mut self) -> i64 { 0 }
    /// Wall-clock milliseconds since the Unix epoch (System.currentTimeMillis).
    fn wall_ms(&mut self) -> i64 { 1_700_000_000_000 }
    /// Block the calling task for `ms` milliseconds (used by delayed message
    /// waits and Animator/Choreographer pacing). Default: no-op.
    fn sleep_ms(&mut self, _ms: i64) {}
    /// Read an environment/argv argument from the launcher (e.g. input script).
    fn arg(&mut self, _idx: usize) -> Option<String> { None }
    /// Pop the next touch event (phase 0=down, 1=up, x, y) queued by the host.
    fn next_input(&mut self) -> Option<(i32, f32, f32)> { None }
    /// Load a persisted SharedPreferences blob for (package, name).
    /// Text runs drawn in the current frame (x, y, text) for snapshot tooling.
    fn snapshot_texts(&mut self) -> Vec<String> { Vec::new() }
    fn prefs_load(&mut self, _pkg: &str, _name: &str) -> Option<String> { None }
    /// Persist a SharedPreferences blob for (package, name).
    fn prefs_save(&mut self, _pkg: &str, _name: &str, _data: &str) -> bool { false }
    /// Cross-app launch: run another installed app's launcher activity in a
    /// separate app context and return its result string (None if unknown).
    fn start_app(&mut self, _component: &str, _intent: &str) -> Option<String> { None }
    /// Record a notification (system notification list).
    fn notify_post(&mut self, _pkg: &str, _text: &str) -> bool { false }
    /// Cross-process startService: schedule/start a service in its own
    /// package process. Returns a result summary (e.g. "started:pkg/.Svc").
    fn start_service(&mut self, _component: &str, _intent: &str) -> Option<String> { None }
    /// Cross-process stopService.
    fn stop_service(&mut self, _component: &str) -> Option<String> { None }
    // ---- resource table hooks (resources.arsc) ----
    /// Resolve a resource id to (type, data, string), following references.
    fn res_value(&mut self, _id: u32) -> Option<(u8, u32, String)> { None }
    /// Complex entry (style/theme/array): (parent_id, [(attr_id, type, data)]).
    fn res_bag(&mut self, _id: u32) -> Option<(u32, Vec<(u32, u8, u32)>)> { None }
    fn res_raw_string(&mut self, _idx: u32) -> Option<alloc::string::String> { None }
    /// Resolve a plurals resource (`getQuantityString`) for the given quantity.
    fn res_plural(&mut self, _id: u32, _quantity: i32) -> Option<alloc::string::String> { None }
    /// (type_name, entry_name) of a resource id.
    fn res_info(&mut self, _id: u32) -> Option<(String, String)> { None }
    /// Find a resource id by (type, entry name).
    fn res_find(&mut self, _typ: &str, _name: &str) -> Option<u32> { None }
    /// Raw bytes of a file-backed resource (layout/xml/drawable/...).
    fn res_file(&mut self, _id: u32) -> Option<Vec<u8>> { None }
    /// Classpath resource (APK zip entry) lookup for Class.getResource / URL.openStream.
    fn class_resource(&mut self, _name: &str) -> Option<Vec<u8>> { None }
    /// Pre-parsed layout tree for a layout resource id (line-based encoding).
    fn res_layout(&mut self, _id: u32) -> Option<String> { None }
    /// Read an APK asset by path relative to assets/ (e.g. "default_repos.json").
    fn asset_open(&mut self, _name: &str) -> Option<Vec<u8>> { None }
    /// List asset entries directly under `path` (relative to assets/), sorted.
    fn asset_list(&mut self, _path: &str) -> Vec<String> { Vec::new() }
    /// Initial theme style resource id from the app manifest.
    fn theme_res_id(&mut self) -> u32 { 0 }
    /// ServiceLoader providers from META-INF/services/<interface>.
    fn service_providers(&mut self, _interface: &str) -> Vec<String> { Vec::new() }
    /// Draw a filled rect with an ARGB colour on a view/framebuffer handle.
    fn draw_rect_color(&mut self, handle: i64, l: i32, t: i32, r: i32, b: i32, color: u32) {
        let _ = color; self.draw_rect(handle, l, t, r, b);
    }
    /// Draw a filled circle with an ARGB colour.
    fn draw_circle_color(&mut self, _handle: i64, _cx: i32, _cy: i32, _radius: i32, _color: u32) {}
    /// Blit an ARGB bitmap (width*height pixels) at (x, y), optional scaling to (dw, dh).
    fn draw_bitmap(&mut self, _handle: i64, _pixels: &[u32], _w: i32, _h: i32, _x: i32, _y: i32, _dw: i32, _dh: i32) {}
    /// Fill the whole target with an ARGB colour.
    fn clear_color(&mut self, _handle: i64, _color: u32) {}
    /// Move/resize a view's framebuffer rectangle.
    fn set_frame(&mut self, _handle: i64, _l: i32, _t: i32, _r: i32, _b: i32) {}
    /// Set a view's background colour (drawn as part of the view's layer).
    fn set_color(&mut self, _handle: i64, _color: u32) {}
    /// Draw a text run at baseline (x, y) with an ARGB colour and text size.
    fn draw_text(&mut self, _handle: i64, _x: i32, _y: i32, _color: u32, _text: &str, _size: f32) {}
    /// Measure the advance width of a text run at `size` in pixels.
    fn measure_text(&mut self, _text: &str, size: f32) -> f32 {
        // Generic fallback when a host has no font: average glyph width.
        _text.chars().count() as f32 * size * 0.6
    }
    /// Font metrics at `size`: (ascent positive, descent positive, line height).
    fn text_metrics(&mut self, size: f32) -> (f32, f32, f32) {
        (size * 0.8, size * 0.2, size * 1.2)
    }
    /// Index of the first character of `text[start..end]` whose prefix width
    /// exceeds `max_width` (or end). Returns (count, prefix width).
    fn break_text(&mut self, text: &str, start: usize, end: usize, max_width: f32, size: f32) -> (usize, f32) {
        let mut w = 0.0f32;
        let mut n = 0usize;
        for ch in text.chars().skip(start).take(end.saturating_sub(start)) {
            let cw = size * 0.6;
            if w + cw > max_width && n > 0 { break; }
            w += cw;
            n += 1;
        }
        (n, w)
    }
    // ---- host filesystem ----
    fn fs_exists(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_is_file(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_is_dir(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_len(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn fs_mtime(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn fs_mkdir(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_mkdirs(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_delete(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_create_new_file(&mut self, path: &str) -> bool { let _ = path; false }
    fn fs_list(&mut self, path: &str) -> Vec<String> { let _ = path; Vec::new() }
    fn fs_read(&mut self, path: &str) -> Option<Vec<u8>> { let _ = path; None }
    fn fs_write(&mut self, path: &str, append: bool, data: &[u8]) -> bool { let _ = (path, append, data); false }
    fn fs_rename(&mut self, from: &str, to: &str) -> bool { let _ = (from, to); false }
    // ---- host SQLite ----
    fn sqlite_open(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn sqlite_close(&mut self, handle: i64) { let _ = handle; }
    fn sqlite_exec(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlExecResult, String> {
        let _ = (handle, sql, args);
        Err(String::from("sqlite not available on this host"))
    }
    fn sqlite_query(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlResult, String> {
        let _ = (handle, sql, args);
        Err(String::from("sqlite not available on this host"))
    }
    // ---- host prepared-statement SQLite (androidx.sqlite bundled driver) ----
    /// Prepare `sql` on connection `db`; returns a statement handle > 0 or 0.
    fn sqlite_prepare(&mut self, _db: i64, _sql: &str) -> i64 { 0 }
    /// Step: 1 = row ready, 0 = done, -1 = error. `Err(msg)` also signals error.
    fn sqlite_step(&mut self, _stmt: i64) -> i32 { -1 }
    /// Reset a statement for re-execution (sqlite3_reset). Returns true on ok.
    fn sqlite_reset(&mut self, _stmt: i64) -> bool { false }
    /// Finalize/close a prepared statement.
    fn sqlite_finalize(&mut self, _stmt: i64) {}
    fn sqlite_column_count(&mut self, _stmt: i64) -> i32 { 0 }
    fn sqlite_column_name(&mut self, _stmt: i64, _idx: i32) -> String { String::new() }
    fn sqlite_column_type(&mut self, _stmt: i64, _idx: i32) -> i32 { 0 }
    fn sqlite_column_long(&mut self, _stmt: i64, _idx: i32) -> i64 { 0 }
    fn sqlite_column_double(&mut self, _stmt: i64, _idx: i32) -> f64 { 0.0 }
    fn sqlite_column_text(&mut self, _stmt: i64, _idx: i32) -> Option<String> { None }
    fn sqlite_column_blob(&mut self, _stmt: i64, _idx: i32) -> Option<Vec<u8>> { None }
    fn sqlite_bind_null(&mut self, _stmt: i64, _idx: i32) -> bool { false }
    fn sqlite_bind_long(&mut self, _stmt: i64, _idx: i32, _v: i64) -> bool { false }
    fn sqlite_bind_double(&mut self, _stmt: i64, _idx: i32, _v: f64) -> bool { false }
    fn sqlite_bind_text(&mut self, _stmt: i64, _idx: i32, _v: &str) -> bool { false }
    fn sqlite_bind_blob(&mut self, _stmt: i64, _idx: i32, _v: &[u8]) -> bool { false }
    fn sqlite_clear_bindings(&mut self, _stmt: i64) -> bool { false }
    /// Whether the connection is currently inside a transaction.
    fn sqlite_in_transaction(&mut self, _db: i64) -> bool { false }
    /// sqlite3_threadsafe() constant (2 = multi-thread).
    fn sqlite_threadsafe_mode(&mut self) -> i32 { 2 }
    // ---- host networking (java.net.Socket / TLS) ----
    /// Open a TCP connection to host:port (with timeout ms). Returns a handle > 0
    /// or a negative error code (-1 connect failed, -2 timeout, -3 unknown host).
    fn net_connect(&mut self, _host: &str, _port: i32, _timeout_ms: i32) -> i64 { -1 }
    /// Read up to `max` bytes from a connection. Returns bytes read (>0), 0 on
    /// EOF, or -1 on error.
    fn net_read(&mut self, _handle: i64, _buf: &mut [u8]) -> i32 { -1 }
    /// Write bytes to a connection. Returns bytes written (>=0) or -1 on error.
    fn net_write(&mut self, _handle: i64, _data: &[u8]) -> i32 { -1 }
    /// Close a connection handle.
    fn net_close(&mut self, _handle: i64) { let _ = _handle; }
    /// Resolve a hostname to one or more IP addresses (as 4- or 16-byte vectors).
    fn net_resolve(&mut self, _host: &str) -> Vec<Vec<u8>> { Vec::new() }
    /// Start a TLS handshake over an existing TCP handle for `host`. Returns
    /// true on success; the same handle is then used for encrypted I/O.
    fn net_tls_start(&mut self, _handle: i64, _host: &str) -> bool { false }
    /// TLS session info after a successful handshake: (protocol, cipher_suite,
    /// peer certificate chain in DER).
    fn net_tls_info(&mut self, _handle: i64) -> Option<(String, String, Vec<Vec<u8>>)> { None }
    /// Verify a PKCS#7 signed-data block `sig_der` over detached content
    /// `sf_data`; return the signer certificate DER bytes on success.
    fn jar_verify(&mut self, _sig_der: &[u8], _sf_data: &[u8]) -> Option<Vec<Vec<u8>>> { None }
    /// Load an APK/JNI native library by name (e.g. "ssl" -> lib/x86_64/libssl.so).
    fn native_load_library(&mut self, _name: &str) -> bool { false }
    /// Resolve a JNI symbol (JNI_OnLoad, Java_pkg_Cls_method, ...) in loaded native libraries.
    fn native_lookup_symbol(&mut self, _name: &str) -> Option<usize> { None }
    /// Debug output (stderr) for diagnostics that must be visible even if the process aborts.
    fn debug_log(&mut self, _msg: &str) {}
    /// Pump the calling thread's Android ALooper once (non-blocking); returns the ALooper result.
    fn pump_platform_looper(&mut self) -> i32 { -3 }
    /// Decode an audio file through the host's decoder backend (e.g. libsndfile):
    /// returns (sample_rate, channels, pcm16_le) or None when unavailable.
    fn media_decode_audio(&mut self, _path: &str) -> Option<(i32, i32, Vec<u8>)> { None }
    /// Decode the first video frame of a clip (e.g. libvpx VP8): returns (w, h, rgba).
    fn media_decode_video(&mut self, _path: &str) -> Option<(u32, u32, Vec<u8>)> { None }
    /// Decode all frames of a clip: returns (w, h, [rgba per frame]).
    fn media_decode_video_frames(&mut self, _path: &str) -> Option<(u32, u32, Vec<Vec<u8>>)> { None }
    /// Binder transaction to a service in another process: (service "pkg/.Cls", code, marshalled
    /// Parcel bytes) -> marshalled reply Parcel bytes.
    fn binder_transact(&mut self, _service: &str, _code: i32, _data: &[u8]) -> Option<Vec<u8>> { None }
    /// MediaExtractor sample list for a container path (IVF/WebM): (pts_ms, keyframe, payload).
    fn media_extract_samples(&mut self, _path: &str) -> Option<Vec<(i64, bool, Vec<u8>)>> { None }
    /// Concurrent Binder transactions to one service: (service, codes, request parcels) ->
    /// per-transaction reply parcels (None on failure).
    fn binder_transact_batch(&mut self, _service: &str, _codes: &[i32], _datas: &[Vec<u8>]) -> Option<Vec<Option<Vec<u8>>>> { None }
}

/// Host-side native shared-object provider for `System.loadLibrary` (JNI `.so` files).
/// The default host has none; `apkrun` backs this with `andrelf` + `andrebionic`.
pub trait NativeLibHost {
    /// Map `lib<name>.so` / `<name>` from the APK's `lib/x86_64` into the process.
    fn load(&mut self, name: &str) -> bool;
    /// Resolve a symbol (JNI_OnLoad, Java_*, ...) across loaded libraries.
    fn lookup(&mut self, name: &str) -> Option<usize>;
    /// True when a library has already been loaded.
    fn is_loaded(&self, name: &str) -> bool;
}

/// Host-side networking provider (TCP + TLS sockets). The VM itself has no OS
/// syscalls; `java.net.Socket` and `javax.net.ssl.SSLSocket` delegate here.
pub trait NetHost {
    /// Connect to host:port with timeout (ms). Returns handle > 0 or a negative
    /// error code: -1 connect failed, -2 timeout, -3 unknown host.
    fn connect(&mut self, host: &str, port: i32, timeout_ms: i32) -> i64 { let _ = (host, port, timeout_ms); -1 }
    fn read(&mut self, handle: i64, buf: &mut [u8]) -> i32 { let _ = (handle, buf); -1 }
    fn write(&mut self, handle: i64, data: &[u8]) -> i32 { let _ = (handle, data); -1 }
    fn close(&mut self, handle: i64) { let _ = handle; }
    fn resolve(&mut self, host: &str) -> Vec<Vec<u8>> { let _ = host; Vec::new() }
    fn tls_start(&mut self, handle: i64, host: &str) -> bool { let _ = (handle, host); false }
    fn tls_info(&mut self, handle: i64) -> Option<(String, String, Vec<Vec<u8>>)> { let _ = handle; None }
    /// Verify a PKCS#7 signed-data block over detached content; return signer cert DER(s).
    fn jar_verify(&mut self, sig_der: &[u8], sf_data: &[u8]) -> Option<Vec<Vec<u8>>> { let _ = (sig_der, sf_data); None }
}

/// SQLite bind argument (host-backed SQLite implementation).
#[derive(Clone, Debug)]
pub enum SqlArg {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
}

/// SQLite result cell value.
#[derive(Clone, Debug)]
pub enum SqlVal {
    Null,
    Int(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
}

pub struct SqlResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<SqlVal>>,
}

pub struct SqlExecResult {
    pub changes: i64,
    pub last_insert_rowid: i64,
}

/// Host-side filesystem provider (the VM itself has no OS syscalls).
pub trait FsHost {
    fn exists(&mut self, path: &str) -> bool { let _ = path; false }
    fn is_file(&mut self, path: &str) -> bool { let _ = path; false }
    fn is_dir(&mut self, path: &str) -> bool { let _ = path; false }
    fn len(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn mtime(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn mkdir(&mut self, path: &str) -> bool { let _ = path; false }
    fn mkdirs(&mut self, path: &str) -> bool { let _ = path; false }
    fn delete(&mut self, path: &str) -> bool { let _ = path; false }
    fn create_new_file(&mut self, path: &str) -> bool { let _ = path; false }
    fn list(&mut self, path: &str) -> Vec<String> { let _ = path; Vec::new() }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> { let _ = path; None }
    fn write(&mut self, path: &str, append: bool, data: &[u8]) -> bool { let _ = (path, append, data); false }
    fn rename(&mut self, from: &str, to: &str) -> bool { let _ = (from, to); false }
}

/// Host-side SQLite provider. The clean-room VM calls into the host for
/// database storage; hosts may implement this with any embedded engine.
pub trait SqliteHost {
    fn open(&mut self, path: &str) -> i64 { let _ = path; 0 }
    fn close(&mut self, handle: i64) { let _ = handle; }
    fn exec(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlExecResult, String> {
        let _ = (handle, sql, args);
        Err(String::from("sqlite not available on this host"))
    }
    fn query(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlResult, String> {
        let _ = (handle, sql, args);
        Err(String::from("sqlite not available on this host"))
    }
    // ---- prepared statements (androidx.sqlite bundled driver) ----
    fn sqlite_prepare(&mut self, _db: i64, _sql: &str) -> i64 { 0 }
    fn sqlite_step(&mut self, _stmt: i64) -> i32 { -1 }
    fn sqlite_reset(&mut self, _stmt: i64) -> bool { false }
    fn sqlite_finalize(&mut self, _stmt: i64) {}
    fn sqlite_column_count(&mut self, _stmt: i64) -> i32 { 0 }
    fn sqlite_column_name(&mut self, _stmt: i64, _idx: i32) -> String { String::new() }
    fn sqlite_column_type(&mut self, _stmt: i64, _idx: i32) -> i32 { 0 }
    fn sqlite_column_long(&mut self, _stmt: i64, _idx: i32) -> i64 { 0 }
    fn sqlite_column_double(&mut self, _stmt: i64, _idx: i32) -> f64 { 0.0 }
    fn sqlite_column_text(&mut self, _stmt: i64, _idx: i32) -> Option<String> { None }
    fn sqlite_column_blob(&mut self, _stmt: i64, _idx: i32) -> Option<Vec<u8>> { None }
    fn sqlite_bind_null(&mut self, _stmt: i64, _idx: i32) -> bool { false }
    fn sqlite_bind_long(&mut self, _stmt: i64, _idx: i32, _v: i64) -> bool { false }
    fn sqlite_bind_double(&mut self, _stmt: i64, _idx: i32, _v: f64) -> bool { false }
    fn sqlite_bind_text(&mut self, _stmt: i64, _idx: i32, _v: &str) -> bool { false }
    fn sqlite_bind_blob(&mut self, _stmt: i64, _idx: i32, _v: &[u8]) -> bool { false }
    fn sqlite_clear_bindings(&mut self, _stmt: i64) -> bool { false }
    fn sqlite_in_transaction(&mut self, _db: i64) -> bool { false }
    fn sqlite_threadsafe_mode(&mut self) -> i32 { 2 }
}

pub type NativeFn = fn(&mut Vm, &[Val]) -> Result<Val, VmError>;

/// A no-op host for parser/VM tests.
pub struct NullHost;
impl Host for NullHost {
    fn log(&mut self, _tag: &str, _msg: &str) {}
    fn create_view(&mut self, _w: i32, _h: i32) -> i64 { 1 }
    fn render_view(&mut self, _h: i64) -> bool { true }
    fn draw_rect(&mut self, _h: i64, _l: i32, _t: i32, _r: i32, _b: i32) {}
}

/// A `Host` wrapper that answers resource lookups from a parsed ResTable.
pub struct ResHost<'a> {
    pub inner: &'a mut dyn Host,
    pub strings: BTreeMap<u32, String>,
    pub colors: BTreeMap<u32, u32>,
}
impl<'a> Host for ResHost<'a> {
    fn display_width(&mut self) -> i32 { self.inner.display_width() }
    fn display_height(&mut self) -> i32 { self.inner.display_height() }
    fn display_density_dpi(&mut self) -> i32 { self.inner.display_density_dpi() }
    fn log(&mut self, tag: &str, msg: &str) { self.inner.log(tag, msg) }
    fn create_view(&mut self, w: i32, h: i32) -> i64 { self.inner.create_view(w, h) }
    fn render_view(&mut self, h: i64) -> bool { self.inner.render_view(h) }
    fn draw_rect(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32) { self.inner.draw_rect(h, l, t, r, b) }
    fn get_string(&mut self, id: u32) -> Option<String> { self.strings.get(&id).cloned().or_else(|| self.inner.get_string(id)) }
    fn get_color(&mut self, id: u32) -> Option<u32> { self.colors.get(&id).copied().or_else(|| self.inner.get_color(id)) }
    fn now_ms(&mut self) -> i64 { self.inner.now_ms() }
    fn wall_ms(&mut self) -> i64 { self.inner.wall_ms() }
    fn sleep_ms(&mut self, ms: i64) { self.inner.sleep_ms(ms) }
    fn arg(&mut self, idx: usize) -> Option<String> { self.inner.arg(idx) }
    fn next_input(&mut self) -> Option<(i32, f32, f32)> { self.inner.next_input() }
    fn snapshot_texts(&mut self) -> Vec<String> { self.inner.snapshot_texts() }
    fn prefs_load(&mut self, pkg: &str, name: &str) -> Option<String> { self.inner.prefs_load(pkg, name) }
    fn prefs_save(&mut self, pkg: &str, name: &str, data: &str) -> bool { self.inner.prefs_save(pkg, name, data) }
    fn start_app(&mut self, comp: &str, intent: &str) -> Option<String> { self.inner.start_app(comp, intent) }
    fn notify_post(&mut self, pkg: &str, text: &str) -> bool { self.inner.notify_post(pkg, text) }
    fn start_service(&mut self, comp: &str, intent: &str) -> Option<String> { self.inner.start_service(comp, intent) }
    fn stop_service(&mut self, comp: &str) -> Option<String> { self.inner.stop_service(comp) }
    fn res_value(&mut self, id: u32) -> Option<(u8, u32, String)> { self.inner.res_value(id) }
    fn res_bag(&mut self, id: u32) -> Option<(u32, Vec<(u32, u8, u32)>)> { self.inner.res_bag(id) }
    fn res_raw_string(&mut self, idx: u32) -> Option<String> { self.inner.res_raw_string(idx) }
    fn res_plural(&mut self, id: u32, quantity: i32) -> Option<String> { self.inner.res_plural(id, quantity) }
    fn res_info(&mut self, id: u32) -> Option<(String, String)> { self.inner.res_info(id) }
    fn res_find(&mut self, typ: &str, name: &str) -> Option<u32> { self.inner.res_find(typ, name) }
    fn res_file(&mut self, id: u32) -> Option<Vec<u8>> { self.inner.res_file(id) }
    fn class_resource(&mut self, name: &str) -> Option<Vec<u8>> { self.inner.class_resource(name) }
    fn res_layout(&mut self, id: u32) -> Option<String> { self.inner.res_layout(id) }
    fn asset_open(&mut self, name: &str) -> Option<Vec<u8>> { self.inner.asset_open(name) }
    fn asset_list(&mut self, path: &str) -> Vec<String> { self.inner.asset_list(path) }
    fn theme_res_id(&mut self) -> u32 { self.inner.theme_res_id() }
    fn service_providers(&mut self, interface: &str) -> Vec<String> { self.inner.service_providers(interface) }
    fn draw_rect_color(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32, color: u32) { self.inner.draw_rect_color(h, l, t, r, b, color) }
    fn draw_circle_color(&mut self, h: i64, cx: i32, cy: i32, rad: i32, color: u32) { self.inner.draw_circle_color(h, cx, cy, rad, color) }
    fn draw_bitmap(&mut self, h: i64, pixels: &[u32], w: i32, hh: i32, x: i32, y: i32, dw: i32, dh: i32) { self.inner.draw_bitmap(h, pixels, w, hh, x, y, dw, dh) }
    fn clear_color(&mut self, h: i64, color: u32) { self.inner.clear_color(h, color) }
    fn set_frame(&mut self, h: i64, l: i32, t: i32, r: i32, b: i32) { self.inner.set_frame(h, l, t, r, b) }
    fn set_color(&mut self, h: i64, color: u32) { self.inner.set_color(h, color) }
    fn draw_text(&mut self, h: i64, x: i32, y: i32, color: u32, text: &str, size: f32) { self.inner.draw_text(h, x, y, color, text, size) }
    fn measure_text(&mut self, text: &str, size: f32) -> f32 { self.inner.measure_text(text, size) }
    fn text_metrics(&mut self, size: f32) -> (f32, f32, f32) { self.inner.text_metrics(size) }
    fn break_text(&mut self, text: &str, start: usize, end: usize, max_width: f32, size: f32) -> (usize, f32) {
        self.inner.break_text(text, start, end, max_width, size)
    }
    fn fs_exists(&mut self, path: &str) -> bool { self.inner.fs_exists(path) }
    fn fs_is_file(&mut self, path: &str) -> bool { self.inner.fs_is_file(path) }
    fn fs_is_dir(&mut self, path: &str) -> bool { self.inner.fs_is_dir(path) }
    fn fs_len(&mut self, path: &str) -> i64 { self.inner.fs_len(path) }
    fn fs_mtime(&mut self, path: &str) -> i64 { self.inner.fs_mtime(path) }
    fn fs_mkdir(&mut self, path: &str) -> bool { self.inner.fs_mkdir(path) }
    fn fs_mkdirs(&mut self, path: &str) -> bool { self.inner.fs_mkdirs(path) }
    fn fs_delete(&mut self, path: &str) -> bool { self.inner.fs_delete(path) }
    fn fs_create_new_file(&mut self, path: &str) -> bool { self.inner.fs_create_new_file(path) }
    fn fs_list(&mut self, path: &str) -> Vec<String> { self.inner.fs_list(path) }
    fn fs_read(&mut self, path: &str) -> Option<Vec<u8>> { self.inner.fs_read(path) }
    fn fs_write(&mut self, path: &str, append: bool, data: &[u8]) -> bool { self.inner.fs_write(path, append, data) }
    fn fs_rename(&mut self, from: &str, to: &str) -> bool { self.inner.fs_rename(from, to) }
    fn sqlite_open(&mut self, path: &str) -> i64 { self.inner.sqlite_open(path) }
    fn sqlite_close(&mut self, handle: i64) { self.inner.sqlite_close(handle) }
    fn sqlite_exec(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlExecResult, String> {
        self.inner.sqlite_exec(handle, sql, args)
    }
    fn sqlite_query(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlResult, String> {
        self.inner.sqlite_query(handle, sql, args)
    }
    fn sqlite_prepare(&mut self, db: i64, sql: &str) -> i64 { self.inner.sqlite_prepare(db, sql) }
    fn sqlite_step(&mut self, stmt: i64) -> i32 { self.inner.sqlite_step(stmt) }
    fn sqlite_reset(&mut self, stmt: i64) -> bool { self.inner.sqlite_reset(stmt) }
    fn sqlite_finalize(&mut self, stmt: i64) { self.inner.sqlite_finalize(stmt) }
    fn sqlite_column_count(&mut self, stmt: i64) -> i32 { self.inner.sqlite_column_count(stmt) }
    fn sqlite_column_name(&mut self, stmt: i64, idx: i32) -> String { self.inner.sqlite_column_name(stmt, idx) }
    fn sqlite_column_type(&mut self, stmt: i64, idx: i32) -> i32 { self.inner.sqlite_column_type(stmt, idx) }
    fn sqlite_column_long(&mut self, stmt: i64, idx: i32) -> i64 { self.inner.sqlite_column_long(stmt, idx) }
    fn sqlite_column_double(&mut self, stmt: i64, idx: i32) -> f64 { self.inner.sqlite_column_double(stmt, idx) }
    fn sqlite_column_text(&mut self, stmt: i64, idx: i32) -> Option<String> { self.inner.sqlite_column_text(stmt, idx) }
    fn sqlite_column_blob(&mut self, stmt: i64, idx: i32) -> Option<Vec<u8>> { self.inner.sqlite_column_blob(stmt, idx) }
    fn sqlite_bind_null(&mut self, stmt: i64, idx: i32) -> bool { self.inner.sqlite_bind_null(stmt, idx) }
    fn sqlite_bind_long(&mut self, stmt: i64, idx: i32, v: i64) -> bool { self.inner.sqlite_bind_long(stmt, idx, v) }
    fn sqlite_bind_double(&mut self, stmt: i64, idx: i32, v: f64) -> bool { self.inner.sqlite_bind_double(stmt, idx, v) }
    fn sqlite_bind_text(&mut self, stmt: i64, idx: i32, v: &str) -> bool { self.inner.sqlite_bind_text(stmt, idx, v) }
    fn sqlite_bind_blob(&mut self, stmt: i64, idx: i32, v: &[u8]) -> bool { self.inner.sqlite_bind_blob(stmt, idx, v) }
    fn sqlite_clear_bindings(&mut self, stmt: i64) -> bool { self.inner.sqlite_clear_bindings(stmt) }
    fn sqlite_in_transaction(&mut self, db: i64) -> bool { self.inner.sqlite_in_transaction(db) }
    fn sqlite_threadsafe_mode(&mut self) -> i32 { self.inner.sqlite_threadsafe_mode() }
    fn net_connect(&mut self, host: &str, port: i32, timeout_ms: i32) -> i64 { self.inner.net_connect(host, port, timeout_ms) }
    fn net_read(&mut self, handle: i64, buf: &mut [u8]) -> i32 { self.inner.net_read(handle, buf) }
    fn net_write(&mut self, handle: i64, data: &[u8]) -> i32 { self.inner.net_write(handle, data) }
    fn net_close(&mut self, handle: i64) { self.inner.net_close(handle) }
    fn net_resolve(&mut self, host: &str) -> Vec<Vec<u8>> { self.inner.net_resolve(host) }
    fn net_tls_start(&mut self, handle: i64, host: &str) -> bool { self.inner.net_tls_start(handle, host) }
    fn net_tls_info(&mut self, handle: i64) -> Option<(String, String, Vec<Vec<u8>>)> { self.inner.net_tls_info(handle) }
    fn jar_verify(&mut self, sig_der: &[u8], sf_data: &[u8]) -> Option<Vec<Vec<u8>>> { self.inner.jar_verify(sig_der, sf_data) }
    fn native_load_library(&mut self, name: &str) -> bool { self.inner.native_load_library(name) }
    fn native_lookup_symbol(&mut self, name: &str) -> Option<usize> { self.inner.native_lookup_symbol(name) }
    fn debug_log(&mut self, msg: &str) { self.inner.debug_log(msg) }
    fn pump_platform_looper(&mut self) -> i32 { self.inner.pump_platform_looper() }
    fn media_decode_audio(&mut self, path: &str) -> Option<(i32, i32, Vec<u8>)> { self.inner.media_decode_audio(path) }
    fn media_decode_video(&mut self, path: &str) -> Option<(u32, u32, Vec<u8>)> { self.inner.media_decode_video(path) }
    fn media_decode_video_frames(&mut self, path: &str) -> Option<(u32, u32, Vec<Vec<u8>>)> { self.inner.media_decode_video_frames(path) }
    fn binder_transact(&mut self, service: &str, code: i32, data: &[u8]) -> Option<Vec<u8>> { self.inner.binder_transact(service, code, data) }
    fn media_extract_samples(&mut self, path: &str) -> Option<Vec<(i64, bool, Vec<u8>)>> { self.inner.media_extract_samples(path) }
    fn binder_transact_batch(&mut self, service: &str, codes: &[i32], datas: &[Vec<u8>]) -> Option<Vec<Option<Vec<u8>>>> { self.inner.binder_transact_batch(service, codes, datas) }
}

/// Sentinel returned by `find_method` for native-fallback methods (see `Vm::native_methods`).
pub static NATIVE_STUB: MethodDef = MethodDef {
    key: String::new(), access: 0x0100, kind: MethodKind::Native(u32::MAX),
};

pub struct NativeEntry {
    pub id: u32,
    pub func: NativeFn,
}

pub struct Class {
    pub desc: String,
    pub superclass: Option<String>,
    pub interfaces: Vec<String>,
    pub dex_idx: Option<usize>,
    pub access: u32,
    /// Instance field name -> slot in Obj.fields (only declared fields).
    pub inst_fields: Vec<(String, String)>,
    pub static_fields: Vec<(String, String)>,
    pub static_values: Vec<Val>,
    pub methods: BTreeMap<String, MethodDef>,
    pub initialized: bool,
    /// True for classes synthesized on demand by the Phase 15 auto-stubber
    /// (no DEX/builtin definition): they satisfy interface casts so real APKs
    /// can proceed past missing framework classes.
    pub auto_stub: bool,
    /// Annotations declared on this class (DEX annotations directory).
    pub class_annotations: Vec<crate::dex::Annotation>,
    /// Method key -> annotations declared on that method.
    pub method_annotations: BTreeMap<String, Vec<crate::dex::Annotation>>,
    /// Field name -> annotations declared on that field.
    pub field_annotations: BTreeMap<String, Vec<crate::dex::Annotation>>,
    /// Superclasses from duplicate definitions of the same class in other DEX
    /// files (e.g. an R8-rewritten class in the APK overriding the vendored
    /// stdlib's superclass chain). Method/field lookup falls back to these.
    pub alt_superclasses: Vec<String>,
    /// Extra-definition field name -> primary-definition field name, when a
    /// duplicate (R8-shrunk) class definition renames fields but keeps their
    /// types (e.g. kotlin.text.Regex nativePattern vs h).
    pub field_aliases: BTreeMap<String, String>,
}

pub struct MethodDef {
    pub key: String,
    pub access: u32,
    pub kind: MethodKind,
}

#[derive(Clone)]
pub enum MethodKind {
    Dex { dex_idx: usize, method_idx: u32, code: Option<Arc<CodeItem>> },
    Native(u32),
}

pub enum ObjData {
    None,
    Str(String),
    Array(Vec<Val>),
}

pub struct Obj {
    pub class: String,
    pub fields: Vec<Val>,
    pub data: ObjData,
}

pub struct Vm<'h> {
    pub host: &'h mut dyn Host,
    pub dexs: Vec<Dex>,
    pub classes: BTreeMap<String, Class>,
    pub objs: Vec<Obj>,
    pub natives: BTreeMap<String, u32>,
    /// Native fallback methods keyed by `class.name(params)ret`; used when a
    /// DEX class does not define the method (Android API stubs for Compose/AndroidX).
    pub native_methods: BTreeMap<String, u32>,
    /// Native intrinsic overrides keyed by `class.name(params)ret`: used for
    /// hot, pure Kotlin-stdlib helpers (Intrinsics.checkNotNullParameter,
    /// CharsKt.digitOf, toIntOrNull, ...) that are otherwise interpreted from
    /// the vendored stdlib DEX. Only consulted when the DEX method resolves to
    /// that exact owner.
    pub intrinsics: BTreeMap<String, u32>,
    pub native_funcs: Vec<NativeFn>,
    pub builtin_classes: Vec<String>,
    pub log_lines: Vec<String>,
    pub steps: u64,
    pub step_limit: u64,
    pub trace: bool,
    pub stub_trace: bool,
    /// Instruction-level tracing (very expensive); enabled only by ANDR_INSN_TRACE.
    pub insn_trace: bool,
    /// Periodic GC/step statistics to stderr (ANDR_STAT_TRACE).
    pub stat_trace: bool,
    /// Per-method interpreted-step profile (ANDR_PROFILE).
    pub profile: bool,
    pub profile_counts: BTreeMap<String, u64>,
    pub profile_calls: BTreeMap<String, u64>,
    pub profile_current: String,
    pub last_call: String,
    pub stat_from: u64,
    /// Only emit trace lines once `steps` reaches this value (windowed tracing).
    pub trace_from: u64,
    pub stat_every: u64,
    /// Remaining idle park/wait allowance for background coordinator loops
    /// (e.g. OkHttp TaskRunner). When it reaches zero the loop is aborted so
    /// the single-threaded VM can return to the caller.
    pub idle_wait_budget: u32,
    /// Re-entrancy depth for inline OkHttp TaskRunner coordinator execution:
    /// `startAnotherThread()` calls `ThreadPoolExecutor.execute(runnable)`
    /// while the coordinator is already running on the VM stack; executing it
    /// re-entrantly (instead of only letting the outer loop drain ready
    /// tasks) corrupts the coordinator state and leaves connect tasks queued.
    pub taskrunner_depth: u32,
    /// Step deadline for an inline Thread.run() started by Thread.start()
    /// (0 = none). Single-threaded VM: an endless render loop in a worker
    /// thread is aborted after this budget so the main loop can proceed.
    pub thread_step_deadline: u64,
    /// Sleep count in the currently inline-run worker thread (Thread.sleep).
    pub thread_sleep_count: u32,
    /// Cached Thread object for the VM's main thread (Thread.currentThread()).
    pub main_thread: Option<Ref>,
    pub current_thread: Option<Ref>,
    /// Optional substring filter for trace lines (e.g. one method name).
    pub trace_match: Option<String>,
    pub throw_trace: bool,
    pub compose_dbg: bool,
    pub call_names: Vec<String>,
    /// Installed app package name (set by the host before running the activity).
    pub package_name: String,
    /// Declared Application class name (manifest android:name).
    pub application_class: String,
    /// Declared activity class names (from the manifest).
    pub activities: Vec<String>,
    /// Whether ActivityThread drives the activity lifecycle (default true).
    pub driver_enabled: bool,
    /// Installed app registry entries: "pkg|label|version|activities|perms".
    pub installed_apps: Vec<String>,
    /// Manifest <activity>/<meta-data> entries: (full activity class, key, "T:value").
    pub activity_meta: Vec<(String, String, String)>,
    /// Manifest <provider> entries: "pkg/class|authority|key=T:val;key2=T:val".
    pub providers: Vec<String>,
    /// Manifest <activity android:theme> entries: (full activity class, theme res id).
    pub activity_themes: Vec<(String, u32)>,
    /// Runtime permissions granted to the current app (checked by checkSelfPermission).
    pub granted_permissions: Vec<String>,
    /// Activity started from another app (cross-app intent resolution).
    pub pending_activity: Option<String>,
    /// Theme style resource id of the launched activity (from the manifest).
    pub theme_res_id: u32,
    /// Cached `DefaultExecutor.INSTANCE` object (kotlinx.coroutines event loop).
    pub default_executor: Option<Ref>,
    /// Cached `CoroutineScheduler` instances discovered from kotlinx schedulers.
    pub coroutine_schedulers: Vec<Ref>,
    /// Cached worker Thread identity used while running background coroutine tasks.
    pub worker_thread: Option<Ref>,
    /// Daemon `Thread`s started by the guest (e.g. obfuscated kotlinx.coroutines
    /// dispatcher workers). They never return from run(), so they are not run
    /// inline at start(); `pump_daemon_threads` cooperatively runs them at
    /// park/wait points with a small idle budget, aborting when they park.
    pub daemon_threads: Vec<Ref>,
    /// Re-entrancy guard for daemon-thread pumping.
    pub daemon_pump_depth: u32,
    /// Number of completed GC cycles and live objects at the last cycle.
    pub gc_cycles: u64,
    pub gc_live: usize,
    /// Number of object slots currently free (reused on allocation).
    pub gc_free: usize,
    /// Indices (0-based) of swept object slots available for reuse.
    pub gc_freelist: Vec<u32>,
    /// Object slots freed since the last GC cycle (allocation pressure).
    pub gc_freed_total: u64,
    /// Allocation threshold (live objects) before an automatic GC runs.
    pub gc_threshold: usize,
    /// Set when the guest called System.gc().
    pub gc_requested: bool,
    /// Scheduled synthetic input taps: (frame number, x, y) consumed by
    /// ActivityThread.doFrame via nativeTakeTap (ANDR_TAPS="frame:x,y;...").
    pub pending_taps: Vec<(u32, f32, f32)>,
    /// Synthetic text inputs: (frame number, view id, text) consumed by
    /// ActivityThread.doFrame via nativeTakeText (ANDR_TEXTS="frame:id:text;...").
    pub pending_texts: Vec<(u32, i32, String)>,
    /// Synthetic back-key presses: frames at which ActivityThread.doFrame
    /// delivers KEYCODE_BACK to the top activity (ANDR_BACKS="frame;frame;...").
    pub pending_backs: Vec<u32>,
    /// Pending java.util.Timer tasks: (due_ms, period_ms, TimerTask object).
    /// Drained cooperatively by pump_background_tasks on each frame.
    pub timers: Vec<(i64, i64, Ref)>,
    /// Monotonic counter for UUID.randomUUID uniqueness (never touches `steps`).
    pub uuid_counter: u64,
    /// Open ZIP/JAR archives (java.util.zip.ZipFile / java.util.jar.JarFile).
    pub zip_table: crate::jar::ZipTable,
    /// MessageDigest accumulator buffers (id stored in the guest object).
    pub md_table: Vec<Vec<u8>>,
    /// System properties set at runtime via System.setProperty (and defaults).
    pub sys_props: BTreeMap<alloc::string::String, alloc::string::String>,
    /// Per-thread ThreadLocal storage: (threadlocal_obj, thread_obj) -> value.
    /// The VM runs all guest "threads" on one host thread, so ThreadLocal must
    /// be keyed by the VM's current thread identity object instead of just
    /// being a field on the ThreadLocal instance.
    pub tl_values: BTreeMap<(u32, u32), Val>,
    /// sun.misc.Unsafe field offsets: index i represents offset (i+1)*8 -> (declaring class, field name).
    pub unsafe_fields: Vec<(String, String)>,
    /// FileInputStream content cache (id stored in the guest object) so that
    /// reading a large file in chunks does not re-read it from the host on
    /// every call.
    pub fis_cache: Vec<Vec<u8>>,
    /// Emulated POSIX file descriptor table for android.system.Os / Files'
    /// Linux syscall layer: fd number -> (path, position, append, guest FileDescriptor).
    pub os_fds: BTreeMap<i32, (String, i64, bool, Ref)>,
    pub os_next_fd: i32,
    /// Emulated directory handles for opendir/readdir/closedir: handle ->
    /// (remaining names, cursor).
    pub os_dirs: BTreeMap<i64, (Vec<String>, usize)>,
    pub os_next_dir: i64,
    /// Emulated environment variables (Os.setenv/getenv).
    pub os_env: BTreeMap<String, String>,
    /// Emulated socketpair/pipe ends: fd -> (kind: 0=read end 1=write end,
    /// peer fd (for write ends: the reader fd), guest FileDescriptor ref).
    pub os_pipes: BTreeMap<i32, (u8, i32, Ref)>,
    /// Pipe/socketpair buffered bytes keyed by the read-end fd.
    pub os_pipe_data: BTreeMap<i32, Vec<u8>>,
    /// Open flags per emulated fd (F_GETFL/F_SETFL).
    pub os_fd_flags: BTreeMap<i32, i32>,
    /// Worker threads abandoned after blocking in poll() with no events
    /// (single-threaded VM: e.g. a file-watch poller daemon).
    pub os_abandoned_threads: Vec<Ref>,
    /// Max frames the ActivityThread main loop runs (ANDR_MAX_FRAMES).
    pub max_frames: i32,
    /// Extra GC roots pushed by native code while holding references only in
    /// Rust locals (e.g. collection mutations). Saved/restored by GC.
    pub gc_roots: Vec<Ref>,
    /// Active interpreter frames (raw pointers into the Rust call stack);
    /// their registers are strong roots for the duration of the call.
    pub gc_frame_ptrs: Vec<*mut Frame>,
    /// Per-method inline cache for virtual/interface call sites:
    /// (receiver class, method key) -> resolved owner class.
    pub method_cache: BTreeMap<(String, String), String>,
    /// Per-method inline cache for field references:
    /// (receiver class, declaring class, field name) -> instance slot.
    pub field_cache: BTreeMap<(String, String, String), usize>,
    /// Method keys interned per DEX method index (avoids re-formatting keys
    /// on every invoke): (key, wide-param flags, declaring class).
    pub key_cache: BTreeMap<(usize, u32), (String, Vec<bool>, String)>,
    /// Field references interned per DEX field index: (class, name).
    pub field_ref_cache: BTreeMap<(usize, u32), (String, String)>,
    /// Statistics for the faster interpreter: total calls, inline-cache hits.
    pub ic_calls: u64,
    pub ic_hits: u64,
    /// Phase 15: auto-stubbed API surface used by real APKs.
    /// Stub classes created on demand (descriptors), stub method call counts
    /// keyed by "class.method(proto)ret", static field reads keyed by
    /// "class.field", and dynamic instance fields of stub objects.
    pub stub_classes: Vec<String>,
    pub stub_methods: BTreeMap<String, u64>,
    pub stub_static_fields: BTreeMap<String, u64>,
    /// Calls into android.* framework methods whose DEX body is only a
    /// return-default placeholder (generated stubs / empty implementations).
    /// These methods do not fall through to generic_android_stub, so they were
    /// invisible to the runtime gap gate; tracking them separately exposes
    /// shallow behavior coverage.
    pub shallow_methods: BTreeMap<String, u64>,
    pub stub_inst_fields: BTreeMap<(Ref, String), Val>,
    /// java.lang.reflect.Proxy runtime classes: generated proxy class
    /// descriptor -> implemented interface descriptors.
    pub proxy_classes: BTreeMap<String, Vec<String>>,
    /// Interned java.lang.Class objects (descriptor -> Ref) so that
    /// `const-class` / Class.forName / getClass() return the same object
    /// (reference identity, as required by reflection code).
    pub class_objs: BTreeMap<String, Ref>,
    /// Current DEX call depth (recursion guard).
    pub call_depth: u32,
    /// Native libraries loaded through System.loadLibrary/Runtime.loadLibrary.
    pub native_libs: Vec<String>,
}

fn desc_of_class_name(desc: &str) -> &str { desc }

/// True when a DEX method body is only a return-default placeholder:
/// return-void, or const/4 v0,0 followed by return/return-wide/return-object.
fn is_shallow_body(code: &CodeItem) -> bool {
    // A shallow body only produces the default value: return-void, or a
    // zero constant (const/4/16/high16) followed by return*. Non-zero constant
    // returns (e.g. 8 or -1) are real values, not missing behavior.
    let ins = &code.insns;
    if ins.is_empty() || ins.len() > 6 { return false; }
    let mut i = 0usize;
    let mut saw_ret = false;
    let mut nonzero_const = false;
    while i < ins.len() {
        let unit = ins[i];
        let op = (unit & 0xff) as u8;
        match op {
            0x00 | 0x0a | 0x0b | 0x0c => { i += 1; }
            0x0e | 0x0f | 0x10 | 0x11 => {
                // return-object of `this` (the last incoming register) is a real
                // identity return (e.g. Drawable.mutate), not a placeholder.
                if op == 0x11 && code.ins_size > 0 {
                    let vreg = (unit >> 8) as usize;
                    let this_reg = code.registers_size as usize - 1;
                    if vreg == this_reg && code.registers_size as u16 == code.ins_size.max(1) {
                        return false;
                    }
                }
                saw_ret = true; i += 1;
            }
            0x12 => { // const/4 vA,#+B: B in high nibble signed 4-bit
                let b = ((unit >> 4) & 0xf) as i8; let b = (b << 4) >> 4;
                if b != 0 { nonzero_const = true; }
                i += 1;
            }
            0x13 => { // const/16 vAA,#+BBBB
                let v = ins.get(i + 1).copied().unwrap_or(0) as i16;
                if v != 0 { nonzero_const = true; }
                i += 2;
            }
            0x14 => { // const vAA,#+BBBBBBBB
                let v = ((ins.get(i + 1).copied().unwrap_or(0) as u32) << 16) | ins.get(i + 2).copied().unwrap_or(0) as u32;
                if v != 0 { nonzero_const = true; }
                i += 3;
            }
            _ => return false,
        }
    }
    saw_ret && !nonzero_const
}

pub struct Frame {
    pub regs: Vec<Val>,
    pub pc: u32,
    pub result: Val,
    pub threw: bool,
}

const ACC_STATIC: u32 = 0x0008;
const ACC_NATIVE: u32 = 0x0100;
const ACC_ABSTRACT: u32 = 0x0400;
const ACC_INTERFACE: u32 = 0x0200;

/// Descriptors of framework APIs that may be auto-stubbed when a real APK
/// references a class that is not present in the loaded DEX closures.
pub fn is_stub_api_class(desc: &str) -> bool {
    desc.starts_with("Landroid/")
        || desc.starts_with("Landroidx/")
        || desc.starts_with("Lcom/google/android/material/")
        || desc.starts_with("Lcom/google/android/")
        || desc.starts_with("Lcom/android/")
        || desc.starts_with("Ldalvik/")
        || desc.starts_with("Lkotlin/reflect/")
        || desc.starts_with("Lkotlinx/")
        // JCA / JCE classes real APKs link against (BouncyCastle, Conscrypt,
        // keystore code): java.security.spec.*, javax.security.*, javax.crypto.*
        || desc.starts_with("Ljava/security/")
        || desc.starts_with("Ljavax/security/")
        || desc.starts_with("Ljavax/crypto/")
}

/// Split a JVM parameter descriptor list into individual type descriptors.
pub fn parse_param_descs(params: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = params.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i] as char;
        if c == '[' {
            let start = i;
            while i < b.len() && b[i] == b'[' { i += 1; }
            if i < b.len() && b[i] == b'L' {
                while i < b.len() && b[i] != b';' { i += 1; }
                if i < b.len() { i += 1; }
            } else if i < b.len() { i += 1; }
            out.push(String::from(&params[start..i]));
        } else if c == 'L' {
            let start = i;
            while i < b.len() && b[i] != b';' { i += 1; }
            if i < b.len() { i += 1; }
            out.push(String::from(&params[start..i]));
        } else {
            out.push(String::from(&params[i..i + 1]));
            i += 1;
        }
    }
    out
}

pub fn key_ret(key: &str) -> &str {
    match key.rfind(')') { Some(i) => &key[i + 1..], None => "V" }
}

/// Coerce a returned value to the declared return descriptor (handles return
/// type differences between an overlay SDK signature and our real method).
fn coerce_ret(v: Val, want: &str, have: &str) -> Val {
    if want == have { return v; }
    match (want, have) {
        ("V", _) => Val::Int(0),
        ("J", "I" | "S" | "B" | "C" | "Z") => Val::Long(v.as_long()),
        ("J", "F") => Val::Long(v.as_float() as i64),
        ("J", "D") => Val::Long(v.as_double() as i64),
        ("I" | "S" | "B" | "C" | "Z", "J") => Val::Int(v.as_long() as i32),
        ("I" | "S" | "B" | "C" | "Z", "F") => Val::Int(v.as_float() as i32),
        ("I" | "S" | "B" | "C" | "Z", "D") => Val::Int(v.as_double() as i32),
        ("F", "I" | "J" | "S" | "B" | "C") => Val::Float(v.as_long() as f32),
        ("F", "D") => Val::Float(v.as_double() as f32),
        ("D", "I" | "J" | "S" | "B" | "C") => Val::Double(v.as_long() as f64),
        ("D", "F") => Val::Double(v.as_float() as f64),
        _ => v,
    }
}

impl<'h> Vm<'h> {
    pub fn new(host: &'h mut dyn Host, dexs: Vec<Dex>) -> Vm<'h> {
        let mut vm = Vm {
            host,
            dexs,
            classes: BTreeMap::new(),
            objs: Vec::new(),
            natives: BTreeMap::new(),
            native_methods: BTreeMap::new(),
            intrinsics: BTreeMap::new(),
            native_funcs: Vec::new(),
            builtin_classes: Vec::new(),
            log_lines: Vec::new(),
            steps: 0,
            step_limit: 200_000_000,
            trace: false,
            stub_trace: false,
            insn_trace: false,
            stat_trace: false,
            profile: false,
            profile_counts: BTreeMap::new(),
            profile_calls: BTreeMap::new(),
            profile_current: String::new(),
            last_call: String::new(),
            stat_from: 0,
            trace_from: 0,
            stat_every: 50000,
            idle_wait_budget: 0,
            taskrunner_depth: 0,
            thread_step_deadline: 0,
            thread_sleep_count: 0,
            main_thread: None,
            current_thread: None,
            trace_match: None,
            throw_trace: false,
            compose_dbg: false,
            call_names: Vec::new(),
            package_name: String::from("app.hello"),
            application_class: String::new(),
            activities: Vec::new(),
            driver_enabled: true,
            installed_apps: Vec::new(),
            activity_meta: Vec::new(),
            providers: Vec::new(),
            activity_themes: Vec::new(),
            granted_permissions: Vec::new(),
            pending_activity: None,
            theme_res_id: 0,
            default_executor: None,
            coroutine_schedulers: Vec::new(),
            worker_thread: None,
            daemon_threads: Vec::new(),
            daemon_pump_depth: 0,
            gc_cycles: 0,
            gc_live: 0,
            gc_free: 0,
            gc_freelist: Vec::new(),
            gc_freed_total: 0,
            gc_threshold: 200_000,
            gc_requested: false,
            pending_taps: Vec::new(),
            pending_texts: Vec::new(),
            pending_backs: Vec::new(),
            timers: Vec::new(),
            uuid_counter: 1,
            zip_table: crate::jar::ZipTable::new(),
            md_table: Vec::new(),
            sys_props: BTreeMap::new(),
            fis_cache: Vec::new(),
            os_fds: BTreeMap::new(),
            os_next_fd: 10,
            os_dirs: BTreeMap::new(),
            os_next_dir: 1,
            os_env: BTreeMap::new(),
            os_pipes: BTreeMap::new(),
            os_pipe_data: BTreeMap::new(),
            os_fd_flags: BTreeMap::new(),
            os_abandoned_threads: Vec::new(),
            tl_values: BTreeMap::new(),
            unsafe_fields: Vec::new(),
            max_frames: 60,
            gc_roots: Vec::new(),
            gc_frame_ptrs: Vec::new(),
            method_cache: BTreeMap::new(),
            field_cache: BTreeMap::new(),
            key_cache: BTreeMap::new(),
            field_ref_cache: BTreeMap::new(),
            ic_calls: 0,
            ic_hits: 0,
            stub_classes: Vec::new(),
            stub_methods: BTreeMap::new(),
            stub_static_fields: BTreeMap::new(),
            shallow_methods: BTreeMap::new(),
            stub_inst_fields: BTreeMap::new(),
            proxy_classes: BTreeMap::new(),
            class_objs: BTreeMap::new(),
            call_depth: 0,
            native_libs: Vec::new(),
        };
        crate::java::register_builtins(&mut vm);
        crate::java::register_android_natives(&mut vm);
        vm
    }

    /// Dispatch a virtual/interface call on a java.lang.reflect.Proxy
    /// instance to its InvocationHandler.
    pub fn invoke_proxy(&mut self, recv: Ref, owner: &str, key: &str, args: &[Val]) -> Result<Val, VmError> {
        let handler = self.get_instance_field(recv, "h")?;
        let h = handler.as_ref();
        if h == 0 { return Err(self.make_exception("Ljava/lang/NullPointerException;", "proxy handler")); }
        if self.obj(h).map(|o| o.class == "Ljava/lang/reflect/AnnotationInvocationHandler;").unwrap_or(false) {
            return crate::java::annotation_proxy_invoke(self, recv, h, key);
        }
        let m = self.alloc_obj("Ljava/lang/reflect/Method;")?;
        let mut decl = String::from(owner);
        if decl.starts_with('[') || decl.is_empty() { decl = String::from("Ljava/lang/Object;"); }
        let ds = self.alloc_string(&decl);
        let ks = self.alloc_string(key);
        self.set_instance_field(m, "declaringClass", Val::Ref(ds))?;
        self.set_instance_field(m, "key", Val::Ref(ks))?;
        let n = args.len().saturating_sub(1);
        let arr = self.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
        if n > 0 {
            let vals: Vec<Val> = args[1..].to_vec();
            if let ObjData::Array(ref mut a) = self.obj_mut(arr)?.data {
                for i in 0..vals.len().min(a.len()) { a[i] = vals[i]; }
            }
        }
        let out = self.invoke_virtual(h, "invoke(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;",
            &[Val::Ref(recv), Val::Ref(m), Val::Ref(arr)])?;
        // Object-returning handler: coerce null to a primitive default based on
        // the proxied method return descriptor.
        if out.as_ref() == 0 {
            if let Some(i) = key.rfind(')') {
                let ret = &key[i + 1..];
                return Ok(match ret {
                    "V" => Val::Int(0),
                    "Z" | "B" | "C" | "S" | "I" => Val::Int(0),
                    "J" => Val::Long(0),
                    "F" => Val::Float(0.0),
                    "D" => Val::Double(0.0),
                    _ => Val::Ref(0),
                });
            }
        }
        Ok(out)
    }

    pub fn register_native(&mut self, class: &str, name: &str, proto_key: &str, func: NativeFn) -> u32 {
        let id = self.native_funcs.len() as u32;
        self.native_funcs.push(func);
        let suffix = proto_key_of(name, proto_key);
        // Key by class + method name + prototype: two native methods with the
        // same prototype (e.g. nativeStartActivity / nativeStartService) must
        // not overwrite each other.
        self.natives.insert(format!("{}.{}{}", class, name, suffix), id);
        // Native fallback stub: resolvable when the DEX class lacks the method.
        self.native_methods.insert(format!("{}.{}{}", class, name, suffix), id);
        id
    }

    /// Register a native intrinsic that overrides an existing DEX method on
    /// the exact declaring class (used for hot Kotlin stdlib helpers).
    pub fn reg_intrinsic(&mut self, class: &str, name: &str, key: &str, func: NativeFn) {
        let id = self.native_funcs.len() as u32;
        self.native_funcs.push(func);
        let suffix = proto_key_of(name, key);
        self.intrinsics.insert(format!("{}.{}{}", class, name, suffix), id);
    }

    /// Record a call that fell through to the generic API stub.
    pub fn record_stub_call(&mut self, owner: &str, key: &str) {
        let k = format!("{}.{}", owner, key);
        let e = self.stub_methods.entry(k).or_insert(0);
        *e += 1;
        if self.stub_trace {
            let mut ctx = String::new();
            for f in self.call_names.iter().rev().take(6) { ctx.push_str(" <- "); ctx.push_str(f); }
            self.log_lines.push(alloc::format!("[stub] {}.{} {}", owner, key, ctx));
        }
    }

    /// NDJSON dump of every framework class whose methods/fields fell through
    /// to the generic API stub.  Consumed by `tools/abi/gap_scan.py` to build the
    /// Android API symbol-gap baseline (the Android analogue of darwulator's
    /// Apple-SDK conformance gate).
    pub fn stub_dump_json(&self) -> String {
        let mut out = String::new();
        for c in self.stub_classes.iter() {
            out.push_str(&format!("{{\"kind\":\"class\",\"cls\":\"{}\",\"x\":1}}\n", c));
        }
        for (k, n) in self.stub_methods.iter() {
            out.push_str(&format!("{{\"kind\":\"method\",\"key\":\"{}\",\"x\":{}}}\n", k, n));
        }
        for (k, n) in self.stub_static_fields.iter() {
            out.push_str(&format!("{{\"kind\":\"staticField\",\"key\":\"{}\",\"x\":{}}}\n", k, n));
        }
        for (k, n) in self.shallow_methods.iter() {
            out.push_str(&format!("{{\"kind\":\"shallow\",\"key\":\"{}\",\"x\":{}}}\n", k, n));
        }
        out
    }

    /// Human-readable missing-API report (top methods/classes by call count).
    pub fn stub_report(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if self.stub_classes.is_empty() && self.stub_methods.is_empty() { return out; }
        out.push(format!("stub classes={} methods={} staticFields={}", self.stub_classes.len(), self.stub_methods.len(), self.stub_static_fields.len()));
        let mut ms: Vec<(&String, &u64)> = self.stub_methods.iter().collect();
        ms.sort_by(|a, b| b.1.cmp(a.1));
        for (k, n) in ms.iter().take(30) {
            out.push(format!("stub-call {} x{}", k, n));
        }
        if ms.len() > 30 { out.push(format!("stub-call ... {} more methods", ms.len() - 30)); }
        let mut cs: Vec<&String> = self.stub_classes.iter().collect();
        cs.sort();
        let mut line = String::from("stub-classes");
        for c in cs.iter().take(40) { line.push(' '); line.push_str(c); }
        if cs.len() > 40 { line.push_str(&format!(" ...+{}", cs.len() - 40)); }
        out.push(line);
        out
    }

    pub fn native_id(&self, class: &str, name: &str, key: &str) -> Option<u32> {
        let suffix = proto_key_of(name, key);
        self.natives.get(&format!("{}.{}{}", class, name, suffix)).copied()
    }

    // ---- object helpers -------------------------------------------------

    /// Allocate an object slot, reusing a freed slot when available.
    fn push_obj(&mut self, o: Obj) -> Ref {
        // O(1) reuse via the free list populated by gc_collect (avoid scanning
        // the whole heap for a tombstone on every allocation).
        if let Some(idx) = self.gc_freelist.pop() {
            let idx = idx as usize;
            if idx < self.objs.len() && self.objs[idx].class.is_empty() {
                self.objs[idx] = o;
                self.gc_free = self.gc_freelist.len();
                return (idx + 1) as Ref;
            }
        }
        self.gc_free = 0;
        self.objs.push(o);
        (self.objs.len()) as Ref
    }

    /// Allocate a fully-built object (used by Object.clone and builtins).
    pub fn alloc_raw(&mut self, o: Obj) -> Ref {
        self.push_obj(o)
    }

    pub fn alloc_obj(&mut self, class_desc: &str) -> Result<Ref, VmError> {
        self.ensure_hierarchy(class_desc)?;
        let nfields = self.instance_field_count(class_desc)?;
        let o = Obj { class: String::from(class_desc), fields: vec![Val::Int(0); nfields], data: ObjData::None };
        let r = self.push_obj(o);
        Ok(r)
    }

    pub fn alloc_string(&mut self, s: &str) -> Ref {
        let o = Obj {
            class: String::from("Ljava/lang/String;"),
            fields: Vec::new(),
            data: ObjData::Str(String::from(s)),
        };
        self.push_obj(o)
    }

    pub fn obj(&self, r: Ref) -> Result<&Obj, VmError> {
        if r == NULL || r as usize > self.objs.len() {
            return Err(VmError::Fatal(format!("null/invalid reference {}", r)));
        }
        let o = &self.objs[(r - 1) as usize];
        if o.class.is_empty() { return Err(VmError::Fatal(format!("dangling reference {}", r))); }
        Ok(o)
    }

    pub fn obj_mut(&mut self, r: Ref) -> Result<&mut Obj, VmError> {
        if r == NULL || r as usize > self.objs.len() {
            return Err(VmError::Fatal(format!("null/invalid reference {}", r)));
        }
        let o = &mut self.objs[(r - 1) as usize];
        if o.class.is_empty() { return Err(VmError::Fatal(format!("dangling reference {}", r))); }
        Ok(o)
    }

    pub fn str_of(&self, r: Ref) -> Option<&str> {
        match self.obj(r) {
            Ok(o) => match &o.data {
                ObjData::Str(s) => Some(s.as_str()),
                _ => None,
            },
            Err(_) => None,
        }
    }

    pub fn class_of(&self, r: Ref) -> Result<&str, VmError> {
        Ok(&self.obj(r)?.class)
    }

    /// Build the class table entry on demand from the loaded DEX files.
    /// Ensure `desc` and its whole superclass/interface hierarchy are loaded.
    pub fn ensure_hierarchy(&mut self, desc: &str) -> Result<(), VmError> {
        // Array descriptors (e.g. "[I", "[Ljava/lang/Object;") are runtime
        // classes whose superclass is Object/Cloneable/Serializable; they have
        // no class_def to load, so treat the hierarchy as already present.
        if desc.starts_with('[') { return Ok(()); }
        // Iterative with a visited set: the hand framework and the android.jar
        // overlay can disagree on interface direction (e.g. Editable/Spannable),
        // so a naive recursive walk over superclasses+interfaces can cycle.
        let mut seen: Vec<String> = Vec::new();
        let mut stack: Vec<String> = vec![String::from(desc)];
        while let Some(d) = stack.pop() {
            if seen.iter().any(|x| x == &d) { continue; }
            seen.push(d.clone());
            self.ensure_class(&d)?;
            let (sup, ifaces, alts) = {
                let c = self.classes.get(&d).ok_or_else(|| VmError::Fatal(format!("class not found: {}", d)))?;
                (c.superclass.clone(), c.interfaces.clone(), c.alt_superclasses.clone())
            };
            if let Some(s) = sup { if s != d { stack.push(s); } }
            for i in ifaces { if i != d { stack.push(i); } }
            // Alternate (SDK) superclasses are best-effort: a missing SDK-only
            // ancestor (e.g. java.lang.Character$Subset not in our java.* set)
            // must not fail loading the primary hand class.
            for a in alts {
                if a != d && self.ensure_class(&a).is_ok() { stack.push(a); }
            }
        }
        Ok(())
    }

    pub fn ensure_class(&mut self, desc: &str) -> Result<(), VmError> {
        // Array classes are synthesized at runtime (new-array/instance-of); a
        // class lookup for "[I" must not fall through to "class not found".
        if desc.starts_with('[') { return Ok(()); }
        if let Some(prev) = self.classes.get(desc) {
            // A class registered by reg_method/reg_class with dex_idx None is a
            // real builtin. A placeholder created implicitly by reg_method has
            // access == 0; if a DEX file defines that class (e.g. kotlin
            // stdlib classes in the APK), load the DEX definition and merge the
            // placeholder's native fallbacks into it.
            if prev.dex_idx.is_some() || prev.access != 0 || prev.auto_stub { return Ok(()); }
            let has_dex = self.dexs.iter().any(|d| d.class_def(desc).is_some());
            if !has_dex { return Ok(()); }
        }
        // Builtins are registered eagerly; if we reach here and no DEX defines
        // it, look through the DEX files.
        let mut found: Option<(usize, ClassDef)> = None;
        for (i, dex) in self.dexs.iter().enumerate() {
            if let Some(cd) = dex.class_def(desc) {
                found = Some((i, cd.clone()));
                break;
            }
        }
        // Later DEX files may define the same class with additional methods
        // (e.g. an APK that bundles part of kotlin-stdlib while the vendored
        // stdlib DEX provides more). Collect all definitions for member merging.
        // Never merge into boot-DEX classes (index 0): those are our framework
        // classes, and APKs contain R8-generated stub copies of Android classes
        // whose <clinit> throws NoClassDefFoundError (e.g. WindowInsetsAnimation).
        let mut extra_defs: Vec<(usize, ClassDef)> = Vec::new();
        let boot_class = found.as_ref().map(|x| x.0) == Some(0);
        if let Some(found_idx) = found.as_ref().map(|x| x.0) {
            for (i, dex) in self.dexs.iter().enumerate() {
                if i == found_idx { continue; }
                // Boot-DEX classes (index 0) are our hand-written framework:
                // never merge APK/stdlib copies of Android classes into them.
                // The generated ABI overlay DEX is the exception: it supplies
                // the SDK-declared members the hand framework lacks. Only its
                // members are merged (see below); its jar-derived interfaces
                // and superclass are ignored for boot classes so runtime
                // instanceof/hierarchy semantics stay those of the hand layer.
                if found_idx == 0 && !dex.overlay { continue; }
                if let Some(cd2) = dex.class_def(desc) { extra_defs.push((i, cd2.clone())); }
            }
        }
        let (dex_idx, cd) = match found {
            Some(x) => x,
            None => {
                // Phase 15: real APKs reference a huge Android/AndroidX surface.
                // Instead of failing with "class not found", synthesize a stub
                // class (Object subclass, no methods) and record it for the
                // missing-API report; unknown methods/fields on it fall back to
                // generic_android_stub / dynamic stub fields.
                if is_stub_api_class(desc) {
                    let class = Class {
                        desc: String::from(desc),
                        superclass: Some(String::from("Ljava/lang/Object;")),
                        interfaces: Vec::new(),
                        dex_idx: None,
                        access: 0x0001,
                        inst_fields: Vec::new(),
                        static_fields: Vec::new(),
                        static_values: Vec::new(),
                        methods: BTreeMap::new(),
                        initialized: true,
                        auto_stub: true,
                        class_annotations: Vec::new(),
                        method_annotations: BTreeMap::new(),
                        field_annotations: BTreeMap::new(),
                        alt_superclasses: Vec::new(),
                        field_aliases: BTreeMap::new(),
                    };
                    self.classes.insert(String::from(desc), class);
                    if self.stub_classes.len() < 20000 { self.stub_classes.push(String::from(desc)); }
                    if self.stub_trace {
                        let mut ctx = String::new();
                        for f in self.call_names.iter().rev().take(6) { ctx.push_str(" <- "); ctx.push_str(f); }
                        self.log_lines.push(alloc::format!("[stubclass] {} {}", desc, ctx));
                    }
                    return Ok(());
                }
                return Err(VmError::Fatal(format!("class not found: {}", desc)));
            }
        };
        let mut methods = BTreeMap::new();
        let mut add_methods = |vm: &Vm, d_idx: usize, cdef: &ClassDef, methods: &mut BTreeMap<String, MethodDef>, overwrite: bool| -> Result<(), VmError> {
            for em in cdef.direct_methods.iter().chain(cdef.virtual_methods.iter()) {
                let mid = vm.dexs[d_idx].method(em.method_idx)
                    .ok_or_else(|| VmError::Fatal(String::from("bad method idx")))?;
                let key = mid.proto.key(&mid.name);
                if !overwrite && methods.contains_key(&key) { continue; }
                let kind = if em.code.is_some() {
                    MethodKind::Dex { dex_idx: d_idx, method_idx: em.method_idx, code: em.code.clone().map(Arc::new) }
                } else if em.access & ACC_NATIVE != 0 {
                    match vm.native_id(&mid.class, &mid.name, &key) {
                        Some(id) => MethodKind::Native(id),
                        None => {
                            // APK-bundled classes with native methods (e.g.
                            // org.conscrypt.NativeCrypto): synthesize a stub
                            // that returns a default value instead of failing
                            // the whole class load.
                            MethodKind::Dex { dex_idx: d_idx, method_idx: em.method_idx, code: None }
                        }
                    }
                } else {
                    MethodKind::Dex { dex_idx: d_idx, method_idx: em.method_idx, code: None }
                };
                methods.insert(key.clone(), MethodDef { key, access: em.access, kind });
            }
            Ok(())
        };
        add_methods(self, dex_idx, &cd, &mut methods, true)?;
        for (d_idx, cdef) in extra_defs.iter() {
            add_methods(self, *d_idx, cdef, &mut methods, false)?;
        }
        let mut inst_fields = Vec::new();
        let mut static_fields = Vec::new();
        for ef in &cd.instance_fields {
            let fid = &self.dexs[dex_idx].fields[ef.field_idx as usize];
            inst_fields.push((fid.name.clone(), fid.typ.clone()));
        }
        // Merge extra instance fields from duplicate class definitions (skip names already present).
        for (d_idx, cdef) in extra_defs.iter() {
            for ef in cdef.instance_fields.iter() {
                if let Some(fid) = self.dexs[*d_idx].fields.get(ef.field_idx as usize) {
                    if !inst_fields.iter().any(|(n, _)| n == &fid.name) {
                        inst_fields.push((fid.name.clone(), fid.typ.clone()));
                    }
                }
            }
        }
        let mut static_values = Vec::new();
        for (i, ef) in cd.static_fields.iter().enumerate() {
            let fid = &self.dexs[dex_idx].fields[ef.field_idx as usize];
            static_fields.push((fid.name.clone(), fid.typ.clone()));
            // DEX encoded static values (e.g. R.id constants) are stored in the
            // class_def's static_values array; map them onto Val.
            let ev = cd.static_values.get(i);
            let val = match ev {
                Some(crate::dex::EncodedValue::Int(x)) => Val::Int(*x),
                Some(crate::dex::EncodedValue::Long(x)) => Val::Long(*x),
                Some(crate::dex::EncodedValue::Float(x)) => Val::Float(*x),
                Some(crate::dex::EncodedValue::Double(x)) => Val::Double(*x),
                Some(crate::dex::EncodedValue::Bool(b)) => Val::Int(if *b { 1 } else { 0 }),
                Some(crate::dex::EncodedValue::String(st)) => {
                    let sr = self.alloc_string(st);
                    Val::Ref(sr)
                }
                Some(crate::dex::EncodedValue::Type(td)) => {
                    // static field may hold a Class object (const-class-like)
                    let r = match self.alloc_class_obj(td) { Ok(r) => r, Err(_) => NULL };
                    Val::Ref(r)
                }
                Some(crate::dex::EncodedValue::Null) | None => Val::default_for(&fid.typ),
                Some(crate::dex::EncodedValue::Enum(_, _)) | Some(crate::dex::EncodedValue::Array(_)) | Some(crate::dex::EncodedValue::Annotation(_)) | Some(crate::dex::EncodedValue::Other) => Val::default_for(&fid.typ),
            };
            static_values.push(val);
        }
        for (d_idx, cdef) in extra_defs.iter() {
            for (i, ef) in cdef.static_fields.iter().enumerate() {
                let fid = match self.dexs[*d_idx].fields.get(ef.field_idx as usize) { Some(f) => f.clone(), None => continue };
                if static_fields.iter().any(|(n, _)| n == &fid.name) { continue; }
                static_fields.push((fid.name.clone(), fid.typ.clone()));
                let ev = cdef.static_values.get(i);
                let val = match ev {
                    Some(crate::dex::EncodedValue::Int(x)) => Val::Int(*x),
                    Some(crate::dex::EncodedValue::Long(x)) => Val::Long(*x),
                    Some(crate::dex::EncodedValue::Float(x)) => Val::Float(*x),
                    Some(crate::dex::EncodedValue::Double(x)) => Val::Double(*x),
                    Some(crate::dex::EncodedValue::Bool(b)) => Val::Int(if *b { 1 } else { 0 }),
                    Some(crate::dex::EncodedValue::String(st)) => { let sr = self.alloc_string(st); Val::Ref(sr) }
                    Some(crate::dex::EncodedValue::Type(td)) => { let r = self.alloc_class_obj(td).unwrap_or(NULL); Val::Ref(r) }
                    _ => Val::default_for(&fid.typ),
                };
                static_values.push(val);
            }
        }
        // Field aliases across duplicate definitions: when an extra def
        // declares a field that the primary def lacks, but the primary def has
        // an otherwise-unmapped field of the same type, map the extra name to
        // the primary name so merged methods read/write the same slot.
        let mut field_aliases: BTreeMap<String, String> = BTreeMap::new();
        {
            // Primary-definition fields only (extra defs' fields were merged
            // into inst_fields above and have no independent storage).
            let mut prim_inst: Vec<(String, String)> = Vec::new();
            for ef in cd.instance_fields.iter() {
                if let Some(fid) = self.dexs[dex_idx].fields.get(ef.field_idx as usize) {
                    prim_inst.push((fid.name.clone(), fid.typ.clone()));
                }
            }
            let mut used: Vec<String> = Vec::new();
            let mut extra_inst: Vec<(String, String)> = Vec::new();
            for (d_idx, cdef) in extra_defs.iter() {
                for ef in cdef.instance_fields.iter() {
                    if let Some(fid) = self.dexs[*d_idx].fields.get(ef.field_idx as usize) {
                        if !prim_inst.iter().any(|(n, _)| n == &fid.name) && !extra_inst.iter().any(|(n, _)| n == &fid.name) {
                            extra_inst.push((fid.name.clone(), fid.typ.clone()));
                        }
                    }
                }
            }
            // When the extra definition has the same number of instance
            // fields with identical types in declaration order (a pure rename,
            // e.g. Kotlin Pair first/second vs R8 h/i), map positionally.
            let positional_inst = extra_inst.len() == prim_inst.len()
                && extra_inst.iter().zip(prim_inst.iter()).all(|((_, et), (_, pt))| et == pt);
            if positional_inst {
                for ((en, _), (pn, _)) in extra_inst.iter().zip(prim_inst.iter()) {
                    if en != pn { field_aliases.insert(en.clone(), pn.clone()); }
                }
            } else {
                for (en, et) in extra_inst.iter() {
                    let cands: Vec<String> = prim_inst.iter().filter(|(pn, pt)| pt == et && !used.contains(pn)).map(|(pn, _)| pn.clone()).collect();
                    if cands.len() == 1 {
                        field_aliases.insert(en.clone(), cands[0].clone());
                        used.push(cands[0].clone());
                    }
                }
            }
            let mut prim_static: Vec<(String, String)> = Vec::new();
            for ef in cd.static_fields.iter() {
                if let Some(fid) = self.dexs[dex_idx].fields.get(ef.field_idx as usize) {
                    prim_static.push((fid.name.clone(), fid.typ.clone()));
                }
            }
            let mut used_s: Vec<String> = Vec::new();
            let mut extra_s: Vec<(String, String)> = Vec::new();
            for (d_idx, cdef) in extra_defs.iter() {
                for ef in cdef.static_fields.iter() {
                    if let Some(fid) = self.dexs[*d_idx].fields.get(ef.field_idx as usize) {
                        if !prim_static.iter().any(|(n, _)| n == &fid.name) && !extra_s.iter().any(|(n, _)| n == &fid.name) {
                            extra_s.push((fid.name.clone(), fid.typ.clone()));
                        }
                    }
                }
            }
            let positional_static = extra_s.len() == prim_static.len()
                && extra_s.iter().zip(prim_static.iter()).all(|((_, et), (_, pt))| et == pt);
            if positional_static {
                for ((en, _), (pn, _)) in extra_s.iter().zip(prim_static.iter()) {
                    if en != pn { field_aliases.insert(en.clone(), pn.clone()); }
                }
            } else {
                for (en, et) in extra_s.iter() {
                    let cands: Vec<String> = prim_static.iter().filter(|(pn, pt)| pt == et && !used_s.contains(pn)).map(|(pn, _)| pn.clone()).collect();
                    if cands.len() == 1 {
                        field_aliases.insert(en.clone(), cands[0].clone());
                        used_s.push(cands[0].clone());
                    }
                }
            }
        }
        // Merge native fallback methods registered for this class (via
        // reg_method before the DEX definition was loaded) that the DEX
        // definition itself does not provide.
        let placeholder = self.classes.remove(desc).filter(|c| c.dex_idx.is_none() && c.access == 0);
        if let Some(ph) = &placeholder {
            for (k, m) in ph.methods.iter() {
                if !methods.contains_key(k) { methods.insert(k.clone(), MethodDef { key: String::new(), access: m.access, kind: m.kind.clone() }); }
            }
            for (n, t) in ph.inst_fields.iter() {
                if !inst_fields.iter().any(|(x, _)| x == n) { inst_fields.push((n.clone(), t.clone())); }
            }
            for (i, (n, t)) in ph.static_fields.iter().enumerate() {
                if !static_fields.iter().any(|(x, _)| x == n) {
                    static_fields.push((n.clone(), t.clone()));
                    static_values.push(ph.static_values.get(i).copied().unwrap_or_else(|| Val::default_for(t)));
                }
            }
        }
        let mut alt_superclasses: Vec<String> = Vec::new();
        let mut interfaces = cd.interfaces.clone();
        // Overlay SDK shape flags (interface/abstract/enum/final) can refine
        // the hand framework's declared class modifiers; keep the hand flag
        // bits but OR in the SDK shape so Class.isInterface()/getModifiers()
        // match the android.jar contract.
        let mut access_extra: u32 = 0;
        for (_d_idx, cdef) in extra_defs.iter() {
            let is_overlay = self.dexs.get(*_d_idx).map(|d| d.overlay).unwrap_or(false);
            if is_overlay {
                // Interface / enum / abstract are structural ABI attributes:
                // merge them into the class shape. Do NOT copy ACC_FINAL from
                // the SDK jar (apps subclass framework classes in tests).
                access_extra |= cdef.access & (ACC_INTERFACE | ACC_ABSTRACT | 0x4000);
            }
            // Merge interfaces from duplicate definitions (overlay = SDK
            // contract; R8 may strip marker interfaces from APK copies).
            for iface in cdef.interfaces.iter() {
                if !interfaces.contains(iface) {
                    // Avoid introducing interface cycles: the overlay is derived
                    // from android.jar and may declare `A : B` where our hand
                    // framework has `B : A` (e.g. Editable/Spannable).
                    if !self.interface_reaches(iface, desc) {
                        interfaces.push(iface.clone());
                    }
                }
            }
            // SDK superclass: keep the hand superclass as primary (its methods
            // are what apps run against) but record the SDK super as an
            // alternate so instanceof/casts and reflection see the real chain
            // (e.g. widget.LinearLayout -> view.LinearLayout vs SDK ViewGroup).
            if let Some(sc) = &cdef.superclass {
                if cdef.access & 0x0200 != 0 { continue; }
                if Some(sc) != cd.superclass.as_ref() && !alt_superclasses.contains(sc) && sc != "Ljava/lang/Object;" {
                    alt_superclasses.push(sc.clone());
                }
            }
        }
        let class = Class {
            desc: String::from(desc),
            superclass: cd.superclass.clone(),
            interfaces,
            dex_idx: Some(dex_idx),
            alt_superclasses,
            field_aliases,
            access: cd.access | access_extra,
            inst_fields,
            static_fields,
            static_values,
            methods,
            initialized: false,
            auto_stub: false,
            class_annotations: cd.annotations.clone(),
            method_annotations: {
                let mut m = BTreeMap::new();
                for (midx, anns) in cd.method_annotations.iter() {
                    if let Some(mid) = self.dexs[dex_idx].method(*midx) {
                        let key = mid.proto.key(&mid.name);
                        m.insert(key, anns.clone());
                    }
                }
                m
            },
            field_annotations: {
                let mut m = BTreeMap::new();
                for (fidx, anns) in cd.field_annotations.iter() {
                    if let Some(fid) = self.dexs[dex_idx].fields.get(*fidx as usize) {
                        m.insert(fid.name.clone(), anns.clone());
                    }
                }
                m
            },
        };
        self.classes.insert(String::from(desc), class);
        Ok(())
    }

    pub fn reg_class(&mut self, desc: &str, superclass: Option<&str>, interfaces: &[&str], access: u32) {
        if let Some(c) = self.classes.get_mut(desc) {
            // re-registration: merge new interfaces/access (builtin refinements)
            for i in interfaces.iter() {
                if !c.interfaces.iter().any(|x| x == i) { c.interfaces.push(String::from(*i)); }
            }
            if c.superclass.is_none() { c.superclass = superclass.map(String::from); }
            // A placeholder created by reg_method (superclass Object) may be
            // refined by a later reg_class with a real superclass.
            if let Some(sc) = superclass {
                if c.superclass.as_deref() == Some("Ljava/lang/Object;") && sc != "Ljava/lang/Object;" {
                    c.superclass = Some(String::from(sc));
                }
            }
            c.access |= access;
            return;
        }
        let class = Class {
            desc: String::from(desc),
            superclass: superclass.map(String::from),
            interfaces: interfaces.iter().map(|s| String::from(*s)).collect(),
            dex_idx: None,
            access,
            inst_fields: Vec::new(),
            static_fields: Vec::new(),
            static_values: Vec::new(),
            methods: BTreeMap::new(),
            initialized: true,
            auto_stub: false,
            class_annotations: Vec::new(),
            method_annotations: BTreeMap::new(),
            field_annotations: BTreeMap::new(),
            alt_superclasses: Vec::new(),
            field_aliases: BTreeMap::new(),
        };
        self.classes.insert(String::from(desc), class);
    }

    pub fn reg_method(&mut self, class: &str, name: &str, key: &str, access: u32, func: NativeFn) {
        let full = format!("{}{}", name, proto_key_of(name, key));
        let id = self.register_native(class, name, key, func);
        if !self.classes.contains_key(class) {
            // registration order is flexible: create a placeholder class entry
            let c = Class {
                desc: String::from(class), superclass: Some(String::from("Ljava/lang/Object;")),
                interfaces: Vec::new(), dex_idx: None, access: 0,
                inst_fields: Vec::new(), static_fields: Vec::new(), static_values: Vec::new(),
                methods: BTreeMap::new(), initialized: true, auto_stub: false,
                class_annotations: Vec::new(), method_annotations: BTreeMap::new(), field_annotations: BTreeMap::new(),
                alt_superclasses: Vec::new(),
                field_aliases: BTreeMap::new(),
            };
            self.classes.insert(String::from(class), c);
        }
        if let Some(c) = self.classes.get_mut(class) {
            c.methods.insert(full, MethodDef { key: String::new(), access, kind: MethodKind::Native(id) });
            // A builtin class with a native <clinit> must still be initialized on first use.
            if name == "<clinit>" { c.initialized = false; }
        }
    }

    /// Register an alternative field name that maps onto an existing field slot (used when a
    /// DEX/Java class reads a field by a name our builtin class stores under a different name).
    pub fn reg_field_alias(&mut self, class: &str, alias: &str, target: &str) {
        if let Some(c) = self.classes.get_mut(class) {
            c.field_aliases.insert(String::from(alias), String::from(target));
        }
    }

    pub fn reg_inst_field(&mut self, class: &str, name: &str, typ: &str) {
        if !self.classes.contains_key(class) {
            self.reg_class(class, Some("Ljava/lang/Object;"), &[], 0);
        }
        if let Some(c) = self.classes.get_mut(class) {
            c.inst_fields.push((String::from(name), String::from(typ)));
        }
    }

    pub fn reg_static_field(&mut self, class: &str, name: &str, typ: &str) {
        if let Some(c) = self.classes.get_mut(class) {
            c.static_fields.push((String::from(name), String::from(typ)));
            c.static_values.push(Val::default_for(typ));
        }
    }

    pub fn instance_field_count(&self, desc: &str) -> Result<usize, VmError> {
        let mut n = 0usize;
        let mut cur = Some(String::from(desc));
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { return Err(VmError::Fatal(String::from("class hierarchy too deep"))); }
            let c = self.classes.get(&d).ok_or_else(|| VmError::Fatal(format!("class not found: {}", d)))?;
            n += c.inst_fields.len();
            cur = c.superclass.clone();
        }
        Ok(n)
    }

    /// Resolve an instance field name on `desc` to (obj slot).
    pub fn instance_field_slot(&self, desc: &str, name: &str) -> Result<usize, VmError> {
        let mut cur = Some(String::from(desc));
        let mut base = 0usize;
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { return Err(VmError::Fatal(String::from("class hierarchy too deep"))); }
            let c = self.classes.get(&d).ok_or_else(|| VmError::Fatal(format!("class not found: {}", d)))?;
            // Aliased names take precedence: the merged extra-definition field
            // has no own storage and must map onto the primary field's slot.
            if let Some(alias) = c.field_aliases.get(name) {
                for (i, (n, _)) in c.inst_fields.iter().enumerate() {
                    if n == alias { return Ok(base + i); }
                }
            }
            for (i, (n, _)) in c.inst_fields.iter().enumerate() {
                if n == name { return Ok(base + i); }
            }
            base += c.inst_fields.len();
            cur = c.superclass.clone();
        }
        Err(VmError::Fatal(format!("field {} not found in {}", name, desc)))
    }

    /// Resolve an instance field by declaring class (DEX field references name
    /// the declaring class). A subclass may declare a field with the same name;
    /// we must start the lookup from the declaring class and add the offset of
    /// the subclass's own fields.
    pub fn instance_field_slot_from(&self, obj_class: &str, declaring_class: &str, name: &str) -> Result<usize, VmError> {
        let mut base = 0usize;
        let mut cur = Some(String::from(obj_class));
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { return Err(VmError::Fatal(String::from("class hierarchy too deep"))); }
            let c = self.classes.get(&d).ok_or_else(|| VmError::Fatal(format!("class not found: {}", d)))?;
            if d == declaring_class {
                if let Some(alias) = c.field_aliases.get(name) {
                    for (i, (n, _)) in c.inst_fields.iter().enumerate() {
                        if n == alias { return Ok(base + i); }
                    }
                }
                for (i, (n, _)) in c.inst_fields.iter().enumerate() {
                    if n == name { return Ok(base + i); }
                }
                break;
            }
            base += c.inst_fields.len();
            cur = c.superclass.clone();
        }
        // Fallback: name-based lookup from the object's class (covers mismatched refs).
        self.instance_field_slot(obj_class, name)
    }

    /// Look up a Kotlin/Java 8 interface default method: `<iface>$DefaultImpls`
    /// static method taking the receiver as the first argument. Returns
    /// (DefaultImpls owner, actual method key).
    pub fn find_interface_default_impl(&mut self, class_desc: &str, key: &str) -> Option<(String, String)> {
        let mut stack: Vec<String> = Vec::new();
        let mut cur = Some(String::from(class_desc));
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { break; }
            if let Some(c) = self.classes.get(&d) { stack.extend(c.interfaces.iter().cloned()); }
            cur = self.classes.get(&d).and_then(|c| c.superclass.clone());
        }
        let mut visited = 0usize;
        while let Some(i) = stack.pop() {
            visited += 1;
            if visited > 128 { break; }
            let dimpl = format!("{}$DefaultImpls;", &i[..i.len().saturating_sub(1)]);
            if self.ensure_hierarchy(&dimpl).is_ok() {
                if let Some(c) = self.classes.get(&dimpl) {
                    if c.methods.contains_key(key) { return Some((dimpl.clone(), String::from(key))); }
                    let alt = if let Some(p) = key.find('(') {
                        let name = &key[..p];
                        let rest = &key[p + 1..];
                        if let Some(q) = rest.find(')') {
                            alloc::format!("{}({}{}){}", name, i, &rest[..q], &rest[q + 1..])
                        } else { String::new() }
                    } else { String::new() };
                    if !alt.is_empty() && c.methods.contains_key(&alt) { return Some((dimpl.clone(), alt)); }
                }
            }
            if let Some(c) = self.classes.get(&i) { for sup in c.interfaces.clone() { stack.push(sup); } }
        }
        None
    }

    /// True if `from` (an interface) transitively extends/reaches `target`
    /// through the already-loaded class table (used to prevent cycles when
    /// merging overlay interfaces into hand framework classes).
    fn native_is_abstract(&self, _class_desc: &str, _key: &str) -> bool { false }

    fn interface_reaches(&self, from: &str, target: &str) -> bool {
        let mut seen: Vec<String> = Vec::new();
        let mut stack: Vec<String> = vec![String::from(from)];
        while let Some(d) = stack.pop() {
            if d == target { return true; }
            if seen.contains(&d) { continue; }
            seen.push(d.clone());
            if seen.len() > 256 { return false; }
            if let Some(c) = self.classes.get(&d) {
                if let Some(sc) = &c.superclass { stack.push(sc.clone()); }
                for i in c.interfaces.iter() { stack.push(i.clone()); }
            }
        }
        false
    }

    /// Find a real (non-overlay) method with the same name whose parameters are
    /// compatible with the requested key's parameters. Used when an APK calls an
    /// SDK signature that differs from our hand framework only in return type or
    /// erasure (e.g. `Handler.removeCallbacks(Runnable)V` vs our `...Z`).
    fn find_compatible_method(&self, class_desc: &str, key: &str) -> Option<(String, String)> {
        let lp = key.find('(')?;
        let rp = key.find(')')?;
        let name = &key[..lp];
        let want = parse_param_descs(&key[lp + 1..rp]);
        let mut stack: Vec<String> = vec![String::from(class_desc)];
        let mut seen: Vec<String> = Vec::new();
        let mut visited = 0usize;
        while let Some(d) = stack.pop() {
            if seen.contains(&d) { continue; }
            seen.push(d.clone());
            visited += 1;
            if visited > 64 { break; }
            if let Some(c) = self.classes.get(&d) {
                for (k, m) in c.methods.iter() {
                    if !k.starts_with(name) { continue; }
                    let klp = match k.find('(') { Some(x) => x, None => continue };
                    if &k[..klp] != name { continue; }
                    let krp = match k.find(')') { Some(x) => x, None => continue };
                    let have = parse_param_descs(&k[klp + 1..krp]);
                    if have.len() != want.len() { continue; }
                    if !have.iter().zip(want.iter()).all(|(h, w)| self.param_compatible(w, h)) { continue; }
                    if let MethodKind::Dex { dex_idx, .. } = &m.kind {
                        if self.dexs.get(*dex_idx).map(|x| x.overlay).unwrap_or(false) { continue; }
                    } else if let MethodKind::Native(_) = &m.kind {
                        // Native fallbacks such as interface abstract markers must
                        // not be selected as the implementation of an overlay call.
                        if (m.access & ACC_ABSTRACT) != 0 { continue; }
                        if self.native_is_abstract(&d, k) { continue; }
                    }
                    if (m.access & ACC_ABSTRACT) != 0 { continue; }
                    return Some((d.clone(), k.clone()));
                }
                if let Some(sc) = &c.superclass { stack.push(sc.clone()); }
                for i in c.interfaces.iter() { stack.push(i.clone()); }
            }
        }
        None
    }

    fn param_compatible(&self, want: &str, have: &str) -> bool {
        if want == have { return true; }
        if have == "Ljava/lang/Object;" { return true; }
        // primitive widening
        match (want, have) {
            ("J", "I" | "S" | "B" | "C") => return true,
            ("F", "I" | "J" | "S" | "B" | "C") => return true,
            ("D", "I" | "J" | "F" | "S" | "B" | "C") => return true,
            ("I", "S" | "B" | "C") => return true,
            _ => {}
        }
        if want.starts_with('L') && have.starts_with('L') {
            // want is the declared argument type, have is our parameter type:
            // compatible if want is assignable to have.
            return self.is_instance_of(want, have) || self.is_instance_of(have, want);
        }
        if want.starts_with('[') && have.starts_with('[') {
            // Array erasure difference (e.g. Parcelable[] vs Object[]): the
            // element type of the declared argument must be assignable to our
            // parameter's element type.
            let w = want.trim_start_matches('[');
            let h = have.trim_start_matches('[');
            if w == h { return true; }
            if h == "Ljava/lang/Object;" { return true; }
            if w.starts_with('L') && h.starts_with('L') {
                return self.is_instance_of(w, h) || self.is_instance_of(h, w);
            }
            return false;
        }
        false
    }

    pub fn find_method(&self, class_desc: &str, key: &str) -> Option<(String, &MethodDef)> {
        // Arrays are instances of java.lang.Object (clone, equals, hashCode, toString).
        if class_desc.starts_with('[') {
            return self.find_method("Ljava/lang/Object;", key);
        }
        // 1. walk the class hierarchy
        let mut cur = Some(String::from(class_desc));
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { return None; }
            let c = match self.classes.get(&d) { Some(c) => c, None => return None };
            if let Some(m) = c.methods.get(key) {
                let usable = match &m.kind {
                    MethodKind::Native(_) => true,
                    // APK-bundled native methods (e.g. org.conscrypt.NativeCrypto)
                    // have no DEX body: route them to generic_android_stub.
                    MethodKind::Dex { code, .. } => code.is_some() || (m.access & ACC_NATIVE != 0),
                };
                if usable { return Some((d, m)); }
            }
            cur = c.superclass.clone();
        }
        // 1a. alternate superclasses from duplicate definitions in other DEX files.
        // Collect from every class along the primary hierarchy (an R8-rewritten
        // class may appear deeper, e.g. ArraysKt -> ArraysKt___ArraysKt).
        {
            let mut alt_stack: Vec<String> = Vec::new();
            let mut cur = Some(String::from(class_desc));
            let mut depth = 0;
            while let Some(d) = cur {
                depth += 1;
                if depth > 64 { break; }
                if let Some(c) = self.classes.get(&d) {
                    for sc in c.alt_superclasses.iter() {
                        if !alt_stack.contains(sc) { alt_stack.push(sc.clone()); }
                    }
                    cur = c.superclass.clone();
                } else { break; }
            }
            let mut visited = 0usize;
            while let Some(sup) = alt_stack.pop() {
                visited += 1;
                if visited > 64 { break; }
                if sup == class_desc { continue; }
                if let Some((o, m)) = self.find_method(&sup, key) {
                    let usable = match &m.kind {
                        MethodKind::Native(_) => true,
                        MethodKind::Dex { code, .. } => code.is_some() || (m.access & ACC_NATIVE != 0),
                    };
                    if usable { return Some((o, m)); }
                }
            }
        }
        // 1a2. Java 8 / Kotlin interface default methods: walk the interfaces
        // implemented by the class hierarchy and use a DEX method that has a
        // real body (e.g. androidx.lifecycle.DefaultLifecycleObserver.onStart).
        {
            let mut ifaces: Vec<String> = Vec::new();
            let mut cur = Some(String::from(class_desc));
            let mut depth = 0;
            while let Some(d) = cur {
                depth += 1;
                if depth > 64 { break; }
                if let Some(c) = self.classes.get(&d) {
                    for i in c.interfaces.iter() { if !ifaces.contains(i) { ifaces.push(i.clone()); } }
                    cur = c.superclass.clone();
                } else { break; }
            }
            let mut visited: Vec<String> = Vec::new();
            let mut idx = 0usize;
            while idx < ifaces.len() {
                let i = ifaces[idx].clone();
                idx += 1;
                if visited.contains(&i) { continue; }
                visited.push(i.clone());
                if visited.len() > 128 { break; }
                if let Some(c) = self.classes.get(&i) {
                    if let Some(m) = c.methods.get(key) {
                        let usable = match &m.kind {
                            MethodKind::Native(_) => true,
                            // APK-bundled native methods (e.g. org.conscrypt.NativeCrypto)
                            // have no implementation: route them to generic_android_stub.
                            MethodKind::Dex { code, .. } => code.is_some() || (m.access & ACC_NATIVE != 0),
                        };
                        if usable { return Some((i.clone(), m)); }
                    }
                    for sup in c.interfaces.iter() {
                        if !ifaces.contains(sup) { ifaces.push(sup.clone()); }
                    }
                }
            }
        }
        // 1b. native fallback stubs (only after the DEX hierarchy has no implementation)
        let mut cur = Some(String::from(class_desc));
        let mut depth = 0;
        let mut android_owner: Option<String> = None;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { break; }
            if self.native_methods.contains_key(&format!("{}.{}", d, key)) {
                return Some((d.clone(), &NATIVE_STUB));
            }
            // Generic API fallback: android.* framework classes (our Kotlin
            // framework DEX + auto-stubs) always fall back for missing AOSP
            // methods; third-party framework DEX classes (androidx.*, kotlinx.*,
            // kotlin/reflect) only when they are auto-stubs, so real DEX
            // abstract/interface methods keep their own resolution.
            if android_owner.is_none() && is_stub_api_class(&d) {
                let is_dex = self.classes.get(&d).map(|c| c.dex_idx.is_some()).unwrap_or(false);
                if d.starts_with("Landroid/") || !is_dex { android_owner = Some(d.clone()); }
            }
            cur = self.classes.get(&d).and_then(|c| c.superclass.clone());
        }
        // 1c. generic Android API fallback: unknown methods on android.* classes (or
        // classes deriving from them) are answered with type-appropriate defaults.
        // Synthetic constructors (`<init>`) are allowed too (no-op), so classes
        // that only exist in AOSP with different constructors can be allocated.
        if let Some(d) = android_owner {
            if !key.starts_with('<') || key.starts_with("<init>") {
                return Some((d, &NATIVE_STUB));
            }
        }
        // 2. walk implemented interfaces (default methods)
        let mut stack: Vec<String> = Vec::new();
        let mut cur = Some(String::from(class_desc));
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 64 { break; }
            if let Some(c) = self.classes.get(&d) { stack.extend(c.interfaces.iter().cloned()); }
            cur = self.classes.get(&d).and_then(|c| c.superclass.clone());
        }
        let mut visited = 0usize;
        while let Some(i) = stack.pop() {
            visited += 1;
            if visited > 128 { break; }
            if let Some(c) = self.classes.get(&i) {
                if let Some(m) = c.methods.get(key) {
                    let usable = match &m.kind {
                        MethodKind::Native(_) => true,
                        MethodKind::Dex { code, .. } => code.is_some() || (m.access & ACC_NATIVE != 0),
                    };
                    if usable { return Some((i, m)); }
                }
                // Auto-stubbed framework interfaces (synthesized, no methods):
                // any method call on an implementation falls back to the
                // generic stub, like the android.* class fallback above.
                if c.auto_stub && !key.starts_with('<') {
                    return Some((i.clone(), &NATIVE_STUB));
                }
                for sup in c.interfaces.iter() { stack.push(sup.clone()); }
            }
        }
        None
    }

    pub fn superclass_of(&self, desc: &str) -> Option<String> {
        self.classes.get(desc).and_then(|c| c.superclass.clone())
    }

    /// Is `sub` equal to or a subclass of `sup`?
    pub fn is_instance_of(&self, sub: &str, sup: &str) -> bool {
        if sub == sup { return true; }
        if sub.starts_with('[') {
            if sup == "Ljava/lang/Object;" || sup == "Ljava/lang/Cloneable;" || sup == "Ljava/io/Serializable;" { return true; }
            if sup.starts_with('[') {
                // Arrays are covariant: T[] is assignable to U[] when T is
                // assignable to U.  Elements that are themselves arrays (e.g.
                // [[Ljava/lang/Class; -> [Ljava/lang/Object;) are reference
                // types, so recurse on the element descriptors. Primitive
                // arrays (e.g. [S, [I) are NOT assignable to [Ljava/lang/Object;.
                let se = &sub[1..];
                let ue = &sup[1..];
                let se_ref = se.starts_with('L') || se.starts_with('[');
                if ue == "Ljava/lang/Object;" { return se_ref; }
                if se == ue { return true; }
                if se.starts_with('L') && ue.starts_with('L') {
                    // arrays of reference types are covariant; the VM does not
                    // track runtime array types per element class, so accept
                    // any [L...; to any [L...; (checks are conservative).
                    return true;
                }
                if se.starts_with('[') && ue.starts_with('[') {
                    return self.is_instance_of(se, ue);
                }
                return false;
            }
            return false;
        }
        if sup.starts_with('[') { return false; }
        // Auto-stubbed framework classes are synthesized with no supertypes;
        // they satisfy any interface/class cast so real APKs proceed past
        // missing framework classes. Likewise, casting to a missing framework
        // class/interface is permitted (it can only be satisfied by a stub).
        if let Some(c0) = self.classes.get(sub) {
            if c0.auto_stub { return true; }
        }
        if let Some(c1) = self.classes.get(sup) {
            if c1.auto_stub { return true; }
        }
        // Iterative BFS over superclasses and interfaces with a visited set:
        // the hand framework and the android.jar overlay can disagree on
        // interface direction (e.g. Spannable : Editable vs Editable :
        // Spannable), so cycles are possible and recursion would overflow.
        let mut visited: Vec<String> = Vec::new();
        let mut stack: Vec<String> = vec![String::from(sub)];
        let mut visited_count = 0usize;
        while let Some(d) = stack.pop() {
            if d == sup { return true; }
            if visited.contains(&d) { continue; }
            visited.push(d.clone());
            visited_count += 1;
            if visited_count > 512 { return false; }
            let c = match self.classes.get(&d) { Some(c) => c, None => continue };
            // NOTE: do NOT treat an auto-stub ancestor as satisfying every
            // cast: an app class implementing a missing framework interface
            // (e.g. android.nfc.NfcAdapter$ReaderCallback) would then match any
            // target type (broke AppCompat's instance-of AppCompatWindowCallback).
            if let Some(sc) = &c.superclass { stack.push(sc.clone()); }
            for sc in c.alt_superclasses.iter() { stack.push(sc.clone()); }
            for i in c.interfaces.iter() { stack.push(i.clone()); }
        }
        false
    }

    pub fn class_info(&self, desc: &str) -> Option<&Class> { self.classes.get(desc) }

    /// True if `desc` has a synthetic no-arg constructor with a real DEX body
    /// in a non-overlay DEX (i.e. a concrete hand-framework class whose SDK
    /// shape marks it abstract, e.g. android.net.Uri).
    pub fn has_real_noarg_ctor(&self, desc: &str) -> bool {
        match self.classes.get(desc).and_then(|c| c.methods.get("<init>()V")) {
            Some(m) => match &m.kind {
                MethodKind::Dex { dex_idx, code, .. } => code.is_some() && self.dexs.get(*dex_idx).map(|d| !d.overlay).unwrap_or(false),
                _ => true,
            },
            None => false,
        }
    }

    /// Interfaces implemented by `desc` as seen by reflection (hand
    /// framework interfaces merged with the SDK overlay's contract).
    pub fn interfaces_of(&self, desc: &str) -> Vec<String> {
        self.classes.get(desc).map(|c| c.interfaces.clone()).unwrap_or_default()
    }

    /// Superclass as seen by java.lang.Class.getSuperclass(): prefer the SDK
    /// (overlay/android.jar) superclass when the hand framework flattened the
    /// hierarchy; behavior dispatch still uses `superclass`.
    pub fn reflect_superclass_of(&self, desc: &str) -> Option<String> {
        if let Some(c) = self.classes.get(desc) {
            if let Some(sc) = c.alt_superclasses.first() {
                return Some(sc.clone());
            }
            return c.superclass.clone();
        }
        None
    }

    /// True when any loaded DEX really defines `desc` (used by reflection probes
    /// so Class.forName does not synthesize auto-stubs).
    pub fn dex_defines(&self, desc: &str) -> bool {
        self.dexs.iter().any(|d| d.class_def(desc).is_some())
    }

    // ---- field access ---------------------------------------------------

    pub fn get_instance_field(&self, obj: Ref, name: &str) -> Result<Val, VmError> {
        let o = self.obj(obj)?;
        let slot = self.instance_field_slot(&o.class, name)?;
        Ok(o.fields[slot])
    }

    pub fn set_instance_field(&mut self, obj: Ref, name: &str, v: Val) -> Result<(), VmError> {
        let desc = self.obj(obj)?.class.clone();
        let slot = self.instance_field_slot(&desc, name)?;
        self.obj_mut(obj)?.fields[slot] = v;
        Ok(())
    }

    pub fn get_static_field(&mut self, class: &str, name: &str) -> Result<Val, VmError> {
        self.ensure_hierarchy(class)?;
        self.ensure_clinit(class)?;
        let c = self.classes.get(class).ok_or_else(|| VmError::Fatal(format!("class not found: {}", class)))?;
        for (i, (n, _)) in c.static_fields.iter().enumerate() {
            if n == name { return Ok(c.static_values[i]); }
        }
        // static field may be declared in a superclass
        let sup_opt = c.superclass.clone();
        let ifaces = c.interfaces.clone();
        if let Some(sup) = sup_opt {
            if sup != "Ljava/lang/Object;" || is_stub_api_class(class) {
                if let Ok(v) = self.get_static_field(&sup, name) { return Ok(v); }
            }
        }
        // ... or inherited from an implemented interface (JVM field resolution
        // includes superinterfaces; DEX reads `sget-object DavPropertyName.NAMESPACE`
        // where NAMESPACE is declared on XmlSerializable/DavConstants).
        for iface in ifaces {
            if let Ok(v) = self.get_static_field(&iface, name) { return Ok(v); }
        }
        if is_stub_api_class(class) {
            // Dynamic static field on a stub class. Kotlin `object` singletons are
            // accessed through the static INSTANCE / Companion fields.
            let val = if name == "INSTANCE" {
                let r = self.alloc_obj(class).unwrap_or(NULL);
                Val::Ref(r)
            } else if name == "Companion" {
                let comp = format!("{}Companion;", &class[..class.len().saturating_sub(1)]);
                let r = self.alloc_obj(&comp).unwrap_or(NULL);
                Val::Ref(r)
            } else { Val::Int(0) };
            self.record_stub_field(class, name);
            if let Some(c) = self.classes.get_mut(class) {
                c.static_fields.push((String::from(name), String::from("Ljava/lang/Object;")));
                c.static_values.push(val);
            }
            return Ok(val);
        }
        Err(VmError::Fatal(format!("static field {}.{} not found", class, name)))
    }

    pub fn record_stub_field(&mut self, class: &str, name: &str) {
        let k = format!("{}.{}", class, name);
        let e = self.stub_static_fields.entry(k).or_insert(0);
        *e += 1;
    }

    pub fn set_static_field(&mut self, class: &str, name: &str, v: Val) -> Result<(), VmError> {
        self.ensure_hierarchy(class)?;
        self.ensure_clinit(class)?;
        let c = self.classes.get_mut(class).ok_or_else(|| VmError::Fatal(format!("class not found: {}", class)))?;
        for (i, (n, _)) in c.static_fields.iter().enumerate() {
            if n == name { c.static_values[i] = v; return Ok(()); }
        }
        if let Some(sup) = c.superclass.clone() {
            if sup != "Ljava/lang/Object;" || is_stub_api_class(class) {
                if self.set_static_field(&sup, name, v).is_ok() { return Ok(()); }
            }
        }
        if is_stub_api_class(class) {
            self.record_stub_field(class, name);
            if let Some(c) = self.classes.get_mut(class) {
                c.static_fields.push((String::from(name), String::from("Ljava/lang/Object;")));
                c.static_values.push(v);
            }
            return Ok(());
        }
        Err(VmError::Fatal(format!("static field {}.{} not found", class, name)))
    }

    /// Run `<clinit>` once before the first active use of a class.
    pub fn ensure_clinit(&mut self, desc: &str) -> Result<(), VmError> {
        self.ensure_hierarchy(desc)?;
        let (has, done) = match self.classes.get(desc) {
            Some(c) => (c.methods.contains_key("<clinit>()V"), c.initialized),
            None => (false, true),
        };
        if done { return Ok(()); }
        if let Some(c) = self.classes.get_mut(desc) { c.initialized = true; }
        // initialize superclass first (per JLS/DEX semantics)
        if let Some(sup) = self.superclass_of(desc) {
            if sup != "Ljava/lang/Object;" { self.ensure_clinit(&sup)?; }
        }
        if has {
            self.invoke_static(desc, "<clinit>()V", &[])?;
        }
        Ok(())
    }

    // ---- calling --------------------------------------------------------

    pub fn invoke_static(&mut self, class: &str, key: &str, args: &[Val]) -> Result<Val, VmError> {
        if class.contains("GeneratedPluginRegistrant") || class.contains("JniPlugin") || class.contains("JniFlutter") {
            self.debug_log(&format!("[vm] invoke_static {}.{}", class, key));
        }
        self.ensure_hierarchy(class)?;
        if key != "<clinit>()V" { self.ensure_clinit(class)?; }
        let owner = match self.find_method(class, key) {
            Some((o, _)) => o,
            None if is_stub_api_class(class) => String::from(class),
            None => return Err(VmError::Fatal(format!("method {}.{} not found", class, key))),
        };
        let _ = owner;
        self.call_def(class, key, args)
    }

    pub fn invoke_virtual(&mut self, recv: Ref, key: &str, args: &[Val]) -> Result<Val, VmError> {
        let cls = self.obj(recv)?.class.clone();
        let mut full = Vec::with_capacity(args.len() + 1);
        full.push(Val::Ref(recv));
        full.extend_from_slice(args);
        self.invoke_on_class(&cls, key, &full)
    }

    fn invoke_on_class(&mut self, start_class: &str, key: &str, args: &[Val]) -> Result<Val, VmError> {
        self.ensure_hierarchy(start_class)?;
        let owner = match self.find_method(start_class, key) {
            Some((o, _)) => o,
            None if is_stub_api_class(start_class) => String::from(start_class),
            None => return Err(VmError::Fatal(format!("virtual method {}.{} not found", start_class, key))),
        };
        self.call_def(&owner, key, args)
    }

    /// Resolve a virtual/interface call through the inline cache:
    /// (receiver class, method key) -> owner class. A cached owner is only
    /// reused while it still defines the method (the class table is static
    /// once loaded, so this is a pure lookup accelerator).
    #[inline]
    fn resolve_virtual(&mut self, recv_class: &str, key: &str) -> Option<String> {
        let ck = (String::from(recv_class), String::from(key));
        if let Some(owner) = self.method_cache.get(&ck).cloned() {
            self.ic_calls += 1;
            self.ic_hits += 1;
            return Some(owner);
        }
        self.ic_calls += 1;
        let (owner, _) = self.find_method(recv_class, key)?;
        self.method_cache.insert(ck, owner.clone());
        Some(owner)
    }

    /// Cached (declaring class, field name) for a DEX field reference.
    #[inline]
    fn field_ref(&mut self, dex_idx: usize, fidx: u32) -> Result<(String, String), VmError> {
        if let Some(f) = self.field_ref_cache.get(&(dex_idx, fidx)) { return Ok(f.clone()); }
        let f = self.dexs[dex_idx].fields.get(fidx as usize)
            .ok_or_else(|| VmError::Fatal(String::from("bad field idx")))?;
        let pair = (f.class.clone(), f.name.clone());
        self.field_ref_cache.insert((dex_idx, fidx), pair.clone());
        Ok(pair)
    }

    /// Instance-field slot lookup through the inline cache.
    #[inline]
    fn resolve_field(&mut self, obj_class: &str, declaring: &str, name: &str) -> Result<usize, VmError> {
        let ck = (String::from(obj_class), String::from(declaring), String::from(name));
        if let Some(slot) = self.field_cache.get(&ck) {
            self.ic_calls += 1;
            self.ic_hits += 1;
            return Ok(*slot);
        }
        self.ic_calls += 1;
        let slot = self.instance_field_slot_from(obj_class, declaring, name)?;
        self.field_cache.insert(ck, slot);
        Ok(slot)
    }

    pub fn call_def(&mut self, owner: &str, key: &str, args: &[Val]) -> Result<Val, VmError> {
        let mut is_declared_native = false;
        let found = {
            let c = self.classes.get(owner).ok_or_else(|| VmError::Fatal(format!("class not found: {}", owner)))?;
            c.methods.get(key).map(|m| {
                is_declared_native = m.access & ACC_NATIVE != 0;
                match &m.kind {
                    MethodKind::Dex { dex_idx, method_idx, code } => (*dex_idx, *method_idx, code.clone(), false, 0u32),
                    MethodKind::Native(id) => (0usize, 0u32, None, true, *id),
                }
            })
        };
        let (dex_idx, method_idx, code, is_native, native_id) = match found {
            Some(x) => x,
            None => {
                // native fallback stub registered for an Android API method the DEX omits
                match self.native_methods.get(&format!("{}.{}", owner, key)).copied() {
                    Some(id) => (0usize, 0u32, None, true, id),
                    None if is_stub_api_class(owner) && key.starts_with("<init>") && (owner.starts_with("Landroid/") || self.classes.get(owner).map(|c| c.dex_idx.is_none()).unwrap_or(false)) => {
                        return Ok(Val::Int(0));
                    }
                    None if is_stub_api_class(owner) && !key.starts_with('<') => {
                        // A real method with a compatible signature on the class
                        // hierarchy (return-type / erasure differences).
                        if let Some((o2, k2)) = self.find_compatible_method(owner, key) {
                            let r = self.call_def(&o2, &k2, args)?;
                            return Ok(coerce_ret(r, key_ret(key), key_ret(&k2)));
                        }
                        // Unknown method on any Android/AndroidX/KotlinX framework
                        // class (including classes present in the APK's DEX but
                        // referencing platform helpers we do not implement yet).
                        self.record_stub_call(owner, key);
                        return crate::java::generic_android_stub(self, owner, key, args);
                    }
                    None => return Err(VmError::Fatal(format!("method {}.{} not found", owner, key))),
                }
            }
        };
        if self.stat_trace && self.call_depth > 0 {
            self.last_call.clear();
            self.last_call.push_str(owner);
            self.last_call.push('.');
            self.last_call.push_str(key);
        }
        if self.trace {
            let mut a = String::new();
            for v in args.iter() {
                a.push_str(&format!("{:?} ", v));
                if let Val::Ref(r) = v {
                    if *r != NULL {
                        if let Some(s) = self.str_of(*r) {
                            if s.len() <= 48 { a.push_str(&format!("<{}> ", s)); }
                        }
                    }
                }
            }
            self.trace_push(format!("CALL {}.{} [{}]", owner, key, a));
        }
        self.compose_dbg_log(owner, key, args);
        if let Some(&iid) = self.intrinsics.get(&format!("{}.{}", owner, key)) {
            return crate::java::call_native(self, iid, args);
        }
        if is_native {
            let nid = if native_id == u32::MAX {
                match self.native_methods.get(&format!("{}.{}", owner, key)) {
                    Some(id) => *id,
                    None if is_stub_api_class(owner) && key.starts_with('<') => return Ok(Val::Int(0)),
                    None => {
                        if let Some(v) = crate::jni::dispatch_native(self, owner, key, args)? { return Ok(v); }
                        if is_stub_api_class(owner) && (owner.starts_with("Landroid/") || self.classes.get(owner).map(|c| c.dex_idx.is_none()).unwrap_or(false)) { self.record_stub_call(owner, key); return crate::java::generic_android_stub(self, owner, key, args); }
                        return Err(VmError::Fatal(format!("unresolved native fallback {}.{}", owner, key)));
                    }
                }
            } else { native_id };
            return crate::java::call_native(self, nid, args);
        }
        // ABI overlay DEX: declarations only. Prefer a compatible real method
        // on the hand framework (signature differs only in return type or
        // erasure); otherwise behave like the generic Android API stub.
        if self.dexs.get(dex_idx).map(|d| d.overlay).unwrap_or(false) {
            if key.starts_with('<') { return Ok(Val::Int(0)); }
            if let Some((o2, k2)) = self.find_compatible_method(owner, key) {
                let r = self.call_def(&o2, &k2, args)?;
                return Ok(coerce_ret(r, key_ret(key), key_ret(&k2)));
            }
            self.record_stub_call(owner, key);
            return crate::java::generic_android_stub(self, owner, key, args);
        }
        let code = match code {
            Some(c) => c,
            None if is_declared_native => {
                if let Some(v) = crate::jni::dispatch_native(self, owner, key, args)? { return Ok(v); }
                self.record_stub_call(owner, key);
                return crate::java::generic_android_stub(self, owner, key, args);
            }
            None => return Err(VmError::Fatal(format!("method {}.{} has no code (abstract?)", owner, key))),
        };
        if !key.starts_with('<') && owner.starts_with("Landroid/") {
            if is_shallow_body(&code) {
                let k = format!("{}.{}", owner, key);
                *self.shallow_methods.entry(k).or_insert(0) += 1;
            }
        }
        let proto = match self.dexs[dex_idx].method(method_idx) {
            Some(p) => p.proto.clone(),
            None => return Err(VmError::Fatal(String::from("bad method idx"))),
        };
        self.call_depth += 1;
        if self.call_depth > 1200 {
            self.call_depth -= 1;
            return Err(VmError::Fatal(format!("call depth limit exceeded at {}.{}", owner, key)));
        }
        let trace_names = self.throw_trace || self.stub_trace;
        if trace_names && self.call_names.len() < 256 {
            self.call_names.push(format!("{}.{}", owner, key));
        }
        self.profile_current = if self.profile { format!("{}.{}", owner, key) } else { String::new() };
        let res = self.exec_method(dex_idx, owner, &code, &proto, args);
        if trace_names && !self.call_names.is_empty() {
            self.call_names.pop();
        }
        self.call_depth -= 1;
        res
    }

    fn exec_method(&mut self, dex_idx: usize, owner: &str, code: &CodeItem, proto: &Proto, args: &[Val]) -> Result<Val, VmError> {
        let nregs = code.registers_size as usize;
        let ins = code.ins_size as usize;
        let mut regs = vec![Val::Int(0); nregs];
        if args.len() > ins {
            return Err(VmError::Fatal(format!("too many args: {} > {}", args.len(), ins)));
        }
        let base = nregs - ins;
        // Place arguments using the DEX register layout: a wide (J/D)
        // parameter occupies two consecutive register slots in DEX, even
        // though this VM keeps the value in a single Val::Long/Val::Double.
        // `args` may include a `this` receiver at index 0, so map argument
        // positions to proto params relative to the receiver.
        let param_slots = proto.param_words();
        let has_receiver = ins > param_slots;
        let mut slot = 0usize;
        for (i, a) in args.iter().enumerate() {
            let pidx = if has_receiver { i.wrapping_sub(1) } else { i };
            let wide = !(has_receiver && i == 0)
                && pidx < proto.params.len() && (proto.params[pidx] == "J" || proto.params[pidx] == "D");
            if base + slot < nregs { regs[base + slot] = *a; }
            slot += if wide { 2 } else { 1 };
        }
        let mut fr = Frame { regs, pc: 0, result: Val::Int(0), threw: false };
        let r = self.run_code(dex_idx, owner, code, proto, &mut fr);
        match r {
            Ok(()) => Ok(fr.result),
            Err(VmError::Throw(ex)) => {
                if self.throw_trace {
                    let mut m = self.exc_message(ex);
                    if let Ok(Val::Ref(s)) = self.get_instance_field(ex, "detailMessage") {
                        if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); }
                    }
                    if let Ok(Val::Ref(s)) = self.get_instance_field(ex, "message") {
                        if s != 0 { if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); } }
                    }
                    let mut stk = String::new();
                    for f in self.call_names.iter().rev().take(24) { stk.push_str(" <- "); stk.push_str(f); }
                    let line = format!("[throw-ex] {} at {} pc={:x}{}", m, owner, fr.pc, stk);
                    self.log_lines.push(line.clone());
                    unsafe { extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; } let b = alloc::format!("{}\n", line); let _ = write(2, b.as_ptr(), b.len()); }
                }
                Err(VmError::Throw(ex))
            }
            Err(VmError::Fatal(ref msg)) => {
                if self.throw_trace {
                    let mut stk = String::new();
                    for f in self.call_names.iter().rev().take(24) { stk.push_str(" <- "); stk.push_str(f); }
                    let line = format!("[fatal] {} at {} pc={:x}{}", msg, owner, fr.pc, stk);
                    unsafe { extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; } let b = alloc::format!("{}\n", line); let _ = write(2, b.as_ptr(), b.len()); }
                }
                Err(VmError::Fatal(msg.clone()))
            }
            Err(e) => Err(e),
        }
    }

    // ---- garbage collection --------------------------------------------
    //
    // Objects live in `objs` as a dense Vec indexed by Ref (1-based). A
    // mark/sweep cycle starts from every strong root (class static fields,
    // cached main thread, pending cross-app state, the currently executing
    // frame registers/result tracked via `gc_active`, and native root pushes),
    // marks reachable objects, then turns unreachable slots into empty
    // tombstones (`class == ""`) that `push_obj` reuses. A ref to a tombstone
    // is reported as a dangling-reference fatal error rather than silently
    // reading a reused object.

    /// Mark all objects reachable from `roots` into `mark` (index = Ref-1).
    fn gc_mark(&self, roots: &[Ref], mark: &mut Vec<bool>) {
        let mut work: Vec<Ref> = Vec::new();
        for r in roots { if *r != NULL { work.push(*r); } }
        // Native-held roots (collection loops etc.)
        for r in self.gc_roots.iter() { if *r != NULL { work.push(*r); } }
        while let Some(r) = work.pop() {
            let idx = r as usize - 1;
            if idx >= mark.len() || mark[idx] { continue; }
            if self.objs[idx].class.is_empty() { continue; }
            mark[idx] = true;
            let o = &self.objs[idx];
            for v in o.fields.iter() {
                if let Val::Ref(rr) = v { if *rr != NULL { work.push(*rr); } }
            }
            if let ObjData::Array(a) = &o.data {
                for v in a.iter() {
                    if let Val::Ref(rr) = v { if *rr != NULL { work.push(*rr); } }
                }
            }
        }
    }

    /// Run a full mark/sweep cycle. `frame_roots` are the live Val values of
    /// the currently executing interpreter frames (including `this` and args).
    pub fn gc_collect(&mut self) -> usize {
        let n = self.objs.len();
        let mut mark = vec![false; n];
        let mut roots: Vec<Ref> = Vec::new();
        for (_, c) in self.classes.iter() {
            for v in c.static_values.iter() {
                if let Val::Ref(r) = v { if *r != NULL { roots.push(*r); } }
            }
        }
        for r in self.class_objs.values() { if *r != NULL { roots.push(*r); } }
        if let Some(r) = self.main_thread { roots.push(r); }
        // VM-held thread identities must stay alive: Thread.currentThread()
        // hands them out to app code and cached references would dangle.
        if let Some(r) = self.worker_thread { roots.push(r); }
        if let Some(r) = self.current_thread { roots.push(r); }
        for v in self.tl_values.values() {
            if let Val::Ref(r) = v { if *r != NULL { roots.push(*r); } }
        }
        for fp in self.gc_frame_ptrs.iter() {
            let fr = unsafe { &**fp };
            for v in fr.regs.iter() {
                if let Val::Ref(r) = v { if *r != NULL { roots.push(*r); } }
            }
            if let Val::Ref(r) = fr.result { if r != NULL { roots.push(r); } }
        }
        for r in self.gc_roots.iter() { roots.push(*r); }
        // JNI local/global reference handles keep their referents alive (a native frame may hold
        // them across callbacks that trigger GC).
        crate::jni::gc_jni_roots(&mut roots);
        for (_, _, r) in self.timers.iter() { if *r != NULL { roots.push(*r); } }
        // Dynamic stub fields keep their values alive (the key object is held
        // by the field itself; entries of swept objects are dropped below).
        for ((oref, _), v) in self.stub_inst_fields.iter() {
            if let Val::Ref(r) = v { if *r != NULL { roots.push(*r); } }
            let _ = oref;
        }
        self.gc_mark(&roots, &mut mark);
        let mut live = 0usize;
        let mut freed = 0usize;
        self.gc_freelist.clear();
        for i in 0..n {
            if self.objs[i].class.is_empty() {
                // Already-vacant slot: keep it on the reuse free list.
                self.gc_freelist.push(i as u32);
                continue;
            }
            if mark[i] { live += 1; }
            else {
                self.objs[i] = Obj { class: String::new(), fields: Vec::new(), data: ObjData::None };
                self.gc_freelist.push(i as u32);
                freed += 1;
            }
        }
        self.gc_free = self.gc_freelist.len();
        // Drop dynamic stub fields belonging to swept objects so a reused slot
        // never inherits stale fields.
        if !self.stub_inst_fields.is_empty() {
            let objs = &self.objs;
            self.stub_inst_fields.retain(|(oref, _), _| {
                let idx = *oref as usize;
                idx >= 1 && idx <= objs.len() && !objs[idx - 1].class.is_empty()
            });
        }
        self.gc_cycles += 1;
        self.gc_live = live;
        self.gc_free = self.gc_freelist.len();
        self.gc_freed_total += freed as u64;
        // Grow the threshold with the live set so GC cost stays amortised O(1).
        let next = (live * 2).max(100_000);
        self.gc_threshold = next;
        freed
    }

    fn run_code(&mut self, dex_idx: usize, owner: &str, code: &CodeItem, proto: &Proto, fr: &mut Frame) -> Result<(), VmError> {
        self.gc_frame_ptrs.push(fr as *mut Frame);
        let r = self.run_code_inner(dex_idx, owner, code, proto, fr);
        self.gc_frame_ptrs.pop();
        r
    }

    fn run_code_inner(&mut self, dex_idx: usize, owner: &str, code: &CodeItem, proto: &Proto, fr: &mut Frame) -> Result<(), VmError> {
        let insns = &code.insns;
        let len = insns.len() as u32;
        let prof_key = if self.profile { Some(self.profile_current.clone()) } else { None };
        if let Some(k) = &prof_key { *self.profile_calls.entry(k.clone()).or_insert(0) += 1; }
        let mut prof_local: u64 = 0;
        let profile_res = (|| -> Result<(), VmError> {
        loop {
            if fr.pc >= len { return Err(VmError::Fatal(String::from("pc out of bounds"))); }
            // Interpreter step accounting: each executed DEX instruction counts
            // as one step. Host-backed native builtins (String.charAt,
            // HashMap.get, Integer.valueOf, TypedValue accessors, ...) run in
            // native Rust and therefore cost zero interpreter steps; the step
            // budget bounds interpreted work only.
            self.steps += 1;
            if self.profile { prof_local += 1; }
            if self.steps > self.step_limit {
                let mut ctx = String::new();
                for f in self.call_names.iter().rev().take(8) { ctx.push_str(" <- "); ctx.push_str(f); }
                return Err(VmError::Fatal(alloc::format!("step limit exceeded at {} pc={:x}{}", owner, fr.pc, ctx)));
            }
            if self.thread_step_deadline != 0 && self.steps > self.thread_step_deadline {
                return Err(VmError::Fatal(String::from("inline thread budget exceeded")));
            }
            if self.stat_trace && self.steps >= self.stat_from && self.steps % self.stat_every == 0 {
                let line = alloc::format!("[STAT {}] steps={} objs={} gc_cycles={} gc_live={} gc_free={} thresh={} calls={} last={}\n",
                    self.host.now_ms(), self.steps, self.objs.len(), self.gc_cycles, self.gc_live, self.gc_free, self.gc_threshold, self.call_depth, self.last_call);
                unsafe {
                    extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; }
                    let _ = write(2, line.as_ptr(), line.len());
                }
            }
            // Run a collection when the live allocation pressure exceeds the
            // adaptive threshold (or the guest called System.gc()). The
            // current frame's registers are strong roots while it runs.
            if self.gc_requested || self.objs.len().saturating_sub(self.gc_free) > self.gc_threshold {
                self.gc_requested = false;
                let _ = self.gc_collect();
            }
            let pc = fr.pc;
            let w0 = insns[pc as usize];
            let op = (w0 & 0xff) as u8;
            let aa = (w0 >> 8) as u8;
            if self.insn_trace {
                self.trace_push(format!("  {} pc={:x} op={:02x} aa={} regs={:?}", owner, pc, op, aa, fr.regs));
            }
            let next = |n: u32| pc + n;
            match op {
                0x00 => { fr.pc = next(1); }
                0x01 => { // move vA, vB (12x)
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    fr.regs[a] = fr.regs[b]; fr.pc = next(1);
                }
                0x02 => { // move/from16 vAA, vBBBB
                    let a = aa as usize; let b = insns[(pc + 1) as usize] as usize;
                    fr.regs[a] = fr.regs[b]; fr.pc = next(2);
                }
                0x03 => { // move/16
                    let a = insns[(pc + 1) as usize] as usize; let b = insns[(pc + 2) as usize] as usize;
                    fr.regs[a] = fr.regs[b]; fr.pc = next(3);
                }
                0x04 | 0x05 | 0x06 => { // move-wide variants (single-slot wide model)
                    if op == 0x04 { let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(1); }
                    else if op == 0x05 { let a = aa as usize; let b = insns[(pc + 1) as usize] as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(2); }
                    else { let a = insns[(pc + 1) as usize] as usize; let b = insns[(pc + 2) as usize] as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(3); }
                }
                0x07 => { let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(1); }
                0x08 => { let a = aa as usize; let b = insns[(pc + 1) as usize] as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(2); }
                0x09 => { let a = insns[(pc + 1) as usize] as usize; let b = insns[(pc + 2) as usize] as usize; fr.regs[a] = fr.regs[b]; fr.pc = next(3); }
                0x0a | 0x0b | 0x0c => { // move-result*
                    let a = aa as usize; fr.regs[a] = fr.result; fr.pc = next(1);
                }
                0x0d => { // move-exception
                    let a = aa as usize; fr.regs[a] = fr.result; fr.pc = next(1);
                }
                0x0e => { fr.result = Val::Int(0); return Ok(()); }
                0x0f => { fr.result = fr.regs[aa as usize]; return Ok(()); }
                0x10 => { fr.result = fr.regs[aa as usize]; return Ok(()); }
                0x11 => { fr.result = fr.regs[aa as usize]; return Ok(()); }
                0x12 => { // const/4 vA, #+B (A = low nibble, B = high nibble signed)
                    let a = (aa & 0xf) as usize;
                    let b = (aa >> 4) as u8;
                    let v = ((b << 4) as i8) >> 4;
                    fr.regs[a] = Val::Int(v as i32); fr.pc = next(1);
                }
                0x13 => { // const/16 vAA, #+BBBB
                    let a = aa as usize; let v = insns[(pc + 1) as usize] as i16 as i32;
                    fr.regs[a] = Val::Int(v); fr.pc = next(2);
                }
                0x14 => { // const vAA, #+BBBBBBBB
                    let a = aa as usize;
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    fr.regs[a] = Val::Int((lo | (hi << 16)) as i32); fr.pc = next(3);
                }
                0x15 => { // const/high16 vAA, #+BBBB0000
                    let a = aa as usize; let v = (insns[(pc + 1) as usize] as u32) << 16;
                    fr.regs[a] = Val::Int(v as i32); fr.pc = next(2);
                }
                0x16 => { // const-wide/16
                    let a = aa as usize; let v = insns[(pc + 1) as usize] as i16 as i64;
                    fr.regs[a] = Val::Long(v); fr.pc = next(2);
                }
                0x17 => { // const-wide/32
                    let a = aa as usize;
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    fr.regs[a] = Val::Long(((lo | (hi << 16)) as i32) as i64); fr.pc = next(3);
                }
                0x18 => { // const-wide
                    let a = aa as usize;
                    let mut v = 0u64;
                    for k in 0..4 { v |= (insns[(pc + 1 + k) as usize] as u64) << (16 * k); }
                    fr.regs[a] = Val::Long(v as i64); fr.pc = next(5);
                }
                0x19 => { // const-wide/high16
                    let a = aa as usize; let v = (insns[(pc + 1) as usize] as u64) << 48;
                    fr.regs[a] = Val::Long(v as i64); fr.pc = next(2);
                }
                0x1a => { // const-string vAA, string@BBBB
                    let a = aa as usize; let sidx = insns[(pc + 1) as usize] as usize;
                    let s = self.dexs[dex_idx].strings.get(sidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad string idx")))?;
                    let r = self.alloc_string(&s);
                    fr.regs[a] = Val::Ref(r); fr.pc = next(2);
                }
                0x1b => { // const-string/jumbo
                    let a = aa as usize;
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    let sidx = (lo | (hi << 16)) as usize;
                    let s = self.dexs[dex_idx].strings.get(sidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad string idx")))?;
                    let r = self.alloc_string(&s);
                    fr.regs[a] = Val::Ref(r); fr.pc = next(3);
                }
                0x1c => { // const-class vAA, type@BBBB
                    let a = aa as usize; let tidx = insns[(pc + 1) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    let r = self.alloc_class_obj(&td)?;
                    fr.regs[a] = Val::Ref(r); fr.pc = next(2);
                }
                0x1d | 0x1e => { // monitor-enter/exit: single-threaded VM, no-op
                    fr.pc = next(1);
                }
                0x1f => { // check-cast vAA, type@BBBB
                    let a = aa as usize;
                    let tidx = insns[(pc + 1) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    if let Val::Ref(r) = fr.regs[a] {
                        if r != NULL {
                            let cls = self.obj(r)?.class.clone();
                            if !self.is_instance_of(&cls, &td) {
                                if self.trace {
                                    let sup = self.classes.get(&cls).and_then(|c| c.superclass.clone());
                                    self.trace_push(format!("castfail cls={} sup={:?} has={} td={} dex={} owner={} pc={:x}", cls, sup, self.classes.contains_key(&cls), td, dex_idx, owner, pc));
                                }
                                return Err(self.throw_exception("Ljava/lang/ClassCastException;", &format!("{} cannot be cast to {}", cls, td)));
                            }
                        }
                    }
                    fr.pc = next(2);
                }
                0x20 => { // instance-of vA, vB, type@CCCC
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let tidx = insns[(pc + 1) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    let res = match fr.regs[b] {
                        Val::Ref(r) if r != NULL => {
                            let cls = self.obj(r)?.class.clone();
                            self.is_instance_of(&cls, &td)
                        }
                        _ => false,
                    };
                    fr.regs[a] = Val::Int(if res { 1 } else { 0 }); fr.pc = next(2);
                }
                0x21 => { // array-length vA, vB
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let r = fr.regs[b].as_ref();
                    let n = match &self.obj(r)?.data { ObjData::Array(v) => v.len() as i32, _ => return Err(VmError::Fatal(String::from("array-length on non-array"))) };
                    fr.regs[a] = Val::Int(n); fr.pc = next(1);
                }
                0x22 => { // new-instance vAA, type@BBBB
                    let a = aa as usize; let tidx = insns[(pc + 1) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    if td.contains("JniPlugin") || td.contains("JniFlutter") {
                        self.debug_log(&format!("[vm] new-instance {}", td));
                        self.ensure_clinit(&td)?;
                    }
                    let r = self.alloc_obj(&td)?;
                    fr.regs[a] = Val::Ref(r); fr.pc = next(2);
                }
                0x23 => { // new-array vA, vB, type@CCCC
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let tidx = insns[(pc + 1) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    let n = fr.regs[b].as_int();
                    if n < 0 { return Err(self.throw_exception("Ljava/lang/NegativeArraySizeException;", "negative array size")); }
                    let elem = td.strip_prefix('[').unwrap_or("I");
                    let init = Val::default_for(elem);
                    let r = self.alloc_array(&td, n as usize, init)?;
                    fr.regs[a] = Val::Ref(r); fr.pc = next(2);
                }
                0x24 => { // filled-new-array {vC..vG}, type@BBBB (format 35c)
                    let count = ((aa >> 4) & 0xf) as usize;
                    let g = (aa & 0xf) as usize;
                    let tidx = insns[(pc + 1) as usize] as usize;
                    let w2 = insns[(pc + 2) as usize];
                    let c = (w2 & 0xf) as usize; let d = ((w2 >> 4) & 0xf) as usize;
                    let e = ((w2 >> 8) & 0xf) as usize; let f = ((w2 >> 12) & 0xf) as usize;
                    let regs = [c, d, e, f, g];
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    let elem = td.strip_prefix('[').unwrap_or("I");
                    let init = Val::default_for(elem);
                    let arr = self.alloc_array(&td, count, init)?;
                    for k in 0..count.min(5) {
                        let v = fr.regs[regs[k]];
                        if let ObjData::Array(ref mut a) = self.obj_mut(arr)?.data { a[k] = v; }
                    }
                    fr.result = Val::Ref(arr); fr.pc = next(3);
                }
                0x25 => { // filled-new-array/range {vCCCC..}, type@BBBB
                    let count = aa as usize;
                    let tidx = insns[(pc + 1) as usize] as usize;
                    let first = insns[(pc + 2) as usize] as usize;
                    let td = self.dexs[dex_idx].types.get(tidx).cloned()
                        .ok_or_else(|| VmError::Fatal(String::from("bad type idx")))?;
                    let elem = td.strip_prefix('[').unwrap_or("I");
                    let init = Val::default_for(elem);
                    let arr = self.alloc_array(&td, count, init)?;
                    for k in 0..count {
                        let v = fr.regs[first + k];
                        if let ObjData::Array(ref mut a) = self.obj_mut(arr)?.data { a[k] = v; }
                    }
                    fr.result = Val::Ref(arr); fr.pc = next(3);
                }
                0x26 => { // fill-array-data vAA, +BBBBBBBB
                    let a = aa as usize;
                    let arr = fr.regs[a].as_ref();
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    let off = (lo | (hi << 16)) as i32;
                    let payload_pc = ((pc as i32) + off) as u32;
                    // payload: ident(0x0300), width u16, size u32, data...
                    let width = insns[(payload_pc + 1) as usize];
                    let size = (insns[(payload_pc + 2) as usize] as u32) | ((insns[(payload_pc + 3) as usize] as u32) << 16);
                    let dstart = (payload_pc + 4) as usize;
                    let n = match &self.obj(arr)?.data { ObjData::Array(v) => v.len(), _ => return Err(VmError::Fatal(String::from("fill-array-data on non-array"))) };
                    for i in 0..(size as usize).min(n) {
                        let val = match width {
                            1 => { let w = insns[dstart + i / 2]; let b = if i % 2 == 0 { w & 0xff } else { w >> 8 }; Val::Int((b as i8) as i32) }
                            2 => { let w = insns[dstart + i]; Val::Int((w as i16) as i32) }
                            4 => { let k = dstart + i * 2; let v = (insns[k] as u32) | ((insns[k + 1] as u32) << 16); Val::Int(v as i32) }
                            8 => { let k = dstart + i * 4; let mut v = 0u64; for j in 0..4 { v |= (insns[k + j] as u64) << (16 * j); } Val::Long(v as i64) }
                            _ => Val::Int(0),
                        };
                        if let ObjData::Array(ref mut a2) = self.obj_mut(arr)?.data { a2[i] = val; }
                    }
                    // next instruction after payload, aligned to even code unit
                    // The payload lives out-of-line (usually after the last
                    // instruction); execution continues after the instruction.
                    fr.pc = next(3);
                }
                0x27 => { // throw vAA
                    let r = fr.regs[aa as usize].as_ref();
                    // JVM spec: athrow with null throws NullPointerException.
                    if r == NULL {
                        return Err(self.throw_exception("Ljava/lang/NullPointerException;", "throw with null exception"));
                    }
                    if self.throw_trace {
                        let mut m = self.exc_message(r);
                        if let Ok(Val::Ref(s)) = self.get_instance_field(r, "detailMessage") {
                            if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); }
                        }
                        if let Ok(Val::Ref(s)) = self.get_instance_field(r, "message") {
                            if s != 0 { if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); } }
                        }
                        let mut stk = String::new();
                        for f in self.call_names.iter().rev().take(24) { stk.push_str(" <- "); stk.push_str(f); }
                        let line = format!("[throw-op] {} at {} pc={:x}{}", m, owner, pc, stk);
                        self.log_lines.push(line.clone());
                        unsafe { extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; } let b = alloc::format!("{}\n", line); let _ = write(2, b.as_ptr(), b.len()); }
                    }
                    if self.try_catch(owner, code, pc, r, fr)? { continue; }
                    return Err(VmError::Throw(r));
                }
                0x28 => { // goto +AA (signed 8)
                    let off = aa as i8 as i32;
                    fr.pc = ((pc as i32) + off) as u32;
                }
                0x29 => { // goto/16
                    let off = insns[(pc + 1) as usize] as i16 as i32;
                    fr.pc = ((pc as i32) + off) as u32;
                }
                0x2a => { // goto/32
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    let off = (lo | (hi << 16)) as i32;
                    fr.pc = ((pc as i32) + off) as u32;
                }
                0x2b => { // packed-switch vAA, +BBBBBBBB
                    let a = aa as usize;
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    let off = (lo | (hi << 16)) as i32;
                    let payload = ((pc as i32) + off) as u32;
                    let size = insns[(payload + 1) as usize] as u32;
                    let first_key = (insns[(payload + 2) as usize] as u32) | ((insns[(payload + 3) as usize] as u32) << 16);
                    let v = fr.regs[a].as_int();
                    let mut target = next(3);
                    if v >= first_key as i32 {
                        let idx = (v - first_key as i32) as u32;
                        if idx < size {
                            let tlo = insns[(payload + 4 + idx * 2) as usize] as u32;
                            let thi = insns[(payload + 5 + idx * 2) as usize] as u32;
                            let toff = (tlo | (thi << 16)) as i32;
                            target = ((pc as i32) + toff) as u32;
                        }
                    }
                    fr.pc = target;
                }
                0x2c => { // sparse-switch vAA, +BBBBBBBB
                    let a = aa as usize;
                    let lo = insns[(pc + 1) as usize] as u32; let hi = insns[(pc + 2) as usize] as u32;
                    let off = (lo | (hi << 16)) as i32;
                    let payload = ((pc as i32) + off) as u32;
                    let size = insns[(payload + 1) as usize] as u32;
                    let v = fr.regs[a].as_int();
                    let mut target = next(3);
                    // keys[0..size] then targets[0..size]
                    for i in 0..size {
                        let klo = insns[(payload + 2 + i * 2) as usize] as u32;
                        let khi = insns[(payload + 3 + i * 2) as usize] as u32;
                        let key = (klo | (khi << 16)) as i32;
                        if key == v {
                            let tbase = payload + 2 + size * 2;
                            let tlo = insns[(tbase + i * 2) as usize] as u32;
                            let thi = insns[(tbase + 1 + i * 2) as usize] as u32;
                            let toff = (tlo | (thi << 16)) as i32;
                            target = ((pc as i32) + toff) as u32;
                            break;
                        }
                    }
                    fr.pc = target;
                }
                0x2d | 0x2e | 0x2f | 0x30 | 0x31 => { // cmpl-float/cmpg-float/cmpl-double/cmpg-double/cmp-long
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let r: i32 = match op {
                        0x2d => { let x = fr.regs[b].as_float(); let y = fr.regs[c].as_float(); if x.is_nan() || y.is_nan() { -1 } else if x < y { -1 } else if x > y { 1 } else { 0 } }
                        0x2e => { let x = fr.regs[b].as_float(); let y = fr.regs[c].as_float(); if x.is_nan() || y.is_nan() { 1 } else if x < y { -1 } else if x > y { 1 } else { 0 } }
                        0x2f => { let x = fr.regs[b].as_double(); let y = fr.regs[c].as_double(); if x.is_nan() || y.is_nan() { -1 } else if x < y { -1 } else if x > y { 1 } else { 0 } }
                        0x30 => { let x = fr.regs[b].as_double(); let y = fr.regs[c].as_double(); if x.is_nan() || y.is_nan() { 1 } else if x < y { -1 } else if x > y { 1 } else { 0 } }
                        _ => { let x = fr.regs[b].as_long(); let y = fr.regs[c].as_long(); if x < y { -1 } else if x > y { 1 } else { 0 } }
                    };
                    fr.regs[a] = Val::Int(r); fr.pc = next(2);
                }
                0x32 | 0x33 | 0x34 | 0x35 | 0x36 | 0x37 => { // if-eq/ne/lt/ge/gt/le vA,vB,+CCCC
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let off = insns[(pc + 1) as usize] as i16 as i32;
                    let x = fr.regs[a]; let y = fr.regs[b];
                    let (xi, yi) = (x.as_int(), y.as_int());
                    let res = match op {
                        0x32 => xi == yi,
                        0x33 => xi != yi,
                        0x34 => xi < yi,
                        0x35 => xi >= yi,
                        0x36 => xi > yi,
                        0x37 => xi <= yi,
                        _ => false,
                    };
                    fr.pc = if res { ((pc as i32) + off) as u32 } else { next(2) };
                }
                0x38 | 0x39 | 0x3a | 0x3b | 0x3c | 0x3d => { // if-eqz/nez/ltz/gez/gtz/lez
                    let a = aa as usize;
                    let off = insns[(pc + 1) as usize] as i16 as i32;
                    let x = fr.regs[a];
                    let res = match op {
                        0x38 => x.as_int() == 0,
                        0x39 => x.as_int() != 0,
                        0x3a => x.as_int() < 0,
                        0x3b => x.as_int() >= 0,
                        0x3c => x.as_int() > 0,
                        0x3d => x.as_int() <= 0,
                        _ => false,
                    };
                    fr.pc = if res { ((pc as i32) + off) as u32 } else { next(2) };
                }
                0x44..=0x4a => { // aget family vAA, vBB, vCC
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let arr = fr.regs[b].as_ref();
                    let idx = fr.regs[c].as_int();
                    let v = self.array_get(arr, idx, op)?;
                    fr.regs[a] = v; fr.pc = next(2);
                }
                0x4b..=0x51 => { // aput family vAA, vBB, vCC
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let arr = fr.regs[b].as_ref();
                    let idx = fr.regs[c].as_int();
                    let v = fr.regs[a];
                    self.array_put(arr, idx, v, op)?;
                    fr.pc = next(2);
                }
                0x52..=0x58 => { // iget family vA, vB, field@CCCC
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let fidx = insns[(pc + 1) as usize] as u32;
                    let (fclass, fname) = self.field_ref(dex_idx, fidx)?;
                    let objref = fr.regs[b].as_ref();
                    if objref == NULL {
                        return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("iget {}.{}", fclass, fname)));
                    }
                    let ocls = self.obj(objref)?.class.clone();
                    let v = match self.resolve_field(&ocls, &fclass, &fname) {
                        Ok(slot) => self.obj(objref)?.fields.get(slot).copied().unwrap_or(Val::Ref(0)),
                        Err(e) => {
                            if is_stub_api_class(&ocls) || is_stub_api_class(&fclass) {
                                self.stub_inst_fields.get(&(objref, fname.clone())).copied().unwrap_or(Val::Int(0))
                            } else { return Err(e); }
                        }
                    };
                    fr.regs[a] = v; fr.pc = next(2);
                }
                0x59..=0x5f => { // iput family: A = value reg (high nibble), B = object reg (low)
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let fidx = insns[(pc + 1) as usize] as u32;
                    let (fclass, fname) = self.field_ref(dex_idx, fidx)?;
                    let objref = fr.regs[b].as_ref();
                    if objref == NULL {
                        return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("iput {}.{}", fclass, fname)));
                    }
                    let v = fr.regs[a];
                    let ocls = self.obj(objref)?.class.clone();
                    match self.resolve_field(&ocls, &fclass, &fname) {
                        Ok(slot) => { if let Some(slotv) = self.obj_mut(objref)?.fields.get_mut(slot) { *slotv = v; } }
                        Err(e) => {
                            if is_stub_api_class(&ocls) || is_stub_api_class(&fclass) {
                                self.stub_inst_fields.insert((objref, fname.clone()), v);
                            } else { return Err(e); }
                        }
                    }
                    fr.pc = next(2);
                }
                0x60..=0x66 => { // sget family vAA, field@BBBB
                    let a = aa as usize;
                    let fidx = insns[(pc + 1) as usize] as u32;
                    let (fclass, fname) = self.field_ref(dex_idx, fidx)?;
                    let v = self.get_static_field(&fclass, &fname)?;
                    fr.regs[a] = v; fr.pc = next(2);
                }
                0x67..=0x6d => { // sput family vAA, field@BBBB
                    let a = aa as usize;
                    let fidx = insns[(pc + 1) as usize] as u32;
                    let (fclass, fname) = self.field_ref(dex_idx, fidx)?;
                    let v = fr.regs[a];
                    self.set_static_field(&fclass, &fname, v)?; fr.pc = next(2);
                }
                0x6e..=0x72 | 0x74..=0x78 => { // invoke-kind and /range
                    let is_range = op >= 0x74;
                    let (midx, argc, arg_regs) = if is_range {
                        let count = aa as usize;
                        let midx = insns[(pc + 1) as usize] as u32;
                        let first = insns[(pc + 2) as usize] as usize;
                        let mut v = Vec::with_capacity(count);
                        for k in 0..count { v.push(first + k); }
                        (midx, count, v)
                    } else {
                        let count = (aa >> 4) as usize;
                        let g = (aa & 0xf) as usize;
                        let midx = insns[(pc + 1) as usize] as u32;
                        let w2 = insns[(pc + 2) as usize];
                        let c = (w2 & 0xf) as usize; let d = ((w2 >> 4) & 0xf) as usize;
                        let e = ((w2 >> 8) & 0xf) as usize; let f = ((w2 >> 12) & 0xf) as usize;
                        let mut v = Vec::with_capacity(5);
                        v.push(c); v.push(d); v.push(e); v.push(f); v.push(g);
                        v.truncate(count);
                        (midx, count, v)
                    };
                    let _ = argc;
                    fr.pc = next(if is_range { 3 } else { 3 });
                    // collect args (wide params consume two register slots, take first)
                    // Method metadata is fetched through a per-(dex, idx) cache so
                    // the common path avoids cloning the MethodId and re-formatting
                    // the key string on every call.
                    let (key, wide_flags, mid_class) = match self.key_cache.get(&(dex_idx, midx)) {
                        Some(k) => k.clone(),
                        None => {
                            let m = self.dexs[dex_idx].method(midx)
                                .ok_or_else(|| VmError::Fatal(String::from("bad method idx")))?;
                            let k = m.proto.key(&m.name);
                            let flags: Vec<bool> = m.proto.params.iter().map(|p| p == "J" || p == "D").collect();
                            let cls = m.class.clone();
                            self.key_cache.insert((dex_idx, midx), (k.clone(), flags.clone(), cls.clone()));
                            (k, flags, cls)
                        }
                    };
                    let mut args: Vec<Val> = Vec::with_capacity(6);
                    let mut ri = 0usize;
                    if op != 0x71 && op != 0x77 { // has receiver
                        if arg_regs.is_empty() { return Err(VmError::Fatal(String::from("invoke missing receiver"))); }
                        args.push(fr.regs[arg_regs[0]]);
                        ri = 1;
                    }
                    for wide in wide_flags.iter() {
                        if ri >= arg_regs.len() { break; }
                        args.push(fr.regs[arg_regs[ri]]);
                        ri += if *wide { 2 } else { 1 };
                    }
                    let mid_class = mid_class.as_str();
                    let proxy_res: Option<Result<Val, VmError>> = if !args.is_empty() && op != 0x71 && op != 0x77 {
                        let recv = args[0].as_ref();
                        if recv != NULL {
                            let rcls = self.obj(recv)?.class.clone();
                            if self.proxy_classes.contains_key(&rcls) {
                                Some(self.invoke_proxy(recv, mid_class, &key, &args))
                            } else { None }
                        } else { None }
                    } else { None };
                    let res = if let Some(r) = proxy_res { r } else { match op {
                        0x6e => { // invoke-virtual
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("virtual call {}.{} on null (in {} pc={:x})", mid_class, key, owner, pc)));
                            }
                            let cls = self.obj(recv)?.class.clone();
                            match self.resolve_virtual(&cls, &key) {
                                Some(o) => self.call_def(&o, &key, &args),
                                None => {
                                    // Signature mismatch only in return type / erasure
                                    // (e.g. StringBuilder.append(char) returns
                                    // StringBuilder while the call site expects
                                    // Appendable): find a compatible method.
                                    match self.find_compatible_method(&cls, &key) {
                                        Some((o2, k2)) => {
                                            let r = self.call_def(&o2, &k2, &args)?;
                                            Ok(coerce_ret(r, key_ret(&key), key_ret(&k2)))
                                        }
                                        None => Err(self.npe_or_err(mid_class, &key, &cls)),
                                    }
                                }
                            }
                        }
                        0x6f => { // invoke-super
                            let base = self.superclass_of(owner).unwrap_or_else(|| String::from("Ljava/lang/Object;"));
                            match self.find_method(&base, &key) {
                                Some((o, _)) => self.call_def(&o, &key, &args),
                                None => {
                                    // Interface super call (Java 8 default method): resolve
                                    // in the named interface, then Kotlin $DefaultImpls.
                                    let mut iface_impl: Option<String> = None;
                                    if let Some(c) = self.classes.get(mid_class) {
                                        if let Some(m) = c.methods.get(&key) {
                                            let usable = match &m.kind { MethodKind::Native(_) => true, MethodKind::Dex { code, .. } => code.is_some() };
                                            if usable { iface_impl = Some(String::from(mid_class)); }
                                        }
                                    }
                                    if let Some(o) = iface_impl {
                                        self.call_def(&o, &key, &args)
                                    } else if let Some((dimpl, dkey)) = self.find_interface_default_impl(mid_class, &key) {
                                        self.call_def(&dimpl, &dkey, &args)
                                    } else {
                                        Err(VmError::Fatal(format!("super method {}.{} not found", mid_class, key)))
                                    }
                                }
                            }
                        }
                        0x70 => { // invoke-direct
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("direct call {}.{} on null", mid_class, key)));
                            }
                            let (o, _) = match self.find_method(&mid_class, &key) {
                                Some(x) => x,
                                None => return Err(VmError::Fatal(format!("direct method {}.{} not found", mid_class, key))),
                            };
                            self.call_def(&o, &key, &args)
                        }
                        0x71 => { // invoke-static
                            self.ensure_hierarchy(&mid_class)?;
                            if key != "<clinit>()V" { self.ensure_clinit(&mid_class)?; }
                            let o = match self.find_method(&mid_class, &key) {
                                Some((x, _)) => x,
                                None => {
                                    if is_stub_api_class(&mid_class) { String::from(mid_class) }
                                    else { return Err(VmError::Fatal(format!("static method {}.{} not found", mid_class, key))); }
                                }
                            };
                            self.call_def(&o, &key, &args)
                        }
                        0x72 => { // invoke-interface
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("interface call {}.{} on null", mid_class, key)));
                            }
                            let cls = self.obj(recv)?.class.clone();
                            match self.resolve_virtual(&cls, &key) {
                                Some(o) => self.call_def(&o, &key, &args),
                                None => {
                                    // Kotlin interface default method: <iface>$DefaultImpls.<key>(receiver, ...)
                                    if let Some((dimpl, dkey)) = self.find_interface_default_impl(&cls, &key) {
                                        self.call_def(&dimpl, &dkey, &args)
                                    } else {
                                        match self.find_compatible_method(&cls, &key) {
                                            Some((o2, k2)) => {
                                                let r = self.call_def(&o2, &k2, &args)?;
                                                Ok(coerce_ret(r, key_ret(&key), key_ret(&k2)))
                                            }
                                            None => Err(VmError::Fatal(format!("interface method {}.{} not found on {}", mid_class, key, cls))),
                                        }
                                    }
                                }
                            }
                        }
                        0x74 => { // invoke-virtual/range
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("virtual call {}.{} on null (in {} pc={:x})", mid_class, key, owner, pc)));
                            }
                            let cls = self.obj(recv)?.class.clone();
                            let o = match self.resolve_virtual(&cls, &key) {
                                Some(x) => x,
                                None => return Err(VmError::Fatal(format!("virtual method {}.{} not found on {}", mid_class, key, cls))),
                            };
                            self.call_def(&o, &key, &args)
                        }
                        0x75 => { // invoke-super/range
                            let base = self.superclass_of(owner).unwrap_or_else(|| String::from("Ljava/lang/Object;"));
                            match self.find_method(&base, &key) {
                                Some((o, _)) => self.call_def(&o, &key, &args),
                                None => {
                                    // Interface super call (Java 8 default method): resolve
                                    // in the named interface, then Kotlin $DefaultImpls.
                                    let mut iface_impl: Option<String> = None;
                                    if let Some(c) = self.classes.get(mid_class) {
                                        if let Some(m) = c.methods.get(&key) {
                                            let usable = match &m.kind { MethodKind::Native(_) => true, MethodKind::Dex { code, .. } => code.is_some() };
                                            if usable { iface_impl = Some(String::from(mid_class)); }
                                        }
                                    }
                                    if let Some(o) = iface_impl {
                                        self.call_def(&o, &key, &args)
                                    } else if let Some((dimpl, dkey)) = self.find_interface_default_impl(mid_class, &key) {
                                        self.call_def(&dimpl, &dkey, &args)
                                    } else {
                                        Err(VmError::Fatal(format!("super method {}.{} not found", mid_class, key)))
                                    }
                                }
                            }
                        }
                        0x76 => { // invoke-direct/range
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("direct call {}.{} on null", mid_class, key)));
                            }
                            let (o, _) = match self.find_method(&mid_class, &key) {
                                Some(x) => x,
                                None => return Err(VmError::Fatal(format!("direct method {}.{} not found", mid_class, key))),
                            };
                            self.call_def(&o, &key, &args)
                        }
                        0x77 => { // invoke-static/range
                            self.ensure_hierarchy(&mid_class)?;
                            if key != "<clinit>()V" { self.ensure_clinit(&mid_class)?; }
                            let o = match self.find_method(&mid_class, &key) {
                                Some((x, _)) => x,
                                None => {
                                    if is_stub_api_class(&mid_class) { String::from(mid_class) }
                                    else { return Err(VmError::Fatal(format!("static method {}.{} not found", mid_class, key))); }
                                }
                            };
                            self.call_def(&o, &key, &args)
                        }
                        0x78 => { // invoke-interface/range
                            let recv = args[0].as_ref();
                            if recv == NULL {
                                return Err(self.throw_exception("Ljava/lang/NullPointerException;", &format!("interface call {}.{} on null", mid_class, key)));
                            }
                            let cls = self.obj(recv)?.class.clone();
                            match self.find_method(&cls, &key) {
                                Some((o, _)) => self.call_def(&o, &key, &args),
                                None => {
                                    if let Some((dimpl, dkey)) = self.find_interface_default_impl(&cls, &key) {
                                        self.call_def(&dimpl, &dkey, &args)
                                    } else if is_stub_api_class(&cls) {
                                        self.call_def(&cls, &key, &args)
                                    } else {
                                        Err(VmError::Fatal(format!("interface method {}.{} not found on {}", mid_class, key, cls)))
                                    }
                                }
                            }
                        }
                        _ => Err(VmError::Fatal(String::from("unhandled invoke"))),
                    } };
                    match res {
                        Ok(v) => { fr.result = v; }
                        Err(VmError::Throw(ex)) => {
                            if self.throw_trace {
                                let mut m = self.exc_message(ex);
                                if let Ok(Val::Ref(s)) = self.get_instance_field(ex, "detailMessage") {
                                    if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); }
                                }
                                if let Ok(Val::Ref(s)) = self.get_instance_field(ex, "message") {
                                    if s != 0 { if let Some(t) = self.str_of(s) { m.push_str(" :: "); m.push_str(t); } }
                                }
                                let mut stk = String::new();
                                for f in self.call_names.iter().rev().take(48) { stk.push_str(" <- "); stk.push_str(f); }
                                self.log_lines.push(format!("[throw] {} at {} pc={:x}{}", m, owner, pc, stk));
                            }
                            // try/catch tables
                            if self.try_catch(owner, code, pc, ex, fr)? { continue; }
                            return Err(VmError::Throw(ex));
                        }
                        Err(e) => return Err(e),
                    }
                }
                0x7b..=0x8f => { // unary ops and primitive conversions (12x: A=low nibble, B=high nibble)
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let x = fr.regs[b];
                    let r = match op {
                        0x7b => Val::Int(x.as_int().wrapping_neg()),
                        0x7c => Val::Int(!x.as_int()),
                        0x7d => Val::Long(x.as_long().wrapping_neg()),
                        0x7e => Val::Long(!x.as_long()),
                        0x7f => Val::Float(-x.as_float()),
                        0x80 => Val::Double(-x.as_double()),
                        0x81 => Val::Long(x.as_int() as i64),
                        0x82 => Val::Float(x.as_int() as f32),
                        0x83 => Val::Double(x.as_int() as f64),
                        0x84 => Val::Int(x.as_long() as i32),
                        0x85 => Val::Float(x.as_long() as f32),
                        0x86 => Val::Double(x.as_long() as f64),
                        0x87 => Val::Int(x.as_float() as i32),
                        0x88 => Val::Long(x.as_float() as i64),
                        0x89 => Val::Double(x.as_float() as f64),
                        0x8a => Val::Int(x.as_double() as i32),
                        0x8b => Val::Long(x.as_double() as i64),
                        0x8c => Val::Float(x.as_double() as f32),
                        0x8d => Val::Int(x.as_int() as i8 as i32),
                        0x8e => Val::Int(x.as_int() as u16 as i32),
                        _ => Val::Int(x.as_int() as i16 as i32),
                    };
                    fr.regs[a] = r; fr.pc = next(1);
                }
                0x90..=0x9a => { // binop vAA, vBB, vCC (int)
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let x = fr.regs[b].as_int(); let y = fr.regs[c].as_int();
                    let r = match op {
                        0x90 => x.wrapping_add(y),
                        0x91 => x.wrapping_sub(y),
                        0x92 => x.wrapping_mul(y),
                        0x93 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0x94 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0x95 => x & y,
                        0x96 => x | y,
                        0x97 => x ^ y,
                        0x98 => x.wrapping_shl((y & 31) as u32),
                        0x99 => x.wrapping_shr((y & 31) as u32),
                        0x9a => ((x as u32).wrapping_shr((y & 31) as u32)) as i32,
                        _ => 0,
                    };
                    fr.regs[a] = Val::Int(r); fr.pc = next(2);
                }
                0x9b..=0xa5 => { // binop/long
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let x = fr.regs[b].as_long(); let y = fr.regs[c].as_long();
                    let r = match op {
                        0x9b => x.wrapping_add(y),
                        0x9c => x.wrapping_sub(y),
                        0x9d => x.wrapping_mul(y),
                        0x9e => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0x9f => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0xa0 => x & y,
                        0xa1 => x | y,
                        0xa2 => x ^ y,
                        0xa3 => x.wrapping_shl((y & 63) as u32),
                        0xa4 => x.wrapping_shr((y & 63) as u32),
                        0xa5 => ((x as u64).wrapping_shr((y & 63) as u32)) as i64,
                        _ => 0,
                    };
                    fr.regs[a] = Val::Long(r); fr.pc = next(2);
                }
                0xa6..=0xac => { // float/double binop vAA, vBB, vCC: a6 add-f a7 sub-f a8 mul-f a9 div-f aa rem-f ab add-d ac sub-d
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let r = match op {
                        0xa6 => Val::Float(fr.regs[b].as_float() + fr.regs[c].as_float()),
                        0xa7 => Val::Float(fr.regs[b].as_float() - fr.regs[c].as_float()),
                        0xa8 => Val::Float(fr.regs[b].as_float() * fr.regs[c].as_float()),
                        0xa9 => Val::Float(fr.regs[b].as_float() / fr.regs[c].as_float()),
                        0xaa => Val::Float(fr.regs[b].as_float() % fr.regs[c].as_float()),
                        0xab => Val::Double(fr.regs[b].as_double() + fr.regs[c].as_double()),
                        _ => Val::Double(fr.regs[b].as_double() - fr.regs[c].as_double()),
                    };
                    fr.regs[a] = r; fr.pc = next(2);
                }
                0xad..=0xaf => { // double mul/div/rem: ad mul-d ae div-d af rem-d
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize; let c = (w1 >> 8) as usize;
                    let x = fr.regs[b].as_double(); let y = fr.regs[c].as_double();
                    fr.regs[a] = Val::Double(match op { 0xad => x * y, 0xae => x / y, _ => x % y });
                    fr.pc = next(2);
                }
                0xb0..=0xba => { // binop/2addr int: b0 add b1 sub b2 mul b3 div b4 rem b5 and b6 or b7 xor b8 shl b9 shr ba ushr
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let x = fr.regs[a].as_int(); let y = fr.regs[b].as_int();
                    let r = match op {
                        0xb0 => x.wrapping_add(y), 0xb1 => x.wrapping_sub(y), 0xb2 => x.wrapping_mul(y),
                        0xb3 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0xb4 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0xb5 => x & y, 0xb6 => x | y, 0xb7 => x ^ y,
                        0xb8 => x.wrapping_shl((y & 31) as u32),
                        0xb9 => x.wrapping_shr((y & 31) as u32),
                        _ => ((x as u32).wrapping_shr((y & 31) as u32)) as i32,
                    };
                    fr.regs[a] = Val::Int(r); fr.pc = next(1);
                }
                0xbb..=0xc5 => { // binop/2addr long: bb add bc sub bd mul be div bf rem c0 and c1 or c2 xor c3 shl c4 shr c5 ushr
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let x = fr.regs[a].as_long(); let y = fr.regs[b].as_long();
                    let r = match op {
                        0xbb => x.wrapping_add(y), 0xbc => x.wrapping_sub(y), 0xbd => x.wrapping_mul(y),
                        0xbe => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0xbf => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0xc0 => x & y, 0xc1 => x | y, 0xc2 => x ^ y,
                        0xc3 => x.wrapping_shl((y & 63) as u32),
                        0xc4 => x.wrapping_shr((y & 63) as u32),
                        _ => ((x as u64).wrapping_shr((y & 63) as u32)) as i64,
                    };
                    fr.regs[a] = Val::Long(r); fr.pc = next(1);
                }
                0xc6..=0xcf => { // binop/2addr float/double: c6 add-f c7 sub-f c8 mul-f c9 div-f ca rem-f cb add-d cc sub-d cd mul-d ce div-d cf rem-d
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let r = match op {
                        0xc6 => Val::Float(fr.regs[a].as_float() + fr.regs[b].as_float()),
                        0xc7 => Val::Float(fr.regs[a].as_float() - fr.regs[b].as_float()),
                        0xc8 => Val::Float(fr.regs[a].as_float() * fr.regs[b].as_float()),
                        0xc9 => Val::Float(fr.regs[a].as_float() / fr.regs[b].as_float()),
                        0xca => Val::Float(fr.regs[a].as_float() % fr.regs[b].as_float()),
                        0xcb => Val::Double(fr.regs[a].as_double() + fr.regs[b].as_double()),
                        0xcc => Val::Double(fr.regs[a].as_double() - fr.regs[b].as_double()),
                        0xcd => Val::Double(fr.regs[a].as_double() * fr.regs[b].as_double()),
                        0xce => Val::Double(fr.regs[a].as_double() / fr.regs[b].as_double()),
                        _ => Val::Double(fr.regs[a].as_double() % fr.regs[b].as_double()),
                    };
                    fr.regs[a] = r; fr.pc = next(1);
                }
                0xd0..=0xd7 => { // binop/lit16: d0 add-int d1 rsub-int d2 mul-int d3 div-int d4 rem-int d5 and-int d6 or-int d7 xor-int
                    let a = (aa & 0xf) as usize; let b = (aa >> 4) as usize;
                    let y = insns[(pc + 1) as usize] as i16 as i32;
                    let x = fr.regs[b].as_int();
                    let r = match op {
                        0xd0 => x.wrapping_add(y), 0xd1 => y.wrapping_sub(x), 0xd2 => x.wrapping_mul(y),
                        0xd3 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0xd4 => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0xd5 => x & y, 0xd6 => x | y, _ => x ^ y,
                    };
                    fr.regs[a] = Val::Int(r); fr.pc = next(2);
                }
                0xd8..=0xe2 => { // binop/lit8 vAA, vBB, #+CC (format 22b: AA is dest, BB low byte, CC high byte)
                    let a = aa as usize;
                    let w1 = insns[(pc + 1) as usize];
                    let b = (w1 & 0xff) as usize;
                    let y = ((w1 >> 8) as u8) as i8 as i32;
                    let x = fr.regs[b].as_int();
                    let r = match op {
                        0xd8 => x.wrapping_add(y),
                        0xd9 => y.wrapping_sub(x),
                        0xda => x.wrapping_mul(y),
                        0xdb => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_div(y) },
                        0xdc => if y == 0 { return Err(self.throw_exception("Ljava/lang/ArithmeticException;", "divide by zero")); } else { x.wrapping_rem(y) },
                        0xdd => x & y,
                        0xde => x | y,
                        0xdf => x ^ y,
                        0xe0 => x.wrapping_shl((y & 31) as u32),
                        0xe1 => x.wrapping_shr((y & 31) as u32),
                        0xe2 => ((x as u32).wrapping_shr((y & 31) as u32)) as i32,
                        _ => 0,
                    };
                    fr.regs[a] = Val::Int(r); fr.pc = next(2);
                }
                0xe3..=0xf9 => { // binop/lit8 long/float/double variants (rare; kotlin rarely emits)
                    let a = (aa & 0xf) as usize;
                    return Err(VmError::Fatal(format!("unimplemented opcode 0x{:02x} (lit8 wide) at pc={} in {} a={}", op, pc, owner, a)));
                }
                0xfa | 0xfb | 0xfc | 0xfd => { return Err(VmError::Fatal(format!("unimplemented opcode 0x{:02x} (invoke-polymorphic/custom) at pc={} in {}", op, pc, owner))); }
                0xfe | 0xff => { return Err(VmError::Fatal(format!("unimplemented opcode 0x{:02x} (const-method-*) at pc={} in {}", op, pc, owner))); }
                _ => { return Err(VmError::Fatal(format!("unimplemented opcode 0x{:02x} at pc={} in {}", op, pc, owner))); }
            }
        }
        })();
        if let Some(k) = prof_key { *self.profile_counts.entry(k).or_insert(0) += prof_local; }
        profile_res
    }

    fn npe_or_err(&self, class: &str, key: &str, cls: &str) -> VmError {
        VmError::Fatal(format!("virtual method {}.{} not found on {}", class, key, cls))
    }

    fn try_catch(&mut self, _owner: &str, code: &CodeItem, pc: u32, ex: Ref, fr: &mut Frame) -> Result<bool, VmError> {
        if ex == NULL { return Ok(false); }
        for t in &code.tries {
            if pc >= t.start_addr && pc < t.start_addr + t.insn_count as u32 {
                let ex_cls = self.obj(ex)?.class.clone();
                for (typ, addr) in &t.handlers {
                    let m = match typ {
                        Some(td) => self.is_instance_of(&ex_cls, td),
                        None => true,
                    };
                    if m {
                        if self.throw_trace {
                            let mut msg = self.exc_message(ex);
                            if let Ok(Val::Ref(s)) = self.get_instance_field(ex, "detailMessage") {
                                if let Some(t) = self.str_of(s) { msg.push_str(" :: "); msg.push_str(t); }
                            }
                            let mut stk = String::new();
                            for f in self.call_names.iter().rev().take(12) { stk.push_str(" <- "); stk.push_str(f); }
                            let line = format!("[catch] {} at {} pc={:x} -> {:x}{}", msg, _owner, pc, addr, stk);
                        self.log_lines.push(line.clone());
                        unsafe { extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; } let b = alloc::format!("{}\n", line); let _ = write(2, b.as_ptr(), b.len()); }
                        }
                        fr.result = Val::Ref(ex);
                        fr.pc = *addr;
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub fn debug_log(&mut self, msg: &str) { self.host.debug_log(msg); }

    pub fn exc_message(&self, r: Ref) -> String {
        if let Ok(o) = self.obj(r) {
            if let Ok(m) = self.get_instance_field(r, "detailMessage") {
                if let Some(s) = self.str_of(m.as_ref()) { return format!("{}: {}", o.class, s); }
            }
            return format!("{}", o.class);
        }
        String::from("?")
    }

    /// Build a Throwable-like object of class `desc` and return a VmError::Throw.
    pub fn make_exception(&mut self, desc: &str, msg: &str) -> VmError {
        self.throw_exception(desc, msg)
    }

    fn throw_exception(&mut self, desc: &str, msg: &str) -> VmError {
        if let Ok(r) = self.alloc_obj(desc) {
            let m = self.alloc_string(msg);
            let _ = self.set_instance_field(r, "detailMessage", Val::Ref(m));
            VmError::Throw(r)
        } else {
            VmError::Fatal(format!("{}: {}", desc, msg))
        }
    }

    /// Allocate a `java.lang.Class` object for the DEX descriptor `desc`.
    /// Append a diagnostic line, keeping only the most recent lines so a
    /// long traced run cannot exhaust the host/pod memory.
    /// Append a diagnostic line, keeping only the most recent lines so a
    /// long traced run cannot exhaust the host/pod memory.
    fn compose_dbg_log(&mut self, owner: &str, key: &str, args: &[Val]) {
        if !self.compose_dbg { return; }
        let interesting = matches!((owner, key),
            ("Landroidx/compose/runtime/GapComposer;", "startRestartGroup(I)Landroidx/compose/runtime/Composer;")
            | ("Landroidx/compose/runtime/GapComposer;", "startReplaceGroup(I)V")
            | ("Landroidx/compose/runtime/GapComposer;", "endRestartGroup()Landroidx/compose/runtime/ScopeUpdateScope;")
            | ("Landroidx/compose/runtime/GapComposer;", "end(Z)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotReader;", "reposition(I)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotReader;", "restoreParent(I)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotReader;", "skipToGroupEnd()V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/changelist/ComposerChangeListWriter;", "recordSlotEditing()V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/changelist/ComposerChangeListWriter;", "endCurrentGroup()V")
            | ("Landroidx/compose/runtime/GapComposer;", "skipToGroupEnd()V")
            | ("Landroidx/compose/runtime/GapComposer;", "skipReaderToGroupEnd()V")
            | ("Landroidx/compose/runtime/GapComposer;", "recomposeToGroupEnd()V")
            | ("Landroidx/compose/runtime/GapComposer;", "enterGroup(ZLandroidx/compose/runtime/GapPending;)V")
            | ("Landroidx/compose/runtime/GapComposer;", "exitGroup(IZ)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotReader;", "startGroup()V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotReader;", "endGroup()V")
            | ("Landroidx/compose/runtime/RecomposeScopeImpl;", "setAnchor(Landroidx/compose/runtime/Anchor;)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/GapAnchor;", "setLocation$androidx_compose_runtime_runtime(I)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotWriter;", "updateAnchors(II)V")
            | ("Landroidx/compose/runtime/composer/gapbuffer/SlotWriter;", "updateAnchors(III)V"));
        if !interesting { return; }
        let r = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
        if r == 0 { return; }
        let geti = |vm: &Vm, name: &str| -> i32 {
            match vm.get_instance_field(r, name) { Ok(Val::Int(v)) => v, _ => -999 }
        };
        let arg1 = args.get(1).map(|v| v.as_int()).unwrap_or(0);
        if owner.contains("RecomposeScopeImpl") {
            let scope = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
            let anc = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
            let loc = if anc != 0 { match self.get_instance_field(anc, "location") { Ok(Val::Int(v)) => v, _ => -999 } } else { -1 };
            self.log_lines.push(format!("[cdbg] setAnchor scope={} anchor={} loc={}", scope, anc, loc));
            return;
        }
        if owner.contains("GapAnchor") {
            let anc = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
            let loc = args.get(1).map(|v| v.as_int()).unwrap_or(0);
            self.log_lines.push(format!("[cdbg] setLocation anchor={} loc={}", anc, loc));
            return;
        }
        if owner.contains("SlotWriter") {
            let w = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
            let a1 = args.get(1).map(|v| v.as_int()).unwrap_or(0);
            let a2 = args.get(2).map(|v| v.as_int()).unwrap_or(0);
            self.log_lines.push(format!("[cdbg] updateAnchors writer={} a1={} a2={}", w, a1, a2));
            return;
        }
        if owner.contains("GapComposer") && key.starts_with("recomposeToGroupEnd") {
            let mut inv = String::new();
            if let Ok(Val::Ref(lst)) = self.get_instance_field(r, "invalidations") {
                if lst != 0 {
                    let sz = match self.get_instance_field(lst, "size") { Ok(Val::Int(v)) => v, _ => 0 };
                    let data = match self.get_instance_field(lst, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
                    if data != 0 {
                        if let Ok(crate::vm::ObjData::Array(ref a)) = self.obj(data).map(|o| &o.data) {
                            for i in 0..(sz.min(12) as usize) {
                                if let Some(Val::Ref(iv)) = a.get(i) {
                                    if *iv != 0 {
                                        let sc = match self.get_instance_field(*iv, "scope") { Ok(Val::Ref(v)) => v, _ => 0 };
                                        let loc = match self.get_instance_field(*iv, "location") { Ok(Val::Int(v)) => v, _ => -1 };
                                        inv.push_str(&format!(" [{}(loc={})]", sc, loc));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            self.log_lines.push(format!("[cdbg] INVALIDATIONS{}", inv));
            return;
        }
        if owner.contains("SlotReader") {
            let msg = format!("[cdbg] SlotReader.{} arg={} currentGroup={} parent={} currentEnd={} currentSlot={} emptyCount={}",
                key.split('(').next().unwrap_or(key), arg1,
                geti(self, "currentGroup"), geti(self, "parent"), geti(self, "currentEnd"), geti(self, "currentSlot"), geti(self, "emptyCount"));
            self.log_lines.push(msg);
        } else if owner.contains("SlotWriter") {
            let msg = format!("[cdbg] SlotWriter.{} parent={}", key, geti(self, "parent"));
            self.log_lines.push(msg);
        } else if owner.contains("ComposerChangeListWriter") {
            let mut tos = -999i32;
            let mut top = -999i32;
            if let Ok(Val::Ref(sg)) = self.get_instance_field(r, "startedGroups") {
                if sg != 0 {
                    if let Ok(Val::Int(t)) = self.get_instance_field(sg, "tos") { tos = t; }
                    if let Ok(Val::Ref(arr)) = self.get_instance_field(sg, "slots") {
                        if arr != 0 && tos >= 1 {
                            if let Ok(crate::vm::ObjData::Array(ref a)) = self.obj(arr).map(|o| &o.data) {
                                if let Some(Val::Int(v)) = a.get((tos - 1) as usize) { top = *v; }
                            }
                        }
                    }
                }
            }
            let reader = match self.get_instance_field(r, "composer") { Ok(Val::Ref(c)) if c != 0 => {
                match self.get_instance_field(c, "reader") { Ok(Val::Ref(rd)) if rd != 0 => {
                    let gp = |vm: &Vm, n: &str| match vm.get_instance_field(rd, n) { Ok(Val::Int(v)) => v, _ => -999 };
                    format!("rGroup={} rParent={} rEnd={}", gp(self, "currentGroup"), gp(self, "parent"), gp(self, "currentEnd"))
                }, _ => String::new() }
            }, _ => String::new() };
            let mut ctx = String::new();
            for f in self.call_names.iter().rev().take(10) { ctx.push_str(" <- "); ctx.push_str(f); }
            self.log_lines.push(format!("[cdbg] CCLW.{} startedGroups.tos={} top={} {} {}", key.split('(').next().unwrap_or(key), tos, top, reader, ctx));
        } else {
            // GapComposer
            let mut rs = String::new();
            let mut ws = String::new();
            let mut tos = -999i32;
            if let Ok(Val::Ref(rd)) = self.get_instance_field(r, "reader") {
                if rd != 0 {
                    let gp = |vm: &Vm, n: &str| match vm.get_instance_field(rd, n) { Ok(Val::Int(v)) => v, _ => -999 };
                    rs = format!("rGroup={} rParent={} rEnd={} rEmpty={}", gp(self, "currentGroup"), gp(self, "parent"), gp(self, "currentEnd"), gp(self, "emptyCount"));
                }
            }
            if let Ok(Val::Ref(wr)) = self.get_instance_field(r, "writer") {
                if wr != 0 {
                    let gp = |vm: &Vm, n: &str| match vm.get_instance_field(wr, n) { Ok(Val::Int(v)) => v, _ => -999 };
                    ws = format!("wParent={} wGroup={}", gp(self, "parent"), gp(self, "currentGroup"));
                }
            }
            if let Ok(Val::Ref(clw)) = self.get_instance_field(r, "changeListWriter") {
                if clw != 0 { if let Ok(Val::Ref(sg)) = self.get_instance_field(clw, "startedGroups") {
                    if sg != 0 { if let Ok(Val::Int(t)) = self.get_instance_field(sg, "tos") { tos = t; } }
                }}
            }
            let ins = match self.get_instance_field(r, "inserting") { Ok(Val::Int(v)) => v, _ => -999 };
            let nidx = match self.get_instance_field(r, "nodeIndex") { Ok(Val::Int(v)) => v, _ => -999 };
            let gidx = match self.get_instance_field(r, "rGroupIndex") { Ok(Val::Int(v)) => v, _ => -999 };
            let mut top = -999i32;
            if let Ok(Val::Ref(clw)) = self.get_instance_field(r, "changeListWriter") {
                if clw != 0 {
                    if let Ok(Val::Ref(sg)) = self.get_instance_field(clw, "startedGroups") {
                        if sg != 0 {
                            if let Ok(Val::Ref(arr)) = self.get_instance_field(sg, "slots") {
                                if arr != 0 && tos >= 1 {
                                    if let Ok(crate::vm::ObjData::Array(ref a)) = self.obj(arr).map(|o| &o.data) {
                                        if let Some(Val::Int(v)) = a.get((tos - 1) as usize) { top = *v; }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let gnc = match self.get_instance_field(r, "groupNodeCount") { Ok(Val::Int(v)) => v, _ => -999 };
            let mut gkey = -999i32;
            if let Ok(Val::Ref(rd)) = self.get_instance_field(r, "reader") {
                if rd != 0 {
                    let cg = match self.get_instance_field(rd, "currentGroup") { Ok(Val::Int(v)) => v, _ => -1 };
                    let gsz = match self.get_instance_field(rd, "groupsSize") { Ok(Val::Int(v)) => v, _ => 0 };
                    if cg >= 0 && cg < gsz {
                        if let Ok(Val::Ref(ga)) = self.get_instance_field(rd, "groups") {
                            if ga != 0 {
                                if let Ok(crate::vm::ObjData::Array(ref a)) = self.obj(ga).map(|o| &o.data) {
                                    if let Some(Val::Int(v)) = a.get((cg * 5) as usize) { gkey = *v; }
                                }
                            }
                        }
                    }
                }
            }
            let mut ctx = String::new();
            for f in self.call_names.iter().rev().skip(1).take(5) { ctx.push_str(" <- "); ctx.push_str(f); }
            self.log_lines.push(format!("[cdbg] GC.{} arg={} ins={} nodeIdx={} rGroupIdx={} gnc={} gkey={} startedGroups.tos={} top={} {} {} {}",
                key.split('(').next().unwrap_or(key), arg1, ins, nidx, gidx, gnc, gkey, tos, top, rs, ws, ctx));
        }
    }

    /// True when a synthetic tap is still queued (used by ActivityThread.runMainLoop
    /// to keep pumping frames until scheduled taps have been delivered).
    pub fn has_pending_taps(&self) -> bool { !self.pending_taps.is_empty() }
    pub fn has_pending_texts(&self) -> bool { !self.pending_texts.is_empty() }
    pub fn has_pending_backs(&self) -> bool { !self.pending_backs.is_empty() }

    /// Earliest pending java.util.Timer due time (ms), or -1 when none.
    pub fn next_timer_ms(&self) -> i64 {
        self.timers.iter().map(|(at, _, _)| *at).min().unwrap_or(-1)
    }

    /// Make the earliest pending Timer due now (the deterministic main loop
    /// has no other work, so fast-forward the timer instead of waiting).
    pub fn fire_next_timer_now(&mut self) -> bool {
        if self.timers.is_empty() { return false; }
        let now = self.host.now_ms();
        let mut idx = 0usize;
        for i in 1..self.timers.len() { if self.timers[i].0 < self.timers[idx].0 { idx = i; } }
        self.timers[idx].0 = now;
        true
    }

    pub fn trace_push(&mut self, line: String) {
        if self.steps < self.trace_from { return; }
        if let Some(m) = &self.trace_match { if !m.split('|').any(|p| !p.is_empty() && line.contains(p)) { return; } }
        const TRACE_MAX: usize = 4096;
        if self.throw_trace {
            // ANDR_THROW_TRACE + ANDR_TRACE_MATCH: stream matching trace lines
            // live to stderr so a timeout/kill still leaves the evidence.
            let mut buf = String::new();
            buf.push_str(&alloc::format!("[{}|{}] ", self.host.now_ms(), self.steps));
            buf.push_str(&line);
            buf.push('\n');
            unsafe {
                extern "C" { fn write(fd: i32, buf: *const u8, count: usize) -> isize; }
                let _ = write(2, buf.as_ptr(), buf.len());
            }
        }
        if self.log_lines.len() >= TRACE_MAX {
            let drop = TRACE_MAX / 2;
            self.log_lines.drain(0..drop);
        }
        self.log_lines.push(line);
    }

    /// Run queued kotlinx.coroutines background tasks (Dispatchers.Default / IO
    /// and the DefaultExecutor event loop). The VM is single-threaded, so the
    /// daemon worker threads that would normally drain these queues never run;
    /// the frame pump calls this each frame instead, executing tasks under a
    /// dedicated worker Thread identity so `Thread.currentThread()` checks see
    /// an off-main-thread caller.
    pub fn pump_background_tasks(&mut self, max_tasks: usize) -> usize {
        let root_mark = self.gc_roots.len();
        let mut ran = self.pump_timers(max_tasks);
        if self.classes.contains_key("Lkotlinx/coroutines/scheduling/CoroutineScheduler;")
            || self.classes.contains_key("Lkotlinx/coroutines/DefaultExecutor;") {
            if ran < max_tasks { ran += self.pump_background_tasks_inner(max_tasks - ran); }
        }
        self.gc_roots.truncate(root_mark);
        ran
    }

    /// Run due java.util.TimerTask tasks (cooperative single-threaded timer).
    fn pump_timers(&mut self, max_tasks: usize) -> usize {
        if self.timers.is_empty() { return 0; }
        let now = self.host.now_ms();
        let mut ran = 0usize;
        // Snapshot due entries; keep the rest.
        let mut remaining: Vec<(i64, i64, Ref)> = Vec::new();
        let mut due: Vec<(i64, i64, Ref)> = Vec::new();
        for (at, period, task) in self.timers.drain(..) {
            if at <= now { due.push((at, period, task)); } else { remaining.push((at, period, task)); }
        }
        for (at, period, task) in due {
            if ran >= max_tasks { remaining.push((at, period, task)); continue; }
            self.gc_roots.push(task);
            let _ = self.invoke_virtual(task, "run()V", &[]);
            self.gc_roots.pop();
            ran += 1;
            // One-shot tasks are removed; periodic ones reschedule unless cancelled.
            let cancelled = self.get_instance_field(task, "cancelled").map(|v| v.as_int() != 0).unwrap_or(false);
            if period > 0 && !cancelled {
                remaining.push((now + period, period, task));
            }
        }
        self.timers = remaining;
        ran
    }

    /// Cooperatively run guest daemon threads (obfuscated kotlinx.coroutines
    /// dispatcher workers, DefaultExecutor, etc.) at blocking points
    /// (LockSupport.park / Object.wait / Condition.await). Each run gets a small
    /// idle budget and unwinds when it parks; if kotlinx classes are recognizable
    /// (not obfuscated) `pump_background_tasks` already drains their queues.
    pub fn pump_daemon_threads(&mut self, max_tasks: usize) -> usize {
        if self.daemon_pump_depth > 0 || self.daemon_threads.is_empty() { return 0; }
        if self.classes.contains_key("Lkotlinx/coroutines/DefaultExecutor;")
            || self.classes.contains_key("Lkotlinx/coroutines/scheduling/CoroutineScheduler;") {
            return 0;
        }
        let root_mark = self.gc_roots.len();
        self.daemon_pump_depth += 1;
        let mut ran = 0usize;
        let threads: Vec<Ref> = self.daemon_threads.clone();
        for t in threads {
            if ran >= max_tasks { break; }
            if t == 0 { continue; }
            if self.os_abandoned_threads.contains(&t) { continue; }
            let started = matches!(self.get_instance_field(t, "started"), Ok(Val::Int(v)) if v != 0);
            if !started { continue; }
            let prev_budget = self.idle_wait_budget;
            let prev_thread = self.current_thread;
            self.current_thread = Some(t);
            self.idle_wait_budget = 8;
            let steps_before = self.steps;
            let res = self.invoke_virtual(t, "run()V", &[]);
            let progressed = self.steps.saturating_sub(steps_before) > 200;
            self.idle_wait_budget = prev_budget;
            self.current_thread = prev_thread;
            let mut drop_thread = false;
            let ok = match res {
                Ok(_) => true,
                Err(VmError::Fatal(ref msg)) if msg.contains("idle coordinator loop aborted") => true,
                Err(VmError::Fatal(ref msg)) if msg.contains("watcher thread abandoned") => { drop_thread = true; true },
                Err(e) => {
                    if self.throw_trace {
                        let msg = match &e {
                            VmError::Throw(r) => self.exc_message(*r),
                            VmError::Fatal(s) => s.clone(),
                        };
                        let mut ctx = String::new();
                        for f in self.call_names.iter().rev().take(8) { ctx.push_str(" <- "); ctx.push_str(f); }
                        self.log_lines.push(alloc::format!("[daemon-throw] {} {}", msg, ctx));
                    }
                    false
                }
            };
            if drop_thread { self.daemon_threads.retain(|x| *x != t); }
            if ok && progressed { ran += 1; }
            if !progressed && !drop_thread { break; }
        }
        self.daemon_pump_depth -= 1;
        self.gc_roots.truncate(root_mark);
        ran
    }

    fn pump_background_tasks_inner(&mut self, max_tasks: usize) -> usize {
        let mut ran = 0usize;
        // 1. Drain the CoroutineScheduler global queues (Dispatchers.Default/IO).
        let sched = self.coroutine_scheduler();
        if let Some(s) = sched {
            self.gc_roots.push(s);
            for qname in ["globalCpuQueue", "globalBlockingQueue"] {
                if ran >= max_tasks { break; }
                let q = match self.get_instance_field(s, qname) { Ok(Val::Ref(r)) if r != 0 => r, _ => continue };
                loop {
                    if ran >= max_tasks { break; }
                    let task = match self.invoke_virtual(q, "removeFirstOrNull()Ljava/lang/Object;", &[]) {
                        Ok(Val::Ref(t)) if t != 0 => t,
                        _ => break,
                    };
                    self.gc_roots.push(task);
                    self.run_background_runnable(task);
                    self.gc_roots.pop();
                    ran += 1;
                }
            }
        }
        // 2. Drain the kotlinx DefaultExecutor event loop (delays / timeouts).
        // Some APKs bundle a trimmed coroutines runtime where DefaultExecutor
        // does not implement dequeue/enqueueDelayedTasks (they live on
        // EventLoopImplBase or are absent). Only pump when the methods really
        // resolve, so we never route these internal calls to the generic stub.
        let de = self.default_executor_obj();
        if let Some(d) = de {
            let cls = match self.obj(d) { Ok(o) => o.class.clone(), Err(_) => String::new() };
            let has_dequeue = self.find_method(&cls, "dequeue()Ljava/lang/Runnable;").is_some();
            let has_delayed = self.find_method(&cls, "enqueueDelayedTasks()V").is_some();
            if has_dequeue {
                self.gc_roots.push(d);
                loop {
                    if ran >= max_tasks { break; }
                    if has_delayed { let _ = self.invoke_virtual(d, "enqueueDelayedTasks()V", &[]); }
                    let task = match self.invoke_virtual(d, "dequeue()Ljava/lang/Runnable;", &[]) {
                        Ok(Val::Ref(t)) if t != 0 => t,
                        _ => break,
                    };
                    self.gc_roots.push(task);
                    self.run_background_runnable(task);
                    self.gc_roots.pop();
                    ran += 1;
                }
                self.gc_roots.pop();
            }
        }
        ran
    }

    fn coroutine_scheduler(&mut self) -> Option<Ref> {
        if let Some(s) = self.coroutine_schedulers.last().copied() { if s != 0 { return Some(s); } }
        let inst = match self.get_static_field("Lkotlinx/coroutines/scheduling/DefaultScheduler;", "INSTANCE") {
            Ok(Val::Ref(r)) if r != 0 => r,
            _ => return None,
        };
        let sched = match self.get_instance_field(inst, "coroutineScheduler") {
            Ok(Val::Ref(r)) if r != 0 => r,
            _ => return None,
        };
        self.coroutine_schedulers.push(sched);
        Some(sched)
    }

    fn default_executor_obj(&mut self) -> Option<Ref> {
        if let Some(s) = self.default_executor { if s != 0 { return Some(s); } }
        let inst = match self.get_static_field("Lkotlinx/coroutines/DefaultExecutor;", "INSTANCE") {
            Ok(Val::Ref(r)) if r != 0 => r,
            _ => return None,
        };
        self.default_executor = Some(inst);
        Some(inst)
    }

    fn run_background_runnable(&mut self, task: Ref) {
        let w = match self.worker_thread {
            Some(t) if t != 0 => t,
            _ => {
                let t = match self.alloc_obj("Ljava/lang/Thread;") {
                    Ok(t) => t,
                    Err(_) => { let _ = self.invoke_virtual(task, "run()V", &[]); return; }
                };
                let n = self.alloc_string("kotlinx-dispatcher-worker");
                let _ = self.set_instance_field(t, "name", Val::Ref(n));
                let _ = self.set_instance_field(t, "daemon", Val::Int(1));
                let _ = self.set_instance_field(t, "tid", Val::Int(3));
                self.worker_thread = Some(t);
                t
            }
        };
        let prev = self.current_thread;
        self.current_thread = Some(w);
        if let Err(e) = self.invoke_virtual(task, "run()V", &[]) {
            if self.throw_trace {
                let msg = match &e {
                    VmError::Throw(r) => self.exc_message(*r),
                    VmError::Fatal(s) => s.clone(),
                };
                let mut ctx = String::new();
                for f in self.call_names.iter().rev().take(8) { ctx.push_str(" <- "); ctx.push_str(f); }
                self.log_lines.push(alloc::format!("[bg-throw] {} {}", msg, ctx));
            }
        }
        self.current_thread = prev;
    }

    pub fn alloc_class_obj(&mut self, desc: &str) -> Result<Ref, VmError> {
        if let Some(r) = self.class_objs.get(desc) { return Ok(*r); }
        let sr = self.alloc_string(desc);
        let r = self.alloc_obj("Ljava/lang/Class;")?;
        self.set_instance_field(r, "name", Val::Ref(sr))?;
        self.class_objs.insert(String::from(desc), r);
        Ok(r)
    }

    /// DEX descriptor stored in a `java.lang.Class` object.
    pub fn class_obj_desc(&self, r: Ref) -> Option<String> {
        let o = self.obj(r).ok()?;
        if o.class != "Ljava/lang/Class;" { return None; }
        let slot = self.instance_field_slot("Ljava/lang/Class;", "name").ok()?;
        match o.fields.get(slot) { Some(Val::Ref(sr)) => self.str_of(*sr).map(String::from), _ => None }
    }

    pub fn alloc_array(&mut self, desc: &str, n: usize, init: Val) -> Result<Ref, VmError> {
        let o = Obj { class: String::from(desc), fields: Vec::new(), data: ObjData::Array(vec![init; n]) };
        Ok(self.push_obj(o))
    }

    fn array_get(&self, arr: Ref, idx: i32, op: u8) -> Result<Val, VmError> {
        let o = self.obj(arr)?;
        let v = match &o.data {
            ObjData::Array(v) => v,
            _ => return Err(VmError::Fatal(String::from("aget on non-array"))),
        };
        if idx < 0 || idx as usize >= v.len() {
            return Err(VmError::Fatal(format!("array index {} out of bounds (len {})", idx, v.len())));
        }
        let raw = v[idx as usize];
        Ok(match op {
            0x45 => match raw {
                // wide array elements: retain full 64-bit values; tolerate i32-stored constants
                Val::Long(x) => Val::Long(x),
                Val::Int(x) => Val::Long(x as i64),
                _ => raw,
            },
            _ => raw,
        })
    }

    fn array_put(&mut self, arr: Ref, idx: i32, v: Val, _op: u8) -> Result<(), VmError> {
        let o = self.obj_mut(arr)?;
        let olen = match &o.data { ObjData::Array(x) => x.len(), _ => return Err(VmError::Fatal(String::from("aput on non-array"))) };
        if idx < 0 || idx as usize >= olen {
            return Err(VmError::Fatal(format!("array index {} out of bounds (len {})", idx, olen)));
        }
        // DEX represents a null object reference as `const/4 vX, #0`, which the
        // interpreter holds as Val::Int(0). When storing into a reference array
        // normalize it to Val::Ref(0) so native code (e.g. SQLite bind args) can
        // distinguish null from integer 0.
        let v = if matches!(v, Val::Int(0)) && (o.class.starts_with("[L") || o.class.starts_with("[[")) {
            Val::Ref(0)
        } else { v };
        if let ObjData::Array(x) = &mut o.data { x[idx as usize] = v; }
        Ok(())
    }
}

fn proto_key_of(name: &str, key: &str) -> String {
    // key already is "name(params)ret" or a plain "(params)ret" suffix
    if let Some(rest) = key.strip_prefix(name) { String::from(rest) } else { String::from(key) }
}

impl Proto {
    pub fn key_of(&self, name: &str) -> String { self.key(name) }
}

/// Run the `app.MainActivity` sample end-to-end.
pub fn run_app(dexs: Vec<Dex>, host: &mut dyn Host, main_class: &str) -> Result<(), VmError> {
    let mut vm = Vm::new(host, dexs);
    vm.run_main_class(main_class)
}

impl<'h> Vm<'h> {
    pub fn run_main_class(&mut self, main_class: &str) -> Result<(), VmError> {
        crate::jni::vm_gate_enter();
        let r = self.run_main_class_inner(main_class);
        crate::jni::vm_gate_leave();
        r
    }

    fn run_main_class_inner(&mut self, main_class: &str) -> Result<(), VmError> {
        self.ensure_hierarchy(main_class)?;
        let obj = self.alloc_obj(main_class)?;
        self.invoke_virtual(obj, "<init>()V", &[])?;
        // Drive the Activity lifecycle through our ActivityThread/WindowManager
        // (attach -> create -> start -> resume -> window focus -> frame loop).
        // The app's onCreate() sets content and may finish() during the loop.
        let has_thread = self.ensure_hierarchy("Landroid/app/ActivityThread;").is_ok();
        if has_thread && self.driver_enabled {
            let intent = self.alloc_obj("Landroid/content/Intent;")?;
            let _ = self.invoke_virtual(intent, "<init>()V", &[]);
            let frames = self.invoke_static("Landroid/app/ActivityThread;", "main(Landroid/app/Activity;Landroid/content/Intent;I)I", &[Val::Ref(obj), Val::Ref(intent), Val::Int(self.max_frames)]);
            return frames.map(|_| ());
        }
        let _ = self.invoke_virtual(obj, "onCreate(Landroid/os/Bundle;)V", &[Val::Ref(NULL)])?;
        Ok(())
    }
}

pub fn method_names_of_class(dex: &Dex, desc: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(cd) = dex.class_def(desc) {
        for m in cd.direct_methods.iter().chain(cd.virtual_methods.iter()) {
            if let Some(mid) = dex.method(m.method_idx) {
                out.push(mid.proto.key(&mid.name));
            }
        }
    }
    out
}

pub fn class_defs_summary(dex: &Dex) -> Vec<String> {
    dex.classes.iter().map(|c| c.class.clone()).collect()
}

pub fn _unused_trait_object() -> Option<&'static dyn Host> { None }
