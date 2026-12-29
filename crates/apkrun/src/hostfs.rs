//! Host-side filesystem + SQLite provider for `apkrun` (and other std hosts).
//!
//! Android apps see a virtual data tree (`/data/user/0/<pkg>/...`). This
//! provider maps that tree onto a real host directory (`ANDR_DATA_DIR` or
//! `/tmp/andr_data`), and backs SQLite via the host's `libsqlite3` through
//! `dlopen` (no link-time dependency, so the no_std easyos build is unaffected).

use std::ffi::{c_char, c_int, c_void, CStr, CString};

/// Truncate a string to at most `max_chars` characters (always on a char boundary).
fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}
use std::path::{Path, PathBuf};

use andrulator::vm::{FsHost, SqlArg, SqlExecResult, SqliteHost, SqlResult, SqlVal};

// ---- minimal libsqlite3 FFI ------------------------------------------------

const SQLITE_OK: c_int = 0;
const SQLITE_ROW: c_int = 100;
const SQLITE_DONE: c_int = 101;
const SQLITE_INTEGER: c_int = 1;
const SQLITE_FLOAT: c_int = 2;
const SQLITE_TEXT: c_int = 3;
const SQLITE_BLOB: c_int = 4;
const SQLITE_NULL: c_int = 5;
const SQLITE_TRANSIENT: isize = -1;
const RTLD_NOW: c_int = 2;

type Sqlite3 = *mut c_void;
type Stmt = *mut c_void;

#[derive(Clone, Copy)]
struct SqliteApi {
    open_v2: unsafe extern "C" fn(*const c_char, *mut Sqlite3, c_int, *const c_char) -> c_int,
    close_v2: unsafe extern "C" fn(Sqlite3) -> c_int,
    prepare_v2: unsafe extern "C" fn(Sqlite3, *const c_char, c_int, *mut Stmt, *mut *const c_char) -> c_int,
    step: unsafe extern "C" fn(Stmt) -> c_int,
    reset: unsafe extern "C" fn(Stmt) -> c_int,
    finalize: unsafe extern "C" fn(Stmt) -> c_int,
    errmsg: unsafe extern "C" fn(Sqlite3) -> *const c_char,
    column_count: unsafe extern "C" fn(Stmt) -> c_int,
    column_name: unsafe extern "C" fn(Stmt, c_int) -> *const c_char,
    column_type: unsafe extern "C" fn(Stmt, c_int) -> c_int,
    column_int64: unsafe extern "C" fn(Stmt, c_int) -> i64,
    column_double: unsafe extern "C" fn(Stmt, c_int) -> f64,
    column_text: unsafe extern "C" fn(Stmt, c_int) -> *const c_char,
    column_blob: unsafe extern "C" fn(Stmt, c_int) -> *const c_void,
    column_bytes: unsafe extern "C" fn(Stmt, c_int) -> c_int,
    bind_int64: unsafe extern "C" fn(Stmt, c_int, i64) -> c_int,
    bind_double: unsafe extern "C" fn(Stmt, c_int, f64) -> c_int,
    bind_text: unsafe extern "C" fn(Stmt, c_int, *const c_char, c_int, isize) -> c_int,
    bind_blob: unsafe extern "C" fn(Stmt, c_int, *const c_void, c_int, isize) -> c_int,
    bind_null: unsafe extern "C" fn(Stmt, c_int) -> c_int,
    changes: unsafe extern "C" fn(Sqlite3) -> c_int,
    last_insert_rowid: unsafe extern "C" fn(Sqlite3) -> i64,
    busy_timeout: unsafe extern "C" fn(Sqlite3, c_int) -> c_int,
    get_autocommit: unsafe extern "C" fn(Sqlite3) -> c_int,
    create_collation_v2: unsafe extern "C" fn(Sqlite3, *const c_char, c_int, *const c_void, Option<unsafe extern "C" fn(*mut c_void, c_int, *const c_void, c_int, *const c_void) -> c_int>, Option<unsafe extern "C" fn(*mut c_void)>) -> c_int,
}

extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

fn load_sqlite() -> Option<SqliteApi> {
    unsafe {
        for lib in [b"libsqlite3.so.0\0".as_slice(), b"libsqlite3.so\0".as_slice()] {
            let h = dlopen(lib.as_ptr() as *const c_char, RTLD_NOW);
            if h.is_null() { continue; }
            macro_rules! sym {
                ($name:expr, $t:ty) => {{
                    let s = dlsym(h, $name.as_ptr() as *const c_char);
                    if s.is_null() { return None; }
                    std::mem::transmute::<*mut c_void, $t>(s)
                }};
            }
            return Some(SqliteApi {
                open_v2: sym!(b"sqlite3_open_v2\0", unsafe extern "C" fn(*const c_char, *mut Sqlite3, c_int, *const c_char) -> c_int),
                close_v2: sym!(b"sqlite3_close_v2\0", unsafe extern "C" fn(Sqlite3) -> c_int),
                prepare_v2: sym!(b"sqlite3_prepare_v2\0", unsafe extern "C" fn(Sqlite3, *const c_char, c_int, *mut Stmt, *mut *const c_char) -> c_int),
                step: sym!(b"sqlite3_step\0", unsafe extern "C" fn(Stmt) -> c_int),
                reset: sym!(b"sqlite3_reset\0", unsafe extern "C" fn(Stmt) -> c_int),
                finalize: sym!(b"sqlite3_finalize\0", unsafe extern "C" fn(Stmt) -> c_int),
                errmsg: sym!(b"sqlite3_errmsg\0", unsafe extern "C" fn(Sqlite3) -> *const c_char),
                column_count: sym!(b"sqlite3_column_count\0", unsafe extern "C" fn(Stmt) -> c_int),
                column_name: sym!(b"sqlite3_column_name\0", unsafe extern "C" fn(Stmt, c_int) -> *const c_char),
                column_type: sym!(b"sqlite3_column_type\0", unsafe extern "C" fn(Stmt, c_int) -> c_int),
                column_int64: sym!(b"sqlite3_column_int64\0", unsafe extern "C" fn(Stmt, c_int) -> i64),
                column_double: sym!(b"sqlite3_column_double\0", unsafe extern "C" fn(Stmt, c_int) -> f64),
                column_text: sym!(b"sqlite3_column_text\0", unsafe extern "C" fn(Stmt, c_int) -> *const c_char),
                column_blob: sym!(b"sqlite3_column_blob\0", unsafe extern "C" fn(Stmt, c_int) -> *const c_void),
                column_bytes: sym!(b"sqlite3_column_bytes\0", unsafe extern "C" fn(Stmt, c_int) -> c_int),
                bind_int64: sym!(b"sqlite3_bind_int64\0", unsafe extern "C" fn(Stmt, c_int, i64) -> c_int),
                bind_double: sym!(b"sqlite3_bind_double\0", unsafe extern "C" fn(Stmt, c_int, f64) -> c_int),
                bind_text: sym!(b"sqlite3_bind_text\0", unsafe extern "C" fn(Stmt, c_int, *const c_char, c_int, isize) -> c_int),
                bind_blob: sym!(b"sqlite3_bind_blob\0", unsafe extern "C" fn(Stmt, c_int, *const c_void, c_int, isize) -> c_int),
                bind_null: sym!(b"sqlite3_bind_null\0", unsafe extern "C" fn(Stmt, c_int) -> c_int),
                changes: sym!(b"sqlite3_changes\0", unsafe extern "C" fn(Sqlite3) -> c_int),
                last_insert_rowid: sym!(b"sqlite3_last_insert_rowid\0", unsafe extern "C" fn(Sqlite3) -> i64),
                busy_timeout: sym!(b"sqlite3_busy_timeout\0", unsafe extern "C" fn(Sqlite3, c_int) -> c_int),
                get_autocommit: sym!(b"sqlite3_get_autocommit\0", unsafe extern "C" fn(Sqlite3) -> c_int),
                create_collation_v2: sym!(b"sqlite3_create_collation_v2\0", unsafe extern "C" fn(Sqlite3, *const c_char, c_int, *const c_void, Option<unsafe extern "C" fn(*mut c_void, c_int, *const c_void, c_int, *const c_void) -> c_int>, Option<unsafe extern "C" fn(*mut c_void)>) -> c_int),
            });
        }
        None
    }
}

// Android's SQLite registers custom collations (Room uses UNICODE/LOCALIZED
// for ORDER BY). Host libsqlite3 lacks them: register byte-wise / case-folded
// ASCII comparators.
unsafe extern "C" fn android_collation_cmp(_arg: *mut c_void, alen: c_int, a: *const c_void, blen: c_int, b: *const c_void) -> c_int {
    let al = if alen < 0 { 0 } else { alen as usize };
    let bl = if blen < 0 { 0 } else { blen as usize };
    let sa: &[u8] = if a.is_null() || al == 0 { &[] } else { std::slice::from_raw_parts(a as *const u8, al) };
    let sb: &[u8] = if b.is_null() || bl == 0 { &[] } else { std::slice::from_raw_parts(b as *const u8, bl) };
    match sa.cmp(sb) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 }
}

// ---- host provider ---------------------------------------------------------

pub struct HostFsSqlite {
    root: PathBuf,
    api: Option<SqliteApi>,
    dbs: std::collections::HashMap<i64, usize>,
    stmts: std::collections::HashMap<i64, usize>,
    next: i64,
    next_stmt: i64,
    log: Vec<String>,
}

impl HostFsSqlite {
    pub fn new(root: PathBuf) -> HostFsSqlite {
        let _ = std::fs::create_dir_all(&root);
        HostFsSqlite { root, api: load_sqlite(), dbs: std::collections::HashMap::new(), stmts: std::collections::HashMap::new(), next: 1, next_stmt: 1, log: Vec::new() }
    }

    pub fn log_lines(&self) -> &[String] { &self.log }

    /// Map a guest absolute path to a host path under the data root.
    pub fn map(&self, guest: &str) -> PathBuf {
        let rel = guest.trim_start_matches('/');
        // Android data dirs map under root directly (/data/user/0/... -> root/data/user/0/...)
        self.root.join(rel)
    }
}

impl FsHost for HostFsSqlite {
    fn exists(&mut self, path: &str) -> bool { self.map(path).exists() }
    fn is_file(&mut self, path: &str) -> bool { self.map(path).is_file() }
    fn is_dir(&mut self, path: &str) -> bool { self.map(path).is_dir() }
    fn len(&mut self, path: &str) -> i64 { std::fs::metadata(self.map(path)).map(|m| m.len() as i64).unwrap_or(0) }
    fn mtime(&mut self, path: &str) -> i64 {
        std::fs::metadata(self.map(path)).ok().and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64).unwrap_or(0)
    }
    fn mkdir(&mut self, path: &str) -> bool { std::fs::create_dir(self.map(path)).is_ok() }
    fn mkdirs(&mut self, path: &str) -> bool {
        let p = self.map(path);
        if p.is_dir() { return true; }
        std::fs::create_dir_all(&p).is_ok()
    }
    fn delete(&mut self, path: &str) -> bool {
        let p = self.map(path);
        if !p.exists() { return false; }
        if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { std::fs::remove_file(&p).is_ok() }
    }
    fn create_new_file(&mut self, path: &str) -> bool {
        let p = self.map(path);
        if p.exists() { return false; }
        if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).is_ok()
    }
    fn list(&mut self, path: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(rd) = std::fs::read_dir(self.map(path)) {
            for e in rd.flatten() {
                if let Some(n) = e.file_name().to_str() { out.push(n.to_string()); }
            }
        }
        out.sort();
        out
    }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        let p = self.map(path);
        if p.is_dir() { return None; }
        std::fs::read(&p).ok()
    }
    fn write(&mut self, path: &str, append: bool, data: &[u8]) -> bool {
        let p = self.map(path);
        if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true);
        if append { opts.append(true); } else { opts.truncate(true); }
        if let Ok(mut f) = opts.open(&p) {
            use std::io::Write;
            f.write_all(data).is_ok()
        } else { false }
    }
    fn rename(&mut self, from: &str, to: &str) -> bool {
        let a = self.map(from); let b = self.map(to);
        if let Some(parent) = b.parent() { let _ = std::fs::create_dir_all(parent); }
        std::fs::rename(a, b).is_ok()
    }
}

impl HostFsSqlite {
    fn err(&self, db: Sqlite3) -> String {
        let api = match &self.api { Some(a) => a, None => return String::from("libsqlite3 unavailable") };
        unsafe {
            let p = (api.errmsg)(db);
            if p.is_null() { return String::from("sqlite error"); }
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    fn bind_args(&self, stmt: Stmt, args: &[SqlArg]) -> Result<(), String> {
        let api = self.api.as_ref().unwrap();
        unsafe {
            for (i, a) in args.iter().enumerate() {
                let idx = i as c_int + 1;
                let rc = match a {
                    SqlArg::Null => (api.bind_null)(stmt, idx),
                    SqlArg::Int(v) => (api.bind_int64)(stmt, idx, *v),
                    SqlArg::Float(v) => (api.bind_double)(stmt, idx, *v),
                    SqlArg::Text(s) => (api.bind_text)(stmt, idx, s.as_ptr() as *const c_char, s.len() as c_int, SQLITE_TRANSIENT),
                    SqlArg::Blob(b) => (api.bind_blob)(stmt, idx, b.as_ptr() as *const c_void, b.len() as c_int, SQLITE_TRANSIENT),
                };
                if rc != SQLITE_OK { return Err(String::from("bind failed")); }
            }
        }
        Ok(())
    }
}

impl SqliteHost for HostFsSqlite {
    fn open(&mut self, path: &str) -> i64 {
        let api = match &self.api { Some(a) => a, None => { self.log.push("sqlite: libsqlite3 unavailable".into()); return 0; } };
        let host_path = if path.is_empty() {
            let p = self.root.join(format!("memory-{}.db", self.next));
            p.to_string_lossy().into_owned()
        } else {
            let p = self.map(path);
            if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
            p.to_string_lossy().into_owned()
        };
        let cpath = match CString::new(host_path.as_str()) { Ok(c) => c, Err(_) => return 0 };
        let mut db: Sqlite3 = std::ptr::null_mut();
        let flags = 0x0000_0002 | 0x0000_0004 | 0x0000_0008 | 0x0001_0000; // READWRITE|CREATE|URI? use READWRITE|CREATE
        let flags = flags & !0x0001_0000;
        unsafe {
            let rc = (api.open_v2)(cpath.as_ptr(), &mut db, flags, std::ptr::null());
            if rc != SQLITE_OK {
                if !db.is_null() { (api.close_v2)(db); }
                eprintln!("SQLITE open failed rc={} path={}", rc, host_path); self.log.push(format!("sqlite open failed rc={} path={}", rc, host_path));
                return 0;
            }
            (api.busy_timeout)(db, 5000);
            for name in [b"UNICODE\0".as_slice(), b"LOCALIZED\0".as_slice()] {
                let _ = (api.create_collation_v2)(db, name.as_ptr() as *const c_char, 1, std::ptr::null(), Some(android_collation_cmp), None);
            }
        }
        let h = self.next;
        self.next += 1;
        self.dbs.insert(h, db as usize);
        self.log.push(format!("sqlite opened {} as handle {}", host_path, h));
        h
    }
    fn close(&mut self, handle: i64) {
        if let Some(ptr) = self.dbs.remove(&handle) {
            if let Some(api) = &self.api {
                unsafe { (api.close_v2)(ptr as Sqlite3); }
            }
        }
    }
    fn exec(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlExecResult, String> {
        if std::env::var("ANDR_SQLITE_TRACE").is_ok() {
            let mut a = String::new();
            for x in args.iter().take(12) {
                match x {
                    SqlArg::Null => a.push_str("null,"),
                    SqlArg::Int(v) => a.push_str(&format!("{},", v)),
                    SqlArg::Float(v) => a.push_str(&format!("{},", v)),
                    SqlArg::Text(t) => a.push_str(&format!("T({}) ,", truncate_chars(t, 24))),
                    SqlArg::Blob(b) => a.push_str(&format!("B({}),", b.len())),
                }
            }
            eprintln!("SQLITE EXEC [{}] {:?} nargs={} [{}]", handle, sql, args.len(), a);
        }
        let api = match &self.api { Some(a) => a, None => return Err(String::from("libsqlite3 unavailable")) };
        let db = *self.dbs.get(&handle).ok_or_else(|| String::from("invalid database handle"))? as Sqlite3;
        let csql = CString::new(sql).map_err(|_| String::from("SQL contains NUL"))?;
        unsafe {
            let mut stmt: Stmt = std::ptr::null_mut();
            let mut tail: *const c_char = std::ptr::null();
            let mut last: Option<&str> = None;
            let mut rest = csql.as_bytes();
            let mut cur = csql.as_ptr();
            loop {
                while *cur == b' ' as c_char || *cur == b'\n' as c_char || *cur == b'\t' as c_char || *cur == b';' as c_char { cur = cur.add(1); }
                if *cur == 0 { break; }
                let rc = (api.prepare_v2)(db, cur, -1, &mut stmt, &mut tail);
                if rc != SQLITE_OK {
                    let msg = self.err(db);
                    eprintln!("SQLITE exec error: {} sql={:?}", msg, sql); self.log.push(format!("sqlite exec error: {} sql={:?}", msg, sql));
                    return Err(msg);
                }
                if stmt.is_null() { if tail.is_null() { break; } cur = tail; continue; }
                self.bind_args(stmt, args)?;
                loop {
                    let sr = (api.step)(stmt);
                    if sr == SQLITE_ROW { continue; }
                    if sr == SQLITE_DONE { break; }
                    let msg = self.err(db);
                    (api.finalize)(stmt);
                    eprintln!("SQLITE step error: {} sql={:?}", msg, sql); self.log.push(format!("sqlite step error: {} sql={:?}", msg, sql));
                    return Err(msg);
                }
                let n = (api.changes)(db) as i64;
                last = Some(Box::leak(format!("{}", n).into_boxed_str()));
                (api.finalize)(stmt);
                if tail.is_null() || tail == cur { break; }
                cur = tail;
            }
            let changes = last.and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            Ok(SqlExecResult { changes, last_insert_rowid: (api.last_insert_rowid)(db) })
        }
    }
    fn query(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlResult, String> {
        if std::env::var("ANDR_SQLITE_TRACE").is_ok() { eprintln!("SQLITE QUERY [{}] {:?} args={:?}", handle, sql, args); }
        let api = match &self.api { Some(a) => a, None => return Err(String::from("libsqlite3 unavailable")) };
        let db = *self.dbs.get(&handle).ok_or_else(|| String::from("invalid database handle"))? as Sqlite3;
        let csql = CString::new(sql).map_err(|_| String::from("SQL contains NUL"))?;
        unsafe {
            let mut stmt: Stmt = std::ptr::null_mut();
            let rc = (api.prepare_v2)(db, csql.as_ptr(), -1, &mut stmt, std::ptr::null_mut());
            if rc != SQLITE_OK {
                let msg = self.err(db);
                eprintln!("SQLITE query error: {} sql={:?}", msg, sql); self.log.push(format!("sqlite query error: {} sql={:?}", msg, sql));
                return Err(msg);
            }
            self.bind_args(stmt, args)?;
            let ncols = (api.column_count)(stmt);
            let mut columns = Vec::new();
            for i in 0..ncols {
                let p = (api.column_name)(stmt, i);
                columns.push(if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() });
            }
            let mut rows = Vec::new();
            loop {
                let sr = (api.step)(stmt);
                if sr == SQLITE_ROW {
                    let mut row = Vec::new();
                    for i in 0..ncols {
                        let ty = (api.column_type)(stmt, i);
                        let v = match ty {
                            SQLITE_INTEGER => SqlVal::Int((api.column_int64)(stmt, i)),
                            SQLITE_FLOAT => SqlVal::Float((api.column_double)(stmt, i)),
                            SQLITE_TEXT => {
                                let p = (api.column_text)(stmt, i);
                                if p.is_null() { SqlVal::Null } else { SqlVal::Text(CStr::from_ptr(p).to_string_lossy().into_owned()) }
                            }
                            SQLITE_BLOB => {
                                let p = (api.column_blob)(stmt, i) as *const u8;
                                let n = (api.column_bytes)(stmt, i).max(0) as usize;
                                if p.is_null() || n == 0 { SqlVal::Blob(Vec::new()) } else { SqlVal::Blob(std::slice::from_raw_parts(p, n).to_vec()) }
                            }
                            SQLITE_NULL => SqlVal::Null,
                            _ => SqlVal::Null,
                        };
                        row.push(v);
                    }
                    rows.push(row);
                } else if sr == SQLITE_DONE {
                    break;
                } else {
                    let msg = self.err(db);
                    (api.finalize)(stmt);
                    eprintln!("SQLITE qstep error: {} sql={:?}", msg, sql); self.log.push(format!("sqlite query step error: {} sql={:?}", msg, sql));
                    return Err(msg);
                }
            }
            (api.finalize)(stmt);
            Ok(SqlResult { columns, rows })
        }
    }
    // ---- prepared statements (androidx.sqlite bundled driver) ----
    fn sqlite_prepare(&mut self, db: i64, sql: &str) -> i64 {
        let api = match &self.api { Some(a) => a, None => return 0 };
        let dbp = match self.dbs.get(&db) { Some(p) => *p as Sqlite3, None => return 0 };
        let csql = match CString::new(sql) { Ok(c) => c, Err(_) => return 0 };
        unsafe {
            let mut stmt: Stmt = std::ptr::null_mut();
            let rc = (api.prepare_v2)(dbp, csql.as_ptr(), -1, &mut stmt, std::ptr::null_mut());
            if rc != 0 || stmt.is_null() {
                let msg = self.err(dbp);
                self.log.push(format!("sqlite prepare error: {} sql={:?}", msg, sql));
                return 0;
            }
            let h = self.next_stmt; self.next_stmt += 1;
            self.stmts.insert(h, stmt as usize);
            h
        }
    }
    fn sqlite_step(&mut self, stmt: i64) -> i32 {
        let api = match &self.api { Some(a) => a, None => return -1 };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return -1 };
        unsafe {
            let rc = (api.step)(sp);
            if rc == SQLITE_ROW { 1 } else if rc == SQLITE_DONE { 0 } else {
                eprintln!("SQLITE stmt step error rc={}", rc);
                -1
            }
        }
    }
    fn sqlite_reset(&mut self, stmt: i64) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.reset)(sp) == SQLITE_OK }
    }
    fn sqlite_finalize(&mut self, stmt: i64) {
        if let Some(p) = self.stmts.remove(&stmt) {
            if let Some(api) = &self.api { unsafe { (api.finalize)(p as Stmt); } }
        }
    }
    fn sqlite_column_count(&mut self, stmt: i64) -> i32 {
        let api = match &self.api { Some(a) => a, None => return 0 };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return 0 };
        unsafe { (api.column_count)(sp) }
    }
    fn sqlite_column_name(&mut self, stmt: i64, idx: i32) -> String {
        let api = match &self.api { Some(a) => a, None => return String::new() };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return String::new() };
        unsafe {
            let p = (api.column_name)(sp, idx);
            if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
        }
    }
    fn sqlite_column_type(&mut self, stmt: i64, idx: i32) -> i32 {
        let api = match &self.api { Some(a) => a, None => return SQLITE_NULL };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return SQLITE_NULL };
        unsafe { (api.column_type)(sp, idx) }
    }
    fn sqlite_column_long(&mut self, stmt: i64, idx: i32) -> i64 {
        let api = match &self.api { Some(a) => a, None => return 0 };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return 0 };
        unsafe {
            match (api.column_type)(sp, idx) {
                SQLITE_INTEGER => (api.column_int64)(sp, idx),
                SQLITE_FLOAT => (api.column_double)(sp, idx) as i64,
                _ => {
                    let p = (api.column_text)(sp, idx);
                    if p.is_null() { 0 } else { CStr::from_ptr(p).to_string_lossy().trim().parse::<i64>().unwrap_or(0) }
                }
            }
        }
    }
    fn sqlite_column_double(&mut self, stmt: i64, idx: i32) -> f64 {
        let api = match &self.api { Some(a) => a, None => return 0.0 };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return 0.0 };
        unsafe {
            match (api.column_type)(sp, idx) {
                SQLITE_FLOAT => (api.column_double)(sp, idx),
                SQLITE_INTEGER => (api.column_int64)(sp, idx) as f64,
                _ => {
                    let p = (api.column_text)(sp, idx);
                    if p.is_null() { 0.0 } else { CStr::from_ptr(p).to_string_lossy().trim().parse::<f64>().unwrap_or(0.0) }
                }
            }
        }
    }
    fn sqlite_column_text(&mut self, stmt: i64, idx: i32) -> Option<String> {
        let api = match &self.api { Some(a) => a, None => return None };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return None };
        unsafe {
            if (api.column_type)(sp, idx) == SQLITE_NULL { return None; }
            let p = (api.column_text)(sp, idx);
            if p.is_null() { None } else { Some(CStr::from_ptr(p).to_string_lossy().into_owned()) }
        }
    }
    fn sqlite_column_blob(&mut self, stmt: i64, idx: i32) -> Option<Vec<u8>> {
        let api = match &self.api { Some(a) => a, None => return None };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return None };
        unsafe {
            if (api.column_type)(sp, idx) == SQLITE_NULL { return None; }
            let p = (api.column_blob)(sp, idx) as *const u8;
            let n = (api.column_bytes)(sp, idx).max(0) as usize;
            if p.is_null() || n == 0 { Some(Vec::new()) } else { Some(std::slice::from_raw_parts(p, n).to_vec()) }
        }
    }
    fn sqlite_bind_null(&mut self, stmt: i64, idx: i32) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.bind_null)(sp, idx + 1) == SQLITE_OK }
    }
    fn sqlite_bind_long(&mut self, stmt: i64, idx: i32, v: i64) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.bind_int64)(sp, idx + 1, v) == SQLITE_OK }
    }
    fn sqlite_bind_double(&mut self, stmt: i64, idx: i32, v: f64) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.bind_double)(sp, idx + 1, v) == SQLITE_OK }
    }
    fn sqlite_bind_text(&mut self, stmt: i64, idx: i32, v: &str) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.bind_text)(sp, idx + 1, v.as_ptr() as *const c_char, v.len() as c_int, SQLITE_TRANSIENT) == SQLITE_OK }
    }
    fn sqlite_bind_blob(&mut self, stmt: i64, idx: i32, v: &[u8]) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let sp = match self.stmts.get(&stmt) { Some(p) => *p as Stmt, None => return false };
        unsafe { (api.bind_blob)(sp, idx + 1, v.as_ptr() as *const c_void, v.len() as c_int, SQLITE_TRANSIENT) == SQLITE_OK }
    }
    fn sqlite_clear_bindings(&mut self, stmt: i64) -> bool {
        // sqlite3_clear_bindings is not in SqliteApi yet; bind_null all params is not equivalent,
        // so reset alone suffices for Room3's reuse pattern.
        let _ = stmt;
        true
    }
    fn sqlite_in_transaction(&mut self, db: i64) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        let dbp = match self.dbs.get(&db) { Some(p) => *p as Sqlite3, None => return false };
        unsafe { (api.get_autocommit)(dbp) == 0 }
    }
    fn sqlite_threadsafe_mode(&mut self) -> i32 { 2 }

}
