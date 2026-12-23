//! Android-facing host pieces shared between the VM and the easyos launcher.
//!
//! The launcher supplies a `Host` implementation (easyos console/framebuffer);
//! this module defines a tiny software framebuffer used by tests and as the
//! Phase 0 display surface.

use alloc::vec;
use alloc::vec::Vec;
use crate::vm::Host;

pub const FB_W: usize = 96;
pub const FB_H: usize = 52;

pub struct FramebufferHost {
    pub pixels: Vec<u32>,
    pub logs: Vec<alloc::string::String>,
    pub rendered: bool,
    pub render_count: u32,
    pub view_w: i32,
    pub view_h: i32,
    /// Fixed monotonic ms value; or use `clock_hook` when set.
    pub now_ms: i64,
    /// Optional host clock source (real monotonic time in apkrun / easyos).
    pub clock_hook: Option<fn() -> i64>,
    /// Optional host sleep (blocks the caller for ms).
    pub sleep_hook: Option<fn(i64)>,
    /// Queued touch inputs (phase: 0=down, 1=up, 2=move; x; y).
    pub inputs: Vec<(i32, f32, f32)>,
}

impl FramebufferHost {
    pub fn new() -> FramebufferHost {
        FramebufferHost {
            pixels: vec![0u32; FB_W * FB_H],
            logs: Vec::new(),
            rendered: false,
            render_count: 0,
            view_w: 0,
            view_h: 0,
            now_ms: 0,
            clock_hook: None,
            sleep_hook: None,
            inputs: Vec::new(),
        }
    }
}

impl Host for FramebufferHost {
    fn log(&mut self, tag: &str, msg: &str) {
        self.logs.push(alloc::format!("{}:{}", tag, msg));
    }
    fn create_view(&mut self, width: i32, height: i32) -> i64 {
        self.view_w = width;
        self.view_h = height;
        1
    }
    fn render_view(&mut self, _handle: i64) -> bool {
        self.rendered = true;
        self.render_count += 1;
        true
    }
    fn now_ms(&mut self) -> i64 {
        if let Some(h) = self.clock_hook { return h(); }
        self.now_ms
    }
    fn sleep_ms(&mut self, ms: i64) {
        if let Some(h) = self.sleep_hook { h(ms); }
        if self.clock_hook.is_none() { self.now_ms += ms.max(0); }
    }
    fn next_input(&mut self) -> Option<(i32, f32, f32)> {
        if self.inputs.is_empty() { None } else { Some(self.inputs.remove(0)) }
    }
    fn draw_rect(&mut self, handle: i64, l: i32, t: i32, r: i32, b: i32) {
        self.draw_rect_color(handle, l, t, r, b, 0x00ff_8800);
    }
    fn draw_rect_color(&mut self, _handle: i64, l: i32, t: i32, r: i32, b: i32, color: u32) {
        let x0 = l.max(0) as usize;
        let y0 = t.max(0) as usize;
        let x1 = (r.max(0) as usize).min(FB_W);
        let y1 = (b.max(0) as usize).min(FB_H);
        for y in y0..y1 {
            for x in x0..x1 {
                self.pixels[y * FB_W + x] = color;
            }
        }
    }
    fn draw_circle_color(&mut self, _handle: i64, cx: i32, cy: i32, radius: i32, color: u32) {
        let r2 = (radius as i64) * (radius as i64);
        for y in 0..FB_H as i32 {
            for x in 0..FB_W as i32 {
                let dx = (x - cx) as i64;
                let dy = (y - cy) as i64;
                if dx * dx + dy * dy <= r2 {
                    self.pixels[(y as usize) * FB_W + (x as usize)] = color;
                }
            }
        }
    }
    fn clear_color(&mut self, _handle: i64, color: u32) {
        for p in self.pixels.iter_mut() { *p = color; }
    }
    fn draw_text(&mut self, _handle: i64, x: i32, y: i32, color: u32, text: &str) {
        // Tiny 5x7 bitmap glyph renderer so text is visible in the framebuffer.
        let mut cx = x;
        for ch in text.chars() {
            draw_glyph(&mut self.pixels, cx, y - 7, ch, color);
            cx += 6;
        }
    }
}

/// 5x7 bitmap font for printable ASCII (rows top to bottom, bit 4 = leftmost).
fn glyph_rows(c: char) -> [u8; 7] {
    match c {
        ' ' => [0x00,0x00,0x00,0x00,0x00,0x00,0x00],
        '0'..='9' => { let d = c as u8 - b'0'; let base = [
            [0x0E,0x11,0x13,0x15,0x19,0x11,0x0E],
            [0x04,0x0C,0x04,0x04,0x04,0x04,0x0E],
            [0x0E,0x11,0x01,0x02,0x04,0x08,0x1F],
            [0x1F,0x02,0x04,0x02,0x01,0x11,0x0E],
            [0x02,0x06,0x0A,0x12,0x1F,0x02,0x02],
            [0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E],
            [0x06,0x08,0x10,0x1E,0x11,0x11,0x0E],
            [0x1F,0x01,0x02,0x04,0x08,0x08,0x08],
            [0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E],
            [0x0E,0x11,0x11,0x0F,0x01,0x02,0x0C],
        ]; base[(d as usize).min(9)] }
        'H' => [0x11,0x11,0x11,0x1F,0x11,0x11,0x11],
        'i' => [0x04,0x00,0x0C,0x04,0x04,0x04,0x0E],
        '!' => [0x04,0x04,0x04,0x04,0x04,0x00,0x04],
        _ => [0x1F,0x11,0x11,0x11,0x11,0x11,0x1F],
    }
}
fn draw_glyph(pixels: &mut [u32], x: i32, y: i32, ch: char, color: u32) {
    let rows = glyph_rows(ch);
    for (ry, bits) in rows.iter().enumerate() {
        for rx in 0..5 {
            if (bits >> (4 - rx)) & 1 != 0 {
                let px = x + rx as i32;
                let py = y + ry as i32;
                if px >= 0 && py >= 0 && (px as usize) < FB_W && (py as usize) < FB_H {
                    pixels[(py as usize) * FB_W + (px as usize)] = color;
                }
            }
        }
    }
}

/// Deterministic hash of the framebuffer contents (FNV-1a over pixels).
pub fn fb_hash(h: &FramebufferHost) -> u64 {
    let mut v: u64 = 0xcbf29ce484222325;
    for p in h.pixels.iter() {
        for b in p.to_le_bytes() {
            v ^= b as u64;
            v = v.wrapping_mul(0x100000001b3);
        }
    }
    v
}

/// Count of lit pixels (for a simple acceptance check).
pub fn fb_lit(h: &FramebufferHost) -> usize {
    h.pixels.iter().filter(|p| **p != 0).count()
}
