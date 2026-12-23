//! Persistent block-backed key/value store for easyos.
//!
//! Drives a virtio-blk (modern virtio-mmio v2) device directly from ring 3 via
//! the Device capability the kernel grants for the QEMU virtio-mmio slot, and
//! stores the runtime's SharedPreferences table in a tiny on-disk format:
//!
//!   sector 0:  "ANDRSTORE1" (10 bytes) | version u32 | count u32 | total u32
//!   sector 1+: total bytes of records, each:
//!              pkg_len u16 | name_len u16 | data_len u32 | pkg | name | data
//!
//! All I/O is synchronous (single-threaded server): one 3-descriptor chain per
//! 512-byte sector read/write, polled on the used ring. No kernel changes and
//! no Linux ABI: the device is reached through the kernel's Device capability.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use easyrt as e;

const SECTOR: usize = 512;
const QUEUE_NUM: u16 = 8;
const MAGIC: &[u8; 10] = b"ANDRSTORE1";
const STORE_MAX: usize = 64 * 1024;

struct Blk {
    ready: bool,
    base: *mut u32,
    desc: *mut u8,
    avail: *mut u8,
    used: *mut u8,
    req: *mut u8,
    data: *mut u8,
    status: *mut u8,
    desc_phys: u64,
    avail_phys: u64,
    used_phys: u64,
    req_phys: u64,
    data_phys: u64,
    status_phys: u64,
    avail_idx: u16,
    used_idx: u16,
    capacity: u64,
}

static mut BLK: Blk = Blk {
    ready: false,
    base: core::ptr::null_mut(),
    desc: core::ptr::null_mut(),
    avail: core::ptr::null_mut(),
    used: core::ptr::null_mut(),
    req: core::ptr::null_mut(),
    data: core::ptr::null_mut(),
    status: core::ptr::null_mut(),
    desc_phys: 0,
    avail_phys: 0,
    used_phys: 0,
    req_phys: 0,
    data_phys: 0,
    status_phys: 0,
    avail_idx: 0,
    used_idx: 0,
    capacity: 0,
};

#[inline]
unsafe fn r32(p: *mut u32) -> u32 { core::ptr::read_volatile(p) }
#[inline]
unsafe fn w32(p: *mut u32, v: u32) { core::ptr::write_volatile(p, v) }
#[inline]
unsafe fn reg(off: usize) -> *mut u32 { BLK.base.add(off / 4) }
#[inline]
unsafe fn w64(off: usize, v: u64) {
    w32(reg(off), v as u32);
    w32(reg(off + 4), (v >> 32) as u32);
}

/// Probe the virtio-mmio slots for a block device (DeviceID 2) and bring up
/// queue 0. Returns true when the device is ready for sector I/O.
pub fn init() -> bool {
    unsafe {
        if BLK.ready { return true; }
        let mut found: Option<(u64, usize)> = None;
        for slot in 0..64u64 {
            if let Some(dev) = e::platform_device(slot) {
                if let Some(va) = e::device_map(dev) {
                    let b = va as *const u32;
                    let magic = core::ptr::read_volatile(b);
                    let ver = core::ptr::read_volatile(b.add(1));
                    let devid = core::ptr::read_volatile(b.add(2));
                    if magic == 0x7472_6976 && ver == 2 && devid == 2 {
                        found = Some((slot, va));
                        break;
                    }
                }
            }
        }
        let (_slot, va) = match found { Some(x) => x, None => return false };
        BLK.base = va as *mut u32;
        // 4 pages: 0=desc+avail, 1=used, 2=req+status, 3=data
        let rgn = match e::region_create_scatter(4) { Some(r) => r, None => return false };
        let rva = match e::region_map(rgn) { Some(v) => v, None => return false };
        let p0 = e::region_frame(rgn, 0);
        let p1 = e::region_frame(rgn, 1);
        let p2 = e::region_frame(rgn, 2);
        let p3 = e::region_frame(rgn, 3);
        if p0 == u64::MAX || p1 == u64::MAX || p2 == u64::MAX || p3 == u64::MAX { return false; }
        let mem = rva as *mut u8;
        BLK.desc = mem;
        BLK.avail = mem.add(0x100);
        BLK.used = mem.add(0x1000);
        BLK.req = mem.add(0x2000);
        BLK.status = mem.add(0x2100);
        BLK.data = mem.add(0x3000);
        BLK.desc_phys = p0;
        BLK.avail_phys = p0 + 0x100;
        BLK.used_phys = p1;
        BLK.req_phys = p2;
        BLK.status_phys = p2 + 0x100;
        BLK.data_phys = p3;
        core::ptr::write_bytes(mem, 0, 0x4000);

        // reset + ACKNOWLEDGE + DRIVER
        w32(reg(0x70), 0);
        let mut st = 1u32;
        w32(reg(0x70), st);
        st |= 2;
        w32(reg(0x70), st);
        // no optional features needed (we do not use indirect/event idx)
        w32(reg(0x24), 0); w32(reg(0x20), 0);
        w32(reg(0x24), 1); w32(reg(0x20), 0);
        st |= 8; // FEATURES_OK
        w32(reg(0x70), st);
        if r32(reg(0x70)) & 8 == 0 { return false; }
        // queue 0
        w32(reg(0x30), 0);
        let qmax = r32(reg(0x34));
        if qmax == 0 { return false; }
        let qn = QUEUE_NUM.min(qmax as u16);
        w32(reg(0x38), qn as u32);
        w64(0x80, BLK.desc_phys);
        w64(0x90, BLK.avail_phys);
        w64(0xa0, BLK.used_phys);
        w32(reg(0x44), 1); // QueueReady
        st |= 4; // DRIVER_OK
        w32(reg(0x70), st);
        if r32(reg(0x70)) & 4 == 0 { return false; }
        // config space: capacity in 512-byte sectors at offset 0x100 (le u64)
        let cap_lo = r32(reg(0x100)) as u64;
        let cap_hi = r32(reg(0x104)) as u64;
        BLK.capacity = cap_lo | (cap_hi << 32);
        BLK.ready = true;
        true
    }
}

pub fn capacity() -> u64 {
    unsafe { BLK.capacity }
}

unsafe fn issue(write: bool, sector: u64) -> bool {
    let b = &mut *core::ptr::addr_of_mut!(BLK);
    // descriptor 0: request header (device reads it)
    let d0 = b.desc;
    core::ptr::write_bytes(d0, 0, 16 * 3);
    core::ptr::write_unaligned(d0 as *mut u64, b.req_phys);
    core::ptr::write_unaligned(d0.add(8) as *mut u32, 16);
    core::ptr::write_unaligned(d0.add(12) as *mut u16, 1); // NEXT
    core::ptr::write_unaligned(d0.add(14) as *mut u16, 1);
    // descriptor 1: data (WRITE flag when the device writes into it: read op)
    let d1 = d0.add(16);
    core::ptr::write_unaligned(d1 as *mut u64, b.data_phys);
    core::ptr::write_unaligned(d1.add(8) as *mut u32, SECTOR as u32);
    let flags1: u16 = if write { 1 } else { 1 | 2 }; // NEXT | (WRITE for read)
    core::ptr::write_unaligned(d1.add(12) as *mut u16, flags1);
    core::ptr::write_unaligned(d1.add(14) as *mut u16, 2);
    // descriptor 2: status byte (device writes)
    let d2 = d0.add(32);
    core::ptr::write_unaligned(d2 as *mut u64, b.status_phys);
    core::ptr::write_unaligned(d2.add(8) as *mut u32, 1);
    core::ptr::write_unaligned(d2.add(12) as *mut u16, 2); // WRITE
    // request header: type (0=IN/read, 1=OUT/write), reserved, sector
    core::ptr::write_volatile(b.req as *mut u32, if write { 1 } else { 0 });
    core::ptr::write_volatile(b.req.add(4) as *mut u32, 0);
    core::ptr::write_volatile(b.req.add(8) as *mut u64, sector);
    core::ptr::write_volatile(b.status, 0xff);
    // avail ring
    let slot = (b.avail_idx % QUEUE_NUM) as usize;
    core::ptr::write_unaligned(b.avail.add(4 + slot * 2) as *mut u16, 0);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    b.avail_idx = b.avail_idx.wrapping_add(1);
    core::ptr::write_unaligned(b.avail.add(2) as *mut u16, b.avail_idx);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    w32(reg(0x50), 0); // notify queue 0
    let want = b.avail_idx;
    let mut spins = 0u64;
    loop {
        let u = core::ptr::read_volatile(b.used.add(2) as *const u16);
        if u == want { break; }
        spins += 1;
        if spins > 500_000_000 { return false; }
        core::hint::spin_loop();
    }
    b.used_idx = want;
    let isr = r32(reg(0x60));
    if isr != 0 { w32(reg(0x64), isr); }
    core::ptr::read_volatile(b.status) == 0
}

pub fn read_sector(sector: u64, out: &mut [u8; SECTOR]) -> bool {
    unsafe {
        if !BLK.ready { return false; }
        if !issue(false, sector) { return false; }
        core::ptr::copy_nonoverlapping(BLK.data, out.as_mut_ptr(), SECTOR);
        true
    }
}

pub fn write_sector(sector: u64, data: &[u8; SECTOR]) -> bool {
    unsafe {
        if !BLK.ready { return false; }
        core::ptr::copy_nonoverlapping(data.as_ptr(), BLK.data, SECTOR);
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        issue(true, sector)
    }
}

fn rd16(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
fn rd32(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
fn wr16(b: &mut [u8], o: usize, v: u16) { b[o..o + 2].copy_from_slice(&v.to_le_bytes()); }
fn wr32(b: &mut [u8], o: usize, v: u32) { b[o..o + 4].copy_from_slice(&v.to_le_bytes()); }

/// Load the persisted preference records into `out`. Returns true if a valid
/// store was found on disk (false when the disk is blank/unavailable).
pub fn load_all(out: &mut Vec<(String, String, String)>) -> bool {
    if !init() { return false; }
    let mut hdr = [0u8; SECTOR];
    if !read_sector(0, &mut hdr) { return false; }
    if &hdr[0..10] != MAGIC { return false; }
    let total = rd32(&hdr, 24) as usize;
    if total == 0 || total > STORE_MAX { return false; }
    let mut buf = vec![0u8; total];
    let mut got = 0usize;
    let mut sec = 1u64;
    while got < total {
        let mut s = [0u8; SECTOR];
        if !read_sector(sec, &mut s) { return false; }
        let n = (total - got).min(SECTOR);
        buf[got..got + n].copy_from_slice(&s[..n]);
        got += n;
        sec += 1;
    }
    let mut p = 0usize;
    while p + 8 <= total {
        let pl = rd16(&buf, p) as usize;
        let nl = rd16(&buf, p + 2) as usize;
        let dl = rd32(&buf, p + 4) as usize;
        p += 8;
        if p + pl + nl + dl > total { break; }
        let pkg = String::from_utf8_lossy(&buf[p..p + pl]).into_owned();
        let name = String::from_utf8_lossy(&buf[p + pl..p + pl + nl]).into_owned();
        let data = String::from_utf8_lossy(&buf[p + pl + nl..p + pl + nl + dl]).into_owned();
        p += pl + nl + dl;
        out.push((pkg, name, data));
    }
    true
}

/// Serialize `prefs` and write the whole store back to disk.
pub fn save_all(prefs: &[(String, String, String)]) -> bool {
    if !init() { return false; }
    let mut body: Vec<u8> = Vec::new();
    for (pkg, name, data) in prefs.iter() {
        let pb = pkg.as_bytes();
        let nb = name.as_bytes();
        let db = data.as_bytes();
        if body.len() + 8 + pb.len() + nb.len() + db.len() > STORE_MAX { return false; }
        let mut h = [0u8; 8];
        wr16(&mut h, 0, pb.len() as u16);
        wr16(&mut h, 2, nb.len() as u16);
        wr32(&mut h, 4, db.len() as u32);
        body.extend_from_slice(&h);
        body.extend_from_slice(pb);
        body.extend_from_slice(nb);
        body.extend_from_slice(db);
    }
    let mut hdr = [0u8; SECTOR];
    hdr[0..10].copy_from_slice(MAGIC);
    wr32(&mut hdr, 16, 1); // version
    wr32(&mut hdr, 20, prefs.len() as u32);
    wr32(&mut hdr, 24, body.len() as u32);
    if !write_sector(0, &hdr) { return false; }
    let mut off = 0usize;
    let mut sec = 1u64;
    while off < body.len() {
        let mut s = [0u8; SECTOR];
        let n = (body.len() - off).min(SECTOR);
        s[..n].copy_from_slice(&body[off..off + n]);
        if !write_sector(sec, &s) { return false; }
        off += n;
        sec += 1;
    }
    true
}
