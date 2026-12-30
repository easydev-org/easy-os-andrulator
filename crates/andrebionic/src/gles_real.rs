//! Real EGL 1.5 / OpenGL ES 3.x backend (A6 P0): dlopen the host's `libEGL.so.1` +
//! `libGLESv2.so.2` and forward the Android GLES entry points to the real GPU driver.
//!
//! Works headless on this host: the EGL display is created with
//! `eglGetPlatformDisplay(EGL_PLATFORM_SURFACELESS_MESA=0x31DD, null, null)` (falling back to
//! `eglGetDisplay(null)`), and rendering targets a pbuffer surface (size configurable through
//! `ANDR_GL_W` / `ANDR_GL_H`, default 64x64).  With `ANDR_GL_REAL=1` `andrebionic::register`
//! registers these functions instead of the software `gles_impl`.
//!
//! The entry points have the same C ABI as the Android NDK symbols so a JNI `.so` that imports
//! `eglGetDisplay`/`glClearColor`/... resolves them through the andrelf resolver unchanged.

#![allow(non_snake_case, dead_code)]

use core::ffi::{c_char, c_int, c_void};
use std::ffi::CStr;

const RTLD_NOW: c_int = 2;
const RTLD_GLOBAL: c_int = 0x100;

extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

macro_rules! sym {
    ($lib:expr, $name:literal, $ty:ty) => {{
        let s = unsafe { dlsym($lib, concat!($name, "\0").as_ptr() as *const c_char) };
        if s.is_null() { return None; }
        unsafe { core::mem::transmute::<*mut c_void, $ty>(s) }
    }};
}

type EglGetDisplay = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type EglGetPlatformDisplay = unsafe extern "C" fn(u32, *mut c_void, *const c_void) -> *mut c_void;
type EglInitialize = unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32) -> u32;
type EglChooseConfig = unsafe extern "C" fn(*mut c_void, *const i32, *mut *mut c_void, i32, *mut i32) -> u32;
type EglCreateContext = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *const i32) -> *mut c_void;
type EglCreatePbufferSurface = unsafe extern "C" fn(*mut c_void, *mut c_void, *const i32) -> *mut c_void;
type EglMakeCurrent = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> u32;
type EglQueryString = unsafe extern "C" fn(*mut c_void, i32) -> *const c_char;
type EglGetError = unsafe extern "C" fn() -> i32;
type EglDestroyContext = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;
type EglDestroySurface = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;
type EglTerminate = unsafe extern "C" fn(*mut c_void) -> u32;
type EglGetCurrentContext = unsafe extern "C" fn() -> *mut c_void;
type EglGetCurrentDisplay = unsafe extern "C" fn() -> *mut c_void;
type EglGetCurrentSurface = unsafe extern "C" fn(i32) -> *mut c_void;
type EglGetProcAddress = unsafe extern "C" fn(*const c_char) -> *mut c_void;

type GlGetString = unsafe extern "C" fn(u32) -> *const c_char;
type GlGetError = unsafe extern "C" fn() -> u32;
type GlClearColor = unsafe extern "C" fn(f32, f32, f32, f32);
type GlClear = unsafe extern "C" fn(u32);
type GlViewport = unsafe extern "C" fn(i32, i32, i32, i32);
type GlReadPixels = unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, *mut u8);
type GlCreateShader = unsafe extern "C" fn(u32) -> u32;
type GlShaderSource = unsafe extern "C" fn(u32, i32, *const *const c_char, *const i32);
type GlCompileShader = unsafe extern "C" fn(u32);
type GlGetShaderiv = unsafe extern "C" fn(u32, u32, *mut i32);
type GlGetShaderInfoLog = unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char);
type GlCreateProgram = unsafe extern "C" fn() -> u32;
type GlAttachShader = unsafe extern "C" fn(u32, u32);
type GlBindAttribLocation = unsafe extern "C" fn(u32, u32, *const c_char);
type GlLinkProgram = unsafe extern "C" fn(u32);
type GlGetProgramiv = unsafe extern "C" fn(u32, u32, *mut i32);
type GlGetProgramInfoLog = unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char);
type GlUseProgram = unsafe extern "C" fn(u32);
type GlGetUniformLocation = unsafe extern "C" fn(u32, *const c_char) -> i32;
type GlGetAttribLocation = unsafe extern "C" fn(u32, *const c_char) -> i32;
type GlUniform1f = unsafe extern "C" fn(i32, f32);
type GlUniform1i = unsafe extern "C" fn(i32, i32);
type GlUniform2f = unsafe extern "C" fn(i32, f32, f32);
type GlUniform3f = unsafe extern "C" fn(i32, f32, f32, f32);
type GlUniform4f = unsafe extern "C" fn(i32, f32, f32, f32, f32);
type GlUniform1fv = unsafe extern "C" fn(i32, i32, *const f32);
type GlUniform2fv = unsafe extern "C" fn(i32, i32, *const f32);
type GlUniform3fv = unsafe extern "C" fn(i32, i32, *const f32);
type GlUniform4fv = unsafe extern "C" fn(i32, i32, *const f32);
type GlUniformMatrix4fv = unsafe extern "C" fn(i32, i32, u8, *const f32);
type GlVertexAttribPointer = unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void);
type GlEnableVertexAttribArray = unsafe extern "C" fn(u32);
type GlDisableVertexAttribArray = unsafe extern "C" fn(u32);
type GlDrawArrays = unsafe extern "C" fn(u32, i32, i32);
type GlGenTextures = unsafe extern "C" fn(i32, *mut u32);
type GlDeleteTextures = unsafe extern "C" fn(i32, *const u32);
type GlBindTexture = unsafe extern "C" fn(u32, u32);
type GlActiveTexture = unsafe extern "C" fn(u32);
type GlTexImage2D = unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
type GlTexParameteri = unsafe extern "C" fn(u32, u32, i32);
type GlEnable = unsafe extern "C" fn(u32);
type GlDisable = unsafe extern "C" fn(u32);
type GlDepthFunc = unsafe extern "C" fn(u32);
type GlDepthMask = unsafe extern "C" fn(u8);
type GlBlendFunc = unsafe extern "C" fn(u32, u32);
type GlFinish = unsafe extern "C" fn();
type GlFlush = unsafe extern "C" fn();
type GlGetIntegerv = unsafe extern "C" fn(u32, *mut i32);
type GlScissor = unsafe extern "C" fn(i32, i32, i32, i32);
type GlPixelStorei = unsafe extern "C" fn(u32, i32);
type GlBindBuffer = unsafe extern "C" fn(u32, u32);
type GlBindFramebuffer = unsafe extern "C" fn(u32, u32);
type GlBindRenderbuffer = unsafe extern "C" fn(u32, u32);
type GlBlendEquation = unsafe extern "C" fn(u32);
type GlBufferData = unsafe extern "C" fn(u32, i64, *const c_void, u32);
type GlBufferSubData = unsafe extern "C" fn(u32, i64, i64, *const c_void);
type GlCheckFramebufferStatus = unsafe extern "C" fn(u32) -> u32;
type GlColorMask = unsafe extern "C" fn(u8, u8, u8, u8);
type GlDeleteBuffers = unsafe extern "C" fn(i32, *const u32);
type GlDeleteFramebuffers = unsafe extern "C" fn(i32, *const u32);
type GlDeleteProgram = unsafe extern "C" fn(u32);
type GlDeleteRenderbuffers = unsafe extern "C" fn(i32, *const u32);
type GlDeleteShader = unsafe extern "C" fn(u32);
type GlDrawElements = unsafe extern "C" fn(u32, i32, u32, *const c_void);
type GlFramebufferRenderbuffer = unsafe extern "C" fn(u32, u32, u32, u32);
type GlFramebufferTexture2D = unsafe extern "C" fn(u32, u32, u32, u32, i32);
type GlGenBuffers = unsafe extern "C" fn(i32, *mut u32);
type GlGenFramebuffers = unsafe extern "C" fn(i32, *mut u32);
type GlGenRenderbuffers = unsafe extern "C" fn(i32, *mut u32);
type GlGenerateMipmap = unsafe extern "C" fn(u32);
type GlGetBufferParameteriv = unsafe extern "C" fn(u32, u32, *mut i32);
type GlGetRenderbufferParameteriv = unsafe extern "C" fn(u32, u32, *mut i32);
type GlGetShaderPrecisionFormat = unsafe extern "C" fn(u32, u32, *mut i32, *mut i32);
type GlIsTexture = unsafe extern "C" fn(u32) -> u8;
type GlRenderbufferStorage = unsafe extern "C" fn(u32, u32, i32, i32);
type GlTexParameterf = unsafe extern "C" fn(u32, u32, f32);
type GlTexParameterfv = unsafe extern "C" fn(u32, u32, *const f32);
type GlTexParameteriv = unsafe extern "C" fn(u32, u32, *const i32);
type GlTexSubImage2D = unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
type GlUniform1iv = unsafe extern "C" fn(i32, i32, *const i32);
type GlUniform2i = unsafe extern "C" fn(i32, i32, i32);
type GlUniform2iv = unsafe extern "C" fn(i32, i32, *const i32);
type GlUniform3i = unsafe extern "C" fn(i32, i32, i32, i32);
type GlUniform3iv = unsafe extern "C" fn(i32, i32, *const i32);
type GlUniform4i = unsafe extern "C" fn(i32, i32, i32, i32, i32);
type GlUniform4iv = unsafe extern "C" fn(i32, i32, *const i32);
type GlUniformMatrix2fv = unsafe extern "C" fn(i32, i32, u8, *const f32);
type GlUniformMatrix3fv = unsafe extern "C" fn(i32, i32, u8, *const f32);


macro_rules! api {
    ($($name:ident : $ty:ty),* $(,)?) => {
        #[allow(non_snake_case)]
        struct Api { $($name: $ty),* }
    };
}
api!(
    eglGetDisplay: EglGetDisplay,
    eglInitialize: EglInitialize,
    eglChooseConfig: EglChooseConfig,
    eglCreateContext: EglCreateContext,
    eglCreatePbufferSurface: EglCreatePbufferSurface,
    eglMakeCurrent: EglMakeCurrent,
    eglQueryString: EglQueryString,
    eglGetError: EglGetError,
    eglDestroyContext: EglDestroyContext,
    eglDestroySurface: EglDestroySurface,
    eglTerminate: EglTerminate,
    eglGetCurrentContext: EglGetCurrentContext,
    eglGetCurrentDisplay: EglGetCurrentDisplay,
    eglGetCurrentSurface: EglGetCurrentSurface,
    eglGetProcAddress: EglGetProcAddress,
    glGetString: GlGetString,
    glGetError: GlGetError,
    glClearColor: GlClearColor,
    glClear: GlClear,
    glViewport: GlViewport,
    glReadPixels: GlReadPixels,
    glCreateShader: GlCreateShader,
    glShaderSource: GlShaderSource,
    glCompileShader: GlCompileShader,
    glGetShaderiv: GlGetShaderiv,
    glGetShaderInfoLog: GlGetShaderInfoLog,
    glCreateProgram: GlCreateProgram,
    glAttachShader: GlAttachShader,
    glBindAttribLocation: GlBindAttribLocation,
    glLinkProgram: GlLinkProgram,
    glGetProgramiv: GlGetProgramiv,
    glGetProgramInfoLog: GlGetProgramInfoLog,
    glUseProgram: GlUseProgram,
    glGetUniformLocation: GlGetUniformLocation,
    glGetAttribLocation: GlGetAttribLocation,
    glUniform1f: GlUniform1f,
    glUniform1i: GlUniform1i,
    glUniform2f: GlUniform2f,
    glUniform3f: GlUniform3f,
    glUniform4f: GlUniform4f,
    glUniform1fv: GlUniform1fv,
    glUniform2fv: GlUniform2fv,
    glUniform3fv: GlUniform3fv,
    glUniform4fv: GlUniform4fv,
    glUniformMatrix4fv: GlUniformMatrix4fv,
    glVertexAttribPointer: GlVertexAttribPointer,
    glEnableVertexAttribArray: GlEnableVertexAttribArray,
    glDisableVertexAttribArray: GlDisableVertexAttribArray,
    glDrawArrays: GlDrawArrays,
    glGenTextures: GlGenTextures,
    glDeleteTextures: GlDeleteTextures,
    glBindTexture: GlBindTexture,
    glActiveTexture: GlActiveTexture,
    glTexImage2D: GlTexImage2D,
    glTexParameteri: GlTexParameteri,
    glEnable: GlEnable,
    glDisable: GlDisable,
    glDepthFunc: GlDepthFunc,
    glDepthMask: GlDepthMask,
    glBlendFunc: GlBlendFunc,
    glFinish: GlFinish,
    glFlush: GlFlush,
    glGetIntegerv: GlGetIntegerv,
    glScissor: GlScissor,
    glPixelStorei: GlPixelStorei,
    glBindBuffer: GlBindBuffer,
    glBindFramebuffer: GlBindFramebuffer,
    glBindRenderbuffer: GlBindRenderbuffer,
    glBlendEquation: GlBlendEquation,
    glBufferData: GlBufferData,
    glBufferSubData: GlBufferSubData,
    glCheckFramebufferStatus: GlCheckFramebufferStatus,
    glColorMask: GlColorMask,
    glDeleteBuffers: GlDeleteBuffers,
    glDeleteFramebuffers: GlDeleteFramebuffers,
    glDeleteProgram: GlDeleteProgram,
    glDeleteRenderbuffers: GlDeleteRenderbuffers,
    glDeleteShader: GlDeleteShader,
    glDrawElements: GlDrawElements,
    glFramebufferRenderbuffer: GlFramebufferRenderbuffer,
    glFramebufferTexture2D: GlFramebufferTexture2D,
    glGenBuffers: GlGenBuffers,
    glGenFramebuffers: GlGenFramebuffers,
    glGenRenderbuffers: GlGenRenderbuffers,
    glGenerateMipmap: GlGenerateMipmap,
    glGetBufferParameteriv: GlGetBufferParameteriv,
    glGetRenderbufferParameteriv: GlGetRenderbufferParameteriv,
    glGetShaderPrecisionFormat: GlGetShaderPrecisionFormat,
    glIsTexture: GlIsTexture,
    glRenderbufferStorage: GlRenderbufferStorage,
    glTexParameterf: GlTexParameterf,
    glTexParameterfv: GlTexParameterfv,
    glTexParameteriv: GlTexParameteriv,
    glTexSubImage2D: GlTexSubImage2D,
    glUniform1iv: GlUniform1iv,
    glUniform2i: GlUniform2i,
    glUniform2iv: GlUniform2iv,
    glUniform3i: GlUniform3i,
    glUniform3iv: GlUniform3iv,
    glUniform4i: GlUniform4i,
    glUniform4iv: GlUniform4iv,
    glUniformMatrix2fv: GlUniformMatrix2fv,
    glUniformMatrix3fv: GlUniformMatrix3fv,
);


fn load_api(egl: *mut c_void, gles: *mut c_void) -> Option<Api> {
    unsafe {
        Some(Api {
eglGetDisplay: sym!(egl, "eglGetDisplay", EglGetDisplay),
                eglInitialize: sym!(egl, "eglInitialize", EglInitialize),
                eglChooseConfig: sym!(egl, "eglChooseConfig", EglChooseConfig),
                eglCreateContext: sym!(egl, "eglCreateContext", EglCreateContext),
                eglCreatePbufferSurface: sym!(egl, "eglCreatePbufferSurface", EglCreatePbufferSurface),
                eglMakeCurrent: sym!(egl, "eglMakeCurrent", EglMakeCurrent),
                eglQueryString: sym!(egl, "eglQueryString", EglQueryString),
                eglGetError: sym!(egl, "eglGetError", EglGetError),
                eglDestroyContext: sym!(egl, "eglDestroyContext", EglDestroyContext),
                eglDestroySurface: sym!(egl, "eglDestroySurface", EglDestroySurface),
                eglTerminate: sym!(egl, "eglTerminate", EglTerminate),
                eglGetCurrentContext: sym!(egl, "eglGetCurrentContext", EglGetCurrentContext),
                eglGetCurrentDisplay: sym!(egl, "eglGetCurrentDisplay", EglGetCurrentDisplay),
                eglGetCurrentSurface: sym!(egl, "eglGetCurrentSurface", EglGetCurrentSurface),
                eglGetProcAddress: sym!(egl, "eglGetProcAddress", EglGetProcAddress),
                glGetString: sym!(gles, "glGetString", GlGetString),
                glGetError: sym!(gles, "glGetError", GlGetError),
                glClearColor: sym!(gles, "glClearColor", GlClearColor),
                glClear: sym!(gles, "glClear", GlClear),
                glViewport: sym!(gles, "glViewport", GlViewport),
                glReadPixels: sym!(gles, "glReadPixels", GlReadPixels),
                glCreateShader: sym!(gles, "glCreateShader", GlCreateShader),
                glShaderSource: sym!(gles, "glShaderSource", GlShaderSource),
                glCompileShader: sym!(gles, "glCompileShader", GlCompileShader),
                glGetShaderiv: sym!(gles, "glGetShaderiv", GlGetShaderiv),
                glGetShaderInfoLog: sym!(gles, "glGetShaderInfoLog", GlGetShaderInfoLog),
                glCreateProgram: sym!(gles, "glCreateProgram", GlCreateProgram),
                glAttachShader: sym!(gles, "glAttachShader", GlAttachShader),
                glBindAttribLocation: sym!(gles, "glBindAttribLocation", GlBindAttribLocation),
                glLinkProgram: sym!(gles, "glLinkProgram", GlLinkProgram),
                glGetProgramiv: sym!(gles, "glGetProgramiv", GlGetProgramiv),
                glGetProgramInfoLog: sym!(gles, "glGetProgramInfoLog", GlGetProgramInfoLog),
                glUseProgram: sym!(gles, "glUseProgram", GlUseProgram),
                glGetUniformLocation: sym!(gles, "glGetUniformLocation", GlGetUniformLocation),
                glGetAttribLocation: sym!(gles, "glGetAttribLocation", GlGetAttribLocation),
                glUniform1f: sym!(gles, "glUniform1f", GlUniform1f),
                glUniform1i: sym!(gles, "glUniform1i", GlUniform1i),
                glUniform2f: sym!(gles, "glUniform2f", GlUniform2f),
                glUniform3f: sym!(gles, "glUniform3f", GlUniform3f),
                glUniform4f: sym!(gles, "glUniform4f", GlUniform4f),
                glUniform1fv: sym!(gles, "glUniform1fv", GlUniform1fv),
                glUniform2fv: sym!(gles, "glUniform2fv", GlUniform2fv),
                glUniform3fv: sym!(gles, "glUniform3fv", GlUniform3fv),
                glUniform4fv: sym!(gles, "glUniform4fv", GlUniform4fv),
                glUniformMatrix4fv: sym!(gles, "glUniformMatrix4fv", GlUniformMatrix4fv),
                glVertexAttribPointer: sym!(gles, "glVertexAttribPointer", GlVertexAttribPointer),
                glEnableVertexAttribArray: sym!(gles, "glEnableVertexAttribArray", GlEnableVertexAttribArray),
                glDisableVertexAttribArray: sym!(gles, "glDisableVertexAttribArray", GlDisableVertexAttribArray),
                glDrawArrays: sym!(gles, "glDrawArrays", GlDrawArrays),
                glGenTextures: sym!(gles, "glGenTextures", GlGenTextures),
                glDeleteTextures: sym!(gles, "glDeleteTextures", GlDeleteTextures),
                glBindTexture: sym!(gles, "glBindTexture", GlBindTexture),
                glActiveTexture: sym!(gles, "glActiveTexture", GlActiveTexture),
                glTexImage2D: sym!(gles, "glTexImage2D", GlTexImage2D),
                glTexParameteri: sym!(gles, "glTexParameteri", GlTexParameteri),
                glEnable: sym!(gles, "glEnable", GlEnable),
                glDisable: sym!(gles, "glDisable", GlDisable),
                glDepthFunc: sym!(gles, "glDepthFunc", GlDepthFunc),
                glDepthMask: sym!(gles, "glDepthMask", GlDepthMask),
                glBlendFunc: sym!(gles, "glBlendFunc", GlBlendFunc),
                glFinish: sym!(gles, "glFinish", GlFinish),
                glFlush: sym!(gles, "glFlush", GlFlush),
                glGetIntegerv: sym!(gles, "glGetIntegerv", GlGetIntegerv),
                glScissor: sym!(gles, "glScissor", GlScissor),
                glPixelStorei: sym!(gles, "glPixelStorei", GlPixelStorei),
                glBindBuffer: sym!(gles, "glBindBuffer", GlBindBuffer),
                glBindFramebuffer: sym!(gles, "glBindFramebuffer", GlBindFramebuffer),
                glBindRenderbuffer: sym!(gles, "glBindRenderbuffer", GlBindRenderbuffer),
                glBlendEquation: sym!(gles, "glBlendEquation", GlBlendEquation),
                glBufferData: sym!(gles, "glBufferData", GlBufferData),
                glBufferSubData: sym!(gles, "glBufferSubData", GlBufferSubData),
                glCheckFramebufferStatus: sym!(gles, "glCheckFramebufferStatus", GlCheckFramebufferStatus),
                glColorMask: sym!(gles, "glColorMask", GlColorMask),
                glDeleteBuffers: sym!(gles, "glDeleteBuffers", GlDeleteBuffers),
                glDeleteFramebuffers: sym!(gles, "glDeleteFramebuffers", GlDeleteFramebuffers),
                glDeleteProgram: sym!(gles, "glDeleteProgram", GlDeleteProgram),
                glDeleteRenderbuffers: sym!(gles, "glDeleteRenderbuffers", GlDeleteRenderbuffers),
                glDeleteShader: sym!(gles, "glDeleteShader", GlDeleteShader),
                glDrawElements: sym!(gles, "glDrawElements", GlDrawElements),
                glFramebufferRenderbuffer: sym!(gles, "glFramebufferRenderbuffer", GlFramebufferRenderbuffer),
                glFramebufferTexture2D: sym!(gles, "glFramebufferTexture2D", GlFramebufferTexture2D),
                glGenBuffers: sym!(gles, "glGenBuffers", GlGenBuffers),
                glGenFramebuffers: sym!(gles, "glGenFramebuffers", GlGenFramebuffers),
                glGenRenderbuffers: sym!(gles, "glGenRenderbuffers", GlGenRenderbuffers),
                glGenerateMipmap: sym!(gles, "glGenerateMipmap", GlGenerateMipmap),
                glGetBufferParameteriv: sym!(gles, "glGetBufferParameteriv", GlGetBufferParameteriv),
                glGetRenderbufferParameteriv: sym!(gles, "glGetRenderbufferParameteriv", GlGetRenderbufferParameteriv),
                glGetShaderPrecisionFormat: sym!(gles, "glGetShaderPrecisionFormat", GlGetShaderPrecisionFormat),
                glIsTexture: sym!(gles, "glIsTexture", GlIsTexture),
                glRenderbufferStorage: sym!(gles, "glRenderbufferStorage", GlRenderbufferStorage),
                glTexParameterf: sym!(gles, "glTexParameterf", GlTexParameterf),
                glTexParameterfv: sym!(gles, "glTexParameterfv", GlTexParameterfv),
                glTexParameteriv: sym!(gles, "glTexParameteriv", GlTexParameteriv),
                glTexSubImage2D: sym!(gles, "glTexSubImage2D", GlTexSubImage2D),
                glUniform1iv: sym!(gles, "glUniform1iv", GlUniform1iv),
                glUniform2i: sym!(gles, "glUniform2i", GlUniform2i),
                glUniform2iv: sym!(gles, "glUniform2iv", GlUniform2iv),
                glUniform3i: sym!(gles, "glUniform3i", GlUniform3i),
                glUniform3iv: sym!(gles, "glUniform3iv", GlUniform3iv),
                glUniform4i: sym!(gles, "glUniform4i", GlUniform4i),
                glUniform4iv: sym!(gles, "glUniform4iv", GlUniform4iv),
                glUniformMatrix2fv: sym!(gles, "glUniformMatrix2fv", GlUniformMatrix2fv),
                glUniformMatrix3fv: sym!(gles, "glUniformMatrix3fv", GlUniformMatrix3fv),
        })
    }
}

static mut API: Option<Api> = None;
static INIT: std::sync::Once = std::sync::Once::new();
static mut EGL_GET_PLATFORM_DISPLAY: Option<EglGetPlatformDisplay> = None;
static mut DISPLAY: *mut c_void = core::ptr::null_mut();
static mut CONTEXT: *mut c_void = core::ptr::null_mut();
static mut SURFACE: *mut c_void = core::ptr::null_mut();
static mut PBUF_W: i32 = 64;
static mut DISPLAY_MAJ: i32 = 1;
static mut DISPLAY_MIN: i32 = 5;
static mut PBUF_H: i32 = 64;
static mut READY: bool = false;

fn api() -> Option<&'static Api> { unsafe { (&*core::ptr::addr_of!(API)).as_ref() } }

/// Load libEGL + libGLESv2 and create a surfaceless EGL display with a pbuffer surface and an
/// OpenGL ES 3.x context.  Returns true when the real GPU pipeline is ready.
pub fn init() -> bool {
    unsafe {
        INIT.call_once(|| {
            let mut egl = core::ptr::null_mut();
            for n in [b"libEGL.so.1\0".as_slice(), b"libEGL.so\0".as_slice()] {
                egl = dlopen(n.as_ptr() as *const c_char, RTLD_NOW | RTLD_GLOBAL);
                if !egl.is_null() { break; }
            }
            let mut gles = core::ptr::null_mut();
            for n in [b"libGLESv2.so.2\0".as_slice(), b"libGLESv2.so\0".as_slice(), b"libGLESv2.so.2.0.0\0".as_slice()] {
                gles = dlopen(n.as_ptr() as *const c_char, RTLD_NOW | RTLD_GLOBAL);
                if !gles.is_null() { break; }
            }
            if egl.is_null() || gles.is_null() { if trace() { eprintln!("[gles_real] libEGL/libGLESv2 not loadable"); } return; }
            API = load_api(egl, gles);
            let a = match api() { Some(a) => a, None => return };
            EGL_GET_PLATFORM_DISPLAY = core::mem::transmute::<*mut c_void, Option<EglGetPlatformDisplay>>(
                dlsym(egl, b"eglGetPlatformDisplay\0".as_ptr() as *const c_char));
            // headless display: EGL_PLATFORM_SURFACELESS_MESA (0x31DD) or ANGLE-ish fallback eglGetDisplay(0)
            let mut dpy = core::ptr::null_mut();
            if let Some(f) = EGL_GET_PLATFORM_DISPLAY { dpy = f(0x31DD, core::ptr::null_mut(), core::ptr::null()); }
            if dpy.is_null() { dpy = (a.eglGetDisplay)(core::ptr::null_mut()); }
            if dpy.is_null() { if trace() { eprintln!("[gles_real] no EGL display"); } return; }
            let (mut maj, mut min) = (0i32, 0i32);
            if (a.eglInitialize)(dpy, &mut maj, &mut min) == 0 { if trace() { eprintln!("[gles_real] eglInitialize failed err={:#x}", (a.eglGetError)()); } return; }
            DISPLAY_MAJ = maj; DISPLAY_MIN = min;
            let w = std::env::var("ANDR_GL_W").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(64);
            let h = std::env::var("ANDR_GL_H").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(64);
            PBUF_W = w; PBUF_H = h;
            let cfg_attribs: [i32; 19] = [
                0x3040, 0x00000040, // EGL_RENDERABLE_TYPE = EGL_OPENGL_ES3_BIT
                0x3033, 0x0001,     // EGL_SURFACE_TYPE = EGL_PBUFFER_BIT
                0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8,
                0x3025, 24, 0x3026, 8, // depth 24, stencil 8
                0x3021, 8, 0x3038,
            ];
            let mut cfg: *mut c_void = core::ptr::null_mut();
            let mut ncfg: i32 = 0;
            if (a.eglChooseConfig)(dpy, cfg_attribs.as_ptr(), &mut cfg, 1, &mut ncfg) == 0 || ncfg < 1 {
                // fallback: minimal pbuffer config
                let minimal: [i32; 5] = [0x3033, 0x0001, 0x3040, 0x00000040, 0x3038];
                if (a.eglChooseConfig)(dpy, minimal.as_ptr(), &mut cfg, 1, &mut ncfg) == 0 || ncfg < 1 {
                    if trace() { eprintln!("[gles_real] eglChooseConfig failed err={:#x}", (a.eglGetError)()); }
                    return;
                }
            }
            let pbuf_attribs: [i32; 5] = [0x3057, w, 0x3056, h, 0x3038]; // EGL_WIDTH, EGL_HEIGHT, EGL_NONE
            let surf = (a.eglCreatePbufferSurface)(dpy, cfg, pbuf_attribs.as_ptr());
            if surf.is_null() { if trace() { eprintln!("[gles_real] eglCreatePbufferSurface failed err={:#x}", (a.eglGetError)()); } return; }
            let ctx_attribs: [i32; 3] = [0x3098, 3, 0x3038]; // EGL_CONTEXT_CLIENT_VERSION = 3
            let rc_attribs: [i32; 5] = [0x30FB /* EGL_CONTEXT_MAJOR_VERSION */, 3, 0x30FC /* MINOR */, 0, 0x3038];
            let mut ctx = (a.eglCreateContext)(dpy, cfg, core::ptr::null_mut(), ctx_attribs.as_ptr());
            if ctx.is_null() { ctx = (a.eglCreateContext)(dpy, cfg, core::ptr::null_mut(), rc_attribs.as_ptr()); }
            if ctx.is_null() { if trace() { eprintln!("[gles_real] eglCreateContext failed err={:#x}", (a.eglGetError)()); } return; }
            if (a.eglMakeCurrent)(dpy, surf, surf, ctx) == 0 { if trace() { eprintln!("[gles_real] eglMakeCurrent failed err={:#x}", (a.eglGetError)()); } return; }
            DISPLAY = dpy; CONTEXT = ctx; SURFACE = surf;
            READY = true;
            if trace() {
                let r = (a.glGetString)(0x1F01);
                let v = (a.glGetString)(0x1F02);
                let rs = if r.is_null() { String::new() } else { CStr::from_ptr(r).to_string_lossy().into_owned() };
                let vs = if v.is_null() { String::new() } else { CStr::from_ptr(v).to_string_lossy().into_owned() };
                eprintln!("[gles_real] EGL {}.{} GL_RENDERER={:?} GL_VERSION={:?}", maj, min, rs, vs);
            }
        });
        READY
    }
}

fn trace() -> bool { std::env::var("ANDR_GL_TRACE").is_ok() }

/// True when the real GPU backend has been initialized (and `ANDR_GL_REAL` requested it).
pub fn active() -> bool { unsafe { READY } }

macro_rules! gw {
    ($($name:ident),* $(,)?) => {
        $(pub unsafe extern "C" fn $name() -> i64 { 0 })*
    };
}

// ---- EGL entry points ----
pub unsafe extern "C" fn eglGetDisplay(_native: *mut c_void) -> *mut c_void {
    if !init() { return core::ptr::null_mut(); }
    if trace() { eprintln!("[gles_real] eglGetDisplay -> {:?}", DISPLAY); }
    DISPLAY
}
pub unsafe extern "C" fn eglInitialize(dpy: *mut c_void, maj: *mut i32, min: *mut i32) -> u32 {
    if !init() { return 0; }
    // init() already ran eglInitialize on the surfaceless display: only a matching display
    // (i.e. the one we created) can be reported; foreign displays are not accepted.
    if dpy != DISPLAY { return 0; }
    if !maj.is_null() { *maj = DISPLAY_MAJ; }
    if !min.is_null() { *min = DISPLAY_MIN; }
    1
}
pub unsafe extern "C" fn eglChooseConfig(_d: *mut c_void, attribs: *const i32, configs: *mut *mut c_void, size: i32, num: *mut i32) -> u32 {
    let a = match api() { Some(a) => a, None => return 0 };
    // Host is headless (surfaceless EGL): the only configs are pbuffer ones.  Android's EGL has
    // window configs too, and the Flutter engine (impeller::egl::Display) asks for
    // EGL_SURFACE_TYPE = EGL_WINDOW_BIT for its onscreen config.  Retry with PBUFFER_BIT when the
    // original request matched nothing (our eglCreateWindowSurface maps onto the pbuffer surface).
    let mut r = (a.eglChooseConfig)(DISPLAY, attribs, configs, size, num);
    let mut found = if num.is_null() { 0 } else { *num };
    if trace() { eprintln!("[gles_real] eglChooseConfig -> {} count={} err={:#x}", r, found, (a.eglGetError)()); }
    if r != 0 && found < 1 && !attribs.is_null() {
        // copy attribs, replace EGL_SURFACE_TYPE (0x3033) value with EGL_PBUFFER_BIT (0x1)
        let mut v: Vec<i32> = Vec::new();
        let mut i = 0usize;
        let mut changed = false;
        loop {
            let k = *attribs.add(i);
            v.push(k);
            if k == 0x3038 || k == 0 { break; }
            let val = *attribs.add(i + 1);
            if k == 0x3033 { v.push(0x0001); changed = true; } else { v.push(val); }
            i += 2;
        }
        if changed {
            r = (a.eglChooseConfig)(DISPLAY, v.as_ptr(), configs, size, num);
            found = if num.is_null() { 0 } else { *num };
            if trace() { eprintln!("[gles_real] eglChooseConfig(pbuffer retry) -> {} count={}", r, found); }
        }
    }
    r
}
pub unsafe extern "C" fn eglCreateContext(_d: *mut c_void, cfg: *mut c_void, share: *mut c_void, attribs: *const i32) -> *mut c_void {
    if !init() { return core::ptr::null_mut(); }
    let a = match api() { Some(a) => a, None => return core::ptr::null_mut() };
    // Real driver context on the surfaceless display (shared with `share` when given).
    let c = (a.eglCreateContext)(DISPLAY, cfg, share, attribs);
    if trace() { eprintln!("[gles_real] eglCreateContext(cfg={:?}, share={:?}) -> {:?} err={:#x}", cfg, share, c, (a.eglGetError)()); }
    c
}
pub unsafe extern "C" fn eglCreateWindowSurface(_d: *mut c_void, cfg: *mut c_void, _w: *mut c_void, _attribs: *const i32) -> *mut c_void {
    // Headless host: there is no real window system, so every window surface is backed by a real
    // pbuffer surface of the requested size with the requested config.
    if !init() { return core::ptr::null_mut(); }
    let a = match api() { Some(a) => a, None => return core::ptr::null_mut() };
    let w = std::env::var("ANDR_GL_W").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(360);
    let h = std::env::var("ANDR_GL_H").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(640);
    let attrs: [i32; 5] = [0x3057, w, 0x3056, h, 0x3038];
    let s = (a.eglCreatePbufferSurface)(DISPLAY, cfg, attrs.as_ptr());
    if trace() { eprintln!("[gles_real] eglCreateWindowSurface(pbuffer {}x{}) -> {:?} err={:#x}", w, h, s, (a.eglGetError)()); }
    s
}
pub unsafe extern "C" fn eglCreatePbufferSurface(_d: *mut c_void, cfg: *mut c_void, attribs: *const i32) -> *mut c_void {
    if !init() { return core::ptr::null_mut(); }
    let a = match api() { Some(a) => a, None => return core::ptr::null_mut() };
    let s = (a.eglCreatePbufferSurface)(DISPLAY, cfg, attribs);
    if trace() { eprintln!("[gles_real] eglCreatePbufferSurface(cfg={:?}) -> {:?} err={:#x}", cfg, s, (a.eglGetError)()); }
    s
}
pub unsafe extern "C" fn eglMakeCurrent(_d: *mut c_void, draw: *mut c_void, read: *mut c_void, ctx: *mut c_void) -> u32 {
    if !init() { return 0; }
    let a = match api() { Some(a) => a, None => return 0 };
    // Exact EGL semantics: eglMakeCurrent(dpy, NO_SURFACE, NO_SURFACE, NO_CONTEXT) releases the
    // calling thread's current context; otherwise bind the given real surface/context pair.
    let r = (a.eglMakeCurrent)(DISPLAY, draw, read, ctx);
    if trace() { eprintln!("[gles_real] eglMakeCurrent(draw={:?} read={:?} ctx={:?}) -> {} err={:#x}", draw, read, ctx, r, (a.eglGetError)()); }
    r
}
pub unsafe extern "C" fn eglSwapBuffers(_d: *mut c_void, _s: *mut c_void) -> u32 {
    // Capture the frame that Flutter/Impeller just rendered into the pbuffer so the host can fold
    // it into its framebuffer (headless: there is no compositor to consume the swap).
    if let Some(a) = api() {
        (a.glFinish)();
        let mut vp = [0i32; 4];
        (a.glGetIntegerv)(0x0BA2 /* GL_VIEWPORT */, vp.as_mut_ptr());
        let (mut w, mut h) = (vp[2], vp[3]);
        if w <= 0 || h <= 0 { w = PBUF_W; h = PBUF_H; }
        if w > 0 && h > 0 && w <= 4096 && h <= 4096 {
            let n = (w as usize) * (h as usize) * 4;
            let mut buf = vec![0u8; n];
            (a.glPixelStorei)(0x0D05 /* GL_PACK_ALIGNMENT */, 1);
            (a.glReadPixels)(0, 0, w, h, 0x1908, 0x1401, buf.as_mut_ptr());
            let mut lit = 0usize;
            let mut nonzero = 0usize;
            for px in buf.chunks_exact(4) {
                if px[0] != 0 || px[1] != 0 || px[2] != 0 { nonzero += 1; }
                if px[3] != 0 { lit += 1; }
            }
            if trace() { eprintln!("[gles_real] eglSwapBuffers readback {}x{} nonzero={} a!=0={}", w, h, nonzero, lit); }
            let p = &raw mut LAST_READBACK;
            *p = Some((0, 0, w, h, buf));
        }
    }
    1
}
pub unsafe extern "C" fn eglDestroyContext(_d: *mut c_void, ctx: *mut c_void) -> u32 {
    match api() { Some(a) => (a.eglDestroyContext)(DISPLAY, ctx), None => 0 }
}
pub unsafe extern "C" fn eglDestroySurface(_d: *mut c_void, surf: *mut c_void) -> u32 {
    match api() { Some(a) => (a.eglDestroySurface)(DISPLAY, surf), None => 0 }
}
pub unsafe extern "C" fn eglTerminate(_d: *mut c_void) -> u32 { 1 }
pub unsafe extern "C" fn eglGetError() -> i32 { match api() { Some(a) => (a.eglGetError)(), None => 0x3000 } }
pub unsafe extern "C" fn eglQueryString(_d: *mut c_void, name: i32) -> *const c_char {
    let a = match api() { Some(a) => a, None => return b"\0".as_ptr() as *const c_char };
    let p = (a.eglQueryString)(DISPLAY, name);
    if p.is_null() { b"\0".as_ptr() as *const c_char } else { p }
}
pub unsafe extern "C" fn eglQuerySurface(_d: *mut c_void, _s: *mut c_void, attr: i32, val: *mut i32) -> u32 {
    if !val.is_null() { *val = match attr { 0x3057 => PBUF_W, 0x3056 => PBUF_H, _ => 0 }; }
    1
}
pub unsafe extern "C" fn eglGetCurrentContext() -> *mut c_void {
    match api() { Some(a) => (a.eglGetCurrentContext)(), None => core::ptr::null_mut() }
}
pub unsafe extern "C" fn eglGetCurrentDisplay() -> *mut c_void { if init() { DISPLAY } else { core::ptr::null_mut() } }
pub unsafe extern "C" fn eglGetCurrentSurface(which: i32) -> *mut c_void {
    match api() { Some(a) => (a.eglGetCurrentSurface)(which), None => core::ptr::null_mut() }
}
pub unsafe extern "C" fn eglGetProcAddress(name: *const c_char) -> *mut c_void {
    match api() { Some(a) => (a.eglGetProcAddress)(name), None => core::ptr::null_mut() }
}
pub unsafe extern "C" fn eglCreateImageKHR(_d: *mut c_void, _c: *mut c_void, _t: u32, _b: *mut c_void, _a: *const i32) -> *mut c_void { core::ptr::null_mut() }
pub unsafe extern "C" fn eglDestroyImageKHR(_d: *mut c_void, _i: *mut c_void) -> u32 { 1 }

// ---- GLES entry points ----
pub unsafe extern "C" fn glGetString(name: u32) -> *const c_char {
    match api() {
        Some(api_) => {
            let p = (api_.glGetString)(name);
            if trace() { eprintln!("[gles_real] glGetString({:#x}) -> {:?}", name, if p.is_null() { String::from("NULL") } else { CStr::from_ptr(p).to_string_lossy().into_owned() }); }
            if p.is_null() { b"\0".as_ptr() as *const c_char } else { p }
        }
        None => b"\0".as_ptr() as *const c_char,
    }
}
pub unsafe extern "C" fn glGetError() -> u32 { match api() { Some(api_) => (api_.glGetError)(), None => 0 } }
pub unsafe extern "C" fn glClearColor(r: f32, g: f32, b: f32, a: f32) { if let Some(api_) = api() { (api_.glClearColor)(r, g, b, a); } }
pub unsafe extern "C" fn glClear(mask: u32) { if let Some(api_) = api() { (api_.glClear)(mask); } }
pub unsafe extern "C" fn glViewport(x: i32, y: i32, w: i32, h: i32) { if let Some(api_) = api() { (api_.glViewport)(x, y, w, h); } }
static mut LAST_READBACK: Option<(i32, i32, i32, i32, Vec<u8>)> = None;
/// Copy of the most recent glReadPixels result (x, y, w, h, RGBA bytes) made by app code.
pub fn take_readback() -> Option<(i32, i32, i32, i32, Vec<u8>)> { unsafe { let p = &raw mut LAST_READBACK; (&mut *p).take() } }
pub unsafe extern "C" fn glReadPixels(x: i32, y: i32, w: i32, h: i32, fmt: u32, ty: u32, data: *mut u8) {
    if let Some(api_) = api() {
        (api_.glReadPixels)(x, y, w, h, fmt, ty, data);
        if !data.is_null() && w > 0 && h > 0 && (fmt == 0x1908 || fmt == 0x1907) {
            let bpp = if fmt == 0x1908 { 4 } else { 3 };
            let n = (w as usize) * (h as usize) * bpp;
            let mut v = vec![0u8; n];
            core::ptr::copy_nonoverlapping(data, v.as_mut_ptr(), n);
            if bpp == 3 { // expand RGB -> RGBA
                let mut v4 = vec![0u8; (w as usize) * (h as usize) * 4];
                for i in 0..(w as usize) * (h as usize) { v4[i*4] = v[i*3]; v4[i*4+1] = v[i*3+1]; v4[i*4+2] = v[i*3+2]; v4[i*4+3] = 255; }
                v = v4;
            }
            let p = &raw mut LAST_READBACK;
            *p = Some((x, y, w, h, v));
        }
    }
}
pub unsafe extern "C" fn glCreateShader(ty: u32) -> u32 { match api() { Some(api_) => (api_.glCreateShader)(ty), None => 0 } }
pub unsafe extern "C" fn glShaderSource(sh: u32, count: i32, strings: *const *const c_char, lengths: *const i32) { if let Some(api_) = api() { (api_.glShaderSource)(sh, count, strings, lengths); } }
pub unsafe extern "C" fn glCompileShader(sh: u32) { if let Some(api_) = api() { (api_.glCompileShader)(sh); } }
pub unsafe extern "C" fn glGetShaderiv(sh: u32, pname: u32, out: *mut i32) { if let Some(api_) = api() { (api_.glGetShaderiv)(sh, pname, out); } }
pub unsafe extern "C" fn glGetShaderInfoLog(sh: u32, buf: i32, len: *mut i32, info: *mut c_char) { if let Some(api_) = api() { (api_.glGetShaderInfoLog)(sh, buf, len, info); } }
pub unsafe extern "C" fn glCreateProgram() -> u32 { match api() { Some(api_) => (api_.glCreateProgram)(), None => 0 } }
pub unsafe extern "C" fn glAttachShader(p: u32, sh: u32) { if let Some(api_) = api() { (api_.glAttachShader)(p, sh); } }
pub unsafe extern "C" fn glBindAttribLocation(p: u32, index: u32, name: *const c_char) { if let Some(api_) = api() { (api_.glBindAttribLocation)(p, index, name); } }
pub unsafe extern "C" fn glLinkProgram(p: u32) { if let Some(api_) = api() { (api_.glLinkProgram)(p); } }
pub unsafe extern "C" fn glGetProgramiv(p: u32, pname: u32, out: *mut i32) { if let Some(api_) = api() { (api_.glGetProgramiv)(p, pname, out); } }
pub unsafe extern "C" fn glGetProgramInfoLog(p: u32, buf: i32, len: *mut i32, info: *mut c_char) { if let Some(api_) = api() { (api_.glGetProgramInfoLog)(p, buf, len, info); } }
pub unsafe extern "C" fn glUseProgram(p: u32) { if let Some(api_) = api() { (api_.glUseProgram)(p); } }
pub unsafe extern "C" fn glGetUniformLocation(p: u32, name: *const c_char) -> i32 { match api() { Some(api_) => (api_.glGetUniformLocation)(p, name), None => -1 } }
pub unsafe extern "C" fn glGetAttribLocation(p: u32, name: *const c_char) -> i32 { match api() { Some(api_) => (api_.glGetAttribLocation)(p, name), None => -1 } }
pub unsafe extern "C" fn glUniform1f(loc: i32, x: f32) { if let Some(api_) = api() { (api_.glUniform1f)(loc, x); } }
pub unsafe extern "C" fn glUniform1i(loc: i32, x: i32) { if let Some(api_) = api() { (api_.glUniform1i)(loc, x); } }
pub unsafe extern "C" fn glUniform2f(loc: i32, x: f32, y: f32) { if let Some(api_) = api() { (api_.glUniform2f)(loc, x, y); } }
pub unsafe extern "C" fn glUniform3f(loc: i32, x: f32, y: f32, z: f32) { if let Some(api_) = api() { (api_.glUniform3f)(loc, x, y, z); } }
pub unsafe extern "C" fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32) { if let Some(api_) = api() { (api_.glUniform4f)(loc, x, y, z, w); } }
pub unsafe extern "C" fn glUniform1fv(loc: i32, count: i32, v: *const f32) { if let Some(api_) = api() { (api_.glUniform1fv)(loc, count, v); } }
pub unsafe extern "C" fn glUniform2fv(loc: i32, count: i32, v: *const f32) { if let Some(api_) = api() { (api_.glUniform2fv)(loc, count, v); } }
pub unsafe extern "C" fn glUniform3fv(loc: i32, count: i32, v: *const f32) { if let Some(api_) = api() { (api_.glUniform3fv)(loc, count, v); } }
pub unsafe extern "C" fn glUniform4fv(loc: i32, count: i32, v: *const f32) { if let Some(api_) = api() { (api_.glUniform4fv)(loc, count, v); } }
pub unsafe extern "C" fn glUniformMatrix4fv(loc: i32, count: i32, transpose: u8, v: *const f32) { if let Some(api_) = api() { (api_.glUniformMatrix4fv)(loc, count, transpose, v); } }
pub unsafe extern "C" fn glVertexAttribPointer(index: u32, size: i32, ty: u32, normalized: u8, stride: i32, ptr: *const c_void) { if let Some(api_) = api() { (api_.glVertexAttribPointer)(index, size, ty, normalized, stride, ptr); } }
pub unsafe extern "C" fn glEnableVertexAttribArray(index: u32) { if let Some(api_) = api() { (api_.glEnableVertexAttribArray)(index); } }
pub unsafe extern "C" fn glDisableVertexAttribArray(index: u32) { if let Some(api_) = api() { (api_.glDisableVertexAttribArray)(index); } }
pub unsafe extern "C" fn glDrawArrays(mode: u32, first: i32, count: i32) { if let Some(api_) = api() { (api_.glDrawArrays)(mode, first, count); } }
pub unsafe extern "C" fn glGenTextures(n: i32, textures: *mut u32) { if let Some(api_) = api() { (api_.glGenTextures)(n, textures); } }
pub unsafe extern "C" fn glDeleteTextures(n: i32, textures: *const u32) { if let Some(api_) = api() { (api_.glDeleteTextures)(n, textures); } }
pub unsafe extern "C" fn glBindTexture(target: u32, id: u32) { if let Some(api_) = api() { (api_.glBindTexture)(target, id); } }
pub unsafe extern "C" fn glActiveTexture(unit: u32) { if let Some(api_) = api() { (api_.glActiveTexture)(unit); } }
pub unsafe extern "C" fn glTexImage2D(target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, ty: u32, data: *const c_void) { if let Some(api_) = api() { (api_.glTexImage2D)(target, level, internal, w, h, border, format, ty, data); } }
pub unsafe extern "C" fn glTexParameteri(target: u32, pname: u32, param: i32) { if let Some(api_) = api() { (api_.glTexParameteri)(target, pname, param); } }
pub unsafe extern "C" fn glEnable(cap: u32) { if let Some(api_) = api() { (api_.glEnable)(cap); } }
pub unsafe extern "C" fn glDisable(cap: u32) { if let Some(api_) = api() { (api_.glDisable)(cap); } }
pub unsafe extern "C" fn glDepthFunc(f: u32) { if let Some(api_) = api() { (api_.glDepthFunc)(f); } }
pub unsafe extern "C" fn glDepthMask(flag: u8) { if let Some(api_) = api() { (api_.glDepthMask)(flag); } }
pub unsafe extern "C" fn glBlendFunc(sf: u32, df: u32) { if let Some(api_) = api() { (api_.glBlendFunc)(sf, df); } }
pub unsafe extern "C" fn glFinish() { if let Some(api_) = api() { (api_.glFinish)(); } }
pub unsafe extern "C" fn glFlush() { if let Some(api_) = api() { (api_.glFlush)(); } }
pub unsafe extern "C" fn glGetIntegerv(pname: u32, data: *mut i32) { if let Some(api_) = api() { (api_.glGetIntegerv)(pname, data); } }
pub unsafe extern "C" fn glScissor(x: i32, y: i32, w: i32, h: i32) { if let Some(api_) = api() { (api_.glScissor)(x, y, w, h); } }
pub unsafe extern "C" fn glPixelStorei(pname: u32, param: i32) { if let Some(api_) = api() { (api_.glPixelStorei)(pname, param); } }

pub unsafe extern "C" fn glBindBuffer(t: u32, id: u32) { if let Some(api_) = api() { (api_.glBindBuffer)(t, id); } }
pub unsafe extern "C" fn glBindFramebuffer(t: u32, fb: u32) { if let Some(api_) = api() { (api_.glBindFramebuffer)(t, fb); } }
pub unsafe extern "C" fn glBindRenderbuffer(t: u32, rb: u32) { if let Some(api_) = api() { (api_.glBindRenderbuffer)(t, rb); } }
pub unsafe extern "C" fn glBlendEquation(m: u32) { if let Some(api_) = api() { (api_.glBlendEquation)(m); } }
pub unsafe extern "C" fn glBufferData(t: u32, sz: i64, d: *const c_void, u: u32) { if let Some(api_) = api() { (api_.glBufferData)(t, sz, d, u); } }
pub unsafe extern "C" fn glBufferSubData(t: u32, o: i64, sz: i64, d: *const c_void) { if let Some(api_) = api() { (api_.glBufferSubData)(t, o, sz, d); } }
pub unsafe extern "C" fn glCheckFramebufferStatus(t: u32) -> u32 { match api() { Some(api_) => (api_.glCheckFramebufferStatus)(t), None => 0 } }
pub unsafe extern "C" fn glColorMask(r: u8, g: u8, b: u8, a: u8) { if let Some(api_) = api() { (api_.glColorMask)(r, g, b, a); } }
pub unsafe extern "C" fn glDeleteBuffers(n: i32, b: *const u32) { if let Some(api_) = api() { (api_.glDeleteBuffers)(n, b); } }
pub unsafe extern "C" fn glDeleteFramebuffers(n: i32, b: *const u32) { if let Some(api_) = api() { (api_.glDeleteFramebuffers)(n, b); } }
pub unsafe extern "C" fn glDeleteProgram(p: u32) { if let Some(api_) = api() { (api_.glDeleteProgram)(p); } }
pub unsafe extern "C" fn glDeleteRenderbuffers(n: i32, b: *const u32) { if let Some(api_) = api() { (api_.glDeleteRenderbuffers)(n, b); } }
pub unsafe extern "C" fn glDeleteShader(s: u32) { if let Some(api_) = api() { (api_.glDeleteShader)(s); } }
pub unsafe extern "C" fn glDrawElements(m: u32, c: i32, t: u32, i: *const c_void) { if let Some(api_) = api() { (api_.glDrawElements)(m, c, t, i); } }
pub unsafe extern "C" fn glFramebufferRenderbuffer(t: u32, a: u32, rt: u32, rb: u32) { if let Some(api_) = api() { (api_.glFramebufferRenderbuffer)(t, a, rt, rb); } }
pub unsafe extern "C" fn glFramebufferTexture2D(t: u32, a: u32, tt: u32, tex: u32, l: i32) { if let Some(api_) = api() { (api_.glFramebufferTexture2D)(t, a, tt, tex, l); } }
pub unsafe extern "C" fn glGenBuffers(n: i32, b: *mut u32) { if let Some(api_) = api() { (api_.glGenBuffers)(n, b); } }
pub unsafe extern "C" fn glGenFramebuffers(n: i32, b: *mut u32) { if let Some(api_) = api() { (api_.glGenFramebuffers)(n, b); } }
pub unsafe extern "C" fn glGenRenderbuffers(n: i32, b: *mut u32) { if let Some(api_) = api() { (api_.glGenRenderbuffers)(n, b); } }
pub unsafe extern "C" fn glGenerateMipmap(t: u32) { if let Some(api_) = api() { (api_.glGenerateMipmap)(t); } }
pub unsafe extern "C" fn glGetBufferParameteriv(t: u32, p: u32, o: *mut i32) { if let Some(api_) = api() { (api_.glGetBufferParameteriv)(t, p, o); } }
pub unsafe extern "C" fn glGetRenderbufferParameteriv(t: u32, p: u32, o: *mut i32) { if let Some(api_) = api() { (api_.glGetRenderbufferParameteriv)(t, p, o); } }
pub unsafe extern "C" fn glGetShaderPrecisionFormat(st: u32, pt: u32, r: *mut i32, p: *mut i32) { if let Some(api_) = api() { (api_.glGetShaderPrecisionFormat)(st, pt, r, p); } }
pub unsafe extern "C" fn glIsTexture(t: u32) -> u8 { match api() { Some(api_) => (api_.glIsTexture)(t), None => 0 } }
pub unsafe extern "C" fn glRenderbufferStorage(t: u32, i: u32, w: i32, h: i32) { if let Some(api_) = api() { (api_.glRenderbufferStorage)(t, i, w, h); } }
pub unsafe extern "C" fn glTexParameterf(t: u32, p: u32, v: f32) { if let Some(api_) = api() { (api_.glTexParameterf)(t, p, v); } }
pub unsafe extern "C" fn glTexParameterfv(t: u32, p: u32, v: *const f32) { if let Some(api_) = api() { (api_.glTexParameterfv)(t, p, v); } }
pub unsafe extern "C" fn glTexParameteriv(t: u32, p: u32, v: *const i32) { if let Some(api_) = api() { (api_.glTexParameteriv)(t, p, v); } }
pub unsafe extern "C" fn glTexSubImage2D(t: u32, l: i32, x: i32, y: i32, w: i32, h: i32, f: u32, ty: u32, d: *const c_void) { if let Some(api_) = api() { (api_.glTexSubImage2D)(t, l, x, y, w, h, f, ty, d); } }
pub unsafe extern "C" fn glUniform1iv(l: i32, c: i32, v: *const i32) { if let Some(api_) = api() { (api_.glUniform1iv)(l, c, v); } }
pub unsafe extern "C" fn glUniform2i(l: i32, x: i32, y: i32) { if let Some(api_) = api() { (api_.glUniform2i)(l, x, y); } }
pub unsafe extern "C" fn glUniform2iv(l: i32, c: i32, v: *const i32) { if let Some(api_) = api() { (api_.glUniform2iv)(l, c, v); } }
pub unsafe extern "C" fn glUniform3i(l: i32, x: i32, y: i32, z: i32) { if let Some(api_) = api() { (api_.glUniform3i)(l, x, y, z); } }
pub unsafe extern "C" fn glUniform3iv(l: i32, c: i32, v: *const i32) { if let Some(api_) = api() { (api_.glUniform3iv)(l, c, v); } }
pub unsafe extern "C" fn glUniform4i(l: i32, x: i32, y: i32, z: i32, w: i32) { if let Some(api_) = api() { (api_.glUniform4i)(l, x, y, z, w); } }
pub unsafe extern "C" fn glUniform4iv(l: i32, c: i32, v: *const i32) { if let Some(api_) = api() { (api_.glUniform4iv)(l, c, v); } }
pub unsafe extern "C" fn glUniformMatrix2fv(l: i32, c: i32, t: u8, v: *const f32) { if let Some(api_) = api() { (api_.glUniformMatrix2fv)(l, c, t, v); } }
pub unsafe extern "C" fn glUniformMatrix3fv(l: i32, c: i32, t: u8, v: *const f32) { if let Some(api_) = api() { (api_.glUniformMatrix3fv)(l, c, t, v); } }
// ---- no-op entry points still imported by libflutter/Impeller (20 names) ----
macro_rules! gl_noop6 {
    ($($name:ident),* $(,)?) => {
        $(#[allow(non_snake_case)] pub unsafe extern "C" fn $name(_a: usize, _b: usize, _c: usize, _d: usize, _e: usize, _f: usize) -> usize { 0 })*
    };
}
gl_noop6!(glBlendColor, glClearStencil, glCompressedTexImage2D, glCompressedTexSubImage2D, glCopyTexSubImage2D,
    glCullFace, glEGLImageTargetTexture2DOES, glFrontFace, glGetFramebufferAttachmentParameteriv,
    glLineWidth, glStencilFunc, glStencilFuncSeparate, glStencilMask, glStencilMaskSeparate, glStencilOp,
    glStencilOpSeparate, glVertexAttrib1f, glVertexAttrib2fv, glVertexAttrib3fv, glVertexAttrib4fv);
