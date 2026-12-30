//! A10 media decode backend: audio file decoding through the host's prebuilt `libsndfile`
//! (loaded with dlopen, thin FFI; no C sources).  Supports WAV/FLAC/OGG/MP3/AIFF etc. and returns
//! interleaved PCM16 LE plus sample rate/channels.
//!
//! `decode_audio(path)` is installed as `FramebufferHost::media_decode_hook`, used by
//! `android.media.MediaPlayer.prepare()` for `file://` data sources.

use std::ffi::{c_char, c_int, c_long, c_void, CString};

const RTLD_NOW: c_int = 2;
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct SfInfo {
    frames: i64,
    samplerate: c_int,
    channels: c_int,
    format: c_int,
    sections: c_int,
    seekable: c_int,
}

type SfOpen = unsafe extern "C" fn(*const c_char, c_int, *mut SfInfo) -> *mut c_void;
type SfReadfShort = unsafe extern "C" fn(*mut c_void, *mut i16, i64) -> i64;
type SfClose = unsafe extern "C" fn(*mut c_void) -> c_int;

struct Api { open: SfOpen, readf: SfReadfShort, close: SfClose }
unsafe impl Send for Api {}
static mut API: Option<Api> = None;
static INIT: std::sync::Once = std::sync::Once::new();

fn sym<T>(lib: *mut c_void, name: &[u8]) -> Option<T> {
    unsafe {
        let s = dlsym(lib, name.as_ptr() as *const c_char);
        if s.is_null() { None } else { Some(std::mem::transmute_copy(&s)) }
    }
}

/// Load libsndfile.  Returns true when audio decoding is available.
pub fn init() -> bool {
    unsafe {
        INIT.call_once(|| {
            let mut lib = std::ptr::null_mut();
            for n in [b"libsndfile.so.1\0".as_slice(), b"libsndfile.so\0".as_slice()] {
                lib = dlopen(n.as_ptr() as *const c_char, RTLD_NOW);
                if !lib.is_null() { break; }
            }
            if lib.is_null() { return; }
            let (Some(open), Some(readf), Some(close)) = (
                sym::<SfOpen>(lib, b"sf_open\0"),
                sym::<SfReadfShort>(lib, b"sf_readf_short\0"),
                sym::<SfClose>(lib, b"sf_close\0"),
            ) else { return; };
            API = Some(Api { open, readf, close });
            if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[mediadecode] libsndfile loaded"); }
        });
        API.is_some()
    }
}

const SFM_READ: c_int = 0x10;

/// Decode `path` to (sample_rate, channels, interleaved PCM16 LE bytes).
pub fn decode_audio(path: &str) -> Option<(i32, i32, Vec<u8>)> {
    // Guest Android data files live under the host data dir (ANDR_DATA_DIR): map them.
    let host_path: String = if path.starts_with("/data/") {
        let root = std::env::var("ANDR_DATA_DIR").unwrap_or_else(|_| String::from("/tmp/andr_data"));
        format!("{}{}", root.trim_end_matches('/'), path)
    } else { path.to_string() };
    decode_host_path(&host_path)
}

fn decode_host_path(path: &str) -> Option<(i32, i32, Vec<u8>)> {
    unsafe {
        let api = API.as_ref()?;
        let c = CString::new(path).ok()?;
        let mut info = SfInfo { frames: 0, samplerate: 0, channels: 0, format: 0, sections: 0, seekable: 0 };
        if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[mediadecode] open {:?}", path); }
        let sf = (api.open)(c.as_ptr(), SFM_READ, &mut info);
        if sf.is_null() { if std::env::var("ANDR_MEDIA_TRACE").is_ok() { eprintln!("[mediadecode] sf_open failed for {:?}", path); } return None; }
        let ch = info.channels.max(1) as usize;
        let frames = info.frames.max(0) as usize;
        let mut pcm = vec![0i16; frames * ch];
        let got = if frames > 0 { (api.readf)(sf, pcm.as_mut_ptr(), frames as i64) } else { 0 };
        (api.close)(sf);
        let n = if got > 0 { (got as usize * ch).min(pcm.len()) } else { 0 };
        let mut out = Vec::with_capacity(n * 2);
        for s in &pcm[..n] { out.extend_from_slice(&s.to_le_bytes()); }
        if out.is_empty() { return None; }
        Some((info.samplerate as i32, info.channels as i32, out))
    }
}
