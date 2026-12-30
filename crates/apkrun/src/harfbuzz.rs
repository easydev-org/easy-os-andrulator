//! A7 text shaping via HarfBuzz + FreeType (prebuilt host libraries, thin dlopen FFI; no C source).
//! `init(&TTF_DATA)` loads HarfBuzz/FreeType, creates an hb_ft_font over the embedded DejaVuSans
//! bytes, and then `measure(text, size)` shapes text (kerning/complex scripts) and returns the
//! advance width in pixels.  Falls back to None when the libraries are unavailable.

use std::ffi::{c_char, c_int, c_long, c_void, CString};

const RTLD_NOW: c_int = 2;
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// `hb_glyph_position_t` in HarfBuzz >= 8.3 carries a trailing `hb_var_int_t var`, making
/// the struct 20 bytes (not 16); using 16-byte layout shifted every position after the first.
#[repr(C)]
#[derive(Clone, Copy)]
struct HbGlyphPos { x_advance: i32, y_advance: i32, x_offset: i32, y_offset: i32, _var: i32 }

struct Api {
    ft_face: *mut c_void,
    ft_set_char_size: unsafe extern "C" fn(*mut c_void, c_long, c_long, u32, u32) -> c_int,
    hb_buffer_create: unsafe extern "C" fn() -> *mut c_void,
    hb_buffer_destroy: unsafe extern "C" fn(*mut c_void),
    hb_buffer_add_utf8: unsafe extern "C" fn(*mut c_void, *const c_char, c_int, c_int, c_int),
    hb_buffer_guess_segment_properties: unsafe extern "C" fn(*mut c_void),
    hb_buffer_get_glyph_positions: unsafe extern "C" fn(*mut c_void, *mut c_int) -> *const HbGlyphPos,
    hb_shape: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_void, c_int),
    hb_ft_font_changed: Option<unsafe extern "C" fn(*mut c_void)>,
    hb_font: *mut c_void,
}

unsafe impl Send for Api {}
static mut API: Option<Api> = None;
static INIT: std::sync::Once = std::sync::Once::new();

fn sym<T>(lib: *mut c_void, name: &[u8]) -> Option<T> {
    unsafe {
        let s = dlsym(lib, name.as_ptr() as *const c_char);
        if s.is_null() { None } else { Some(std::mem::transmute_copy(&s)) }
    }
}

/// Load HarfBuzz + FreeType and create the font over `ttf`.  Returns true when shaping is available.
pub fn init(ttf: &'static [u8]) -> bool {
    unsafe {
        let mut ok = false;
        INIT.call_once(|| {
            let mut ft = std::ptr::null_mut();
            for n in [b"libfreetype.so.6\0".as_slice(), b"libfreetype.so\0".as_slice()] {
                ft = dlopen(n.as_ptr() as *const c_char, RTLD_NOW);
                if !ft.is_null() { break; }
            }
            let mut hb = std::ptr::null_mut();
            for n in [b"libharfbuzz.so.0\0".as_slice(), b"libharfbuzz.so\0".as_slice()] {
                hb = dlopen(n.as_ptr() as *const c_char, RTLD_NOW);
                if !hb.is_null() { break; }
            }
            if ft.is_null() || hb.is_null() { return; }
            let ft_init: unsafe extern "C" fn(*mut *mut c_void) -> c_int = match sym(ft, b"FT_Init_FreeType\0") { Some(f) => f, None => return };
            let ft_new_mem: unsafe extern "C" fn(*mut c_void, *const u8, c_long, c_long, *mut *mut c_void) -> c_int = match sym(ft, b"FT_New_Memory_Face\0") { Some(f) => f, None => return };
            let ft_set_char_size: unsafe extern "C" fn(*mut c_void, c_long, c_long, u32, u32) -> c_int = match sym(ft, b"FT_Set_Char_Size\0") { Some(f) => f, None => return };
            let mut lib: *mut c_void = std::ptr::null_mut();
            if ft_init(&mut lib) != 0 { return; }
            let mut face: *mut c_void = std::ptr::null_mut();
            if ft_new_mem(lib, ttf.as_ptr(), ttf.len() as c_long, 0, &mut face) != 0 { return; }
            // hb_ft_font_create_referenced(face) or hb_ft_font_create(face, destroy)
            let font = if let Some(cref) = sym::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(hb, b"hb_ft_font_create_referenced\0") {
                cref(face)
            } else if let Some(cref) = sym::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>(hb, b"hb_ft_font_create\0") {
                cref(face, std::ptr::null_mut())
            } else { std::ptr::null_mut() };
            if font.is_null() { return; }
            let (Some(buffer_create), Some(buffer_destroy), Some(add_utf8), Some(guess), Some(get_pos), Some(shape)) = (
                sym::<unsafe extern "C" fn() -> *mut c_void>(hb, b"hb_buffer_create\0"),
                sym::<unsafe extern "C" fn(*mut c_void)>(hb, b"hb_buffer_destroy\0"),
                sym::<unsafe extern "C" fn(*mut c_void, *const c_char, c_int, c_int, c_int)>(hb, b"hb_buffer_add_utf8\0"),
                sym::<unsafe extern "C" fn(*mut c_void)>(hb, b"hb_buffer_guess_segment_properties\0"),
                sym::<unsafe extern "C" fn(*mut c_void, *mut c_int) -> *const HbGlyphPos>(hb, b"hb_buffer_get_glyph_positions\0"),
                sym::<unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_void, c_int)>(hb, b"hb_shape\0"),
            ) else { return; };
            API = Some(Api { ft_face: face, ft_set_char_size, hb_buffer_create: buffer_create, hb_buffer_destroy: buffer_destroy,
                hb_buffer_add_utf8: add_utf8, hb_buffer_guess_segment_properties: guess, hb_buffer_get_glyph_positions: get_pos,
                hb_shape: shape, hb_ft_font_changed: sym::<unsafe extern "C" fn(*mut c_void)>(hb, b"hb_ft_font_changed\0"), hb_font: font });
            ok = true;
        });
        API.is_some() || ok
    }
}

/// Shape `text` at `size` px and return total x-advance in pixels (0.0 if shaping unavailable).
pub fn measure(text: &str, size: f32) -> f32 {
    unsafe {
        let api = match API.as_ref() { Some(a) => a, None => return 0.0 };
        let cs = match CString::new(text) { Ok(c) => c, Err(_) => return 0.0 };
        // FT_Set_Char_Size(face, width_26_6, height_26_6, hres_dpi, vres_dpi)
        let px26 = (size * 64.0) as c_long;
        (api.ft_set_char_size)(api.ft_face, px26, px26, 72, 72);
        let buf = (api.hb_buffer_create)();
        if buf.is_null() { return 0.0; }
        (api.hb_buffer_add_utf8)(buf, cs.as_ptr(), -1, 0, -1);
        (api.hb_buffer_guess_segment_properties)(buf);
        (api.hb_shape)(api.hb_font, buf, std::ptr::null(), 0);
        let mut n: c_int = 0;
        let pos = (api.hb_buffer_get_glyph_positions)(buf, &mut n);
        let mut total = 0.0f32;
        if !pos.is_null() { for i in 0..n as usize { total += (*pos.add(i)).x_advance as f32 / 64.0; } }
        (api.hb_buffer_destroy)(buf);
        total
    }
}


/// Hook for `FramebufferHost::shape_hook`.
pub fn shape_measure(text: &str, size: f32) -> f32 {
    let w = measure(text, size);
    if w > 0.0 { w } else { andrulator::font::Font::new(andrulator::font::DEFAULT_TTF).map(|f| f.measure(text, size)).unwrap_or(text.chars().count() as f32 * size * 0.6) }
}
