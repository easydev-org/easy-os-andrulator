//! Android-facing host pieces shared between the VM and the easyos launcher.
//!
//! The launcher supplies a `Host` implementation (easyos console/framebuffer);
//! this module defines a tiny software framebuffer used by tests and as the
//! Phase 0 display surface.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::vm::{Host, SqlArg, SqlExecResult, SqlResult};
use alloc::boxed::Box;

pub const FB_W: usize = 180;
pub const FB_H: usize = 320;

/// Source-over alpha blend of `src` (ARGB) on top of `dst` (ARGB).
fn blend_over(dst: u32, src: u32) -> u32 {
    let sa = ((src >> 24) & 0xff) as u32;
    if sa == 255 { return src; }
    let da = ((dst >> 24) & 0xff) as u32;
    let inv = 255 - sa;
    let out_a = sa + (da * inv) / 255;
    if out_a == 0 { return 0; }
    let blend = |s: u32, d: u32| -> u32 {
        let sc = s * sa;
        let dc = d * da * inv / 255;
        (sc + dc) / out_a
    };
    let r = blend((src >> 16) & 0xff, (dst >> 16) & 0xff);
    let g = blend((src >> 8) & 0xff, (dst >> 8) & 0xff);
    let b = blend(src & 0xff, dst & 0xff);
    (out_a << 24) | (r << 16) | (g << 8) | b
}

pub struct FramebufferHost {
    /// Display width/height in pixels (configurable per host; defaults to FB_W/FB_H).
    pub w: usize,
    pub h: usize,
    /// Display density in dpi (160 => density 1.0).
    pub density_dpi: i32,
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
    /// Optional wall-clock source (Unix epoch ms; real time in apkrun / easyos).
    pub wall_hook: Option<fn() -> i64>,
    /// Log every drawn text run (ANDR_TEXT_LOG) useful for headless screen debugging.
    pub text_log: bool,
    pub drawn_text: Vec<alloc::string::String>,
    /// Texts drawn in the current frame (x, y, text), reset at frame start.
    pub frame_texts: Vec<(i32, i32, alloc::string::String)>,
    /// Optional host sleep (blocks the caller for ms).
    pub sleep_hook: Option<fn(i64)>,
    /// Optional host hook: pump the calling thread's Android ALooper once (non-blocking) so
    /// native fml::MessageLoopAndroid task runners make progress (Flutter platform/UI thread).
    pub pump_looper_hook: Option<fn() -> i32>,
    /// Optional text shaping hook (text, size) -> advance width in px (e.g. HarfBuzz via FFI).
    pub shape_hook: Option<fn(&str, f32) -> f32>,
    /// Optional audio decode hook (path) -> (sample_rate, channels, pcm16_le) via host decoder.
    pub media_decode_hook: Option<fn(&str) -> Option<(i32, i32, Vec<u8>)>>,
    /// Optional video decode hook (path) -> (width, height, rgba) for the first frame.
    pub video_decode_hook: Option<fn(&str) -> Option<(u32, u32, Vec<u8>)>>,
    /// Optional multi-frame video decode hook (path) -> (width, height, [rgba per frame]).
    pub video_frames_hook: Option<fn(&str) -> Option<(u32, u32, Vec<Vec<u8>>)>>,
    /// Optional real-GPU readback hook: last glReadPixels (x, y, w, h, RGBA bytes) from gles_real.
    pub gpu_readback_hook: Option<fn() -> Option<(i32, i32, i32, i32, Vec<u8>)>>,
    /// Optional Binder bridge hook (service, code, parcel bytes) -> reply parcel bytes (other OS process).
    pub binder_hook: Option<fn(&str, i32, &[u8]) -> Option<Vec<u8>>>,
    /// Optional MediaExtractor sample-lister hook (path) -> (pts_ms, keyframe, payload) list.
    pub extract_hook: Option<fn(&str) -> Option<Vec<(i64, bool, Vec<u8>)>>>,
    /// Optional concurrent Binder batch hook.
    pub binder_batch_hook: Option<fn(&str, &[i32], &[Vec<u8>]) -> Option<Vec<Option<Vec<u8>>>>>,
    /// Optional cross-process service hook: spawns a separate OS process running the target
    /// service (returns a status string) when set.
    pub service_spawn_hook: Option<fn(&str, &str) -> Option<String>>,
    /// Queued touch inputs (phase: 0=down, 1=up, 2=move; x; y).
    pub inputs: Vec<(i32, f32, f32)>,
    /// Persistent SharedPreferences blobs keyed by (package, name).
    pub prefs: Vec<(String, String, String)>,
    /// Posted system notifications (package, text).
    pub notifications: Vec<(String, String)>,
    /// Cross-app launch hook (set by the host runner): called for startActivity
    /// to another package; returns a result summary string.
    pub start_app_hook: Option<fn(&mut Vec<(String, String, String)>, &str, &str) -> Option<String>>,
    /// Optional file-backed SharedPreferences hooks (set by std hosts).
    pub prefs_load_hook: Option<fn(&str, &str) -> Option<String>>,
    pub prefs_save_hook: Option<fn(&str, &str, &str) -> bool>,
    /// Cross-app startActivity requests recorded by the host runner
    /// (component, intent) when no start_app_hook is installed.
    pub cross_requests: Vec<(String, String)>,
    /// Cross-process startService requests recorded by the host runner.
    pub service_requests: Vec<(String, String)>,
    /// Cross-process stopService requests recorded by the host runner.
    pub service_stops: Vec<String>,
    /// Resource table (resources.arsc) exposed to the framework.
    pub res: crate::android::ResData,
    /// Optional host filesystem provider.
    pub fs: Option<Box<dyn crate::vm::FsHost>>,
    /// Optional host SQLite provider.
    pub sqlite: Option<Box<dyn crate::vm::SqliteHost>>,
    /// Optional host network provider (TCP/TLS sockets).
    pub net: Option<Box<dyn crate::vm::NetHost>>,
    /// JNI native library provider (System.loadLibrary).  Default: none.
    pub native_lib: Option<Box<dyn crate::vm::NativeLibHost>>,
    /// Optional host debug logger (stderr) for diagnostics.
    pub debug_hook: Option<fn(&str)>,
}

impl FramebufferHost {
    pub fn new() -> FramebufferHost {
        FramebufferHost {
            w: FB_W,
            h: FB_H,
            density_dpi: 160,
            pixels: vec![0u32; FB_W * FB_H],
            logs: Vec::new(),
            rendered: false,
            render_count: 0,
            view_w: 0,
            view_h: 0,
            now_ms: 0,
            clock_hook: None,
            wall_hook: None,
            sleep_hook: None,
            pump_looper_hook: None,
            shape_hook: None,
            media_decode_hook: None,
            video_decode_hook: None,
            video_frames_hook: None,
            gpu_readback_hook: None,
            binder_hook: None,
            extract_hook: None,
            binder_batch_hook: None,
            service_spawn_hook: None,
            inputs: Vec::new(),
            prefs: Vec::new(),
            notifications: Vec::new(),
            start_app_hook: None,
            prefs_load_hook: None,
            prefs_save_hook: None,
            cross_requests: Vec::new(),
            service_requests: Vec::new(),
            service_stops: Vec::new(),
            res: ResData::new(),
            text_log: false,
            drawn_text: Vec::new(),
            frame_texts: Vec::new(),
            fs: None,
            sqlite: None,
            net: None,
            native_lib: None,
            debug_hook: None,
        }
    }
    /// Create a framebuffer host with a custom display geometry.
    pub fn with_size(w: usize, h: usize) -> FramebufferHost {
        let mut f = FramebufferHost::new();
        f.set_size(w, h);
        f
    }
    pub fn set_size(&mut self, w: usize, h: usize) {
        let w = w.max(1);
        let h = h.max(1);
        self.w = w;
        self.h = h;
        self.pixels = vec![0u32; w * h];
    }
}

/// Resource table data (from resources.arsc) used by the framework's
/// Resources/Theme/TypedArray/LayoutInflater.
#[derive(Default)]
pub struct ResData {
    /// id -> (type, data, string) with references resolved.
    pub values: alloc::collections::BTreeMap<u32, (u8, u32, String)>,
    /// complex entries: id -> (parent, [(attr, type, data)]).
    pub bags: alloc::collections::BTreeMap<u32, (u32, Vec<(u32, u8, u32)>)>,
    /// plurals entries: id -> [(attr_id, string)] (attr 0x01000004=other, 0x01000006=one, ...).
    pub plurals: alloc::collections::BTreeMap<u32, Vec<(u32, alloc::string::String)>>,
    /// id -> (type_name, entry_name).
    pub info: alloc::collections::BTreeMap<u32, (String, String)>,
    /// (type, entry) -> id.
    pub names: alloc::collections::BTreeMap<(String, String), u32>,
    /// file-backed resources: id -> raw bytes.
    pub files: alloc::collections::BTreeMap<u32, Vec<u8>>,
    /// layout XML resources pre-parsed into a line-based tree encoding
    /// (depth\x01name\x01attr=value\x02...).
    pub layouts: alloc::collections::BTreeMap<u32, String>,
    /// manifest theme style id.
    pub theme_id: u32,
    /// META-INF/services entries: interface name -> provider class names.
    pub services: alloc::collections::BTreeMap<String, Vec<String>>,
    /// APK assets (path relative to assets/ -> bytes).
    pub assets: alloc::collections::BTreeMap<String, Vec<u8>>,
    /// APK zip entries by full path (e.g. "com/foo/res/pids.csv") for
    /// Class.getResource / URL.openStream on classpath resources.
    pub class_resources: alloc::collections::BTreeMap<String, Vec<u8>>,
    /// Raw resources.arsc string pool (bag items with type 3 store a pool index).
    pub raw_strings: Vec<String>,
}

impl ResData {
    pub fn new() -> ResData { ResData::default() }
}

impl Host for FramebufferHost {
    fn display_width(&mut self) -> i32 { self.w as i32 }
    fn display_height(&mut self) -> i32 { self.h as i32 }
    fn display_density_dpi(&mut self) -> i32 { self.density_dpi }
    fn log(&mut self, tag: &str, msg: &str) {
        self.logs.push(alloc::format!("{}:{}", tag, msg));
    }
    fn snapshot_texts(&mut self) -> Vec<alloc::string::String> {
        self.frame_texts.iter().map(|(_, _, t)| t.clone()).collect()
    }
    fn create_view(&mut self, width: i32, height: i32) -> i64 {
        // Views are commonly created first with 0x0 and then sized by layout();
        // do not reset the display size back to zero for those.
        if width > 0 { self.view_w = width; }
        if height > 0 { self.view_h = height; }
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
    fn wall_ms(&mut self) -> i64 {
        if let Some(h) = self.wall_hook { return h(); }
        1_700_000_000_000
    }
    fn sleep_ms(&mut self, ms: i64) {
        if let Some(h) = self.sleep_hook { h(ms); }
        if self.clock_hook.is_none() { self.now_ms += ms.max(0); }
    }
    fn pump_platform_looper(&mut self) -> i32 {
        if let Some(h) = self.pump_looper_hook { h() } else { -3 }
    }
    fn next_input(&mut self) -> Option<(i32, f32, f32)> {
        if self.inputs.is_empty() { None } else { Some(self.inputs.remove(0)) }
    }
    fn prefs_load(&mut self, pkg: &str, name: &str) -> Option<String> {
        if let Some(h) = self.prefs_load_hook {
            if let Some(v) = h(pkg, name) { return Some(v); }
        }
        for (p, n, d) in self.prefs.iter() {
            if p == pkg && n == name { return Some(d.clone()); }
        }
        None
    }
    fn prefs_save(&mut self, pkg: &str, name: &str, data: &str) -> bool {
        if let Some(h) = self.prefs_save_hook {
            if h(pkg, name, data) { return true; }
        }
        for (p, n, d) in self.prefs.iter_mut() {
            if p == pkg && n == name { *d = alloc::string::String::from(data); return true; }
        }
        self.prefs.push((alloc::string::String::from(pkg), alloc::string::String::from(name), alloc::string::String::from(data)));
        true
    }
    fn notify_post(&mut self, pkg: &str, text: &str) -> bool {
        self.notifications.push((alloc::string::String::from(pkg), alloc::string::String::from(text)));
        true
    }
    fn start_app(&mut self, comp: &str, intent: &str) -> Option<String> {
        if let Some(h) = self.start_app_hook {
            if let Some(r) = h(&mut self.prefs, comp, intent) { return Some(r); }
        }
        self.cross_requests.push((alloc::string::String::from(comp), alloc::string::String::from(intent)));
        Some(alloc::format!("scheduled:{}", comp))
    }
    fn get_string(&mut self, id: u32) -> Option<alloc::string::String> {
        match self.res.values.get(&id) {
            Some((t, _, s)) if *t == 3 => Some(s.clone()),
            _ => None,
        }
    }
    fn get_color(&mut self, id: u32) -> Option<u32> {
        match self.res.values.get(&id) {
            Some((t, d, _)) if (0x1c..=0x1f).contains(t) => Some(*d),
            _ => crate::java::framework_color(id),
        }
    }
    fn res_value(&mut self, id: u32) -> Option<(u8, u32, String)> { self.res.values.get(&id).cloned() }
    fn res_bag(&mut self, id: u32) -> Option<(u32, Vec<(u32, u8, u32)>)> { self.res.bags.get(&id).cloned() }
    fn res_raw_string(&mut self, idx: u32) -> Option<alloc::string::String> { self.res.raw_strings.get(idx as usize).cloned() }
    fn res_plural(&mut self, id: u32, quantity: i32) -> Option<alloc::string::String> {
        let items = self.res.plurals.get(&id)?;
        let want = if quantity == 1 { 0x01000006u32 } else { 0x01000004u32 }; // one / other
        if let Some((_, s)) = items.iter().find(|(k, _)| *k == want) { return Some(s.clone()); }
        // Fallback for languages with more categories: prefer other, then any.
        if let Some((_, s)) = items.iter().find(|(k, _)| *k == 0x01000004) { return Some(s.clone()); }
        items.first().map(|(_, s)| s.clone())
    }
    fn res_info(&mut self, id: u32) -> Option<(String, String)> { self.res.info.get(&id).cloned() }
    fn res_find(&mut self, typ: &str, name: &str) -> Option<u32> {
        self.res.names.get(&(alloc::string::String::from(typ), alloc::string::String::from(name))).copied()
    }
    fn res_file(&mut self, id: u32) -> Option<Vec<u8>> { self.res.files.get(&id).cloned() }
    fn class_resource(&mut self, name: &str) -> Option<Vec<u8>> { self.res.class_resources.get(name).cloned() }
    fn res_layout(&mut self, id: u32) -> Option<String> { self.res.layouts.get(&id).cloned() }
    fn asset_open(&mut self, name: &str) -> Option<Vec<u8>> {
        let key = name.trim_start_matches('/');
        if let Some(v) = self.res.assets.get(key) { return Some(v.clone()); }
        self.res.assets.iter().find(|(k, _)| k.as_str() == key).map(|(_, v)| v.clone())
    }
    fn asset_list(&mut self, path: &str) -> Vec<String> {
        let p = path.trim_matches('/');
        let prefix = if p.is_empty() { String::new() } else { alloc::format!("{}/", p) };
        let mut seen: Vec<String> = Vec::new();
        let mut out: Vec<String> = Vec::new();
        for k in self.res.assets.keys() {
            if let Some(rest) = k.strip_prefix(prefix.as_str()) {
                let first = String::from(rest.split('/').next().unwrap_or(""));
                if !first.is_empty() && !seen.contains(&first) { seen.push(first.clone()); out.push(first); }
            }
        }
        out.sort();
        out
    }
    fn theme_res_id(&mut self) -> u32 { self.res.theme_id }
    fn service_providers(&mut self, interface: &str) -> Vec<String> {
        self.res.services.get(interface).cloned().unwrap_or_default()
    }
    fn start_service(&mut self, comp: &str, intent: &str) -> Option<String> {
        self.service_requests.push((alloc::string::String::from(comp), alloc::string::String::from(intent)));
        if let Some(h) = self.service_spawn_hook {
            if let Some(r) = h(comp, intent) { return Some(r); }
        }
        Some(alloc::format!("started:{}", comp))
    }
    fn stop_service(&mut self, comp: &str) -> Option<String> {
        self.service_stops.push(alloc::string::String::from(comp));
        Some(alloc::format!("stopped:{}", comp))
    }
    fn draw_rect(&mut self, handle: i64, l: i32, t: i32, r: i32, b: i32) {
        self.draw_rect_color(handle, l, t, r, b, 0x00ff_8800);
    }
    fn draw_rect_color(&mut self, _handle: i64, l: i32, t: i32, r: i32, b: i32, color: u32) {
        let a = (color >> 24) & 0xff;
        if a == 0 { return; }
        let x0 = l.max(0) as usize;
        let y0 = t.max(0) as usize;
        let x1 = (r.max(0) as usize).min(self.w);
        let y1 = (b.max(0) as usize).min(self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * self.w + x;
                self.pixels[i] = blend_over(self.pixels[i], color);
            }
        }
    }
    fn draw_circle_color(&mut self, _handle: i64, cx: i32, cy: i32, radius: i32, color: u32) {
        let a = (color >> 24) & 0xff;
        if a == 0 { return; }
        let r2 = (radius as i64) * (radius as i64);
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let dx = (x - cx) as i64;
                let dy = (y - cy) as i64;
                if dx * dx + dy * dy <= r2 {
                    let i = (y as usize) * self.w + (x as usize);
                    self.pixels[i] = blend_over(self.pixels[i], color);
                }
            }
        }
    }
    fn draw_bitmap(&mut self, _handle: i64, pixels: &[u32], w: i32, h: i32, x: i32, y: i32, dw: i32, dh: i32) {
        if w <= 0 || h <= 0 || pixels.len() < (w as usize) * (h as usize) { return; }
        let dw = if dw <= 0 { w } else { dw };
        let dh = if dh <= 0 { h } else { dh };
        for dy in 0..dh {
            let sy = (dy as i64 * h as i64 / dh as i64) as usize;
            let py = y + dy;
            if py < 0 || py >= self.h as i32 { continue; }
            for dx in 0..dw {
                let sx = (dx as i64 * w as i64 / dw as i64) as usize;
                let px = x + dx;
                if px < 0 || px >= self.w as i32 { continue; }
                let src = pixels[sy * w as usize + sx];
                if (src >> 24) == 0 { continue; }
                let i = (py as usize) * self.w + px as usize;
                self.pixels[i] = blend_over(self.pixels[i], src);
            }
        }
    }
    fn clear_color(&mut self, _handle: i64, color: u32) {
        self.frame_texts.clear();
        for p in self.pixels.iter_mut() { *p = color; }
    }
    fn set_frame(&mut self, _handle: i64, l: i32, t: i32, r: i32, b: i32) {
        // Host framebuffer is a single window: the root view is laid out from
        // (0,0). Only record bounds for views anchored at the origin so
        // offscreen pager children (e.g. laid out at x=1080) do not inflate the
        // reported window size.
        if l == 0 && t == 0 {
            if r > 0 && r > self.view_w { self.view_w = r; }
            if b > 0 && b > self.view_h { self.view_h = b; }
        }
    }
    fn set_color(&mut self, _handle: i64, color: u32) {
        if color != 0 {
            self.frame_texts.clear();
            for p in self.pixels.iter_mut() { *p = color; }
        }
    }
    fn draw_text(&mut self, _handle: i64, x: i32, y: i32, color: u32, text: &str, size: f32) {
        {
            let t = text.trim();
            if !t.is_empty() {
                if self.text_log { self.drawn_text.push(alloc::format!("TEXT {} {} c={:08x} s={} {:?}", x, y, color, size, t)); }
                self.frame_texts.push((x, y, alloc::string::String::from(t)));
            }
        }
        let size = if size <= 0.0 { 12.0 } else { size };
        match crate::font::Font::new(crate::font::DEFAULT_TTF) {
            Some(f) => f.draw_text(&mut self.pixels, self.w, self.h, x as f32, y as f32, color, text, size),
            None => {
                let mut cx = x;
                for ch in text.chars() {
                    draw_glyph(&mut self.pixels, self.w, self.h, cx, y - 7, ch, color);
                    cx += 6;
                }
            }
        }
    }
    fn measure_text(&mut self, text: &str, size: f32) -> f32 {
        let size = if size <= 0.0 { 12.0 } else { size };
        // Host-provided shaping hook (A7): apkrun can use HarfBuzz for real shaping/kerning.
        if let Some(h) = self.shape_hook { return h(text, size); }
        match crate::font::Font::new(crate::font::DEFAULT_TTF) {
            Some(f) => f.measure(text, size),
            None => text.chars().count() as f32 * size * 0.6,
        }
    }
    fn text_metrics(&mut self, size: f32) -> (f32, f32, f32) {
        let size = if size <= 0.0 { 12.0 } else { size };
        match crate::font::Font::new(crate::font::DEFAULT_TTF) {
            Some(f) => (f.ascent(size), f.descent(size), f.line_height(size)),
            None => (size * 0.8, size * 0.2, size * 1.2),
        }
    }
    fn break_text(&mut self, text: &str, start: usize, end: usize, max_width: f32, size: f32) -> (usize, f32) {
        let size = if size <= 0.0 { 12.0 } else { size };
        match crate::font::Font::new(crate::font::DEFAULT_TTF) {
            Some(f) => {
                let mut w = 0.0f32;
                let mut n = 0usize;
                for ch in text.chars().skip(start).take(end.saturating_sub(start)) {
                    let cw = f.char_advance(ch, size);
                    if w + cw > max_width && n > 0 { break; }
                    w += cw;
                    n += 1;
                }
                (n, w)
            }
            None => {
                let mut w = 0.0f32;
                let mut n = 0usize;
                for _ in text.chars().skip(start).take(end.saturating_sub(start)) {
                    let cw = size * 0.6;
                    if w + cw > max_width && n > 0 { break; }
                    w += cw;
                    n += 1;
                }
                (n, w)
            }
        }
    }
    fn fs_exists(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.exists(path) } else { false } }
    fn fs_is_file(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.is_file(path) } else { false } }
    fn fs_is_dir(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.is_dir(path) } else { false } }
    fn fs_len(&mut self, path: &str) -> i64 { if let Some(f) = self.fs.as_mut() { f.len(path) } else { 0 } }
    fn fs_mtime(&mut self, path: &str) -> i64 { if let Some(f) = self.fs.as_mut() { f.mtime(path) } else { 0 } }
    fn fs_mkdir(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.mkdir(path) } else { false } }
    fn fs_mkdirs(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.mkdirs(path) } else { false } }
    fn fs_delete(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.delete(path) } else { false } }
    fn fs_create_new_file(&mut self, path: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.create_new_file(path) } else { false } }
    fn fs_list(&mut self, path: &str) -> Vec<String> { if let Some(f) = self.fs.as_mut() { f.list(path) } else { Vec::new() } }
    fn fs_read(&mut self, path: &str) -> Option<Vec<u8>> { if let Some(f) = self.fs.as_mut() { f.read(path) } else { None } }
    fn fs_write(&mut self, path: &str, append: bool, data: &[u8]) -> bool { if let Some(f) = self.fs.as_mut() { f.write(path, append, data) } else { false } }
    fn fs_rename(&mut self, from: &str, to: &str) -> bool { if let Some(f) = self.fs.as_mut() { f.rename(from, to) } else { false } }
    fn sqlite_open(&mut self, path: &str) -> i64 { if let Some(s) = self.sqlite.as_mut() { s.open(path) } else { 0 } }
    fn sqlite_close(&mut self, handle: i64) { if let Some(s) = self.sqlite.as_mut() { s.close(handle); } }
    fn sqlite_exec(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlExecResult, String> {
        if let Some(s) = self.sqlite.as_mut() { s.exec(handle, sql, args) } else { Err(String::from("sqlite not available on this host")) }
    }
    fn sqlite_query(&mut self, handle: i64, sql: &str, args: &[SqlArg]) -> Result<SqlResult, String> {
        if let Some(s) = self.sqlite.as_mut() { s.query(handle, sql, args) } else { Err(String::from("sqlite not available on this host")) }
    }
    fn sqlite_prepare(&mut self, db: i64, sql: &str) -> i64 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_prepare(db, sql) } else { 0 } }
    fn sqlite_step(&mut self, stmt: i64) -> i32 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_step(stmt) } else { -1 } }
    fn sqlite_reset(&mut self, stmt: i64) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_reset(stmt) } else { false } }
    fn sqlite_finalize(&mut self, stmt: i64) { if let Some(s) = self.sqlite.as_mut() { s.sqlite_finalize(stmt) } }
    fn sqlite_column_count(&mut self, stmt: i64) -> i32 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_count(stmt) } else { 0 } }
    fn sqlite_column_name(&mut self, stmt: i64, idx: i32) -> String { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_name(stmt, idx) } else { String::new() } }
    fn sqlite_column_type(&mut self, stmt: i64, idx: i32) -> i32 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_type(stmt, idx) } else { 0 } }
    fn sqlite_column_long(&mut self, stmt: i64, idx: i32) -> i64 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_long(stmt, idx) } else { 0 } }
    fn sqlite_column_double(&mut self, stmt: i64, idx: i32) -> f64 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_double(stmt, idx) } else { 0.0 } }
    fn sqlite_column_text(&mut self, stmt: i64, idx: i32) -> Option<String> { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_text(stmt, idx) } else { None } }
    fn sqlite_column_blob(&mut self, stmt: i64, idx: i32) -> Option<Vec<u8>> { if let Some(s) = self.sqlite.as_mut() { s.sqlite_column_blob(stmt, idx) } else { None } }
    fn sqlite_bind_null(&mut self, stmt: i64, idx: i32) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_bind_null(stmt, idx) } else { false } }
    fn sqlite_bind_long(&mut self, stmt: i64, idx: i32, v: i64) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_bind_long(stmt, idx, v) } else { false } }
    fn sqlite_bind_double(&mut self, stmt: i64, idx: i32, v: f64) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_bind_double(stmt, idx, v) } else { false } }
    fn sqlite_bind_text(&mut self, stmt: i64, idx: i32, v: &str) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_bind_text(stmt, idx, v) } else { false } }
    fn sqlite_bind_blob(&mut self, stmt: i64, idx: i32, v: &[u8]) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_bind_blob(stmt, idx, v) } else { false } }
    fn sqlite_clear_bindings(&mut self, stmt: i64) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_clear_bindings(stmt) } else { false } }
    fn sqlite_in_transaction(&mut self, db: i64) -> bool { if let Some(s) = self.sqlite.as_mut() { s.sqlite_in_transaction(db) } else { false } }
    fn sqlite_threadsafe_mode(&mut self) -> i32 { if let Some(s) = self.sqlite.as_mut() { s.sqlite_threadsafe_mode() } else { 2 } }
    fn net_connect(&mut self, host: &str, port: i32, timeout_ms: i32) -> i64 {
        if let Some(n) = self.net.as_mut() { n.connect(host, port, timeout_ms) } else { -1 }
    }
    fn net_read(&mut self, handle: i64, buf: &mut [u8]) -> i32 {
        if let Some(n) = self.net.as_mut() { n.read(handle, buf) } else { -1 }
    }
    fn net_write(&mut self, handle: i64, data: &[u8]) -> i32 {
        if let Some(n) = self.net.as_mut() { n.write(handle, data) } else { -1 }
    }
    fn net_close(&mut self, handle: i64) {
        if let Some(n) = self.net.as_mut() { n.close(handle); }
    }
    fn net_resolve(&mut self, host: &str) -> Vec<Vec<u8>> {
        if let Some(n) = self.net.as_mut() { n.resolve(host) } else { Vec::new() }
    }
    fn net_tls_start(&mut self, handle: i64, host: &str) -> bool {
        if let Some(n) = self.net.as_mut() { n.tls_start(handle, host) } else { false }
    }
    fn net_tls_info(&mut self, handle: i64) -> Option<(String, String, Vec<Vec<u8>>)> {
        if let Some(n) = self.net.as_mut() { n.tls_info(handle) } else { None }
    }
    fn jar_verify(&mut self, sig_der: &[u8], sf_data: &[u8]) -> Option<Vec<Vec<u8>>> {
        if let Some(n) = self.net.as_mut() { n.jar_verify(sig_der, sf_data) } else { None }
    }
    fn native_load_library(&mut self, name: &str) -> bool {
        if let Some(n) = self.native_lib.as_mut() { n.load(name) } else { false }
    }
    fn native_lookup_symbol(&mut self, name: &str) -> Option<usize> {
        if let Some(n) = self.native_lib.as_mut() { n.lookup(name) } else { None }
    }
    fn debug_log(&mut self, msg: &str) { if let Some(h) = self.debug_hook { h(msg); } }
    fn media_decode_audio(&mut self, path: &str) -> Option<(i32, i32, Vec<u8>)> {
        if let Some(h) = self.media_decode_hook { h(path) } else { None }
    }
    fn media_decode_video(&mut self, path: &str) -> Option<(u32, u32, Vec<u8>)> {
        if let Some(h) = self.video_decode_hook { h(path) } else { None }
    }
    fn media_decode_video_frames(&mut self, path: &str) -> Option<(u32, u32, Vec<Vec<u8>>)> {
        if let Some(h) = self.video_frames_hook { h(path) } else { None }
    }
    fn binder_transact(&mut self, service: &str, code: i32, data: &[u8]) -> Option<Vec<u8>> {
        if let Some(h) = self.binder_hook { h(service, code, data) } else { None }
    }
    fn media_extract_samples(&mut self, path: &str) -> Option<Vec<(i64, bool, Vec<u8>)>> {
        if let Some(h) = self.extract_hook { h(path) } else { None }
    }
    fn binder_transact_batch(&mut self, service: &str, codes: &[i32], datas: &[Vec<u8>]) -> Option<Vec<Option<Vec<u8>>>> {
        if let Some(h) = self.binder_batch_hook { h(service, codes, datas) } else { None }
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
fn draw_glyph(pixels: &mut [u32], w: usize, h: usize, x: i32, y: i32, ch: char, color: u32) {
    let rows = glyph_rows(ch);
    for (ry, bits) in rows.iter().enumerate() {
        for rx in 0..5 {
            if (bits >> (4 - rx)) & 1 != 0 {
                let px = x + rx as i32;
                let py = y + ry as i32;
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    pixels[(py as usize) * w + (px as usize)] = color;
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
