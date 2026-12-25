//! Host-side JAR signature verification for `apkrun`.
//!
//! Uses OpenSSL's PKCS#7 verifier (loaded via `dlopen`) to check the detached
//! signature block (META-INF/*.RSA/*.DSA/*.EC) over the `.SF` signature file,
//! and extracts the signer certificate chain (DER) from the PKCS#7 structure.
//! This is exactly what `java.util.jar.JarFile` does to detect tampering and
//! report `JarEntry.getCodeSigners()`.

use std::ffi::{c_char, c_int, c_void};

const RTLD_NOW: c_int = 2;

extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

struct CryptoApi {
    bio_new_mem_buf: unsafe extern "C" fn(*const c_void, c_int) -> *mut c_void,
    bio_new_file: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void,
    bio_free: unsafe extern "C" fn(*mut c_void) -> c_int,
    d2i_pkcs7_bio: unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void,
    pkcs7_free: unsafe extern "C" fn(*mut c_void),
    pkcs7_verify: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, *mut c_void, c_int) -> c_int,
    pkcs7_get0_signers: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> *mut c_void,
    openssl_sk_num: unsafe extern "C" fn(*const c_void) -> c_int,
    openssl_sk_value: unsafe extern "C" fn(*const c_void, c_int) -> *mut c_void,
    openssl_sk_free: unsafe extern "C" fn(*mut c_void),
    i2d_x509: unsafe extern "C" fn(*mut c_void, *mut *mut u8) -> c_int,
}

fn load_crypto() -> Option<CryptoApi> {
    unsafe {
        let mut lib = std::ptr::null_mut();
        for name in [b"libcrypto.so.3\0".as_slice(), b"libcrypto.so\0".as_slice()] {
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
        Some(CryptoApi {
            bio_new_mem_buf: sym!(b"BIO_new_mem_buf\0", unsafe extern "C" fn(*const c_void, c_int) -> *mut c_void),
            bio_new_file: sym!(b"BIO_new_file\0", unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void),
            bio_free: sym!(b"BIO_free\0", unsafe extern "C" fn(*mut c_void) -> c_int),
            d2i_pkcs7_bio: sym!(b"d2i_PKCS7_bio\0", unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void),
            pkcs7_free: sym!(b"PKCS7_free\0", unsafe extern "C" fn(*mut c_void)),
            pkcs7_verify: sym!(b"PKCS7_verify\0", unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, *mut c_void, c_int) -> c_int),
            pkcs7_get0_signers: sym!(b"PKCS7_get0_signers\0", unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> *mut c_void),
            openssl_sk_num: sym!(b"OPENSSL_sk_num\0", unsafe extern "C" fn(*const c_void) -> c_int),
            openssl_sk_value: sym!(b"OPENSSL_sk_value\0", unsafe extern "C" fn(*const c_void, c_int) -> *mut c_void),
            openssl_sk_free: sym!(b"OPENSSL_sk_free\0", unsafe extern "C" fn(*mut c_void)),
            i2d_x509: sym!(b"i2d_X509\0", unsafe extern "C" fn(*mut c_void, *mut *mut u8) -> c_int),
        })
    }
}

/// Verify a PKCS#7 signed-data block `sig_der` over detached content `sf_data`.
/// Returns the DER encodings of the signer certificate(s) on success.
pub fn verify_pkcs7(sig_der: &[u8], sf_data: &[u8]) -> Option<Vec<Vec<u8>>> {
    let api = load_crypto()?;
    unsafe {
        // PKCS7_NOVERIFY = 0x20, PKCS7_BINARY = 0x80 (pkcs7.h)
        const NOVERIFY: c_int = 0x20;
        const BINARY: c_int = 0x80;
        let sig_bio = (api.bio_new_mem_buf)(sig_der.as_ptr() as *const c_void, sig_der.len() as c_int);
        if sig_bio.is_null() { return None; }
        let mut p7: *mut c_void = std::ptr::null_mut();
        let p7r = (api.d2i_pkcs7_bio)(sig_bio, &mut p7);
        (api.bio_free)(sig_bio);
        if p7r.is_null() || p7.is_null() { return None; }
        let data_bio = (api.bio_new_mem_buf)(sf_data.as_ptr() as *const c_void, sf_data.len() as c_int);
        if data_bio.is_null() { (api.pkcs7_free)(p7); return None; }
        let rc = (api.pkcs7_verify)(p7, std::ptr::null_mut(), std::ptr::null_mut(), data_bio, std::ptr::null_mut(), NOVERIFY | BINARY);
        (api.bio_free)(data_bio);
        let out: Option<Vec<Vec<u8>>> = if rc == 1 {
            let signers = (api.pkcs7_get0_signers)(p7, std::ptr::null_mut(), 0);
            if signers.is_null() { None } else {
                let n = (api.openssl_sk_num)(signers);
                let mut certs = Vec::new();
                for i in 0..n {
                    let x = (api.openssl_sk_value)(signers, i);
                    if x.is_null() { continue; }
                    let mut buf: *mut u8 = std::ptr::null_mut();
                    let len = (api.i2d_x509)(x, &mut buf);
                    if len > 0 && !buf.is_null() {
                        certs.push(std::slice::from_raw_parts(buf, len as usize).to_vec());
                    }
                }
                (api.openssl_sk_free)(signers);
                Some(certs)
            }
        } else { None };
        (api.pkcs7_free)(p7);
        out
    }
}
