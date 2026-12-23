//! Pure-Rust TrueType font parser and scanline glyph rasterizer.
//!
//! No external crates, no fontconfig, no HarfBuzz: this reads the sfnt tables
//! we need (head/hhea/maxp/hmtx/cmap/loca/glyf) from an embedded TTF, exposes
//! real horizontal advances and vertical metrics, and rasterizes glyph
//! outlines (quadratic B-splines, composite glyphs) with 4x4 analytic
//! anti-aliasing into coverage bitmaps that the host blends into its
//! framebuffer.

use alloc::vec;
use alloc::vec::Vec;

/// Embedded default font (DejaVu Sans, Bitstream Vera derivative, free
/// license). Loaded into the runtime image at build time.
pub static DEFAULT_TTF: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

#[inline]
fn rd16(d: &[u8], o: usize) -> u16 {
    if o + 2 > d.len() { return 0; }
    u16::from_be_bytes([d[o], d[o + 1]])
}
#[inline]
fn rdi16(d: &[u8], o: usize) -> i16 { rd16(d, o) as i16 }
#[inline]
fn rd32(d: &[u8], o: usize) -> u32 {
    if o + 4 > d.len() { return 0; }
    u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

pub struct Font<'a> {
    data: &'a [u8],
    head: usize,
    hhea: usize,
    maxp: usize,
    hmtx: usize,
    loca: usize,
    glyf: usize,
    cmap_sub: usize,
    cmap_fmt: u16,
    units_per_em: u16,
    num_glyphs: u16,
    num_h_metrics: u16,
    index_to_loc_format: i16,
    ascender: i16,
    descender: i16,
    line_gap: i16,
}

impl<'a> Font<'a> {
    pub fn new(data: &'a [u8]) -> Option<Font<'a>> {
        if data.len() < 12 { return None; }
        let num_tables = rd16(data, 4) as usize;
        let mut head = 0usize; let mut hhea = 0usize; let mut maxp = 0usize;
        let mut hmtx = 0usize; let mut loca = 0usize; let mut glyf = 0usize;
        let mut cmap = 0usize;
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            if rec + 16 > data.len() { break; }
            let tag = &data[rec..rec + 4];
            let off = rd32(data, rec + 8) as usize;
            match tag {
                b"head" => head = off,
                b"hhea" => hhea = off,
                b"maxp" => maxp = off,
                b"hmtx" => hmtx = off,
                b"loca" => loca = off,
                b"glyf" => glyf = off,
                b"cmap" => cmap = off,
                _ => {}
            }
        }
        if head == 0 || hhea == 0 || maxp == 0 || hmtx == 0 || loca == 0 || glyf == 0 || cmap == 0 {
            return None;
        }
        let units_per_em = rd16(data, head + 18).max(1);
        let index_to_loc_format = rdi16(data, head + 50);
        let ascender = rdi16(data, hhea + 4);
        let descender = rdi16(data, hhea + 6);
        let line_gap = rdi16(data, hhea + 8);
        let num_h_metrics = rd16(data, hhea + 34).max(1);
        let num_glyphs = rd16(data, maxp + 4);
        // Pick a Unicode cmap subtable: prefer format 12, then format 4.
        let mut best12 = 0usize; let mut best4 = 0usize;
        let n = rd16(data, cmap + 2) as usize;
        for i in 0..n {
            let rec = cmap + 4 + i * 8;
            if rec + 8 > data.len() { break; }
            let plat = rd16(data, rec);
            let enc = rd16(data, rec + 2);
            let sub = cmap + rd32(data, rec + 4) as usize;
            if sub + 2 > data.len() { continue; }
            let fmt = rd16(data, sub);
            let unicode = plat == 0 || (plat == 3 && (enc == 1 || enc == 10));
            if !unicode { continue; }
            if fmt == 12 && best12 == 0 { best12 = sub; }
            if fmt == 4 && best4 == 0 { best4 = sub; }
        }
        let (cmap_sub, cmap_fmt) = if best12 != 0 { (best12, 12u16) } else if best4 != 0 { (best4, 4u16) } else { return None; };
        Some(Font { data, head, hhea, maxp, hmtx, loca, glyf, cmap_sub, cmap_fmt,
            units_per_em, num_glyphs, num_h_metrics, index_to_loc_format,
            ascender, descender, line_gap })
    }

    pub fn units_per_em(&self) -> u16 { self.units_per_em }

    /// Font ascender in pixels (positive).
    pub fn ascent(&self, size: f32) -> f32 { self.ascender as f32 * size / self.units_per_em as f32 }
    /// Font descender in pixels (positive, below baseline).
    pub fn descent(&self, size: f32) -> f32 { -(self.descender as f32) * size / self.units_per_em as f32 }
    pub fn line_gap(&self, size: f32) -> f32 { self.line_gap as f32 * size / self.units_per_em as f32 }
    pub fn line_height(&self, size: f32) -> f32 { self.ascent(size) + self.descent(size) + self.line_gap(size) }

    /// Map a Unicode code point to a glyph id (0 if absent).
    pub fn glyph_id(&self, ch: char) -> u16 {
        let c = ch as u32;
        let d = self.data;
        let sub = self.cmap_sub;
        if self.cmap_fmt == 12 {
            let n = rd32(d, sub + 12);
            let mut lo = 0u32; let mut hi = n;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let g = sub + 16 + mid as usize * 12;
                let s = rd32(d, g); let e = rd32(d, g + 4); let sg = rd32(d, g + 8);
                if c < s { hi = mid; }
                else if c > e { lo = mid + 1; }
                else { let gid = sg + (c - s); return if gid < self.num_glyphs as u32 { gid as u16 } else { 0 }; }
            }
            return 0;
        }
        // format 4
        let seg_count = rd16(d, sub + 6) as usize / 2;
        if seg_count == 0 { return 0; }
        let end_base = sub + 14;
        let start_base = end_base + seg_count * 2 + 2;
        let delta_base = start_base + seg_count * 2;
        let range_base = delta_base + seg_count * 2;
        if c > 0xffff { return 0; }
        let cu = c as u16;
        for i in 0..seg_count {
            let end = rd16(d, end_base + i * 2);
            if cu > end { continue; }
            let start = rd16(d, start_base + i * 2);
            if cu < start { return 0; }
            let delta = rd16(d, delta_base + i * 2);
            let ro = rd16(d, range_base + i * 2);
            if ro == 0 {
                let gid = cu.wrapping_add(delta);
                return if gid < self.num_glyphs { gid } else { 0 };
            }
            let idx = range_base + i * 2 + ro as usize + (cu - start) as usize * 2;
            let gid = rd16(d, idx);
            if gid == 0 { return 0; }
            let g = gid.wrapping_add(delta);
            return if g < self.num_glyphs { g } else { 0 };
        }
        0
    }

    /// Horizontal advance of a glyph id in font units.
    pub fn advance_units(&self, gid: u16) -> u16 {
        let i = (gid as usize).min(self.num_h_metrics as usize - 1);
        rd16(self.data, self.hmtx + i * 4)
    }

    /// Horizontal advance of a character in pixels at `size`.
    pub fn char_advance(&self, ch: char, size: f32) -> f32 {
        let gid = self.glyph_id(ch);
        self.advance_units(gid) as f32 * size / self.units_per_em as f32
    }

    /// Total advance width of a string in pixels at `size`.
    pub fn measure(&self, text: &str, size: f32) -> f32 {
        let mut w = 0.0f32;
        for ch in text.chars() { w += self.char_advance(ch, size); }
        w
    }

    fn loca_offset(&self, gid: u16) -> (usize, usize) {
        let i = gid as usize;
        let d = self.data;
        let a = if self.index_to_loc_format == 0 {
            rd16(d, self.loca + i * 2) as usize * 2
        } else {
            rd32(d, self.loca + i * 4) as usize
        };
        let b = if self.index_to_loc_format == 0 {
            rd16(d, self.loca + (i + 1) * 2) as usize * 2
        } else {
            rd32(d, self.loca + (i + 1) * 4) as usize
        };
        (a, b)
    }

    /// Decode a glyph into closed contours of points (font units, y up).
    fn glyph_contours(&self, gid: u16, depth: u8) -> Vec<Vec<(f32, f32)>> {
        let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
        if depth > 6 || gid >= self.num_glyphs { return out; }
        let (a, b) = self.loca_offset(gid);
        if b <= a || b - a < 10 { return out; }
        let d = self.data;
        let g = self.glyf + a;
        let end = (self.glyf + b).min(d.len());
        if g + 10 > end { return out; }
        let ncont = rdi16(d, g);
        if ncont >= 0 {
            let nc = ncont as usize;
            if nc == 0 || g + 10 + nc * 2 + 2 > end { return out; }
            let mut end_pts = Vec::with_capacity(nc);
            for i in 0..nc { end_pts.push(rd16(d, g + 10 + i * 2) as usize); }
            let npts = end_pts[nc - 1] + 1;
            let mut p = g + 10 + nc * 2;
            let ilen = rd16(d, p) as usize; p += 2 + ilen;
            if p + npts > end { return out; }
            let mut flags: Vec<u8> = Vec::with_capacity(npts);
            while flags.len() < npts && p < end {
                let f = d[p]; p += 1;
                flags.push(f);
                if f & 0x08 != 0 && p < end {
                    let rep = d[p]; p += 1;
                    for _ in 0..rep { if flags.len() < npts { flags.push(f); } }
                }
            }
            if flags.len() < npts { return out; }
            let mut xs: Vec<i32> = Vec::with_capacity(npts);
            let mut x = 0i32;
            for i in 0..npts {
                let f = flags[i];
                if f & 0x02 != 0 {
                    let v = if p < end { d[p] } else { 0 }; p += 1;
                    x += if f & 0x10 != 0 { v as i32 } else { -(v as i32) };
                } else if f & 0x10 == 0 {
                    let v = rdi16(d, p) as i32; p += 2;
                    x += v;
                }
                xs.push(x);
            }
            let mut ys: Vec<i32> = Vec::with_capacity(npts);
            let mut y = 0i32;
            for i in 0..npts {
                let f = flags[i];
                if f & 0x04 != 0 {
                    let v = if p < end { d[p] } else { 0 }; p += 1;
                    y += if f & 0x20 != 0 { v as i32 } else { -(v as i32) };
                } else if f & 0x20 == 0 {
                    let v = rdi16(d, p) as i32; p += 2;
                    y += v;
                }
                ys.push(y);
            }
            let mut start = 0usize;
            for e in end_pts.iter() {
                let mut c: Vec<(f32, f32)> = Vec::new();
                for i in start..=(*e).min(npts - 1) { c.push((xs[i] as f32, ys[i] as f32)); }
                if c.len() >= 2 { out.push(c); }
                start = *e + 1;
                if start >= npts { break; }
            }
            return out;
        }
        // Composite glyph: walk components and transform child outlines.
        let mut p = g + 10;
        loop {
            if p + 4 > end { break; }
            let flags = rd16(d, p);
            let child = rd16(d, p + 2);
            p += 4;
            let (dx, dy): (f32, f32);
            if flags & 0x0001 != 0 {
                let a1 = rdi16(d, p); let a2 = rdi16(d, p + 2); p += 4;
                if flags & 0x0002 != 0 { dx = a1 as f32; dy = a2 as f32; } else { dx = 0.0; dy = 0.0; }
            } else {
                let a1 = if p < end { d[p] as i8 } else { 0 }; let a2 = if p + 1 < end { d[p + 1] as i8 } else { 0 }; p += 2;
                if flags & 0x0002 != 0 { dx = a1 as f32; dy = a2 as f32; } else { dx = 0.0; dy = 0.0; }
            }
            let mut a = 1.0f32; let mut b = 0.0f32; let mut c = 0.0f32; let mut dd = 1.0f32;
            if flags & 0x0008 != 0 {
                let s = rdi16(d, p) as f32 / 16384.0; p += 2;
                a = s; dd = s;
            } else if flags & 0x0040 != 0 {
                a = rdi16(d, p) as f32 / 16384.0; dd = rdi16(d, p + 2) as f32 / 16384.0; p += 4;
            } else if flags & 0x0080 != 0 {
                a = rdi16(d, p) as f32 / 16384.0; b = rdi16(d, p + 2) as f32 / 16384.0;
                c = rdi16(d, p + 4) as f32 / 16384.0; dd = rdi16(d, p + 6) as f32 / 16384.0; p += 8;
            }
            let child_contours = self.glyph_contours(child, depth + 1);
            for cont in child_contours {
                let mut tc = Vec::with_capacity(cont.len());
                for (x, y) in cont {
                    tc.push((a * x + c * y + dx, b * x + dd * y + dy));
                }
                out.push(tc);
            }
            if flags & 0x0020 == 0 { break; }
        }
        out
    }

    /// Flatten a glyph into closed polygons in pixel coordinates relative to
    /// the pen origin on the baseline (x right, y down, y negative above).
    pub fn flatten(&self, gid: u16, size: f32) -> Vec<Vec<(f32, f32)>> {
        let scale = size / self.units_per_em as f32;
        let raw = self.glyph_contours(gid, 0);
        let mut polys: Vec<Vec<(f32, f32)>> = Vec::new();
        for cont in raw {
            if cont.len() < 2 { continue; }
            // Need on/off flags; re-read simple contours with flags to tell
            // curves from lines. For composites we only have points, so we
            // re-decode simple glyphs with flags here.
            polys.push(cont.iter().map(|(x, y)| (x * scale, -y * scale)).collect());
        }
        // Curve-aware flattening for simple glyphs (composites flatten children
        // via glyph_outline_flags below when needed).
        let curved = self.flatten_curves(gid, scale, 0);
        if !curved.is_empty() { return curved; }
        polys
    }

    /// Curve-aware outline flattening for simple glyphs and composites.
    fn flatten_curves(&self, gid: u16, scale: f32, depth: u8) -> Vec<Vec<(f32, f32)>> {
        let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
        if depth > 6 || gid >= self.num_glyphs { return out; }
        let (a, b) = self.loca_offset(gid);
        if b <= a || b - a < 10 { return out; }
        let d = self.data;
        let g = self.glyf + a;
        let end = (self.glyf + b).min(d.len());
        if g + 10 > end { return out; }
        let ncont = rdi16(d, g);
        if ncont >= 0 {
            let nc = ncont as usize;
            if nc == 0 || g + 10 + nc * 2 + 2 > end { return out; }
            let mut end_pts = Vec::with_capacity(nc);
            for i in 0..nc { end_pts.push(rd16(d, g + 10 + i * 2) as usize); }
            let npts = end_pts[nc - 1] + 1;
            let mut p = g + 10 + nc * 2;
            let ilen = rd16(d, p) as usize; p += 2 + ilen;
            if p + npts > end { return out; }
            let mut flags: Vec<u8> = Vec::with_capacity(npts);
            while flags.len() < npts && p < end {
                let f = d[p]; p += 1;
                flags.push(f);
                if f & 0x08 != 0 && p < end {
                    let rep = d[p]; p += 1;
                    for _ in 0..rep { if flags.len() < npts { flags.push(f); } }
                }
            }
            if flags.len() < npts { return out; }
            let mut xs: Vec<i32> = Vec::with_capacity(npts);
            let mut x = 0i32;
            for i in 0..npts {
                let f = flags[i];
                if f & 0x02 != 0 {
                    let v = if p < end { d[p] } else { 0 }; p += 1;
                    x += if f & 0x10 != 0 { v as i32 } else { -(v as i32) };
                } else if f & 0x10 == 0 {
                    let v = rdi16(d, p) as i32; p += 2;
                    x += v;
                }
                xs.push(x);
            }
            let mut ys: Vec<i32> = Vec::with_capacity(npts);
            let mut y = 0i32;
            for i in 0..npts {
                let f = flags[i];
                if f & 0x04 != 0 {
                    let v = if p < end { d[p] } else { 0 }; p += 1;
                    y += if f & 0x20 != 0 { v as i32 } else { -(v as i32) };
                } else if f & 0x20 == 0 {
                    let v = rdi16(d, p) as i32; p += 2;
                    y += v;
                }
                ys.push(y);
            }
            let mut start = 0usize;
            for e in end_pts.iter() {
                let last = (*e).min(npts - 1);
                if last >= start + 1 {
                    let mut pts: Vec<(f32, f32)> = Vec::new();
                    let mut on: Vec<bool> = Vec::new();
                    for i in start..=last {
                        pts.push((xs[i] as f32 * scale, -(ys[i] as f32) * scale));
                        on.push(flags[i] & 0x01 != 0);
                    }
                    let poly = flatten_quadratic(&pts, &on);
                    if poly.len() >= 3 { out.push(poly); }
                }
                start = *e + 1;
                if start >= npts { break; }
            }
            return out;
        }
        // Composite
        let mut p = g + 10;
        loop {
            if p + 4 > end { break; }
            let flags = rd16(d, p);
            let child = rd16(d, p + 2);
            p += 4;
            let (dx, dy): (f32, f32);
            if flags & 0x0001 != 0 {
                let a1 = rdi16(d, p); let a2 = rdi16(d, p + 2); p += 4;
                if flags & 0x0002 != 0 { dx = a1 as f32 * scale; dy = -(a2 as f32) * scale; } else { dx = 0.0; dy = 0.0; }
            } else {
                let a1 = if p < end { d[p] as i8 } else { 0 }; let a2 = if p + 1 < end { d[p + 1] as i8 } else { 0 }; p += 2;
                if flags & 0x0002 != 0 { dx = a1 as f32 * scale; dy = -(a2 as f32) * scale; } else { dx = 0.0; dy = 0.0; }
            }
            let mut a = 1.0f32; let mut b = 0.0f32; let mut c = 0.0f32; let mut dd = 1.0f32;
            if flags & 0x0008 != 0 {
                let s = rdi16(d, p) as f32 / 16384.0; p += 2;
                a = s; dd = s;
            } else if flags & 0x0040 != 0 {
                a = rdi16(d, p) as f32 / 16384.0; dd = rdi16(d, p + 2) as f32 / 16384.0; p += 4;
            } else if flags & 0x0080 != 0 {
                a = rdi16(d, p) as f32 / 16384.0; b = rdi16(d, p + 2) as f32 / 16384.0;
                c = rdi16(d, p + 4) as f32 / 16384.0; dd = rdi16(d, p + 6) as f32 / 16384.0; p += 8;
            }
            let kids = self.flatten_curves(child, scale, depth + 1);
            for poly in kids {
                let mut tp = Vec::with_capacity(poly.len());
                for (x, y) in poly {
                    // y is already screen-down; a/d are scale in font space,
                    // applying them directly to pixel coords keeps orientation.
                    tp.push((a * x + c * y + dx, b * x + dd * y + dy));
                }
                out.push(tp);
            }
            if flags & 0x0020 == 0 { break; }
        }
        out
    }

    /// Rasterize a glyph to an 8-bit coverage bitmap.
    pub fn rasterize(&self, gid: u16, size: f32) -> Bitmap {
        let polys = self.flatten(gid, size);
        rasterize_polys(&polys)
    }

    /// Draw a text run at baseline (x, y) into an ARGB framebuffer, blending
    /// anti-aliased glyph coverage with the paint colour.
    pub fn draw_text(&self, pixels: &mut [u32], fb_w: usize, fb_h: usize, x: f32, y: f32, color: u32, text: &str, size: f32) {
        let mut pen = x;
        for ch in text.chars() {
            if ch == '\n' || ch == '\r' { continue; }
            let gid = self.glyph_id(ch);
            let bmp = self.rasterize(gid, size);
            let ox = (pen + bmp.left as f32).round_ties_even_approx() as i32;
            let oy = y.round_ties_even_approx() as i32 + bmp.top;
            blit(pixels, fb_w, fb_h, ox, oy, &bmp, color);
            pen += self.char_advance(ch, size);
        }
    }
}

/// Flatten a TrueType quadratic contour into a polygon of line segments.
fn flatten_quadratic(pts: &[(f32, f32)], on: &[bool]) -> Vec<(f32, f32)> {
    let n = pts.len();
    if n < 2 { return Vec::new(); }
    let mut out: Vec<(f32, f32)> = Vec::new();
    // Find a starting on-curve point (or synthesize the midpoint).
    let mut start_idx = 0usize;
    let mut have_on = false;
    for i in 0..n { if on[i] { start_idx = i; have_on = true; break; } }
    let start_pt = if have_on {
        pts[start_idx]
    } else {
        ((pts[n - 1].0 + pts[0].0) * 0.5, (pts[n - 1].1 + pts[0].1) * 0.5)
    };
    out.push(start_pt);
    let mut cur = start_pt;
    let mut i = if have_on { 1 } else { 0 };
    let mut ctrl: Option<(f32, f32)> = None;
    while i <= n {
        let idx = (start_idx + i) % n;
        let p = pts[idx];
        let is_on = on[idx];
        if i == n {
            // Close the contour: handle pending control point or line.
            if let Some(c) = ctrl {
                emit_quad(&mut out, cur, c, start_pt, 8);
            } else {
                out.push(start_pt);
            }
            break;
        }
        if is_on {
            if let Some(c) = ctrl {
                emit_quad(&mut out, cur, c, p, 8);
                ctrl = None;
            } else {
                out.push(p);
            }
            cur = p;
        } else {
            if let Some(c) = ctrl {
                let mid = ((c.0 + p.0) * 0.5, (c.1 + p.1) * 0.5);
                emit_quad(&mut out, cur, c, mid, 8);
                cur = mid;
                ctrl = Some(p);
            } else {
                ctrl = Some(p);
            }
        }
        i += 1;
    }
    out
}

fn emit_quad(out: &mut Vec<(f32, f32)>, p0: (f32, f32), c: (f32, f32), p1: (f32, f32), steps: usize) {
    for s in 1..=steps {
        let t = s as f32 / steps as f32;
        let mt = 1.0 - t;
        let x = mt * mt * p0.0 + 2.0 * mt * t * c.0 + t * t * p1.0;
        let y = mt * mt * p0.1 + 2.0 * mt * t * c.1 + t * t * p1.1;
        out.push((x, y));
    }
}

#[derive(Clone)]
pub struct Bitmap {
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub cov: Vec<u8>,
}

/// Scanline polygon fill with 4 sub-scanlines per row and analytic horizontal
/// coverage; non-zero winding rule.
fn rasterize_polys(polys: &[Vec<(f32, f32)>]) -> Bitmap {
    let mut minx = f32::INFINITY; let mut miny = f32::INFINITY;
    let mut maxx = f32::NEG_INFINITY; let mut maxy = f32::NEG_INFINITY;
    for poly in polys {
        for (x, y) in poly {
            if *x < minx { minx = *x; } if *x > maxx { maxx = *x; }
            if *y < miny { miny = *y; } if *y > maxy { maxy = *y; }
        }
    }
    if !minx.is_finite() || maxx <= minx || maxy <= miny {
        return Bitmap { left: 0, top: 0, width: 0, height: 0, cov: Vec::new() };
    }
    let left = ffloor(minx) as i32 - 1;
    let top = ffloor(miny) as i32 - 1;
    let right = fceil(maxx) as i32 + 1;
    let bottom = fceil(maxy) as i32 + 1;
    let w = (right - left).max(0) as usize;
    let h = (bottom - top).max(0) as usize;
    if w == 0 || h == 0 || w > 512 || h > 512 {
        return Bitmap { left: 0, top: 0, width: 0, height: 0, cov: Vec::new() };
    }
    let mut acc = vec![0f32; w * h];
    let mut xs: Vec<(f32, i32)> = Vec::new();
    const SUB: usize = 4;
    for row in 0..h {
        let ybase = top as f32 + row as f32;
        for sub in 0..SUB {
            let sy = ybase + (sub as f32 + 0.5) / SUB as f32;
            xs.clear();
            for poly in polys {
                let n = poly.len();
                if n < 2 { continue; }
                for i in 0..n {
                    let (x0, y0) = poly[i];
                    let (x1, y1) = poly[(i + 1) % n];
                    if y0 == y1 { continue; }
                    let dir = if y1 > y0 { 1 } else { -1 };
                    let (lo, hi) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
                    if sy < lo || sy >= hi { continue; }
                    let t = (sy - y0) / (y1 - y0);
                    let x = x0 + t * (x1 - x0);
                    xs.push((x, dir));
                }
            }
            if xs.len() < 2 { continue; }
            // Insertion sort by x (few crossings per scanline).
            for i in 1..xs.len() {
                let v = xs[i];
                let mut j = i;
                while j > 0 && xs[j - 1].0 > v.0 { xs[j] = xs[j - 1]; j -= 1; }
                xs[j] = v;
            }
            let mut winding = 0i32;
            let mut span_start = 0f32;
            let mut k = 0usize;
            while k < xs.len() {
                let (x, dir) = xs[k];
                let prev = winding;
                winding += dir;
                if prev == 0 && winding != 0 {
                    span_start = x;
                } else if prev != 0 && winding == 0 {
                    let x0 = span_start;
                    let x1 = x;
                    if x1 > x0 {
                        let px0 = (ffloor(x0) as i32 - left).max(0) as usize;
                        let px1 = (fceil(x1) as i32 - left).min(w as i32).max(0) as usize;
                        for px in px0..px1 {
                            let pl = left as f32 + px as f32;
                            let pr = pl + 1.0;
                            let ov = x1.min(pr) - x0.max(pl);
                            if ov > 0.0 { acc[row * w + px] += ov / SUB as f32; }
                        }
                    }
                }
                k += 1;
            }
        }
    }
    let mut cov = vec![0u8; w * h];
    for i in 0..w * h {
        let c = if acc[i] < 0.0 { 0.0 } else if acc[i] > 1.0 { 1.0 } else { acc[i] };
        cov[i] = (c * 255.0 + 0.5) as u8;
    }
    Bitmap { left, top, width: w, height: h, cov }
}

fn blend(dst: u32, src: u32, a: u32) -> u32 {
    let ia = 255 - a;
    let r = (((src >> 16) & 0xff) * a + ((dst >> 16) & 0xff) * ia) / 255;
    let g = (((src >> 8) & 0xff) * a + ((dst >> 8) & 0xff) * ia) / 255;
    let b = ((src & 0xff) * a + (dst & 0xff) * ia) / 255;
    (0xff00_0000) | (r << 16) | (g << 8) | b
}

fn blit(pixels: &mut [u32], fb_w: usize, fb_h: usize, ox: i32, oy: i32, bmp: &Bitmap, color: u32) {
    if bmp.width == 0 || bmp.height == 0 { return; }
    let ca = ((color >> 24) & 0xff) as u32;
    if ca == 0 { return; }
    let src = color | 0xff00_0000;
    for gy in 0..bmp.height {
        let py = oy + gy as i32;
        if py < 0 || py >= fb_h as i32 { continue; }
        for gx in 0..bmp.width {
            let px = ox + gx as i32;
            if px < 0 || px >= fb_w as i32 { continue; }
            let c = bmp.cov[gy * bmp.width + gx] as u32;
            if c == 0 { continue; }
            let a = c * ca / 255;
            let idx = py as usize * fb_w + px as usize;
            pixels[idx] = blend(pixels[idx], src, a);
        }
    }
}

trait RoundApprox { fn round_ties_even_approx(self) -> f32; }
impl RoundApprox for f32 {
    fn round_ties_even_approx(self) -> f32 {
        if self >= 0.0 { (self + 0.5) as i32 as f32 } else { (self - 0.5) as i32 as f32 }
    }
}

#[inline]
fn ffloor(x: f32) -> f32 { let t = x as i32 as f32; if x < 0.0 && t != x { t - 1.0 } else { t } }
#[inline]
fn fceil(x: f32) -> f32 { let t = x as i32 as f32; if x > 0.0 && t != x { t + 1.0 } else { t } }
