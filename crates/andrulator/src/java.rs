//! Rust `java.*` builtin classes for the andrulator VM.
//!
//! Every class here is registered as a normal DEX-visible class with fields
//! and method signatures; the method bodies are Rust functions.  No Java
//! sources and no OpenJDK/libcore code are involved.

use alloc::string::String;
use alloc::vec::Vec;

use crate::vm::{NativeFn, NullHost, Val, Vm, VmError};

pub const ACC_PUBLIC: u32 = 0x0001;
pub const ACC_STATIC: u32 = 0x0008;
pub const ACC_NATIVE: u32 = 0x0100;
pub const ACC_FINAL: u32 = 0x0010;
pub const ACC_INTERFACE: u32 = 0x0200;
pub const ACC_ABSTRACT: u32 = 0x0400;

pub fn register_builtins(vm: &mut Vm) {
    // java.lang.Object
    vm.reg_class("Ljava/lang/Object;", None, &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/Object;", "<init>", "()V", ACC_PUBLIC, native_noop);

    // java.lang.String
    vm.reg_class("Ljava/lang/String;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/String;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/String;", "length", "()I", ACC_PUBLIC, native_string_length);
    vm.reg_method("Ljava/lang/String;", "isEmpty", "()Z", ACC_PUBLIC, native_string_is_empty);
    vm.reg_method("Ljava/lang/String;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/lang/String;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_string_equals);

    // java.lang.Throwable (fields consumed by Rust exception paths)
    vm.reg_class("Ljava/lang/Throwable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/Throwable;", "detailMessage", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "()V", ACC_PUBLIC, native_noop);

    // java.lang.Runnable
    vm.reg_class("Ljava/lang/Runnable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/Runnable;", "run", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);

    // java.lang.NullPointerException, ClassCastException, ...
    let excs: [&str; 10] = [
        "Ljava/lang/NullPointerException;",
        "Ljava/lang/ClassCastException;",
        "Ljava/lang/ArithmeticException;",
        "Ljava/lang/NegativeArraySizeException;",
        "Ljava/lang/IllegalArgumentException;",
        "Ljava/lang/RuntimeException;",
        "Ljava/lang/IndexOutOfBoundsException;",
        "Ljava/lang/IllegalStateException;",
        "Ljava/lang/UnsupportedOperationException;",
        "Landroid/content/res/Resources$NotFoundException;",
    ];
    for e in excs.iter() {
        let sup = if *e == "Ljava/lang/RuntimeException;" {
            "Ljava/lang/Throwable;"
        } else {
            "Ljava/lang/Throwable;"
        };
        vm.reg_class(e, Some(sup), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    }
    // The *_with_string constructors of the builtin exceptions.
    let _ = &excs;

    // java.lang.System: out is absent; only pure static helpers Phase 0 needs.
    vm.reg_class("Ljava/lang/System;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/System;", "currentTimeMillis", "()J", ACC_PUBLIC | ACC_STATIC, native_current_time_millis);

    // java.lang.Math
    vm.reg_class("Ljava/lang/Math;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/Math;", "max", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_max);
    vm.reg_method("Ljava/lang/Math;", "min", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_min);
    vm.reg_method("Ljava/lang/Math;", "abs", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_abs);

    // java.lang.StringBuilder
    vm.reg_class("Ljava/lang/StringBuilder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/StringBuilder;", "value", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/StringBuilder;", "length", "()I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(C)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_char);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "()V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_sb_new_with_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(I)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_int);
    vm.reg_method("Ljava/lang/StringBuilder;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_sb_to_string);

    // java.lang.Integer / Boolean boxing helpers needed by string concat paths
    vm.reg_class("Ljava/lang/Integer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Integer;", "value", "I");
    vm.reg_method("Ljava/lang/Integer;", "<init>", "(I)V", ACC_PUBLIC, native_integer_init);
    vm.reg_method("Ljava/lang/Integer;", "intValue", "()I", ACC_PUBLIC, native_integer_int_value);
    vm.reg_method("Ljava/lang/Integer;", "valueOf", "(I)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_value_of);
    vm.reg_method("Ljava/lang/Integer;", "toString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_integer_to_string);

    vm.reg_method("Ljava/lang/Object;", "hashCode", "()I", ACC_PUBLIC, native_object_hash_code);
    vm.reg_method("Ljava/lang/Object;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_object_equals);
    vm.reg_method("Ljava/lang/Object;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_object_to_string);
}

pub fn call_native(vm: &mut Vm, id: u32, args: &[Val]) -> Result<Val, VmError> {
    let f: NativeFn = match vm.native_funcs.get(id as usize) {
        Some(f) => *f,
        None => return Err(VmError::Fatal(alloc::format!("bad native id {}", id))),
    };
    f(vm, args)
}

fn native_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_abstract(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Err(VmError::Fatal(String::from("abstract/native method called")))
}
fn native_identity(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Ref(args.first().map(|v| v.as_ref()).unwrap_or(0)))
}

fn native_string_length(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).ok_or_else(|| VmError::Fatal(String::from("String.length on non-string")))?;
    Ok(Val::Int(s.chars().count() as i32))
}
fn native_string_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).ok_or_else(|| VmError::Fatal(String::from("String.isEmpty on non-string")))?;
    Ok(Val::Int(if s.is_empty() { 1 } else { 0 }))
}
fn native_string_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = vm.str_of(args[0].as_ref());
    let b_ref = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let b = vm.str_of(b_ref);
    Ok(Val::Int(if matches!((a, b), (Some(x), Some(y)) if x == y) { 1 } else { 0 }))
}

fn native_object_hash_code(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    Ok(Val::Int(if r == 0 { 0 } else { (r as i32).wrapping_mul(0x9e3779b1u32 as i32) }))
}
fn native_object_equals(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if args[0].as_ref() == args.get(1).map(|v| v.as_ref()).unwrap_or(0) { 1 } else { 0 }))
}
fn native_object_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cls = vm.class_of(args[0].as_ref()).map(String::from).unwrap_or_else(|_| String::from("?"));
    let s = alloc::format!("@{}", cls);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}

fn native_current_time_millis(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(0))
}
fn native_math_max(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(args[0].as_int().max(args[1].as_int())))
}
fn native_math_min(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(args[0].as_int().min(args[1].as_int())))
}
fn native_math_abs(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(args[0].as_int().wrapping_abs()))
}

fn sb_state(vm: &Vm, r: u32) -> String {
    let slot = vm.instance_field_slot("Ljava/lang/StringBuilder;", "value").unwrap_or(0);
    if let Ok(o) = vm.obj(r) {
        if let Some(Val::Ref(sr)) = o.fields.get(slot) {
            if let Some(s) = vm.str_of(*sr) { return String::from(s); }
        }
    }
    String::new()
}
fn sb_store(vm: &mut Vm, r: u32, s: &str) -> Result<(), VmError> {
    let sr = vm.alloc_string(s);
    vm.set_instance_field(r, "value", Val::Ref(sr))
}
fn native_sb_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    sb_store(vm, r, "")?;
    Ok(Val::Int(0))
}
fn native_sb_new_with_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    sb_store(vm, r, &s)?;
    Ok(Val::Int(0))
}
fn native_sb_append_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    if let Some(add) = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)) { s.push_str(add); }
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    let v = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let mut tmp = String::new();
    if v == 0 { tmp.push('0'); } else {
        let neg = v < 0;
        let mut x: u64 = if neg { (-(v as i64)) as u64 } else { v as u64 };
        let mut digits: Vec<u8> = Vec::new();
        while x > 0 { digits.push(b'0' + (x % 10) as u8); x /= 10; }
        if neg { s.push('-'); }
        for d in digits.iter().rev() { tmp.push(*d as char); }
    }
    s.push_str(&tmp);
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_length(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = sb_state(vm, r);
    Ok(Val::Int(s.chars().count() as i32))
}
fn native_sb_append_object(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { s.push_str("null"); }
    else if let Some(x) = vm.str_of(o) { s.push_str(x); }
    else {
        // call receiver.toString() through the VM
        let res = vm.invoke_virtual(o, "toString()Ljava/lang/String;", &[])?;
        if let Some(x) = vm.str_of(res.as_ref()) { s.push_str(x); }
    }
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    let c = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    if let Some(ch) = char::from_u32(c) { s.push(ch); }
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = sb_state(vm, r);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

fn native_integer_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?;
    Ok(Val::Int(0))
}
fn native_integer_int_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    match vm.get_instance_field(r, "value")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn native_integer_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(r, "value", Val::Int(args[0].as_int()))?;
    Ok(Val::Ref(r))
}
fn native_integer_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_int();
    let s = alloc::format!("{}", v);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}

// ---- framework natives (android.*) -----------------------------------------

pub fn register_android_natives(vm: &mut Vm) {
    // `android.*` classes are defined by our own Kotlin framework DEX; here we
    // only register the native hooks their `external` methods resolve to.
    vm.register_native("Landroid/util/Log;", "nativeLog", "(Ljava/lang/String;Ljava/lang/String;)V", native_log_i);
    vm.register_native("Landroid/view/View;", "nativeCreateView", "(II)J", native_create_view);
    vm.register_native("Landroid/view/View;", "nativeRenderView", "(J)I", native_render_view);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawRect", "(JIIII)V", native_draw_rect);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetString", "(I)Ljava/lang/String;", native_get_string);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetColor", "(I)I", native_get_color);
    vm.register_native("Landroid/os/SystemClock;", "nativeUptimeMillis", "()J", native_uptime_ms);
}

fn native_log_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // instance method: args[0] is the Log receiver object
    let tag = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let msg = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let line = alloc::format!("[{}] {}", tag, msg);
    vm.log_lines.push(line.clone());
    vm.host.log(&tag, &msg);
    Ok(Val::Int(0))
}

fn native_create_view(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // instance method: args[0] receiver, then width, height
    let w = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let h = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Long(vm.host.create_view(w, h)))
}
fn native_render_view(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    Ok(Val::Int(if vm.host.render_view(h) { 1 } else { 0 }))
}
fn native_draw_rect(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let l = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let t = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let r = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let b = args.get(5).map(|v| v.as_int()).unwrap_or(0);
    vm.host.draw_rect(h, l, t, r, b);
    Ok(Val::Int(0))
}

fn native_get_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // receiver is Resources; arg0 = resource id
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    match vm.host.get_string(id) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Err(vm.make_exception("Landroid/content/res/Resources$NotFoundException;", &alloc::format!("string resource {:#x} not found", id))),
    }
}
fn native_get_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    match vm.host.get_color(id) {
        Some(c) => Ok(Val::Int(c as i32)),
        None => Err(vm.make_exception("Landroid/content/res/Resources$NotFoundException;", &alloc::format!("color resource {:#x} not found", id))),
    }
}
fn native_uptime_ms(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.host.now_ms()))
}

/// A host that discards output; useful for parser/VM unit tests.
pub fn null_host() -> NullHost { NullHost }
