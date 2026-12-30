//! andrulator — clean-room Android user-space runtime for easyos.
//!
//! This crate implements a DEX interpreter (no JVM class files, no ART, no
//! Linux syscalls): DEX parsing, class loading, object model, `java.*` builtin
//! classes in Rust, and the native hooks that connect our Kotlin `android.*`
//! framework DEX to host services (log, framebuffer, ...).

#![no_std]
#![allow(dead_code)]

extern crate alloc;

pub mod dex;
pub mod vm;
pub mod java;
pub mod javautil;
pub mod mathbig;
pub mod fileio;
pub mod android;
pub mod mathutil;
pub mod jni;
pub mod font;
pub mod net;
pub mod regex;
pub mod zip;
pub mod png;
pub mod jar;
pub mod stream;
pub mod xmltext;
pub mod jsbridge;
pub mod jsengine;
pub mod linuxfs;

pub use vm::{Host, Vm, VmError, Val, run_app};
