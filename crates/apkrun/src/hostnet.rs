//! Host-side TCP + TLS provider for `apkrun` (`java.net.Socket` /
//! `javax.net.ssl.SSLSocket`).
//!
//! TCP uses `std::net::TcpStream`; TLS uses the host's OpenSSL (`libssl.so.3`)
//! loaded through `dlopen` so there is no link-time dependency.

use std::ffi::{c_char, c_int, c_long, c_void, CStr, CString};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::os::unix::io::AsRawFd;
use std::time::Duration;

use andrulator::vm::NetHost;

const RTLD_NOW: c_int = 2;

extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

type SslCtx = *mut c_void;
type Ssl = *mut c_void;

struct SslApi {
    tls_client_method: unsafe extern "C" fn() -> *const c_void,
    ctx_new: unsafe extern "C" fn(*const c_void) -> SslCtx,
    ctx_free: unsafe extern "C" fn(SslCtx),
    ssl_new: unsafe extern "C" fn(SslCtx) -> Ssl,
    ssl_free: unsafe extern "C" fn(Ssl),
    ssl_set_fd: unsafe extern "C" fn(Ssl, c_int) -> c_int,
    ssl_connect: unsafe extern "C" fn(Ssl) -> c_int,
    ssl_read: unsafe extern "C" fn(Ssl, *mut c_void, c_int) -> c_int,
    ssl_write: unsafe extern "C" fn(Ssl, *const c_void, c_int) -> c_int,
    ssl_shutdown: unsafe extern "C" fn(Ssl) -> c_int,
    ssl_get_version: unsafe extern "C" fn(Ssl) -> *const c_char,
    ssl_get_current_cipher: unsafe extern "C" fn(Ssl) -> *const c_void,
    ssl_cipher_get_name: unsafe extern "C" fn(*const c_void) -> *const c_char,
    ssl_get_peer_certificate: unsafe extern "C" fn(Ssl) -> *mut c_void,
    ssl_ctrl: unsafe extern "C" fn(Ssl, c_int, c_long, *mut c_void) -> c_long,
    ssl_set1_host: unsafe extern "C" fn(Ssl, *const c_char) -> c_int,
    ctx_set_default_verify_paths: unsafe extern "C" fn(SslCtx) -> c_int,
    ssl_ctx_set_verify: unsafe extern "C" fn(SslCtx, c_int, *const c_void),
    x509_free: unsafe extern "C" fn(*mut c_void),
    i2d_x509: unsafe extern "C" fn(*mut c_void, *mut *mut u8) -> c_int,
    openssl_init: Option<unsafe extern "C" fn()>,
}

fn load_ssl() -> Option<SslApi> {
    unsafe {
        let mut lib = std::ptr::null_mut();
        for name in [b"libssl.so.3\0".as_slice(), b"libssl.so\0".as_slice()] {
            lib = dlopen(name.as_ptr() as *const c_char, RTLD_NOW);
            if !lib.is_null() { break; }
        }
        if lib.is_null() { return None; }
        macro_rules! sym {
            ($name:expr, $t:ty) => {{
                let s = dlsym(lib, $name.as_ptr() as *const c_char);
                if s.is_null() { return None; }
                std::mem::transmute::<*mut c_void, $t>(s)
            }};
        }
        let opt = |name: &[u8]| -> Option<*mut c_void> {
            let s = dlsym(lib, name.as_ptr() as *const c_char);
            if s.is_null() { None } else { Some(s) }
        };
        let init = opt(b"OPENSSL_init_ssl\0").map(|s| std::mem::transmute::<*mut c_void, unsafe extern "C" fn()>(s));
        Some(SslApi {
            tls_client_method: sym!(b"TLS_client_method\0", unsafe extern "C" fn() -> *const c_void),
            ctx_new: sym!(b"SSL_CTX_new\0", unsafe extern "C" fn(*const c_void) -> SslCtx),
            ctx_free: sym!(b"SSL_CTX_free\0", unsafe extern "C" fn(SslCtx)),
            ssl_new: sym!(b"SSL_new\0", unsafe extern "C" fn(SslCtx) -> Ssl),
            ssl_free: sym!(b"SSL_free\0", unsafe extern "C" fn(Ssl)),
            ssl_set_fd: sym!(b"SSL_set_fd\0", unsafe extern "C" fn(Ssl, c_int) -> c_int),
            ssl_connect: sym!(b"SSL_connect\0", unsafe extern "C" fn(Ssl) -> c_int),
            ssl_read: sym!(b"SSL_read\0", unsafe extern "C" fn(Ssl, *mut c_void, c_int) -> c_int),
            ssl_write: sym!(b"SSL_write\0", unsafe extern "C" fn(Ssl, *const c_void, c_int) -> c_int),
            ssl_shutdown: sym!(b"SSL_shutdown\0", unsafe extern "C" fn(Ssl) -> c_int),
            ssl_get_version: sym!(b"SSL_get_version\0", unsafe extern "C" fn(Ssl) -> *const c_char),
            ssl_get_current_cipher: sym!(b"SSL_get_current_cipher\0", unsafe extern "C" fn(Ssl) -> *const c_void),
            ssl_cipher_get_name: sym!(b"SSL_CIPHER_get_name\0", unsafe extern "C" fn(*const c_void) -> *const c_char),
            ssl_get_peer_certificate: sym!(b"SSL_get1_peer_certificate\0", unsafe extern "C" fn(Ssl) -> *mut c_void),
            ssl_ctrl: sym!(b"SSL_ctrl\0", unsafe extern "C" fn(Ssl, c_int, c_long, *mut c_void) -> c_long),
            ssl_set1_host: opt(b"SSL_set1_host\0").map(|s| std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Ssl, *const c_char) -> c_int>(s)).unwrap_or({
                unsafe extern "C" fn no_set1_host(_s: Ssl, _h: *const c_char) -> c_int { 0 }
                no_set1_host
            }),
            ctx_set_default_verify_paths: sym!(b"SSL_CTX_set_default_verify_paths\0", unsafe extern "C" fn(SslCtx) -> c_int),
            ssl_ctx_set_verify: sym!(b"SSL_CTX_set_verify\0", unsafe extern "C" fn(SslCtx, c_int, *const c_void)),
            x509_free: sym!(b"X509_free\0", unsafe extern "C" fn(*mut c_void)),
            i2d_x509: sym!(b"i2d_X509\0", unsafe extern "C" fn(*mut c_void, *mut *mut u8) -> c_int),
            openssl_init: init,
        })
    }
}

enum Stream {
    Tcp(TcpStream),
    Tls { tcp: TcpStream, ctx: SslCtx, ssl: Ssl },
}

pub struct HostNet {
    api: Option<SslApi>,
    conns: std::collections::HashMap<i64, Stream>,
    next: i64,
    last_error: String,
}

fn net_trace() -> bool { std::env::var("ANDR_NET_TRACE").is_ok() }

impl HostNet {
    pub fn new() -> HostNet {
        let api = load_ssl();
        if let Some(a) = &api {
            if let Some(init) = a.openssl_init {
                unsafe { init(); }
            }
        }
        HostNet { api, conns: std::collections::HashMap::new(), next: 1, last_error: String::new() }
    }
    pub fn last_error(&self) -> &str { &self.last_error }
    fn read_impl(&mut self, handle: i64, buf: &mut [u8]) -> i32 {
        let api = match &self.api { Some(a) => a, None => return -1 };
        match self.conns.get_mut(&handle) {
            Some(Stream::Tcp(s)) => match s.read(buf) {
                Ok(0) => 0,
                Ok(n) => n as i32,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => -2,
                Err(_) => -1,
            },
            Some(Stream::Tls { ssl, .. }) => {
                let n = unsafe { (api.ssl_read)(*ssl, buf.as_mut_ptr() as *mut c_void, buf.len() as c_int) };
                if n > 0 { n } else if n == 0 { 0 } else { -1 }
            }
            None => -1,
        }
    }
}

impl NetHost for HostNet {
    fn connect(&mut self, host: &str, port: i32, timeout_ms: i32) -> i64 {
        let timeout = if timeout_ms > 0 { Duration::from_millis(timeout_ms as u64) } else { Duration::from_secs(20) };
        let addrs: Vec<SocketAddr> = match (host, port as u16).to_socket_addrs() {
            Ok(it) => it.collect(),
            Err(e) => { if net_trace() { eprintln!("NET resolve {}: {}", host, e); } self.last_error = format!("resolve {}: {}", host, e); return -3; }
        };
        if net_trace() { eprintln!("NET connect {}:{} addrs={:?}", host, port, addrs); }
        let mut last_err = String::new();
        for addr in addrs {
            match TcpStream::connect_timeout(&addr, timeout) {
                Ok(s) => {
                    let _ = s.set_nodelay(true);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
                    let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
                    let h = self.next; self.next += 1;
                    if net_trace() { eprintln!("NET connected {}:{} handle={}", host, port, h); }
                    self.conns.insert(h, Stream::Tcp(s));
                    return h;
                }
                Err(e) => { if net_trace() { eprintln!("NET connect err {}: {}", addr, e); } last_err = e.to_string(); }
            }
        }
        self.last_error = format!("connect {}:{}: {}", host, port, last_err);
        if last_err.contains("timed out") { -2 } else { -1 }
    }
    fn read(&mut self, handle: i64, buf: &mut [u8]) -> i32 {
        if self.api.is_none() { return -1; }
        let r = self.read_impl(handle, buf);
        if net_trace() { eprintln!("NET read handle={} max={} -> {}", handle, buf.len(), r); if r > 0 { eprintln!("NET read-data {:?}", String::from_utf8_lossy(&buf[..r.min(200) as usize])); } }
        return r;
    }
    fn write(&mut self, handle: i64, data: &[u8]) -> i32 {
        let api = match &self.api { Some(a) => a, None => return -1 };
        if net_trace() { eprintln!("NET write handle={} len={} data={:?}", handle, data.len(), String::from_utf8_lossy(&data[..data.len().min(200)])); }
        match self.conns.get_mut(&handle) {
            Some(Stream::Tcp(s)) => match s.write(data) {
                Ok(n) => n as i32,
                Err(_) => -1,
            },
            Some(Stream::Tls { ssl, .. }) => {
                let n = unsafe { (api.ssl_write)(*ssl, data.as_ptr() as *const c_void, data.len() as c_int) };
                if n > 0 { n } else { -1 }
            }
            None => -1,
        }
    }
    fn close(&mut self, handle: i64) {
        if let Some(Stream::Tls { ctx, ssl, .. }) = self.conns.remove(&handle) {
            if let Some(a) = &self.api {
                unsafe { (a.ssl_shutdown)(ssl); (a.ssl_free)(ssl); (a.ctx_free)(ctx); }
            }
        }
    }
    fn resolve(&mut self, host: &str) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        if let Ok(addrs) = (host, 0u16).to_socket_addrs() {
            for a in addrs {
                match a.ip() {
                    std::net::IpAddr::V4(v4) => out.push(v4.octets().to_vec()),
                    std::net::IpAddr::V6(v6) => out.push(v6.octets().to_vec()),
                }
            }
        }
        out
    }
    fn tls_start(&mut self, handle: i64, host: &str) -> bool {
        let api = match &self.api { Some(a) => a, None => return false };
        if net_trace() { eprintln!("NET tls_start handle={} host={}", handle, host); }
        let tcp = match self.conns.remove(&handle) {
            Some(Stream::Tcp(s)) => s,
            Some(other) => { self.conns.insert(handle, other); return false; }
            None => return false,
        };
        let fd = tcp.as_raw_fd();
        unsafe {
            let method = (api.tls_client_method)();
            let ctx = (api.ctx_new)(method);
            if ctx.is_null() { self.conns.insert(handle, Stream::Tcp(tcp)); return false; }
            (api.ctx_set_default_verify_paths)(ctx);
            let ssl = (api.ssl_new)(ctx);
            if ssl.is_null() { (api.ctx_free)(ctx); self.conns.insert(handle, Stream::Tcp(tcp)); return false; }
            (api.ssl_set_fd)(ssl, fd);
            if let Ok(ch) = CString::new(host) {
                // SSL_CTRL_SET_TLSEXT_HOSTNAME = 55, TLSEXT_NAMETYPE_host_name = 0
                let name = (api.ssl_set1_host)(ssl, ch.as_ptr());
                let _ = name;
                let _ = (api.ssl_ctrl)(ssl, 55, 0, ch.as_ptr() as *mut c_void);
            }
            let rc = (api.ssl_connect)(ssl);
            if rc != 1 {
                (api.ssl_free)(ssl);
                (api.ctx_free)(ctx);
                self.conns.insert(handle, Stream::Tcp(tcp));
                return false;
            }
            self.conns.insert(handle, Stream::Tls { tcp, ctx, ssl });
            true
        }
    }
    fn jar_verify(&mut self, sig_der: &[u8], sf_data: &[u8]) -> Option<Vec<Vec<u8>>> {
        crate::jarverify::verify_pkcs7(sig_der, sf_data)
    }
    fn tls_info(&mut self, handle: i64) -> Option<(String, String, Vec<Vec<u8>>)> {
        let api = self.api.as_ref()?;
        let ssl = match self.conns.get(&handle) {
            Some(Stream::Tls { ssl, .. }) => *ssl,
            _ => return None,
        };
        unsafe {
            let ver = (api.ssl_get_version)(ssl);
            let proto = if ver.is_null() { String::new() } else { CStr::from_ptr(ver).to_string_lossy().into_owned() };
            let cipher = (api.ssl_get_current_cipher)(ssl);
            let cname = if cipher.is_null() { String::new() } else {
                let n = (api.ssl_cipher_get_name)(cipher);
                if n.is_null() { String::new() } else { CStr::from_ptr(n).to_string_lossy().into_owned() }
            };
            let mut certs = Vec::new();
            let x = (api.ssl_get_peer_certificate)(ssl);
            if !x.is_null() {
                let mut out: *mut u8 = std::ptr::null_mut();
                let len = (api.i2d_x509)(x, &mut out);
                if len > 0 && !out.is_null() {
                    certs.push(std::slice::from_raw_parts(out, len as usize).to_vec());
                }
                (api.x509_free)(x);
            }
            Some((proto, cname, certs))
        }
    }
}
