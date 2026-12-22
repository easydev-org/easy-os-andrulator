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
    pub view_w: i32,
    pub view_h: i32,
}

impl FramebufferHost {
    pub fn new() -> FramebufferHost {
        FramebufferHost {
            pixels: vec![0u32; FB_W * FB_H],
            logs: Vec::new(),
            rendered: false,
            view_w: 0,
            view_h: 0,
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
        true
    }
    fn now_ms(&mut self) -> i64 { 0 }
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
