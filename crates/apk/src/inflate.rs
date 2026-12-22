//! Minimal DEFLATE (RFC 1951) decoder for ZIP entries, pure Rust.
//! Supports stored (method 0) and deflate (method 8) members as used by APKs.

use alloc::vec;
use alloc::vec::Vec;

pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bitbuf: u64,
    bitcnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self { BitReader { data, pos: 0, bitbuf: 0, bitcnt: 0 } }
    fn need(&mut self, n: u32) -> Result<(), &'static str> {
        while self.bitcnt < n {
            if self.pos >= self.data.len() { return Err("eof"); }
            self.bitbuf |= (self.data[self.pos] as u64) << self.bitcnt;
            self.pos += 1;
            self.bitcnt += 8;
        }
        Ok(())
    }
    fn bits(&mut self, n: u32) -> Result<u32, &'static str> {
        if n == 0 { return Ok(0); }
        self.need(n)?;
        let v = (self.bitbuf & ((1u64 << n) - 1)) as u32;
        self.bitbuf >>= n;
        self.bitcnt -= n;
        Ok(v)
    }
    fn align(&mut self) {
        let drop = self.bitcnt % 8;
        self.bitbuf >>= drop;
        self.bitcnt -= drop;
    }
    fn byte(&mut self) -> Result<u8, &'static str> {
        self.need(8)?;
        let v = (self.bitbuf & 0xff) as u8;
        self.bitbuf >>= 8;
        self.bitcnt -= 8;
        Ok(v)
    }
    fn u16le(&mut self) -> Result<u16, &'static str> {
        let lo = self.byte()? as u16; let hi = self.byte()? as u16;
        Ok(lo | (hi << 8))
    }
}

struct Huff {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

fn build_huff(lengths: &[u8]) -> Result<Huff, &'static str> {
    let mut counts = [0u16; 16];
    for &l in lengths {
        if l as usize >= 16 { return Err("bad code length"); }
        if l != 0 { counts[l as usize] += 1; }
    }
    let mut offs = [0u16; 16];
    let mut total = 0u16;
    for bits in 1..16 {
        offs[bits] = total;
        total = total.wrapping_add(counts[bits]);
    }
    if total == 0 { return Err("empty huffman"); }
    let mut symbols = vec![0u16; total as usize];
    let mut offs2 = offs;
    for (sym, &l) in lengths.iter().enumerate() {
        if l != 0 {
            let idx = offs2[l as usize] as usize;
            if idx >= symbols.len() { return Err("huff overflow"); }
            symbols[idx] = sym as u16;
            offs2[l as usize] += 1;
        }
    }
    Ok(Huff { counts, symbols })
}

fn decode_symbol(br: &mut BitReader, h: &Huff) -> Result<u16, &'static str> {
    let mut code: i32 = 0;
    let mut first: i32 = 0;
    let mut index: i32 = 0;
    for len in 1..16 {
        code |= br.bits(1)? as i32;
        let count = h.counts[len] as i32;
        if code - count < first {
            let i = (index + (code - first)) as usize;
            return h.symbols.get(i).copied().ok_or("huff idx");
        }
        index += count;
        first = (first + count) << 1;
        code <<= 1;
    }
    Err("bad huff code")
}

const LEN_BASE: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
const LEN_EXTRA: [u8; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
const DIST_BASE: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
const DIST_EXTRA: [u8; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];

pub fn inflate(src: &[u8], expected: usize) -> Result<Vec<u8>, &'static str> {
    let mut br = BitReader::new(src);
    let mut out: Vec<u8> = Vec::with_capacity(expected.min(1 << 20));
    loop {
        let bfinal = br.bits(1)?;
        let btype = br.bits(2)?;
        match btype {
            0 => {
                br.align();
                let len = br.u16le()?;
                let nlen = br.u16le()?;
                if len != !nlen { return Err("stored len mismatch"); }
                for _ in 0..len { out.push(br.byte()?); }
            }
            1 | 2 => {
                let (lit, dist) = if btype == 1 {
                    let mut ll = [0u8; 288];
                    for i in 0..144 { ll[i] = 8; }
                    for i in 144..256 { ll[i] = 9; }
                    for i in 256..280 { ll[i] = 7; }
                    for i in 280..288 { ll[i] = 8; }
                    let dl = [5u8; 32];
                    (build_huff(&ll)?, build_huff(&dl)?)
                } else {
                    let hlit = br.bits(5)? as usize + 257;
                    let hdist = br.bits(5)? as usize + 1;
                    let hclen = br.bits(4)? as usize + 4;
                    if hlit > 286 || hdist > 30 { return Err("bad counts"); }
                    let order = [16u8, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                    let mut clen = [0u8; 19];
                    for i in 0..hclen { clen[order[i] as usize] = br.bits(3)? as u8; }
                    let ch = build_huff(&clen)?;
                    let mut lens: Vec<u8> = Vec::with_capacity(hlit + hdist);
                    while lens.len() < hlit + hdist {
                        let sym = decode_symbol(&mut br, &ch)?;
                        match sym {
                            0..=15 => lens.push(sym as u8),
                            16 => {
                                if lens.is_empty() { return Err("repeat empty"); }
                                let prev = *lens.last().unwrap();
                                let n = 3 + br.bits(2)? as usize;
                                for _ in 0..n { lens.push(prev); }
                            }
                            17 => {
                                let n = 3 + br.bits(3)? as usize;
                                for _ in 0..n { lens.push(0); }
                            }
                            18 => {
                                let n = 11 + br.bits(7)? as usize;
                                for _ in 0..n { lens.push(0); }
                            }
                            _ => return Err("bad code len sym"),
                        }
                    }
                    if lens.len() < hlit + hdist { return Err("lens short"); }
                    let ll = build_huff(&lens[..hlit])?;
                    let dl = build_huff(&lens[hlit..hlit + hdist])?;
                    (ll, dl)
                };
                loop {
                    let sym = decode_symbol(&mut br, &lit)?;
                    if sym < 256 {
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else {
                        let li = (sym - 257) as usize;
                        if li >= 29 { return Err("bad len sym"); }
                        let len = LEN_BASE[li] as usize + br.bits(LEN_EXTRA[li] as u32)? as usize;
                        let ds = decode_symbol(&mut br, &dist)? as usize;
                        if ds >= 30 { return Err("bad dist sym"); }
                        let dist = DIST_BASE[ds] as usize + br.bits(DIST_EXTRA[ds] as u32)? as usize;
                        if dist == 0 || dist > out.len() { return Err("dist out of range"); }
                        let start = out.len() - dist;
                        for i in 0..len {
                            let b = out[start + i];
                            out.push(b);
                        }
                    }
                    if out.len() > (1 << 30) { return Err("output too big"); }
                }
            }
            _ => return Err("bad block type"),
        }
        if bfinal != 0 { break; }
    }
    Ok(out)
}
