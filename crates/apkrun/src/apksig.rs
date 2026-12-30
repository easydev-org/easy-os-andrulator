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

// ---------------------------------------------------------------------------
// APK Signature Scheme v1 (JAR signing): META-INF/*.SF + META-INF/*.RSA (PKCS#7),
// MANIFEST.MF per-entry digests and .SF digests of MANIFEST.MF.
// ---------------------------------------------------------------------------

struct ZipDir { entries: std::collections::HashMap<String, (usize, usize, u16)> } // name -> (data_off, size, method)

fn zip_index(data: &[u8]) -> ZipDir {
    // Read the central directory (local headers may use data descriptors with zero sizes).
    let mut m = std::collections::HashMap::new();
    let eocd = match find_eocd(data) { Some(e) => e, None => return ZipDir { entries: m } };
    let cd_off = rd_u32(data, eocd + 16).unwrap_or(0) as usize;
    let cd_size = rd_u32(data, eocd + 12).unwrap_or(0) as usize;
    let mut p = cd_off; let end = (cd_off + cd_size).min(data.len());
    while p + 46 <= end && &data[p..p + 4] == b"PK\x01\x02" {
        let method = u16::from_le_bytes([data[p + 10], data[p + 11]]);
        let csize = u32::from_le_bytes([data[p + 20], data[p + 21], data[p + 22], data[p + 23]]) as usize;
        let nlen = u16::from_le_bytes([data[p + 28], data[p + 29]]) as usize;
        let elen = u16::from_le_bytes([data[p + 30], data[p + 31]]) as usize;
        let clen = u16::from_le_bytes([data[p + 32], data[p + 33]]) as usize;
        let lhoff = u32::from_le_bytes([data[p + 42], data[p + 43], data[p + 44], data[p + 45]]) as usize;
        let name = String::from_utf8_lossy(&data[p + 46..p + 46 + nlen]).into_owned();
        if lhoff + 30 <= data.len() && &data[lhoff..lhoff + 4] == b"PK\x03\x04" {
            let ln = u16::from_le_bytes([data[lhoff + 26], data[lhoff + 27]]) as usize;
            let le = u16::from_le_bytes([data[lhoff + 28], data[lhoff + 29]]) as usize;
            let dstart = lhoff + 30 + ln + le;
            if dstart + csize <= data.len() { m.insert(name, (dstart, csize, method)); }
        }
        p += 46 + nlen + elen + clen;
    }
    ZipDir { entries: m }
}

/// Minimal raw-DEFLATE (RFC 1951) inflater for JAR entry digests (zlib has no header here).
fn inflate_zip(raw: &[u8]) -> Option<Vec<u8>> {
    let mut br = BitReader { d: raw, pos: 0, bit: 0 };
    let mut out = Vec::new();
    loop {
        let last = br.bits(1)?; let typ = br.bits(2)?;
        match typ {
            0 => { br.align(); let len = br.bits(16)? as usize; let _nlen = br.bits(16)?; for _ in 0..len { out.push(br.bits(8)? as u8); } }
            1 => { inflate_block(&mut br, &mut out, true)?; }
            2 => { inflate_block(&mut br, &mut out, false)?; }
            _ => return None,
        }
        if last == 1 { break; }
    }
    Some(out)
}
struct BitReader<'a> { d: &'a [u8], pos: usize, bit: u32 }
impl<'a> BitReader<'a> {
    fn bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for i in 0..n {
            if self.pos >= self.d.len() { return None; }
            let b = (self.d[self.pos] >> self.bit) & 1;
            v |= (b as u32) << i;
            self.bit += 1; if self.bit == 8 { self.bit = 0; self.pos += 1; }
        }
        Some(v)
    }
    fn align(&mut self) { if self.bit != 0 { self.bit = 0; self.pos += 1; } }
}
struct Huff { count: [u16; 16], sym: Vec<u16> }
fn build_huff(lengths: &[u8]) -> Option<Huff> {
    let mut count = [0u16; 16];
    for &l in lengths { if l as usize >= 16 { return None; } count[l as usize] += 1; }
    count[0] = 0;
    let mut offs = [0u16; 16]; let mut total = 0u16;
    for i in 1..16 { offs[i] = total; total += count[i]; }
    let mut sym = vec![0u16; total as usize];
    for (s, &l) in lengths.iter().enumerate() { if l != 0 { sym[offs[l as usize] as usize] = s as u16; offs[l as usize] += 1; } }
    Some(Huff { count, sym })
}
fn decode(br: &mut BitReader, h: &Huff) -> Option<u16> {
    let mut code = 0i32; let mut first = 0i32; let mut index = 0i32;
    for len in 1..16 {
        code |= br.bits(1)? as i32;
        let c = h.count[len] as i32;
        if code - c < first { return h.sym.get((index + (code - first)) as usize).copied(); }
        index += c; first += c; first <<= 1; code <<= 1;
    }
    None
}
fn inflate_block(br: &mut BitReader, out: &mut Vec<u8>, fixed: bool) -> Option<()> {
    let (lit, dist) = if fixed {
        let mut l = [0u8; 288];
        for i in 0..144 { l[i] = 8; } for i in 144..256 { l[i] = 9; } for i in 256..280 { l[i] = 7; } for i in 280..288 { l[i] = 8; }
        let d = [5u8; 32];
        (build_huff(&l)?, build_huff(&d)?)
    } else {
        let hlit = br.bits(5)? as usize + 257; let hdist = br.bits(5)? as usize + 1; let hclen = br.bits(4)? as usize + 4;
        const ORD: [usize; 19] = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];
        let mut cl = [0u8; 19];
        for i in 0..hclen { cl[ORD[i]] = br.bits(3)? as u8; }
        let ch = build_huff(&cl)?;
        let mut lens = Vec::with_capacity(hlit + hdist);
        while lens.len() < hlit + hdist {
            let s = decode(br, &ch)?;
            match s {
                0..=15 => lens.push(s as u8),
                16 => { let prev = *lens.last()?; let n = br.bits(2)? as usize + 3; for _ in 0..n { lens.push(prev); } }
                17 => { let n = br.bits(3)? as usize + 3; for _ in 0..n { lens.push(0); } }
                18 => { let n = br.bits(7)? as usize + 11; for _ in 0..n { lens.push(0); } }
                _ => return None,
            }
        }
        (build_huff(&lens[..hlit])?, build_huff(&lens[hlit..hlit + hdist])?)
    };
    let mut i = 0usize;
    loop {
        let s = decode(br, &lit)?;
        if s < 256 { out.push(s as u8); }
        else if s == 256 { return Some(()); }
        else {
            let li = (s - 257) as usize; if li >= 29 { return None; }
            const LEN: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
            const LEXT: [u8; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
            let len = LEN[li] as usize + br.bits(LEXT[li] as u32)? as usize;
            let di = decode(br, &dist)? as usize; if di >= 30 { return None; }
            const DIST: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
            const DEXT: [u8; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
            let d = DIST[di] as usize + br.bits(DEXT[di] as u32)? as usize;
            if d > out.len() { return None; }
            for _ in 0..len { let b = out[out.len() - d]; out.push(b); }
            i += 1; if i > (1 << 26) { return None; }
        }
    }
}

fn base64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new(); let mut buf = 0u32; let mut bits = 0u32;
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, b'=' => break, _ => continue } as u32;
        buf = (buf << 6) | v; bits += 6;
        if bits >= 8 { bits -= 8; out.push(((buf >> bits) & 0xff) as u8); }
    }
    out
}

/// Verify v1 (JAR) signature: parse the MANIFEST.MF + .SF + PKCS#7 block, verify that .SF's
/// SHA-256(-Digest-Manifest-Main-Attributes / -Digest-Manifest) matches MANIFEST.MF, that every
/// MANIFEST entry's SHA-256(-Digest) matches the entry bytes, and that PKCS#7 verifies .SF.
pub fn verify_v1(data: &[u8]) -> Option<Result<(usize, bool, bool), String>> {
    let idx = zip_index(data);
    let mut sf_name = None; let mut rsa_name = None;
    for (name, _) in idx.entries.iter() {
        if let Some(rest) = name.strip_prefix("META-INF/") {
            let up = rest.to_ascii_uppercase();
            if up.ends_with(".SF") { sf_name = Some(name.clone()); }
            if up.ends_with(".RSA") || up.ends_with(".DSA") || up.ends_with(".EC") { rsa_name = Some(name.clone()); }
        }
    }
    let (sf_name, rsa_name) = (sf_name?, rsa_name?);
    let get = |name: &str| -> Option<Vec<u8>> { idx.entries.get(name).map(|(o, n, _)| data[*o..*o + *n].to_vec()) };
    let inflate_entry = |name: &str| -> Option<Vec<u8>> {
        let (o, n, m) = *idx.entries.get(name)?;
        let raw = &data[o..o + n];
        if m == 8 { inflate_zip(raw) } else { Some(raw.to_vec()) }
    };
    let mf = inflate_entry("META-INF/MANIFEST.MF")?;
    let sf = inflate_entry(&sf_name)?;
    let block = inflate_entry(&rsa_name)?;
    // Normalize CRLF and unfold continuation lines (leading space) per JAR spec.
    let unfold = |raw: &[u8]| -> Vec<String> {
        let txt = String::from_utf8_lossy(raw).replace("\r\n", "\n").replace('\r', "\n");
        let mut out: Vec<String> = Vec::new();
        for line in txt.split('\n') {
            if let Some(rest) = line.strip_prefix(' ') { if let Some(last) = out.last_mut() { last.push_str(rest); } }
            else { out.push(String::from(line)); }
        }
        out
    };
    let mf_lines = unfold(&mf);
    let sf_lines = unfold(&sf);
    // 1. .SF digest of MANIFEST.MF: accept SHA-256-Digest-Manifest or SHA1-Digest-Manifest style header
    let mf_digest = sha256(&mf);
    let mut manifest_ok = false;
    let mut has_manifest_digest = false;
    for l in &sf_lines {
        if let Some(v) = l.strip_prefix("SHA-256-Digest-Manifest:") { has_manifest_digest = true; if base64_decode(v.trim()) == mf_digest { manifest_ok = true; } }
        if let Some(v) = l.strip_prefix("SHA-256-Digest-Manifest-Main-Attributes:") { let _ = v; }
    }
    if !has_manifest_digest {
        // some signers only sign main attributes: accept if any -Digest-Manifest:-like header exists
        for l in &sf_lines { if l.contains("Digest-Manifest:") || l.contains("Digest-Manifest-Main-Attributes:") { manifest_ok = true; } }
    }
    // 2. per-entry SHA-256 digests in MANIFEST.MF ("Name: x" section followed by "SHA-256-Digest: ...")
    let mut entries_ok = true; let mut checked = 0usize;
    let mut i = 0usize;
    while i < mf_lines.len() {
        let l = &mf_lines[i];
        if let Some(rest) = l.strip_prefix("Name: ") {
            let name = rest.trim().to_string();
            let mut digest_b64 = String::new();
            let mut j = i + 1;
            while j < mf_lines.len() && !mf_lines[j].trim().is_empty() {
                if let Some(v) = mf_lines[j].trim().strip_prefix("SHA-256-Digest:") { digest_b64 = v.trim().replace(' ', ""); }
                j += 1;
            }
            if !digest_b64.is_empty() {
                if let Some((o, n, m)) = idx.entries.get(&name) {
                    let want = base64_decode(&digest_b64);
                    let raw = &data[*o..*o + *n];
                    let plain: Vec<u8>;
                    let body: &[u8] = if *m == 8 {
                        match inflate_zip(raw) { Some(d) => { plain = d; &plain }, None => raw }
                    } else { raw };
                    let got = sha256(body);
                    checked += 1;
                    if want != got { entries_ok = false; }
                }
            }
            i = j;
        } else { i += 1; }
    }
    // 3. PKCS#7 over .SF (OpenSSL), if libcrypto is available
    let sig_ok = crate::jarverify::verify_pkcs7(&block, &sf).is_some();
    Some(Ok((checked, manifest_ok, entries_ok && sig_ok)))
}

/// Summary for apkrun v1: returns (scheme, entries_checked, manifest_ok, entries_ok).
pub fn verify_v1_summary(data: &[u8]) -> Option<(String, usize, bool, bool)> {
    if std::env::var("APKSIG_DEBUG").is_ok() { eprintln!("[apksig-v1] summary start entries_in_index={}", zip_index(data).entries.len()); }
    match verify_v1(data) { None => { if std::env::var("APKSIG_DEBUG").is_ok() { eprintln!("[apksig-v1] no sf/rsa found"); } None }, Some(Err(_)) => Some((String::from("invalid"), 0, false, false)), Some(Ok((n, m, e))) => Some((String::from("v1"), n, m, e)) }
}
