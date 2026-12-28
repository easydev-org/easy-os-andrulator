//! APK container + Android binary resource format parsing (pure Rust).
//!
//! Reads a ZIP archive's central directory (stored/deflate members), parses the
//! binary `AndroidManifest.xml` (AXML) and `resources.arsc` (ResTable), so the
//! VM can install an APK and resolve string resources without any AOSP code.

#![no_std]
#![allow(dead_code)]

extern crate alloc;

pub mod inflate;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct ApkError(pub String);
pub type ApkResult<T> = Result<T, ApkError>;
fn err<T>(m: &str) -> ApkResult<T> { Err(ApkError(String::from(m))) }

fn rd16(d: &[u8], o: usize) -> ApkResult<u16> {
    if o + 2 > d.len() { return err("zip: u16 oob"); }
    Ok(u16::from_le_bytes([d[o], d[o + 1]]))
}
fn rd32(d: &[u8], o: usize) -> ApkResult<u32> {
    if o + 4 > d.len() { return err("zip: u32 oob"); }
    Ok(u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]))
}

#[derive(Debug, Clone)]
pub struct ZipEntry {
    pub name: String,
    pub flags: u16,
    pub method: u16,
    pub comp_size: u32,
    pub uncomp_size: u32,
    pub local_off: u32,
    pub crc: u32,
}

pub struct Apk {
    pub data: Vec<u8>,
    pub entries: Vec<ZipEntry>,
}

impl Apk {
    pub fn parse(data: Vec<u8>) -> ApkResult<Apk> {
        if data.len() < 22 { return err("zip: too small"); }
        // find EOCD
        let min = data.len().saturating_sub(65557);
        let mut eocd = None;
        let mut i = data.len() - 22;
        loop {
            if &data[i..i + 4] == b"PK\x05\x06" {
                eocd = Some(i);
                break;
            }
            if i == min { break; }
            i -= 1;
        }
        let e = match eocd { Some(x) => x, None => return err("zip: no EOCD") };
        let mut count = rd16(&data, e + 10)? as usize;
        let mut cd_off = rd32(&data, e + 16)? as usize;
        // ZIP64 handling (APK stores are small, but be tolerant)
        if count == 0xffff || cd_off == 0xffff_ffff {
            if let Some(z) = find_zip64_eocd(&data, e) {
                count = rd32(&data, z + 32)? as usize;
                cd_off = rd32(&data, z + 48)? as usize;
            }
        }
        let mut pos = cd_off;
        let mut entries = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            if pos + 46 > data.len() || &data[pos..pos + 4] != b"PK\x01\x02" { return err("zip: bad central dir"); }
            let flags = rd16(&data, pos + 8)?;
            let method = rd16(&data, pos + 10)?;
            let crc = rd32(&data, pos + 16)?;
            let comp_size = rd32(&data, pos + 20)?;
            let uncomp_size = rd32(&data, pos + 24)?;
            let nlen = rd16(&data, pos + 28)? as usize;
            let elen = rd16(&data, pos + 30)? as usize;
            let clen = rd16(&data, pos + 32)? as usize;
            let local_off = rd32(&data, pos + 42)?;
            if pos + 46 + nlen + elen + clen > data.len() { return err("zip: central dir name oob"); }
            let name_bytes = &data[pos + 46..pos + 46 + nlen];
            let name = String::from_utf8_lossy(name_bytes).into_owned();
            entries.push(ZipEntry { name, flags, method, comp_size, uncomp_size, local_off, crc });
            pos += 46 + nlen + elen + clen;
        }
        Ok(Apk { data, entries })
    }

    pub fn find(&self, name: &str) -> Option<&ZipEntry> {
        self.entries.iter().find(|e| e.name == name)
    }

    pub fn read(&self, name: &str) -> ApkResult<Vec<u8>> {
        let e = match self.find(name) { Some(e) => e.clone(), None => return err("zip: entry not found") };
        self.read_entry(&e)
    }

    pub fn read_entry(&self, e: &ZipEntry) -> ApkResult<Vec<u8>> {
        let lo = e.local_off as usize;
        if lo + 30 > self.data.len() || &self.data[lo..lo + 4] != b"PK\x03\x04" { return err("zip: bad local header"); }
        let nlen = rd16(&self.data, lo + 26)? as usize;
        let elen = rd16(&self.data, lo + 28)? as usize;
        let start = lo + 30 + nlen + elen;
        let end = start + e.comp_size as usize;
        if end > self.data.len() { return err("zip: data oob"); }
        let comp = &self.data[start..end];
        let out = match e.method {
            0 => comp.to_vec(),
            8 => inflate::inflate(comp, e.uncomp_size as usize).map_err(|_| ApkError(String::from("zip: inflate failed")))?,
            _ => return err("zip: unsupported compression method"),
        };
        if out.len() != e.uncomp_size as usize { return err("zip: size mismatch"); }
        if crc32(&out) != e.crc { return err("zip: crc mismatch"); }
        Ok(out)
    }
}

fn find_zip64_eocd(data: &[u8], eocd: usize) -> Option<usize> {
    let loc_off = if eocd >= 20 { rd32(data, eocd - 20).ok()? as usize } else { return None };
    if loc_off + 56 <= data.len() && &data[loc_off..loc_off + 4] == b"PK\x06\x06" { Some(loc_off) } else { None }
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

// ---------------------------------------------------------------------------
// Android binary XML (AXML)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum AxmlValue {
    Null,
    Bool(bool),
    Int(i32),
    Float(f32),
    String(String),
    Ref(u32),
}

#[derive(Debug, Clone)]
pub struct AxmlAttr {
    pub namespace: String,
    pub name: String,
    pub value: AxmlValue,
    pub raw: Option<String>,
    /// Android resource id of the attribute (from the XML resource map), 0 if none.
    pub res_id: u32,
    /// Raw Res_value data type (TYPE_FLOAT, TYPE_DIMENSION, TYPE_INT_COLOR_*, ...).
    pub vtype: u8,
}

#[derive(Debug, Clone)]
pub struct AxmlElement {
    pub namespace: String,
    pub name: String,
    pub attrs: Vec<AxmlAttr>,
    pub children: Vec<AxmlElement>,
}

const RES_STRING_POOL_TYPE: u16 = 0x0001;
const RES_XML_TYPE: u16 = 0x0003;
const RES_XML_START_ELEMENT_TYPE: u16 = 0x0102;
const RES_XML_END_ELEMENT_TYPE: u16 = 0x0103;
const RES_XML_RESOURCE_MAP_TYPE: u16 = 0x0180;

const TYPE_NULL: u8 = 0x00;
pub const TYPE_REFERENCE: u8 = 0x01;
const TYPE_ATTRIBUTE: u8 = 0x02;
pub const TYPE_STRING: u8 = 0x03;
const TYPE_FLOAT: u8 = 0x04;
const TYPE_DIMENSION: u8 = 0x05;
const TYPE_FRACTION: u8 = 0x06;
const TYPE_INT_DEC: u8 = 0x10;
const TYPE_INT_HEX: u8 = 0x11;
const TYPE_INT_BOOLEAN: u8 = 0x12;

struct StringPool {
    strings: Vec<String>,
}

fn parse_string_pool(d: &[u8], off: usize) -> ApkResult<StringPool> {
    let _typ = rd16(d, off)?;
    let hsize = rd16(d, off + 2)? as usize;
    let size = rd32(d, off + 4)? as usize;
    if off + size > d.len() || hsize < 28 { return err("axml: bad string pool"); }
    let count = rd32(d, off + 8)? as usize;
    let _styles = rd32(d, off + 12)? as usize;
    let flags = rd32(d, off + 16)?;
    let str_start = rd32(d, off + 20)? as usize;
    let utf8 = flags & 0x100 != 0;
    let offs = off + hsize;
    let mut strings = Vec::with_capacity(count.min(65536));
    for i in 0..count {
        let o = rd32(d, offs + i * 4)? as usize;
        let p = off + str_start + o;
        if p >= off + size { return err("axml: string off oob"); }
        if utf8 {
            // utf16 length (1 or 2 bytes), utf8 byte length (1 or 2 bytes), bytes, NUL.
            // Both lengths use the same Android high-bit continuation encoding.
            let mut q = p;
            let u16first = d[q]; q += 1;
            if u16first & 0x80 != 0 { q += 1; }
            let mut blen = d[q] as usize; q += 1;
            if blen & 0x80 != 0 { blen = ((blen & 0x7f) << 8) | d[q] as usize; q += 1; }
            if q + blen > d.len() { return err("axml: utf8 str oob"); }
            strings.push(String::from_utf8_lossy(&d[q..q + blen]).into_owned());
        } else {
            let mut q = p;
            let mut len = u16::from_le_bytes([d[q], d[q + 1]]) as usize; q += 2;
            if len & 0x8000 != 0 {
                len = ((len & 0x7fff) << 16) | u16::from_le_bytes([d[q], d[q + 1]]) as usize;
                q += 2;
            }
            if q + len * 2 > d.len() { return err("axml: utf16 str oob"); }
            let units: Vec<u16> = (0..len).map(|k| u16::from_le_bytes([d[q + k * 2], d[q + k * 2 + 1]])).collect();
            strings.push(String::from_utf16_lossy(&units));
        }
    }
    Ok(StringPool { strings })
}

impl StringPool {
    fn get(&self, idx: u32) -> String {
        self.strings.get(idx as usize).cloned().unwrap_or_default()
    }
}

pub fn parse_axml(data: &[u8]) -> ApkResult<AxmlElement> {
    if data.len() < 8 { return err("axml: too small"); }
    let typ = rd16(data, 0)?;
    let hsize = rd16(data, 2)? as usize;
    let size = rd32(data, 4)? as usize;
    if typ != RES_XML_TYPE || size > data.len() || hsize < 8 { return err("axml: bad header"); }
    let mut pool: Option<StringPool> = None;
    let mut res_map: Vec<u32> = Vec::new();
    let mut stack: Vec<AxmlElement> = Vec::new();
    let mut root: Option<AxmlElement> = None;
    let mut pos = hsize;
    while pos + 8 <= size {
        let ctyp = rd16(data, pos)?;
        let chsize = rd16(data, pos + 2)? as usize;
        let csize = rd32(data, pos + 4)? as usize;
        if csize < chsize || pos + csize > data.len() { return err("axml: chunk oob"); }
        match ctyp {
            RES_STRING_POOL_TYPE => { pool = Some(parse_string_pool(data, pos)?); }
            RES_XML_RESOURCE_MAP_TYPE => {
                let n = (csize.saturating_sub(chsize)) / 4;
                for k in 0..n { res_map.push(rd32(data, pos + chsize + k * 4)?); }
            }
            RES_XML_START_ELEMENT_TYPE => {
                let sp = pool.as_ref().ok_or_else(|| ApkError(String::from("axml: no string pool")))?;
                let ext = pos + chsize;
                let ns_idx = rd32(data, ext)?;
                let name_idx = rd32(data, ext + 4)?;
                let attr_start = rd16(data, ext + 8)? as usize;
                let attr_size = rd16(data, ext + 10)? as usize;
                let attr_count = rd16(data, ext + 12)? as usize;
                let mut attrs = Vec::with_capacity(attr_count);
                let abase = ext + attr_start;
                for i in 0..attr_count {
                    let a = abase + i * attr_size;
                    if a + 20 > pos + csize || attr_size < 20 { return err("axml: attr oob"); }
                    let ans = rd32(data, a)?;
                    let aname = rd32(data, a + 4)?;
                    let raw = rd32(data, a + 8)?;
                    let vtype = data[a + 15];
                    let vdata = rd32(data, a + 16)?;
                    let value = match vtype {
                        TYPE_NULL => AxmlValue::Null,
                        TYPE_STRING => AxmlValue::String(sp.get(vdata)),
                        TYPE_REFERENCE | TYPE_ATTRIBUTE => AxmlValue::Ref(vdata),
                        TYPE_INT_BOOLEAN => AxmlValue::Bool(vdata != 0),
                        TYPE_FLOAT => AxmlValue::Float(f32::from_bits(vdata)),
                        _ => AxmlValue::Int(vdata as i32),
                    };
                    let raw_s = if raw == 0xffff_ffff { None } else { Some(sp.get(raw)) };
                    let res_id = res_map.get(aname as usize).copied().unwrap_or(0);
                    attrs.push(AxmlAttr { namespace: sp.get(ans), name: sp.get(aname), value, raw: raw_s, res_id, vtype });
                }
                stack.push(AxmlElement { namespace: sp.get(ns_idx), name: sp.get(name_idx), attrs, children: Vec::new() });
            }
            RES_XML_END_ELEMENT_TYPE => {
                if let Some(el) = stack.pop() {
                    if let Some(parent) = stack.last_mut() { parent.children.push(el); }
                    else if root.is_none() { root = Some(el); }
                    else { return err("axml: multiple roots"); }
                }
            }
            _ => {}
        }
        pos += csize;
    }
    root.ok_or_else(|| ApkError(String::from("axml: no root element")))
}

impl AxmlElement {
    pub fn attr(&self, name: &str) -> Option<&AxmlAttr> {
        self.attrs.iter().find(|a| a.name == name)
    }
    pub fn child(&self, name: &str) -> Option<&AxmlElement> {
        self.children.iter().find(|c| c.name == name)
    }
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a AxmlElement> {
        self.children.iter().filter(move |c| c.name == name)
    }
}

// ---------------------------------------------------------------------------
// resources.arsc (ResTable)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ResValue {
    pub res_type: u8,
    pub data: u32,
    pub string: Option<String>,
}

/// A complex (bag) entry: styles, themes, arrays, plurals.
#[derive(Debug, Clone)]
pub struct ResBag {
    pub parent: u32,
    pub items: Vec<(u32, ResValue)>,
}

/// A fully parsed resource entry (simple value or complex bag).
#[derive(Debug, Clone)]
pub struct ResEntry {
    pub res_id: u32,
    pub res_type: u8,
    pub data: u32,
    pub string: Option<String>,
    pub bag: Option<ResBag>,
    pub flags: u16,
    pub key: String,
}

pub struct ResPackage {
    pub id: u32,
    pub name: String,
    pub type_names: Vec<String>,
    pub key_names: Vec<String>,
    /// Simple res_id -> value (best config match), kept for hosts that only
    /// need strings/colors.
    pub entries: BTreeMap<u32, ResValue>,
    /// All entries including bags (styles/themes/arrays).
    pub full: BTreeMap<u32, ResEntry>,
}

pub struct ResTable {
    pub strings: Vec<String>,
    pub packages: Vec<ResPackage>,
}

const RES_TABLE_TYPE: u16 = 0x0002;
const RES_TABLE_PACKAGE_TYPE: u16 = 0x0200;
const RES_TABLE_TYPE_TYPE: u16 = 0x0201;
const RES_TABLE_TYPE_SPEC_TYPE: u16 = 0x0202;

const ENTRY_FLAG_COMPLEX: u16 = 0x0001;
const ENTRY_FLAG_COMPACT: u16 = 0x0008;
const TYPE_TYPE_FLAG_SPARSE: u8 = 0x01;
const TYPE_TYPE_FLAG_OFFSET16: u8 = 0x02;

/// A parsed ResTable_config, reduced to the fields that matter for choosing the
/// best match on our emulated device (160 dpi, sdk 35, portrait, en/zh, LTR).
#[derive(Debug, Clone, Copy, Default)]
struct ResConfig {
    mcc: u16,
    mnc: u16,
    language: [u8; 2],
    country: [u8; 2],
    orientation: u8,
    density: u16,
    sdk: u16,
    ui_mode: u8,
    night: u8,
    screen_width_dp: u16,
    screen_height_dp: u16,
    smallest_width_dp: u16,
    layout_dir: u8,
}

fn parse_config(data: &[u8], off: usize) -> ResConfig {
    let mut c = ResConfig::default();
    let sz = rd16(data, off).unwrap_or(0) as usize;
    if sz < 4 { return c; }
    if sz >= 12 {
        c.mcc = rd16(data, off + 4).unwrap_or(0);
        c.mnc = rd16(data, off + 6).unwrap_or(0);
        c.language = [data[off + 8], data[off + 9]];
        c.country = [data[off + 10], data[off + 11]];
    }
    if sz >= 16 { c.orientation = data[off + 12]; c.density = rd16(data, off + 14).unwrap_or(0); }
    if sz >= 20 { c.sdk = rd16(data, off + 18).unwrap_or(0); }
    if sz >= 28 { c.screen_width_dp = rd16(data, off + 22).unwrap_or(0); c.screen_height_dp = rd16(data, off + 24).unwrap_or(0); }
    if sz >= 32 { c.ui_mode = data[off + 29]; c.night = data[off + 30]; }
    if sz >= 36 { c.smallest_width_dp = rd16(data, off + 34).unwrap_or(0); }
    if sz >= 48 { c.layout_dir = data[off + 41]; }
    c
}

/// Compatibility + quality score of a config against our device profile.
/// `None` = incompatible (skipped). Higher = better.
fn config_score(cfg: &ResConfig) -> Option<i32> {
    let mut s = 0i32;
    if cfg.mcc != 0 || cfg.mnc != 0 { return None; }
    let lang = cfg.language;
    if lang != [0, 0] {
        let en = lang[0] == b'e' && lang[1] == b'n';
        // Default device locale is en-US: only English variants are compatible
        // (other locales fall back to the default resource bag).
        if !en { return None; }
        s += 10;
    }
    if cfg.orientation != 0 {
        if cfg.orientation == 1 { s += 5; } else { return None; }
    }
    if cfg.density != 0 {
        // 0xffff = nodpi (density independent); 0xfffe = anydpi. Both are
        // compatible with every device and should not be discarded.
        if cfg.density == 0xffff || cfg.density == 0xfffe {
            s += 15;
        } else if cfg.density > 640 {
            return None;
        } else {
            s += 20;
        }
    }
    if cfg.sdk != 0 {
        if cfg.sdk > 35 { return None; }
        s += cfg.sdk as i32;
    }
    if cfg.ui_mode & 0x0f != 0 { s += 3; }
    if cfg.night != 0 { return None; }
    if cfg.screen_width_dp != 0 || cfg.screen_height_dp != 0 || cfg.smallest_width_dp != 0 { s += 2; }
    if cfg.layout_dir != 0 { return None; }
    Some(s)
}

fn parse_package(data: &[u8], start: usize, hsize: usize, csize: usize) -> ApkResult<ResPackage> {
    let pkg_id = rd32(data, start + 8)?;
    let mut name_units = Vec::new();
    for i in 0..128 {
        let off = start + 12 + i * 2;
        if off + 2 > data.len() { break; }
        let u = rd16(data, off)?;
        if u == 0 { break; }
        name_units.push(u);
    }
    let name = String::from_utf16_lossy(&name_units);
    let type_str_off = rd32(data, start + 268)? as usize;
    let key_str_off = rd32(data, start + 276)? as usize;
    let type_names = if type_str_off != 0 { parse_string_pool(data, start + type_str_off)?.strings } else { Vec::new() };
    let key_names = if key_str_off != 0 { parse_string_pool(data, start + key_str_off)?.strings } else { Vec::new() };
    let mut full: BTreeMap<u32, ResEntry> = BTreeMap::new();
    let mut entries: BTreeMap<u32, ResValue> = BTreeMap::new();
    let mut best_score: BTreeMap<u32, i32> = BTreeMap::new();
    let mut pos = start + hsize;
    let end = start + csize;
    while pos + 8 <= end {
        let ctyp = rd16(data, pos)?;
        let chsize = rd16(data, pos + 2)? as usize;
        let csize = rd32(data, pos + 4)? as usize;
        if csize < chsize || pos + csize > end { break; }
        if ctyp == RES_TABLE_TYPE_TYPE {
            let type_id = data[pos + 8];
            let flags = data[pos + 9];
            let entry_count = rd32(data, pos + 12)? as usize;
            let entries_start = rd32(data, pos + 16)? as usize;
            let cfg = parse_config(data, pos + 20);
            let score = config_score(&cfg);
            let base = pos + chsize;
            let ebase = pos + entries_start;
            let cend = pos + csize;
            let sparse = flags & TYPE_TYPE_FLAG_SPARSE != 0;
            let offset16 = flags & TYPE_TYPE_FLAG_OFFSET16 != 0;
            let mut i = 0usize;
            while i < entry_count {
                let (entry_idx, off) = if sparse {
                    let p = base + i * 4;
                    if p + 4 > cend { break; }
                    (rd16(data, p)? as usize, rd16(data, p + 2)? as usize * 4)
                } else if offset16 {
                    let p = base + i * 2;
                    if p + 2 > cend { break; }
                    let o = rd16(data, p)? as usize;
                    (i, if o == 0xffff { 0xffff_ffff } else { o * 4 })
                } else {
                    let p = base + i * 4;
                    if p + 4 > cend { break; }
                    (i, rd32(data, p)? as usize)
                };
                if off != 0xffff_ffff {
                    if let Some(sc) = score {
                        let epos = ebase + off;
                        if epos + 8 <= cend {
                            let esize = rd16(data, epos)? as usize;
                            let eflags = rd16(data, epos + 2)?;
                            let compact = eflags & ENTRY_FLAG_COMPACT != 0;
                            // Compact entries (8 bytes): key_index(u16), flags(u16, dataType in
                            // bits 8..15), data(u32). Normal entries: size(u16), flags(u16),
                            // key(u32), then Res_value.
                            let ekey = if compact { rd16(data, epos)? as usize } else { rd32(data, epos + 4)? as usize };
                            let key = key_names.get(ekey).cloned().unwrap_or_default();
                            let res_id = (pkg_id << 24) | ((type_id as u32) << 16) | (entry_idx as u32);
                            let mut entry: Option<ResEntry> = None;
                            if compact {
                                let vtype = (eflags >> 8) as u8;
                                let vdata = rd32(data, epos + 4)?;
                                entry = Some(ResEntry { res_id, res_type: vtype, data: vdata, string: None, bag: None, flags: eflags, key });
                            } else if esize >= 8 && epos + esize + 8 <= cend {
                                if eflags & ENTRY_FLAG_COMPLEX != 0 {
                                    let parent = rd32(data, epos + 8)?;
                                    let count = rd32(data, epos + 12)? as usize;
                                    let mut items = Vec::new();
                                    let mut q = epos + 16;
                                    for _ in 0..count {
                                        if q + 12 > cend { break; }
                                        let aname = rd32(data, q)?;
                                        let vtype = data[q + 7];
                                        let vdata = rd32(data, q + 8)?;
                                        items.push((aname, ResValue { res_type: vtype, data: vdata, string: None }));
                                        q += 12;
                                    }
                                    entry = Some(ResEntry { res_id, res_type: 0, data: 0, string: None, bag: Some(ResBag { parent, items }), flags: eflags, key });
                                } else {
                                    let vtype = data[epos + esize + 3];
                                    let vdata = rd32(data, epos + esize + 4)?;
                                    entry = Some(ResEntry { res_id, res_type: vtype, data: vdata, string: None, bag: None, flags: eflags, key });
                                }
                            }
                            if let Some(e) = entry {
                                let prev = best_score.get(&res_id).copied();
                                if prev.map(|p| sc > p).unwrap_or(true) {
                                    best_score.insert(res_id, sc);
                                    entries.insert(res_id, ResValue { res_type: e.res_type, data: e.data, string: e.string.clone() });
                                    full.insert(res_id, e);
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
        }
        let _ = RES_TABLE_TYPE_SPEC_TYPE;
        pos += csize;
    }
    Ok(ResPackage { id: pkg_id, name, type_names, key_names, entries, full })
}

pub fn parse_arsc(data: &[u8]) -> ApkResult<ResTable> {
    if data.len() < 12 { return err("arsc: too small"); }
    let typ = rd16(data, 0)?;
    let hsize = rd16(data, 2)? as usize;
    let size = rd32(data, 4)? as usize;
    if typ != RES_TABLE_TYPE || size > data.len() { return err("arsc: bad header"); }
    let mut strings = Vec::new();
    let mut packages = Vec::new();
    let mut pos = hsize;
    while pos + 8 <= size {
        let ctyp = rd16(data, pos)?;
        let chsize = rd16(data, pos + 2)? as usize;
        let csize = rd32(data, pos + 4)? as usize;
        if csize < chsize || pos + csize > data.len() { return err("arsc: chunk oob"); }
        match ctyp {
            RES_STRING_POOL_TYPE => { strings = parse_string_pool(data, pos)?.strings; }
            RES_TABLE_PACKAGE_TYPE => {
                if let Ok(p) = parse_package(data, pos, chsize, csize) { packages.push(p); }
            }
            _ => {}
        }
        pos += csize;
    }
    Ok(ResTable { strings, packages })
}

impl ResTable {
    pub fn package_of(&self, res_id: u32) -> Option<&ResPackage> {
        let pid = res_id >> 24;
        self.packages.iter().find(|p| p.id == pid).or_else(|| self.packages.first())
    }

    /// Resolve a string resource id (0x7f......), following references.
    pub fn get_string(&self, res_id: u32) -> Option<String> {
        let e = self.get_entry(res_id)?;
        if e.res_type == TYPE_STRING {
            return self.strings.get(e.data as usize).cloned();
        }
        if e.res_type == TYPE_REFERENCE && e.data != res_id {
            return self.get_string(e.data);
        }
        None
    }

    pub fn get_value(&self, res_id: u32) -> Option<&ResValue> {
        let p = self.package_of(res_id)?;
        p.entries.get(&res_id)
    }

    pub fn get_entry(&self, res_id: u32) -> Option<&ResEntry> {
        let p = self.package_of(res_id)?;
        p.full.get(&res_id)
    }

    pub fn type_name(&self, res_id: u32) -> String {
        let p = match self.package_of(res_id) { Some(p) => p, None => return String::new() };
        let tid = ((res_id >> 16) & 0xff) as usize;
        if tid >= 1 && tid <= p.type_names.len() { p.type_names[tid - 1].clone() } else { String::new() }
    }

    pub fn entry_name(&self, res_id: u32) -> String {
        self.get_entry(res_id).map(|e| e.key.clone()).unwrap_or_default()
    }

    /// All resource ids whose value is a file path string ("res/...").
    pub fn file_entries(&self) -> Vec<(u32, String)> {
        let mut out = Vec::new();
        for p in &self.packages {
            for (id, e) in p.full.iter() {
                if e.res_type == TYPE_STRING {
                    if let Some(s) = self.strings.get(e.data as usize) {
                        if s.starts_with("res/") { out.push((*id, s.clone())); }
                    }
                }
            }
        }
        out
    }
}
