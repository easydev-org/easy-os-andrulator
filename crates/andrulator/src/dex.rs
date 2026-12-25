//! DEX file parser (subset sufficient for the andrulator VM).
//!
//! Parses the DEX container into owned tables: strings, types, protos, fields,
//! methods, class definitions and per-method code items.  No JVM class files
//! are involved: APKs ship DEX produced by d8/r8 from the Kotlin toolchain.

use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct DexError(pub String);

pub type DexResult<T> = Result<T, DexError>;

fn err<T>(msg: &str) -> DexResult<T> {
    Err(DexError(String::from(msg)))
}

#[derive(Debug, Clone)]
pub struct Proto {
    pub shorty: String,
    pub ret: String,
    pub params: Vec<String>,
}

impl Proto {
    pub fn key(&self, name: &str) -> String {
        let mut s = String::from(name);
        s.push('(');
        for p in &self.params {
            s.push_str(p);
        }
        s.push(')');
        s.push_str(&self.ret);
        s
    }
    /// Number of register words taken by the parameters.
    pub fn param_words(&self) -> usize {
        self.params.iter().map(|p| if p == "J" || p == "D" { 2 } else { 1 }).sum()
    }
}

#[derive(Debug, Clone)]
pub struct FieldId {
    pub class: String,
    pub typ: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct MethodId {
    pub class: String,
    pub name: String,
    pub proto: Proto,
}

#[derive(Debug, Clone)]
pub struct TryItem {
    pub start_addr: u32,
    pub insn_count: u16,
    /// (type descriptor or None, handler addr).  `None` means catch-all.
    pub handlers: Vec<(Option<String>, u32)>,
}

#[derive(Debug, Clone)]
pub struct CodeItem {
    pub registers_size: u16,
    pub ins_size: u16,
    pub outs_size: u16,
    pub insns: Vec<u16>,
    pub tries: Vec<TryItem>,
}

#[derive(Debug, Clone)]
pub struct EncodedField {
    pub field_idx: u32,
    pub access: u32,
}

#[derive(Debug, Clone)]
pub struct EncodedMethod {
    pub method_idx: u32,
    pub access: u32,
    pub code: Option<CodeItem>,
}

#[derive(Debug, Clone)]
pub struct Annotation {
    /// 0 = build, 1 = runtime, 2 = system
    pub visibility: u8,
    pub type_desc: String,
    pub elements: Vec<(String, EncodedValue)>,
}

#[derive(Debug, Clone)]
pub enum EncodedValue {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(String),
    /// enum / field / method / type reference (kept as its descriptor)
    Type(String),
    Null,
    Bool(bool),
    Enum(String, String),
    Array(Vec<EncodedValue>),
    Annotation(Annotation),
    Other,
}

#[derive(Debug, Clone)]
pub struct ClassDef {
    pub class: String,
    pub access: u32,
    pub superclass: Option<String>,
    pub interfaces: Vec<String>,
    pub source_file: Option<String>,
    pub static_fields: Vec<EncodedField>,
    pub static_values: Vec<EncodedValue>,
    pub instance_fields: Vec<EncodedField>,
    pub direct_methods: Vec<EncodedMethod>,
    pub virtual_methods: Vec<EncodedMethod>,
    /// Runtime/build annotations on the class itself (including system
    /// annotations such as dalvik/annotation/AnnotationDefault).
    pub annotations: Vec<Annotation>,
    /// method_idx -> annotations
    pub method_annotations: Vec<(u32, Vec<Annotation>)>,
    /// field_idx -> annotations
    pub field_annotations: Vec<(u32, Vec<Annotation>)>,
}

pub struct Dex {
    /// True for the generated Android ABI overlay DEX: classes/members it
    /// declares are resolvable, but their bodies delegate to the VM's
    /// generic Android stub (type-appropriate defaults) instead of the
    /// minimal placeholder bytecode (e.g. interpolation returns 0 from the
    /// generic stub as before, while constructors remain no-ops).
    pub overlay: bool,
    pub version: String,
    pub strings: Vec<String>,
    pub types: Vec<String>,
    pub protos: Vec<Proto>,
    pub fields: Vec<FieldId>,
    pub methods: Vec<MethodId>,
    pub classes: Vec<ClassDef>,
}

fn rd_u16(d: &[u8], off: usize) -> DexResult<u16> {
    if off + 2 > d.len() { return err("dex: u16 out of bounds"); }
    Ok(u16::from_le_bytes([d[off], d[off + 1]]))
}
fn rd_u32(d: &[u8], off: usize) -> DexResult<u32> {
    if off + 4 > d.len() { return err("dex: u32 out of bounds"); }
    Ok(u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]]))
}

fn uleb(d: &[u8], pos: &mut usize) -> DexResult<u32> {
    let mut result: u32 = 0;
    let mut shift = 0;
    for _ in 0..5 {
        if *pos >= d.len() { return err("dex: uleb128 truncated"); }
        let b = d[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as u32) << shift;
        if b & 0x80 == 0 { return Ok(result); }
        shift += 7;
    }
    err("dex: uleb128 too long")
}

fn sleb(d: &[u8], pos: &mut usize) -> DexResult<i32> {
    let mut result: i32 = 0;
    let mut shift = 0;
    let mut b;
    loop {
        if *pos >= d.len() { return err("dex: sleb128 truncated"); }
        b = d[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as i32) << shift;
        shift += 7;
        if b & 0x80 == 0 { break; }
        if shift >= 35 { return err("dex: sleb128 too long"); }
    }
    if shift < 32 && (b & 0x40) != 0 {
        result |= !0i32 << shift;
    }
    Ok(result)
}

/// Decode a DEX MUTF-8 string (possibly CESU-8 surrogate pairs) to UTF-8.
pub fn mutf8_to_utf8(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    let mut pending_high: Option<u32> = None;
    while i < bytes.len() {
        let b = bytes[i];
        let cp: u32;
        if b == 0 {
            break;
        } else if b < 0x80 {
            cp = b as u32;
            i += 1;
        } else if b & 0xe0 == 0xc0 {
            if i + 1 >= bytes.len() { break; }
            cp = (((b & 0x1f) as u32) << 6) | ((bytes[i + 1] & 0x3f) as u32);
            i += 2;
        } else if b & 0xf0 == 0xe0 {
            if i + 2 >= bytes.len() { break; }
            cp = (((b & 0x0f) as u32) << 12)
                | (((bytes[i + 1] & 0x3f) as u32) << 6)
                | ((bytes[i + 2] & 0x3f) as u32);
            i += 3;
        } else if b & 0xf8 == 0xf0 {
            if i + 3 >= bytes.len() { break; }
            cp = (((b & 0x07) as u32) << 18)
                | (((bytes[i + 1] & 0x3f) as u32) << 12)
                | (((bytes[i + 2] & 0x3f) as u32) << 6)
                | ((bytes[i + 3] & 0x3f) as u32);
            i += 4;
        } else {
            i += 1;
            continue;
        }
        let ch = if (0xd800..0xdc00).contains(&cp) {
            pending_high = Some(cp);
            continue;
        } else if (0xdc00..0xe000).contains(&cp) {
            let hi = match pending_high.take() { Some(h) => h, None => { continue; } };
            let combined = 0x10000 + ((hi - 0xd800) << 10) + (cp - 0xdc00);
            match char::from_u32(combined) { Some(c) => c, None => '\u{fffd}' }
        } else {
            let _ = pending_high.take();
            match char::from_u32(cp) { Some(c) => c, None => '\u{fffd}' }
        };
        out.push(ch);
    }
    out
}

impl Dex {
    pub fn parse(data: &[u8]) -> DexResult<Dex> {
        if data.len() < 0x70 { return err("dex: too small"); }
        if &data[0..4] != b"dex\n" || data[7] != 0 { return err("dex: bad magic"); }
        let version = String::from_utf8_lossy(&data[4..7]).into_owned();
        // Generated ABI overlay DEX (tools/abi/gen_overlay.py) carries a marker
        // in its source_file/extra: detected via the dex magic version suffix?
        // Use header bytes 0x6c..? No: detect by a dedicated marker string in
        // the string table is unreliable. Instead parse() leaves overlay=false
        // and the loader (apkrun/server) sets it when ANDR_ABI_OVERLAY path.
        let _ = &version;
        let endian = rd_u32(data, 0x28)?;
        if endian != 0x1234_5678 { return err("dex: bad endian tag"); }
        let file_size = rd_u32(data, 0x20)? as usize;
        if file_size > data.len() { return err("dex: file size exceeds buffer"); }
        let header_size = rd_u32(data, 0x24)?;
        if header_size != 0x70 { return err("dex: unexpected header size"); }

        let string_ids_size = rd_u32(data, 0x38)? as usize;
        let string_ids_off = rd_u32(data, 0x3c)? as usize;
        let type_ids_size = rd_u32(data, 0x40)? as usize;
        let type_ids_off = rd_u32(data, 0x44)? as usize;
        let proto_ids_size = rd_u32(data, 0x48)? as usize;
        let proto_ids_off = rd_u32(data, 0x4c)? as usize;
        let field_ids_size = rd_u32(data, 0x50)? as usize;
        let field_ids_off = rd_u32(data, 0x54)? as usize;
        let method_ids_size = rd_u32(data, 0x58)? as usize;
        let method_ids_off = rd_u32(data, 0x5c)? as usize;
        let class_defs_size = rd_u32(data, 0x60)? as usize;
        let class_defs_off = rd_u32(data, 0x64)? as usize;

        let mut strings = Vec::with_capacity(string_ids_size);
        for i in 0..string_ids_size {
            let off = rd_u32(data, string_ids_off + i * 4)? as usize;
            if off >= data.len() { return err("dex: string_data off out of bounds"); }
            let mut p = off;
            let _utf16_len = uleb(data, &mut p)?;
            let start = p;
            while p < data.len() && data[p] != 0 { p += 1; }
            if p >= data.len() { return err("dex: unterminated string"); }
            strings.push(mutf8_to_utf8(&data[start..p]));
        }

        let mut types = Vec::with_capacity(type_ids_size);
        for i in 0..type_ids_size {
            let sidx = rd_u32(data, type_ids_off + i * 4)? as usize;
            let s = strings.get(sidx).ok_or_else(|| DexError(String::from("dex: type descriptor idx")))?;
            types.push(s.clone());
        }

        let mut protos = Vec::with_capacity(proto_ids_size);
        for i in 0..proto_ids_size {
            let base = proto_ids_off + i * 12;
            let shorty_idx = rd_u32(data, base)? as usize;
            let ret_idx = rd_u32(data, base + 4)? as usize;
            let params_off = rd_u32(data, base + 8)? as usize;
            let shorty = strings.get(shorty_idx).cloned().unwrap_or_else(|| String::from("?"));
            let ret = types.get(ret_idx).cloned().ok_or_else(|| DexError(String::from("dex: proto ret type")))?;
            let mut params = Vec::new();
            if params_off != 0 {
                let n = rd_u32(data, params_off)? as usize;
                for k in 0..n {
                    let tidx = rd_u16(data, params_off + 4 + k * 2)? as usize;
                    params.push(types.get(tidx).cloned().ok_or_else(|| DexError(String::from("dex: proto param type")))?);
                }
            }
            protos.push(Proto { shorty, ret, params });
        }

        let mut fields = Vec::with_capacity(field_ids_size);
        for i in 0..field_ids_size {
            let base = field_ids_off + i * 8;
            let cidx = rd_u16(data, base)? as usize;
            let tidx = rd_u16(data, base + 2)? as usize;
            let nidx = rd_u32(data, base + 4)? as usize;
            fields.push(FieldId {
                class: types.get(cidx).cloned().ok_or_else(|| DexError(String::from("dex: field class")))?,
                typ: types.get(tidx).cloned().ok_or_else(|| DexError(String::from("dex: field type")))?,
                name: strings.get(nidx).cloned().ok_or_else(|| DexError(String::from("dex: field name")))?,
            });
        }

        let mut methods = Vec::with_capacity(method_ids_size);
        for i in 0..method_ids_size {
            let base = method_ids_off + i * 8;
            let cidx = rd_u16(data, base)? as usize;
            let pidx = rd_u16(data, base + 2)? as usize;
            let nidx = rd_u32(data, base + 4)? as usize;
            methods.push(MethodId {
                class: types.get(cidx).cloned().ok_or_else(|| DexError(String::from("dex: method class")))?,
                name: strings.get(nidx).cloned().ok_or_else(|| DexError(String::from("dex: method name")))?,
                proto: protos.get(pidx).cloned().ok_or_else(|| DexError(String::from("dex: method proto")))?,
            });
        }

        let mut classes = Vec::with_capacity(class_defs_size);
        for i in 0..class_defs_size {
            let base = class_defs_off + i * 32;
            let class_idx = rd_u32(data, base)? as usize;
            let access = rd_u32(data, base + 4)?;
            let super_idx = rd_u32(data, base + 8)? as usize;
            let interfaces_off = rd_u32(data, base + 12)? as usize;
            let source_idx = rd_u32(data, base + 16)? as usize;
            let annotations_off = rd_u32(data, base + 20)? as usize;
            let class_data_off = rd_u32(data, base + 24)? as usize;
            let static_values_off = rd_u32(data, base + 28)? as usize;
            let class = types.get(class_idx).cloned().ok_or_else(|| DexError(String::from("dex: class def type")))?;
            let superclass = if super_idx == 0xffff_ffff {
                None
            } else {
                Some(types.get(super_idx).cloned().ok_or_else(|| DexError(String::from("dex: super type")))?)
            };
            let mut interfaces = Vec::new();
            if interfaces_off != 0 {
                let n = rd_u32(data, interfaces_off)? as usize;
                for k in 0..n {
                    let tidx = rd_u16(data, interfaces_off + 4 + k * 2)? as usize;
                    interfaces.push(types.get(tidx).cloned().ok_or_else(|| DexError(String::from("dex: interface type")))?);
                }
            }
            let source_file = if source_idx == 0xffff_ffff { None } else { strings.get(source_idx).cloned() };

            let mut static_fields = Vec::new();
            let mut instance_fields = Vec::new();
            let mut direct_methods = Vec::new();
            let mut virtual_methods = Vec::new();
            if class_data_off != 0 {
                let mut p = class_data_off;
                let n_static = uleb(data, &mut p)? as usize;
                let n_inst = uleb(data, &mut p)? as usize;
                let n_direct = uleb(data, &mut p)? as usize;
                let n_virtual = uleb(data, &mut p)? as usize;
                let mut idx = 0u32;
                for _ in 0..n_static {
                    let diff = uleb(data, &mut p)?;
                    idx += diff;
                    let access = uleb(data, &mut p)?;
                    static_fields.push(EncodedField { field_idx: idx, access });
                }
                idx = 0;
                for _ in 0..n_inst {
                    let diff = uleb(data, &mut p)?;
                    idx += diff;
                    let access = uleb(data, &mut p)?;
                    instance_fields.push(EncodedField { field_idx: idx, access });
                }
                idx = 0;
                for _ in 0..n_direct {
                    let diff = uleb(data, &mut p)?;
                    idx += diff;
                    let access = uleb(data, &mut p)?;
                    let code_off = uleb(data, &mut p)? as usize;
                    let code = if code_off == 0 { None } else { Some(parse_code(data, code_off, &types)?) };
                    direct_methods.push(EncodedMethod { method_idx: idx, access, code });
                }
                idx = 0;
                for _ in 0..n_virtual {
                    let diff = uleb(data, &mut p)?;
                    idx += diff;
                    let access = uleb(data, &mut p)?;
                    let code_off = uleb(data, &mut p)? as usize;
                    let code = if code_off == 0 { None } else { Some(parse_code(data, code_off, &types)?) };
                    virtual_methods.push(EncodedMethod { method_idx: idx, access, code });
                }
            }
            let mut static_values = Vec::new();
            if static_values_off != 0 && !static_fields.is_empty() {
                if let Ok(vals) = parse_encoded_array(data, static_values_off, &strings, &types, &fields, &methods) {
                    static_values = vals;
                    if static_values.len() > static_fields.len() { static_values.truncate(static_fields.len()); }
                }
            }
            let (annotations, method_annotations, field_annotations) = if annotations_off != 0 {
                parse_annotations_directory(data, annotations_off, &strings, &types, &fields, &methods).unwrap_or_default()
            } else { (Vec::new(), Vec::new(), Vec::new()) };
            classes.push(ClassDef {
                class, access, superclass, interfaces, source_file,
                static_fields, static_values, instance_fields, direct_methods, virtual_methods,
                annotations, method_annotations, field_annotations,
            });
        }

        Ok(Dex { overlay: false, version, strings, types, protos, fields, methods, classes })
    }

    pub fn class_def(&self, desc: &str) -> Option<&ClassDef> {
        self.classes.iter().find(|c| c.class == desc)
    }

    pub fn method(&self, idx: u32) -> Option<&MethodId> {
        self.methods.get(idx as usize)
    }

    pub fn field(&self, idx: u32) -> Option<&FieldId> {
        self.fields.get(idx as usize)
    }
}

fn parse_code(data: &[u8], off: usize, types: &[String]) -> DexResult<CodeItem> {
    let registers_size = rd_u16(data, off)?;
    let ins_size = rd_u16(data, off + 2)?;
    let outs_size = rd_u16(data, off + 4)?;
    let tries_size = rd_u16(data, off + 6)? as usize;
    let _debug_info_off = rd_u32(data, off + 8)?;
    let insns_size = rd_u32(data, off + 12)? as usize;
    let insns_off = off + 16;
    if insns_off + insns_size * 2 > data.len() { return err("dex: insns out of bounds"); }
    let mut insns = Vec::with_capacity(insns_size);
    for i in 0..insns_size {
        insns.push(rd_u16(data, insns_off + i * 2)?);
    }
    let mut p = insns_off + insns_size * 2;
    if tries_size != 0 && insns_size % 2 == 1 { p += 2; }
    let mut tries = Vec::with_capacity(tries_size);
    let try_base = p;
    let handler_base = try_base + tries_size * 8;
    for i in 0..tries_size {
        let base = try_base + i * 8;
        let start_addr = rd_u32(data, base)?;
        let insn_count = rd_u16(data, base + 4)?;
        let handler_off = rd_u16(data, base + 6)? as usize;
        let mut hp = handler_base + handler_off;
        let size = sleb(data, &mut hp)?;
        let mut handlers = Vec::new();
        let n = if size < 0 { (-size) as usize } else { size as usize };
        for _ in 0..n {
            let type_idx = uleb(data, &mut hp)?;
            let addr = uleb(data, &mut hp)?;
            let typ = types.get(type_idx as usize).cloned();
            handlers.push((typ, addr));
        }
        if size <= 0 {
            let addr = uleb(data, &mut hp)?;
            handlers.push((None, addr));
        }
        tries.push(TryItem { start_addr, insn_count, handlers });
    }
    Ok(CodeItem { registers_size, ins_size, outs_size, insns, tries })
}


fn parse_annotation_item(
    data: &[u8], off: usize,
    strings: &[String], types: &[String], fields: &[FieldId], methods: &[MethodId],
) -> DexResult<Annotation> {
    let mut p = off;
    if p >= data.len() { return err("dex: annotation item eof"); }
    let visibility = data[p]; p += 1;
    let tid = uleb(data, &mut p)? as usize;
    let n = uleb(data, &mut p)? as usize;
    let mut elements = Vec::new();
    for _ in 0..n.min(4096) {
        let name_idx = uleb(data, &mut p)? as usize;
        let v = parse_encoded_value(data, &mut p, strings, types, fields, methods, 0)?;
        elements.push((strings.get(name_idx).cloned().unwrap_or_default(), v));
    }
    Ok(Annotation {
        visibility,
        type_desc: types.get(tid).cloned().unwrap_or_default(),
        elements,
    })
}

fn parse_annotation_set(
    data: &[u8], off: usize,
    strings: &[String], types: &[String], fields: &[FieldId], methods: &[MethodId],
) -> DexResult<Vec<Annotation>> {
    if off == 0 { return Ok(Vec::new()); }
    let size = rd_u32(data, off)? as usize;
    let mut out = Vec::new();
    for i in 0..size.min(4096) {
        let aoff = rd_u32(data, off + 4 + i * 4)? as usize;
        out.push(parse_annotation_item(data, aoff, strings, types, fields, methods)?);
    }
    Ok(out)
}

fn parse_annotations_directory(
    data: &[u8], off: usize,
    strings: &[String], types: &[String], fields: &[FieldId], methods: &[MethodId],
) -> DexResult<(Vec<Annotation>, Vec<(u32, Vec<Annotation>)>, Vec<(u32, Vec<Annotation>)>)> {
    let class_ann_off = rd_u32(data, off)? as usize;
    let fields_size = rd_u32(data, off + 4)? as usize;
    let methods_size = rd_u32(data, off + 8)? as usize;
    let class_anns = parse_annotation_set(data, class_ann_off, strings, types, fields, methods)?;
    let mut field_anns = Vec::new();
    let mut p = off + 16;
    for _ in 0..fields_size.min(65536) {
        let fidx = rd_u32(data, p)?;
        let aoff = rd_u32(data, p + 4)? as usize;
        p += 8;
        let anns = parse_annotation_set(data, aoff, strings, types, fields, methods)?;
        if !anns.is_empty() { field_anns.push((fidx, anns)); }
    }
    let mut method_anns = Vec::new();
    for _ in 0..methods_size.min(65536) {
        let midx = rd_u32(data, p)?;
        let aoff = rd_u32(data, p + 4)? as usize;
        p += 8;
        let anns = parse_annotation_set(data, aoff, strings, types, fields, methods)?;
        if !anns.is_empty() { method_anns.push((midx, anns)); }
    }
    Ok((class_anns, method_anns, field_anns))
}

fn parse_encoded_array(
    data: &[u8], off: usize,
    strings: &[String], types: &[String], fields: &[FieldId], methods: &[MethodId],
) -> DexResult<Vec<EncodedValue>> {
    let mut p = off;
    let n = uleb(data, &mut p)? as usize;
    let mut out = Vec::with_capacity(n.min(65536));
    for _ in 0..n {
        out.push(parse_encoded_value(data, &mut p, strings, types, fields, methods, 0)?);
    }
    Ok(out)
}

fn read_le_fixed(data: &[u8], p: &mut usize, count: usize) -> DexResult<u64> {
    if *p + count > data.len() { return err("dex: encoded value truncated"); }
    let mut v = 0u64;
    for i in 0..count { v |= (data[*p + i] as u64) << (8 * i); }
    *p += count;
    Ok(v)
}

fn parse_encoded_value(
    data: &[u8], p: &mut usize,
    strings: &[String], types: &[String], fields: &[FieldId], methods: &[MethodId],
    depth: usize,
) -> DexResult<EncodedValue> {
    if depth > 16 { return err("dex: encoded value nesting too deep"); }
    if *p >= data.len() { return err("dex: encoded value eof"); }
    let hdr = data[*p]; *p += 1;
    let vtype = hdr & 0x1f;
    let arg = (hdr >> 5) as usize;
    Ok(match vtype {
        0x00 => { // byte
            let v = read_le_fixed(data, p, arg + 1)? as i8;
            EncodedValue::Int(v as i32)
        }
        0x02 => { // short
            let v = read_le_fixed(data, p, arg + 1)? as i16;
            EncodedValue::Int(v as i32)
        }
        0x03 => { // char
            let v = read_le_fixed(data, p, arg + 1)? as u16;
            EncodedValue::Int(v as i32)
        }
        0x04 => { // int
            let bits = (arg + 1) * 8;
            let mut v = read_le_fixed(data, p, arg + 1)?;
            if bits < 64 && (v & (1u64 << (bits - 1))) != 0 { v |= !0u64 << bits; }
            EncodedValue::Int(v as i32)
        }
        0x06 => { // long
            let bits = (arg + 1) * 8;
            let mut v = read_le_fixed(data, p, arg + 1)?;
            if bits < 64 && (v & (1u64 << (bits - 1))) != 0 { v |= !0u64 << bits; }
            EncodedValue::Long(v as i64)
        }
        0x10 => { // float: little-endian bytes, right-zero-extended (higher bytes are zero)
            let raw = read_le_fixed(data, p, arg + 1)? as u32;
            EncodedValue::Float(f32::from_bits(raw))
        }
        0x11 => { // double
            let raw = read_le_fixed(data, p, arg + 1)?;
            EncodedValue::Double(f64::from_bits(raw))
        }
        0x17 => { // string index
            let idx = read_le_fixed(data, p, arg + 1)? as usize;
            EncodedValue::String(strings.get(idx).cloned().unwrap_or_default())
        }
        0x18 => { // type index
            let idx = read_le_fixed(data, p, arg + 1)? as usize;
            EncodedValue::Type(types.get(idx).cloned().unwrap_or_default())
        }
        0x19 => { // field index
            let idx = read_le_fixed(data, p, arg + 1)? as usize;
            EncodedValue::Type(fields.get(idx).map(|f| { let mut s = String::new(); s.push_str(&f.class); s.push_str(&f.name); s }).unwrap_or_default())
        }
        0x15 | 0x16 => { // method_type / method_handle: skip index
            let _idx = read_le_fixed(data, p, arg + 1)?;
            EncodedValue::Other
        }
        0x1a => { // method index
            let idx = read_le_fixed(data, p, arg + 1)? as usize;
            EncodedValue::Type(methods.get(idx).map(|m| { let mut s = String::new(); s.push_str(&m.class); s.push_str(&m.name); s }).unwrap_or_default())
        }
        0x1b => { // enum: field index
            let idx = read_le_fixed(data, p, arg + 1)? as usize;
            match fields.get(idx) {
                Some(f) => EncodedValue::Enum(f.class.clone(), f.name.clone()),
                None => EncodedValue::Other,
            }
        }
        0x1c => { // array
            let n = uleb(data, p)? as usize;
            let mut out = Vec::with_capacity(n.min(4096));
            for _ in 0..n.min(4096) {
                out.push(parse_encoded_value(data, p, strings, types, fields, methods, depth + 1)?);
            }
            EncodedValue::Array(out)
        }
        0x1d => { // annotation
            let tid = uleb(data, p)? as usize;
            let n = uleb(data, p)? as usize;
            let mut elements = Vec::new();
            for _ in 0..n.min(4096) {
                let name_idx = uleb(data, p)? as usize;
                let v = parse_encoded_value(data, p, strings, types, fields, methods, depth + 1)?;
                elements.push((strings.get(name_idx).cloned().unwrap_or_default(), v));
            }
            EncodedValue::Annotation(Annotation {
                visibility: 0,
                type_desc: types.get(tid).cloned().unwrap_or_default(),
                elements,
            })
        }
        0x1e => EncodedValue::Null,
        0x1f => EncodedValue::Bool(arg != 0),
        _ => return err("dex: unknown encoded value type"),
    })
}

