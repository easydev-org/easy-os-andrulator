//! A10 video-decode backend: VP8 decoding through the host's prebuilt `libvpx.so.12` (dlopen
//! thin FFI, no C sources).  Accepts IVF (VP8) containers, decodes all frames and converts the
//! YUV420 (I420) first frame to RGBA (BT.601 full-range approximation).
//!
//! `decode_video(path)` returns `(width, height, rgba)` for the first decoded frame.

use std::ffi::{c_char, c_int, c_void, CString};

const RTLD_NOW: c_int = 2;
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// libvpx 1.15 `vpx_image_t`: fmt, cs, range, w, h, bit_depth, d_w, d_h, (2 reserved),
/// x_chroma_shift, y_chroma_shift, planes[4], stride[4], img_data, bps, ...
#[repr(C)]
#[derive(Clone, Copy)]
struct VpxImage {
    fmt: c_uint, cs: c_uint, range: c_uint, w: u32, h: u32, bit_depth: u32,
    d_w: u32, d_h: u32, _r0: u32, _r1: u32, x_chroma_shift: u32, y_chroma_shift: u32,
    planes: [*mut u8; 4],
    stride: [i32; 4],
    img_data: *mut u8,
    bps: c_int,
}
#[allow(non_camel_case_types)]
type c_uint = u32;

struct Api {
    vp8_dx: unsafe extern "C" fn() -> *mut c_void,
    dec_init_ver: unsafe extern "C" fn(*mut u8, *mut c_void, *const c_void, u32, c_int) -> c_int,
    decode: unsafe extern "C" fn(*mut u8, *const u8, u32, *const c_void, i64) -> c_int,
    get_frame: unsafe extern "C" fn(*mut u8, *mut *mut c_void) -> *mut VpxImage,
}
unsafe impl Send for Api {}
static mut API: Option<Api> = None;
static INIT: std::sync::Once = std::sync::Once::new();

fn sym<T>(lib: *mut c_void, name: &[u8]) -> Option<T> {
    unsafe { let s = dlsym(lib, name.as_ptr() as *const c_char); if s.is_null() { None } else { Some(std::mem::transmute_copy(&s)) } }
}

pub fn init() -> bool {
    unsafe {
        INIT.call_once(|| {
            let mut lib = std::ptr::null_mut();
            for n in [b"libvpx.so.12\0".as_slice(), b"libvpx.so.1\0".as_slice(), b"libvpx.so\0".as_slice()] {
                lib = dlopen(n.as_ptr() as *const c_char, RTLD_NOW);
                if !lib.is_null() { break; }
            }
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] dlopen libvpx -> {:?}", lib); }
            if lib.is_null() { return; }
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] syms {:?} {:?} {:?} {:?}", sym::<unsafe extern "C" fn() -> *mut c_void>(lib, b"vpx_codec_vp8_dx\0").is_some(), sym::<unsafe extern "C" fn()>(lib, b"vpx_codec_dec_init_ver\0").is_some(), sym::<unsafe extern "C" fn()>(lib, b"vpx_codec_decode\0").is_some(), sym::<unsafe extern "C" fn()>(lib, b"vpx_codec_get_frame\0").is_some()); }
            let (Some(vp8_dx), Some(dec_init_ver), Some(decode), Some(get_frame)) = (
                sym::<unsafe extern "C" fn() -> *mut c_void>(lib, b"vpx_codec_vp8_dx\0"),
                sym::<unsafe extern "C" fn(*mut u8, *mut c_void, *const c_void, u32, c_int) -> c_int>(lib, b"vpx_codec_dec_init_ver\0"),
                sym::<unsafe extern "C" fn(*mut u8, *const u8, u32, *const c_void, i64) -> c_int>(lib, b"vpx_codec_decode\0"),
                sym::<unsafe extern "C" fn(*mut u8, *mut *mut c_void) -> *mut VpxImage>(lib, b"vpx_codec_get_frame\0"),
            ) else { return; };
            API = Some(Api { vp8_dx, dec_init_ver, decode, get_frame });
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] libvpx loaded"); }
        });
        API.is_some()
    }
}

/// Decode `path` (IVF/VP8) and return the first frame as (width, height, RGBA bytes).
pub fn decode_video(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    let host_path: String = if path.starts_with("/data/") {
        let root = std::env::var("ANDR_DATA_DIR").unwrap_or_else(|_| String::from("/tmp/andr_data"));
        format!("{}{}", root.trim_end_matches('/'), path)
    } else { path.to_string() };
    let data = std::fs::read(&host_path).ok()?;
    // IVF header: "DKIF", 32 bytes; then frames: 12-byte header (u32 size, u64 pts) + payload.
    if data.len() < 32 || &data[0..4] != b"DKIF" { return None; }
    unsafe {
        let api = API.as_ref()?;
        let mut ctx = vec![0u8; 8 << 20];
        let iface = (api.vp8_dx)();
        let ie = (api.dec_init_ver)(ctx.as_mut_ptr(), iface, std::ptr::null(), 0, 12);
        if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] dec_init -> {} iface={:?}", ie, iface); }
        if ie != 0 { return None; }
        let mut pos = 32usize;
        while pos + 12 <= data.len() {
            let sz = u32::from_le_bytes([data[pos], data[pos+1], data[pos+2], data[pos+3]]) as usize;
            pos += 12;
            if sz == 0 || pos + sz > data.len() { break; }
            let e = (api.decode)(ctx.as_mut_ptr(), data[pos..].as_ptr(), sz as u32, std::ptr::null(), 0);
            pos += sz;
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] decode sz={} -> {}", sz, e); }
            if e != 0 { continue; }
            let mut it: *mut c_void = std::ptr::null_mut();
            let img = (api.get_frame)(ctx.as_mut_ptr(), &mut it);
            if img.is_null() { continue; }
            let im = *img;
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] img w={} h={} dw={} dh={} fmt={} stride0={}", im.w, im.h, im.d_w, im.d_h, im.fmt, im.stride[0]); }
            let w = (if im.d_w > 0 { im.d_w } else { im.w }) as usize; let h = (if im.d_h > 0 { im.d_h } else { im.h }) as usize;
            if w == 0 || h == 0 || im.planes[0].is_null() || im.planes[1].is_null() || im.planes[2].is_null() { continue; }
            let stride_y = im.stride[0].max(0) as usize;
            let stride_u = im.stride[1].max(0) as usize;
            let stride_v = im.stride[2].max(0) as usize;
            // libvpx I420 in this build uses "visible" chroma of w/2: for odd sizes clamp to plane bounds.
            let cw = (w / 2).max(1); let ch = (h / 2).max(1);
            let mut rgba = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let yy = *im.planes[0].add(y * stride_y + x) as f32;
                    let u = *im.planes[1].add((y / 2).min(ch - 1) * stride_u + (x / 2).min(cw - 1)) as f32 - 128.0;
                    let v = *im.planes[2].add((y / 2).min(ch - 1) * stride_v + (x / 2).min(cw - 1)) as f32 - 128.0;
                    let r = (yy + 1.402 * v).clamp(0.0, 255.0) as u8;
                    let g = (yy - 0.344136 * u - 0.714136 * v).clamp(0.0, 255.0) as u8;
                    let b = (yy + 1.772 * u).clamp(0.0, 255.0) as u8;
                    let o = (y * w + x) * 4;
                    rgba[o] = r; rgba[o+1] = g; rgba[o+2] = b; rgba[o+3] = 255;
                }
            }
            return Some((w as u32, h as u32, rgba));
        }
        None
    }
}
