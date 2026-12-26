//! Pure-Rust PNG decoder (RFC 2083) for android.graphics.BitmapFactory.
//!
//! Supports non-interlaced PNGs with all standard color types (grayscale,
//! RGB, palette, grayscale+alpha, RGBA), bit depths 1/2/4/8/16, tRNS
//! transparency, and all five scanline filters. Uses the crate's own DEFLATE
//! decoder (zip::inflate_raw) so no external crates are required.

use alloc::vec;
use alloc::vec::Vec;

fn be32(d: &[u8], o: usize) -> u32 {
    if o + 4 > d.len() { return 0; }
    ((d[o] as u32) << 24) | ((d[o + 1] as u32) << 16) | ((d[o + 2] as u32) << 8) | (d[o + 3] as u32)
}
fn be16(d: &[u8], o: usize) -> u16 {
    if o + 2 > d.len() { return 0; }
    ((d[o] as u16) << 8) | (d[o + 1] as u16)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i32 + b as i32 - c as i32;
    let pa = (p - a as i32).abs();
    let pb = (p - b as i32).abs();
    let pc = (p - c as i32).abs();
    if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
}

pub struct PngImage {
    pub width: u32,
    pub height: u32,
    /// ARGB pixels (0xAARRGGBB), row-major, width*height.
    pub pixels: Vec<u32>,
}

/// Decode PNG bytes to ARGB pixels. Returns None on unsupported/corrupt data.
pub fn decode(data: &[u8]) -> Option<PngImage> {
    if data.len() < 33 { return None; }
    if &data[0..8] != b"\x89PNG\r\n\x1a\n" { return None; }
    let mut pos = 8usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 0u8;
    let mut color_type = 0u8;
    let mut interlace = 0u8;
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    while pos + 8 <= data.len() {
        let len = be32(data, pos) as usize;
        let typ = [data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]];
        let start = pos + 8;
        let end = match start.checked_add(len) { Some(e) => e, None => break };
        if end + 4 > data.len() { break; }
        match &typ {
            b"IHDR" => {
                if len < 13 { return None; }
                width = be32(data, start);
                height = be32(data, start + 4);
                bit_depth = data[start + 8];
                color_type = data[start + 9];
                interlace = data[start + 12];
            }
            b"PLTE" => {
                let n = len / 3;
                palette.reserve(n);
                for i in 0..n {
                    palette.push([data[start + i * 3], data[start + i * 3 + 1], data[start + i * 3 + 2], 0xff]);
                }
            }
            b"tRNS" => trns.extend_from_slice(&data[start..end]),
            b"IDAT" => idat.extend_from_slice(&data[start..end]),
            b"IEND" => break,
            _ => { }
        }
        pos = end + 4;
    }
    if width == 0 || height == 0 || width > 8192 || height > 8192 { return None; }
    if interlace != 0 { return None; }
    let channels: usize = match color_type {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    let depth: usize = match bit_depth {
        1 | 2 | 4 | 8 | 16 => bit_depth as usize,
        _ => return None,
    };
    if color_type == 3 && palette.is_empty() { return None; }
    if color_type == 0 && trns.len() >= 2 { /* grayscale tRNS */ } else if color_type == 0 { trns.clear(); }
    if color_type == 2 && trns.len() >= 6 { /* rgb tRNS */ } else if color_type == 2 { trns.clear(); }
    let trns_gray: Option<u32> = if color_type == 0 && trns.len() >= 2 { Some(be16(&trns, 0) as u32) } else { None };
    let trns_rgb: Option<(u32, u32, u32)> = if color_type == 2 && trns.len() >= 6 {
        Some((be16(&trns, 0) as u32, be16(&trns, 2) as u32, be16(&trns, 4) as u32))
    } else { None };
    for (i, p) in palette.iter_mut().enumerate() {
        if i < trns.len() { p[3] = trns[i]; }
    }
    // PNG IDAT is a zlib stream (2-byte header + DEFLATE + 4-byte Adler-32).
    // Strip the zlib header; the raw DEFLATE payload follows.
    if idat.len() < 3 { return None; }
    let cmf = idat[0];
    if (cmf & 0x0f) != 8 { return None; }
    let flg = idat[1];
    let mut zoff = 2usize;
    if (flg & 0x20) != 0 { zoff += 4; } // FDICT preset dictionary
    if zoff >= idat.len() { return None; }
    let raw = crate::zip::inflate_raw(&idat[zoff..]).ok()?;
    let bits_per_pixel = channels * depth;
    let stride = (width as usize * bits_per_pixel + 7) / 8;
    let bpp = if bits_per_pixel >= 8 { bits_per_pixel / 8 } else { 1 };
    let need = (stride + 1) * height as usize;
    if raw.len() < need { return None; }
    let mut prev = vec![0u8; stride];
    let mut cur = vec![0u8; stride];
    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height as usize);
    let mut off = 0usize;
    for _ in 0..height {
        let ftype = raw[off];
        off += 1;
        cur.copy_from_slice(&raw[off..off + stride]);
        off += stride;
        match ftype {
            0 => { }
            1 => {
                for i in 0..stride {
                    let a = if i >= bpp { cur[i - bpp] } else { 0 };
                    cur[i] = cur[i].wrapping_add(a);
                }
            }
            2 => { for i in 0..stride { cur[i] = cur[i].wrapping_add(prev[i]); } }
            3 => {
                for i in 0..stride {
                    let a = if i >= bpp { cur[i - bpp] as u16 } else { 0 };
                    let b = prev[i] as u16;
                    cur[i] = cur[i].wrapping_add(((a + b) / 2) as u8);
                }
            }
            4 => {
                for i in 0..stride {
                    let a = if i >= bpp { cur[i - bpp] } else { 0 };
                    let b = prev[i];
                    let c = if i >= bpp { prev[i - bpp] } else { 0 };
                    cur[i] = cur[i].wrapping_add(paeth(a, b, c));
                }
            }
            _ => return None,
        }
        rows.push(cur.clone());
        core::mem::swap(&mut prev, &mut cur);
    }
    let w = width as usize;
    let h = height as usize;
    let mut pixels = vec![0u32; w * h];
    let sample_max: u32 = if depth >= 8 { 0 } else { (1u32 << depth) - 1 };
    let scale = |v: u32| -> u32 {
        if depth == 8 { v & 0xff }
        else if depth == 16 { (v >> 8) & 0xff }
        else { ((v * 255) / sample_max.max(1)) & 0xff }
    };
    let get = |row: &[u8], x: usize, ch: usize| -> u32 {
        if depth == 8 {
            row.get(x * channels + ch).copied().unwrap_or(0) as u32
        } else if depth == 16 {
            let i = (x * channels + ch) * 2;
            ((row.get(i).copied().unwrap_or(0) as u32) << 8) | (row.get(i + 1).copied().unwrap_or(0) as u32)
        } else {
            // Sub-byte depths: single channel (grayscale or palette).
            let bit_index = x * depth;
            let byte = row.get(bit_index / 8).copied().unwrap_or(0) as u32;
            let shift = 8 - depth - (bit_index % 8);
            (byte >> shift) & ((1u32 << depth) - 1)
        }
    };
    for y in 0..h {
        let row = &rows[y];
        for x in 0..w {
            let (r, g, b, a): (u32, u32, u32, u32) = match color_type {
                0 => {
                    let v = get(row, x, 0);
                    let g8 = scale(v);
                    let af = match trns_gray { Some(t) if v == t => 0u32, _ => 255u32 };
                    (g8, g8, g8, af)
                }
                2 => {
                    let rv = get(row, x, 0); let gv = get(row, x, 1); let bv = get(row, x, 2);
                    let af = match trns_rgb { Some((tr, tg, tb)) if rv == tr && gv == tg && bv == tb => 0u32, _ => 255u32 };
                    (scale(rv), scale(gv), scale(bv), af)
                }
                3 => {
                    let idx = get(row, x, 0) as usize;
                    let p = palette.get(idx).copied().unwrap_or([0, 0, 0, 0xff]);
                    (p[0] as u32, p[1] as u32, p[2] as u32, p[3] as u32)
                }
                4 => {
                    let v = get(row, x, 0); let av = get(row, x, 1);
                    let g8 = scale(v);
                    (g8, g8, g8, scale(av))
                }
                _ => {
                    (scale(get(row, x, 0)), scale(get(row, x, 1)), scale(get(row, x, 2)), scale(get(row, x, 3)))
                }
            };
            pixels[y * w + x] = (a << 24) | (r << 16) | (g << 8) | b;
        }
    }
    Some(PngImage { width, height, pixels })
}

/// Read just the dimensions from a PNG header (for inJustDecodeBounds).
pub fn dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 || &data[0..8] != b"\x89PNG\r\n\x1a\n" { return None; }
    if &data[12..16] != b"IHDR" { return None; }
    let w = be32(data, 16);
    let h = be32(data, 20);
    if w == 0 || h == 0 { return None; }
    Some((w, h))
}
