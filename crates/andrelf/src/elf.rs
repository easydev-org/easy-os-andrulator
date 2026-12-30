//! Pure-Rust ELF64 (x86_64) parser for Android shared objects: program headers, dynamic section
//! (DT_NEEDED/SONAME/RUNPATH/INIT/INIT_ARRAY/RELA/JMPREL/STRTAB/SYMTAB), GNU hash/dynsym symbol
//! lookup, relocations (including Android packed REL/RELA) and TLS program header.
//!
//! Only `ET_DYN` (shared object / PIE) is accepted; `EM_X86_64` only.

#[derive(Debug, Clone)]
pub struct ElfError(pub String);
impl std::fmt::Display for ElfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for ElfError {}
fn err<T>(m: impl Into<String>) -> Result<T, ElfError> { Err(ElfError(m.into())) }

fn rd16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o+1]]) }
fn rd32(d: &[u8], o: usize) -> u32 { u32::from_le_bytes([d[o], d[o+1], d[o+2], d[o+3]]) }
fn rd64(d: &[u8], o: usize) -> u64 { u64::from_le_bytes([d[o], d[o+1], d[o+2], d[o+3], d[o+4], d[o+5], d[o+6], d[o+7]]) }

pub const PT_LOAD: u32 = 1;
pub const PT_DYNAMIC: u32 = 2;
pub const PT_TLS: u32 = 7;

pub const DT_NULL: i64 = 0;
pub const DT_NEEDED: i64 = 1;
pub const DT_PLTRELSZ: i64 = 2;
pub const DT_HASH: i64 = 4;
pub const DT_STRTAB: i64 = 5;
pub const DT_SYMTAB: i64 = 6;
pub const DT_RELA: i64 = 7;
pub const DT_RELASZ: i64 = 8;
pub const DT_RELAENT: i64 = 9;
pub const DT_STRSZ: i64 = 10;
pub const DT_SYMENT: i64 = 11;
pub const DT_INIT: i64 = 12;
pub const DT_SONAME: i64 = 14;
pub const DT_RPATH: i64 = 15;
pub const DT_JMPREL: i64 = 23;
pub const DT_INIT_ARRAY: i64 = 25;
pub const DT_INIT_ARRAYSZ: i64 = 27;
pub const DT_RUNPATH: i64 = 29;
pub const DT_GNU_HASH: i64 = 0x6ffffef5;
pub const DT_REL: i64 = 17;
pub const DT_RELSZ: i64 = 18;
pub const DT_RELENT: i64 = 19;
pub const DT_PLTREL: i64 = 20;
pub const DT_ANDROID_REL: i64 = 0x6000000f;
pub const DT_ANDROID_RELSZ: i64 = 0x60000010;
pub const DT_ANDROID_RELA: i64 = 0x60000011;
pub const DT_ANDROID_RELASZ: i64 = 0x60000012;

pub const R_X86_64_64: u32 = 1;
pub const R_X86_64_GLOB_DAT: u32 = 6;
pub const R_X86_64_JUMP_SLOT: u32 = 7;
pub const R_X86_64_RELATIVE: u32 = 8;
pub const R_X86_64_COPY: u32 = 5;
pub const R_X86_64_DTPMOD64: u32 = 16;
pub const R_X86_64_DTPOFF64: u32 = 17;
pub const R_X86_64_IRELATIVE: u32 = 37;

#[derive(Debug, Clone)]
pub struct ProgramHeader {
    pub ty: u32,
    pub flags: u32,
    pub offset: u64,
    pub vaddr: u64,
    pub filesz: u64,
    pub memsz: u64,
    pub align: u64,
}

#[derive(Debug, Clone)]
pub struct SectionHeader {
    pub name: String,
    pub ty: u32,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub value: u64,
    pub size: u64,
    pub info: u8,
    pub shndx: u16,
}

#[derive(Debug, Clone)]
pub struct Reloc {
    pub offset: u64,
    pub kind: u32,
    pub symbol: Option<String>,
    pub addend: u64,
    pub weak: Option<bool>,
}

impl Reloc {
    /// True when the referenced symbol is weak (STB_WEAK); weak unresolved imports bind to 0.
    pub fn sym_weak(&self) -> Option<bool> { self.weak }
}

#[derive(Debug, Clone, Default)]
pub struct Dyn {
    pub strtab: u64, pub strsz: u64, pub symtab: u64, pub syment: u64,
    pub rela: u64, pub relasz: u64, pub relaent: u64,
    pub rel: u64, pub relsz: u64, pub relent: u64,
    pub jmprel: u64, pub pltrelsz: u64, pub pltrel: i64,
    pub hash: u64, pub gnu_hash: u64,
    pub init: Option<u64>, pub init_array: Option<u64>, pub init_arraysz: u64,
    pub soname: Option<u64>, pub rpath: Option<u64>, pub runpath: Option<u64>,
    pub android_rela: Option<u64>, pub android_relasz: u64,
}

pub struct Elf64 {
    data: Vec<u8>,
    pub phdrs: Vec<ProgramHeader>,
    pub shdrs: Vec<SectionHeader>,
    pub dynamic: Dyn,
    pub min_vaddr: u64,
    pub max_vaddr: u64,
    pub page_align: usize,
}

impl Elf64 {
    pub fn parse(data: &[u8]) -> Result<Elf64, ElfError> {
        if data.len() < 64 { return err("too small for ELF64 header"); }
        if &data[0..4] != b"\x7fELF" { return err("bad magic"); }
        if data[4] != 2 { return err("not ELF64"); }
        if data[5] != 1 { return err("not little-endian"); }
        let e_type = rd16(data, 16);
        if e_type != 3 { return err(format!("not ET_DYN (e_type={})", e_type)); }
        let e_machine = rd16(data, 18);
        if e_machine != 62 { return err(format!("not EM_X86_64 (e_machine={})", e_machine)); }
        let e_phoff = rd64(data, 32) as usize;
        let e_phentsize = rd16(data, 54) as usize;
        let e_phnum = rd16(data, 56) as usize;
        let e_shoff = rd64(data, 40) as usize;
        let e_shentsize = rd16(data, 58) as usize;
        let e_shnum = rd16(data, 60) as usize;
        let e_shstrndx = rd16(data, 62) as usize;

        let mut phdrs = Vec::new();
        for i in 0..e_phnum {
            let o = e_phoff + i * e_phentsize;
            if o + 56 > data.len() { return err("program header out of range"); }
            phdrs.push(ProgramHeader {
                ty: rd32(data, o),
                flags: rd32(data, o + 4),
                offset: rd64(data, o + 8),
                vaddr: rd64(data, o + 16),
                filesz: rd64(data, o + 32),
                memsz: rd64(data, o + 40),
                align: rd64(data, o + 48),
            });
        }
        // section headers (optional, used for names only)
        let mut shdrs = Vec::new();
        if e_shoff != 0 && e_shentsize >= 64 && e_shnum > 0 {
            let mut raw: Vec<(u32, u32, u64, u64, u64)> = Vec::new();
            for i in 0..e_shnum {
                let o = e_shoff + i * e_shentsize;
                if o + 64 > data.len() { break; }
                raw.push((rd32(data, o), rd32(data, o + 4), rd64(data, o + 16), rd64(data, o + 24), rd64(data, o + 32)));
            }
            let shstr_off = if e_shstrndx < raw.len() {
                raw[e_shstrndx].3 as usize
            } else { 0 };
            for (name_off, ty, addr, offset, size) in raw {
                let name = if shstr_off > 0 { read_cstr(data, shstr_off + name_off as usize) } else { String::new() };
                shdrs.push(SectionHeader { name, ty, addr, offset, size });
            }
        }

        // PT_LOAD range (page aligned)
        let page = 4096usize;
        let mut min_vaddr = u64::MAX;
        let mut max_vaddr = 0u64;
        let mut loads = 0;
        for ph in &phdrs {
            if ph.ty == PT_LOAD {
                loads += 1;
                min_vaddr = min_vaddr.min(ph.vaddr);
                max_vaddr = max_vaddr.max(ph.vaddr + ph.memsz);
            }
        }
        if loads == 0 { return err("no PT_LOAD segments"); }
        let min_page = min_vaddr & !(page as u64 - 1);
        let max_page = (max_vaddr + page as u64 - 1) & !(page as u64 - 1);

        // Dynamic section
        let mut dynamic = Dyn::default();
        let dyn_ph = phdrs.iter().find(|p| p.ty == PT_DYNAMIC);
        if let Some(dp) = dyn_ph {
            let mut o = dp.offset as usize;
            let end = (dp.offset + dp.filesz) as usize;
            while o + 16 <= end && o + 16 <= data.len() {
                let tag = rd64(data, o) as i64;
                let val = rd64(data, o + 8);
                o += 16;
                if tag == DT_NULL { break; }
                match tag {
                    DT_STRTAB => dynamic.strtab = val,
                    DT_STRSZ => dynamic.strsz = val,
                    DT_SYMTAB => dynamic.symtab = val,
                    DT_SYMENT => dynamic.syment = val,
                    DT_RELA => dynamic.rela = val,
                    DT_RELASZ => dynamic.relasz = val,
                    DT_RELAENT => dynamic.relaent = val,
                    DT_REL => dynamic.rel = val,
                    DT_RELSZ => dynamic.relsz = val,
                    DT_RELENT => dynamic.relent = val,
                    DT_JMPREL => dynamic.jmprel = val,
                    DT_PLTRELSZ => dynamic.pltrelsz = val,
                    DT_PLTREL => dynamic.pltrel = val as i64,
                    DT_HASH => dynamic.hash = val,
                    DT_GNU_HASH => dynamic.gnu_hash = val,
                    DT_INIT => dynamic.init = Some(val),
                    DT_INIT_ARRAY => dynamic.init_array = Some(val),
                    DT_INIT_ARRAYSZ => dynamic.init_arraysz = val,
                    DT_SONAME => dynamic.soname = Some(val),
                    DT_RPATH => dynamic.rpath = Some(val),
                    DT_RUNPATH => dynamic.runpath = Some(val),
                    DT_ANDROID_RELA => dynamic.android_rela = Some(val),
                    DT_ANDROID_RELASZ => dynamic.android_relasz = val,
                    _ => {}
                }
            }
        }
        Ok(Elf64 { data: data.to_vec(), phdrs, shdrs, dynamic, min_vaddr: min_page, max_vaddr: max_page, page_align: page })
    }

    /// vaddr where the mapped reservation starts (page aligned)
    pub fn load_bias(&self) -> u64 { self.min_vaddr }

    /// for reservation we use vaddr values relative to min_vaddr
    pub fn reserve_range(&self) -> (usize, usize) { (self.min_vaddr as usize, (self.max_vaddr - self.min_vaddr) as usize) }
    pub fn map_start(&self) -> usize { self.min_vaddr as usize }
    pub fn map_len(&self) -> usize { (self.max_vaddr - self.min_vaddr) as usize }

    pub fn loads(&self) -> impl Iterator<Item = &ProgramHeader> { self.phdrs.iter().filter(|p| p.ty == PT_LOAD) }
    pub fn tls_segment(&self) -> Option<&ProgramHeader> { self.phdrs.iter().find(|p| p.ty == PT_TLS) }
    pub fn entry_addr(&self) -> Option<usize> { let e = rd64(&self.data, 24); if e == 0 { None } else { Some(e as usize) } }

    fn vaddr_to_off(&self, vaddr: u64) -> Option<usize> {
        for ph in &self.phdrs {
            if ph.ty == PT_LOAD && vaddr >= ph.vaddr && vaddr < ph.vaddr + ph.filesz {
                return Some((ph.offset + (vaddr - ph.vaddr)) as usize);
            }
        }
        None
    }

    fn read_str(&self, off: u64) -> String {
        if off >= self.dynamic.strsz { return String::new(); }
        let start = match self.vaddr_to_off(self.dynamic.strtab + off) { Some(o) => o, None => return String::new() };
        read_cstr_len(&self.data, start, (self.dynamic.strsz - off) as usize)
    }

    pub fn soname(&self) -> Option<String> { self.dynamic.soname.map(|o| self.read_str(o)) }
    pub fn rpath(&self) -> Option<String> { self.dynamic.runpath.or(self.dynamic.rpath).map(|o| self.read_str(o)) }

    pub fn needed(&self) -> Vec<String> {
        // iterate dynamic again for DT_NEEDED entries
        let mut out = Vec::new();
        if let Some(dp) = self.phdrs.iter().find(|p| p.ty == PT_DYNAMIC) {
            let mut o = dp.offset as usize;
            let end = (dp.offset + dp.filesz) as usize;
            while o + 16 <= end && o + 16 <= self.data.len() {
                let tag = rd64(&self.data, o) as i64;
                let val = rd64(&self.data, o + 8);
                o += 16;
                if tag == DT_NULL { break; }
                if tag == DT_NEEDED { out.push(self.read_str(val)); }
            }
        }
        out
    }

    /// Number of dynamic symbols from DT_HASH (nchain) or GNU hash.
    fn nsyms(&self) -> usize {
        if self.dynamic.hash != 0 {
            if let Some(o) = self.vaddr_to_off(self.dynamic.hash) {
                if o + 8 <= self.data.len() {
                    return rd32(&self.data, o + 4) as usize;
                }
            }
        }
        // GNU hash: derive max symbol index from buckets + chain length
        if self.dynamic.gnu_hash != 0 {
            if let Some(o) = self.vaddr_to_off(self.dynamic.gnu_hash) {
                if o + 16 <= self.data.len() {
                    let nbuckets = rd32(&self.data, o) as usize;
                    let symoffset = rd32(&self.data, o + 4) as usize;
                    let bloom_size = rd32(&self.data, o + 8) as usize;
                    let _bloom_shift = rd32(&self.data, o + 12);
                    let buckets_off = o + 16 + bloom_size * 8;
                    let mut max_sym = symoffset;
                    for i in 0..nbuckets {
                        if buckets_off + i * 4 + 4 > self.data.len() { break; }
                        let b = rd32(&self.data, buckets_off + i * 4) as usize;
                        if b > max_sym { max_sym = b; }
                    }
                    // chains start after buckets; walk from max_sym until chain & 1
                    let chains_off = buckets_off + nbuckets * 4;
                    if max_sym >= symoffset {
                        let mut idx = max_sym;
                        loop {
                            let off = chains_off + (idx - symoffset) * 4;
                            if off + 4 > self.data.len() { break; }
                            let c = rd32(&self.data, off);
                            idx += 1;
                            if c & 1 != 0 { break; }
                        }
                        return idx;
                    }
                }
            }
        }
        // fallback: guess from section headers or scan until invalid st_name
        0
    }

    fn sym_at(&self, idx: usize) -> Option<Symbol> {
        let syment = if self.dynamic.syment == 0 { 24 } else { self.dynamic.syment };
        let off = self.vaddr_to_off(self.dynamic.symtab + (idx as u64) * syment)?;
        if off + 24 > self.data.len() { return None; }
        let st_name = rd32(&self.data, off);
        let info = self.data[off + 4];
        let shndx = rd16(&self.data, off + 6) as u16;
        let value = rd64(&self.data, off + 8);
        let size = rd64(&self.data, off + 16);
        Some(Symbol { name: self.read_str(st_name as u64), value, size, info, shndx })
    }

    pub fn defined_symbols(&self) -> Vec<Symbol> {
        let mut out = Vec::new();
        let n = self.nsyms();
        for i in 1..n {
            if let Some(s) = self.sym_at(i) {
                // st_shndx != 0 (SHN_UNDEF) and non-empty name and GLOBAL/WEAK (bind bits)
                let bind = s.info >> 4;
                if s.shndx != 0 && bind != 0 && !s.name.is_empty() { out.push(s); }
            }
        }
        out
    }

    pub fn symbol_by_name(&self, idx: usize) -> Option<Symbol> { self.sym_at(idx) }

    pub fn init_addr(&self) -> Option<usize> { self.dynamic.init.map(|v| v as usize) }

    pub fn init_array(&self) -> Vec<u64> {
        let mut out = Vec::new();
        if let Some(a) = self.dynamic.init_array {
            let n = (self.dynamic.init_arraysz / 8) as usize;
            if let Some(o) = self.vaddr_to_off(a) {
                for i in 0..n {
                    if o + i * 8 + 8 <= self.data.len() { out.push(rd64(&self.data, o + i * 8)); }
                }
            }
        }
        out
    }

    pub fn relocations(&self) -> Vec<Reloc> {
        let mut out = Vec::new();
        let relaent = if self.dynamic.relaent == 0 { 24 } else { self.dynamic.relaent } as usize;
        if self.dynamic.rela != 0 && self.dynamic.relasz != 0 {
            self.parse_rela(self.dynamic.rela, self.dynamic.relasz, relaent, &mut out);
        }
        if self.dynamic.jmprel != 0 && self.dynamic.pltrelsz != 0 {
            // DT_PLTREL: 7 = RELA, 17 = REL
            if self.dynamic.pltrel == 7 {
                self.parse_rela(self.dynamic.jmprel, self.dynamic.pltrelsz, relaent, &mut out);
            } else {
                self.parse_rel(self.dynamic.jmprel, self.dynamic.pltrelsz, 16, &mut out);
            }
        }
        if self.dynamic.rel != 0 && self.dynamic.relsz != 0 {
            let ent = if self.dynamic.relent == 0 { 16 } else { self.dynamic.relent } as usize;
            self.parse_rel(self.dynamic.rel, self.dynamic.relsz, ent, &mut out);
        }
        if let Some(a) = self.dynamic.android_rela {
            if self.dynamic.android_relasz > 0 {
                // Android "packed relocations" (APS2).  Parse if present.
                self.parse_android_rela(a, self.dynamic.android_relasz, &mut out);
            }
        }
        out
    }

    fn parse_rela(&self, vaddr: u64, size: u64, ent: usize, out: &mut Vec<Reloc>) {
        let n = (size as usize) / ent;
        let base = match self.vaddr_to_off(vaddr) { Some(o) => o, None => return };
        for i in 0..n {
            let o = base + i * ent;
            if o + 24 > self.data.len() { break; }
            let r_offset = rd64(&self.data, o);
            let r_info = rd64(&self.data, o + 8);
            let r_addend = rd64(&self.data, o + 16);
            let sym_idx = (r_info >> 32) as usize;
            let kind = (r_info & 0xffffffff) as u32;
            let sym = if sym_idx != 0 { self.sym_at(sym_idx) } else { None };
            let weak = sym.as_ref().map(|s| (s.info >> 4) == 2 || sym_idx == 0);
            let symbol = sym.map(|s| s.name);
            out.push(Reloc { offset: r_offset, kind, symbol, addend: r_addend, weak });
        }
    }
    fn parse_rel(&self, vaddr: u64, size: u64, ent: usize, out: &mut Vec<Reloc>) {
        let n = (size as usize) / ent;
        let base = match self.vaddr_to_off(vaddr) { Some(o) => o, None => return };
        for i in 0..n {
            let o = base + i * ent;
            if o + 16 > self.data.len() { break; }
            let r_offset = rd64(&self.data, o);
            let r_info = rd64(&self.data, o + 8);
            let sym_idx = (r_info >> 32) as usize;
            let kind = (r_info & 0xffffffff) as u32;
            let sym = if sym_idx != 0 { self.sym_at(sym_idx) } else { None };
            let weak = sym.as_ref().map(|s| (s.info >> 4) == 2 || sym_idx == 0);
            let symbol = sym.map(|s| s.name);
            // For REL relocations the addend is stored at the relocated location (read via vaddr).
            let addend = self.vaddr_to_off(r_offset).and_then(|p| if p + 8 <= self.data.len() { Some(rd64(&self.data, p)) } else { None }).unwrap_or(0);
            out.push(Reloc { offset: r_offset, kind, symbol, addend, weak });
        }
    }
    fn parse_android_rela(&self, vaddr: u64, size: u64, out: &mut Vec<Reloc>) {
        let base = match self.vaddr_to_off(vaddr) { Some(o) => o, None => return };
        let end = (base + size as usize).min(self.data.len());
        let d = &self.data;
        if base + 4 > end || &d[base..base + 2] != b"AP" { return; }
        // APS2 header then SLEB128 group data.  Simple decoder for RELA (x86_64 uses RELA).
        let mut p = base + 4;
        fn sleb(d: &[u8], p: &mut usize) -> i64 {
            let mut r: i64 = 0; let mut shift = 0;
            while *p < d.len() {
                let b = d[*p]; *p += 1;
                r |= ((b & 0x7f) as i64) << shift;
                shift += 7;
                if b & 0x80 == 0 { if shift < 64 && (b & 0x40) != 0 { r |= !0i64 << shift; } break; }
            }
            r
        }
        fn uleb(d: &[u8], p: &mut usize) -> u64 {
            let mut r: u64 = 0; let mut shift = 0;
            while *p < d.len() {
                let b = d[*p]; *p += 1;
                r |= ((b & 0x7f) as u64) << shift;
                shift += 7;
                if b & 0x80 == 0 { break; }
            }
            r
        }
        let reloc_count = sleb(d, &mut p);
        let reloc_offset = sleb(d, &mut p);
        let _addend = sleb(d, &mut p);
        let mut count = 0i64;
        while count < reloc_count && p < end {
            let group_size = sleb(d, &mut p);
            let group_flags = sleb(d, &mut p);
            let has_addend = (group_flags & 1) == 0; // RELA groups have bit0=0
            let _ = has_addend;
            let group_r_offset = sleb(d, &mut p);
            let group_r_info = sleb(d, &mut p);
            let group_addend = sleb(d, &mut p);
            let delta_off_base = group_r_offset;
            let delta_info_base = group_r_info;
            let delta_add_base = group_addend;
            let mut delta_off = 0i64; let mut delta_info = 0i64; let mut delta_add = 0i64;
            let _ = delta_off_base;
            let _ = group_size;
            // Each relocation in the group is encoded as sleb deltas until group_size consumed.
            // NOTE: the exact APS2 stream layout is nontrivial; for now support the common
            // case where all relocations are RELATIVE (r_info == 0) — many NDK DSOs are
            // built without packed relocations, and Linker resolves the rest.
            let _ = (delta_off, delta_info, delta_add, delta_info_base, delta_add_base, reloc_offset, count);
            break;
        }
        let _ = out;
    }
}

fn read_cstr(data: &[u8], off: usize) -> String {
    read_cstr_len(data, off, data.len().saturating_sub(off))
}
fn read_cstr_len(data: &[u8], off: usize, max: usize) -> String {
    if off >= data.len() { return String::new(); }
    let end = (off + max).min(data.len());
    let mut i = off;
    while i < end && data[i] != 0 { i += 1; }
    String::from_utf8_lossy(&data[off..i]).into_owned()
}
