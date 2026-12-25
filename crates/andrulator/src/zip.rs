//! Minimal pure-Rust DEFLATE (RFC 1951) inflate/deflate and ZIP archive
//! reader used by the `java.util.zip` / `java.util.jar` builtins.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            if c & 1 != 0 { c = (c >> 1) ^ 0xEDB8_8320; } else { c >>= 1; }
        }
    }
    !c
}

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit: u32,
    nbits: u32,
}
impl<'a> BitReader<'a> {
    fn new(d: &'a [u8]) -> Self { BitReader { data: d, pos: 0, bit: 0, nbits: 0 } }
    fn bit(&mut self) -> Result<u32, String> {
        if self.nbits == 0 {
            if self.pos >= self.data.len() { return Err(String::from("unexpected end of deflate stream")); }
            self.bit = self.data[self.pos] as u32; self.pos += 1; self.nbits = 8;
        }
        let b = self.bit & 1; self.bit >>= 1; self.nbits -= 1;
        Ok(b)
    }
    fn bits(&mut self, n: u32) -> Result<u32, String> {
        let mut v = 0u32;
        for i in 0..n { v |= self.bit()? << i; }
        Ok(v)
    }
    fn align(&mut self) { self.bit = 0; self.nbits = 0; }
    fn byte(&mut self) -> Result<u8, String> {
        self.align();
        if self.pos >= self.data.len() { return Err(String::from("unexpected end of deflate stream")); }
        let b = self.data[self.pos]; self.pos += 1; Ok(b)
    }
    fn take(&mut self, n: usize) -> Result<Vec<u8>, String> {
        self.align();
        if self.pos + n > self.data.len() { return Err(String::from("unexpected end of deflate stream")); }
        let v = self.data[self.pos..self.pos+n].to_vec(); self.pos += n; Ok(v)
    }
}

struct Huff {
    // table: for lengths 1..=15, count of codes and sorted symbols
    counts: [u16; 16],
    symbols: Vec<u16>,
}
impl Huff {
    fn build(lengths: &[u8]) -> Result<Huff, String> {
        let mut counts = [0u16; 16];
        for &l in lengths { if l as usize > 15 { return Err(String::from("bad huffman length")); } counts[l as usize] += 1; }
        counts[0] = 0;
        let mut offsets = [0u16; 16];
        let mut total = 0u16;
        for i in 1..16 { offsets[i] = total; total += counts[i]; }
        let mut symbols = vec![0u16; total as usize];
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 { let o = offsets[l as usize] as usize; symbols[o] = sym as u16; offsets[l as usize] += 1; }
        }
        Ok(Huff { counts, symbols })
    }
    fn decode(&self, br: &mut BitReader) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= br.bit()? as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err(String::from("invalid huffman code"))
    }
}

pub fn inflate_raw(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut br = BitReader::new(data);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let last = br.bit()?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                let len = br.byte()? as u16 | ((br.byte()? as u16) << 8);
                let _nlen = br.byte()? as u16 | ((br.byte()? as u16) << 8);
                let bytes = br.take(len as usize)?;
                out.extend_from_slice(&bytes);
            }
            1 | 2 => {
                let (lit, dist) = if btype == 1 {
                    let mut ll = [0u8; 288];
                    for i in 0..144 { ll[i] = 8; }
                    for i in 144..256 { ll[i] = 9; }
                    for i in 256..280 { ll[i] = 7; }
                    for i in 280..288 { ll[i] = 8; }
                    let dl = [5u8; 32];
                    (Huff::build(&ll)?, Huff::build(&dl)?)
                } else {
                    let hlit = br.bits(5)? as usize + 257;
                    let hdist = br.bits(5)? as usize + 1;
                    let hclen = br.bits(4)? as usize + 4;
                    let order = [16usize,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];
                    let mut cl = [0u8; 19];
                    for i in 0..hclen { cl[order[i]] = br.bits(3)? as u8; }
                    let clh = Huff::build(&cl)?;
                    let mut lengths: Vec<u8> = Vec::with_capacity(hlit + hdist);
                    while lengths.len() < hlit + hdist {
                        let sym = clh.decode(&mut br)?;
                        match sym {
                            0..=15 => lengths.push(sym as u8),
                            16 => { let prev = *lengths.last().ok_or_else(|| String::from("bad repeat"))?; let n = br.bits(2)? as usize + 3; for _ in 0..n { lengths.push(prev); } }
                            17 => { let n = br.bits(3)? as usize + 3; for _ in 0..n { lengths.push(0); } }
                            18 => { let n = br.bits(7)? as usize + 11; for _ in 0..n { lengths.push(0); } }
                            _ => return Err(String::from("bad code length symbol")),
                        }
                    }
                    (Huff::build(&lengths[..hlit])?, Huff::build(&lengths[hlit..hlit+hdist])?)
                };
                const LEN_BASE: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
                const LEN_EXTRA: [u8; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
                const DIST_BASE: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
                const DIST_EXTRA: [u8; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
                loop {
                    let sym = lit.decode(&mut br)?;
                    if sym < 256 { out.push(sym as u8); }
                    else if sym == 256 { break; }
                    else {
                        let li = (sym - 257) as usize;
                        if li >= 29 { return Err(String::from("bad length code")); }
                        let len = LEN_BASE[li] as usize + br.bits(LEN_EXTRA[li] as u32)? as usize;
                        let dsym = dist.decode(&mut br)? as usize;
                        if dsym >= 30 { return Err(String::from("bad distance code")); }
                        let dist = DIST_BASE[dsym] as usize + br.bits(DIST_EXTRA[dsym] as u32)? as usize;
                        if dist == 0 || dist > out.len() { return Err(String::from("bad back-reference")); }
                        for _ in 0..len { let b = out[out.len() - dist]; out.push(b); }
                    }
                }
            }
            _ => return Err(String::from("invalid deflate block type")),
        }
        if last == 1 { break; }
    }
    Ok(out)
}

/// Encode data using uncompressed DEFLATE blocks (valid "stored" deflate).
pub fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 16);
    let mut pos = 0usize;
    loop {
        let end = (pos + 65535).min(data.len());
        let last = if end >= data.len() { 1u8 } else { 0u8 };
        out.push(last); // BFINAL + BTYPE=00
        let len = (end - pos) as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&data[pos..end]);
        pos = end;
        if pos >= data.len() { break; }
    }
    out
}

/// One entry of a ZIP archive (parsed from the central directory).
#[derive(Clone, Debug)]
pub struct ZipEntryInfo {
    pub name: String,
    pub method: u16,
    pub flags: u16,
    pub crc: u32,
    pub comp_size: usize,
    pub uncomp_size: usize,
    pub data_offset: usize,
    pub extra: Vec<u8>,
    pub comment: String,
    pub mod_time: u16,
    pub mod_date: u16,
}

pub struct ZipArchive {
    pub data: Vec<u8>,
    pub entries: Vec<ZipEntryInfo>,
}

impl ZipArchive {
    pub fn parse(data: Vec<u8>) -> Result<ZipArchive, String> {
        // Locate End of Central Directory record (scan backwards for PK\x05\x06).
        let n = data.len();
        if n < 22 { return Err(String::from("not a zip archive")); }
        let mut eocd = None;
        let min = n.saturating_sub(65557);
        let mut i = n - 22;
        loop {
            if data[i] == 0x50 && data[i+1] == 0x4b && data[i+2] == 0x05 && data[i+3] == 0x06 {
                eocd = Some(i); break;
            }
            if i == min { break; }
            i -= 1;
        }
        let e = eocd.ok_or_else(|| String::from("end of central directory not found"))?;
        let rd16 = |p: usize| -> u16 { data[p] as u16 | ((data[p+1] as u16) << 8) };
        let rd32 = |p: usize| -> u32 { data[p] as u32 | ((data[p+1] as u32) << 8) | ((data[p+2] as u32) << 16) | ((data[p+3] as u32) << 24) };
        let count = rd16(e + 10) as usize;
        let mut off = rd32(e + 16) as usize;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            if off + 46 > n || rd32(off) != 0x02014b50 { return Err(String::from("bad central directory entry")); }
            let flags = rd16(off + 8);
            let method = rd16(off + 10);
            let mod_time = rd16(off + 12);
            let mod_date = rd16(off + 14);
            let crc = rd32(off + 16);
            let comp_size = rd32(off + 20) as usize;
            let uncomp_size = rd32(off + 24) as usize;
            let name_len = rd16(off + 28) as usize;
            let extra_len = rd16(off + 30) as usize;
            let comment_len = rd16(off + 32) as usize;
            let local_off = rd32(off + 42) as usize;
            let name = String::from_utf8_lossy(&data[off + 46..off + 46 + name_len]).into_owned();
            let extra = data[off + 46 + name_len..off + 46 + name_len + extra_len].to_vec();
            let comment = String::from_utf8_lossy(&data[off + 46 + name_len + extra_len..off + 46 + name_len + extra_len + comment_len]).into_owned();
            // Local file header → data offset
            if local_off + 30 > n { return Err(String::from("bad local header")); }
            let lname_len = rd16(local_off + 26) as usize;
            let lextra_len = rd16(local_off + 28) as usize;
            let data_offset = local_off + 30 + lname_len + lextra_len;
            entries.push(ZipEntryInfo { name, method, flags, crc, comp_size, uncomp_size, data_offset, extra, comment, mod_time, mod_date });
            off += 46 + name_len + extra_len + comment_len;
        }
        Ok(ZipArchive { data, entries })
    }

    pub fn find(&self, name: &str) -> Option<&ZipEntryInfo> {
        self.entries.iter().find(|e| e.name == name)
    }

    pub fn read(&self, e: &ZipEntryInfo) -> Result<Vec<u8>, String> {
        let end = e.data_offset + e.comp_size;
        if end > self.data.len() { return Err(String::from("truncated zip entry")); }
        let raw = &self.data[e.data_offset..end];
        match e.method {
            0 => Ok(raw.to_vec()),
            8 => inflate_raw(raw),
            _ => Err(String::from("unsupported zip compression method")),
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }
}
