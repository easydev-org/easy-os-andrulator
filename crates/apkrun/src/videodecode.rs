//! A10 video-decode backend: VP8 decoding through the host's prebuilt `libvpx.so.12` (dlopen
//! thin FFI, no C sources).  Accepts IVF (VP8) and WebM/EBML (V_VP8) containers, decodes frames
//! and converts the YUV420 (I420) first frame to RGBA (BT.601 approximation).
//!
//! `decode_video(path)` returns `(width, height, rgba)` for the first decoded frame;
//! `extract_samples(path)` returns per-sample (pts_ms, keyframe, bytes) for MediaExtractor.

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
    vp9_dx: Option<unsafe extern "C" fn() -> *mut c_void>,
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
            let vp9_dx = sym::<unsafe extern "C" fn() -> *mut c_void>(lib, b"vpx_codec_vp9_dx\0");
            API = Some(Api { vp8_dx, vp9_dx, dec_init_ver, decode, get_frame });
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] libvpx loaded"); }
        });
        API.is_some()
    }
}

/// Decode `path` (IVF/VP8) and return the first frame as (width, height, RGBA bytes).
pub fn decode_video(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, frames) = decode_video_frames(path)?;
    frames.into_iter().next().map(|f| (w, h, f))
}

/// Decode all frames of `path` (IVF/WebM VP8, or Annex-B H.264/HEVC -> single frame) as RGBA.
/// Returns (width, height, frames).
pub fn decode_video_frames(path: &str) -> Option<(u32, u32, Vec<Vec<u8>>)> {
    let host_path: String = if path.starts_with("/data/") {
        let root = std::env::var("ANDR_DATA_DIR").unwrap_or_else(|_| String::from("/tmp/andr_data"));
        format!("{}{}", root.trim_end_matches('/'), path)
    } else { path.to_string() };
    let data = std::fs::read(&host_path).ok()?;
    // Raw Annex-B H.264 elementary stream (starts with 00 00 00 01 / 00 00 01 and an SPS/PPS NAL).
    if data.len() >= 5 && ((data[0..4] == [0, 0, 0, 1]) || (data[0..3] == [0, 0, 1])) && init_h264() {
        // Distinguish H.264 from H.265/HEVC by the first NAL header byte: H.264 forbidden_zero_bit=0
        // and nal_ref_idc/type in bits 5..1; HEVC nal_unit_type = (byte >> 1) & 0x3f, VPS=32 -> 0x40.
        let off = if data[0..4] == [0, 0, 0, 1] { 4 } else { 3 };
        let first = data[off];
        let hevc = (first & 0x80) == 0 && ((first >> 1) & 0x3f) >= 32 && ((first >> 1) & 0x3f) <= 40;
        let id = if hevc { 173 } else { 27 };
        if let Some((w, h, frames)) = unsafe { decode_avc_frames(id, &data) } { return Some((w, h, frames)); }
    }
    let frames: Vec<(i64, bool, Vec<u8>)> = if data.len() >= 4 && &data[0..4] == b"DKIF" {
        ivf_frames(&data)?
    } else if data.len() >= 4 && data[0] == 0x1a && data[1] == 0x45 && data[2] == 0xdf && data[3] == 0xa3 {
        webm_frames(&data)?
    } else { return None; };
    if frames.is_empty() { return None; }
    // VP9 in IVF: bytes 8..12 == "VP90" (VP8 is "VP80").  Pick the matching decoder interface.
    let is_vp9 = data.len() >= 12 && &data[8..12] == b"VP90";
    unsafe {
        let api = API.as_ref()?;
        let mut ctx = vec![0u8; 16 << 20];
        let iface = if is_vp9 { match api.vp9_dx { Some(f) => f(), None => return None } } else { (api.vp8_dx)() };
        let ie = (api.dec_init_ver)(ctx.as_mut_ptr(), iface, std::ptr::null(), 0, 12);
        if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] dec_init -> {} iface={:?}", ie, iface); }
        if ie != 0 { return None; }
        let mut out_frames: Vec<Vec<u8>> = Vec::new();
        let mut out_w = 0u32; let mut out_h = 0u32;
        for (_pts, _key, fr) in frames.iter() {
            let e = (api.decode)(ctx.as_mut_ptr(), fr.as_ptr(), fr.len() as u32, std::ptr::null(), 0);
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] decode sz={} -> {}", fr.len(), e); }
            if e != 0 { continue; }
            loop {
            let mut it: *mut c_void = std::ptr::null_mut();
            let img = (api.get_frame)(ctx.as_mut_ptr(), &mut it);
            if img.is_null() { break; }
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
            out_w = w as u32; out_h = h as u32;
            out_frames.push(rgba);
            }
        }
        if out_frames.is_empty() { None } else { Some((out_w, out_h, out_frames)) }
    }
}


/// IVF (DKIF) frames: returns (pts, keyframe, payload) list.  Frame header: u32 size, u64 pts.
fn ivf_frames(data: &[u8]) -> Option<Vec<(i64, bool, Vec<u8>)>> {
    if data.len() < 32 { return None; }
    let mut out = Vec::new();
    let mut pos = 32usize;
    while pos + 12 <= data.len() {
        let sz = u32::from_le_bytes([data[pos], data[pos+1], data[pos+2], data[pos+3]]) as usize;
        let pts = u64::from_le_bytes([data[pos+4], data[pos+5], data[pos+6], data[pos+7], data[pos+8], data[pos+9], data[pos+10], data[pos+11]]);
        pos += 12;
        if sz == 0 || pos + sz > data.len() { break; }
        let fr = data[pos..pos + sz].to_vec();
        let key = fr.first().map(|b| (*b & 1) == 0).unwrap_or(false);
        out.push((pts as i64, key, fr));
        pos += sz;
    }
    if out.is_empty() { None } else { Some(out) }
}

/// Minimal EBML reader for WebM: parse element IDs/sizes (vint) and walk the tree to pull
/// SimpleBlock/Block payloads out of Clusters.
fn read_vint(d: &[u8], pos: usize, keep_marker: bool) -> Option<(u64, usize)> {
    if pos >= d.len() { return None; }
    let first = d[pos];
    if first == 0 { return None; }
    let mut len = 1usize;
    let mut mask = 0x80u8;
    while (first & mask) == 0 { mask >>= 1; len += 1; }
    if pos + len > d.len() || len > 8 { return None; }
    let mut v = if keep_marker { first as u64 } else { (first & (mask - 1)) as u64 };
    for i in 1..len { v = (v << 8) | d[pos + i] as u64; }
    if !keep_marker {
        // "unknown size" all-ones means "to end of parent"
        let all = (1u64 << (7 * len)) - 1;
        if v == all { return Some((u64::MAX, len)); }
    }
    Some((v, len))
}
fn ebml_id(d: &[u8], pos: usize) -> Option<(u32, usize)> {
    let first = d[pos];
    let mut len = 1usize;
    let mut mask = 0x80u8;
    while (first & mask) == 0 { mask >>= 1; len += 1; }
    if pos + len > d.len() { return None; }
    let mut v = 0u32;
    for i in 0..len { v = (v << 8) | d[pos + i] as u32; }
    Some((v, len))
}

/// Walk EBML recursively, collecting (pts_ticks, keyframe, payload) for SimpleBlock/Block inside
/// Clusters.  Segment children: Info(0x1549A966), Tracks(0x1654AE6B), Cluster(0x1F43B675).
fn webm_frames(data: &[u8]) -> Option<Vec<(i64, bool, Vec<u8>)>> {
    let mut out: Vec<(i64, bool, Vec<u8>)> = Vec::new();
    let mut cluster_time: i64 = 0;
    fn walk(d: &[u8], start: usize, end: usize, depth: usize, cluster_time: &mut i64, out: &mut Vec<(i64, bool, Vec<u8>)>) {
        if depth > 8 { return; }
        let mut pos = start;
        while pos < end {
            let (id, ilen) = match ebml_id(d, pos) { Some(x) => x, None => return };
            pos += ilen;
            let (sz, slen) = match read_vint(d, pos, false) { Some(x) => x, None => return };
            pos += slen;
            let body = pos;
            let body_end = if sz == u64::MAX { end } else { (body as u64 + sz).min(end as u64) as usize };
            if body_end > end { return; }
            match id {
                0x18538067 /* Segment */ | 0x1F43B675 /* Cluster */ | 0x1549A966 /* Info */ | 0x1654AE6B /* Tracks */ | 0xAE /* TrackEntry */ | 0xE0 /* Video */ => {
                    if id == 0x1F43B675 { *cluster_time = 0; }
                    walk(d, body, body_end, depth + 1, cluster_time, out);
                }
                0xE7 /* Timestamp */ => {
                    let mut t = 0i64;
                    for i in 0..(body_end - body) { t = (t << 8) | d[body + i] as i64; }
                    *cluster_time = t;
                }
                0xA3 /* SimpleBlock */ | 0xA1 /* Block */ if body_end > body + 4 => {
                    // track number vint + 2 byte relative timecode + flags; SimpleBlock: 1 byte lacing/flags
                    let (_, tl) = match read_vint(d, body, false) { Some(x) => x, None => return };
                    let p = body + tl;
                    if p + 2 >= body_end { pos = body_end; continue; }
                    let rel = i16::from_be_bytes([d[p], d[p + 1]]) as i64;
                    let flags = d[p + 2];
                    // header = track vint + 2-byte timecode + 1 flag byte; payload follows directly.
                    let payload_start = p + 3;
                    let payload = d[payload_start.min(body_end)..body_end].to_vec();
                    if !payload.is_empty() {
                        out.push((*cluster_time + rel, (flags & 0x80) != 0, payload));
                    }
                }
                _ => {}
            }
            pos = body_end;
        }
    }
    walk(data, 0, data.len(), 0, &mut cluster_time, &mut out);
    if out.is_empty() { None } else { Some(out) }
}

/// MediaExtractor sample list for `path` (IVF or WebM): (pts_ms, keyframe, bytes).
pub fn extract_samples(path: &str) -> Option<Vec<(i64, bool, Vec<u8>)>> {
    let host_path: String = if path.starts_with("/data/") {
        let root = std::env::var("ANDR_DATA_DIR").unwrap_or_else(|_| String::from("/tmp/andr_data"));
        format!("{}{}", root.trim_end_matches('/'), path)
    } else { path.to_string() };
    let data = std::fs::read(&host_path).ok()?;
    if data.len() >= 4 && &data[0..4] == b"DKIF" { ivf_frames(&data) }
    else if data.len() >= 4 && data[0] == 0x1a { webm_frames(&data) }
    else { None }
}


// ---------------------------------------------------------------------------
// H.264 (AVC) decoding via the host's prebuilt FFmpeg libavcodec (dlopen FFI; no link-time deps).
// The libraries are looked up in $ANDR_AVCODEC_DIR (default: third_party/avcodec_host/usr/lib/
// x86_64-linux-gnu relative to the repo root) and then on the normal loader path.  Extremely
// thin: avcodec_find_decoder(AV_CODEC_ID_H264=27) -> alloc_context3 -> open2 -> send_packet ->
// receive_frame; NAL payloads are the raw Annex-B byte stream (start-code 00 00 00 01 or 00 00 01).
// ---------------------------------------------------------------------------
struct AvApi {
    find_decoder: unsafe extern "C" fn(c_int) -> *mut c_void,
    alloc_ctx: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    open2: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int,
    send_packet: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    receive_frame: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
    frame_alloc: unsafe extern "C" fn() -> *mut c_void,
    pkt_alloc: unsafe extern "C" fn() -> *mut c_void,
    pkt_unref: unsafe extern "C" fn(*mut c_void),
    frame_unref: unsafe extern "C" fn(*mut c_void),
    free_ctx: unsafe extern "C" fn(*mut *mut c_void),
}
unsafe impl Send for AvApi {}
static mut AVAPI: Option<AvApi> = None;
static AVINIT: std::sync::Once = std::sync::Once::new();

/// Load libavcodec (tries the vendored directory first, then the loader path). Returns true when
/// H.264 decoding is available.
extern "C" { fn dlerror() -> *const c_char; }
pub fn init_h264() -> bool {
    unsafe {
        AVINIT.call_once(|| {
            let dirs: Vec<String> = {
                let mut d = Vec::new();
                if let Ok(v) = std::env::var("ANDR_AVCODEC_DIR") { d.push(v); }
                if let Ok(exe) = std::env::current_exe() {
                    // <repo>/target/release/apkrun -> <repo>/third_party/avcodec_host/usr/lib/x86_64-linux-gnu
                    let mut p = exe.clone(); p.pop(); p.pop(); p.pop();
                    d.push(p.join("third_party/avcodec_host/usr/lib/x86_64-linux-gnu").to_string_lossy().into_owned());
                }
                d.push(String::from("third_party/avcodec_host/usr/lib/x86_64-linux-gnu"));
                d
            };
            let mut loaded = false;
            for dir in &dirs {
                let prefix = format!("{}/", dir.trim_end_matches('/'));
                // Preload every dependency in the vendored dir (libva*, libsoxr, libx264, ...) with
                // RTLD_GLOBAL so that libavutil/libavcodec's DT_NEEDED resolves from the global
                // namespace (glibc dlopen does not search the requesting library's directory).
                let mut names: Vec<String> = Vec::new();
                if let Ok(rd) = std::fs::read_dir(dir) {
                    for e in rd.flatten() {
                        let n = e.file_name().to_string_lossy().into_owned();
                        if n.contains(".so") && !n.ends_with(".a") && !n.starts_with("libavcodec") && !n.starts_with("libavutil") && !n.starts_with("libswresample") { names.push(n); }
                    }
                }
                names.sort();
                for _pass in 0..2 {
                    for n in &names {
                        let path = format!("{}{}", prefix, n);
                        if let Ok(c) = CString::new(path) { unsafe { dlopen(c.as_ptr(), RTLD_NOW | 0x100); } }
                    }
                }
                let mut ok = true;
                for n in ["libx264.so.165", "libavutil.so.60", "libswresample.so.6", "libavcodec.so.62"] {
                    let path = format!("{}{}", prefix, n);
                    let c = CString::new(path.clone()).unwrap();
                    let h = dlopen(c.as_ptr(), RTLD_NOW | 0x100 /* RTLD_GLOBAL */);
                    if h.is_null() { if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] dlopen {} failed: {:?}", path, std::ffi::CStr::from_ptr(dlerror()).to_string_lossy()); } ok = false; break; }
                }
                if ok { loaded = true; break; }
            }
            let h = if loaded { dlopen(b"libavcodec.so.62\0".as_ptr() as *const c_char, RTLD_NOW | 0x100) } else { dlopen(b"libavcodec.so.62\0".as_ptr() as *const c_char, RTLD_NOW) };
            if h.is_null() { if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] libavcodec not available"); } return; }
            let api = AvApi {
                find_decoder: match sym::<unsafe extern "C" fn(c_int) -> *mut c_void>(h, b"avcodec_find_decoder\0") { Some(f) => f, None => return },
                alloc_ctx: match sym::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(h, b"avcodec_alloc_context3\0") { Some(f) => f, None => return },
                open2: match sym::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int>(h, b"avcodec_open2\0") { Some(f) => f, None => return },
                send_packet: match sym::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(h, b"avcodec_send_packet\0") { Some(f) => f, None => return },
                receive_frame: match sym::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(h, b"avcodec_receive_frame\0") { Some(f) => f, None => return },
                frame_alloc: match sym::<unsafe extern "C" fn() -> *mut c_void>(h, b"av_frame_alloc\0") { Some(f) => f, None => return },
                pkt_alloc: match sym::<unsafe extern "C" fn() -> *mut c_void>(h, b"av_packet_alloc\0") { Some(f) => f, None => return },
                pkt_unref: match sym::<unsafe extern "C" fn(*mut c_void)>(h, b"av_packet_unref\0") { Some(f) => f, None => return },
                frame_unref: match sym::<unsafe extern "C" fn(*mut c_void)>(h, b"av_frame_unref\0") { Some(f) => f, None => return },
                free_ctx: match sym::<unsafe extern "C" fn(*mut *mut c_void)>(h, b"avcodec_free_context\0") { Some(f) => f, None => return },
            };
            AVAPI = Some(api);
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[videodecode] libavcodec H264 ready"); }
        });
        AVAPI.is_some()
    }
}

/// Decode the first H.264/H.265 frame (back-compat wrapper).
unsafe fn decode_avc(codec_id: c_int, data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    decode_avc_frames(codec_id, data).and_then(|(w, h, f)| f.into_iter().next().map(|r| (w, h, r)))
}

/// Decode ALL H.264 (AV_CODEC_ID_H264=27) or H.265/HEVC (AV_CODEC_ID_HEVC=173) Annex-B frames
/// from `data` (split into access units) and return (width, height, [rgba per frame]).
unsafe fn decode_avc_frames(codec_id: c_int, data: &[u8]) -> Option<(u32, u32, Vec<Vec<u8>>)> {
    let api = AVAPI.as_ref()?;
    let trace = std::env::var("ANDR_MEDIA_TRACE").is_ok();
    let codec = (api.find_decoder)(codec_id);
    if trace { eprintln!("[videodecode] find_decoder({}) -> {:?}", codec_id, codec); }
    if codec.is_null() { return None; }
    let mut ctx = (api.alloc_ctx)(codec);
    if ctx.is_null() { return None; }
    let r = (api.open2)(ctx, codec, std::ptr::null_mut());
    if trace { eprintln!("[videodecode] open2 -> {}", r); }
    if r < 0 { (api.free_ctx)(&mut ctx); return None; }
    let mut pkt = (api.pkt_alloc)();
    let mut fr = (api.frame_alloc)();
    if pkt.is_null() || fr.is_null() { (api.free_ctx)(&mut ctx); return None; }
    // AVPacket: data at +24, size at +32.
    *(pkt as *mut *const u8).add(3) = data.as_ptr();
    *(pkt as *mut i32).add(8) = data.len() as i32;
    // Split the Annex-B stream into access units (one VCL NAL per frame) and feed them one by
    // one, collecting the first decoded frame.
    let aus = split_annexb_aus(codec_id, data);
    let mut out_frames: Vec<Vec<u8>> = Vec::new();
    let mut out_w = 0u32; let mut out_h = 0u32;
    for (ai, au) in aus.iter().enumerate() {
        let (pdata, psize) = (au.as_ptr(), au.len() as i32);
        *(pkt as *mut *const u8).add(3) = pdata;
        *(pkt as *mut i32).add(8) = psize;
        let sr = (api.send_packet)(ctx, pkt);
        if trace { eprintln!("[videodecode] send_packet au#{} ({} bytes) -> {}", ai, au.len(), sr); }
        if sr < 0 { (api.pkt_unref)(pkt); continue; }
        loop {
            let gr = (api.receive_frame)(ctx, fr);
            if trace { eprintln!("[videodecode] receive_frame -> {}", gr); }
            if gr < 0 { break; }
            // AVFrame: data[8] at +0, linesize[8] at +64, width +104, height +108, format +116.
            let w = *(fr as *const i32).add(26) as usize;
            let h = *(fr as *const i32).add(27) as usize;
            let fmt = *(fr as *const i32).add(29);
            if w == 0 || h == 0 || fmt != 0 /* AV_PIX_FMT_YUV420P */ { (api.frame_unref)(fr); continue; }
            let planes = fr as *const *const u8;
            let lines = fr.add(64) as *const i32;
            let (py, pu, pv) = (*planes, *planes.add(1), *planes.add(2));
            let (ly, lu, lv) = (*lines, *lines.add(1), *lines.add(2));
            if py.is_null() || pu.is_null() || pv.is_null() { (api.frame_unref)(fr); continue; }
            let cw = w / 2; let ch = h / 2;
            let mut rgba = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let yy = *py.add(y * ly as usize + x) as f32;
                    let u = *pu.add((y / 2).min(ch - 1) * lu as usize + (x / 2).min(cw - 1)) as f32 - 128.0;
                    let v = *pv.add((y / 2).min(ch - 1) * lv as usize + (x / 2).min(cw - 1)) as f32 - 128.0;
                    let rr = (yy + 1.402 * v).clamp(0.0, 255.0) as u8;
                    let gg = (yy - 0.344136 * u - 0.714136 * v).clamp(0.0, 255.0) as u8;
                    let bb = (yy + 1.772 * u).clamp(0.0, 255.0) as u8;
                    let o = (y * w + x) * 4;
                    rgba[o] = rr; rgba[o + 1] = gg; rgba[o + 2] = bb; rgba[o + 3] = 255;
                }
            }
            out_w = w as u32; out_h = h as u32;
            out_frames.push(rgba);
            (api.frame_unref)(fr);
        }
    }
    // flush the decoder (send a NULL packet) to drain any delayed frames
    (api.send_packet)(ctx, std::ptr::null_mut());
    loop {
        let gr = (api.receive_frame)(ctx, fr);
        if gr < 0 { break; }
        let w = *(fr as *const i32).add(26) as usize;
        let h = *(fr as *const i32).add(27) as usize;
        let fmt = *(fr as *const i32).add(29);
        if w == 0 || h == 0 || fmt != 0 { (api.frame_unref)(fr); continue; }
        let planes = fr as *const *const u8;
        let lines = fr.add(64) as *const i32;
        let (py, pu, pv) = (*planes, *planes.add(1), *planes.add(2));
        let (ly, lu, lv) = (*lines, *lines.add(1), *lines.add(2));
        if py.is_null() || pu.is_null() || pv.is_null() { (api.frame_unref)(fr); continue; }
        let cw = w / 2; let ch = h / 2;
        let mut rgba = vec![0u8; w * h * 4];
        for y in 0..h { for x in 0..w {
            let yy = *py.add(y * ly as usize + x) as f32;
            let u = *pu.add((y / 2).min(ch - 1) * lu as usize + (x / 2).min(cw - 1)) as f32 - 128.0;
            let v = *pv.add((y / 2).min(ch - 1) * lv as usize + (x / 2).min(cw - 1)) as f32 - 128.0;
            let o = (y * w + x) * 4;
            rgba[o] = (yy + 1.402 * v).clamp(0.0, 255.0) as u8;
            rgba[o + 1] = (yy - 0.344136 * u - 0.714136 * v).clamp(0.0, 255.0) as u8;
            rgba[o + 2] = (yy + 1.772 * u).clamp(0.0, 255.0) as u8;
            rgba[o + 3] = 255;
        } }
        out_w = w as u32; out_h = h as u32;
        out_frames.push(rgba);
        (api.frame_unref)(fr);
    }
    (api.pkt_unref)(pkt);
    (api.free_ctx)(&mut ctx);
    if out_frames.is_empty() { None } else { Some((out_w, out_h, out_frames)) }
}

/// Split an Annex-B elementary stream into access units: a new AU starts at each VCL NAL
/// (H.264 nal_unit_type 1..5; HEVC nal_unit_type 0..31, first_slice_segment_in_pic_flag = 1).
fn split_annexb_aus(codec_id: c_int, data: &[u8]) -> Vec<Vec<u8>> {
    // find start-code offsets (00 00 00 01 or 00 00 01)
    let mut starts: Vec<(usize, usize, usize)> = Vec::new(); // (offset of start code, offset of NAL header, sc_len)
    let mut i = 0usize;
    while i + 3 < data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 { starts.push((i, i + 3, 3)); i += 3; }
        else if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 0 && i + 3 < data.len() && data[i + 3] == 1 { starts.push((i, i + 4, 4)); i += 4; }
        else { i += 1; }
    }
    if starts.is_empty() { return vec![data.to_vec()]; }
    let mut aus: Vec<Vec<u8>> = Vec::new();
    let mut cur = Vec::new();
    let mut cur_has_vcl = false;
    for (k, &(sc_off, nal_off, _)) in starts.iter().enumerate() {
        let end = if k + 1 < starts.len() { starts[k + 1].0 } else { data.len() };
        let nal = &data[nal_off..end];
        if nal.is_empty() { continue; }
        let is_vcl = if codec_id == 173 { (nal[0] >> 1) & 0x3f <= 31 } else { (nal[0] & 0x1f) >= 1 && (nal[0] & 0x1f) <= 5 };
        let first_slice = if codec_id == 173 && is_vcl && nal.len() > 2 { (nal[2] & 0x80) != 0 } else { is_vcl };
        if is_vcl && first_slice && cur_has_vcl {
            aus.push(core::mem::take(&mut cur));
            cur_has_vcl = false;
        }
        cur.extend_from_slice(&data[sc_off..end]);
        if is_vcl { cur_has_vcl = true; }
    }
    if !cur.is_empty() { aus.push(cur); }
    aus
}
