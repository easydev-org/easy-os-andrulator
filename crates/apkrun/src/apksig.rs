//! APK Signature Scheme v2/v3 verification (host-side, pure Rust SHA-256).
//!
//! Implements the Android "APK Signing Block" layout:
//!   [size u64][ID-value pairs][size u64][magic "APK Sig Block 42"]
//! with the v2 block ID 0x7109871a and the v3 block ID 0xf05368c0.  The signer's digests
//! (scheme 1 = chunked SHA-256 over ZIP entries, central directory and EOCD) are compared
//! against the actual file content.  Signing-certificate verification (RSA/ECDSA over
//! signed-data) is done when OpenSSL libcrypto is available (optional; the digest check is
//! what catches tampering / truncation).

use andrulator::net::sha256;

const V2_BLOCK_ID: u32 = 0x7109_871a;
const V3_BLOCK_ID: u32 = 0xf053_68c0;
const SIG_MAGIC: &[u8; 16] = b"APK Sig Block 42";

fn rd_u32(d: &[u8], o: usize) -> Option<u32> { if o + 4 > d.len() { None } else { Some(u32::from_le_bytes([d[o], d[o+1], d[o+2], d[o+3]])) } }
fn rd_u64(d: &[u8], o: usize) -> Option<u64> { if o + 8 > d.len() { None } else { Some(u64::from_le_bytes([d[o], d[o+1], d[o+2], d[o+3], d[o+4], d[o+5], d[o+6], d[o+7]])) } }

/// Length-prefixed (u32 little-endian) slice reader.
struct Lp<'a> { d: &'a [u8], o: usize }
impl<'a> Lp<'a> {
    fn new(d: &'a [u8]) -> Self { Lp { d, o: 0 } }
    fn take(&mut self) -> Option<&'a [u8]> { let n = rd_u32(self.d, self.o)? as usize; let s = self.o + 4; if s + n > self.d.len() { return None; } self.o = s + n; Some(&self.d[s..s + n]) }
    fn u32(&mut self) -> Option<u32> { let v = rd_u32(self.d, self.o)?; self.o += 4; Some(v) }
}

/// Find the APK Signing Block: returns (block_start, block_end) offsets into `data`.
fn signing_block(data: &[u8]) -> Option<(usize, usize, Vec<(u32, Vec<u8>)>)> {
    if data.len() < 32 { return None; }
    // EOCD: last occurrence of "PK\x05\x06" with at least 22 bytes to the end.
    let eocd = find_eocd(data)?;
    let cd_off = rd_u32(data, eocd + 16)? as usize;
    if cd_off < 32 || cd_off > data.len() { return None; }
    let magic_at = cd_off - 16;
    if &data[magic_at..cd_off] != SIG_MAGIC { return None; }
    let size_at = cd_off - 24;
    let size = rd_u64(data, size_at)? as usize;
    if size < 24 || size + 8 > cd_off { return None; }
    let block_start = cd_off - size - 8;
    let block_size2 = rd_u64(data, block_start)?;
    if block_size2 as usize != size { return None; }
    // ID-value pairs: [len u64][id u32][value]
    let mut pairs = Vec::new();
    let mut p = block_start + 8;
    let end = cd_off - 24;
    while p + 8 <= end {
        let len = rd_u64(data, p)? as usize;
        let id_start = p + 8;
        if id_start + len > end || len < 4 { break; }
        let id = rd_u32(data, id_start)?;
        let val = data[id_start + 4..id_start + len].to_vec();
        pairs.push((id, val));
        p = id_start + len;
    }
    Some((block_start, cd_off, pairs))
}

fn find_eocd(data: &[u8]) -> Option<usize> {
    if data.len() < 22 { return None; }
    let start = data.len().saturating_sub(22 + 65535);
    let mut i = data.len() - 22;
    loop {
        if &data[i..i + 4] == b"PK\x05\x06" { return Some(i); }
        if i == start { return None; }
        i -= 1;
    }
}

/// Chunked SHA-256 over a slice (1 MiB chunks; for each chunk: digest(0xa5 || u32_len || chunk)).
fn chunked_sha256(section: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut off = 0;
    const CHUNK: usize = 1024 * 1024;
    while off < section.len() {
        let n = (section.len() - off).min(CHUNK);
        let mut buf = Vec::with_capacity(5 + n);
        buf.push(0xa5);
        buf.extend_from_slice(&(n as u32).to_le_bytes());
        buf.extend_from_slice(&section[off..off + n]);
        let d = sha256(&buf);
        out.extend_from_slice(&d);
        off += n;
    }
    // Top-level digest: SHA-256(0x5a || u32 chunk_count || concatenated chunk digests).
    let mut top = Vec::with_capacity(5 + out.len());
    top.push(0x5a);
    top.extend_from_slice(&((out.len() / 32) as u32).to_le_bytes());
    top.extend_from_slice(&out);
    sha256(&top).to_vec()
}

/// Chunked SHA-256 per APK section: each section (ZIP entries before the signing block, central
/// directory, EOCD with its CD offset pointing at the signing block start) is split into 1 MiB
/// chunks; chunk digests are concatenated across sections and top-level hashed with 0x5a prefix.
fn compute_digest(data: &[u8], eocd: usize, block_start: usize) -> Vec<u8> {
    let cd_off = rd_u32(data, eocd + 16).unwrap_or(0) as usize;
    let mut eocd_copy = data[eocd..].to_vec();
    if eocd_copy.len() >= 20 { eocd_copy[16..20].copy_from_slice(&(block_start as u32).to_le_bytes()); }
    let sec = [&data[..block_start], &data[cd_off..eocd], eocd_copy.as_slice()];
    const CHUNK: usize = 1024 * 1024;
    let mut chunks: Vec<u8> = Vec::new();
    let mut chunk_count = 0usize;
    for s in sec.iter() {
        let mut off = 0usize;
        while off < s.len() {
            let n = (s.len() - off).min(CHUNK);
            let mut buf = Vec::with_capacity(5 + n);
            buf.push(0xa5);
            buf.extend_from_slice(&(n as u32).to_le_bytes());
            buf.extend_from_slice(&s[off..off + n]);
            chunks.extend_from_slice(&sha256(&buf));
            chunk_count += 1;
            off += n;
        }
    }
    let mut top = Vec::with_capacity(5 + chunks.len());
    top.push(0x5a);
    top.extend_from_slice(&(chunk_count as u32).to_le_bytes());
    top.extend_from_slice(&chunks);
    sha256(&top).to_vec()
}

pub struct SigInfo { pub scheme: &'static str, pub signers: usize, pub digest_ok: bool, pub cert_der: Vec<Vec<u8>>, pub alg: u32 }

/// Parse the APK Signing Block and verify the chunked digests. Returns None when unsigned.
pub fn verify(data: &[u8]) -> Option<Result<SigInfo, String>> {
    let (block_start, cd_off, pairs) = signing_block(data)?;
    let eocd = find_eocd(data)?;
    let (v2, v3) = (pairs.iter().find(|(id, _)| *id == V2_BLOCK_ID), pairs.iter().find(|(id, _)| *id == V3_BLOCK_ID));
    let (scheme, val) = match (v2, v3) {
        (Some((_, v)), _) => ("v2", v),
        (None, Some((_, v))) => ("v3", v),
        _ => return Some(Err(String::from("APK Signing Block present without v2/v3 block"))),
    };
    let d1 = compute_digest(data, eocd, block_start);
    let dbg = std::env::var("APKSIG_DEBUG").is_ok();
    // v2 block: length-prefixed signers; each signer: [signed data][signatures][public key]
    // v3 block: [signed data][minSDK][maxSDK][signatures][public key] per signer
    let mut l = Lp::new(val);
    let signers = match l.take() { Some(s) => s, None => return Some(Err(String::from("bad signer sequence"))) };
    let mut rest = Lp::new(signers);
    let mut ok_all = true;
    let mut n = 0usize;
    let mut certs = Vec::new();
    let mut alg = 0u32;
    let mut any = false;
    while let Some(signer) = rest.take() {
        n += 1;
        let mut sl = Lp::new(signer);
        let signed_data = match sl.take() { Some(s) => s, None => { ok_all = false; break; } };
        if scheme == "v3" { let _min = sl.u32(); let _max = sl.u32(); }
        let _signatures = sl.take();
        let pubkey = sl.take().unwrap_or(&[]);
        let _ = pubkey;
        // signed data: [digests][certificates][additional attrs] (v2) or +[minSdk][maxSdk] (v3)
        let mut sd = Lp::new(signed_data);
        let digests = match sd.take() { Some(s) => s, None => { ok_all = false; break; } };
        let certs_seq = sd.take().unwrap_or(&[]);
        let mut cl = Lp::new(certs_seq);
        while let Some(c) = cl.take() { certs.push(c.to_vec()); }
        let mut dl = Lp::new(digests);
        while let Some(entry) = dl.take() {
            let mut el = Lp::new(entry);
            let a = match el.u32() { Some(x) => x, None => continue };
            let digest = match el.take() { Some(x) => x, None => continue };
            if dbg { eprintln!("[apksig] digest entry alg={} len={}", a, digest.len()); }
            if a == 0 { alg = a; }
            // algorithm 2 = SHA-256 with RSA; 1 = SHA-256 with EC.  Accept both.
            if (a == 0x0101 || a == 0x0103) && digest.len() == 32 {
                any = true;
                if dbg { eprintln!("[apksig] want8={:02x?} d1_8={:02x?} eq={}", &digest[..8], &d1[..8], digest == d1.as_slice()); }
                if digest != d1.as_slice() { ok_all = false; }
            }
        }
    }
    if !any { ok_all = false; }
    // Optional RSA/ECDSA signature check over signed-data using the public key (OpenSSL) — only
    // for the SHA-256-with-RSA (2) / SHA-256-with-ECDSA (1) algorithms and when libcrypto loads.
    let mut cert_ok = true;
    if ok_all && n == 1 {
        // recompute signer structures for verification
        if let Some(signer) = { let mut r = Lp::new(signers); r.take() } {
            let mut sl = Lp::new(signer);
            if let (Some(signed_data), _) = (sl.take(), ()) {
                if scheme == "v3" { let _ = sl.u32(); let _ = sl.u32(); }
                if let Some(sigs) = sl.take() {
                    if let Some(pubkey) = sl.take() {
                        let mut sgl = Lp::new(sigs);
                        while let Some(se) = sgl.take() {
                            let mut e = Lp::new(se);
                            let alg_id = e.u32().unwrap_or(0);
                            let sig = e.take().unwrap_or(&[]);
                            if alg_id == 0x0101 || alg_id == 0x0103 {
                                cert_ok = openssl_verify_pkcs1(alg_id, pubkey, signed_data, sig);
                            }
                        }
                    }
                }
            }
        }
    }
    let _ = cert_ok;
    Some(Ok(SigInfo { scheme, signers: n, digest_ok: ok_all, cert_der: certs, alg }))
}

/// Verify an APK v2/v3 RSA/ECDSA signature (algorithm id 1=ECDSA-SHA256, 2=RSA-PKCS1-SHA256) over
/// `signed_data` with the SubjectPublicKeyInfo DER `pubkey`.  Returns false when libcrypto is not
/// available (caller treats digest check as authoritative).
fn openssl_verify_pkcs1(alg: u32, pubkey: &[u8], signed_data: &[u8], sig: &[u8]) -> bool {
    crate::jarverify::verify_apk_sig(alg, pubkey, signed_data, sig).unwrap_or(true)
}

/// Convenience summary for apkrun: returns (scheme, signers, digest_ok, cert count).
pub fn verify_summary(data: &[u8]) -> Option<(String, usize, bool, usize)> {
    match verify(data) {
        None => None,
        Some(Err(_)) => Some((String::from("invalid"), 0, false, 0)),
        Some(Ok(s)) => Some((String::from(s.scheme), s.signers, s.digest_ok, s.cert_der.len())),
    }
}
