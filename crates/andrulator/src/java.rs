//! Rust `java.*` builtin classes for the andrulator VM.
//!
//! Every class here is registered as a normal DEX-visible class with fields
//! and method signatures; the method bodies are Rust functions.  No Java
//! sources and no OpenJDK/libcore code are involved.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::vm::{NativeFn, Val, Vm, VmError};

pub const ACC_PUBLIC: u32 = 0x0001;
pub const ACC_STATIC: u32 = 0x0008;
pub const ACC_NATIVE: u32 = 0x0100;
pub const ACC_FINAL: u32 = 0x0010;
pub const ACC_INTERFACE: u32 = 0x0200;
pub const ACC_ABSTRACT: u32 = 0x0400;

pub fn register_builtins(vm: &mut Vm) {
    // java.lang.Object and the core marker interfaces must exist before any
    // other class is registered/allocated (alloc_obj -> ensure_hierarchy walks
    // the whole superclass/interface graph).
    vm.reg_class("Ljava/lang/Object;", None, &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/Object;", "<init>", "()V", ACC_PUBLIC, native_object_init);
    for (desc, sup) in [
        ("Ljava/lang/CharSequence;", "Ljava/lang/Object;"),
        ("Ljava/lang/Comparable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Iterable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Appendable;", "Ljava/lang/Object;"),
        ("Ljava/io/Serializable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Cloneable;", "Ljava/lang/Object;"),
        ("Ljava/lang/AutoCloseable;", "Ljava/lang/Object;"),
        ("Ljava/io/Closeable;", "Ljava/lang/AutoCloseable;"),
        ("Ljava/lang/Runnable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Throwable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Exception;", "Ljava/lang/Throwable;"),
        ("Ljava/lang/Error;", "Ljava/lang/Throwable;"),
        ("Ljava/lang/RuntimeException;", "Ljava/lang/Exception;"),
    ] {
        if vm.class_info(desc).is_none() {
            let iface = matches!(desc, "Ljava/lang/CharSequence;" | "Ljava/lang/Comparable;" | "Ljava/lang/Iterable;" | "Ljava/lang/Appendable;" | "Ljava/io/Serializable;" | "Ljava/lang/Cloneable;" | "Ljava/lang/AutoCloseable;" | "Ljava/io/Closeable;" | "Ljava/lang/Runnable;");
            vm.reg_class(desc, Some(sup), &[], ACC_PUBLIC | if iface { ACC_INTERFACE | ACC_ABSTRACT } else { 0 });
        }
    }
    crate::javautil::register(vm);
    crate::javautil::register_map_helpers(vm);
    crate::stream::register(vm);
    crate::mathbig::register(vm);
    crate::fileio::register(vm);
    crate::fileio::register_nio_file(vm);
    crate::net::register(vm);
    crate::jar::register(vm);

    // java.lang.String
    vm.reg_method("Ljava/lang/String;", "<init>", "()V", ACC_PUBLIC, native_string_init_empty);
    vm.reg_method("Ljava/lang/String;", "length", "()I", ACC_PUBLIC, native_string_length);
    vm.reg_method("Ljava/lang/String;", "isEmpty", "()Z", ACC_PUBLIC, native_string_is_empty);
    vm.reg_method("Ljava/lang/String;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/lang/String;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_string_equals);

    // java.lang.Throwable (fields consumed by Rust exception paths)
    vm.reg_class("Ljava/lang/Throwable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/Throwable;", "detailMessage", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "()V", ACC_PUBLIC, native_noop);

    // LinkageError / ExceptionInInitializerError and friends: apps catch these
    // around static initializers / reflective class loading.
    for (desc, sup) in [
        ("Ljava/lang/LinkageError;", "Ljava/lang/Error;"),
        ("Ljava/lang/ExceptionInInitializerError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/NoClassDefFoundError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/IncompatibleClassChangeError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/NoSuchMethodError;", "Ljava/lang/IncompatibleClassChangeError;"),
        ("Ljava/lang/NoSuchFieldError;", "Ljava/lang/IncompatibleClassChangeError;"),
        ("Ljava/lang/AbstractMethodError;", "Ljava/lang/IncompatibleClassChangeError;"),
        ("Ljava/lang/VerifyError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/VirtualMachineError;", "Ljava/lang/Error;"),
        ("Ljava/lang/StackOverflowError;", "Ljava/lang/VirtualMachineError;"),
        ("Ljava/lang/OutOfMemoryError;", "Ljava/lang/VirtualMachineError;"),
        ("Ljava/lang/AssertionError;", "Ljava/lang/Error;"),
        ("Ljava/lang/ThreadDeath;", "Ljava/lang/Error;"),
        ("Ljava/lang/InternalError;", "Ljava/lang/VirtualMachineError;"),
        ("Ljava/lang/UnsatisfiedLinkError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/ClassFormatError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/ClassCircularityError;", "Ljava/lang/LinkageError;"),
        ("Ljava/lang/Exception;", "Ljava/lang/Throwable;"),
    ] {
        if vm.class_info(desc).is_none() {
            vm.reg_class(desc, Some(sup), &[], ACC_PUBLIC);
        }
        if vm.class_info(desc).map(|c| c.methods.get("<init>()V").is_none()).unwrap_or(false) {
            vm.reg_method(desc, "<init>", "()V", ACC_PUBLIC, native_noop);
        }
        if vm.class_info(desc).map(|c| c.methods.get("<init>(Ljava/lang/String;)V").is_none()).unwrap_or(false) {
            vm.reg_method(desc, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_exc_init_msg);
        }
        if vm.class_info(desc).map(|c| c.methods.get("<init>(Ljava/lang/String;Ljava/lang/Throwable;)V").is_none()).unwrap_or(false) {
            vm.reg_method(desc, "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_exc_init_msg);
        }
        if vm.class_info(desc).map(|c| c.methods.get("<init>(Ljava/lang/Throwable;)V").is_none()).unwrap_or(false) {
            vm.reg_method(desc, "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_exc_init_cause);
        }
    }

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
            "Ljava/lang/Exception;"
        } else if *e == "Landroid/content/res/Resources$NotFoundException;" {
            "Ljava/lang/RuntimeException;"
        } else {
            "Ljava/lang/Throwable;"
        };
        vm.reg_class(e, Some(sup), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_exc_init_msg);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_exc_init_msg);
    }
    // The *_with_string constructors of the builtin exceptions.
    let _ = &excs;

    // java.lang.System: out is absent; only pure static helpers Phase 0 needs.
    vm.reg_class("Ljava/lang/System;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/System;", "currentTimeMillis", "()J", ACC_PUBLIC | ACC_STATIC, native_current_time_millis);
    vm.reg_method("Ljava/lang/System;", "gc", "()V", ACC_PUBLIC | ACC_STATIC, native_system_gc);
    vm.reg_method("Ljava/lang/System;", "runFinalization", "()V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "nanoTime", "()J", ACC_PUBLIC | ACC_STATIC, native_nano_time);
    vm.reg_class("Ljava/lang/SecurityManager;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/AccessController;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/AccessController;", "doPrivileged", "(Ljava/security/PrivilegedAction;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_do_privileged);
    vm.reg_method("Ljava/security/AccessController;", "doPrivileged", "(Ljava/security/PrivilegedExceptionAction;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_do_privileged);
    vm.reg_method("Ljava/security/AccessController;", "getStackAccessControlContext", "()Ljava/security/AccessControlContext;", ACC_PUBLIC | ACC_STATIC, jv_null_ref);
    vm.reg_method("Ljava/security/AccessController;", "checkPermission", "(Ljava/security/Permission;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/security/AccessController;", "checkPermission", "(Ljava/security/Permission;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_class("Ljava/security/PrivilegedAction;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/security/PrivilegedAction;", "run", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/security/PrivilegedExceptionAction;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/security/PrivilegedExceptionAction;", "run", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/security/AccessControlContext;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/Permission;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/Permission;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/security/Permission;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_pkg_init_name);
    vm.reg_method("Ljava/security/Permission;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_package_name);
    vm.reg_method("Ljava/security/Permission;", "implies", "(Ljava/security/Permission;)Z", ACC_PUBLIC, native_zero);
    vm.reg_class("Ljava/security/BasicPermission;", Some("Ljava/security/Permission;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/BasicPermission;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_pkg_init_name);
    vm.reg_class("Ljava/lang/RuntimePermission;", Some("Ljava/security/BasicPermission;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/RuntimePermission;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_pkg_init_name);
    vm.reg_method("Ljava/lang/RuntimePermission;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_pkg_init_name);
    vm.reg_class("Ljava/lang/SecurityException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/SecurityManager;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/SecurityManager;", "checkPermission", "(Ljava/security/Permission;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/SecurityManager;", "checkRead", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/SecurityManager;", "checkWrite", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/SecurityManager;", "checkAccess", "(Ljava/lang/Thread;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "getSecurityManager", "()Ljava/lang/SecurityManager;", ACC_PUBLIC | ACC_STATIC, native_get_security_manager);
    vm.reg_method("Ljava/lang/System;", "setSecurityManager", "(Ljava/lang/SecurityManager;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "loadLibrary", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_system_load_library);
    vm.reg_method("Ljava/lang/System;", "load", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_system_load_library);
    vm.reg_method("Ljava/lang/System;", "getenv", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_system_getenv);
    vm.reg_method("Ljava/lang/System;", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_system_get_property);
    vm.reg_method("Ljava/lang/System;", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_system_get_property_default);
    vm.reg_method("Ljava/lang/System;", "setProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_system_set_property);
    vm.reg_method("Ljava/lang/System;", "getProperties", "()Ljava/util/Properties;", ACC_PUBLIC | ACC_STATIC, native_system_get_properties);
    vm.reg_method("Ljava/lang/System;", "lineSeparator", "()Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_line_separator);
    vm.reg_static_field("Ljava/lang/System;", "out", "Ljava/io/PrintStream;");
    vm.reg_static_field("Ljava/lang/System;", "err", "Ljava/io/PrintStream;");
    vm.reg_static_field("Ljava/lang/System;", "in", "Ljava/io/InputStream;");
    vm.reg_method("Ljava/lang/System;", "setOut", "(Ljava/io/PrintStream;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "setErr", "(Ljava/io/PrintStream;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "setIn", "(Ljava/io/InputStream;)V", ACC_PUBLIC | ACC_STATIC, native_noop);

    // java.lang.Math
    vm.reg_class("Ljava/lang/Math;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/Math;", "max", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_max);
    vm.reg_method("Ljava/lang/Math;", "min", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_min);
    vm.reg_method("Ljava/lang/Math;", "abs", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_abs);

    // java.lang.StringBuilder
    vm.reg_class("Ljava/lang/StringBuilder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/StringBuilder;", "value", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(C)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_char);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Z)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_bool);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(J)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_long);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(F)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_float);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(D)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_double);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_seq);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "([C)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "([CII)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "([CII)Ljava/lang/Appendable;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "([C)Ljava/lang/Appendable;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "()V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "(I)V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_sb_new_with_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "(Ljava/lang/CharSequence;)V", ACC_PUBLIC, native_sb_new_with_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "reverse", "()Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_reverse);
    vm.reg_method("Ljava/lang/StringBuilder;", "setLength", "(I)V", ACC_PUBLIC, native_sb_set_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "delete", "(II)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_delete);
    vm.reg_method("Ljava/lang/StringBuilder;", "deleteCharAt", "(I)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_delete_char_at);
    vm.reg_method("Ljava/lang/StringBuilder;", "insert", "(ILjava/lang/String;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_insert_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "insert", "(IC)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_insert_char);
    vm.reg_method("Ljava/lang/StringBuilder;", "insert", "(II)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_insert_int);
    vm.reg_method("Ljava/lang/StringBuilder;", "charAt", "(I)C", ACC_PUBLIC, native_sb_char_at);
    vm.reg_method("Ljava/lang/StringBuilder;", "length", "()I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "setCharAt", "(IC)V", ACC_PUBLIC, native_sb_set_char_at);
    vm.reg_method("Ljava/lang/StringBuilder;", "indexOf", "(Ljava/lang/String;)I", ACC_PUBLIC, native_sb_index_of);
    vm.reg_method("Ljava/lang/StringBuilder;", "substring", "(I)Ljava/lang/String;", ACC_PUBLIC, native_sb_substring);
    vm.reg_method("Ljava/lang/StringBuilder;", "substring", "(II)Ljava/lang/String;", ACC_PUBLIC, native_sb_substring2);
    vm.reg_method("Ljava/lang/StringBuilder;", "subSequence", "(II)Ljava/lang/CharSequence;", ACC_PUBLIC, native_sb_subsequence);
    vm.reg_method("Ljava/lang/StringBuilder;", "chars", "()Ljava/util/stream/IntStream;", ACC_PUBLIC, |vm, a| { let s = vm.invoke_virtual(a[0].as_ref(), "toString()Ljava/lang/String;", &[])?; vm.invoke_virtual(s.as_ref(), "chars()Ljava/util/stream/IntStream;", &[]) });
    vm.reg_method("Ljava/lang/StringBuilder;", "codePoints", "()Ljava/util/stream/IntStream;", ACC_PUBLIC, |vm, a| { let s = vm.invoke_virtual(a[0].as_ref(), "toString()Ljava/lang/String;", &[])?; vm.invoke_virtual(s.as_ref(), "codePoints()Ljava/util/stream/IntStream;", &[]) });
    vm.reg_method("Ljava/lang/StringBuilder;", "codePointAt", "(I)I", ACC_PUBLIC, native_sb_codepoint_at);
    vm.reg_method("Ljava/lang/StringBuilder;", "isEmpty", "()Z", ACC_PUBLIC, native_sb_is_empty);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/StringBuilder;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(I)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_int);
    vm.reg_method("Ljava/lang/StringBuilder;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_sb_to_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "getChars", "(II[CI)V", ACC_PUBLIC, native_sb_get_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "getChars", "(II[Ljava/lang/CharSequence;I)V", ACC_PUBLIC, native_sb_get_chars);
    vm.reg_method("Ljava/lang/StringBuilder;", "capacity", "()I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "ensureCapacity", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/StringBuilder;", "trimToSize", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/StringBuilder;", "replace", "(IILjava/lang/String;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_replace);
    vm.reg_method("Ljava/lang/StringBuilder;", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_codepoint);
    vm.reg_method("Ljava/lang/StringBuilder;", "codePointCount", "(II)I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "offsetByCodePoints", "(II)I", ACC_PUBLIC, native_sb_offset_by_cp);
    vm.reg_method("Ljava/lang/StringBuilder;", "lastIndexOf", "(Ljava/lang/String;)I", ACC_PUBLIC, native_sb_last_index_of);
    vm.reg_method("Ljava/lang/StringBuilder;", "indexOf", "(Ljava/lang/String;I)I", ACC_PUBLIC, native_sb_index_of_from);
    vm.reg_method("Ljava/lang/StringBuilder;", "lastIndexOf", "(Ljava/lang/String;I)I", ACC_PUBLIC, native_sb_last_index_of);

    // java.lang.StringBuffer (pre-Java-5 mutable string; same semantics as StringBuilder)
    vm.reg_class("Ljava/lang/StringBuffer;", Some("Ljava/lang/StringBuilder;"), &["Ljava/lang/CharSequence;", "Ljava/lang/Appendable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/StringBuffer;", "<init>", "()V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuffer;", "<init>", "(I)V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuffer;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_sb_new_with_string);
    vm.reg_method("Ljava/lang/StringBuffer;", "<init>", "(Ljava/lang/CharSequence;)V", ACC_PUBLIC, native_sb_new_with_string);
    for m in ["append", "insert", "delete", "deleteCharAt", "replace", "reverse", "setCharAt", "setLength", "substring", "charAt", "length", "capacity", "indexOf", "lastIndexOf", "toString", "getChars", "ensureCapacity", "trimToSize", "codePointAt", "codePointCount", "offsetByCodePoints", "isEmpty", "appendCodePoint"] {
        let _ = m;
    }
    // forward the StringBuilder methods on StringBuffer with covariant return types
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_string);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(C)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_char);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(I)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_int);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(J)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_long);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(Z)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_bool);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(F)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_float);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(D)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_double);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "([C)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "([CII)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_chars);
    vm.reg_method("Ljava/lang/StringBuffer;", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_append_seq);
    vm.reg_method("Ljava/lang/StringBuffer;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_sb_to_string);
    vm.reg_method("Ljava/lang/StringBuffer;", "length", "()I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuffer;", "charAt", "(I)C", ACC_PUBLIC, native_sb_char_at);
    vm.reg_method("Ljava/lang/StringBuffer;", "setCharAt", "(IC)V", ACC_PUBLIC, native_sb_set_char_at);
    vm.reg_method("Ljava/lang/StringBuffer;", "setLength", "(I)V", ACC_PUBLIC, native_sb_set_length);
    vm.reg_method("Ljava/lang/StringBuffer;", "reverse", "()Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_reverse);
    vm.reg_method("Ljava/lang/StringBuffer;", "delete", "(II)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_delete);
    vm.reg_method("Ljava/lang/StringBuffer;", "deleteCharAt", "(I)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_delete_char_at);
    vm.reg_method("Ljava/lang/StringBuffer;", "insert", "(ILjava/lang/String;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_insert_string);
    vm.reg_method("Ljava/lang/StringBuffer;", "insert", "(IC)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_insert_char);
    vm.reg_method("Ljava/lang/StringBuffer;", "insert", "(II)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_insert_int);
    vm.reg_method("Ljava/lang/StringBuffer;", "replace", "(IILjava/lang/String;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_sb_replace);
    vm.reg_method("Ljava/lang/StringBuffer;", "indexOf", "(Ljava/lang/String;)I", ACC_PUBLIC, native_sb_index_of);
    vm.reg_method("Ljava/lang/StringBuffer;", "substring", "(I)Ljava/lang/String;", ACC_PUBLIC, native_sb_substring);
    vm.reg_method("Ljava/lang/StringBuffer;", "substring", "(II)Ljava/lang/String;", ACC_PUBLIC, native_sb_substring2);

    // java.lang.Number + boxed primitives
    vm.reg_class("Ljava/lang/Number;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/Number;", "intValue", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Number;", "longValue", "()J", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Number;", "floatValue", "()F", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Number;", "doubleValue", "()D", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);

    vm.reg_class("Ljava/lang/Integer;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Integer;", "value", "I");
    vm.reg_method("Ljava/lang/Integer;", "<init>", "(I)V", ACC_PUBLIC, native_integer_init);
    vm.reg_method("Ljava/lang/Integer;", "intValue", "()I", ACC_PUBLIC, native_integer_int_value);
    vm.reg_method("Ljava/lang/Integer;", "longValue", "()J", ACC_PUBLIC, native_integer_long_value);
    vm.reg_method("Ljava/lang/Integer;", "floatValue", "()F", ACC_PUBLIC, native_integer_float_value);
    vm.reg_method("Ljava/lang/Integer;", "doubleValue", "()D", ACC_PUBLIC, native_integer_double_value);
    vm.reg_method("Ljava/lang/Integer;", "valueOf", "(I)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_value_of);
    vm.reg_method("Ljava/lang/Integer;", "toString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_integer_to_string);
    vm.reg_method("Ljava/lang/Integer;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_integer_to_string_inst);
    vm.reg_method("Ljava/lang/Integer;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_integer_equals);
    vm.reg_method("Ljava/lang/Integer;", "rotateLeft", "(II)I", ACC_PUBLIC | ACC_STATIC, native_integer_rotl);
    vm.reg_method("Ljava/lang/Integer;", "rotateRight", "(II)I", ACC_PUBLIC | ACC_STATIC, native_integer_rotr);
    vm.reg_method("Ljava/lang/Integer;", "reverseBytes", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_revbytes);
    vm.reg_method("Ljava/lang/Integer;", "signum", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_signum);
    vm.reg_method("Ljava/lang/Integer;", "toHexString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_integer_hex);
    vm.reg_method("Ljava/lang/Integer;", "decode", "(Ljava/lang/String;)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_decode);
    vm.reg_method("Ljava/lang/Integer;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_value_of_str);
    vm.reg_method("Ljava/lang/Integer;", "valueOf", "(Ljava/lang/String;I)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_value_of_str_radix);
    vm.reg_method("Ljava/lang/Long;", "valueOf", "(Ljava/lang/String;I)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_value_of_str_radix);
    vm.reg_method("Ljava/lang/Integer;", "hashCode", "()I", ACC_PUBLIC, native_integer_hash);
    vm.reg_method("Ljava/lang/Integer;", "numberOfLeadingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_nlz);
    vm.reg_method("Ljava/lang/Integer;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_integer_equals);
    vm.reg_method("Ljava/lang/Integer;", "numberOfTrailingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_ntz);
    vm.reg_method("Ljava/lang/Integer;", "bitCount", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_bit_count);
    vm.reg_method("Ljava/lang/Integer;", "compare", "(II)I", ACC_PUBLIC | ACC_STATIC, native_integer_compare);
    vm.reg_method("Ljava/lang/Integer;", "compareTo", "(Ljava/lang/Integer;)I", ACC_PUBLIC, native_integer_compare_to);
    vm.reg_method("Ljava/lang/Integer;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_integer_compare_to_obj);
    vm.reg_method("Ljava/lang/Integer;", "shortValue", "()S", ACC_PUBLIC, native_integer_int_value);
    vm.reg_method("Ljava/lang/Integer;", "byteValue", "()B", ACC_PUBLIC, native_integer_int_value);
    vm.reg_method("Ljava/lang/Integer;", "hashCode", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_identity_int);
    vm.reg_method("Ljava/lang/Integer;", "parseInt", "(Ljava/lang/String;)I", ACC_PUBLIC | ACC_STATIC, native_integer_parse_int);
    vm.reg_method("Ljava/lang/Long;", "numberOfLeadingZeros", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_nlz);
    vm.reg_method("Ljava/lang/Long;", "numberOfTrailingZeros", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_ntz);
    vm.reg_method("Ljava/lang/Long;", "rotateLeft", "(JI)J", ACC_PUBLIC | ACC_STATIC, native_long_rotate_left);
    vm.reg_method("Ljava/lang/Long;", "rotateRight", "(JI)J", ACC_PUBLIC | ACC_STATIC, native_long_rotate_right);
    vm.reg_method("Ljava/lang/Long;", "numberOfLeadingZeros", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_nlz);
    vm.reg_method("Ljava/lang/Long;", "bitCount", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_bit_count);
    vm.reg_method("Ljava/lang/Long;", "compare", "(JJ)I", ACC_PUBLIC | ACC_STATIC, native_long_compare);
    vm.reg_method("Ljava/lang/Long;", "compareUnsigned", "(JJ)I", ACC_PUBLIC | ACC_STATIC, native_long_compare_unsigned);
    vm.reg_method("Ljava/lang/Long;", "divideUnsigned", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_long_divide_unsigned);
    vm.reg_method("Ljava/lang/Long;", "remainderUnsigned", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_long_remainder_unsigned);
    vm.reg_method("Ljava/lang/Long;", "toUnsignedString", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_unsigned_string);
    vm.reg_method("Ljava/lang/Long;", "toUnsignedString", "(JI)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_unsigned_string_radix);
    vm.reg_method("Ljava/lang/Long;", "parseUnsignedLong", "(Ljava/lang/String;)J", ACC_PUBLIC | ACC_STATIC, native_long_parse_unsigned);
    vm.reg_method("Ljava/lang/Long;", "parseUnsignedLong", "(Ljava/lang/String;I)J", ACC_PUBLIC | ACC_STATIC, native_long_parse_unsigned_radix);
    vm.reg_method("Ljava/lang/Long;", "compareTo", "(Ljava/lang/Long;)I", ACC_PUBLIC, native_long_compare_to);
    vm.reg_method("Ljava/lang/Long;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_long_compare_to);
    vm.reg_method("Ljava/lang/Long;", "signum", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_signum);
    vm.reg_method("Ljava/lang/Long;", "hashCode", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_hash);
    vm.reg_method("Ljava/lang/Long;", "hashCode", "()I", ACC_PUBLIC, native_long_hash_inst);
    vm.reg_method("Ljava/lang/Long;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_long_equals);
    vm.reg_method("Ljava/lang/Long;", "intValue", "()I", ACC_PUBLIC, native_long_int_value);
    vm.reg_method("Ljava/lang/Long;", "floatValue", "()F", ACC_PUBLIC, native_long_float_value);
    vm.reg_method("Ljava/lang/Long;", "doubleValue", "()D", ACC_PUBLIC, native_long_double_value);
    vm.reg_method("Ljava/lang/Long;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_long_to_string_inst);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;)J", ACC_PUBLIC | ACC_STATIC, native_long_parse);
    vm.reg_method("Ljava/lang/Long;", "decode", "(Ljava/lang/String;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_decode);
    vm.reg_method("Ljava/lang/Short;", "shortValue", "()S", ACC_PUBLIC, native_short_value);
    vm.reg_method("Ljava/lang/Short;", "intValue", "()I", ACC_PUBLIC, native_short_int_value);
    vm.reg_method("Ljava/lang/Short;", "longValue", "()J", ACC_PUBLIC, native_short_long_value);
    vm.reg_method("Ljava/lang/Short;", "floatValue", "()F", ACC_PUBLIC, native_short_float_value);
    vm.reg_method("Ljava/lang/Short;", "doubleValue", "()D", ACC_PUBLIC, native_short_double_value);
    vm.reg_method("Ljava/lang/Short;", "compareTo", "(Ljava/lang/Short;)I", ACC_PUBLIC, native_short_compare_to);
    vm.reg_method("Ljava/lang/Short;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_short_compare_to);
    vm.reg_method("Ljava/lang/Short;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_short_equals);
    vm.reg_method("Ljava/lang/Short;", "hashCode", "()I", ACC_PUBLIC, native_short_hash);

    vm.reg_class("Ljava/lang/Long;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Long;", "value", "J");
    vm.reg_method("Ljava/lang/Long;", "<init>", "(J)V", ACC_PUBLIC, native_long_init);
    vm.reg_method("Ljava/lang/Long;", "longValue", "()J", ACC_PUBLIC, native_long_long_value);
    vm.reg_method("Ljava/lang/Long;", "intValue", "()I", ACC_PUBLIC, native_long_int_value);
    vm.reg_method("Ljava/lang/Long;", "floatValue", "()F", ACC_PUBLIC, native_long_float_value);
    vm.reg_method("Ljava/lang/Long;", "doubleValue", "()D", ACC_PUBLIC, native_long_double_value);
    vm.reg_method("Ljava/lang/Long;", "valueOf", "(J)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_value_of);
    vm.reg_method("Ljava/lang/Long;", "toString", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_string);
    vm.reg_method("Ljava/lang/Long;", "toString", "(JI)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_string_radix);
    vm.reg_method("Ljava/lang/Long;", "toHexString", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_hex);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;I)J", ACC_PUBLIC | ACC_STATIC, native_long_parse_radix);
    vm.reg_method("Ljava/lang/Long;", "toBinaryString", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_binary);
    vm.reg_method("Ljava/lang/Integer;", "toString", "(II)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_int_to_string_radix);
    vm.reg_method("Ljava/lang/Integer;", "toHexString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_int_to_hex);
    vm.reg_method("Ljava/lang/Integer;", "toBinaryString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_int_to_binary);
    vm.reg_method("Ljava/lang/Integer;", "parseInt", "(Ljava/lang/String;I)I", ACC_PUBLIC | ACC_STATIC, native_int_parse_radix);
    vm.reg_method("Ljava/lang/Integer;", "compare", "(II)I", ACC_PUBLIC | ACC_STATIC, native_int_compare);
    vm.reg_method("Ljava/lang/Long;", "compare", "(JJ)I", ACC_PUBLIC | ACC_STATIC, native_long_compare);
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;J)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long);
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long);
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;Ljava/lang/Long;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long2);
    vm.reg_method("Ljava/lang/Long;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_long_equals);
    vm.reg_method("Ljava/lang/Long;", "hashCode", "()I", ACC_PUBLIC, native_long_hash_inst);
    vm.reg_method("Ljava/lang/Long;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_long_to_string_inst);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;)J", ACC_PUBLIC | ACC_STATIC, native_long_parse);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;I)J", ACC_PUBLIC | ACC_STATIC, native_long_parse_radix);
    vm.reg_method("Ljava/lang/Long;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_value_of_str);

    vm.reg_class("Ljava/lang/Boolean;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Boolean;", "value", "Z");
    vm.reg_method("Ljava/lang/Boolean;", "<init>", "(Z)V", ACC_PUBLIC, native_boolean_init);
    vm.reg_method("Ljava/lang/Boolean;", "booleanValue", "()Z", ACC_PUBLIC, native_boolean_value);
    vm.reg_method("Ljava/lang/Boolean;", "valueOf", "(Z)Ljava/lang/Boolean;", ACC_PUBLIC | ACC_STATIC, native_boolean_value_of);
    vm.reg_method("Ljava/lang/Boolean;", "toString", "(Z)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_boolean_to_string);
    vm.reg_method("Ljava/lang/Boolean;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_boolean_to_string_inst);
    vm.reg_method("Ljava/lang/Boolean;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;", ACC_PUBLIC | ACC_STATIC, native_boolean_value_of_string);
    vm.reg_method("Ljava/lang/Boolean;", "parseBoolean", "(Ljava/lang/String;)Z", ACC_PUBLIC | ACC_STATIC, native_boolean_parse);
    vm.reg_method("Ljava/lang/Boolean;", "getBoolean", "(Ljava/lang/String;)Z", ACC_PUBLIC | ACC_STATIC, native_boolean_get_boolean);
    vm.reg_method("Ljava/lang/Integer;", "getInteger", "(Ljava/lang/String;)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_get_integer);
    vm.reg_method("Ljava/lang/Integer;", "getInteger", "(Ljava/lang/String;I)Ljava/lang/Integer;", ACC_PUBLIC | ACC_STATIC, native_integer_get_integer_def);
    vm.reg_method("Ljava/lang/Boolean;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_boolean_equals);
    vm.reg_method("Ljava/lang/Boolean;", "hashCode", "()I", ACC_PUBLIC, native_boolean_hash);
    vm.reg_method("Ljava/lang/Boolean;", "hashCode", "(Z)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a.get(0).map(|v| v.as_int()).unwrap_or(0) != 0 { 1231 } else { 1237 })));
    vm.reg_method("Ljava/lang/Boolean;", "compareTo", "(Ljava/lang/Boolean;)I", ACC_PUBLIC, native_boolean_compare_to);
    vm.reg_method("Ljava/lang/Boolean;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_boolean_compare_to);

    vm.reg_class("Ljava/lang/Character$UnicodeBlock;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Character$UnicodeBlock;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/Character$UnicodeBlock;", "start", "I");
    vm.reg_inst_field("Ljava/lang/Character$UnicodeBlock;", "end", "I");
    for (f, rng) in [("BASIC_LATIN", (0u32, 0x7fu32)), ("LATIN_1_SUPPLEMENT", (0x80, 0xff)), ("GREEK", (0x370, 0x3ff)), ("CYRILLIC", (0x400, 0x4ff)), ("HEBREW", (0x590, 0x5ff)), ("ARABIC", (0x600, 0x6ff)), ("DEVANAGARI", (0x900, 0x97f)), ("CJK_UNIFIED_IDEOGRAPHS", (0x4e00, 0x9fff)), ("HIRAGANA", (0x3040, 0x309f)), ("KATAKANA", (0x30a0, 0x30ff)), ("HANGUL_SYLLABLES", (0xac00, 0xd7af)), ("GENERAL_PUNCTUATION", (0x2000, 0x206f)), ("CURRENCY_SYMBOLS", (0x20a0, 0x20cf)), ("ARROWS", (0x2190, 0x21ff)), ("MATHEMATICAL_OPERATORS", (0x2200, 0x22ff)), ("BOX_DRAWING", (0x2500, 0x257f)), ("GEOMETRIC_SHAPES", (0x25a0, 0x25ff)), ("MISCELLANEOUS_SYMBOLS", (0x2600, 0x26ff)), ("DINGBATS", (0x2700, 0x27bf)), ("PRIVATE_USE_AREA", (0xe000, 0xf8ff)), ("SPECIALS", (0xfff0, 0xffff))] {
        vm.reg_static_field("Ljava/lang/Character$UnicodeBlock;", f, "Ljava/lang/Character$UnicodeBlock;");
        let r = vm.alloc_obj("Ljava/lang/Character$UnicodeBlock;").unwrap_or(0);
        if r != 0 { let sr = vm.alloc_string(f); let _ = vm.set_instance_field(r, "name", Val::Ref(sr)); let _ = vm.set_instance_field(r, "start", Val::Int(rng.0 as i32)); let _ = vm.set_instance_field(r, "end", Val::Int(rng.1 as i32)); let _ = vm.set_static_field("Ljava/lang/Character$UnicodeBlock;", f, Val::Ref(r)); }
    }
    vm.reg_method("Ljava/lang/Character$UnicodeBlock;", "of", "(C)Ljava/lang/Character$UnicodeBlock;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let c = a[0].as_int();
        for f in ["BASIC_LATIN", "LATIN_1_SUPPLEMENT", "GREEK", "CYRILLIC", "HEBREW", "ARABIC", "DEVANAGARI", "CJK_UNIFIED_IDEOGRAPHS", "HIRAGANA", "KATAKANA", "HANGUL_SYLLABLES", "GENERAL_PUNCTUATION", "CURRENCY_SYMBOLS", "ARROWS", "MATHEMATICAL_OPERATORS", "BOX_DRAWING", "GEOMETRIC_SHAPES", "MISCELLANEOUS_SYMBOLS", "DINGBATS", "PRIVATE_USE_AREA", "SPECIALS"] {
            if let Ok(Val::Ref(r)) = vm.get_static_field("Ljava/lang/Character$UnicodeBlock;", f) {
                if r != 0 {
                    let s = vm.get_instance_field(r, "start").map(|v| v.as_int()).unwrap_or(0);
                    let e = vm.get_instance_field(r, "end").map(|v| v.as_int()).unwrap_or(-1);
                    if c >= s && c <= e { return Ok(Val::Ref(r)); }
                }
            }
        }
        Ok(Val::Ref(0))
    });
    vm.reg_method("Ljava/lang/Character$UnicodeBlock;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "name").unwrap_or(Val::Ref(0))));
    vm.reg_class("Ljava/lang/Character;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/Character$Subset;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/lang/Character$Subset;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Character$Subset;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "name", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/lang/Character$Subset;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| { Ok(vm.get_instance_field(a[0].as_ref(), "name").unwrap_or(Val::Ref(0))) });
    vm.reg_method("Ljava/lang/Character$Subset;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let n1 = vm.get_instance_field(a[0].as_ref(), "name").ok();
        let n2 = if o != 0 { vm.get_instance_field(o, "name").ok() } else { None };
        let same = match (n1, n2) { (Some(Val::Ref(x)), Some(Val::Ref(y))) => x != 0 && x == y, _ => false };
        Ok(Val::Int(if same { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/lang/Character$Subset;", "hashCode", "()I", ACC_PUBLIC, |vm, a| {
        let n = vm.get_instance_field(a[0].as_ref(), "name").unwrap_or(Val::Ref(0)).as_ref();
        Ok(Val::Int(vm.str_of(n).map(|s| { let mut h: i32 = 0; for c in s.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); } h }).unwrap_or(0)))
    });
    vm.reg_inst_field("Ljava/lang/Character;", "value", "C");
    vm.reg_method("Ljava/lang/Character;", "<init>", "(C)V", ACC_PUBLIC, native_char_init);
    vm.reg_method("Ljava/lang/Character;", "charValue", "()C", ACC_PUBLIC, native_char_value);
    vm.reg_method("Ljava/lang/Character;", "valueOf", "(C)Ljava/lang/Character;", ACC_PUBLIC | ACC_STATIC, native_char_value_of);
    vm.reg_method("Ljava/lang/Character;", "toString", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_char_to_string);
    vm.reg_method("Ljava/lang/Character;", "hashCode", "()I", ACC_PUBLIC, native_char_hash);
    vm.reg_method("Ljava/lang/Character;", "digit", "(CI)I", ACC_PUBLIC | ACC_STATIC, native_char_digit);
    vm.reg_method("Ljava/lang/Character;", "digit", "(II)I", ACC_PUBLIC | ACC_STATIC, native_char_digit_radix);
    vm.reg_method("Ljava/lang/Character;", "isDigit", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_digit);
    vm.reg_method("Ljava/lang/Character;", "isLetter", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter);
    vm.reg_method("Ljava/lang/Character;", "isLetterOrDigit", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit);
    vm.reg_method("Ljava/lang/Character;", "toChars", "(I)[C", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let cp = a[0].as_int() as u32;
        let arr = vm.alloc_array("[C", if cp > 0xffff { 2 } else { 1 }, Val::Int(0))?;
        if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
            if cp > 0xffff { let v2 = cp - 0x10000; v[0] = Val::Int((0xd800 + (v2 >> 10)) as i32); v[1] = Val::Int((0xdc00 + (v2 & 0x3ff)) as i32); }
            else { v[0] = Val::Int(cp as i32); }
        }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/lang/Character;", "toChars", "(I[CI)I", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let cp = a[0].as_int() as u32; let dst = a[1].as_ref(); let off = a.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let chars: Vec<i32> = if cp > 0xffff { let v2 = cp - 0x10000; vec![(0xd800 + (v2 >> 10)) as i32, (0xdc00 + (v2 & 0x3ff)) as i32] } else { vec![cp as i32] };
        if dst != 0 { if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(dst)?.data { for (i, c) in chars.iter().enumerate() { if off + i < v.len() { v[off + i] = Val::Int(*c); } } } }
        Ok(Val::Int(chars.len() as i32))
    });
    vm.reg_method("Ljava/lang/Character;", "toCodePoint", "(CC)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| { let h = a[0].as_int() as u32; let l = a[1].as_int() as u32; Ok(Val::Int((0x10000 + ((h - 0xd800) << 10) + (l - 0xdc00)) as i32)) });
    vm.reg_method("Ljava/lang/Character;", "charCount", "(I)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_int() > 0xffff { 2 } else { 1 })));
    vm.reg_method("Ljava/lang/Character;", "codePointAt", "(Ljava/lang/CharSequence;I)I", ACC_PUBLIC | ACC_STATIC, |vm, a| { let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default(); let idx = a[1].as_int().max(0) as usize; Ok(Val::Int(s.chars().nth(idx).map(|c| c as i32).unwrap_or(0))) });
    vm.reg_method("Ljava/lang/Character;", "codePointAt", "([CI)I", ACC_PUBLIC | ACC_STATIC, |vm, a| { let arr = a[0].as_ref(); let idx = a[1].as_int().max(0) as usize; let v = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref x) => x.get(idx).map(|v| v.as_int()).unwrap_or(0), _ => 0 }; Ok(Val::Int(v)) });
    vm.reg_method("Ljava/lang/Character;", "toLowerCase", "(I)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(char::from_u32(a[0].as_int() as u32).map(|c| c.to_lowercase().next().unwrap_or(c) as i32).unwrap_or(a[0].as_int()))));
    vm.reg_method("Ljava/lang/Character;", "toUpperCase", "(I)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(char::from_u32(a[0].as_int() as u32).map(|c| c.to_uppercase().next().unwrap_or(c) as i32).unwrap_or(a[0].as_int()))));
    vm.reg_method("Ljava/lang/Character;", "isWhitespace", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_whitespace);
    vm.reg_method("Ljava/lang/Character;", "isUpperCase", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_upper);
    vm.reg_method("Ljava/lang/Character;", "isLowerCase", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_lower);
    vm.reg_method("Ljava/lang/Character;", "toUpperCase", "(C)C", ACC_PUBLIC | ACC_STATIC, native_char_to_upper);
    vm.reg_method("Ljava/lang/Character;", "toLowerCase", "(C)C", ACC_PUBLIC | ACC_STATIC, native_char_to_lower);
    vm.reg_method("Ljava/lang/Character;", "toTitleCase", "(C)C", ACC_PUBLIC | ACC_STATIC, native_char_to_title);
    vm.reg_method("Ljava/lang/Character;", "toUpperCase", "(I)I", ACC_PUBLIC | ACC_STATIC, native_char_to_upper_i);
    vm.reg_method("Ljava/lang/Character;", "toLowerCase", "(I)I", ACC_PUBLIC | ACC_STATIC, native_char_to_lower_i);
    vm.reg_method("Ljava/lang/Character;", "isWhitespace", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_whitespace_int);
    vm.reg_method("Ljava/lang/Character;", "isLetter", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_i);
    vm.reg_method("Ljava/lang/Character;", "isDigit", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isLetterOrDigit", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isUpperCase", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_upper_i);
    vm.reg_method("Ljava/lang/Character;", "isLowerCase", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_lower_i);
    vm.reg_method("Ljava/lang/Character;", "isSpaceChar", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_space_char);
    vm.reg_method("Ljava/lang/Character;", "isSpaceChar", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_space_char_i);
    vm.reg_method("Ljava/lang/Character;", "isAlphabetic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_alphabetic);
    vm.reg_method("Ljava/lang/Character;", "isDefined", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_true);
    vm.reg_method("Ljava/lang/Character;", "charCount", "(I)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let cp = a.get(0).map(|v| v.as_int()).unwrap_or(0);
        Ok(Val::Int(if cp >= 0x10000 { 2 } else { 1 }))
    });
    vm.reg_method("Ljava/lang/Character;", "isHighSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let c = a.get(0).map(|v| v.as_int()).unwrap_or(0) & 0xffff;
        Ok(Val::Int(if (0xd800..=0xdbff).contains(&c) { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/lang/Character;", "isLowSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let c = a.get(0).map(|v| v.as_int()).unwrap_or(0) & 0xffff;
        Ok(Val::Int(if (0xdc00..=0xdfff).contains(&c) { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/lang/Character;", "isSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let c = a.get(0).map(|v| v.as_int()).unwrap_or(0) & 0xffff;
        Ok(Val::Int(if (0xd800..=0xdfff).contains(&c) { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/lang/Character;", "toCodePoint", "(CC)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let h = (a.get(0).map(|v| v.as_int()).unwrap_or(0) & 0xffff) as u32;
        let l = (a.get(1).map(|v| v.as_int()).unwrap_or(0) & 0xffff) as u32;
        let cp = 0x10000 + ((h - 0xd800) << 10) + (l - 0xdc00);
        Ok(Val::Int(cp as i32))
    });
    vm.reg_method("Ljava/lang/Character;", "highSurrogate", "(I)C", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let cp = a.get(0).map(|v| v.as_int()).unwrap_or(0) as u32;
        Ok(Val::Int((((cp - 0x10000) >> 10) + 0xd800) as i32))
    });
    vm.reg_method("Ljava/lang/Character;", "lowSurrogate", "(I)C", ACC_PUBLIC | ACC_STATIC, |_vm, a| {
        let cp = a.get(0).map(|v| v.as_int()).unwrap_or(0) as u32;
        Ok(Val::Int((((cp - 0x10000) & 0x3ff) + 0xdc00) as i32))
    });
    vm.reg_method("Ljava/lang/Character;", "toChars", "(I)[C", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let cp = a.get(0).map(|v| v.as_int()).unwrap_or(0) as u32;
        if cp >= 0x10000 {
            let arr = vm.alloc_array("[C", 2, Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
                v[0] = Val::Int((((cp - 0x10000) >> 10) + 0xd800) as i32);
                v[1] = Val::Int((((cp - 0x10000) & 0x3ff) + 0xdc00) as i32);
            }
            Ok(Val::Ref(arr))
        } else {
            let arr = vm.alloc_array("[C", 1, Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[0] = Val::Int(cp as i32); }
            Ok(Val::Ref(arr))
        }
    });
    vm.reg_method("Ljava/lang/Character;", "getType", "(I)I", ACC_PUBLIC | ACC_STATIC, native_char_get_type);
    vm.reg_method("Ljava/lang/Character;", "getType", "(C)I", ACC_PUBLIC | ACC_STATIC, native_char_get_type);
    vm.reg_method("Ljava/lang/Character;", "getNumericValue", "(C)I", ACC_PUBLIC | ACC_STATIC, native_char_digit_radix);
    vm.reg_method("Ljava/lang/Character;", "forDigit", "(II)C", ACC_PUBLIC | ACC_STATIC, native_char_for_digit);
    vm.reg_method("Ljava/lang/Character;", "toString", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_char_to_string);
    vm.reg_method("Ljava/lang/Character;", "valueOf", "(C)Ljava/lang/Character;", ACC_PUBLIC | ACC_STATIC, native_char_value_of);
    vm.reg_method("Ljava/lang/Character;", "compare", "(CC)I", ACC_PUBLIC | ACC_STATIC, native_char_compare);
    vm.reg_method("Ljava/lang/Character;", "isSpaceChar", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_space_char);
    vm.reg_method("Ljava/lang/Character;", "isWhitespace", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_whitespace_int);
    vm.reg_method("Ljava/lang/Character;", "isAlphabetic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_alphabetic);
    vm.reg_method("Ljava/lang/Character;", "toChars", "(I)[C", ACC_PUBLIC | ACC_STATIC, native_char_to_chars);
    vm.reg_method("Ljava/lang/Character;", "isHighSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_high_surrogate);
    vm.reg_method("Ljava/lang/Character;", "isLowSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_low_surrogate);
    vm.reg_method("Ljava/lang/Character;", "isSurrogate", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_surrogate);
    vm.reg_method("Ljava/lang/Character;", "isSupplementaryCodePoint", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_supplementary);
    vm.reg_method("Ljava/lang/Character;", "isValidCodePoint", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_valid_cp);
    vm.reg_method("Ljava/lang/Character;", "toCodePoint", "(CC)I", ACC_PUBLIC | ACC_STATIC, native_char_to_code_point);
    vm.reg_method("Ljava/lang/Character;", "highSurrogate", "(I)C", ACC_PUBLIC | ACC_STATIC, native_char_high_surrogate);
    vm.reg_method("Ljava/lang/Character;", "lowSurrogate", "(I)C", ACC_PUBLIC | ACC_STATIC, native_char_low_surrogate);
    vm.reg_method("Ljava/lang/Character;", "offsetByCodePoints", "(Ljava/lang/CharSequence;II)I", ACC_PUBLIC | ACC_STATIC, native_char_offset_by_cp);
    vm.reg_method("Ljava/lang/Character;", "codePointAt", "(Ljava/lang/CharSequence;I)I", ACC_PUBLIC | ACC_STATIC, native_char_cp_at_cs);
    vm.reg_method("Ljava/lang/Character;", "codePointBefore", "(Ljava/lang/CharSequence;I)I", ACC_PUBLIC | ACC_STATIC, native_char_cp_before_cs);
    vm.reg_method("Ljava/lang/Character;", "isIdeographic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_zero);
    vm.reg_method("Ljava/lang/Character;", "isJavaIdentifierStart", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_alphabetic);
    vm.reg_method("Ljava/lang/Character;", "isJavaIdentifierStart", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_alphabetic);
    vm.reg_method("Ljava/lang/Character;", "isJavaIdentifierPart", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isLetter", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_i);
    vm.reg_method("Ljava/lang/Character;", "isDigit", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isUpperCase", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_upper_i);
    vm.reg_method("Ljava/lang/Character;", "isLowerCase", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_lower_i);
    vm.reg_method("Ljava/lang/Character;", "isLetterOrDigit", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isSpaceChar", "(C)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_whitespace);
    vm.reg_method("Ljava/lang/Character;", "isSpaceChar", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_whitespace_int);
    vm.reg_method("Ljava/lang/Character;", "isJavaIdentifierPart", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isLetterOrDigit", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_or_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isLetter", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_letter_i);
    vm.reg_method("Ljava/lang/Character;", "isDigit", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_digit_i);
    vm.reg_method("Ljava/lang/Character;", "isUpperCase", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_upper_i);
    vm.reg_method("Ljava/lang/Character;", "isLowerCase", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_lower_i);
    vm.reg_method("Ljava/lang/Character;", "toUpperCase", "(I)I", ACC_PUBLIC | ACC_STATIC, native_char_to_upper_i);
    vm.reg_method("Ljava/lang/Character;", "toLowerCase", "(I)I", ACC_PUBLIC | ACC_STATIC, native_char_to_lower_i);
    vm.reg_method("Ljava/lang/Character;", "getDirectionality", "(C)B", ACC_PUBLIC | ACC_STATIC, native_zero);
    vm.reg_method("Ljava/lang/Character;", "isDefined", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_true3);
    vm.reg_method("Ljava/lang/Character;", "isISOControl", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_iso_control);
    vm.reg_method("Ljava/lang/Character;", "isMirrored", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_zero);
    vm.reg_method("Ljava/lang/Character;", "isTitleCase", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_zero);
    vm.reg_method("Ljava/lang/Character;", "reverseBytes", "(C)C", ACC_PUBLIC | ACC_STATIC, native_char_reverse_bytes);
    vm.reg_method("Ljava/lang/Character;", "toString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_char_to_string);
    vm.reg_method("Ljava/lang/Character;", "isBmpCodePoint", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_bmp);
    vm.reg_method("Ljava/lang/Character;", "isValidCodePoint", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_char_is_valid_cp);

    vm.reg_class("Ljava/lang/Float;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Float;", "value", "F");
    vm.reg_method("Ljava/lang/Float;", "<init>", "(F)V", ACC_PUBLIC, native_float_init);
    vm.reg_method("Ljava/lang/Float;", "floatValue", "()F", ACC_PUBLIC, native_float_value);
    vm.reg_method("Ljava/lang/Float;", "compareTo", "(Ljava/lang/Float;)I", ACC_PUBLIC, native_float_compare_to);
    vm.reg_method("Ljava/lang/Float;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_float_compare_to_obj);
    vm.reg_method("Ljava/lang/Float;", "valueOf", "(F)Ljava/lang/Float;", ACC_PUBLIC | ACC_STATIC, native_float_value_of);
    vm.reg_method("Ljava/lang/Float;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Float;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let s = vm.str_of(a[0].as_ref()).unwrap_or(""); let v = parse_f64(s) as f32; let r = vm.alloc_obj("Ljava/lang/Float;")?; vm.set_instance_field(r, "value", Val::Float(v))?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/lang/Float;", "parseFloat", "(Ljava/lang/String;)F", ACC_PUBLIC | ACC_STATIC, native_float_parse);
    vm.reg_method("Ljava/lang/Float;", "isNaN", "(F)Z", ACC_PUBLIC | ACC_STATIC, native_float_is_nan);
    vm.reg_method("Ljava/lang/Float;", "isInfinite", "(F)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_float().is_infinite() { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Float;", "isFinite", "(F)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_float().is_finite() { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Float;", "floatToIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "floatToRawIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "intBitsToFloat", "(I)F", ACC_PUBLIC | ACC_STATIC, native_bits_to_float);
    vm.reg_method("Ljava/lang/Float;", "compare", "(FF)I", ACC_PUBLIC | ACC_STATIC, native_float_compare);
    vm.reg_method("Ljava/lang/Float;", "toString", "(F)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let s = alloc::format!("{}", a[0].as_float()); let r = vm.alloc_string(&s); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/lang/Float;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| { let v = vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_float()).unwrap_or(0.0); let s = alloc::format!("{}", v); let r = vm.alloc_string(&s); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/lang/Float;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_float()).unwrap_or(0.0))));
    vm.reg_method("Ljava/lang/Float;", "intValue", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_float()).unwrap_or(0.0) as i32)));
    vm.reg_method("Ljava/lang/Float;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_float() as f64).unwrap_or(0.0))));
    vm.reg_method("Ljava/lang/Float;", "isNaN", "()Z", ACC_PUBLIC, |vm, a| Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_float().is_nan()).unwrap_or(false) { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Float;", "<init>", "(F)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "value", Val::Float(a.get(1).map(|v| v.as_float()).unwrap_or(0.0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/lang/Float;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| { let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or(""); vm.set_instance_field(a[0].as_ref(), "value", Val::Float(parse_f64(s) as f32))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/lang/Float;", "toString", "(F)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_float_to_string);
    vm.reg_method("Ljava/lang/Float;", "floatToRawIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "floatToIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "intBitsToFloat", "(I)F", ACC_PUBLIC | ACC_STATIC, native_bits_to_float);
    vm.reg_method("Ljava/lang/Float;", "isNaN", "(F)Z", ACC_PUBLIC | ACC_STATIC, native_float_is_nan);
    vm.reg_method("Ljava/lang/Float;", "compare", "(FF)I", ACC_PUBLIC | ACC_STATIC, native_float_compare);
    vm.reg_method("Ljava/lang/Float;", "hashCode", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_hash);
    vm.reg_method("Ljava/lang/Float;", "hashCode", "()I", ACC_PUBLIC, native_float_hash_inst);
    vm.reg_method("Ljava/lang/Float;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_float_equals);
    vm.reg_method("Ljava/lang/Float;", "intValue", "()I", ACC_PUBLIC, native_float_int_value);
    vm.reg_method("Ljava/lang/Float;", "longValue", "()J", ACC_PUBLIC, native_float_long_value);
    vm.reg_method("Ljava/lang/Float;", "doubleValue", "()D", ACC_PUBLIC, native_float_double_value);
    vm.reg_method("Ljava/lang/Float;", "isNaN", "()Z", ACC_PUBLIC, native_float_is_nan_inst);
    vm.reg_method("Ljava/lang/Float;", "isInfinite", "(F)Z", ACC_PUBLIC | ACC_STATIC, native_float_is_infinite);
    vm.reg_method("Ljava/lang/Float;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_float_to_string_inst);
    vm.reg_method("Ljava/lang/Float;", "parseFloat", "(Ljava/lang/String;)F", ACC_PUBLIC | ACC_STATIC, native_float_parse);
    vm.reg_method("Ljava/lang/Float;", "floatValue", "()F", ACC_PUBLIC, native_float_value);

    // java.lang.Math / StrictMath
    for cls in ["Ljava/lang/Math;", "Ljava/lang/StrictMath;"] {
        vm.reg_class(cls, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
        vm.reg_method(cls, "abs", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_abs_d);
        vm.reg_method(cls, "abs", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_abs_f);
        vm.reg_method(cls, "abs", "(J)J", ACC_PUBLIC | ACC_STATIC, native_math_abs_l);
        vm.reg_method(cls, "abs", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_abs);
        vm.reg_method(cls, "max", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_max);
        vm.reg_method(cls, "min", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_min);
        vm.reg_method(cls, "max", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_max_l);
        vm.reg_method(cls, "min", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_min_l);
        vm.reg_method(cls, "max", "(FF)F", ACC_PUBLIC | ACC_STATIC, native_math_max_f);
        vm.reg_method(cls, "min", "(FF)F", ACC_PUBLIC | ACC_STATIC, native_math_min_f);
        vm.reg_method(cls, "max", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_max_d);
        vm.reg_method(cls, "min", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_min_d);
        vm.reg_method(cls, "floor", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_floor);
        vm.reg_method(cls, "ceil", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_ceil);
        vm.reg_method(cls, "round", "(D)J", ACC_PUBLIC | ACC_STATIC, native_math_round_d);
        vm.reg_method(cls, "round", "(F)I", ACC_PUBLIC | ACC_STATIC, native_math_round_f);
        vm.reg_method(cls, "sqrt", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_sqrt);
        vm.reg_method(cls, "pow", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_pow);
        vm.reg_method(cls, "sin", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_sin);
        vm.reg_method(cls, "cos", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_cos);
        vm.reg_method(cls, "tan", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_tan);
        vm.reg_method(cls, "atan2", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_atan2);
        vm.reg_method(cls, "atan", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_atan);
        vm.reg_method(cls, "asin", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_asin);
        vm.reg_method(cls, "acos", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_acos);
        vm.reg_method(cls, "log1p", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_log1p);
        vm.reg_method(cls, "IEEEremainder", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_ieee_remainder);
        vm.reg_method(cls, "hypot", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_hypot);
        vm.reg_method(cls, "exp", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_exp);
        vm.reg_method(cls, "log", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_log);
        vm.reg_method(cls, "log10", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_log10);
        vm.reg_method(cls, "signum", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_signum_d);
        vm.reg_method(cls, "signum", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_signum_f);
        vm.reg_method(cls, "floorDiv", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_floor_div);
        vm.reg_method(cls, "floorMod", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_floor_mod);
        vm.reg_method(cls, "floorDiv", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_floor_div_l);
        vm.reg_method(cls, "floorMod", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_floor_mod_l);
        vm.reg_method(cls, "addExact", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_add_exact_i);
        vm.reg_method(cls, "addExact", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_add_exact_l);
        vm.reg_method(cls, "subtractExact", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_sub_exact_i);
        vm.reg_method(cls, "subtractExact", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_sub_exact_l);
        vm.reg_method(cls, "multiplyExact", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_mul_exact_i);
        vm.reg_method(cls, "multiplyExact", "(JJ)J", ACC_PUBLIC | ACC_STATIC, native_math_mul_exact_l);
        vm.reg_method(cls, "negateExact", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_neg_exact_i);
        vm.reg_method(cls, "negateExact", "(J)J", ACC_PUBLIC | ACC_STATIC, native_math_neg_exact_l);
        vm.reg_method(cls, "toIntExact", "(J)I", ACC_PUBLIC | ACC_STATIC, native_math_to_int_exact);
        vm.reg_method(cls, "copySign", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_copy_sign_d);
        vm.reg_method(cls, "copySign", "(FF)F", ACC_PUBLIC | ACC_STATIC, native_math_copy_sign_f);
        vm.reg_method(cls, "getExponent", "(D)I", ACC_PUBLIC | ACC_STATIC, native_math_get_exponent_d);
        vm.reg_method(cls, "nextAfter", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_next_after);
        vm.reg_method(cls, "ulp", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_ulp);
        vm.reg_method(cls, "ulp", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_ulp_f);
        vm.reg_method(cls, "scalb", "(FI)F", ACC_PUBLIC | ACC_STATIC, native_math_scalb_f);
        vm.reg_method(cls, "scalb", "(DI)D", ACC_PUBLIC | ACC_STATIC, native_math_scalb_d);
        vm.reg_method(cls, "getExponent", "(F)I", ACC_PUBLIC | ACC_STATIC, native_math_get_exponent_f);
        vm.reg_method(cls, "nextAfter", "(FF)F", ACC_PUBLIC | ACC_STATIC, native_math_next_after_f);
        vm.reg_method(cls, "nextUp", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_next_up_f);
        vm.reg_method(cls, "nextDown", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_next_down_f);
        vm.reg_method(cls, "fma", "(FFF)F", ACC_PUBLIC | ACC_STATIC, native_math_fma_f);
        vm.reg_method(cls, "fma", "(DDD)D", ACC_PUBLIC | ACC_STATIC, native_math_fma_d);
        vm.reg_method(cls, "rint", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_rint_f);
        vm.reg_method(cls, "signum", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_signum_d);
        vm.reg_method(cls, "signum", "(F)F", ACC_PUBLIC | ACC_STATIC, native_math_signum_f);
        vm.reg_method(cls, "asinh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_asinh);
        vm.reg_method(cls, "acosh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_acosh);
        vm.reg_method(cls, "atanh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_atanh);
        vm.reg_method(cls, "hypot", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_hypot);
        vm.reg_method(cls, "sinh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_sinh);
        vm.reg_method(cls, "cosh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_cosh);
        vm.reg_method(cls, "tanh", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_tanh);
        vm.reg_method(cls, "expm1", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_expm1);
        vm.reg_method(cls, "log1p", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_log1p);
        vm.reg_method(cls, "nextUp", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_next_up);
        vm.reg_method(cls, "nextDown", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_next_down);
        vm.reg_method(cls, "copySign", "(DD)D", ACC_PUBLIC | ACC_STATIC, native_math_copy_sign_d);
        vm.reg_method(cls, "copySign", "(FF)F", ACC_PUBLIC | ACC_STATIC, native_math_copy_sign_f);
        vm.reg_method(cls, "toRadians", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_to_radians);
        vm.reg_method(cls, "toDegrees", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_to_degrees);
        vm.reg_method(cls, "clamp", "(JJJ)J", ACC_PUBLIC | ACC_STATIC, native_math_clamp_l);
        vm.reg_method(cls, "clamp", "(DDD)D", ACC_PUBLIC | ACC_STATIC, native_math_clamp_d);
        vm.reg_method(cls, "clamp", "(FFF)F", ACC_PUBLIC | ACC_STATIC, native_math_clamp_f);
        vm.reg_method(cls, "clamp", "(III)I", ACC_PUBLIC | ACC_STATIC, native_math_clamp_i);
        vm.reg_method(cls, "random", "()D", ACC_PUBLIC | ACC_STATIC, native_math_random);
    }
    vm.reg_static_field("Ljava/lang/Math;", "PI", "D");
    vm.reg_static_field("Ljava/lang/Math;", "E", "D");
    vm.reg_method("Ljava/lang/Math;", "<clinit>", "()V", ACC_STATIC, native_math_clinit);

    // Integer/Long bit helpers used by Compose/Kotlin (hash spreading, etc.)
    for m in ["lowestOneBit", "highestOneBit", "numberOfLeadingZeros", "numberOfTrailingZeros", "bitCount", "reverse", "reverseBytes", "rotateLeft", "rotateRight"] {
        let _ = m;
    }
    vm.reg_method("Ljava/lang/Integer;", "lowestOneBit", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_lowest_one_bit);
    vm.reg_method("Ljava/lang/Integer;", "highestOneBit", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_highest_one_bit);
    vm.reg_method("Ljava/lang/Integer;", "numberOfLeadingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_leading_zeros);
    vm.reg_method("Ljava/lang/Integer;", "numberOfTrailingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_trailing_zeros);
    vm.reg_method("Ljava/lang/Integer;", "bitCount", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_bit_count);
    vm.reg_method("Ljava/lang/Integer;", "reverse", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_reverse);
    vm.reg_method("Ljava/lang/Integer;", "reverseBytes", "(I)I", ACC_PUBLIC | ACC_STATIC, native_int_reverse_bytes);
    vm.reg_method("Ljava/lang/Integer;", "rotateLeft", "(II)I", ACC_PUBLIC | ACC_STATIC, native_int_rotate_left);
    vm.reg_method("Ljava/lang/Integer;", "rotateRight", "(II)I", ACC_PUBLIC | ACC_STATIC, native_int_rotate_right);

    vm.reg_class("Ljava/lang/Double;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Double;", "value", "D");
    vm.reg_method("Ljava/lang/Double;", "<init>", "(D)V", ACC_PUBLIC, native_double_init);
    vm.reg_method("Ljava/lang/Double;", "doubleValue", "()D", ACC_PUBLIC, native_double_value);
    vm.reg_method("Ljava/lang/Double;", "valueOf", "(D)Ljava/lang/Double;", ACC_PUBLIC | ACC_STATIC, native_double_value_of);
    vm.reg_method("Ljava/lang/Double;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Double;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let s = vm.str_of(a[0].as_ref()).unwrap_or(""); let v = parse_f64(s); let r = vm.alloc_obj("Ljava/lang/Double;")?; vm.set_instance_field(r, "value", Val::Double(v))?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/lang/Double;", "parseDouble", "(Ljava/lang/String;)D", ACC_PUBLIC | ACC_STATIC, native_double_parse);
    vm.reg_method("Ljava/lang/Double;", "doubleToLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Long(a[0].as_double().to_bits() as i64)));
    vm.reg_method("Ljava/lang/Double;", "doubleToRawLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Long(a[0].as_double().to_bits() as i64)));
    vm.reg_method("Ljava/lang/Double;", "longBitsToDouble", "(J)D", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Double(f64::from_bits(a[0].as_long() as u64))));
    vm.reg_method("Ljava/lang/Double;", "isNaN", "(D)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_double().is_nan() { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Double;", "isInfinite", "(D)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_double().is_infinite() { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Double;", "isFinite", "(D)Z", ACC_PUBLIC | ACC_STATIC, |_vm, a| Ok(Val::Int(if a[0].as_double().is_finite() { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Double;", "compare", "(DD)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| { let x = a[0].as_double(); let y = a[1].as_double(); Ok(Val::Int(if x < y { -1 } else if x > y { 1 } else if x == y { 0 } else if x.is_nan() && y.is_nan() { 0 } else if x.is_nan() { 1 } else { -1 })) });
    vm.reg_method("Ljava/lang/Double;", "toString", "(D)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_double_to_string);
    vm.reg_method("Ljava/lang/Double;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| { let v = vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double()).unwrap_or(0.0); let s = alloc::format!("{}", v); let r = vm.alloc_string(&s); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/lang/Double;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double()).unwrap_or(0.0))));
    vm.reg_method("Ljava/lang/Double;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double() as f32).unwrap_or(0.0))));
    vm.reg_method("Ljava/lang/Double;", "intValue", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double()).unwrap_or(0.0) as i32)));
    vm.reg_method("Ljava/lang/Double;", "longValue", "()J", ACC_PUBLIC, |vm, a| Ok(Val::Long(vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double()).unwrap_or(0.0) as i64)));
    vm.reg_method("Ljava/lang/Double;", "isNaN", "()Z", ACC_PUBLIC, |vm, a| Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|x| x.as_double().is_nan()).unwrap_or(false) { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/Double;", "<init>", "(D)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "value", Val::Double(a.get(1).map(|v| v.as_double()).unwrap_or(0.0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/lang/Double;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| { let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or(""); vm.set_instance_field(a[0].as_ref(), "value", Val::Double(parse_f64(s)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/lang/Double;", "toString", "(D)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_double_to_string);
    vm.reg_method("Ljava/lang/Double;", "doubleToRawLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, native_double_to_bits);
    vm.reg_method("Ljava/lang/Double;", "doubleToLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, native_double_to_bits);
    vm.reg_method("Ljava/lang/Double;", "longBitsToDouble", "(J)D", ACC_PUBLIC | ACC_STATIC, native_bits_to_double);
    vm.reg_method("Ljava/lang/Double;", "isNaN", "(D)Z", ACC_PUBLIC | ACC_STATIC, native_double_is_nan);
    vm.reg_method("Ljava/lang/Double;", "compare", "(DD)I", ACC_PUBLIC | ACC_STATIC, native_double_compare);
    vm.reg_method("Ljava/lang/Double;", "hashCode", "(D)I", ACC_PUBLIC | ACC_STATIC, native_double_hash);
    vm.reg_method("Ljava/lang/Double;", "hashCode", "()I", ACC_PUBLIC, native_double_hash_inst);
    vm.reg_method("Ljava/lang/Double;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_double_equals);
    vm.reg_method("Ljava/lang/Double;", "intValue", "()I", ACC_PUBLIC, native_double_int_value);
    vm.reg_method("Ljava/lang/Double;", "longValue", "()J", ACC_PUBLIC, native_double_long_value);
    vm.reg_method("Ljava/lang/Double;", "floatValue", "()F", ACC_PUBLIC, native_double_float_value);
    vm.reg_method("Ljava/lang/Double;", "isNaN", "()Z", ACC_PUBLIC, native_double_is_nan_inst);
    vm.reg_method("Ljava/lang/Double;", "isInfinite", "()Z", ACC_PUBLIC, native_double_is_infinite);
    vm.reg_method("Ljava/lang/Double;", "isInfinite", "(D)Z", ACC_PUBLIC | ACC_STATIC, native_double_is_infinite_s);
    vm.reg_method("Ljava/lang/Double;", "isFinite", "(D)Z", ACC_PUBLIC | ACC_STATIC, native_double_is_finite_s);
    vm.reg_method("Ljava/lang/Double;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_double_to_string_inst);
    vm.reg_method("Ljava/lang/Double;", "parseDouble", "(Ljava/lang/String;)D", ACC_PUBLIC | ACC_STATIC, native_double_parse);
    vm.reg_method("Ljava/lang/Double;", "compareTo", "(Ljava/lang/Double;)I", ACC_PUBLIC, native_double_compare_to);
    vm.reg_method("Ljava/lang/Double;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_double_compare_to_obj);

    // java.lang.Class
    vm.reg_class("Ljava/lang/Class;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Class;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Class;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "getSimpleName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_simple_name);
    vm.reg_method("Ljava/lang/Class;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_class_to_string);
    vm.reg_method("Ljava/lang/Class;", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", ACC_PUBLIC | ACC_STATIC, native_class_for_name);
    vm.reg_method("Ljava/lang/Class;", "forName", "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;", ACC_PUBLIC | ACC_STATIC, native_class_for_name2);
    vm.reg_method("Ljava/lang/Class;", "newInstance", "()Ljava/lang/Object;", ACC_PUBLIC, native_class_new_instance);
    vm.reg_method("Ljava/lang/Class;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "getSimpleName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_simple_name);
    vm.reg_method("Ljava/lang/Class;", "getCanonicalName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "isInstance", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_class_is_instance);
    vm.reg_method("Ljava/lang/Class;", "isAssignableFrom", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_class_is_assignable);
    vm.reg_method("Ljava/lang/Class;", "getSuperclass", "()Ljava/lang/Class;", ACC_PUBLIC, native_class_get_superclass);
    vm.reg_method("Ljava/lang/Class;", "isInterface", "()Z", ACC_PUBLIC, native_class_is_interface);
    vm.reg_method("Ljava/lang/Class;", "isRecord", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/Class;", "isAnnotation", "()Z", ACC_PUBLIC, |vm, a| Ok(Val::Int(if vm.class_of(a[0].as_ref()).map(|c| c.starts_with("Ljava/lang/annotation/")).unwrap_or(false) { 1 } else { 0 })));
    vm.reg_method("Ljava/lang/reflect/RecordComponent;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/lang/reflect/RecordComponent;", "getType", "()Ljava/lang/Class;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_class_obj("Ljava/lang/Object;")?)));
    vm.reg_method("Ljava/lang/Class;", "getRecordComponents", "()[Ljava/lang/reflect/RecordComponent;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_array("[Ljava/lang/reflect/RecordComponent;", 0, Val::Ref(0))?; Ok(Val::Ref(r)) });
    vm.reg_class("Ljava/lang/reflect/RecordComponent;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/GregorianCalendar;", Some("Ljava/util/Calendar;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "()V", ACC_PUBLIC, |vm, a| {
        let now = vm.host.wall_ms();
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(now))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "(Ljava/util/TimeZone;)V", ACC_PUBLIC, |vm, a| {
        let now = vm.host.wall_ms();
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(now))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "(Ljava/util/Locale;)V", ACC_PUBLIC, |vm, a| {
        let now = vm.host.wall_ms();
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(now))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "(Ljava/util/TimeZone;Ljava/util/Locale;)V", ACC_PUBLIC, |vm, a| {
        let now = vm.host.wall_ms();
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(now))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "(III)V", ACC_PUBLIC, |vm, a| {
        let y = a.get(1).map(|v| v.as_int()).unwrap_or(1970) as i64;
        let mo = a.get(2).map(|v| v.as_int()).unwrap_or(0) as i64 + 1;
        let d = a.get(3).map(|v| v.as_int()).unwrap_or(1) as i64;
        let ms = crate::javautil::days_from_civil(y as i32, mo as i32, d as i32) * 86_400_000;
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "<init>", "(IIIII)V", ACC_PUBLIC, |vm, a| {
        let y = a.get(1).map(|v| v.as_int()).unwrap_or(1970) as i64;
        let mo = a.get(2).map(|v| v.as_int()).unwrap_or(0) as i64 + 1;
        let d = a.get(3).map(|v| v.as_int()).unwrap_or(1) as i64;
        let h = a.get(4).map(|v| v.as_int()).unwrap_or(0) as i64;
        let mi = a.get(5).map(|v| v.as_int()).unwrap_or(0) as i64;
        let ms = crate::javautil::days_from_civil(y as i32, mo as i32, d as i32) * 86_400_000 + (h * 3600 + mi * 60) * 1000;
        vm.set_instance_field(a[0].as_ref(), "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/GregorianCalendar;", "isLeapYear", "(I)Z", ACC_PUBLIC, |_vm, a| {
        let y = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        Ok(Val::Int(if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/lang/Class;", "isPrimitive", "()Z", ACC_PUBLIC, native_class_is_primitive);
    vm.reg_method("Ljava/lang/Class;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_class_equals);
    vm.reg_method("Ljava/lang/Class;", "hashCode", "()I", ACC_PUBLIC, native_class_hash_code);
    vm.reg_method("Ljava/lang/Class;", "isArray", "()Z", ACC_PUBLIC, native_class_is_array);
    vm.reg_method("Ljava/lang/Class;", "getComponentType", "()Ljava/lang/Class;", ACC_PUBLIC, native_class_component_type);
    vm.reg_method("Ljava/lang/Class;", "getClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC, native_class_get_classloader);
    vm.reg_method("Ljava/lang/Class;", "getPackage", "()Ljava/lang/Package;", ACC_PUBLIC, native_class_get_package);
    vm.reg_method("Ljava/lang/Class;", "getEnclosingMethod", "()Ljava/lang/reflect/Method;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getResourceAsStream", "(Ljava/lang/String;)Ljava/io/InputStream;", ACC_PUBLIC, native_class_get_resource_as_stream);
    vm.reg_method("Ljava/lang/Class;", "getResource", "(Ljava/lang/String;)Ljava/net/URL;", ACC_PUBLIC, native_class_get_resource);
    vm.reg_method("Ljava/lang/Class;", "getEnclosingConstructor", "()Ljava/lang/reflect/Constructor;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getEnclosingClass", "()Ljava/lang/Class;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getDeclaringClass", "()Ljava/lang/Class;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_class_get_generic_superclass);
    vm.reg_method("Ljava/lang/Class;", "getGenericInterfaces", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_class_get_generic_interfaces);
    vm.reg_method("Ljava/lang/Class;", "getGenericTypeName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "getTypeName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "isMemberClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isAnonymousClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isLocalClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isSynthetic", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredConstructors", "()[Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_empty_ctors);
    vm.reg_method("Ljava/lang/Class;", "getConstructors", "()[Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_empty_ctors);
    vm.reg_method("Ljava/lang/Class;", "getInterfaces", "()[Ljava/lang/Class;", ACC_PUBLIC, native_class_get_interfaces);
    vm.reg_method("Ljava/lang/Class;", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_empty_annotations);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_empty_annotations);
    vm.reg_method("Ljava/lang/Class;", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "getEnumConstantsShared", "()[Ljava/lang/Object;", ACC_PUBLIC, native_class_get_enum_constants);
    vm.reg_method("Ljava/lang/Class;", "desiredAssertionStatus", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "getNestHost", "()Ljava/lang/Class;", ACC_PUBLIC, native_package_self_cls);
    vm.reg_method("Ljava/lang/Class;", "getNestMembers", "()[Ljava/lang/Class;", ACC_PUBLIC, native_empty_classes);
    vm.reg_method("Ljava/lang/Class;", "getPermittedSubclasses", "()[Ljava/lang/Class;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getRecordComponents", "()[Ljava/lang/reflect/RecordComponent;", ACC_PUBLIC, jv_null_ref);
    vm.reg_class("Ljava/lang/Package;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/reflect/Modifier;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isPublic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_public);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isStatic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_static);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isFinal", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_final);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isAbstract", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_abstract);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isPrivate", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_private);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isProtected", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_protected);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isSynchronized", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_synchronized);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isTransient", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_transient);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isVolatile", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_volatile);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isNative", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_native);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isStrict", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_strict);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isInterface", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_interface);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "isSynthetic", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_mod_is_synthetic);
    vm.reg_method("Ljava/lang/reflect/Modifier;", "toString", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_empty_string2);
    vm.reg_class("Ljava/lang/reflect/Array;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/reflect/Array;", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_array_new_instance);
    vm.reg_method("Ljava/lang/reflect/Array;", "getLength", "(Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_array_get_length);
    vm.reg_method("Ljava/lang/reflect/Array;", "get", "(Ljava/lang/Object;I)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let arr = a[0].as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if arr == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "Array.get null")); }
        if i < 0 { return Err(vm.make_exception("Ljava/lang/ArrayIndexOutOfBoundsException;", "Array.get index")); }
        let v = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref x) => x.get(i as usize).copied().unwrap_or(Val::Ref(0)), _ => Val::Ref(0) };
        // box primitives
        let cls = vm.obj(arr)?.class.clone();
        match cls.as_str() {
            "[I" | "[B" | "[S" => { let o = vm.alloc_obj("Ljava/lang/Integer;")?; vm.set_instance_field(o, "value", Val::Int(v.as_int()))?; Ok(Val::Ref(o)) }
            "[J" => { let o = vm.alloc_obj("Ljava/lang/Long;")?; vm.set_instance_field(o, "value", Val::Long(v.as_long()))?; Ok(Val::Ref(o)) }
            "[F" => { let o = vm.alloc_obj("Ljava/lang/Float;")?; vm.set_instance_field(o, "value", Val::Float(v.as_float()))?; Ok(Val::Ref(o)) }
            "[D" => { let o = vm.alloc_obj("Ljava/lang/Double;")?; vm.set_instance_field(o, "value", Val::Double(v.as_double()))?; Ok(Val::Ref(o)) }
            "[Z" => { let o = vm.alloc_obj("Ljava/lang/Boolean;")?; vm.set_instance_field(o, "value", Val::Int(if v.as_int() != 0 { 1 } else { 0 }))?; Ok(Val::Ref(o)) }
            "[C" => { let o = vm.alloc_obj("Ljava/lang/Character;")?; vm.set_instance_field(o, "value", Val::Int(v.as_int()))?; Ok(Val::Ref(o)) }
            _ => Ok(v),
        }
    });
    vm.reg_method("Ljava/lang/reflect/Array;", "set", "(Ljava/lang/Object;ILjava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let arr = a[0].as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let val = a.get(2).copied().unwrap_or(Val::Ref(0));
        if arr == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "Array.set null")); }
        if i < 0 { return Err(vm.make_exception("Ljava/lang/ArrayIndexOutOfBoundsException;", "Array.set index")); }
        let cls = vm.obj(arr)?.class.clone();
        let raw = if val.as_ref() == 0 { Val::Int(0) } else {
            match vm.obj(val.as_ref()) {
                Ok(o) if o.class.starts_with("Ljava/lang/Integer;") || o.class.starts_with("Ljava/lang/Boolean;") || o.class.starts_with("Ljava/lang/Character;") || o.class.starts_with("Ljava/lang/Short;") || o.class.starts_with("Ljava/lang/Byte;") => vm.get_instance_field(val.as_ref(), "value").unwrap_or(Val::Int(0)),
                Ok(o) if o.class.starts_with("Ljava/lang/Long;") => { let x = vm.get_instance_field(val.as_ref(), "value").unwrap_or(Val::Long(0)); if cls == "[I" || cls == "[B" || cls == "[S" || cls == "[C" { Val::Int(x.as_long() as i32) } else { x } }
                Ok(o) if o.class.starts_with("Ljava/lang/Float;") => { let x = vm.get_instance_field(val.as_ref(), "value").unwrap_or(Val::Float(0.0)); if cls == "[D" { Val::Double(x.as_float() as f64) } else { x } }
                Ok(o) if o.class.starts_with("Ljava/lang/Double;") => { let x = vm.get_instance_field(val.as_ref(), "value").unwrap_or(Val::Double(0.0)); if cls == "[F" { Val::Float(x.as_double() as f32) } else { x } }
                _ => val,
            }
        };
        if let crate::vm::ObjData::Array(ref mut x) = vm.obj_mut(arr)?.data { if (i as usize) < x.len() { x[i as usize] = raw; } }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/lang/reflect/Array;", "getInt", "(Ljava/lang/Object;I)I", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let arr = a[0].as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let v = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref x) => x.get(i.max(0) as usize).copied().unwrap_or(Val::Int(0)), _ => Val::Int(0) };
        Ok(Val::Int(v.as_int()))
    });
    vm.reg_method("Ljava/lang/reflect/Array;", "setInt", "(Ljava/lang/Object;II)V", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let arr = a[0].as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0); let v = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        if let crate::vm::ObjData::Array(ref mut x) = vm.obj_mut(arr)?.data { if i >= 0 && (i as usize) < x.len() { x[i as usize] = Val::Int(v); } }
        Ok(Val::Int(0))
    });
    vm.reg_inst_field("Ljava/lang/Package;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Package;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_package_name);
    vm.reg_method("Ljava/lang/Package;", "getImplementationTitle", "()Ljava/lang/String;", ACC_PUBLIC, native_package_impl_title);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredMethods", "()[Ljava/lang/reflect/Method;", ACC_PUBLIC, native_class_get_declared_methods);
    vm.reg_method("Ljava/lang/Class;", "getMethods", "()[Ljava/lang/reflect/Method;", ACC_PUBLIC, native_class_get_methods);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", ACC_PUBLIC, native_class_get_fields);
    vm.reg_method("Ljava/lang/Class;", "getFields", "()[Ljava/lang/reflect/Field;", ACC_PUBLIC, native_class_get_fields);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredClasses", "()[Ljava/lang/Class;", ACC_PUBLIC, native_empty_classes);
    vm.reg_method("Ljava/lang/Class;", "getModifiers", "()I", ACC_PUBLIC, native_class_get_modifiers);
    vm.reg_method("Ljava/lang/Class;", "cast", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, jv_identity_arg1);
    vm.reg_method("Ljava/lang/Class;", "getEnumConstants", "()[Ljava/lang/Object;", ACC_PUBLIC, native_class_get_enum_constants);
    vm.reg_method("Ljava/lang/Class;", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", ACC_PUBLIC, native_class_get_method);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", ACC_PUBLIC, native_class_get_method);
    vm.reg_method("Ljava/lang/Class;", "getField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", ACC_PUBLIC, native_class_get_field);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", ACC_PUBLIC, native_class_get_field);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_class_get_constructor);
    vm.reg_method("Ljava/lang/Class;", "getConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_class_get_constructor);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredConstructors", "()[Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_class_get_constructors);
    vm.reg_method("Ljava/lang/Class;", "getConstructors", "()[Ljava/lang/reflect/Constructor;", ACC_PUBLIC, native_class_get_constructors);
    vm.reg_method("Ljava/lang/Class;", "asSubclass", "(Ljava/lang/Class;)Ljava/lang/Class;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/lang/Class;", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_class_get_generic_superclass);
    vm.reg_method("Ljava/lang/Class;", "getGenericInterfaces", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_class_get_generic_interfaces);
    vm.reg_method("Ljava/lang/Class;", "getInterfaces", "()[Ljava/lang/Class;", ACC_PUBLIC, native_class_get_interfaces);
    vm.reg_method("Ljava/lang/Class;", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", ACC_PUBLIC, native_empty_types);
    vm.reg_method("Ljava/lang/Class;", "isEnum", "()Z", ACC_PUBLIC, native_class_is_enum);
    vm.reg_method("Ljava/lang/Class;", "isAnonymousClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isMemberClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isLocalClass", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isSynthetic", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "desiredAssertionStatus", "()Z", ACC_PUBLIC, native_zero);

    // Primitive TYPE fields used by Kotlin/Compose reflection.
    vm.reg_class("Ljava/lang/Void;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/Random;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Random;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Random;", "<init>", "(J)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Random;", "nextInt", "()I", ACC_PUBLIC, native_tlr_next_int);
    vm.reg_method("Ljava/util/Random;", "nextInt", "(I)I", ACC_PUBLIC, native_tlr_next_bound);
    vm.reg_method("Ljava/util/Random;", "nextInt", "(II)I", ACC_PUBLIC, native_tlr_next_origin_bound);
    vm.reg_method("Ljava/util/Random;", "nextLong", "()J", ACC_PUBLIC, native_tlr_next_long);
    vm.reg_method("Ljava/util/Random;", "nextDouble", "()D", ACC_PUBLIC, native_tlr_next_double);
    vm.reg_method("Ljava/util/Random;", "nextBoolean", "()Z", ACC_PUBLIC, native_tlr_next_bool);
    vm.reg_method("Ljava/util/Random;", "nextFloat", "()F", ACC_PUBLIC, native_tlr_next_float);
    vm.reg_method("Ljava/util/Random;", "setSeed", "(J)V", ACC_PUBLIC, native_noop);
    for (bdesc, _prim) in [
        ("Ljava/lang/Integer;", "I"), ("Ljava/lang/Long;", "J"), ("Ljava/lang/Boolean;", "Z"),
        ("Ljava/lang/Float;", "F"), ("Ljava/lang/Double;", "D"), ("Ljava/lang/Short;", "S"),
        ("Ljava/lang/Byte;", "B"), ("Ljava/lang/Character;", "C"), ("Ljava/lang/Void;", "V"),
    ] {
        vm.reg_static_field(bdesc, "TYPE", "Ljava/lang/Class;");
        vm.reg_method(bdesc, "<clinit>", "()V", ACC_STATIC, native_prim_type_clinit);
    }

    // java.lang.CharSequence / Comparable / Iterable / Appendable (interfaces)
    for (desc, sup) in [
        ("Ljava/lang/CharSequence;", "Ljava/lang/Object;"),
        ("Ljava/lang/Comparable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Iterable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Appendable;", "Ljava/lang/Object;"),
        ("Ljava/io/Serializable;", "Ljava/lang/Object;"),
        ("Ljava/lang/Cloneable;", "Ljava/lang/Object;"),
    ] {
        vm.reg_class(desc, Some(sup), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    }
    vm.reg_class("Ljava/lang/String;", Some("Ljava/lang/Object;"), &["Ljava/lang/CharSequence;", "Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/CharSequence;", "length", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/CharSequence;", "charAt", "(I)C", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/CharSequence;", "toString", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Comparable;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Iterable;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/Appendable;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);

    // java.lang.String extra methods
    vm.reg_method("Ljava/lang/String;", "charAt", "(I)C", ACC_PUBLIC, native_string_char_at);
    vm.reg_method("Ljava/lang/String;", "codePointAt", "(I)I", ACC_PUBLIC, native_string_codepoint_at);
    vm.reg_method("Ljava/lang/String;", "codePointBefore", "(I)I", ACC_PUBLIC, native_string_codepoint_before);
    vm.reg_method("Ljava/lang/String;", "codePointCount", "(II)I", ACC_PUBLIC, native_string_codepoint_count);
    vm.reg_method("Ljava/lang/String;", "offsetByCodePoints", "(II)I", ACC_PUBLIC, native_string_offset_by_codepoints);
    vm.reg_method("Ljava/lang/String;", "indexOf", "(I)I", ACC_PUBLIC, native_string_index_of_char);
    vm.reg_method("Ljava/lang/String;", "indexOf", "(II)I", ACC_PUBLIC, native_string_index_of_char_from);
    vm.reg_method("Ljava/lang/String;", "indexOf", "(Ljava/lang/String;)I", ACC_PUBLIC, native_string_index_of_str);
    vm.reg_method("Ljava/lang/String;", "indexOf", "(Ljava/lang/String;I)I", ACC_PUBLIC, native_string_index_of_str_from);
    vm.reg_method("Ljava/lang/String;", "lastIndexOf", "(I)I", ACC_PUBLIC, native_string_last_index_of_char);
    vm.reg_method("Ljava/lang/String;", "lastIndexOf", "(II)I", ACC_PUBLIC, native_string_last_index_of_char_from);
    vm.reg_method("Ljava/lang/String;", "lastIndexOf", "(Ljava/lang/String;)I", ACC_PUBLIC, native_string_last_index_of_str);
    vm.reg_method("Ljava/lang/String;", "lastIndexOf", "(Ljava/lang/String;I)I", ACC_PUBLIC, native_string_last_index_of_str_from);
    vm.reg_method("Ljava/lang/String;", "startsWith", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_string_starts_with);
    vm.reg_method("Ljava/lang/String;", "startsWith", "(Ljava/lang/String;I)Z", ACC_PUBLIC, native_string_starts_with_at);
    vm.reg_method("Ljava/lang/String;", "endsWith", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_string_ends_with);
    vm.reg_method("Ljava/lang/String;", "substring", "(I)Ljava/lang/String;", ACC_PUBLIC, native_string_substring);
    vm.reg_method("Ljava/lang/String;", "substring", "(II)Ljava/lang/String;", ACC_PUBLIC, native_string_substring2);
    vm.reg_method("Ljava/lang/String;", "subSequence", "(II)Ljava/lang/CharSequence;", ACC_PUBLIC, native_string_substring2);
    vm.reg_method("Ljava/lang/String;", "chars", "()Ljava/util/stream/IntStream;", ACC_PUBLIC, crate::stream::native_string_chars);
    vm.reg_method("Ljava/lang/String;", "codePoints", "()Ljava/util/stream/IntStream;", ACC_PUBLIC, crate::stream::native_string_code_points);
    vm.reg_method("Ljava/lang/String;", "replace", "(CC)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_char);
    vm.reg_method("Ljava/lang/String;", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_seq);
    vm.reg_method("Ljava/lang/String;", "trim", "()Ljava/lang/String;", ACC_PUBLIC, native_string_trim);
    vm.reg_method("Ljava/lang/String;", "toCharArray", "()[C", ACC_PUBLIC, native_string_to_char_array);
    vm.reg_method("Ljava/lang/String;", "getChars", "(II[CI)V", ACC_PUBLIC, native_string_get_chars);
    vm.reg_method("Ljava/lang/String;", "getBytes", "()[B", ACC_PUBLIC, native_string_get_bytes);
    vm.reg_method("Ljava/lang/String;", "getBytes", "(Ljava/lang/String;)[B", ACC_PUBLIC, native_string_get_bytes);
    vm.reg_method("Ljava/lang/String;", "getBytes", "(Ljava/nio/charset/Charset;)[B", ACC_PUBLIC, native_string_get_bytes);
    vm.reg_method("Ljava/lang/String;", "toLowerCase", "()Ljava/lang/String;", ACC_PUBLIC, native_string_lower);
    vm.reg_method("Ljava/lang/String;", "toUpperCase", "()Ljava/lang/String;", ACC_PUBLIC, native_string_upper);
    vm.reg_method("Ljava/lang/String;", "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_string_lower);
    vm.reg_method("Ljava/lang/String;", "toUpperCase", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_string_upper);
    vm.reg_method("Ljava/lang/String;", "concat", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_string_concat);
    vm.reg_method("Ljava/lang/String;", "contains", "(Ljava/lang/CharSequence;)Z", ACC_PUBLIC, native_string_contains);
    vm.reg_method("Ljava/lang/String;", "split", "(Ljava/lang/String;)[Ljava/lang/String;", ACC_PUBLIC, native_string_split);
    vm.reg_method("Ljava/lang/String;", "split", "(Ljava/lang/String;I)[Ljava/lang/String;", ACC_PUBLIC, native_string_split_limit);
    vm.reg_method("Ljava/lang/String;", "intern", "()Ljava/lang/String;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/lang/String;", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_format);
    vm.reg_class("Ljava/util/Formatter;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;", "Ljava/io/Flushable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/Formatter;", "out", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/Formatter;", "locale", "Ljava/util/Locale;");
    vm.reg_inst_field("Ljava/util/Formatter;", "buf", "Ljava/lang/String;");
    for sig in ["()V", "(Ljava/lang/Appendable;)V", "(Ljava/lang/Appendable;Ljava/util/Locale;)V", "(Ljava/lang/String;)V", "(Ljava/io/File;)V", "(Ljava/io/OutputStream;)V", "(Ljava/lang/String;Ljava/lang/String;)V", "(Ljava/util/Locale;)V"] {
        vm.reg_method("Ljava/util/Formatter;", "<init>", sig, ACC_PUBLIC, native_formatter_init);
    }
    vm.reg_method("Ljava/util/Formatter;", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/util/Formatter;", ACC_PUBLIC, native_formatter_format);
    vm.reg_method("Ljava/util/Formatter;", "format", "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/util/Formatter;", ACC_PUBLIC, native_formatter_format);
    vm.reg_method("Ljava/util/Formatter;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_formatter_tostring);
    vm.reg_method("Ljava/util/Formatter;", "out", "()Ljava/lang/Appendable;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "out").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/Formatter;", "locale", "()Ljava/util/Locale;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "locale").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/Formatter;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Formatter;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/String;", "format", "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_format);
    vm.reg_method("Ljava/lang/String;", "join", "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_join);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_char);
    vm.reg_method("Ljava/lang/String;", "valueOf", "([C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_chars);
    vm.reg_method("Ljava/lang/String;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_string_init_str);
    vm.reg_method("Ljava/lang/String;", "<init>", "([C)V", ACC_PUBLIC, native_string_init_chars);
    vm.reg_method("Ljava/lang/String;", "<init>", "([CII)V", ACC_PUBLIC, native_string_init_chars_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([B)V", ACC_PUBLIC, native_string_init_bytes);
    vm.reg_method("Ljava/lang/String;", "<init>", "([BII)V", ACC_PUBLIC, native_string_init_bytes_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([BLjava/lang/String;)V", ACC_PUBLIC, native_string_init_bytes_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([BIILjava/lang/String;)V", ACC_PUBLIC, native_string_init_bytes_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([BLjava/nio/charset/Charset;)V", ACC_PUBLIC, native_string_init_bytes_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([BIILjava/nio/charset/Charset;)V", ACC_PUBLIC, native_string_init_bytes_range);
    vm.reg_method("Ljava/lang/String;", "contentEquals", "(Ljava/lang/CharSequence;)Z", ACC_PUBLIC, native_string_content_equals);
    vm.reg_method("Ljava/lang/String;", "regionMatches", "(ILjava/lang/String;II)Z", ACC_PUBLIC, native_string_region_matches);
    vm.reg_method("Ljava/lang/String;", "regionMatches", "(ZILjava/lang/String;II)Z", ACC_PUBLIC, native_string_region_matches_ic);
    vm.reg_method("Ljava/lang/String;", "compareToIgnoreCase", "(Ljava/lang/String;)I", ACC_PUBLIC, native_string_compare_to_ic);
    vm.reg_method("Ljava/lang/String;", "equalsIgnoreCase", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_string_equals_ic);
    vm.reg_method("Ljava/lang/String;", "hashCode", "()I", ACC_PUBLIC, native_string_hash_code);
    vm.reg_method("Ljava/lang/String;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_string_equals);
    vm.reg_method("Ljava/lang/String;", "compareTo", "(Ljava/lang/String;)I", ACC_PUBLIC, native_string_compare_to);
    vm.reg_method("Ljava/lang/String;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_string_compare_to_object);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_object);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_int);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_long);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(Z)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_bool);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_char);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(F)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_float);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(D)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_double);

    // java.lang.StringBuilder implements CharSequence/Appendable
    vm.reg_class("Ljava/lang/StringBuilder;", Some("Ljava/lang/Object;"), &["Ljava/lang/CharSequence;", "Ljava/lang/Appendable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/StringBuilder;", "charAt", "(I)C", ACC_PUBLIC, native_sb_char_at);
    vm.reg_method("Ljava/lang/StringBuilder;", "length", "()I", ACC_PUBLIC, native_sb_length);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", ACC_PUBLIC, native_sb_append_object);

    // java.util.List / Collection / Iterator / Map / Map$Entry / Set interfaces
    for (desc, ifaces) in [
        ("Ljava/util/Collection;", &["Ljava/lang/Iterable;"][..]),
        ("Ljava/util/List;", &["Ljava/util/Collection;"][..]),
        ("Ljava/util/Iterator;", &[][..]),
        ("Ljava/util/ListIterator;", &["Ljava/util/Iterator;"][..]),
        ("Ljava/util/Map;", &[][..]),
        ("Ljava/util/Map$Entry;", &[][..]),
        ("Ljava/util/Set;", &["Ljava/util/Collection;"][..]),
    ] {
        vm.reg_class(desc, Some("Ljava/lang/Object;"), ifaces, ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    }
    for (m, k) in [
        ("size", "()I"), ("isEmpty", "()Z"), ("contains", "(Ljava/lang/Object;)Z"),
        ("iterator", "()Ljava/util/Iterator;"), ("toArray", "()[Ljava/lang/Object;"),
        ("removeAll", "(Ljava/util/Collection;)Z"), ("retainAll", "(Ljava/util/Collection;)Z"),
        ("addAll", "(Ljava/util/Collection;)Z"), ("containsAll", "(Ljava/util/Collection;)Z"),
        ("stream", "()Ljava/util/stream/Stream;"), ("parallelStream", "()Ljava/util/stream/Stream;"),
    ] {
        vm.reg_method("Ljava/util/Collection;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
        vm.reg_method("Ljava/util/List;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }
    vm.reg_method("Ljava/util/Collection;", "stream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    vm.reg_method("Ljava/util/Collection;", "parallelStream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    vm.reg_method("Ljava/util/List;", "stream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    vm.reg_method("Ljava/util/List;", "parallelStream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    vm.reg_method("Ljava/util/Set;", "stream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    vm.reg_method("Ljava/util/Set;", "parallelStream", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, crate::stream::native_coll_stream);
    for (m, k) in [
        ("add", "(Ljava/lang/Object;)Z"), ("get", "(I)Ljava/lang/Object;"),
        ("set", "(ILjava/lang/Object;)Ljava/lang/Object;"), ("remove", "(I)Ljava/lang/Object;"),
        ("remove", "(Ljava/lang/Object;)Z"), ("contains", "(Ljava/lang/Object;)Z"),
        ("indexOf", "(Ljava/lang/Object;)I"), ("addAll", "(Ljava/util/Collection;)Z"),
    ] {
        vm.reg_method("Ljava/util/List;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }
    for (m, k) in [("hasNext", "()Z"), ("next", "()Ljava/lang/Object;"), ("remove", "()V")] {
        vm.reg_method("Ljava/util/Iterator;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }
    for (m, k) in [
        ("size", "()I"), ("isEmpty", "()Z"), ("get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
        ("put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"),
        ("containsKey", "(Ljava/lang/Object;)Z"), ("remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
        ("keySet", "()Ljava/util/Set;"), ("values", "()Ljava/util/Collection;"),
    ] {
        vm.reg_method("Ljava/util/Map;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }
    for (m, k) in [("getKey", "()Ljava/lang/Object;"), ("getValue", "()Ljava/lang/Object;"), ("setValue", "(Ljava/lang/Object;)Ljava/lang/Object;")] {
        vm.reg_method("Ljava/util/Map$Entry;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }

    vm.reg_class("Ljava/util/EmptyStackException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/Enumeration;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Enumeration;", "it", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/Enumeration;", "hasMoreElements", "()Z", ACC_PUBLIC, native_enumeration_has_more);
    vm.reg_method("Ljava/util/Enumeration;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC, native_enumeration_next);
    // java.util.Vector / Stack (legacy synchronized list classes).
    vm.reg_class("Ljava/util/Vector;", Some("Ljava/util/ArrayList;"), &["Ljava/util/List;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Vector;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/Vector;", "<init>", "(I)V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/Vector;", "addElement", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_al_add_element);
    vm.reg_method("Ljava/util/Vector;", "elementAt", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/Vector;", "removeElementAt", "(I)V", ACC_PUBLIC, native_al_remove_element_at);
    vm.reg_method("Ljava/util/Vector;", "setElementAt", "(Ljava/lang/Object;I)V", ACC_PUBLIC, native_al_set_element_at);
    vm.reg_method("Ljava/util/Vector;", "firstElement", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_first);
    vm.reg_method("Ljava/util/Vector;", "lastElement", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_last);
    vm.reg_method("Ljava/util/Vector;", "elements", "()Ljava/util/Enumeration;", ACC_PUBLIC, native_al_elements);
    vm.reg_method("Ljava/util/Vector;", "capacity", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/Vector;", "removeAllElements", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_class("Ljava/util/Stack;", Some("Ljava/util/Vector;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Stack;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/Stack;", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_stack_push);
    vm.reg_method("Ljava/util/Stack;", "pop", "()Ljava/lang/Object;", ACC_PUBLIC, native_stack_pop);
    vm.reg_method("Ljava/util/Stack;", "peek", "()Ljava/lang/Object;", ACC_PUBLIC, native_stack_peek);
    vm.reg_method("Ljava/util/Stack;", "empty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/Stack;", "search", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_stack_search);
    // java.util.ArrayList backed by an Object[] field
    vm.reg_class("Ljava/util/ArrayList;", Some("Ljava/lang/Object;"), &["Ljava/util/List;", "Ljava/lang/Cloneable;", "Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/ArrayList;", "size", "I");
    vm.reg_inst_field("Ljava/util/ArrayList;", "data", "[Ljava/lang/Object;");
    vm.reg_method("Ljava/util/ArrayList;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/ArrayList;", "<init>", "(I)V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/ArrayList;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_al_new_collection);
    vm.reg_method("Ljava/util/ArrayList;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/ArrayList;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/ArrayList;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/ArrayList;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/ArrayList;", "remove", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_remove_at);
    vm.reg_method("Ljava/util/ArrayList;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_contains);
    vm.reg_method("Ljava/util/ArrayList;", "indexOf", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_al_index_of);
    vm.reg_method("Ljava/util/ArrayList;", "lastIndexOf", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_al_last_index_of);
    vm.reg_method("Ljava/util/ArrayList;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/ArrayList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/ArrayList;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    for cls in ["Ljava/util/ArrayList;", "Ljava/util/LinkedList;", "Ljava/util/ArrayDeque;", "Ljava/util/AbstractList;", "Ljava/util/AbstractCollection;", "Ljava/util/HashSet;", "Ljava/util/LinkedHashSet;", "Ljava/util/TreeSet;", "Ljava/util/concurrent/CopyOnWriteArrayList;", "Ljava/util/concurrent/CopyOnWriteArraySet;", "Ljava/util/concurrent/ConcurrentHashMap$KeySetView;"] {
        vm.reg_method(cls, "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", ACC_PUBLIC, native_coll_to_array_typed);
        vm.reg_method(cls, "forEach", "(Ljava/util/function/Consumer;)V", ACC_PUBLIC, native_coll_for_each);
        vm.reg_method(cls, "removeIf", "(Ljava/util/function/Predicate;)Z", ACC_PUBLIC, native_coll_remove_if);
        // HashSet/LinkedHashSet/TreeSet implement Set over a backing map (or
        // sorted array); their own native `contains` must not be replaced by
        // the data-array-based generic collection check.
        if !matches!(cls, "Ljava/util/HashSet;" | "Ljava/util/LinkedHashSet;" | "Ljava/util/TreeSet;" | "Ljava/util/concurrent/CopyOnWriteArraySet;") {
            vm.reg_method(cls, "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_coll_contains);
        }
        vm.reg_method(cls, "addAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_coll_add_all);
        vm.reg_method(cls, "addAll", "(ILjava/util/Collection;)Z", ACC_PUBLIC, native_coll_add_all);
        vm.reg_method(cls, "removeAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_coll_remove_all);
        vm.reg_method(cls, "retainAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_coll_retain_all);
        vm.reg_method(cls, "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_coll_to_string_pub);
        vm.reg_method(cls, "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_coll_equals);
        vm.reg_method(cls, "hashCode", "()I", ACC_PUBLIC, native_coll_hash);
    }
    // common Map extras
    for cls in ["Ljava/util/HashMap;", "Ljava/util/LinkedHashMap;", "Ljava/util/TreeMap;", "Ljava/util/IdentityHashMap;", "Ljava/util/WeakHashMap;", "Ljava/util/concurrent/ConcurrentHashMap;", "Ljava/util/Properties;", "Ljava/util/EnumMap;", "Ljava/util/EnumSet;", "Ljava/util/Hashtable;"] {
        vm.reg_method(cls, "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get_default);
        vm.reg_method(cls, "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_put_if_absent);
        vm.reg_method(cls, "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", ACC_PUBLIC, native_map_compute_if_absent);
        vm.reg_method(cls, "forEach", "(Ljava/util/function/BiConsumer;)V", ACC_PUBLIC, native_noop);
        vm.reg_method(cls, "replace", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_put_pub);
        vm.reg_method(cls, "containsValue", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_zero);
        vm.reg_method(cls, "putAll", "(Ljava/util/Map;)V", ACC_PUBLIC, crate::javautil::native_map_put_all_pub);
        vm.reg_method(cls, "keySet", "()Ljava/util/Set;", ACC_PUBLIC, crate::javautil::native_map_key_set_pub);
        vm.reg_method(cls, "values", "()Ljava/util/Collection;", ACC_PUBLIC, crate::javautil::native_map_values_pub);
        vm.reg_method(cls, "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, crate::javautil::native_map_entry_set_pub);
        vm.reg_method(cls, "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_coll_to_string_pub);
    }
    // Abstract collection hierarchy, deques, concurrent collections and executors.
    vm.reg_class("Ljava/util/AbstractCollection;", Some("Ljava/lang/Object;"), &["Ljava/util/Collection;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractCollection;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/AbstractCollection;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_abstract_coll_to_string);
    vm.reg_method("Ljava/util/AbstractCollection;", "isEmpty", "()Z", ACC_PUBLIC, native_abstract_coll_is_empty);
    vm.reg_method("Ljava/util/AbstractCollection;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_abstract_coll_contains);
    vm.reg_method("Ljava/util/AbstractCollection;", "size", "()I", ACC_PUBLIC, native_abstract_coll_size);
    vm.reg_method("Ljava/util/AbstractCollection;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_abstract_coll_to_array);
    // java.util.Observable (legacy observer pattern, still used by some libs)
    vm.reg_class("Ljava/util/Observable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Observable;", "changed", "Z");
    vm.reg_inst_field("Ljava/util/Observable;", "obs", "Ljava/util/Vector;");
    vm.reg_method("Ljava/util/Observable;", "<init>", "()V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        vm.set_instance_field(r, "changed", Val::Int(0))?;
        let v = vm.alloc_obj("Ljava/util/Vector;")?;
        vm.invoke_virtual(v, "<init>()V", &[])?;
        vm.set_instance_field(r, "obs", Val::Ref(v))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "addObserver", "(Ljava/util/Observer;)V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let o = a.get(1).copied().unwrap_or(Val::Ref(0));
        let obs = vm.get_instance_field(r, "obs").map(|v| v.as_ref()).unwrap_or(0);
        if obs != 0 { vm.invoke_virtual(obs, "addElement(Ljava/lang/Object;)V", &[o])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "deleteObserver", "(Ljava/util/Observer;)V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let o = a.get(1).copied().unwrap_or(Val::Ref(0));
        let obs = vm.get_instance_field(r, "obs").map(|v| v.as_ref()).unwrap_or(0);
        if obs != 0 { let _ = vm.invoke_virtual(obs, "removeElement(Ljava/lang/Object;)V", &[o]); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "deleteObservers", "()V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let obs = vm.get_instance_field(r, "obs").map(|v| v.as_ref()).unwrap_or(0);
        if obs != 0 { let _ = vm.invoke_virtual(obs, "clear()V", &[]); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "setChanged", "()V", ACC_PROTECTED, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "changed", Val::Int(1))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "clearChanged", "()V", ACC_PROTECTED, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "changed", Val::Int(0))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Observable;", "hasChanged", "()Z", ACC_PUBLIC, |vm, a| {
        Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "changed").map(|v| v.as_int()).unwrap_or(0)))
    });
    vm.reg_method("Ljava/util/Observable;", "countObservers", "()I", ACC_PUBLIC, |vm, a| {
        let obs = vm.get_instance_field(a[0].as_ref(), "obs").map(|v| v.as_ref()).unwrap_or(0);
        if obs == 0 { return Ok(Val::Int(0)); }
        Ok(Val::Int(vm.invoke_virtual(obs, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0)))
    });
    vm.reg_method("Ljava/util/Observable;", "notifyObservers", "()V", ACC_PUBLIC, native_observable_notify);
    vm.reg_method("Ljava/util/Observable;", "notifyObservers", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_observable_notify);
    vm.reg_class("Ljava/util/Observer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/Observer;", "update", "(Ljava/util/Observable;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/AbstractList;", Some("Ljava/util/ArrayList;"), &["Ljava/util/List;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/AbstractList;", "modCount", "I");
    vm.reg_inst_field("Ljava/util/AbstractList;", "size", "I");
    vm.reg_inst_field("Ljava/util/AbstractList;", "data", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/List;", "size", "I");
    vm.reg_inst_field("Ljava/util/List;", "data", "[Ljava/lang/Object;");
    vm.reg_method("Ljava/util/AbstractList;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/AbstractList;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_abstract_list_equals);
    vm.reg_method("Ljava/util/AbstractList;", "hashCode", "()I", ACC_PUBLIC, native_abstract_list_hash);
    vm.reg_method("Ljava/util/AbstractList;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_contains);
    vm.reg_method("Ljava/util/AbstractList;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_class("Ljava/util/AbstractMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractMap;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/AbstractSet;", Some("Ljava/util/AbstractCollection;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractSet;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/TreeSet;", Some("Ljava/util/AbstractSet;"), &["Ljava/util/Set;", "Ljava/lang/Cloneable;", "Ljava/util/SortedSet;", "Ljava/util/NavigableSet;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/TreeSet;", "size", "I");
    vm.reg_inst_field("Ljava/util/TreeSet;", "data", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/TreeSet;", "comparator", "Ljava/util/Comparator;");
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "()V", ACC_PUBLIC, native_ts_init);
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_ts_init_cmp);
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_ts_init_coll);
    vm.reg_method("Ljava/util/TreeSet;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_ts_add);
    vm.reg_method("Ljava/util/TreeSet;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_ts_remove);
    vm.reg_method("Ljava/util/TreeSet;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_ts_contains);
    vm.reg_method("Ljava/util/TreeSet;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/TreeSet;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/TreeSet;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/TreeSet;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/TreeSet;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    vm.reg_method("Ljava/util/TreeSet;", "first", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_first);
    vm.reg_method("Ljava/util/TreeSet;", "last", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_last);
    vm.reg_method("Ljava/util/TreeSet;", "pollFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_poll_first);
    vm.reg_method("Ljava/util/TreeSet;", "pollLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_poll_last);
    vm.reg_method("Ljava/util/TreeSet;", "addAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_coll_add_all);
    vm.reg_class("Ljava/util/SortedSet;", Some("Ljava/lang/Object;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    // PriorityQueue: sorted-array implementation (ascending by comparator/natural
    // order) allowing duplicate elements; peek/poll take index 0.
    vm.reg_class("Ljava/util/PriorityQueue;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;", "Ljava/util/Collection;", "Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/PriorityQueue;", "size", "I");
    vm.reg_inst_field("Ljava/util/PriorityQueue;", "data", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/PriorityQueue;", "comparator", "Ljava/util/Comparator;");
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "()V", ACC_PUBLIC, native_ts_init);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(I)V", ACC_PUBLIC, native_ts_init);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(I)V", ACC_PUBLIC, native_ts_init);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_ts_init_cmp);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(ILjava/util/Comparator;)V", ACC_PUBLIC, native_ts_init_cmp);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_pq_init_coll);
    vm.reg_method("Ljava/util/PriorityQueue;", "<init>", "(Landroidx/collection/ArraySet;)V", ACC_PUBLIC, native_pq_init_coll);
    vm.reg_method("Ljava/util/PriorityQueue;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_pq_add);
    vm.reg_method("Ljava/util/PriorityQueue;", "offer", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_pq_add);
    vm.reg_method("Ljava/util/PriorityQueue;", "addAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_coll_add_all);
    vm.reg_method("Ljava/util/PriorityQueue;", "peek", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_peek);
    vm.reg_method("Ljava/util/PriorityQueue;", "element", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_element);
    vm.reg_method("Ljava/util/PriorityQueue;", "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_poll_first);
    vm.reg_method("Ljava/util/PriorityQueue;", "remove", "()Ljava/lang/Object;", ACC_PUBLIC, native_ts_poll_first);
    vm.reg_method("Ljava/util/PriorityQueue;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_pq_remove_obj);
    vm.reg_method("Ljava/util/PriorityQueue;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_pq_contains);
    vm.reg_method("Ljava/util/PriorityQueue;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/PriorityQueue;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/PriorityQueue;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/PriorityQueue;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/PriorityQueue;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    vm.reg_method("Ljava/util/PriorityQueue;", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", ACC_PUBLIC, native_coll_to_array_typed);
    // TreeMap is backed by the HashMap native implementation (insertion order
    // rather than sorted order, which is sufficient for AndroidX bookkeeping).
    vm.reg_class("Ljava/util/NavigableMap;", Some("Ljava/lang/Object;"), &["Ljava/util/SortedMap;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/NavigableSet;", Some("Ljava/lang/Object;"), &["Ljava/util/SortedSet;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/SortedMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/SortedSet;", Some("Ljava/lang/Object;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/TreeMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;", "Ljava/util/SortedMap;", "Ljava/util/NavigableMap;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/TreeMap;", "ceilingEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", ACC_PUBLIC, crate::javautil::native_treemap_ceiling_entry_pub);
    vm.reg_method("Ljava/util/TreeMap;", "firstEntry", "()Ljava/util/Map$Entry;", ACC_PUBLIC, crate::javautil::native_treemap_first_entry_pub);
    vm.reg_method("Ljava/util/TreeMap;", "lastEntry", "()Ljava/util/Map$Entry;", ACC_PUBLIC, crate::javautil::native_treemap_last_entry_pub);
    vm.reg_method("Ljava/util/TreeMap;", "firstKey", "()Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_treemap_first_key_pub);
    vm.reg_method("Ljava/util/TreeMap;", "lastKey", "()Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_treemap_last_key_pub);
    vm.reg_inst_field("Ljava/util/TreeMap;", "comparator", "Ljava/util/Comparator;");
    vm.reg_method("Ljava/util/TreeMap;", "descendingMap", "()Ljava/util/NavigableMap;", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/TreeMap;", "descendingKeySet", "()Ljava/util/NavigableSet;", ACC_PUBLIC, crate::javautil::native_map_key_set_pub);
    vm.reg_class("Ljava/util/NavigableMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/NavigableSet;", Some("Ljava/lang/Object;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/SortedMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/TreeMap;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/TreeMap;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/TreeMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, crate::javautil::native_map_init_map_pub);
    vm.reg_class("Ljava/lang/StrictMath;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/StrictMath;", "max", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_max);
    vm.reg_method("Ljava/lang/Math;", "rint", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_rint);
    vm.reg_method("Ljava/lang/Math;", "cbrt", "(D)D", ACC_PUBLIC | ACC_STATIC, native_math_cbrt);
    vm.reg_method("Ljava/lang/StrictMath;", "min", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_min);
    vm.reg_method("Ljava/lang/StrictMath;", "abs", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_abs);
    vm.reg_class("Ljava/lang/Iterable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Enumeration;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/Enumeration;", "hasMoreElements", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_method("Ljava/util/Enumeration;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, jv_null_ref);
    vm.reg_class("Ljava/util/Properties;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Properties;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/Properties;", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_props_get_property);
    vm.reg_method("Ljava/util/Properties;", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_props_get_property_def);
    vm.reg_method("Ljava/util/Properties;", "setProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC, native_props_set_property);
    vm.reg_method("Ljava/util/Properties;", "load", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_props_load);
    vm.reg_method("Ljava/util/Properties;", "stringPropertyNames", "()Ljava/util/Set;", ACC_PUBLIC, native_props_string_names);
    vm.reg_method("Ljava/util/Properties;", "propertyNames", "()Ljava/util/Enumeration;", ACC_PUBLIC, native_props_property_names);
    vm.reg_class("Ljava/lang/ThreadGroup;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/Module;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/Process;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/Process;", "getInputStream", "()Ljava/io/InputStream;", ACC_PUBLIC | ACC_ABSTRACT, process_empty_stream);
    vm.reg_method("Ljava/lang/Process;", "getErrorStream", "()Ljava/io/InputStream;", ACC_PUBLIC | ACC_ABSTRACT, process_empty_stream);
    vm.reg_method("Ljava/lang/Process;", "getOutputStream", "()Ljava/io/OutputStream;", ACC_PUBLIC | ACC_ABSTRACT, |vm, _a| {
        let o = vm.alloc_obj("Ljava/io/ByteArrayOutputStream;")?;
        let _ = vm.invoke_virtual(o, "<init>()V", &[]);
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/lang/Process;", "waitFor", "()I", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/lang/Process;", "exitValue", "()I", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/lang/Process;", "destroy", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_noop);
    vm.reg_method("Ljava/lang/Process;", "isAlive", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_class("Ljava/lang/ProcessBuilder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/ProcessBuilder;", "command", "[Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/ProcessBuilder;", "redirectErrorStream", "Z");
    vm.reg_method("Ljava/lang/ProcessBuilder;", "<init>", "([Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "command", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/lang/ProcessBuilder;", "<init>", "(Ljava/util/List;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ProcessBuilder;", "command", "([Ljava/lang/String;)Ljava/lang/ProcessBuilder;", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "command", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(a[0])
    });
    vm.reg_method("Ljava/lang/ProcessBuilder;", "redirectErrorStream", "(Z)Ljava/lang/ProcessBuilder;", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "redirectErrorStream", Val::Int(if a.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?; Ok(a[0])
    });
    vm.reg_method("Ljava/lang/ProcessBuilder;", "directory", "(Ljava/io/File;)Ljava/lang/ProcessBuilder;", ACC_PUBLIC, |_vm, a| Ok(a[0]));
    vm.reg_method("Ljava/lang/ProcessBuilder;", "redirectErrorStream", "()Z", ACC_PUBLIC, |vm, a| {
        Ok(Val::Int(match vm.get_instance_field(a[0].as_ref(), "redirectErrorStream") { Ok(Val::Int(v)) => v, _ => 0 }))
    });
    vm.reg_method("Ljava/lang/ProcessBuilder;", "start", "()Ljava/lang/Process;", ACC_PUBLIC, process_new);
    let rt_exec = |vm: &mut Vm, _a: &[Val]| -> Result<Val, VmError> { process_new(vm, &[]) };
    vm.reg_method("Ljava/lang/Runtime;", "exec", "([Ljava/lang/String;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "exec", "([Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "exec", "(Ljava/lang/String;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "exec", "(Ljava/lang/String;[Ljava/lang/String;Ljava/io/File;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "exec", "([Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "exec", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/Process;", ACC_PUBLIC, rt_exec);
    vm.reg_method("Ljava/lang/Runtime;", "loadLibrary", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_system_load_library);
    vm.reg_method("Ljava/lang/Runtime;", "load", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "loadLibrary", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_system_load_library);
    vm.reg_method("Ljava/lang/System;", "load", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_system_load_library);
    vm.reg_class("Ljava/lang/Readable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/Appendable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Queue;", Some("Ljava/lang/Object;"), &["Ljava/util/Collection;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Deque;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    // ---- concurrent queues / collections used by real apps ----
    for cls in ["Ljava/util/concurrent/SynchronousQueue;", "Ljava/util/concurrent/LinkedBlockingQueue;", "Ljava/util/concurrent/ArrayBlockingQueue;",
                "Ljava/util/concurrent/ConcurrentLinkedQueue;", "Ljava/util/concurrent/LinkedBlockingDeque;",
                "Ljava/util/concurrent/PriorityBlockingQueue;",
                "Ljava/util/ArrayDeque;"] {
        // Blocking queues implement java.util.concurrent.BlockingQueue (apps
        // cast e.g. LinkedBlockingQueue to BlockingQueue in executor/logger setup).
        let ifaces: &[&str] = if cls == "Ljava/util/ArrayDeque;" || cls == "Ljava/util/concurrent/ConcurrentLinkedQueue;" {
            &["Ljava/util/Queue;", "Ljava/util/Collection;"]
        } else if cls == "Ljava/util/concurrent/LinkedBlockingDeque;" {
            &["Ljava/util/Deque;", "Ljava/util/concurrent/BlockingQueue;", "Ljava/util/Queue;", "Ljava/util/Collection;"]
        } else {
            &["Ljava/util/concurrent/BlockingQueue;", "Ljava/util/Queue;", "Ljava/util/Collection;"]
        };
        vm.reg_class(cls, Some("Ljava/lang/Object;"), ifaces, ACC_PUBLIC);
        vm.reg_inst_field(cls, "size", "I");
        vm.reg_inst_field(cls, "data", "[Ljava/lang/Object;");
        vm.reg_method(cls, "<init>", "()V", ACC_PUBLIC, native_al_new);
        vm.reg_method(cls, "<init>", "(I)V", ACC_PUBLIC, native_al_new);
        vm.reg_method(cls, "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
        vm.reg_method(cls, "offer", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
        // BlockingQueue.put must actually enqueue: OkHttp's FastFallbackExchangeFinder
        // publishes connect results with connectResults.put(...) and then polls them.
        vm.reg_method(cls, "put", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_al_add_void);
        vm.reg_method(cls, "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_poll);
        vm.reg_method(cls, "peek", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_peek);
        vm.reg_method(cls, "take", "()Ljava/lang/Object;", ACC_PUBLIC, native_queue_take);
        vm.reg_method(cls, "size", "()I", ACC_PUBLIC, native_al_size);
        vm.reg_method(cls, "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
        vm.reg_method(cls, "clear", "()V", ACC_PUBLIC, native_al_clear);
        vm.reg_method(cls, "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
        vm.reg_method(cls, "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
        vm.reg_method(cls, "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_contains);
        vm.reg_method(cls, "drainTo", "(Ljava/util/Collection;)I", ACC_PUBLIC, native_queue_drain_to);
        vm.reg_method(cls, "drainTo", "(Ljava/util/Collection;I)I", ACC_PUBLIC, native_queue_drain_to_max);
        vm.reg_method(cls, "remove", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_poll);
        vm.reg_method(cls, "element", "()Ljava/lang/Object;", ACC_PUBLIC, native_al_peek);
        vm.reg_method(cls, "offer", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_al_add);
        vm.reg_method(cls, "poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", ACC_PUBLIC, native_al_poll);
        vm.reg_method(cls, "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
        vm.reg_method(cls, "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    }
    vm.reg_class("Ljava/util/Queue;", Some("Ljava/lang/Object;"), &["Ljava/util/Collection;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Deque;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/ArrayDeque;", Some("Ljava/util/AbstractList;"), &["Ljava/util/Deque;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/ArrayDeque;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/ArrayDeque;", "addLast", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_al_add_void);
    vm.reg_method("Ljava/util/ArrayDeque;", "addFirst", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_ad_add_first);
    vm.reg_method("Ljava/util/ArrayDeque;", "offer", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/ArrayDeque;", "offerLast", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/ArrayDeque;", "removeLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_remove_last);
    vm.reg_method("Ljava/util/ArrayDeque;", "removeFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/ArrayDeque;", "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/ArrayDeque;", "peek", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_peek);
    vm.reg_method("Ljava/util/ArrayDeque;", "getFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_first);
    vm.reg_method("Ljava/util/ArrayDeque;", "getLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_last);
    vm.reg_method("Ljava/util/ArrayDeque;", "peekFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_peek);
    vm.reg_method("Ljava/util/ArrayDeque;", "peekLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_last);
    vm.reg_method("Ljava/util/ArrayDeque;", "pollFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/ArrayDeque;", "pollLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_remove_last);
    vm.reg_method("Ljava/util/ArrayDeque;", "offerFirst", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, args| { native_ad_add_first(vm, args)?; Ok(Val::Int(1)) });
    vm.reg_method("Ljava/util/ArrayDeque;", "push", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_ad_add_first);
    vm.reg_method("Ljava/util/ArrayDeque;", "pop", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/ArrayDeque;", "element", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_first);
    vm.reg_method("Ljava/util/ArrayDeque;", "remove", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/ArrayDeque;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/ArrayDeque;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/ArrayDeque;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/ArrayDeque;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/ArrayDeque;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/ArrayDeque;", "descendingIterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_descending_iterator);
    vm.reg_method("Ljava/util/LinkedList;", "descendingIterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_descending_iterator);
    vm.reg_method("Ljava/util/Deque;", "descendingIterator", "()Ljava/util/Iterator;", ACC_PUBLIC | ACC_ABSTRACT, native_al_descending_iterator);
    vm.reg_method("Ljava/util/ArrayDeque;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/ArrayDeque;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    vm.reg_class("Ljava/util/LinkedList;", Some("Ljava/util/AbstractList;"), &["Ljava/util/List;", "Ljava/util/Deque;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/LinkedList;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/LinkedList;", "addLast", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_al_add_void);
    vm.reg_method("Ljava/util/LinkedList;", "addFirst", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_ad_add_first);
    vm.reg_method("Ljava/util/LinkedList;", "offer", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/LinkedList;", "removeFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/LinkedList;", "removeLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_remove_last);
    vm.reg_method("Ljava/util/LinkedList;", "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/LinkedList;", "peek", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_peek);
    vm.reg_method("Ljava/util/LinkedList;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/LinkedList;", "add", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_al_add_at);
    vm.reg_method("Ljava/util/LinkedList;", "remove", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_remove_at);
    vm.reg_method("Ljava/util/LinkedList;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
    vm.reg_method("Ljava/util/LinkedList;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/LinkedList;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/LinkedList;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/LinkedList;", "getFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_first);
    vm.reg_method("Ljava/util/LinkedList;", "getLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_last);
    vm.reg_method("Ljava/util/LinkedList;", "peekFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_peek);
    vm.reg_method("Ljava/util/LinkedList;", "peekLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_last);
    vm.reg_method("Ljava/util/LinkedList;", "pollFirst", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/LinkedList;", "pollLast", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_remove_last);
    vm.reg_method("Ljava/util/LinkedList;", "offerFirst", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, args| { native_ad_add_first(vm, args)?; Ok(Val::Int(1)) });
    vm.reg_method("Ljava/util/LinkedList;", "offerLast", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |_vm, _args| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/LinkedList;", "element", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_get_first);
    vm.reg_method("Ljava/util/LinkedList;", "pop", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/LinkedList;", "push", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_ad_add_first);
    vm.reg_method("Ljava/util/LinkedList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/LinkedList;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    // concurrent
    vm.reg_class("Ljava/util/concurrent/Executor;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Executor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_class("Ljava/util/concurrent/RejectedExecutionHandler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/RejectedExecutionHandler;", "rejectedExecution", "(Ljava/lang/Runnable;Ljava/util/concurrent/ThreadPoolExecutor;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor$AbortPolicy;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/RejectedExecutionHandler;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor$CallerRunsPolicy;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/RejectedExecutionHandler;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor$DiscardPolicy;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/RejectedExecutionHandler;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor$DiscardOldestPolicy;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/RejectedExecutionHandler;"], ACC_PUBLIC);
    for c in ["Ljava/util/concurrent/ThreadPoolExecutor$AbortPolicy;", "Ljava/util/concurrent/ThreadPoolExecutor$CallerRunsPolicy;", "Ljava/util/concurrent/ThreadPoolExecutor$DiscardPolicy;", "Ljava/util/concurrent/ThreadPoolExecutor$DiscardOldestPolicy;"] {
        vm.reg_method(c, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(c, "rejectedExecution", "(Ljava/lang/Runnable;Ljava/util/concurrent/ThreadPoolExecutor;)V", ACC_PUBLIC, native_noop);
    }
    vm.reg_class("Ljava/util/concurrent/ConcurrentSkipListSet;", Some("Ljava/util/TreeSet;"), &["Ljava/util/Set;", "Ljava/util/NavigableSet;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListSet;", "<init>", "()V", ACC_PUBLIC, native_ts_init);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListSet;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_ts_init_cmp);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListSet;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_ts_init_coll);
    vm.reg_class("Ljava/util/concurrent/ConcurrentLinkedDeque;", Some("Ljava/lang/Object;"), &["Ljava/util/Deque;", "Ljava/util/Queue;", "Ljava/util/Collection;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/LinkedTransferQueue;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;", "Ljava/util/Collection;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/EventListener;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/ResourceBundle;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/ResourceBundle;", "locale", "Ljava/util/Locale;");
    vm.reg_method("Ljava/util/ResourceBundle;", "getBundle", "(Ljava/lang/String;)Ljava/util/ResourceBundle;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let o = vm.alloc_obj("Ljava/util/ResourceBundle;")?; let loc = a.get(0).copied().unwrap_or(Val::Ref(0)); let _ = vm.set_instance_field(o, "locale", loc); Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/ResourceBundle;", "getBundle", "(Ljava/lang/String;Ljava/util/Locale;)Ljava/util/ResourceBundle;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let o = vm.alloc_obj("Ljava/util/ResourceBundle;")?; let loc = a.get(1).copied().unwrap_or(Val::Ref(0)); let _ = vm.set_instance_field(o, "locale", loc); Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/ResourceBundle;", "getBundle", "(Ljava/lang/String;Ljava/util/Locale;Ljava/lang/ClassLoader;)Ljava/util/ResourceBundle;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let o = vm.alloc_obj("Ljava/util/ResourceBundle;")?; let loc = a.get(1).copied().unwrap_or(Val::Ref(0)); let _ = vm.set_instance_field(o, "locale", loc); Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/ResourceBundle;", "getString", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/util/ResourceBundle;", "getObject", "(Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/util/ResourceBundle;", "getStringArray", "(Ljava/lang/String;)[Ljava/lang/String;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_array("[Ljava/lang/String;", 0, Val::Ref(0))?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/util/ResourceBundle;", "containsKey", "(Ljava/lang/String;)Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/ResourceBundle;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/HashSet;")?; let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/util/ResourceBundle;", "getLocale", "()Ljava/util/Locale;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "locale").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/ResourceBundle;", "getKeys", "()Ljava/util/Enumeration;", ACC_PUBLIC, crate::javautil::native_empty_enumeration_pub);
    vm.reg_class("Ljava/util/PropertyResourceBundle;", Some("Ljava/util/ResourceBundle;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/ListResourceBundle;", Some("Ljava/util/ResourceBundle;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/MissingResourceException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/ResourceBundle$Control;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/ResourceBundle$Control$Builder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/ResourceBundle$Control$Builder;", "build", "()Ljava/util/ResourceBundle$Control;", ACC_PUBLIC, |vm, _a| { let o = vm.alloc_obj("Ljava/util/ResourceBundle$Control;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/util/ResourceBundle$Control;", "getNoFallbackControl", "(Ljava/util/List;)Ljava/util/ResourceBundle$Control;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/util/ResourceBundle$Control;")?; Ok(Val::Ref(o)) });
    vm.reg_class("Ljava/util/EventObject;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/EventObject;", "source", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/EventObject;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "source", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/EventObject;", "getSource", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "source").unwrap_or(Val::Ref(0))));
    // java.lang.invoke.VarHandle: auto-stub-ish class (method handles are not implemented)
    vm.reg_class("Ljava/lang/invoke/VarHandle;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    for m in ["storeStoreFence", "loadLoadFence", "acquireFence", "releaseFence", "fullFence", "storeLoadFence"] {
        vm.reg_method("Ljava/lang/invoke/VarHandle;", m, "()V", ACC_PUBLIC | ACC_STATIC, native_noop);
    }
    vm.reg_class("Ljava/beans/PropertyChangeListener;", Some("Ljava/lang/Object;"), &["Ljava/util/EventListener;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/beans/PropertyChangeListener;", "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/beans/PropertyChangeEvent;", Some("Ljava/util/EventObject;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/beans/PropertyChangeEvent;", "propertyName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/beans/PropertyChangeEvent;", "oldValue", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/beans/PropertyChangeEvent;", "newValue", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/beans/PropertyChangeEvent;", "propagationId", "Ljava/lang/Object;");
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "<init>", "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "source", a.get(1).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(a[0].as_ref(), "propertyName", a.get(2).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(a[0].as_ref(), "oldValue", a.get(3).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(a[0].as_ref(), "newValue", a.get(4).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(a[0].as_ref(), "propagationId", Val::Ref(0))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "getPropertyName", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "propertyName").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "getOldValue", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "oldValue").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "getNewValue", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "newValue").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "getPropagationId", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "propagationId").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/beans/PropertyChangeEvent;", "setPropagationId", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "propagationId", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) });
    vm.reg_class("Ljava/beans/PropertyChangeSupport;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/beans/PropertyChangeSupport;", "sourceBean", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/beans/PropertyChangeSupport;", "listeners", "Ljava/util/ArrayList;");
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "sourceBean", a.get(1).copied().unwrap_or(Val::Ref(0)))?;
        let l = vm.alloc_obj("Ljava/util/ArrayList;")?; vm.invoke_virtual(l, "<init>()V", &[])?;
        vm.set_instance_field(a[0].as_ref(), "listeners", Val::Ref(l))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "addPropertyChangeListener", "(Ljava/beans/PropertyChangeListener;)V", ACC_PUBLIC, |vm, a| {
        let l = vm.get_instance_field(a[0].as_ref(), "listeners").ok().map(|v| v.as_ref()).unwrap_or(0);
        if l != 0 { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[a.get(1).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "addPropertyChangeListener", "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V", ACC_PUBLIC, |vm, a| {
        let l = vm.get_instance_field(a[0].as_ref(), "listeners").ok().map(|v| v.as_ref()).unwrap_or(0);
        if l != 0 { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[a.get(2).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "removePropertyChangeListener", "(Ljava/beans/PropertyChangeListener;)V", ACC_PUBLIC, |vm, a| {
        let l = vm.get_instance_field(a[0].as_ref(), "listeners").ok().map(|v| v.as_ref()).unwrap_or(0);
        if l != 0 { vm.invoke_virtual(l, "remove(Ljava/lang/Object;)Z", &[a.get(1).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "removePropertyChangeListener", "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V", ACC_PUBLIC, |vm, a| {
        let l = vm.get_instance_field(a[0].as_ref(), "listeners").ok().map(|v| v.as_ref()).unwrap_or(0);
        if l != 0 { vm.invoke_virtual(l, "remove(Ljava/lang/Object;)Z", &[a.get(2).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "firePropertyChange", "(Ljava/beans/PropertyChangeEvent;)V", ACC_PUBLIC, |vm, a| {
        let l = vm.get_instance_field(a[0].as_ref(), "listeners").ok().map(|v| v.as_ref()).unwrap_or(0);
        if l != 0 {
            let n = vm.invoke_virtual(l, "size()I", &[])?.as_int();
            for i in 0..n {
                let li = vm.invoke_virtual(l, "get(I)Ljava/lang/Object;", &[Val::Int(i)])?;
                if li.as_ref() != 0 { vm.invoke_virtual(li.as_ref(), "propertyChange(Ljava/beans/PropertyChangeEvent;)V", &[a[1]])?; }
            }
        }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "firePropertyChange", "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| {
        let src = vm.get_instance_field(a[0].as_ref(), "sourceBean").unwrap_or(Val::Ref(0));
        let ev = vm.alloc_obj("Ljava/beans/PropertyChangeEvent;")?;
        vm.invoke_virtual(ev, "<init>(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", &[src, a[1], a[2], a[3]])?;
        vm.invoke_virtual(a[0].as_ref(), "firePropertyChange(Ljava/beans/PropertyChangeEvent;)V", &[Val::Ref(ev)])?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "firePropertyChange", "(Ljava/lang/String;II)V", ACC_PUBLIC, |vm, a| {
        let o = Val::Int(a[2].as_int()); let n = Val::Int(a[3].as_int());
        let src = vm.get_instance_field(a[0].as_ref(), "sourceBean").unwrap_or(Val::Ref(0));
        let ev = vm.alloc_obj("Ljava/beans/PropertyChangeEvent;")?;
        vm.invoke_virtual(ev, "<init>(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", &[src, a[1], o, n])?;
        vm.invoke_virtual(a[0].as_ref(), "firePropertyChange(Ljava/beans/PropertyChangeEvent;)V", &[Val::Ref(ev)])?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "firePropertyChange", "(Ljava/lang/String;ZZ)V", ACC_PUBLIC, |vm, a| {
        let o = Val::Int(if a[2].as_int()!=0 {1} else {0}); let n = Val::Int(if a[3].as_int()!=0 {1} else {0});
        let src = vm.get_instance_field(a[0].as_ref(), "sourceBean").unwrap_or(Val::Ref(0));
        let ev = vm.alloc_obj("Ljava/beans/PropertyChangeEvent;")?;
        vm.invoke_virtual(ev, "<init>(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", &[src, a[1], o, n])?;
        vm.invoke_virtual(a[0].as_ref(), "firePropertyChange(Ljava/beans/PropertyChangeEvent;)V", &[Val::Ref(ev)])?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "hasListeners", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/beans/PropertyChangeSupport;", "getPropertyChangeListeners", "()[Ljava/beans/PropertyChangeListener;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_array("[Ljava/beans/PropertyChangeListener;", 0, Val::Ref(0))?; Ok(Val::Ref(r)) });
    vm.reg_class("Ljava/io/FilenameFilter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/FilenameFilter;", "accept", "(Ljava/io/File;Ljava/lang/String;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/io/FileFilter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/FileFilter;", "accept", "(Ljava/io/File;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/invoke/MethodHandles;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/invoke/MethodHandles$Lookup;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/invoke/MethodType;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/invoke/MethodHandle;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/invoke/CallSite;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/invoke/MethodHandleInfo;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findStatic", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findGetter", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findSetter", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "unreflect", "(Ljava/lang/reflect/Method;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "unreflectGetter", "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "unreflectSetter", "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "unreflectVarHandle", "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/VarHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findStaticGetter", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findStaticSetter", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findSpecial", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findConstructor", "(Ljava/lang/Class;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findVarHandle", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/VarHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "findStaticVarHandle", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/invoke/VarHandle;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "accessClass", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandles$Lookup;", ACC_PUBLIC, |vm, _a| {
        let o = vm.alloc_obj("Ljava/lang/invoke/MethodHandles$Lookup;")?; Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "in", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandles$Lookup;", ACC_PUBLIC, |vm, _a| {
        let o = vm.alloc_obj("Ljava/lang/invoke/MethodHandles$Lookup;")?; Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/lang/invoke/MethodHandles;", "lookup", "()Ljava/lang/invoke/MethodHandles$Lookup;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let o = vm.alloc_obj("Ljava/lang/invoke/MethodHandles$Lookup;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "lookup", "()Ljava/lang/invoke/MethodHandles$Lookup;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/invoke/MethodHandles$Lookup;", "lookup", "()Ljava/lang/invoke/MethodHandles$Lookup;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_class("Ljava/util/concurrent/ExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Executor;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "shutdown", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_noop);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "isShutdown", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_inst_field("Ljava/util/concurrent/ThreadPoolExecutor;", "shutdownValue", "Z");
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;", ACC_PUBLIC | ACC_ABSTRACT, native_submit);
    vm.reg_class("Ljava/util/concurrent/Callable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Callable;", "call", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/Future;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Future;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/util/concurrent/Future;", "get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/util/concurrent/Future;", "cancel", "(Z)Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_method("Ljava/util/concurrent/Future;", "isDone", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_true);
    vm.reg_class("Ljava/util/concurrent/FutureTask;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Future;", "Ljava/lang/Runnable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/FutureTask;", "callable", "Ljava/util/concurrent/Callable;");
    vm.reg_inst_field("Ljava/util/concurrent/FutureTask;", "state", "I");
    vm.reg_inst_field("Ljava/util/concurrent/FutureTask;", "outcome", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/concurrent/FutureTask;", "runner", "Ljava/lang/Thread;");
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "<init>", "(Ljava/util/concurrent/Callable;)V", ACC_PUBLIC, native_futuretask_init_callable);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "<init>", "(Ljava/lang/Runnable;Ljava/lang/Object;)V", ACC_PUBLIC, native_futuretask_init_runnable);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "run", "()V", ACC_PUBLIC, native_futuretask_run);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "runAndReset", "()Z", ACC_PUBLIC, native_futuretask_run);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_futuretask_get);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "get", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", ACC_PUBLIC, native_futuretask_get);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "cancel", "(Z)Z", ACC_PUBLIC, native_futuretask_cancel);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "isDone", "()Z", ACC_PUBLIC, native_futuretask_is_done);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "isCancelled", "()Z", ACC_PUBLIC, native_futuretask_is_cancelled);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "done", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/TimeUnit;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    for f in ["NANOSECONDS", "MICROSECONDS", "MILLISECONDS", "SECONDS", "MINUTES", "HOURS", "DAYS"] {
        vm.reg_static_field("Ljava/util/concurrent/TimeUnit;", f, "Ljava/util/concurrent/TimeUnit;");
    }
    vm.reg_inst_field("Ljava/util/concurrent/TimeUnit;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/concurrent/TimeUnit;", "nanos", "J");
    vm.reg_inst_field("Ljava/util/concurrent/TimeUnit;", "ordinal", "I");
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "<clinit>", "()V", ACC_STATIC, native_timeunit_clinit);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toMillis", "(J)J", ACC_PUBLIC, native_timeunit_to_millis);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toNanos", "(J)J", ACC_PUBLIC, native_timeunit_to_nanos);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toSeconds", "(J)J", ACC_PUBLIC, native_timeunit_to_seconds);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toMicros", "(J)J", ACC_PUBLIC, native_timeunit_to_micros);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toMinutes", "(J)J", ACC_PUBLIC, native_timeunit_to_minutes);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toHours", "(J)J", ACC_PUBLIC, native_timeunit_to_hours);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toDays", "(J)J", ACC_PUBLIC, native_timeunit_to_days);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "convert", "(JLjava/util/concurrent/TimeUnit;)J", ACC_PUBLIC, native_timeunit_convert);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "name", "()Ljava/lang/String;", ACC_PUBLIC, native_timeunit_name);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_timeunit_name);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "ordinal", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(match vm.get_instance_field(a[0].as_ref(), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 })));
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "compareTo", "(Ljava/lang/Enum;)I", ACC_PUBLIC, |vm, a| {
        let x = match vm.get_instance_field(a[0].as_ref(), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 };
        let y = match vm.get_instance_field(a.get(1).map(|v| v.as_ref()).unwrap_or(0), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 };
        Ok(Val::Int(if x < y { -1 } else if x > y { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, |vm, a| {
        let x = match vm.get_instance_field(a[0].as_ref(), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 };
        let y = match vm.get_instance_field(a.get(1).map(|v| v.as_ref()).unwrap_or(0), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 };
        Ok(Val::Int(if x < y { -1 } else if x > y { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let x = a[0].as_ref(); let y = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        Ok(Val::Int(if x == y { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "hashCode", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(match vm.get_instance_field(a[0].as_ref(), "ordinal") { Ok(Val::Int(n)) => n, _ => 0 })));
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "valueOf", "(Ljava/lang/String;)Ljava/util/concurrent/TimeUnit;", ACC_PUBLIC | ACC_STATIC, native_timeunit_valueof);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "values", "()[Ljava/util/concurrent/TimeUnit;", ACC_PUBLIC | ACC_STATIC, native_timeunit_values);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "sleep", "(J)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/ExecutorCompletionService;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/AbstractExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/AbstractExecutorService;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/AbstractExecutorService;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/AbstractExecutorService;", "submit", "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "submit", "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "submit", "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "invokeAll", "(Ljava/util/Collection;)Ljava/util/List;", ACC_PUBLIC, native_empty_list);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "invokeAny", "(Ljava/util/Collection;)Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "shutdown", "()V", ACC_PUBLIC, native_exec_shutdown);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "shutdownNow", "()Ljava/util/List;", ACC_PUBLIC, native_exec_shutdown_now);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "isShutdown", "()Z", ACC_PUBLIC, native_exec_is_shutdown);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "isTerminated", "()Z", ACC_PUBLIC, native_exec_is_terminated);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "awaitTermination", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_true);
    vm.reg_class("Ljava/util/concurrent/ScheduledExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", Some("Ljava/util/concurrent/ThreadPoolExecutor;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "remove", "(Ljava/lang/Runnable;)Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "purge", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "getCorePoolSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "getMaximumPoolSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    for k in ["(I)V", "(ILjava/util/concurrent/ThreadFactory;)V", "(ILjava/util/concurrent/RejectedExecutionHandler;)V", "(ILjava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V"] {
        vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "<init>", k, ACC_PUBLIC, native_noop);
    }
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "setRemoveOnCancelPolicy", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "getRemoveOnCancelPolicy", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "setExecuteExistingDelayedTasksAfterShutdownPolicy", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "setContinueExistingPeriodicTasksAfterShutdownPolicy", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "getQueue", "()Ljava/util/concurrent/BlockingQueue;", ACC_PUBLIC, native_new_linked_blocking_queue);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "scheduleAtFixedRate", "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "scheduleWithFixedDelay", "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "isShutdown", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "isTerminated", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "isTerminating", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "awaitTermination", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "shutdown", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "schedule", "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_class("Ljava/util/concurrent/ScheduledFuture;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Future;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/Delayed;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Collections;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Collections;", "emptyList", "()Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_empty_list);
    vm.reg_method("Ljava/util/Collections;", "emptySet", "()Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_empty_set);
    vm.reg_method("Ljava/util/Collections;", "emptyMap", "()Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_empty_map);
    vm.reg_method("Ljava/util/Collections;", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_singleton_list);
    vm.reg_method("Ljava/util/Collections;", "singleton", "(Ljava/lang/Object;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_singleton_set);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableSet", "(Ljava/util/Set;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableCollection", "(Ljava/util/Collection;)Ljava/util/Collection;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Ljava/util/Collections;", "sort", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_coll_sort_null);
    vm.reg_method("Ljava/util/Collections;", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", ACC_PUBLIC | ACC_STATIC, native_coll_sort);
    vm.reg_method("Ljava/util/Collections;", "reverse", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_coll_reverse);
    vm.reg_method("Ljava/util/Collections;", "shuffle", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "shuffle", "(Ljava/util/List;Ljava/util/Random;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "addAll", "(Ljava/util/Collection;[Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let col = a[0].as_ref();
        let arr = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let mut added = false;
        if col != 0 && arr != 0 {
            let items: Vec<Val> = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref v) => v.clone(), _ => Vec::new() };
            for it in items { let r = vm.invoke_virtual(col, "add(Ljava/lang/Object;)Z", &[it])?.as_int(); if r != 0 { added = true; } }
        }
        Ok(Val::Int(if added { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/Collections;", "reverseOrder", "()Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "reverseOrder", "(Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "frequency", "(Ljava/util/Collection;Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_coll_frequency);
    vm.reg_method("Ljava/util/Collections;", "max", "(Ljava/util/Collection;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_coll_max);
    vm.reg_method("Ljava/util/Collections;", "min", "(Ljava/util/Collection;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_coll_min);
    vm.reg_method("Ljava/util/Collections;", "disjoint", "(Ljava/util/Collection;Ljava/util/Collection;)Z", ACC_PUBLIC | ACC_STATIC, native_zero);
    vm.reg_class("Ljava/util/concurrent/Executors;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadExecutor", "()Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newFixedThreadPool", "(I)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newCachedThreadPool", "()Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newCachedThreadPool", "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "directExecutor", "()Ljava/util/concurrent/Executor;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newFixedThreadPool", "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadExecutor", "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadScheduledExecutor", "()Ljava/util/concurrent/ScheduledExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_scheduled_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadScheduledExecutor", "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_scheduled_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newScheduledThreadPool", "(I)Ljava/util/concurrent/ScheduledExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_scheduled_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newScheduledThreadPool", "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_scheduled_executor);
    vm.reg_method("Ljava/util/concurrent/ScheduledExecutorService;", "schedule", "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledExecutorService;", "schedule", "(Ljava/util/concurrent/Callable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledExecutorService;", "scheduleAtFixedRate", "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledExecutorService;", "scheduleWithFixedDelay", "(Ljava/lang/Runnable;JJLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledExecutorService;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "submit", "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "shutdownNow", "()Ljava/util/List;", ACC_PUBLIC, native_empty_list);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC);
    for k in ["(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;)V",
              "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;)V",
              "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V"] {
        vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "<init>", k, ACC_PUBLIC, native_noop);
    }
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "remove", "(Ljava/lang/Runnable;)Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "purge", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getCorePoolSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getMaximumPoolSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getQueue", "()Ljava/util/concurrent/BlockingQueue;", ACC_PUBLIC, native_new_linked_blocking_queue);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getCompletedTaskCount", "()J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(0)));
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "submit", "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/FutureTask;", ACC_PUBLIC, native_submit);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "shutdownNow", "()Ljava/util/List;", ACC_PUBLIC, native_exec_shutdown_now);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "shutdown", "()V", ACC_PUBLIC, native_exec_shutdown);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "isShutdown", "()Z", ACC_PUBLIC, native_exec_is_shutdown);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "isTerminated", "()Z", ACC_PUBLIC, native_exec_is_terminated);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "isTerminating", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "allowCoreThreadTimeOut", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "allowsCoreThreadTimeOut", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "prestartAllCoreThreads", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "prestartCoreThread", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getPoolSize", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getActiveCount", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getLargestPoolSize", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getCompletedTaskCount", "()J", ACC_PUBLIC, native_zero_long);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getTaskCount", "()J", ACC_PUBLIC, native_zero_long);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getQueue", "()Ljava/util/concurrent/BlockingQueue;", ACC_PUBLIC, native_new_linked_blocking_queue);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "setCorePoolSize", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "setMaximumPoolSize", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "setKeepAliveTime", "(JLjava/util/concurrent/TimeUnit;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "setRejectedExecutionHandler", "(Ljava/util/concurrent/RejectedExecutionHandler;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "setThreadFactory", "(Ljava/util/concurrent/ThreadFactory;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getRejectedExecutionHandler", "()Ljava/util/concurrent/RejectedExecutionHandler;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "getThreadFactory", "()Ljava/util/concurrent/ThreadFactory;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "finalize", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "awaitTermination", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_true);
    vm.reg_class("Ljava/util/concurrent/ConcurrentMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/ConcurrentNavigableMap;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ConcurrentMap;", "Ljava/util/NavigableMap;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/ConcurrentHashMap$KeySetView;", Some("Ljava/util/HashSet;"), &["Ljava/util/Set;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap$KeySetView;", "getMap", "()Ljava/util/concurrent/ConcurrentHashMap;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "backing").unwrap_or(Val::Ref(0))));
    vm.reg_class("Ljava/util/concurrent/ConcurrentHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;", "Ljava/util/concurrent/ConcurrentMap;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "newKeySet", "()Ljava/util/concurrent/ConcurrentHashMap$KeySetView;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let m = vm.alloc_obj("Ljava/util/concurrent/ConcurrentHashMap;")?;
        vm.invoke_virtual(m, "<init>()V", &[])?;
        let set = vm.alloc_obj("Ljava/util/concurrent/ConcurrentHashMap$KeySetView;")?;
        vm.invoke_virtual(set, "<init>()V", &[])?;
        vm.set_instance_field(set, "backing", Val::Ref(m))?;
        Ok(Val::Ref(set))
    });
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "newKeySet", "(I)Ljava/util/concurrent/ConcurrentHashMap$KeySetView;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let m = vm.alloc_obj("Ljava/util/concurrent/ConcurrentHashMap;")?;
        vm.invoke_virtual(m, "<init>(I)V", &[a[0]])?;
        let set = vm.alloc_obj("Ljava/util/concurrent/ConcurrentHashMap$KeySetView;")?;
        vm.invoke_virtual(set, "<init>()V", &[])?;
        vm.set_instance_field(set, "backing", Val::Ref(m))?;
        Ok(Val::Ref(set))
    });
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, crate::javautil::native_map_key_set_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "values", "()Ljava/util/Collection;", ACC_PUBLIC, crate::javautil::native_map_values_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, crate::javautil::native_map_entry_set_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_put_if_absent_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "<init>", "(IFI)V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, crate::javautil::native_map_init_map_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "remove", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_remove_kv);
    vm.reg_class("Ljava/util/concurrent/ConcurrentSkipListMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/concurrent/ConcurrentNavigableMap;", "Ljava/util/concurrent/ConcurrentMap;", "Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListMap;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListMap;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, crate::javautil::native_map_init_map_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListMap;", "firstKey", "()Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_first_key);
    vm.reg_method("Ljava/util/concurrent/ConcurrentSkipListMap;", "lastKey", "()Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_last_key);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "<init>", "(I)V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "size", "()I", ACC_PUBLIC, crate::javautil::native_map_size_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "isEmpty", "()Z", ACC_PUBLIC, crate::javautil::native_map_is_empty_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_put_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_get_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "containsKey", "(Ljava/lang/Object;)Z", ACC_PUBLIC, crate::javautil::native_map_contains_key_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, crate::javautil::native_map_remove_pub);
    vm.reg_method("Ljava/util/concurrent/ConcurrentHashMap;", "clear", "()V", ACC_PUBLIC, crate::javautil::native_map_clear_pub);
    vm.reg_class("Ljava/util/concurrent/CopyOnWriteArrayList;", Some("Ljava/util/ArrayList;"), &["Ljava/util/List;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "add", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_al_add_at);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "addIfAbsent", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let v = a.get(1).copied().unwrap_or(Val::Ref(0));
        if vm.invoke_virtual(r, "contains(Ljava/lang/Object;)Z", &[v])?.as_int() != 0 { return Ok(Val::Int(0)); }
        vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[v])
    });
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_contains);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "indexOf", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_al_index_of);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "lastIndexOf", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_al_last_index_of);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_al_set);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "remove", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_remove_at);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_class("Ljava/util/concurrent/CopyOnWriteArraySet;", Some("Ljava/util/HashSet;"), &["Ljava/util/Set;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/CopyOnWriteArraySet;", "map", "Ljava/util/HashMap;");
    vm.reg_inst_field("Ljava/util/concurrent/CopyOnWriteArraySet;", "backing", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArraySet;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_set_init_pub);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArraySet;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, crate::javautil::native_set_init_pub);
    vm.reg_class("Ljava/util/concurrent/ThreadFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/ThreadFactory;", "newThread", "(Ljava/lang/Runnable;)Ljava/lang/Thread;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/RejectedExecutionException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/CancellationException;", Some("Ljava/lang/IllegalStateException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/ExecutionException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/TimeoutException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/Semaphore;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/Semaphore;", "permits", "I");
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "<init>", "(I)V", ACC_PUBLIC, native_sem_init);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "<init>", "(IZ)V", ACC_PUBLIC, native_sem_init);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "tryAcquire", "()Z", ACC_PUBLIC, native_sem_try);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "tryAcquire", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_sem_try);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "tryAcquire", "(I)Z", ACC_PUBLIC, native_sem_try_n);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "acquire", "()V", ACC_PUBLIC, native_sem_acquire);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "acquire", "(I)V", ACC_PUBLIC, native_sem_acquire_n);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "release", "()V", ACC_PUBLIC, native_sem_release);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "release", "(I)V", ACC_PUBLIC, native_sem_release_n);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "availablePermits", "()I", ACC_PUBLIC, native_sem_available);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "drainPermits", "()I", ACC_PUBLIC, native_sem_drain);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "isFair", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "hasQueuedThreads", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/Semaphore;", "getQueueLength", "()I", ACC_PUBLIC, native_zero);

    vm.reg_class("Ljava/util/concurrent/CyclicBarrier;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "<init>", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "<init>", "(ILjava/lang/Runnable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "await", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "await", "(JLjava/util/concurrent/TimeUnit;)I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "reset", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "getParties", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "getNumberWaiting", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/concurrent/CyclicBarrier;", "isBroken", "()Z", ACC_PUBLIC, native_false2);

    vm.reg_class("Ljava/util/concurrent/CountDownLatch;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/CountDownLatch;", "sync", "I");
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "<init>", "(I)V", ACC_PUBLIC, native_latch_init);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "countDown", "()V", ACC_PUBLIC, native_latch_countdown);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "await", "()V", ACC_PUBLIC, native_latch_await);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "await", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_latch_await_timeout);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "getCount", "()J", ACC_PUBLIC, native_latch_getcount);
    vm.reg_class("Ljava/util/concurrent/BlockingQueue;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/BlockingDeque;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/BlockingQueue;", "Ljava/util/Deque;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/LinkedBlockingDeque;", Some("Ljava/util/AbstractList;"), &["Ljava/util/Deque;", "Ljava/util/concurrent/BlockingQueue;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "offer", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "take", "()Ljava/lang/Object;", ACC_PUBLIC, native_queue_take);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "put", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_al_add_void);
    vm.reg_class("Ljava/util/concurrent/locks/Lock;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/locks/ReentrantLock;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/locks/Lock;", "Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "<init>", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "lock", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "unlock", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "tryLock", "()Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "isHeldByCurrentThread", "()Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "getHoldCount", "()I", ACC_PUBLIC, native_zero);
    vm.reg_class("Ljava/util/concurrent/locks/Condition;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantLock;", "newCondition", "()Ljava/util/concurrent/locks/Condition;", ACC_PUBLIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/concurrent/locks/Condition;")?;
        let _ = vm.set_instance_field(o, "signaled", Val::Int(0));
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/concurrent/locks/Condition;", "await", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_cond_await);
    vm.reg_method("Ljava/util/concurrent/locks/Condition;", "awaitNanos", "(J)J", ACC_PUBLIC | ACC_ABSTRACT, native_cond_await_nanos);
    vm.reg_method("Ljava/util/concurrent/locks/Condition;", "await", "(JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_cond_await_unit);
    vm.reg_method("Ljava/util/concurrent/locks/Condition;", "signal", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_cond_signal);
    vm.reg_method("Ljava/util/concurrent/locks/Condition;", "signalAll", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_cond_signal);
    // Object.wait/notify: park point that lets queued background coroutines run.
    vm.reg_method("Ljava/lang/Object;", "wait", "()V", ACC_PUBLIC | ACC_FINAL, native_object_wait);
    vm.reg_method("Ljava/lang/Object;", "wait", "(J)V", ACC_PUBLIC | ACC_FINAL, native_object_wait);
    vm.reg_method("Ljava/lang/Object;", "wait", "(JI)V", ACC_PUBLIC | ACC_FINAL, native_object_wait);
    vm.reg_method("Ljava/lang/Object;", "notify", "()V", ACC_PUBLIC | ACC_FINAL, native_noop);
    vm.reg_method("Ljava/lang/Object;", "notifyAll", "()V", ACC_PUBLIC | ACC_FINAL, native_noop);
    vm.reg_class("Ljava/util/concurrent/locks/LockSupport;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "park", "()V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "park", "(Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "parkNanos", "(J)V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "parkNanos", "(Ljava/lang/Object;J)V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "parkUntil", "(J)V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "parkUntil", "(Ljava/lang/Object;J)V", ACC_PUBLIC | ACC_STATIC, native_locksupport_park);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "unpark", "(Ljava/lang/Thread;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "getBlocker", "(Ljava/lang/Thread;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, jv_null_ref);
    vm.reg_method("Ljava/util/concurrent/locks/LockSupport;", "setCurrentBlocker", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "newUpdater", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", ACC_PUBLIC | ACC_STATIC, native_updater_new2);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "field", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "get", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_updater_get_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "set", "(Ljava/lang/Object;J)V", ACC_PUBLIC, native_updater_set_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "lazySet", "(Ljava/lang/Object;J)V", ACC_PUBLIC, native_updater_set_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "compareAndSet", "(Ljava/lang/Object;JJ)Z", ACC_PUBLIC, native_updater_cas_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "getAndSet", "(Ljava/lang/Object;J)J", ACC_PUBLIC, native_updater_get_set_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "incrementAndGet", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_updater_inc_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "getAndIncrement", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_updater_get_inc_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "decrementAndGet", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_updater_dec_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "getAndDecrement", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_updater_get_inc_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "addAndGet", "(Ljava/lang/Object;J)J", ACC_PUBLIC, native_updater_add_long);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;", "getAndAdd", "(Ljava/lang/Object;J)J", ACC_PUBLIC, native_updater_get_add_long);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "newUpdater", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", ACC_PUBLIC | ACC_STATIC, native_updater_new_int);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "field", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "get", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_updater_get_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "set", "(Ljava/lang/Object;I)V", ACC_PUBLIC, native_updater_set_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "lazySet", "(Ljava/lang/Object;I)V", ACC_PUBLIC, native_updater_set_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "compareAndSet", "(Ljava/lang/Object;II)Z", ACC_PUBLIC, native_updater_cas_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "getAndSet", "(Ljava/lang/Object;I)I", ACC_PUBLIC, native_updater_get_set_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "incrementAndGet", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_updater_inc_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "getAndIncrement", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_updater_get_inc_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "decrementAndGet", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_updater_dec_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "getAndDecrement", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_updater_get_inc_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "addAndGet", "(Ljava/lang/Object;I)I", ACC_PUBLIC, native_updater_add_int);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", "getAndAdd", "(Ljava/lang/Object;I)I", ACC_PUBLIC, native_updater_get_add_int);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicReferenceArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "array", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "len", "I");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "<init>", "(I)V", ACC_PUBLIC, native_ara_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "length", "()I", ACC_PUBLIC, native_ara_len);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_ara_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "set", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_ara_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "lazySet", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_ara_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "getAndSet", "(ILjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_ara_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceArray;", "compareAndSet", "(ILjava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_ara_cas);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicLongArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicLongArray;", "array", "[J");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "<init>", "(I)V", ACC_PUBLIC, native_ala_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "<init>", "([J)V", ACC_PUBLIC, native_ala_init_arr);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "length", "()I", ACC_PUBLIC, native_ala_len);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "get", "(I)J", ACC_PUBLIC, native_ala_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "set", "(IJ)V", ACC_PUBLIC, native_ala_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "lazySet", "(IJ)V", ACC_PUBLIC, native_ala_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "getAndSet", "(IJ)J", ACC_PUBLIC, native_ala_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "compareAndSet", "(IJJ)Z", ACC_PUBLIC, native_ala_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "incrementAndGet", "(I)J", ACC_PUBLIC, native_ala_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "getAndIncrement", "(I)J", ACC_PUBLIC, native_ala_get_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "decrementAndGet", "(I)J", ACC_PUBLIC, native_ala_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "getAndAdd", "(IJ)J", ACC_PUBLIC, native_ala_get_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "addAndGet", "(IJ)J", ACC_PUBLIC, native_ala_add_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_ala_to_string);

    vm.reg_class("Ljava/util/concurrent/atomic/AtomicIntegerArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "array", "[I");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "<init>", "(I)V", ACC_PUBLIC, native_aia_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "<init>", "([I)V", ACC_PUBLIC, native_aia_init_arr);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "length", "()I", ACC_PUBLIC, native_aia_len);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "get", "(I)I", ACC_PUBLIC, native_aia_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "set", "(II)V", ACC_PUBLIC, native_aia_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "lazySet", "(II)V", ACC_PUBLIC, native_aia_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "getAndSet", "(II)I", ACC_PUBLIC, native_aia_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "compareAndSet", "(III)Z", ACC_PUBLIC, native_aia_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "incrementAndGet", "(I)I", ACC_PUBLIC, native_aia_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "getAndIncrement", "(I)I", ACC_PUBLIC, native_aia_get_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "decrementAndGet", "(I)I", ACC_PUBLIC, native_aia_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "getAndAdd", "(II)I", ACC_PUBLIC, native_aia_get_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "addAndGet", "(II)I", ACC_PUBLIC, native_aia_add_get);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicMarkableReference;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicMarkableReference;", "<init>", "(Ljava/lang/Object;Z)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/lang/IllegalAccessError;", Some("Ljava/lang/IncompatibleClassChangeError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/AbstractMethodError;", Some("Ljava/lang/IncompatibleClassChangeError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/InterruptedException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/NumberFormatException;", Some("Ljava/lang/IllegalArgumentException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/NoSuchFieldException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/ClassNotFoundException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/Package;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/ClassValue;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/lang/ClassValue;", "cache", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/lang/ClassValue;", "<init>", "()V", ACC_PUBLIC, native_classvalue_init);
    vm.reg_method("Ljava/lang/ClassValue;", "computeValue", "(Ljava/lang/Class;)Ljava/lang/Object;", ACC_PROTECTED, jv_null_ref);
    vm.reg_method("Ljava/lang/ClassValue;", "get", "(Ljava/lang/Class;)Ljava/lang/Object;", ACC_PUBLIC, native_classvalue_get);
    vm.reg_method("Ljava/lang/ClassValue;", "set", "(Ljava/lang/Class;Ljava/lang/Object;)V", ACC_PUBLIC, native_classvalue_set);
    vm.reg_method("Ljava/lang/ClassValue;", "remove", "(Ljava/lang/Class;)V", ACC_PUBLIC, native_classvalue_remove);
    vm.reg_class("Ljava/lang/invoke/MethodHandle;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/invoke/MethodType;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/ArrayList;", "add", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_al_add_at);
    vm.reg_method("Ljava/util/ArrayList;", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_al_set);
    vm.reg_method("Ljava/util/ArrayList;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
    vm.reg_method("Ljava/util/ArrayList;", "addAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_add_all);
    vm.reg_method("Ljava/util/ArrayList;", "addAll", "(ILjava/util/Collection;)Z", ACC_PUBLIC, native_al_add_all_at);
    vm.reg_method("Ljava/util/ArrayList;", "containsAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_contains_all);
    vm.reg_method("Ljava/util/ArrayList;", "listIterator", "()Ljava/util/ListIterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/ArrayList;", "listIterator", "(I)Ljava/util/ListIterator;", ACC_PUBLIC, native_al_list_iterator_at);
    vm.reg_method("Ljava/util/List;", "listIterator", "(I)Ljava/util/ListIterator;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/List;", "listIterator", "()Ljava/util/ListIterator;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/ArrayList;", "subList", "(II)Ljava/util/List;", ACC_PUBLIC, native_al_sub_list);
    // ArrayList$SubList: a live view over a range of the parent list (real Java semantics).
    vm.reg_class("Ljava/util/ArrayList$SubList;", Some("Ljava/util/AbstractList;"), &["Ljava/util/List;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/ArrayList$SubList;", "parent", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/ArrayList$SubList;", "offset", "I");
    vm.reg_inst_field("Ljava/util/ArrayList$SubList;", "size", "I");
    vm.reg_method("Ljava/util/ArrayList$SubList;", "size", "()I", ACC_PUBLIC, native_sub_size);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "isEmpty", "()Z", ACC_PUBLIC, native_sub_is_empty);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_sub_get);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_sub_set);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_sub_add);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "add", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_sub_add_at);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "remove", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_sub_remove_at);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "clear", "()V", ACC_PUBLIC, native_sub_clear);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_sub_contains);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "indexOf", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_sub_index_of);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_sub_iterator);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "subList", "(II)Ljava/util/List;", ACC_PUBLIC, native_sub_sub_list);
    vm.reg_method("Ljava/util/ArrayList$SubList;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_sub_to_array);
    vm.reg_method("Ljava/util/ArrayList;", "sort", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_al_sort);
    vm.reg_method("Ljava/util/ArrayList;", "ensureCapacity", "(I)V", ACC_PUBLIC, native_al_ensure_capacity);
    vm.reg_method("Ljava/util/ArrayList;", "trimToSize", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/ArrayList;", "removeRange", "(II)V", ACC_PUBLIC, native_al_remove_range);
    vm.reg_method("Ljava/util/ArrayList;", "removeAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_remove_all);
    vm.reg_method("Ljava/util/ArrayList;", "retainAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_retain_all);
    vm.reg_method("Ljava/util/ArrayList;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_abstract_list_equals);
    vm.reg_method("Ljava/util/ArrayList;", "hashCode", "()I", ACC_PUBLIC, native_al_hash);
    vm.reg_method("Ljava/util/ArrayList;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_al_tostring);
    // abstract/interface view of ArrayList methods for static type List calls is virtual dispatch; add interface defs above.
    // java.util.Arrays.asList(Object[])
    vm.reg_class("Ljava/util/Arrays;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Arrays;", "asList", "([Ljava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_arrays_as_list);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_of);

    // java.util.ArrayList$Itr (iterator)
    // The native iterator implements the full ListIterator surface (listIterator()
    // returns it), so declare both interfaces for checkcast success.
    vm.reg_class("Ljava/util/ArrayList$Itr;", Some("Ljava/lang/Object;"), &["Ljava/util/Iterator;", "Ljava/util/ListIterator;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "list", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "index", "I");
    vm.reg_method("Ljava/util/ArrayList$Itr;", "<init>", "(Ljava/util/ArrayList;)V", ACC_PUBLIC, native_it_new);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "hasNext", "()Z", ACC_PUBLIC, native_it_has_next);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "next", "()Ljava/lang/Object;", ACC_PUBLIC, native_it_next);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "remove", "()V", ACC_PUBLIC, native_it_remove);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "set", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_it_set);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "add", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_it_add);
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "lastRet", "I");
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "reverse", "I");
    vm.reg_method("Ljava/util/ArrayList$Itr;", "hasPrevious", "()Z", ACC_PUBLIC, native_it_has_previous);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "previous", "()Ljava/lang/Object;", ACC_PUBLIC, native_it_previous);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "nextIndex", "()I", ACC_PUBLIC, native_it_next_index);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "previousIndex", "()I", ACC_PUBLIC, native_it_previous_index);

    vm.reg_method("Ljava/lang/Object;", "hashCode", "()I", ACC_PUBLIC, native_object_hash_code);
    vm.reg_method("Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", ACC_PROTECTED, native_object_clone);
    vm.reg_method("Ljava/lang/Object;", "getClass", "()Ljava/lang/Class;", ACC_PUBLIC | ACC_FINAL, native_object_get_class);
    vm.reg_method("Ljava/lang/Object;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_object_equals);
    vm.reg_method("Ljava/lang/Object;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_object_to_string);
    init_boxed_constants(vm);
    init_collection_constants(vm);
    // System.out / System.err are real PrintStream instances at startup.
    if vm.get_static_field("Ljava/lang/System;", "out").map(|v| v.as_ref() == 0).unwrap_or(false) {
        if let Ok(ps) = vm.alloc_obj("Ljava/io/PrintStream;") { let _ = vm.set_static_field("Ljava/lang/System;", "out", Val::Ref(ps)); }
        if let Ok(ps2) = vm.alloc_obj("Ljava/io/PrintStream;") { let _ = vm.set_static_field("Ljava/lang/System;", "err", Val::Ref(ps2)); }
    }
}

pub fn call_native(vm: &mut Vm, id: u32, args: &[Val]) -> Result<Val, VmError> {
    let f: NativeFn = match vm.native_funcs.get(id as usize) {
        Some(f) => *f,
        None => return Err(VmError::Fatal(alloc::format!("bad native id {}", id))),
    };
    // Host native entry points (e.g. nativePumpPlatformLooper, nativePumpBackgroundTasks) may
    // enter libflutter/Dart, which synchronises with its own threads; release the VM gate around
    // the call so those threads' JNI callbacks can run.
    let gate_depth = crate::jni::vm_gate_suspend();
    let r = f(vm, args);
    crate::jni::vm_gate_resume(gate_depth);
    r
}

fn native_display_width(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.host.display_width())) }
fn native_display_height(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.host.display_height())) }
fn native_display_density(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.host.display_density_dpi())) }
fn arg_bytes(vm: &Vm, v: Val) -> Vec<u8> {
    match vm.obj(v.as_ref()) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.iter().map(|x| x.as_int() as u8).collect(), _ => Vec::new() },
        Err(_) => Vec::new(),
    }
}
fn alloc_int_array(vm: &mut Vm, vals: &[i32]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[I", vals.len(), Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, v) in vals.iter().enumerate() { a[i] = Val::Int(*v); }
    }
    Ok(arr)
}
fn native_bitmap_decode_png(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args: (byte[] data, int sampleSize, boolean justBounds, Options opts)
    // Returns Bitmap? and fills opts.outWidth/outHeight (and outMimeType).
    let data = arg_bytes(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    let sample = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(1) as u32;
    let just = args.get(2).map(|v| v.as_int()).unwrap_or(0) != 0;
    let opts = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    if data.len() < 8 { return Ok(Val::Ref(0)); }
    let (w, h) = match crate::png::dimensions(&data) { Some(d) => d, None => return Ok(Val::Ref(0)) };
    let img = crate::png::decode(&data);
    let (dw, dh) = match &img {
        Some(i) => (((i.width + sample - 1) / sample).max(1), ((i.height + sample - 1) / sample).max(1)),
        None => (w, h),
    };
    if opts != 0 {
        let _ = vm.set_instance_field(opts, "outWidth", Val::Int(dw as i32));
        let _ = vm.set_instance_field(opts, "outHeight", Val::Int(dh as i32));
        let mime = vm.alloc_string("image/png");
        let _ = vm.set_instance_field(opts, "outMimeType", Val::Ref(mime));
    }
    if just { return Ok(Val::Ref(0)); }
    let img = match img { Some(i) => i, None => return Ok(Val::Ref(0)) };
    let n = (dw as usize) * (dh as usize);
    let arr = vm.alloc_array("[I", n, Val::Int(0))?;
    {
        let mut px = alloc::vec::Vec::with_capacity(n);
        for y in 0..dh {
            let sy = (y * sample).min(img.height - 1) as usize;
            for x in 0..dw {
                let sx = (x * sample).min(img.width - 1) as usize;
                px.push(img.pixels[sy * img.width as usize + sx] as i32);
            }
        }
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
            for (i, v) in px.iter().enumerate() { a[i] = Val::Int(*v); }
        }
    }
    let bm = vm.alloc_obj("Landroid/graphics/Bitmap;")?;
    let _ = vm.set_instance_field(bm, "pixels", Val::Ref(arr));
    let _ = vm.set_instance_field(bm, "widthValue", Val::Int(dw as i32));
    let _ = vm.set_instance_field(bm, "heightValue", Val::Int(dh as i32));
    // configValue: try to resolve Bitmap$Config.ARGB_8888 when available.
    if let Ok(Val::Ref(cfg)) = vm.get_static_field("Landroid/graphics/Bitmap$Config;", "ARGB_8888") {
        if cfg != 0 { let _ = vm.set_instance_field(bm, "configValue", Val::Ref(cfg)); }
    }
    Ok(Val::Ref(bm))
}
fn native_bitmap_compress_png(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // (IntArray pixels, int width, int height) -> byte[] PNG
    let arr = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let w = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    let h = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    let px: Vec<u32> = match vm.obj(arr) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.iter().map(|v| v.as_int() as u32).collect(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    let png = crate::png::encode_rgba(w, h, &px);
    let out = vm.alloc_array("[B", png.len(), Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data {
        for (i, x) in png.iter().enumerate() { a[i] = Val::Int(*x as i8 as i32); }
    }
    Ok(Val::Ref(out))
}

fn native_bitmap_decode_png_old(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let data = arg_bytes(vm, args.get(0).copied().unwrap_or(Val::Ref(0)));
    let sample = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(1) as u32;
    let just = args.get(2).map(|v| v.as_int()).unwrap_or(0) != 0;
    if data.len() < 8 { return Ok(Val::Ref(0)); }
    let (w, h) = match crate::png::dimensions(&data) {
        Some(d) => d,
        None => {
            // Not a PNG: return null; caller keeps existing placeholder behavior.
            return Ok(Val::Ref(0));
        }
    };
    if just {
        let arr = alloc_int_array(vm, &[w as i32, h as i32])?;
        return Ok(Val::Ref(arr));
    }
    let img = match crate::png::decode(&data) {
        Some(i) => i,
        None => return Ok(Val::Ref(0)),
    };
    let ow = ((img.width + sample - 1) / sample).max(1);
    let oh = ((img.height + sample - 1) / sample).max(1);
    let mut out: Vec<i32> = Vec::with_capacity(2 + (ow as usize) * (oh as usize));
    out.push(ow as i32);
    out.push(oh as i32);
    for y in 0..oh {
        let sy = (y * sample).min(img.height - 1) as usize;
        for x in 0..ow {
            let sx = (x * sample).min(img.width - 1) as usize;
            out.push(img.pixels[sy * img.width as usize + sx] as i32);
        }
    }
    let arr = alloc_int_array(vm, &out)?;
    Ok(Val::Ref(arr))
}
fn native_bitmap_scale(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args: (this/Companion, int[] pixels, int w, int h, int dw, int dh)
    let base = if args.len() >= 6 { 1 } else { 0 };
    let arr = args.get(base).map(|v| v.as_ref()).unwrap_or(0);
    let w = args.get(base + 1).map(|v| v.as_int()).unwrap_or(0).max(1);
    let h = args.get(base + 2).map(|v| v.as_int()).unwrap_or(0).max(1);
    let dw = args.get(base + 3).map(|v| v.as_int()).unwrap_or(0).max(1);
    let dh = args.get(base + 4).map(|v| v.as_int()).unwrap_or(0).max(1);
    let src: Vec<i32> = match vm.obj(arr) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    let out = vm.alloc_array("[I", (dw as usize) * (dh as usize), Val::Int(0))?;
    {
        let mut px: Vec<i32> = Vec::with_capacity((dw as usize) * (dh as usize));
        for y in 0..dh {
            let sy = ((y as i64 * h as i64) / dh as i64).min(h as i64 - 1) as usize;
            for x in 0..dw {
                let sx = ((x as i64 * w as i64) / dw as i64).min(w as i64 - 1) as usize;
                px.push(src.get(sy * w as usize + sx).copied().unwrap_or(0));
            }
        }
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data {
            for (i, v) in px.iter().enumerate() { a[i] = Val::Int(*v); }
        }
    }
    Ok(Val::Ref(out))
}
fn native_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn sem_permits(vm: &mut Vm, r: u32) -> i32 { match vm.get_instance_field(r, "permits") { Ok(Val::Int(n)) => n, _ => 0 } }
fn native_sem_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let _ = vm.set_instance_field(args[0].as_ref(), "permits", Val::Int(p));
    Ok(Val::Int(0))
}
fn native_sem_try(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = sem_permits(vm, r);
    if n > 0 { let _ = vm.set_instance_field(r, "permits", Val::Int(n - 1)); Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_sem_try_n(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let want = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(0);
    let n = sem_permits(vm, r);
    if n >= want { let _ = vm.set_instance_field(r, "permits", Val::Int(n - want)); Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_sem_acquire(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    for _ in 0..8 {
        let n = sem_permits(vm, r);
        if n > 0 { let _ = vm.set_instance_field(r, "permits", Val::Int(n - 1)); return Ok(Val::Int(0)); }
        let pumped = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        if pumped == 0 { break; }
    }
    let n = sem_permits(vm, r);
    if n > 0 { let _ = vm.set_instance_field(r, "permits", Val::Int(n - 1)); }
    Ok(Val::Int(0))
}
fn native_sem_acquire_n(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let want = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(0);
    let n = sem_permits(vm, r);
    let left = (n - want).max(0);
    let _ = vm.set_instance_field(r, "permits", Val::Int(left));
    Ok(Val::Int(0))
}
fn native_sem_release(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let n = sem_permits(vm, r);
    let _ = vm.set_instance_field(r, "permits", Val::Int(n + 1));
    Ok(Val::Int(0))
}
fn native_sem_release_n(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(0); let n = sem_permits(vm, r);
    let _ = vm.set_instance_field(r, "permits", Val::Int(n + k));
    Ok(Val::Int(0))
}
fn native_sem_available(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(sem_permits(vm, args[0].as_ref()))) }
fn native_sem_drain(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let n = sem_permits(vm, r);
    let _ = vm.set_instance_field(r, "permits", Val::Int(0));
    Ok(Val::Int(n))
}
fn native_latch_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let count = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let _ = vm.set_instance_field(args[0].as_ref(), "sync", Val::Int(count));
    Ok(Val::Int(0))
}
fn latch_count(vm: &mut Vm, r: u32) -> i32 {
    match vm.get_instance_field(r, "sync") { Ok(Val::Int(n)) => n, _ => 0 }
}
fn native_latch_countdown(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = latch_count(vm, r);
    if n > 0 { let _ = vm.set_instance_field(r, "sync", Val::Int(n - 1)); }
    Ok(Val::Int(0))
}
fn native_latch_getcount(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = latch_count(vm, r);
    Ok(Val::Long(n as i64))
}
fn native_latch_await(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    // Single-threaded VM: pump queued work while waiting for the count to reach 0.
    for _ in 0..8 {
        if latch_count(vm, r) <= 0 { break; }
        let n = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        if n == 0 { break; }
    }
    Ok(Val::Int(0))
}
fn native_latch_await_timeout(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    for _ in 0..8 {
        if latch_count(vm, r) <= 0 { break; }
        let n = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        if n == 0 { break; }
    }
    Ok(Val::Int(if latch_count(vm, r) <= 0 { 1 } else { 0 }))
}
fn native_cond_await(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // Single-threaded VM: use the await point to run queued background tasks
    // (the notification the caller is waiting for comes from one of them).
    for _ in 0..8 {
        let n = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        if n == 0 { break; }
    }
    idle_wait_check(vm)?;
    Ok(Val::Int(0))
}
fn idle_wait_check(vm: &mut Vm) -> Result<(), VmError> {
    if vm.idle_wait_budget > 0 {
        vm.idle_wait_budget -= 1;
        if vm.idle_wait_budget == 0 {
            return Err(VmError::Fatal(String::from("idle coordinator loop aborted")));
        }
    }
    Ok(())
}
fn native_cond_await_nanos(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let _ = native_cond_await(vm, args)?;
    Ok(Val::Long(0))
}
fn native_cond_await_unit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let signaled = vm.get_instance_field(r, "signaled").map(|v| v.as_int() != 0).unwrap_or(false);
    native_cond_await(vm, args)?;
    Ok(Val::Int(if signaled { 1 } else { 0 }))
}
fn native_cond_signal(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let _ = vm.set_instance_field(args[0].as_ref(), "signaled", Val::Int(1));
    Ok(Val::Int(0))
}
fn native_object_wait(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    for _ in 0..8 {
        let n = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        if n == 0 { break; }
    }
    idle_wait_check(vm)?;
    Ok(Val::Int(0))
}
/// LockSupport.park/parkNanos/parkUntil: on a real JVM the calling thread would
/// block while other threads make progress. The VM is single-threaded, so use
/// the park point to drain queued background coroutine tasks (the ones that
/// would complete the deferred/condition the caller is waiting for).
fn native_locksupport_park(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let mut total = 0usize;
    for _ in 0..8 {
        let n = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        total += n;
        if n == 0 { break; }
    }
    let _ = total;
    idle_wait_check(vm)?;
    Ok(Val::Int(0))
}
/// Populate java.util.Collections EMPTY_LIST/EMPTY_SET/EMPTY_MAP and common
/// static constants.
pub fn init_collection_constants(vm: &mut Vm) {
    let el = vm.alloc_obj("Ljava/util/ArrayList;").unwrap_or(0);
    let _ = vm.invoke_virtual(el, "<init>()V", &[]);
    let es = vm.alloc_obj("Ljava/util/HashSet;").unwrap_or(0);
    let _ = vm.invoke_virtual(es, "<init>()V", &[]);
    let em = vm.alloc_obj("Ljava/util/HashMap;").unwrap_or(0);
    let _ = vm.invoke_virtual(em, "<init>()V", &[]);
    vm.reg_static_field("Ljava/util/Collections;", "EMPTY_LIST", "Ljava/util/List;");
    vm.reg_static_field("Ljava/util/Collections;", "EMPTY_SET", "Ljava/util/Set;");
    vm.reg_static_field("Ljava/util/Collections;", "EMPTY_MAP", "Ljava/util/Map;");
    let _ = vm.set_static_field("Ljava/util/Collections;", "EMPTY_LIST", Val::Ref(el));
    let _ = vm.set_static_field("Ljava/util/Collections;", "EMPTY_SET", Val::Ref(es));
    let _ = vm.set_static_field("Ljava/util/Collections;", "EMPTY_MAP", Val::Ref(em));
    // java.util.Locale constants
    for (f, tag) in [("ROOT", ""), ("US", "en_US"), ("UK", "en_GB"), ("ENGLISH", "en"), ("FRENCH", "fr"), ("GERMAN", "de"), ("CHINESE", "zh"), ("JAPANESE", "ja"), ("KOREAN", "ko"), ("ITALIAN", "it"), ("SPANISH", "es"), ("RUSSIAN", "ru"), ("PORTUGUESE", "pt"), ("SIMPLIFIED_CHINESE", "zh_CN"), ("TRADITIONAL_CHINESE", "zh_TW"), ("FRANCE", "fr_FR"), ("GERMANY", "de_DE"), ("ITALY", "it_IT"), ("JAPAN", "ja_JP"), ("KOREA", "ko_KR"), ("CHINA", "zh_CN"), ("TAIWAN", "zh_TW"), ("CANADA", "en_CA"), ("CANADA_FRENCH", "fr_CA"), ("PRC", "zh_CN")] {
        let r = vm.alloc_obj("Ljava/util/Locale;").unwrap_or(0);
        let sr = vm.alloc_string(tag);
        let _ = vm.set_instance_field(r, "tag", Val::Ref(sr));
        vm.reg_static_field("Ljava/util/Locale;", f, "Ljava/util/Locale;");
        let _ = vm.set_static_field("Ljava/util/Locale;", f, Val::Ref(r));
    }
    // java.math.BigDecimal/BigInteger common constants
    let zero_i = vm.alloc_obj("Ljava/math/BigInteger;").unwrap_or(0);
    let _ = vm.set_instance_field(zero_i, "value", Val::Long(0));
    let one_i = vm.alloc_obj("Ljava/math/BigInteger;").unwrap_or(0);
    let _ = vm.set_instance_field(one_i, "value", Val::Long(1));
    vm.reg_static_field("Ljava/math/BigInteger;", "ZERO", "Ljava/math/BigInteger;");
    vm.reg_static_field("Ljava/math/BigInteger;", "ONE", "Ljava/math/BigInteger;");
    let _ = vm.set_static_field("Ljava/math/BigInteger;", "ZERO", Val::Ref(zero_i));
    let _ = vm.set_static_field("Ljava/math/BigInteger;", "ONE", Val::Ref(one_i));
    // android.os.Build constants used for version checks
    vm.reg_static_field("Landroid/os/Build;", "MANUFACTURER", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "MODEL", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "BRAND", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "DEVICE", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "PRODUCT", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "FINGERPRINT", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "HARDWARE", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "ID", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "TAGS", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "TYPE", "Ljava/lang/String;");
    vm.reg_static_field("Landroid/os/Build;", "DISPLAY", "Ljava/lang/String;");
    for (f, v) in [("MANUFACTURER", "easyos"), ("MODEL", "Andrulator"), ("BRAND", "easyos"), ("DEVICE", "easyos"), ("PRODUCT", "easyos"), ("FINGERPRINT", "easyos/andrulator/easyos:15/AP3A/1:user/release-keys"), ("HARDWARE", "easyos"), ("ID", "AP3A.240905.015"), ("TAGS", "release-keys"), ("TYPE", "user"), ("DISPLAY", "AP3A.240905.015"), ("BOARD", "easyos"), ("BOOTLOADER", "unknown"), ("HOST", "easyos"), ("USER", "android"), ("RADIO", "unknown"), ("SERIAL", "unknown"), ("CPU_ABI", "arm64-v8a"), ("CPU_ABI2", "")] {
        let sr = vm.alloc_string(v);
        let _ = vm.set_static_field("Landroid/os/Build;", f, Val::Ref(sr));
    }
    // Build.SUPPORTED_ABIS / 32 / 64-bit arrays (Kotlin object's <clinit> is
    // skipped when the VM pre-registers the class, so provide them here).
    for (f, abis) in [
        ("SUPPORTED_ABIS", &["arm64-v8a", "armeabi-v7a", "armeabi"][..]),
        ("SUPPORTED_32_BIT_ABIS", &["armeabi-v7a", "armeabi"][..]),
        ("SUPPORTED_64_BIT_ABIS", &["arm64-v8a"][..]),
    ] {
        vm.reg_static_field("Landroid/os/Build;", f, "[Ljava/lang/String;");
        let arr = vm.alloc_array("[Ljava/lang/String;", abis.len(), Val::Ref(0)).unwrap_or(0);
        for (i, abi) in abis.iter().enumerate() {
            let sr = vm.alloc_string(abi);
            if let Ok(o) = vm.obj_mut(arr) { if let crate::vm::ObjData::Array(ref mut a) = o.data { a[i] = Val::Ref(sr); } }
        }
        let _ = vm.set_static_field("Landroid/os/Build;", f, Val::Ref(arr));
    }
}

/// Populate the static constants of the boxed primitive classes.
pub fn init_boxed_constants(vm: &mut Vm) {
    let btrue = vm.alloc_obj("Ljava/lang/Boolean;").unwrap_or(0);
    let _ = vm.set_instance_field(btrue, "value", Val::Int(1));
    let bfalse = vm.alloc_obj("Ljava/lang/Boolean;").unwrap_or(0);
    let _ = vm.set_instance_field(bfalse, "value", Val::Int(0));
    vm.reg_static_field("Ljava/lang/Boolean;", "TRUE", "Ljava/lang/Boolean;");
    vm.reg_static_field("Ljava/lang/Boolean;", "FALSE", "Ljava/lang/Boolean;");
    let _ = vm.set_static_field("Ljava/lang/Boolean;", "TRUE", Val::Ref(btrue));
    let _ = vm.set_static_field("Ljava/lang/Boolean;", "FALSE", Val::Ref(bfalse));
    // Integer/Long/Short/Byte/Character MIN/MAX/SIZE/BYTES constants
    let ints: &[(&str, &str, Val)] = &[
        ("Ljava/lang/Integer;", "MAX_VALUE", Val::Int(i32::MAX)),
        ("Ljava/lang/Integer;", "MIN_VALUE", Val::Int(i32::MIN)),
        ("Ljava/lang/Integer;", "SIZE", Val::Int(32)),
        ("Ljava/lang/Integer;", "BYTES", Val::Int(4)),
        ("Ljava/lang/Long;", "MAX_VALUE", Val::Long(i64::MAX)),
        ("Ljava/lang/Long;", "MIN_VALUE", Val::Long(i64::MIN)),
        ("Ljava/lang/Long;", "SIZE", Val::Int(64)),
        ("Ljava/lang/Long;", "BYTES", Val::Int(8)),
        ("Ljava/lang/Short;", "MAX_VALUE", Val::Int(i16::MAX as i32)),
        ("Ljava/lang/Short;", "MIN_VALUE", Val::Int(i16::MIN as i32)),
        ("Ljava/lang/Short;", "SIZE", Val::Int(16)),
        ("Ljava/lang/Short;", "BYTES", Val::Int(2)),
        ("Ljava/lang/Byte;", "MAX_VALUE", Val::Int(i8::MAX as i32)),
        ("Ljava/lang/Byte;", "MIN_VALUE", Val::Int(i8::MIN as i32)),
        ("Ljava/lang/Byte;", "SIZE", Val::Int(8)),
        ("Ljava/lang/Byte;", "BYTES", Val::Int(1)),
        ("Ljava/lang/Character;", "MAX_VALUE", Val::Int(0xffff)),
        ("Ljava/lang/Character;", "MIN_VALUE", Val::Int(0)),
        ("Ljava/lang/Character;", "SIZE", Val::Int(16)),
        ("Ljava/lang/Character;", "BYTES", Val::Int(2)),
        ("Ljava/lang/Float;", "MAX_VALUE", Val::Float(f32::MAX)),
        ("Ljava/lang/Float;", "MIN_VALUE", Val::Float(f32::from_bits(1))),
        ("Ljava/lang/Float;", "NaN", Val::Float(f32::NAN)),
        ("Ljava/lang/Float;", "POSITIVE_INFINITY", Val::Float(f32::INFINITY)),
        ("Ljava/lang/Float;", "NEGATIVE_INFINITY", Val::Float(f32::NEG_INFINITY)),
        ("Ljava/lang/Double;", "MAX_VALUE", Val::Double(f64::MAX)),
        ("Ljava/lang/Double;", "MIN_VALUE", Val::Double(f64::from_bits(1))),
        ("Ljava/lang/Double;", "NaN", Val::Double(f64::NAN)),
        ("Ljava/lang/Double;", "POSITIVE_INFINITY", Val::Double(f64::INFINITY)),
        ("Ljava/lang/Double;", "NEGATIVE_INFINITY", Val::Double(f64::NEG_INFINITY)),
        ("Ljava/lang/Math;", "PI", Val::Double(core::f64::consts::PI)),
        ("Ljava/lang/Math;", "E", Val::Double(core::f64::consts::E)),
    ];
    for (cls, name, val) in ints.iter() {
        let typ = match val {
            Val::Int(_) => "I", Val::Long(_) => "J", Val::Float(_) => "F", Val::Double(_) => "D", _ => "I",
        };
        vm.reg_static_field(cls, name, typ);
        let _ = vm.set_static_field(cls, name, *val);
    }
    // TYPE (primitive Class) fields
    let types: &[(&str, &str)] = &[
        ("Ljava/lang/Integer;", "I"), ("Ljava/lang/Long;", "J"), ("Ljava/lang/Boolean;", "Z"),
        ("Ljava/lang/Character;", "C"), ("Ljava/lang/Byte;", "B"), ("Ljava/lang/Short;", "S"),
        ("Ljava/lang/Float;", "F"), ("Ljava/lang/Double;", "D"), ("Ljava/lang/Void;", "V"),
    ];
    for (cls, prim) in types.iter() {
        // Primitive Class descriptors are just the one-letter descriptor
        // (e.g. "I", "Z"), not an object descriptor like "LI;".
        let cr = vm.alloc_class_obj(prim).unwrap_or(0);
        vm.reg_static_field(cls, "TYPE", "Ljava/lang/Class;");
        let _ = vm.set_static_field(cls, "TYPE", Val::Ref(cr));
    }
}
fn native_vm_stats(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let vals = [vm.ic_calls as i64, vm.ic_hits as i64, vm.method_cache.len() as i64, vm.field_cache.len() as i64];
    let arr = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (i, x) in vals.iter().enumerate() { v[i] = Val::Long(*x); }
    }
    Ok(Val::Ref(arr))
}
fn native_gc_stats(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let vals = [vm.gc_cycles as i64, vm.gc_live as i64, (vm.gc_free + vm.gc_freelist.len()) as i64, vm.gc_freed_total as i64, vm.objs.len() as i64];
    let arr = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (i, x) in vals.iter().enumerate() { v[i] = Val::Long(*x); }
    }
    Ok(Val::Ref(arr))
}
fn native_system_gc(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // Defer to the next interpreter safepoint, where the active frame's
    // registers are visible as GC roots.
    vm.gc_requested = true;
    Ok(Val::Int(0))
}
fn native_nano_time(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.host.now_ms().saturating_mul(1_000_000)))
}
/// Exception/Throwable (Throwable cause) constructor: stores the cause and
/// derives the detail message from cause.toString() (matches JDK behaviour).
fn native_exc_init_cause(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    let _ = vm.set_instance_field(r, "cause", c);
    if let Val::Ref(cr) = c {
        if cr != 0 {
            if let Ok(Val::Ref(msg)) = vm.invoke_virtual(cr, "toString()Ljava/lang/String;", &[]) {
                if msg != 0 { let _ = vm.set_instance_field(r, "detailMessage", Val::Ref(msg)); }
            }
        }
    }
    Ok(Val::Int(0))
}
fn native_exc_init_msg(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let _ = vm.set_instance_field(r, "detailMessage", args.get(1).copied().unwrap_or(Val::Ref(0)));
    if let Some(c) = args.get(2) { let _ = vm.set_instance_field(r, "cause", *c); }
    Ok(Val::Int(0))
}

fn class_desc_of(vm: &mut Vm, args: &[Val]) -> Option<String> {
    vm.class_obj_desc(args[0].as_ref())
}
fn native_class_get_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let d = class_desc_of(vm, args).unwrap_or_default();
    let n = d.strip_prefix('L').unwrap_or(&d).trim_end_matches(';').replace('/', ".");
    let r = vm.alloc_string(&n);
    Ok(Val::Ref(r))
}
fn native_class_get_simple_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let d = class_desc_of(vm, args).unwrap_or_default();
    let base = d.rsplit('/').next().unwrap_or("").trim_end_matches(';');
    let r = vm.alloc_string(base);
    Ok(Val::Ref(r))
}
fn native_class_get_classloader(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.reg_static_field("Ljava/lang/ClassLoader;", "systemLoader", "Ljava/lang/ClassLoader;");
    if let Ok(Val::Ref(r)) = vm.get_static_field("Ljava/lang/ClassLoader;", "systemLoader") {
        if r != 0 { return Ok(Val::Ref(r)); }
    }
    let r = vm.alloc_obj("Ljava/lang/ClassLoader;")?;
    vm.set_static_field("Ljava/lang/ClassLoader;", "systemLoader", Val::Ref(r))?;
    Ok(Val::Ref(r))
}
fn mod_test(mask: i32, args: &[Val]) -> Result<Val, VmError> {
    let bits = args.get(0).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(if (bits & mask) != 0 { 1 } else { 0 }))
}
fn native_class_is_primitive(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    Ok(Val::Int(if d.len() == 1 { 1 } else { 0 }))
}
fn native_class_is_interface(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&d);
    Ok(Val::Int(match vm.class_info(&d) { Some(c) if (c.access & 0x0200) != 0 => 1, _ => 0 }))
}
fn native_class_is_enum(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&d);
    let mut cur = Some(d);
    let mut depth = 0;
    while let Some(c) = cur {
        depth += 1; if depth > 64 { break; }
        if c == "Ljava/lang/Enum;" { return Ok(Val::Int(1)); }
        cur = vm.superclass_of(&c);
    }
    Ok(Val::Int(0))
}
fn native_class_get_enum_constants(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    if d.is_empty() { return Ok(Val::Ref(0)); }
    let _ = vm.ensure_hierarchy(&d);
    // Enum constants: javac/kotlinc emit a synthetic static array field
    // `$VALUES`/`q` of type [L<Enum>; populated by <clinit>; the enum class
    // also declares one static field per constant.
    let _ = vm.ensure_clinit(&d);
    let arr_desc = alloc::format!("[{}", d);
    let mut values_field: Option<String> = None;
    if let Some(c) = vm.class_info(&d) {
        for (n, t) in c.static_fields.iter() {
            if t == &arr_desc && n != "$VALUES" { /* keep looking for $VALUES below */ }
            if t == &arr_desc { values_field = Some(n.clone()); if n == "$VALUES" { break; } }
        }
    }
    if let Some(vf) = values_field {
        let v = vm.get_static_field(&d, &vf).unwrap_or(Val::Ref(0));
        if v.as_ref() != 0 { return Ok(v); }
    }
    let mut names: Vec<String> = Vec::new();
    if let Some(c) = vm.class_info(&d) {
        for (n, t) in c.static_fields.iter() {
            if t == d.as_str() { names.push(n.clone()); }
        }
    }
    let arr = vm.alloc_array("[Ljava/lang/Object;", names.len(), Val::Ref(0))?;
    for (i, n) in names.iter().enumerate() {
        let v = vm.get_static_field(&d, n).unwrap_or(Val::Ref(0));
        if let crate::vm::ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
    }
    Ok(Val::Ref(arr))
}
fn native_class_equals(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d1 = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let d2 = vm.class_obj_desc(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    Ok(Val::Int(if !d2.is_empty() && d1 == d2 { 1 } else { 0 }))
}
fn native_class_hash_code(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let mut h: i32 = 0;
    for b in d.bytes() { h = h.wrapping_mul(31).wrapping_add(b as i32); }
    Ok(Val::Int(h))
}
fn native_member_get_modifiers(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let m = match vm.get_instance_field(a[0].as_ref(), "modifiers") { Ok(Val::Int(v)) if v != 0 => v, _ => 1 };
    Ok(Val::Int(m))
}
fn native_class_get_modifiers(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let mut m = 0x0001i32; // public
    if desc.starts_with('[') { m |= 0x0010; }
    if let Some(c) = vm.class_info(&desc) {
        if (c.access & 0x0400) != 0 { m |= 0x0400; }
    }
    Ok(Val::Int(m))
}
fn native_mod_is_public(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0001, a) }
fn native_mod_is_static(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0008, a) }
fn native_mod_is_final(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0010, a) }
fn native_mod_is_abstract(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0400, a) }
fn native_mod_is_private(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0002, a) }
fn native_mod_is_protected(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0004, a) }
fn native_mod_is_synchronized(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0020, a) }
fn native_mod_is_transient(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0080, a) }
fn native_mod_is_volatile(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0040, a) }
fn native_mod_is_native(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0100, a) }
fn native_mod_is_strict(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0800, a) }
fn native_mod_is_interface(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x0200, a) }
fn native_mod_is_synthetic(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { mod_test(0x1000, a) }
fn native_empty_string2(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
fn native_array_new_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let elem = vm.class_obj_desc(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let desc = if elem.starts_with('L') { alloc::format!("[{}", elem) } else { alloc::format!("[{}", elem) };
    let r = vm.alloc_array(&desc, n, Val::Ref(0))?;
    Ok(Val::Ref(r))
}
fn native_array_get_length(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    if r == 0 { return Ok(Val::Int(0)); }
    match &vm.obj(r)?.data { crate::vm::ObjData::Array(a) => Ok(Val::Int(a.len() as i32)), _ => Ok(Val::Int(0)) }
}
fn native_pkg_init_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let nm = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(args[0].as_ref(), "name", nm)?;
    Ok(Val::Int(0))
}
fn native_package_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    match vm.get_instance_field(r, "name") {
        Ok(Val::Ref(sr)) if sr != 0 => Ok(Val::Ref(sr)),
        _ => { let s = vm.alloc_string(""); Ok(Val::Ref(s)) }
    }
}
fn native_package_impl_title(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let s = vm.alloc_string(""); Ok(Val::Ref(s)) }
fn native_class_get_package(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let mut pkg = String::new();
    if desc.starts_with('L') && desc.ends_with(';') {
        let body = &desc[1..desc.len() - 1];
        if let Some(i) = body.rfind('/') { pkg = String::from(&body[..i]).replace('/', "."); }
    }
    vm.ensure_hierarchy("Ljava/lang/Package;")?;
    let p = vm.alloc_obj("Ljava/lang/Package;")?;
    let s = vm.alloc_string(&pkg);
    vm.set_instance_field(p, "name", Val::Ref(s))?;
    Ok(Val::Ref(p))
}
fn class_for_name_impl(vm: &mut Vm, n: String) -> Result<Val, VmError> {
    let desc = alloc::format!("L{};", n.replace('.', "/"));
    // Unknown classes must raise ClassNotFoundException so optional-dependency
    // probes (e.g. OkHttp's ConscryptSocketAdapter, kotlin-reflect's
    // ReflectionFactoryImpl) take their no-dependency branch. A synthesized
    // auto-stub is NOT present on the classpath, so treat it as missing too.
    let known = match vm.class_info(&desc) {
        Some(c) => !c.auto_stub,
        None => {
            if vm.dex_defines(&desc) {
                vm.ensure_class(&desc).is_ok()
                    && vm.class_info(&desc).map(|c| !c.auto_stub).unwrap_or(false)
            } else { false }
        }
    };
    if !known {
        if vm.stub_trace {
            vm.log_lines.push(alloc::format!("[cnf] {} info={:?} dex_defines={}", n, vm.class_info(&desc).map(|c| c.auto_stub), vm.dex_defines(&desc)));
        }
        return Err(vm.make_exception("Ljava/lang/ClassNotFoundException;", &n));
    }
    let r = vm.alloc_class_obj(&desc)?;
    Ok(Val::Ref(r))
}
fn native_class_for_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(args.len() - 1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if n.contains("GeneratedPluginRegistrant") || n.contains("JniPlugin") || n.contains("FlutterEngine") {
        vm.debug_log(&alloc::format!("[vm] Class.forName({})", n));
    }
    class_for_name_impl(vm, n)
}
fn native_class_for_name2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    class_for_name_impl(vm, n)
}
fn native_classvalue_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    let _ = vm.invoke_virtual(m, "<init>()V", &[]);
    vm.set_instance_field(r, "cache", Val::Ref(m))?;
    Ok(Val::Int(0))
}
fn native_classvalue_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "cache") { Ok(Val::Ref(x)) => x, _ => 0 };
    if m == 0 { return Ok(Val::Ref(0)); }
    let got = vm.invoke_virtual(m, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if got.as_ref() != 0 { return Ok(got); }
    let computed = vm.invoke_virtual(r, "computeValue(Ljava/lang/Class;)Ljava/lang/Object;", &[k])?;
    if computed.as_ref() != 0 { let _ = vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, computed]); }
    Ok(computed)
}
fn native_classvalue_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let v = args.get(2).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "cache") { Ok(Val::Ref(x)) => x, _ => 0 };
    if m != 0 { let _ = vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, v]); }
    Ok(Val::Int(0))
}
fn native_classvalue_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "cache") { Ok(Val::Ref(x)) => x, _ => 0 };
    if m != 0 { let _ = vm.invoke_virtual(m, "remove(Ljava/lang/Object;)Ljava/lang/Object;", &[k]); }
    Ok(Val::Int(0))
}
fn native_class_new_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Err(vm.make_exception("Ljava/lang/InstantiationException;", "null class")); }
    let r = vm.alloc_obj(&desc)?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    Ok(Val::Ref(r))
}
fn native_class_is_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let cls = vm.class_of(o).map(String::from).unwrap_or_default();
    Ok(Val::Int(if vm.is_instance_of(&cls, &desc) { 1 } else { 0 }))
}
fn native_class_is_assignable(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let sup = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let sub = vm.class_obj_desc(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    // Ensure both class hierarchies are loaded: is_instance_of walks the
    // loaded superclass/interface graph, and a Class.forName'd class may not
    // have its ancestors loaded yet (e.g. FragmentFactory.isFragmentClass).
    if !sub.is_empty() { let _ = vm.ensure_hierarchy(&sub); }
    if !sup.is_empty() { let _ = vm.ensure_hierarchy(&sup); }
    Ok(Val::Int(if vm.is_instance_of(&sub, &sup) { 1 } else { 0 }))
}
fn native_class_get_superclass(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    let _ = vm.ensure_hierarchy(&desc);
    let sup = vm.reflect_superclass_of(&desc);
    match sup {
        Some(s) => { let r = vm.alloc_class_obj(&s)?; Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_class_get_interfaces(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(vm.alloc_array("[Ljava/lang/Class;", 0, Val::Ref(0))?)); }
    let _ = vm.ensure_hierarchy(&desc);
    let ifaces = vm.interfaces_of(&desc);
    let arr = vm.alloc_array("[Ljava/lang/Class;", ifaces.len(), Val::Ref(0))?;
    for (i, it) in ifaces.iter().enumerate() {
        let r = vm.alloc_class_obj(it)?;
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(r); }
    }
    Ok(Val::Ref(arr))
}
fn native_class_is_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    Ok(Val::Int(if desc.starts_with('[') { 1 } else { 0 }))
}
fn native_class_component_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.starts_with('[') {
        let inner = &desc[1..];
        let r = vm.alloc_class_obj(inner)?; Ok(Val::Ref(r))
    } else { Ok(Val::Ref(0)) }
}
fn native_empty_methods(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/reflect/Method;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_empty_fields(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/reflect/Field;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_package_self_cls(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(args.first().copied().unwrap_or(Val::Ref(0))) }
fn native_empty_ctors(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/reflect/Constructor;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_empty_classes(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/Class;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_class_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let d = class_desc_of(vm, args).unwrap_or_default();
    let n = alloc::format!("class {}", d);
    let r = vm.alloc_string(&n);
    Ok(Val::Ref(r))
}

fn native_string_char_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).ok_or_else(|| VmError::Fatal(String::from("String.charAt on non-string")))?;
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let ch = s.chars().nth(i as usize).unwrap_or('\0');
    Ok(Val::Int(ch as i32))
}
fn native_string_codepoint_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let units: Vec<u16> = s.encode_utf16().collect();
    if i >= units.len() { return Ok(Val::Int(-1)); }
    let u = units[i];
    if (0xD800..0xDC00).contains(&u) && i + 1 < units.len() {
        let lo = units[i + 1];
        if (0xDC00..0xE000).contains(&lo) {
            let cp = 0x10000 + (((u as u32 - 0xD800) << 10) | (lo as u32 - 0xDC00));
            return Ok(Val::Int(cp as i32));
        }
    }
    Ok(Val::Int(u as i32))
}
fn native_string_codepoint_before(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let units: Vec<u16> = s.encode_utf16().collect();
    if i == 0 || i > units.len() { return Ok(Val::Int(-1)); }
    let u = units[i - 1];
    if (0xDC00..0xE000).contains(&u) && i >= 2 {
        let hi = units[i - 2];
        if (0xD800..0xDC00).contains(&hi) {
            let cp = 0x10000 + (((hi as u32 - 0xD800) << 10) | (u as u32 - 0xDC00));
            return Ok(Val::Int(cp as i32));
        }
    }
    Ok(Val::Int(u as i32))
}
fn native_string_codepoint_count(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let begin = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let units: Vec<u16> = s.encode_utf16().collect();
    let end = end.min(units.len());
    let mut n = 0i32;
    let mut i = begin;
    while i < end {
        if (0xD800..0xDC00).contains(&units[i]) && i + 1 < end && (0xDC00..0xE000).contains(&units[i + 1]) { i += 2; } else { i += 1; }
        n += 1;
    }
    Ok(Val::Int(n))
}
fn native_string_offset_by_codepoints(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let mut i = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let mut n = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let units: Vec<u16> = s.encode_utf16().collect();
    let len = units.len();
    while n > 0 && i < len { if (0xD800..0xDC00).contains(&units[i]) && i + 1 < len { i += 2; } else { i += 1; } n -= 1; }
    while n < 0 && i > 0 { i -= 1; if (0xDC00..0xE000).contains(&units[i]) && i > 0 && (0xD800..0xDC00).contains(&units[i - 1]) { i -= 1; } n += 1; }
    Ok(Val::Int(i as i32))
}
fn native_string_value_of_object(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args[0].as_ref();
    if o == 0 { let r = vm.alloc_string("null"); return Ok(Val::Ref(r)); }
    if let Some(s) = vm.str_of(o).map(String::from) { let r = vm.alloc_string(&s); return Ok(Val::Ref(r)); }
    match vm.invoke_virtual(o, "toString()Ljava/lang/String;", &[]) {
        Ok(v) => Ok(v),
        Err(_) => { let cls = vm.class_of(o).map(String::from).unwrap_or_default(); let r = vm.alloc_string(&cls); Ok(Val::Ref(r)) }
    }
}
fn native_string_value_of_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(&alloc::format!("{}", args[0].as_int())); Ok(Val::Ref(r))
}
fn native_string_value_of_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(&alloc::format!("{}", args[0].as_long())); Ok(Val::Ref(r))
}
fn native_string_value_of_bool(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = if args[0].as_int() != 0 { "true" } else { "false" };
    let r = vm.alloc_string(s); Ok(Val::Ref(r))
}
fn native_string_value_of_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int() as u32;
    let s = match char::from_u32(c) { Some(ch) => alloc::format!("{}", ch), None => String::new() };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_value_of_float(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(&alloc::format!("{}", args[0].as_float())); Ok(Val::Ref(r))
}
fn native_string_value_of_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(&alloc::format!("{}", args[0].as_double())); Ok(Val::Ref(r))
}
fn str_arg(vm: &Vm, args: &[Val], i: usize) -> String {
    vm.str_of(args.get(i).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default()
}
fn native_string_index_of_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let c = char::from_u32(args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let idx = s.chars().position(|x| x == c).map(|i| i as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_index_of_char_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let c = char::from_u32(args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let from = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let idx = s.chars().enumerate().skip(from.max(0) as usize).find(|(_, x)| *x == c).map(|(i, _)| i as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_index_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let sub = str_arg(vm, args, 1);
    let idx = if sub.is_empty() { 0 } else { s.find(&sub).map(|i| s[..i].chars().count() as i32).unwrap_or(-1) };
    Ok(Val::Int(idx))
}
fn native_string_index_of_str_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let sub = str_arg(vm, args, 1); let from = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = s.chars().collect();
    if from > chars.len() { return Ok(Val::Int(-1)); }
    let tail: String = chars[from..].iter().collect();
    let idx = if sub.is_empty() { from as i32 } else { tail.find(&sub).map(|i| from as i32 + tail[..i].chars().count() as i32).unwrap_or(-1) };
    Ok(Val::Int(idx))
}
fn native_string_last_index_of_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let chars: Vec<char> = str_arg(vm, args, 0).chars().collect();
    let c = char::from_u32(args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let idx = chars.iter().rposition(|x| *x == c).map(|i| i as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_last_index_of_char_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let chars: Vec<char> = str_arg(vm, args, 0).chars().collect();
    let c = char::from_u32(args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let from = args.get(2).map(|v| v.as_int()).unwrap_or(chars.len() as i32);
    if from < 0 { return Ok(Val::Int(-1)); }
    let end = (from as usize).min(chars.len().saturating_sub(1));
    let idx = chars[..=end].iter().rposition(|x| *x == c).map(|i| i as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_last_index_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let sub = str_arg(vm, args, 1);
    let idx = s.rfind(&sub).map(|i| s[..i].chars().count() as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_last_index_of_str_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let sub = str_arg(vm, args, 1); let from = args.get(2).map(|v| v.as_int()).unwrap_or(s.len() as i32);
    if from < 0 { return Ok(Val::Int(-1)); }
    let end_byte = s.char_indices().take_while(|(i, _)| (*i as i32) <= from).map(|(i, c)| i + c.len_utf8()).last().unwrap_or(0);
    let head = &s[..end_byte.min(s.len())];
    let idx = head.rfind(&sub).map(|i| head[..i].chars().count() as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_string_starts_with(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let p = str_arg(vm, args, 1);
    Ok(Val::Int(if s.starts_with(&p) { 1 } else { 0 }))
}
fn native_string_starts_with_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let p = str_arg(vm, args, 1); let at = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let ok = if at < 0 { false } else { s.chars().skip(at as usize).collect::<String>().starts_with(&p) };
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_string_ends_with(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let p = str_arg(vm, args, 1);
    Ok(Val::Int(if s.ends_with(&p) { 1 } else { 0 }))
}
fn str_slice_chars(s: &str, start: i32, end: i32) -> String {
    let chars: Vec<char> = s.chars().collect();
    let a = start.max(0) as usize;
    let b = if end < 0 { chars.len() } else { (end as usize).min(chars.len()) };
    if a >= b { return String::new(); }
    chars[a..b].iter().collect()
}
fn native_string_substring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let start = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let sub = str_slice_chars(&s, start, -1);
    let r = vm.alloc_string(&sub); Ok(Val::Ref(r))
}
fn native_string_substring2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let start = args.get(1).map(|v| v.as_int()).unwrap_or(0); let end = args.get(2).map(|v| v.as_int()).unwrap_or(-1);
    let sub = str_slice_chars(&s, start, end);
    let r = vm.alloc_string(&sub); Ok(Val::Ref(r))
}
fn native_string_replace_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let old = char::from_u32(args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let new = char::from_u32(args.get(2).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\0');
    let out: String = s.chars().map(|c| if c == old { new } else { c }).collect();
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_string_replace_seq(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let a = str_arg(vm, args, 1); let b = str_arg(vm, args, 2);
    let out = if a.is_empty() { s } else { s.replace(&a, &b) };
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_string_trim(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let t = String::from(s.trim_matches(|c: char| c <= ' '));
    let r = vm.alloc_string(&t); Ok(Val::Ref(r))
}
fn native_string_to_char_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let chars: Vec<char> = s.chars().collect();
    let arr = vm.alloc_array("[C", chars.len(), Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, c) in chars.iter().enumerate() { a[i] = Val::Int(*c as i32); }
    }
    Ok(Val::Ref(arr))
}
fn native_sb_get_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let begin = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let dst = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    let dst_begin = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let units: Vec<u16> = s.encode_utf16().collect();
    let end = end.min(units.len());
    if begin <= end && dst != 0 {
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(dst)?.data {
            for (i, u) in units[begin..end].iter().enumerate() {
                let w = dst_begin + i;
                if w < a.len() { a[w] = Val::Int(*u as i32); }
            }
        }
    }
    Ok(Val::Int(0))
}
fn native_sb_replace(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = match vm.get_instance_field(r, "value") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let start = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let rep = vm.str_of(args.get(3).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let chars: Vec<char> = s.chars().collect();
    let a = start.min(chars.len());
    let b = end.min(chars.len()).max(a);
    let mut out: String = chars[..a].iter().collect();
    out.push_str(&rep);
    out.extend(chars[b..].iter());
    let sr = vm.alloc_string(&out);
    vm.set_instance_field(r, "value", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_sb_append_codepoint(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cp = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let ch = char::from_u32(cp).unwrap_or('\u{fffd}');
    let s = match vm.get_instance_field(r, "value") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let mut out = s; out.push(ch);
    let sr = vm.alloc_string(&out);
    vm.set_instance_field(r, "value", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_sb_offset_by_cp(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0) + args.get(2).map(|v| v.as_int()).unwrap_or(0)))
}
fn native_sb_last_index_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let sub = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    Ok(Val::Int(s.rfind(&sub).map(|i| i as i32).unwrap_or(-1)))
}
fn native_sb_index_of_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let sub = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let from = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = s.chars().collect();
    if from > chars.len() { return Ok(Val::Int(-1)); }
    let tail: String = chars[from..].iter().collect();
    Ok(Val::Int(tail.find(&sub).map(|i| (i + from) as i32).unwrap_or(-1)))
}
fn native_string_get_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let begin = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let dst = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    let dst_begin = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    // UTF-16 code units (matches Java semantics; astral chars take 2 slots).
    let units: Vec<u16> = s.encode_utf16().collect();
    let end = end.min(units.len());
    if begin <= end && dst != 0 {
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(dst)?.data {
            for (i, u) in units[begin..end].iter().enumerate() {
                let w = dst_begin + i;
                if w < a.len() { a[w] = Val::Int(*u as i32); }
            }
        }
    }
    Ok(Val::Int(0))
}
fn native_string_get_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let bytes = s.as_bytes();
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i32); }
    }
    Ok(Val::Ref(arr))
}
fn native_string_lower(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0).to_lowercase();
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_upper(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0).to_uppercase();
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_concat(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut s = str_arg(vm, args, 0); s.push_str(&str_arg(vm, args, 1));
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let sub = str_arg(vm, args, 1);
    Ok(Val::Int(if s.contains(&sub) { 1 } else { 0 }))
}
fn native_string_split(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let pat = str_arg(vm, args, 1);
    // Java's String.split drops trailing empty strings (limit 0 semantics).
    let mut parts: Vec<&str> = if pat.is_empty() { alloc::vec![s.as_str()] } else { s.split(&pat).collect() };
    while parts.len() > 0 && parts[parts.len() - 1].is_empty() { parts.pop(); }
    let arr = vm.alloc_array("[Ljava/lang/String;", parts.len(), Val::Ref(0))?;
    for (i, p) in parts.iter().enumerate() {
        let sr = vm.alloc_string(p);
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn native_string_split_limit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let pat = str_arg(vm, args, 1);
    let limit = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let mut parts: Vec<String> = Vec::new();
    if pat.is_empty() {
        parts.push(s.clone());
    } else if limit > 0 {
        let mut rest: &str = s.as_str();
        while parts.len() + 1 < limit as usize {
            if let Some(idx) = rest.find(&pat) {
                parts.push(String::from(&rest[..idx]));
                rest = &rest[idx + pat.len()..];
            } else { break; }
        }
        parts.push(String::from(rest));
    } else {
        let mut v: Vec<String> = s.split(&pat).map(String::from).collect();
        if limit == 0 {
            // limit == 0: drop trailing empty strings like Java's String.split.
            while v.last().map(|x| x.is_empty()).unwrap_or(false) { v.pop(); }
        }
        // limit < 0: keep all parts including trailing empty strings.
        parts = v;
    }
    let arr = vm.alloc_array("[Ljava/lang/String;", parts.len(), Val::Ref(0))?;
    for (i, p) in parts.iter().enumerate() {
        let sr = vm.alloc_string(p);
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn fmt_boxed(vm: &Vm, v: Val) -> Val {
    if let Val::Ref(r) = v {
        if r != 0 {
            let cls = vm.class_of(r).map(String::from).unwrap_or_default();
            if matches!(cls.as_str(), "Ljava/lang/Byte;" | "Ljava/lang/Short;" | "Ljava/lang/Integer;" | "Ljava/lang/Long;" | "Ljava/lang/Character;" | "Ljava/lang/Boolean;" | "Ljava/lang/Float;" | "Ljava/lang/Double;") {
                if let Ok(x) = vm.get_instance_field(r, "value") { return x; }
            }
        }
    }
    v
}
fn pad_num(s: String, width: usize, zero: bool, left: bool, sign: Option<char>) -> String {
    let mut body = s;
    let mut prefix = String::new();
    if let Some(c) = sign { if body.starts_with('-') || body.starts_with('+') || body.starts_with(' ') { let c0 = body.remove(0); prefix.push(c0); } else { prefix.push(c); } }
    if body.len() >= width { let mut o = prefix; o.push_str(&body); return o; }
    let pad = width - body.len() - prefix.len();
    let mut o = String::new();
    if left {
        o.push_str(&prefix); o.push_str(&body); for _ in 0..pad { o.push(' '); }
    } else if zero {
        o.push_str(&prefix); for _ in 0..pad { o.push('0'); } o.push_str(&body);
    } else {
        for _ in 0..pad { o.push(' '); } o.push_str(&prefix); o.push_str(&body);
    }
    o
}
fn fmt_int(mut v: i128, conv: char, alt: bool) -> String {
    let mut neg = false;
    if v < 0 { neg = true; v = -v; }
    let base: u128 = match conv { 'x' | 'X' => 16, 'o' => 8, _ => 10 };
    let mut digits: Vec<char> = Vec::new();
    let mut n = v as u128;
    if n == 0 { digits.push('0'); }
    let upper = conv == 'X';
    while n > 0 { let d = (n % base) as u32; n /= base; digits.push(if d < 10 { (b'0' + d as u8) as char } else if upper { (b'A' + (d - 10) as u8) as char } else { (b'a' + (d - 10) as u8) as char }); }
    digits.reverse();
    let mut s = String::new();
    if neg { s.push('-'); }
    else if alt && matches!(conv, 'x' | 'X') { s.push_str(if upper { "0X" } else { "0x" }); }
    else if alt && conv == 'o' { s.push('0'); }
    for c in digits { s.push(c); }
    s
}
fn native_string_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Supports String.format(fmt, Object... args) and String.format(locale, fmt, Object...).
    let mut fi = 0usize;
    if args.len() >= 2 && vm.class_of(args[0].as_ref()).map(|c| c == "Ljava/util/Locale;").unwrap_or(false) { fi = 1; }
    let fmt = str_arg(vm, args, fi);
    let varargs: Vec<Val> = if args.len() > fi + 1 {
        let a = args[fi + 1].as_ref();
        if a != 0 && vm.class_of(a).map(|c| c.starts_with("[Ljava/lang/Object;")).unwrap_or(false) {
            match vm.obj(a)?.data { crate::vm::ObjData::Array(ref arr) => arr.clone(), _ => Vec::new() }
        } else { args[fi + 1..].to_vec() }
    } else { Vec::new() };
    let out = format_impl(vm, &fmt, &varargs)?;
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
// ---- java.util.Formatter (backed by the printf formatter) ----
fn native_formatter_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut appendable = Val::Ref(0);
    let mut locale = Val::Ref(0);
    for a in args.iter().skip(1) {
        let ar = a.as_ref();
        if ar == 0 { continue; }
        let cls = vm.class_of(ar).map(String::from).unwrap_or_default();
        if cls == "Ljava/util/Locale;" { locale = *a; }
        else if cls == "Ljava/lang/String;" || cls == "Ljava/lang/StringBuilder;" || cls == "Ljava/lang/StringBuffer;" { appendable = *a; }
        else if cls.starts_with("[C") { appendable = *a; }
    }
    vm.set_instance_field(r, "out", appendable)?;
    vm.set_instance_field(r, "locale", locale)?;
    Ok(Val::Int(0))
}
fn native_formatter_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let fmt = str_arg(vm, args, 1);
    let va: Vec<Val> = if args.len() > 2 {
        let a = args[2].as_ref();
        if a != 0 && vm.class_of(a).map(|c| c.starts_with("[Ljava/lang/Object;")).unwrap_or(false) {
            match vm.obj(a)?.data { crate::vm::ObjData::Array(ref arr) => arr.clone(), _ => Vec::new() }
        } else { args[2..].to_vec() }
    } else { Vec::new() };
    let out = format_impl(vm, &fmt, &va)?;
    let sb = vm.alloc_string(&out);
    let appendable = match vm.get_instance_field(r, "out") { Ok(Val::Ref(a)) if a != 0 => a, _ => 0 };
    if appendable == 0 {
        // Formatter() with no Appendable accumulates in its own buffer
        let cur = match vm.get_instance_field(r, "buf") { Ok(Val::Ref(b)) if b != 0 => vm.str_of(b).map(String::from).unwrap_or_default(), _ => String::new() };
        let nb = vm.alloc_string(&alloc::format!("{}{}", cur, out));
        vm.set_instance_field(r, "buf", Val::Ref(nb))?;
    } else {
        let cls = vm.class_of(appendable).map(String::from).unwrap_or_default();
        if cls == "Ljava/lang/String;" {
            let cur = vm.str_of(appendable).map(String::from).unwrap_or_default();
            let nb = vm.alloc_string(&alloc::format!("{}{}", cur, out));
            vm.set_instance_field(r, "out", Val::Ref(nb))?;
        } else if cls.starts_with("[C") {
            if let Ok(crate::vm::ObjData::Array(ref mut a)) = vm.obj_mut(appendable).map(|o| &mut o.data) {
                for ch in out.chars() { a.push(Val::Int(ch as i32)); }
            }
        } else {
            let _ = vm.invoke_virtual(appendable, "append(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Val::Ref(sb)]);
            let _ = vm.invoke_virtual(appendable, "append(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Val::Ref(sb)]);
        }
    }
    Ok(Val::Ref(r))
}
fn native_formatter_tostring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(a)) if a != 0 => a, _ => 0 };
    let s = if out != 0 {
        if let Some(x) = vm.str_of(out) { String::from(x) }
        else { vm.invoke_virtual(out, "toString()Ljava/lang/String;", &[]).ok().and_then(|v| vm.str_of(v.as_ref()).map(String::from)).unwrap_or_default() }
    } else {
        match vm.get_instance_field(r, "buf") { Ok(Val::Ref(b)) if b != 0 => vm.str_of(b).map(String::from).unwrap_or_default(), _ => String::new() }
    };
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
/// Core printf-style formatter shared by String.format and java.util.Formatter.
fn format_impl(vm: &mut Vm, fmt: &str, varargs: &[Val]) -> Result<String, VmError> {
    let mut out = String::new();
    let chars: Vec<char> = fmt.chars().collect();
    let mut i = 0usize;
    let mut next_arg = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c != '%' { out.push(c); i += 1; continue; }
        i += 1;
        if i >= chars.len() { break; }
        if chars[i] == '%' { out.push('%'); i += 1; continue; }
        if chars[i] == 'n' { out.push('\n'); i += 1; continue; }
        // optional argument index (e.g. 1$)
        let mut explicit_idx: Option<usize> = None;
        {
            let mut j = i; let mut num = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() { num.push(chars[j]); j += 1; }
            if !num.is_empty() && j < chars.len() && chars[j] == '$' { explicit_idx = num.parse::<usize>().ok().map(|n| n.saturating_sub(1)); i = j + 1; }
        }
        let mut left = false; let mut zero = false; let mut plus = false; let mut space = false; let mut alt = false;
        while i < chars.len() {
            match chars[i] {
                '-' => { left = true; i += 1; }
                '0' => { zero = true; i += 1; }
                '+' => { plus = true; i += 1; }
                ' ' => { space = true; i += 1; }
                '#' => { alt = true; i += 1; }
                ',' => { i += 1; }
                '(' => { i += 1; }
                _ => break,
            }
        }
        let mut width = 0usize;
        while i < chars.len() && chars[i].is_ascii_digit() { width = width * 10 + chars[i].to_digit(10).unwrap() as usize; i += 1; }
        let mut precision: Option<usize> = None;
        if i < chars.len() && chars[i] == '.' {
            i += 1; let mut p = 0usize;
            while i < chars.len() && chars[i].is_ascii_digit() { p = p * 10 + chars[i].to_digit(10).unwrap() as usize; i += 1; }
            precision = Some(p);
        }
        // skip date/time prefix T, length modifiers
        while i < chars.len() && matches!(chars[i], 't' | 'T') { i += 1; if i < chars.len() { i += 1; } }
        if i >= chars.len() { break; }
        let conv = chars[i]; i += 1;
        let ai = match explicit_idx { Some(n) => n, None => { let n = next_arg; next_arg += 1; n } };
        let raw = varargs.get(ai).copied().unwrap_or(Val::Ref(0));
        let raw_cls = if let Val::Ref(r) = raw { if r != 0 { vm.class_of(r).map(String::from).unwrap_or_default() } else { String::new() } } else { String::new() };
        let v = fmt_boxed(vm, raw);
        let str_arg_val = |vm: &mut Vm, v: Val| -> String {
            if v.as_ref() == 0 { return String::from("null"); }
            if let Some(s) = vm.str_of(v.as_ref()) { return String::from(s); }
            match vm.invoke_virtual(v.as_ref(), "toString()Ljava/lang/String;", &[]) {
                Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(),
                _ => String::new(),
            }
        };
        match conv {
            'd' | 'x' | 'X' | 'o' => {
                let iv: i128 = match v {
                    Val::Long(l) => l as i128, Val::Int(x) => x as i128,
                    Val::Float(f) => f as i128, Val::Double(d) => d as i128,
                    Val::Ref(_) => str_arg_val(vm, v).trim().parse::<i128>().unwrap_or(0),
                };
                let sign = if plus { Some('+') } else if space { Some(' ') } else { None };
                // Byte/Short values format as their natural width (matching Java Formatter).
                let is_byte = raw_cls == "Ljava/lang/Byte;";
                let is_short = raw_cls == "Ljava/lang/Short;";
                let body = if (conv == 'x' || conv == 'X' || conv == 'o') && (iv < 0 || is_byte || is_short) {
                    let bits: u128 = if matches!(v, Val::Long(_)) { (iv as i64 as u64) as u128 }
                        else if is_byte { (iv as u8) as u128 }
                        else if is_short { (iv as u16) as u128 }
                        else { (iv as i32 as u32) as u128 };
                    let base: u128 = if conv == 'o' { 8 } else { 16 };
                    let upper = conv == 'X';
                    let mut ds = Vec::new(); let mut n = bits;
                    if n == 0 { ds.push('0'); }
                    while n > 0 { let d = (n % base) as u32; n /= base; ds.push(if d < 10 { (b'0' + d as u8) as char } else if upper { (b'A' + (d - 10) as u8) as char } else { (b'a' + (d - 10) as u8) as char }); }
                    ds.reverse(); ds.into_iter().collect::<String>()
                } else { fmt_int(iv, conv, alt) };
                let s = pad_num(body, width, zero, left, sign);
                out.push_str(&s);
            }
            's' | 'S' => {
                let mut s = str_arg_val(vm, v);
                if let Some(p) = precision { s = s.chars().take(p).collect(); }
                if conv == 'S' { s = s.to_uppercase(); }
                if s.len() < width { let pad = width - s.len(); if left { s.push_str(&" ".repeat(pad)); } else { s = alloc::format!("{}{}", " ".repeat(pad), s); } }
                out.push_str(&s);
            }
            'c' | 'C' => {
                let code = match v { Val::Int(x) => x as u32, Val::Long(l) => l as u32, Val::Ref(r) => { if let Ok(Val::Int(x)) = vm.get_instance_field(r, "value") { x as u32 } else { 0 } }, _ => 0 };
                let mut s = { let mut t = String::new(); t.push(char::from_u32(code).unwrap_or('\0')); t };
                if conv == 'C' { s = s.to_uppercase(); }
                if s.len() < width { let pad = width - s.len(); if left { s.push_str(&" ".repeat(pad)); } else { s = alloc::format!("{}{}", " ".repeat(pad), s); } }
                out.push_str(&s);
            }
            'f' | 'e' | 'E' | 'g' | 'G' => {
                let dv: f64 = match v { Val::Double(d) => d, Val::Float(f) => f as f64, Val::Long(l) => l as f64, Val::Int(x) => x as f64, Val::Ref(_) => str_arg_val(vm, v).trim().parse::<f64>().unwrap_or(0.0), _ => 0.0 };
                let p = precision.unwrap_or(6);
                let body = match conv {
                    'e' | 'E' => { let s = alloc::format!("{:.*e}", p, dv); let s = normalize_exp(&s); if conv == 'E' { s.to_uppercase() } else { s } }
                    'g' | 'G' => { let s = alloc::format!("{}", dv); if conv == 'G' { s.to_uppercase() } else { s } }
                    _ => alloc::format!("{:.*}", p, dv),
                };
                let sign = if plus { Some('+') } else if space { Some(' ') } else { None };
                let s = pad_num(body, width, zero, left, sign);
                out.push_str(&s);
            }
            'b' | 'B' => {
                let mut s = if v.as_ref() == 0 { String::from("false") } else if let Val::Int(x) = v { if x != 0 { String::from("true") } else { String::from("false") } } else { String::from("true") };
                if conv == 'B' { s = s.to_uppercase(); }
                if s.len() < width { let pad = width - s.len(); if left { s.push_str(&" ".repeat(pad)); } else { s = alloc::format!("{}{}", " ".repeat(pad), s); } }
                out.push_str(&s);
            }
            'h' | 'H' => {
                let s = if v.as_ref() == 0 { String::from("null") } else { alloc::format!("{:x}", str_arg_val(vm, v).len()) };
                out.push_str(&if conv == 'H' { s.to_uppercase() } else { s });
            }
            _ => { out.push('%'); out.push(conv); }
        }
    }
    Ok(out)
}
fn normalize_exp(s: &str) -> String {
    // Rust formats exponent as "e3" or "e-3"; Java uses "e+03"/"e-03".
    if let Some(pos) = s.find('e') {
        let (mant, exp) = (&s[..pos], &s[pos+1..]);
        let (sign, digits) = if let Some(d) = exp.strip_prefix('-') { ('-', d) } else if let Some(d) = exp.strip_prefix('+') { ('+', d) } else { ('+', exp) };
        let d2 = if digits.len() < 2 { alloc::format!("0{}", digits) } else { String::from(digits) };
        return alloc::format!("{}e{}{}", mant, sign, d2);
    }
    String::from(s)
}

fn native_string_join(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let delim = str_arg(vm, args, 0);
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut parts: Vec<String> = Vec::new();
    if let Ok(o) = vm.obj(arr) { if let crate::vm::ObjData::Array(ref a) = o.data { for v in a.iter() { parts.push(vm.str_of(v.as_ref()).map(String::from).unwrap_or_default()); } } }
    let s = parts.join(&delim);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_value_of_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let s: String = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| char::from_u32(v.as_int() as u32).unwrap_or('\0')).collect(), _ => String::new() };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_string_init_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    if let Ok(o) = vm.obj_mut(args[0].as_ref()) { o.data = crate::vm::ObjData::Str(String::new()); }
    Ok(Val::Int(0))
}
fn native_string_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 1);
    let r = args[0].as_ref();
    // String objects carry data in ObjData::Str; constructing via new String(existing) in user code
    // is handled by replacing the object's data.
    if let Ok(o) = vm.obj_mut(r) { o.data = crate::vm::ObjData::Str(s); }
    Ok(Val::Int(0))
}
fn native_string_init_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let s: String = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| char::from_u32(v.as_int() as u32).unwrap_or('\0')).collect(), _ => String::new() };
    if let Ok(o) = vm.obj_mut(args[0].as_ref()) { o.data = crate::vm::ObjData::Str(s); }
    Ok(Val::Int(0))
}
fn native_string_init_chars_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let cnt = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s: String = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.iter().skip(off).take(cnt).map(|v| char::from_u32(v.as_int() as u32).unwrap_or('\0')).collect(), _ => String::new() };
    if let Ok(o) = vm.obj_mut(args[0].as_ref()) { o.data = crate::vm::ObjData::Str(s); }
    Ok(Val::Int(0))
}
fn native_string_init_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let bytes: Vec<u8> = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() };
    let s = String::from_utf8_lossy(&bytes).into_owned();
    if let Ok(o) = vm.obj_mut(args[0].as_ref()) { o.data = crate::vm::ObjData::Str(s); }
    Ok(Val::Int(0))
}
fn native_string_init_bytes_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let all: Vec<u8> = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() };
    // Distinguish ([BII...) from ([B<charset>) by argument types.
    let has_range = matches!(args.get(2), Some(Val::Int(_)));
    let (off, cnt) = if has_range {
        (args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize,
         args.get(3).map(|v| v.as_int()).unwrap_or(all.len() as i32).max(0) as usize)
    } else { (0, all.len()) };
    let end = (off + cnt).min(all.len());
    let slice = if off <= end { &all[off..end] } else { &[] };
    let s = String::from_utf8_lossy(slice).into_owned();
    if let Ok(o) = vm.obj_mut(args[0].as_ref()) { o.data = crate::vm::ObjData::Str(s); }
    Ok(Val::Int(0))
}
fn native_string_content_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = str_arg(vm, args, 0); let b = str_arg(vm, args, 1);
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn native_string_region_matches(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0); let off = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let other = str_arg(vm, args, 2); let ooff = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let a: Vec<char> = s.chars().skip(off).take(len).collect();
    let b: Vec<char> = other.chars().skip(ooff).take(len).collect();
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn native_string_region_matches_ic(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ic = args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0;
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let other = str_arg(vm, args, 3);
    let ooff = args.get(4).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(5).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s = str_arg(vm, args, 0);
    let a: Vec<char> = s.chars().skip(off).take(len).collect();
    let b: Vec<char> = other.chars().skip(ooff).take(len).collect();
    let eq = if ic { a.iter().map(|c| c.to_ascii_lowercase()).eq(b.iter().map(|c| c.to_ascii_lowercase())) } else { a == b };
    Ok(Val::Int(if eq { 1 } else { 0 }))
}
fn native_string_compare_to_ic(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = str_arg(vm, args, 0).to_lowercase(); let b = str_arg(vm, args, 1).to_lowercase();
    Ok(Val::Int(match a.cmp(&b) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Equal => 0, core::cmp::Ordering::Greater => 1 }))
}
fn native_string_equals_ic(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = str_arg(vm, args, 0); let b = str_arg(vm, args, 1);
    Ok(Val::Int(if a.eq_ignore_ascii_case(&b) { 1 } else { 0 }))
}
fn native_string_hash_code(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("");
    let mut h: i32 = 0;
    for c in s.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); }
    Ok(Val::Int(h))
}
fn native_string_compare_to(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = vm.str_of(args[0].as_ref()).unwrap_or("");
    let b = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or("");
    Ok(Val::Int(match a.cmp(b) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Equal => 0, core::cmp::Ordering::Greater => 1 }))
}
fn native_string_compare_to_object(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_string_compare_to(vm, args)
}

fn native_sb_char_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = sb_state(vm, r);
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(s.chars().nth(i as usize).unwrap_or('\0') as i32))
}

fn al_state(vm: &Vm, r: u32) -> (i32, u32) {
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    (size, data)
}
/// Read element `i` from a list-like object. Supports both our ArrayList
/// (`data`) and Kotlin's `kotlin.collections.ArrayDeque` (`elementData` ring
/// buffer with `head`) when inherited java.util.Collection methods are called.
fn al_at(vm: &Vm, r: u32, i: i32) -> Val {
    if i < 0 { return Val::Ref(0); }
    let (size, data) = al_state(vm, r);
    // Kotlin's kotlin.collections.ArrayDeque subclasses java.util.AbstractList
    // but stores its elements in `elementData` (ring buffer + head). Prefer
    // that storage when the class defines it.
    if let Ok(Val::Ref(ed)) = vm.get_instance_field(r, "elementData") {
        if ed != 0 && i < size {
            let head = match vm.get_instance_field(r, "head") { Ok(Val::Int(h)) => h, _ => 0 };
            if let Ok(o) = vm.obj(ed) { if let crate::vm::ObjData::Array(ref a) = o.data {
                if !a.is_empty() {
                    let idx = ((head + i).rem_euclid(a.len() as i32)) as usize;
                    if idx < a.len() { return a[idx]; }
                }
            } }
            return Val::Ref(0);
        }
    }
    if data != 0 {
        if let Ok(o) = vm.obj(data) { if let crate::vm::ObjData::Array(ref a) = o.data { if (i as usize) < a.len() { return a[i as usize]; } } }
    }
    Val::Ref(0)
}
fn al_ensure(vm: &mut Vm, r: u32, need: i32) -> Result<(), VmError> {
    let (_size, data) = al_state(vm, r);
    if data != 0 {
        let len = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref v) => v.len() as i32, _ => 0 };
        if need <= len { return Ok(()); }
    }
    let mut newcap = 8;
    if need > newcap { newcap = need; }
    let newarr = vm.alloc_array("[Ljava/lang/Object;", newcap as usize, Val::Ref(0))?;
    if data != 0 {
        let oldlen = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref v) => v.len(), _ => 0 };
        for i in 0..oldlen {
            let v = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref v) => v[i], _ => Val::Ref(0) };
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(newarr)?.data { a[i] = v; }
        }
    }
    vm.set_instance_field(r, "data", Val::Ref(newarr))?;
    Ok(())
}
fn native_enumeration_has_more(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let it = match vm.get_instance_field(args[0].as_ref(), "it") { Ok(v) => v, Err(_) => Val::Ref(0) };
    if let Val::Ref(r) = it { if r != 0 { return Ok(Val::Int(if vm.invoke_virtual(r, "hasNext()Z", &[])?.as_int() != 0 { 1 } else { 0 })); } }
    Ok(Val::Int(0))
}
fn native_enumeration_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let it = match vm.get_instance_field(args[0].as_ref(), "it") { Ok(v) => v, Err(_) => Val::Ref(0) };
    if let Val::Ref(r) = it { if r != 0 { return vm.invoke_virtual(r, "next()Ljava/lang/Object;", &[]); } }
    Ok(Val::Ref(0))
}
fn queue_drain(vm: &mut Vm, r: u32, dst: u32, max: i32) -> Result<i32, VmError> {
    let mut n = 0i32;
    loop {
        let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(s)) => s, _ => 0 };
        if size <= 0 || n >= max { break; }
        let v = native_al_poll(vm, &[Val::Ref(r)])?;
        if dst != 0 { let _ = vm.invoke_virtual(dst, "add(Ljava/lang/Object;)Z", &[v]); }
        n += 1;
    }
    Ok(n)
}
fn native_queue_drain_to(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = queue_drain(vm, args[0].as_ref(), args.get(1).map(|v| v.as_ref()).unwrap_or(0), i32::MAX)?;
    Ok(Val::Int(n))
}
fn native_queue_drain_to_max(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let max = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0);
    let n = queue_drain(vm, args[0].as_ref(), args.get(1).map(|v| v.as_ref()).unwrap_or(0), max)?;
    Ok(Val::Int(n))
}
fn native_al_add_element(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_al_add(vm, args).map(|_| Val::Int(0)) }
fn native_al_remove_element_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_al_remove_at(vm, args).map(|_| Val::Int(0)) }
fn native_al_set_element_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let val = args.get(1).copied().unwrap_or(Val::Ref(0));
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    if idx >= 0 && idx < size && data != 0 {
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[idx as usize] = val; }
    }
    Ok(Val::Int(0))
}
fn native_al_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_al_get(vm, &[args[0], Val::Int(0)]) }
fn native_al_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let size = match vm.get_instance_field(args[0].as_ref(), "size") { Ok(Val::Int(n)) => n, _ => 0 };
    native_al_get(vm, &[args[0], Val::Int(size - 1)])
}
fn native_al_elements(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let it = native_al_iterator(vm, args)?;
    let r = vm.alloc_obj("Ljava/util/Enumeration;")?;
    vm.set_instance_field(r, "it", it)?;
    Ok(Val::Ref(r))
}
fn native_stack_push(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_al_add(vm, args).map(|_| args.get(1).copied().unwrap_or(Val::Ref(0)))
}
fn native_stack_pop(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let size = match vm.get_instance_field(args[0].as_ref(), "size") { Ok(Val::Int(n)) => n, _ => 0 };
    if size <= 0 { return Err(vm.make_exception("Ljava/util/EmptyStackException;", "")); }
    native_al_remove_at(vm, &[args[0], Val::Int(size - 1)])
}
fn native_stack_peek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let size = match vm.get_instance_field(args[0].as_ref(), "size") { Ok(Val::Int(n)) => n, _ => 0 };
    if size <= 0 { return Err(vm.make_exception("Ljava/util/EmptyStackException;", "")); }
    native_al_get(vm, &[args[0], Val::Int(size - 1)])
}
fn same_val(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) => x == y,
        (Val::Long(x), Val::Long(y)) => x == y,
        (Val::Ref(x), Val::Ref(y)) => x == y,
        (Val::Float(x), Val::Float(y)) => x.to_bits() == y.to_bits(),
        (Val::Double(x), Val::Double(y)) => x.to_bits() == y.to_bits(),
        _ => a.as_long() == b.as_long(),
    }
}
fn native_stack_search(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let target = args.get(1).copied().unwrap_or(Val::Ref(0));
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    if data != 0 {
        let vals: Vec<Val> = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        for i in (0..size.min(vals.len() as i32)).rev() {
            if same_val(&vals[i as usize], &target) { return Ok(Val::Int(size - i)); }
        }
    }
    Ok(Val::Int(-1))
}
fn native_al_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "size", Val::Int(0))?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 8, Val::Ref(0))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn native_al_new_collection(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_al_new(vm, args)?;
    let recv = args[0].as_ref();
    let src = args.get(1).copied().unwrap_or(Val::Ref(0)).as_ref();
    if src != 0 {
        let cls = vm.class_of(src).map(String::from).unwrap_or_default();
        let is_our_list = cls == "Ljava/util/ArrayList;" || cls == "Ljava/util/AbstractList;" || cls == "Ljava/util/List;" || cls == "Ljava/util/ArrayDeque;";
        if is_our_list {
            let ssize = match vm.get_instance_field(src, "size") { Ok(Val::Int(n)) => n, _ => -1 };
            let sdata = match vm.get_instance_field(src, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
            if sdata != 0 && ssize >= 0 {
                let vals: Vec<Val> = match vm.obj(sdata)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
                for i in 0..(ssize as usize).min(vals.len()) {
                    let _ = vm.invoke_virtual(recv, "add(Ljava/lang/Object;)Z", &[vals[i]]);
                }
            }
        } else {
            // APK-shipped List/Collection implementations (Kotlin ArrayDeque
            // stored in `elementData`/`head`, ArrayAsCollection, ...). Prefer
            // iterator() (works for Sets like Compose's SnapshotMapEntrySet,
            // which have no get(int)); fall back to size()/get() for Lists,
            // then toArray().
            let mut copied = false;
            if vm.find_method(&cls, "iterator()Ljava/util/Iterator;").is_some() {
                if let Ok(it) = vm.invoke_virtual(src, "iterator()Ljava/util/Iterator;", &[]) {
                    let ir = it.as_ref();
                    if ir != 0 {
                        let mut n = 0usize;
                        let mut ok = true;
                        loop {
                            n += 1;
                            if n > 1_000_000 { ok = false; break; }
                            let has = match vm.invoke_virtual(ir, "hasNext()Z", &[]) {
                                Ok(v) => v.as_int() != 0,
                                Err(_) => { ok = false; break; }
                            };
                            if !has { break; }
                            match vm.invoke_virtual(ir, "next()Ljava/lang/Object;", &[]) {
                                Ok(v) => { let _ = vm.invoke_virtual(recv, "add(Ljava/lang/Object;)Z", &[v]); }
                                Err(_) => { ok = false; break; }
                            }
                        }
                        copied = ok;
                    }
                }
            }
            if !copied && vm.is_instance_of(&cls, "Ljava/util/List;") {
                let mut ok = true;
                let sz = vm.invoke_virtual(src, "size()I", &[]).map(|v| v.as_int()).unwrap_or(-1);
                if sz >= 0 {
                    for i in 0..sz {
                        match vm.invoke_virtual(src, "get(I)Ljava/lang/Object;", &[Val::Int(i)]) {
                            Ok(v) => { let _ = vm.invoke_virtual(recv, "add(Ljava/lang/Object;)Z", &[v]); }
                            Err(_) => { ok = false; break; }
                        }
                    }
                    copied = ok;
                }
            }
            if !copied {
                if let Ok(arr) = vm.invoke_virtual(src, "toArray()[Ljava/lang/Object;", &[]) {
                    let ar = arr.as_ref();
                    if ar != 0 {
                        let vals: Vec<Val> = match vm.obj(ar)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
                        for v in vals { let _ = vm.invoke_virtual(recv, "add(Ljava/lang/Object;)Z", &[v]); }
                    }
                }
            }
        }
    }
    Ok(Val::Int(0))
}
fn native_al_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (size, _) = al_state(vm, args[0].as_ref());
    Ok(Val::Int(size))
}
fn native_al_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (size, _) = al_state(vm, args[0].as_ref());
    Ok(Val::Int(if size == 0 { 1 } else { 0 }))
}
fn native_al_ensure_capacity(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let min = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    al_ensure(vm, r, min)?;
    Ok(Val::Int(0))
}
fn native_al_remove_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let to = to.min(size as usize).max(from.min(size as usize));
    let from = from.min(size as usize);
    if from < to {
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
            for i in from..(size as usize - (to - from)) { a[i] = a[i + (to - from)]; }
            for i in (size as usize - (to - from))..size as usize { a[i] = Val::Ref(0); }
        }
        let ns = size - (to - from) as i32;
        vm.set_instance_field(r, "size", Val::Int(ns))?;
    }
    Ok(Val::Int(0))
}
fn al_remove_matching(vm: &mut Vm, r: u32, other: u32, keep_matching: bool) -> Result<Val, VmError> {
    let (size, data) = al_state(vm, r);
    let mut keep: Vec<Val> = Vec::new();
    let mut changed = false;
    for i in 0..size as usize {
        let v = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a[i], _ => Val::Ref(0) };
        let mut hit = false;
        if other != 0 {
            let osz = match vm.get_instance_field(other, "size") { Ok(Val::Int(n)) => n as usize, _ => 0 };
            let mut odata = 0u32;
            if let Ok(Val::Ref(d)) = vm.get_instance_field(other, "data") { odata = d; }
            let mut j = 0usize;
            while j < osz {
                let ov = if odata != 0 { match vm.obj(odata)?.data { crate::vm::ObjData::Array(ref a) => a[j], _ => Val::Ref(0) } } else { Val::Ref(0) };
                let eq = if v.as_ref() != 0 && ov.as_ref() != 0 {
                    vm.invoke_virtual(v.as_ref(), "equals(Ljava/lang/Object;)Z", &[ov]).map(|x| x.as_int() != 0).unwrap_or(false)
                } else { v.as_ref() == ov.as_ref() };
                if eq { hit = true; break; }
                j += 1;
            }
        }
        if hit != keep_matching { keep.push(v); } else { changed = true; }
    }
    if changed {
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
            for (i, v) in keep.iter().enumerate() { a[i] = *v; }
            for i in keep.len()..size as usize { a[i] = Val::Ref(0); }
        }
        vm.set_instance_field(r, "size", Val::Int(keep.len() as i32))?;
    }
    Ok(Val::Int(if changed { 1 } else { 0 }))
}
fn native_al_remove_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    al_remove_matching(vm, r, other, false)
}
fn native_al_retain_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    al_remove_matching(vm, r, other, true)
}
fn native_al_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, _) = al_state(vm, r);
    al_ensure(vm, r, size + 1)?;
    let (_, data) = al_state(vm, r);
    let v = args.get(1).copied().unwrap_or(Val::Ref(0));
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[size as usize] = v; }
    vm.set_instance_field(r, "size", Val::Int(size + 1))?;
    Ok(Val::Int(1))
}
fn native_al_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, _) = al_state(vm, r);
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if i < 0 || i >= size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.get")); }
    Ok(al_at(vm, r, i))
}
fn native_al_remove_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if i < 0 || i >= size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.remove")); }
    let removed = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
    for k in i..size - 1 {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[(k + 1) as usize] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[k as usize] = v; }
    }
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(removed)
}
fn native_al_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let idx = native_al_index_of(vm, args)?.as_int();
    Ok(Val::Int(if idx >= 0 { 1 } else { 0 }))
}
fn native_al_index_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let needle = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    for i in 0..size {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
        // Use element equals() (boxed primitives, app objects) not just
        // string/identity equality: List.contains(Integer) relies on it.
        if al_eq(vm, v, Val::Ref(needle)) { return Ok(Val::Int(i)); }
    }
    Ok(Val::Int(-1))
}
fn al_eq(vm: &mut Vm, a: Val, b: Val) -> bool {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return true; }
    if ar == 0 || br == 0 { return false; }
    if let (Some(sa), Some(sb)) = (vm.str_of(ar).map(String::from), vm.str_of(br).map(String::from)) { return sa == sb; }
    // fall back to virtual equals
    if let Ok(r) = vm.invoke_virtual(ar, "equals(Ljava/lang/Object;)Z", &[Val::Ref(br)]) { return r.as_int() != 0; }
    false
}
fn native_al_last_index_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let needle = args.get(1).copied().unwrap_or(Val::Ref(0));
    let mut i = size - 1;
    while i >= 0 {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
        if al_eq(vm, v, needle) { return Ok(Val::Int(i)); }
        i -= 1;
    }
    Ok(Val::Int(-1))
}
fn native_al_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(r))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    Ok(Val::Ref(it))
}
fn native_al_list_iterator_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(r))?;
    vm.set_instance_field(it, "index", Val::Int(idx))?;
    vm.set_instance_field(it, "lastRet", Val::Int(-1))?;
    Ok(Val::Ref(it))
}
/// BlockingQueue.take(): unlike poll(), take() blocks when empty. In this
/// single-threaded VM an inline worker running an endless `while(true) take()`
/// loop cannot wait for another thread, so abandon it immediately instead of
/// spinning until the thread step budget is exhausted.
fn native_queue_take(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    if size <= 0 || data == 0 {
        if vm.thread_step_deadline != 0 {
            return Err(VmError::Fatal(String::from("inline thread budget exceeded")));
        }
        return Ok(Val::Ref(0));
    }
    let first = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.first().copied().unwrap_or(Val::Ref(0)), _ => Val::Ref(0) };
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
        let n = (size as usize).min(a.len());
        for i in 1..n { a[i - 1] = a[i]; }
        if n > 0 { a[n - 1] = Val::Ref(0); }
    }
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(first)
}
fn native_al_poll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (mut size, mut data) = al_state(vm, r);
    if size <= 0 && args.len() >= 3 {
        // BlockingQueue.poll(timeout, unit) is a blocking wait on a real JVM.
        blocking_queue_wait(vm, r, args);
        let (s2, d2) = al_state(vm, r);
        size = s2; data = d2;
    }
    if size <= 0 || data == 0 { return Ok(Val::Ref(0)); }
    let first = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.first().copied().unwrap_or(Val::Ref(0)), _ => Val::Ref(0) };
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
        let n = (size as usize).min(a.len());
        for i in 1..n { a[i - 1] = a[i]; }
        if n > 0 { a[n - 1] = Val::Ref(0); }
    }
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(first)
}
fn native_al_peek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    if size <= 0 || data == 0 { return Ok(Val::Ref(0)); }
    let first = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.first().copied().unwrap_or(Val::Ref(0)), _ => Val::Ref(0) };
    Ok(first)
}
fn native_al_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_al_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let out = vm.alloc_array("[Ljava/lang/Object;", size as usize, Val::Ref(0))?;
    for i in 0..size {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i as usize] = v; }
    }
    Ok(Val::Ref(out))
}
fn native_arrays_as_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let n = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.len(), _ => return Err(VmError::Fatal(String::from("Arrays.asList on non-array"))) };
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.set_instance_field(list, "size", Val::Int(n as i32))?;
    let data = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    for i in 0..n {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(arr)?.data { a[i] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[i] = v; }
    }
    vm.set_instance_field(list, "data", Val::Ref(data))?;
    Ok(Val::Ref(list))
}
fn native_arrays_copy_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let out = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    let srclen = match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.len(), _ => 0 };
    for i in 0..n.min(srclen) {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(arr)?.data { a[i] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = v; }
    }
    Ok(Val::Ref(out))
}
fn native_it_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "list", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "index", Val::Int(0))?;
    let _ = vm.set_instance_field(r, "lastRet", Val::Int(-1));
    Ok(Val::Int(0))
}
fn it_list(vm: &Vm, r: u32) -> (u32, i32) {
    let list = match vm.get_instance_field(r, "list") { Ok(Val::Ref(l)) => l, _ => 0 };
    let index = match vm.get_instance_field(r, "index") { Ok(Val::Int(i)) => i, _ => 0 };
    (list, index)
}
/// Size and element access through the guest object's virtual methods so that
/// iterators work for any List implementation (ArrayList, Kotlin's
/// kotlin.collections.ArrayDeque stored in `elementData`/`head`, APK-shipped
/// classes, etc.) instead of only our synthetic `size`/`data` fields.
fn list_size_virtual(vm: &mut Vm, list: u32) -> i32 {
    if list == 0 { return 0; }
    let cls = vm.class_of(list).map(String::from).unwrap_or_default();
    if cls.is_empty() { return al_state(vm, list).0; }
    match vm.invoke_virtual(list, "size()I", &[]) {
        Ok(v) => v.as_int(),
        Err(_) => al_state(vm, list).0,
    }
}
fn list_get_virtual(vm: &mut Vm, list: u32, i: i32) -> Val {
    if list == 0 || i < 0 { return Val::Ref(0); }
    let cls = vm.class_of(list).map(String::from).unwrap_or_default();
    if cls.is_empty() { return al_at(vm, list, i); }
    match vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(i)]) {
        Ok(v) => v,
        Err(_) => al_at(vm, list, i),
    }
}
fn native_al_descending_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let size = list_size_virtual(vm, r);
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(r))?;
    vm.set_instance_field(it, "index", Val::Int(size - 1))?;
    vm.set_instance_field(it, "lastRet", Val::Int(-1))?;
    vm.set_instance_field(it, "reverse", Val::Int(1))?;
    Ok(Val::Ref(it))
}
fn it_reverse(vm: &Vm, r: u32) -> bool {
    matches!(vm.get_instance_field(r, "reverse"), Ok(Val::Int(v)) if v != 0)
}
fn native_it_has_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, index) = it_list(vm, r);
    if it_reverse(vm, r) {
        return Ok(Val::Int(if index >= 0 { 1 } else { 0 }));
    }
    let size = list_size_virtual(vm, list);
    Ok(Val::Int(if index < size { 1 } else { 0 }))
}
fn native_al_add_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let (size, _) = al_state(vm, r);
    let at = idx.min(size);
    al_ensure(vm, r, size + 1)?;
    let (_, data) = al_state(vm, r);
    for k in (at..size).rev() {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[k as usize] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[(k + 1) as usize] = v; }
    }
    let newv = args.get(2).copied().unwrap_or(Val::Ref(0));
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[at as usize] = newv; }
    vm.set_instance_field(r, "size", Val::Int(size + 1))?;
    Ok(Val::Int(0))
}
fn native_al_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if i < 0 || i >= size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.set")); }
    let old = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
    let newv = args.get(2).copied().unwrap_or(Val::Ref(0));
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[i as usize] = newv; }
    Ok(old)
}
fn native_al_remove_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = native_al_index_of(vm, args)?.as_int();
    if idx < 0 { return Ok(Val::Int(0)); }
    native_al_remove_at(vm, &[Val::Ref(r), Val::Int(idx)])?;
    Ok(Val::Int(1))
}
fn native_al_add_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if other == 0 { return Ok(Val::Int(0)); }
    let it = vm.invoke_virtual(other, "iterator()Ljava/util/Iterator;", &[])?;
    loop {
        let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[])?.as_int();
        if has == 0 { break; }
        let v = vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[])?;
        native_al_add(vm, &[Val::Ref(r), v])?;
    }
    Ok(Val::Int(1))
}
fn native_al_add_all_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // ArrayList.addAll(int index, Collection c): insert all elements at index,
    // preserving order. SlotWriter.moveFrom relies on this to keep its anchors
    // list sorted (binary-searched by SlotTableKt.search).
    let r = args[0].as_ref();
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let other = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let (size, _) = al_state(vm, r);
    if idx < 0 || idx > size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.addAll")); }
    if other == 0 { return Ok(Val::Int(0)); }
    // Materialise source elements first (source may be this list or a view).
    let mut vals: Vec<Val> = Vec::new();
    let ssize = match vm.get_instance_field(other, "size") { Ok(Val::Int(n)) => n, _ => -1 };
    let sdata = match vm.get_instance_field(other, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    if sdata != 0 && ssize >= 0 {
        let arr: Vec<Val> = match vm.obj(sdata)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        for i in 0..(ssize as usize).min(arr.len()) { vals.push(arr[i]); }
    } else {
        let it = vm.invoke_virtual(other, "iterator()Ljava/util/Iterator;", &[])?;
        loop {
            let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[])?.as_int();
            if has == 0 { break; }
            vals.push(vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[])?);
        }
    }
    if vals.is_empty() { return Ok(Val::Int(0)); }
    for (k, v) in vals.iter().enumerate() {
        native_al_add_at(vm, &[Val::Ref(r), Val::Int(idx + k as i32), *v])?;
    }
    Ok(Val::Int(1))
}
fn native_al_contains_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if other == 0 { return Ok(Val::Int(1)); }
    let it = vm.invoke_virtual(other, "iterator()Ljava/util/Iterator;", &[])?;
    loop {
        let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[])?.as_int();
        if has == 0 { break; }
        let v = vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[])?;
        let c = native_al_index_of(vm, &[Val::Ref(r), v])?.as_int();
        if c < 0 { return Ok(Val::Int(0)); }
    }
    Ok(Val::Int(1))
}
fn sub_state(vm: &Vm, r: u32) -> (u32, i32, i32) {
    let parent = match vm.get_instance_field(r, "parent") { Ok(Val::Ref(p)) => p, _ => 0 };
    let offset = match vm.get_instance_field(r, "offset") { Ok(Val::Int(v)) => v, _ => 0 };
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    (parent, offset, size)
}
fn sub_bounds(vm: &mut Vm, r: u32, i: i32) -> Result<(u32, i32, i32), VmError> {
    let (parent, offset, size) = sub_state(vm, r);
    if i < 0 || i >= size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "SubList")); }
    Ok((parent, offset, size))
}
fn native_sub_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, _, size) = sub_state(vm, args[0].as_ref());
    Ok(Val::Int(size))
}
fn native_sub_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, _, size) = sub_state(vm, args[0].as_ref());
    Ok(Val::Int(if size == 0 { 1 } else { 0 }))
}
fn native_sub_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (parent, offset, _) = sub_bounds(vm, args[0].as_ref(), i)?;
    native_al_get(vm, &[Val::Ref(parent), Val::Int(offset + i)])
}
fn native_sub_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (parent, offset, _) = sub_bounds(vm, args[0].as_ref(), i)?;
    native_al_set(vm, &[Val::Ref(parent), Val::Int(offset + i), args.get(2).copied().unwrap_or(Val::Ref(0))])
}
fn native_sub_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    native_al_add_at(vm, &[Val::Ref(parent), Val::Int(offset + size), args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(size + 1))?;
    Ok(Val::Int(1))
}
fn native_sub_add_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    if i < 0 || i > size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "SubList.add")); }
    native_al_add_at(vm, &[Val::Ref(parent), Val::Int(offset + i), args.get(2).copied().unwrap_or(Val::Ref(0))])?;
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(size + 1))?;
    Ok(Val::Int(0))
}
fn native_sub_remove_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let (parent, offset, size) = sub_bounds(vm, args[0].as_ref(), i)?;
    let removed = native_al_remove_at(vm, &[Val::Ref(parent), Val::Int(offset + i)])?;
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(size - 1))?;
    Ok(removed)
}
fn native_sub_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    for _ in 0..size {
        native_al_remove_at(vm, &[Val::Ref(parent), Val::Int(offset)])?;
    }
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_sub_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let idx = native_sub_index_of(vm, args)?.as_int();
    Ok(Val::Int(if idx >= 0 { 1 } else { 0 }))
}
fn native_sub_index_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    let needle = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    for i in 0..size {
        let v = match vm.invoke_virtual(parent, "get(I)Ljava/lang/Object;", &[Val::Int(offset + i)]) {
            Ok(v) => v, Err(_) => Val::Ref(0) };
        let vr = v.as_ref();
        if vr == needle { return Ok(Val::Int(i)); }
        if vr != 0 && needle != 0 && vm.str_of(vr).is_some() && vm.str_of(vr) == vm.str_of(needle) { return Ok(Val::Int(i)); }
    }
    Ok(Val::Int(-1))
}
fn native_sub_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    let view = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.set_instance_field(view, "size", Val::Int(size))?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", size.max(0) as usize, Val::Ref(0))?;
    for i in 0..size {
        let v = match vm.invoke_virtual(parent, "get(I)Ljava/lang/Object;", &[Val::Int(offset + i)]) { Ok(v) => v, Err(_) => Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i as usize] = v; }
    }
    vm.set_instance_field(view, "data", Val::Ref(arr))?;
    native_al_iterator(vm, &[Val::Ref(view)])
}
fn native_sub_sub_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    if from < 0 || to > size || from > to { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "SubList.subList")); }
    let sub = vm.alloc_obj("Ljava/util/ArrayList$SubList;")?;
    vm.set_instance_field(sub, "parent", Val::Ref(parent))?;
    vm.set_instance_field(sub, "offset", Val::Int(offset + from))?;
    vm.set_instance_field(sub, "size", Val::Int(to - from))?;
    Ok(Val::Ref(sub))
}
fn native_sub_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (parent, offset, size) = sub_state(vm, args[0].as_ref());
    let out = vm.alloc_array("[Ljava/lang/Object;", size.max(0) as usize, Val::Ref(0))?;
    for i in 0..size {
        let v = match vm.invoke_virtual(parent, "get(I)Ljava/lang/Object;", &[Val::Int(offset + i)]) { Ok(v) => v, Err(_) => Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i as usize] = v; }
    }
    Ok(Val::Ref(out))
}
fn native_al_sub_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, _) = al_state(vm, r);
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    if from < 0 || to > size || from > to { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.subList")); }
    let sub = vm.alloc_obj("Ljava/util/ArrayList$SubList;")?;
    vm.set_instance_field(sub, "parent", Val::Ref(r))?;
    vm.set_instance_field(sub, "offset", Val::Int(from))?;
    vm.set_instance_field(sub, "size", Val::Int(to - from))?;
    Ok(Val::Ref(sub))
}
fn list_sort_values(vm: &mut Vm, r: u32, cmp: u32) -> Result<Val, VmError> {
    let (size, data) = al_state(vm, r);
    if size <= 1 || data == 0 { return Ok(Val::Int(0)); }
    let mut vals: Vec<Val> = {
        let a = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        a.into_iter().take(size as usize).collect()
    };
    let n = vals.len();
    if n <= 1 { return Ok(Val::Int(0)); }
    let mut buf: Vec<Val> = alloc::vec![Val::Ref(0); n];
    let mut width = 1usize;
    while width < n {
        let mut i = 0usize;
        while i < n {
            let mid = (i + width).min(n);
            let end = (i + 2 * width).min(n);
            let (mut l, mut rr, mut k) = (i, mid, i);
            while l < mid && rr < end {
                let c = if cmp != 0 {
                    vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[vals[l], vals[rr]]).map(|v| v.as_int()).unwrap_or(0)
                } else {
                    list_default_cmp(vm, vals[l], vals[rr])
                };
                if c <= 0 { buf[k] = vals[l]; l += 1; } else { buf[k] = vals[rr]; rr += 1; }
                k += 1;
            }
            while l < mid { buf[k] = vals[l]; l += 1; k += 1; }
            while rr < end { buf[k] = vals[rr]; rr += 1; k += 1; }
            i += 2 * width;
        }
        core::mem::swap(&mut vals, &mut buf);
        width *= 2;
    }
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
        for (idx, v) in vals.into_iter().enumerate() { if idx < a.len() { a[idx] = v; } }
    }
    Ok(Val::Int(0))
}
fn list_default_cmp(vm: &mut Vm, a: Val, b: Val) -> i32 {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return 0; }
    if ar == 0 { return -1; }
    if br == 0 { return 1; }
    if let Ok(v) = vm.invoke_virtual(ar, "compareTo(Ljava/lang/Object;)I", &[b]) { return v.as_int(); }
    let an = match vm.get_instance_field(ar, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    let bn = match vm.get_instance_field(br, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    if an < bn { -1 } else if an > bn { 1 } else { 0 }
}
fn native_al_sort(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    list_sort_values(vm, r, cmp)
}
fn native_coll_sort(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    list_sort_values(vm, r, cmp)
}
fn native_coll_sort_null(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    list_sort_values(vm, r, 0)
}
fn native_coll_reverse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    let (size, data) = al_state(vm, r);
    if data == 0 || size <= 1 { return Ok(Val::Int(0)); }
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data {
        let n = (size as usize).min(a.len());
        for i in 0..n / 2 { a.swap(i, n - 1 - i); }
    }
    Ok(Val::Int(0))
}
fn coll_iter_values(vm: &mut Vm, coll: u32) -> Result<Vec<Val>, VmError> {
    let mut out = Vec::new();
    if coll == 0 { return Ok(out); }
    let it = vm.invoke_virtual(coll, "iterator()Ljava/util/Iterator;", &[])?;
    let itr = it.as_ref();
    if itr == 0 { return Ok(out); }
    for _ in 0..1_000_000 {
        let has = vm.invoke_virtual(itr, "hasNext()Z", &[]).map(|v| v.as_int() != 0).unwrap_or(false);
        if !has { break; }
        let v = vm.invoke_virtual(itr, "next()Ljava/lang/Object;", &[])?;
        out.push(v);
    }
    Ok(out)
}
fn native_coll_max(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let coll = args[0].as_ref();
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let items = coll_iter_values(vm, coll)?;
    let mut best: Option<Val> = None;
    for v in items {
        match best {
            None => best = Some(v),
            Some(b) => {
                let c = if cmp != 0 { vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[v, b]).map(|x| x.as_int()).unwrap_or(0) } else { list_default_cmp(vm, v, b) };
                if c > 0 { best = Some(v); }
            }
        }
    }
    Ok(best.unwrap_or(Val::Ref(0)))
}
fn native_coll_min(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let coll = args[0].as_ref();
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let items = coll_iter_values(vm, coll)?;
    let mut best: Option<Val> = None;
    for v in items {
        match best {
            None => best = Some(v),
            Some(b) => {
                let c = if cmp != 0 { vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[v, b]).map(|x| x.as_int()).unwrap_or(0) } else { list_default_cmp(vm, v, b) };
                if c < 0 { best = Some(v); }
            }
        }
    }
    Ok(best.unwrap_or(Val::Ref(0)))
}
fn native_coll_frequency(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let coll = args[0].as_ref();
    let needle = args.get(1).copied().unwrap_or(Val::Ref(0));
    let items = coll_iter_values(vm, coll)?;
    let mut n = 0i32;
    for v in items {
        let eq = if v.as_ref() == needle.as_ref() { true } else if v.as_ref() != 0 && needle.as_ref() != 0 {
            vm.invoke_virtual(v.as_ref(), "equals(Ljava/lang/Object;)Z", &[needle]).map(|x| x.as_int() != 0).unwrap_or(false)
        } else { false };
        if eq { n += 1; }
    }
    Ok(Val::Int(n))
}
fn native_al_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_al_tostring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let mut s = String::from("[");
    for i in 0..size {
        if i > 0 { s.push_str(", "); }
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
        let vr = v.as_ref();
        if vr == 0 { s.push_str("null"); }
        else if let Some(x) = vm.str_of(vr).map(String::from) { s.push_str(&x); }
        else { let t = vm.invoke_virtual(vr, "toString()Ljava/lang/String;", &[])?; if let Some(x) = vm.str_of(t.as_ref()).map(String::from) { s.push_str(&x); } }
    }
    s.push(']');
    let x = vm.alloc_string(&s); Ok(Val::Ref(x))
}
fn svm_list_size(vm: &mut Vm, r: u32) -> i32 { let (s, _) = al_state(vm, r); s }

fn native_updater_new2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args[0] = receiver? static method: args: class, fieldName (no receiver for static native)
    let last = args.last().map(|v| v.as_ref()).unwrap_or(0);
    let name = vm.str_of(last).map(String::from).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/concurrent/atomic/AtomicLongFieldUpdater;")?;
    let sr = vm.alloc_string(&name);
    vm.set_instance_field(r, "field", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_updater_new_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let last = args.last().map(|v| v.as_ref()).unwrap_or(0);
    let name = vm.str_of(last).map(String::from).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;")?;
    let sr = vm.alloc_string(&name);
    vm.set_instance_field(r, "field", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_updater_get_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if f.is_empty() || obj == 0 { return Ok(Val::Int(0)); }
    match vm.get_instance_field(obj, &f) { Ok(v) => Ok(Val::Int(v.as_int())), Err(_) => Ok(Val::Int(0)) }
}
fn native_updater_set_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(v)); }
    Ok(Val::Int(0))
}
fn native_updater_cas_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let expect = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    if f.is_empty() || obj == 0 { return Ok(Val::Int(0)); }
    let cur = vm.get_instance_field(obj, &f).map(|v| v.as_int()).unwrap_or(0);
    if cur == expect { let _ = vm.set_instance_field(obj, &f, Val::Int(args.get(3).map(|v| v.as_int()).unwrap_or(0))); Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_updater_get_set_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    native_updater_set_int(vm, args)?;
    Ok(Val::Int(cur))
}
fn native_updater_inc_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(cur + 1)); }
    Ok(Val::Int(cur + 1))
}
fn native_updater_get_inc_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(cur + 1)); }
    Ok(Val::Int(cur))
}
fn native_updater_dec_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(cur - 1)); }
    Ok(Val::Int(cur - 1))
}
fn native_updater_add_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    let delta = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(cur + delta)); }
    Ok(Val::Int(cur + delta))
}
fn native_updater_get_add_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_int(vm, args)?.as_int();
    let delta = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Int(cur + delta)); }
    Ok(Val::Int(cur))
}
fn updater_name(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "field") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn native_updater_get_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if f.is_empty() || obj == 0 { return Ok(Val::Long(0)); }
    match vm.get_instance_field(obj, &f) { Ok(v) => Ok(Val::Long(v.as_long())), Err(_) => Ok(Val::Long(0)) }
}
fn native_updater_set_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(v)); }
    Ok(Val::Int(0))
}
fn native_updater_cas_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let expect = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let info = vm.obj(obj).map(|o| o.class.clone()).unwrap_or_default();
    if f.is_empty() || obj == 0 { return Ok(Val::Int(0)); }
    let cur = vm.get_instance_field(obj, &f).map(|v| v.as_long()).unwrap_or(0);
    if cur == expect { let _ = vm.set_instance_field(obj, &f, Val::Long(args.get(3).map(|v| v.as_long()).unwrap_or(0))); let _ = info; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_updater_get_set_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    native_updater_set_long(vm, args)?;
    Ok(Val::Long(cur))
}
fn native_updater_inc_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(cur + 1)); }
    Ok(Val::Long(cur + 1))
}
fn native_updater_get_inc_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(cur + 1)); }
    Ok(Val::Long(cur))
}
fn native_updater_dec_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(cur - 1)); }
    Ok(Val::Long(cur - 1))
}
fn native_updater_add_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    let delta = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(cur + delta)); }
    Ok(Val::Long(cur + delta))
}
fn native_updater_get_add_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = native_updater_get_long(vm, args)?.as_long();
    let delta = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let f = updater_name(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, Val::Long(cur + delta)); }
    Ok(Val::Long(cur))
}
fn native_ara_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let arr = vm.alloc_array("[Ljava/lang/Object;", n as usize, Val::Ref(0))?;
    vm.set_instance_field(r, "array", Val::Ref(arr))?;
    vm.set_instance_field(r, "len", Val::Int(n))?;
    Ok(Val::Int(0))
}
fn native_ara_len(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "len")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn ara_data(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "array") { Ok(Val::Ref(a)) => a, _ => 0 }
}
fn native_ara_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ara_data(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if a == 0 || i < 0 { return Ok(Val::Ref(0)); }
    if let crate::vm::ObjData::Array(ref v) = vm.obj(a)?.data { if (i as usize) < v.len() { return Ok(v[i as usize]); } }
    Ok(Val::Ref(0))
}
fn native_ara_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ara_data(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let val = args.get(2).copied().unwrap_or(Val::Ref(0));
    if a != 0 && i >= 0 { if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(a)?.data { if (i as usize) < v.len() { v[i as usize] = val; } } }
    Ok(Val::Int(0))
}
fn native_ara_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let old = native_ara_get(vm, args)?;
    native_ara_set(vm, args)?;
    Ok(old)
}
fn native_ara_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // compareAndSet(index, expect, update): write args[3], not args[2].
    let a = ara_data(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let cur = native_ara_get(vm, args)?.as_ref();
    let expect = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if cur == expect {
        let upd = args.get(3).copied().unwrap_or(Val::Ref(0));
        if a != 0 && i >= 0 { if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(a)?.data { if (i as usize) < v.len() { v[i as usize] = upd; } } }
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_identity_long(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(args.get(1).unwrap_or(&args[0]).as_long())) }
fn native_timeunit_clinit(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let units: [(&str, i64); 7] = [
        ("NANOSECONDS", 1), ("MICROSECONDS", 1000), ("MILLISECONDS", 1000000),
        ("SECONDS", 1000000000), ("MINUTES", 60_000_000_000), ("HOURS", 3_600_000_000_000),
        ("DAYS", 86_400_000_000_000),
    ];
    for (i, (f, ns)) in units.iter().enumerate() {
        let v = vm.alloc_obj("Ljava/util/concurrent/TimeUnit;")?;
        let nm = vm.alloc_string(f);
        vm.set_instance_field(v, "name", Val::Ref(nm))?;
        vm.set_instance_field(v, "nanos", Val::Long(*ns))?;
        vm.set_instance_field(v, "ordinal", Val::Int(i as i32))?;
        vm.set_static_field("Ljava/util/concurrent/TimeUnit;", f, Val::Ref(v))?;
    }
    Ok(Val::Int(0))
}
fn timeunit_nanos(vm: &Vm, unit: u32) -> i64 {
    match vm.get_instance_field(unit, "nanos") { Ok(Val::Long(n)) if n > 0 => n, _ => 1 }
}
fn timeunit_scale(vm: &Vm, args: &[Val], target: i64) -> i64 {
    // Runtime dispatch passes (receiver, value) for toX(J)J.
    let unit = args[0].as_ref();
    let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
    let un = timeunit_nanos(vm, unit);
    if un >= target { v.saturating_mul(un / target) } else { v / (target / un) }
}
fn native_timeunit_to_nanos(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 1))) }
fn native_timeunit_to_micros(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 1_000))) }
fn native_timeunit_to_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 1_000_000))) }
fn native_timeunit_to_seconds(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 1_000_000_000))) }
fn native_timeunit_to_minutes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 60_000_000_000))) }
fn native_timeunit_to_hours(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 3_600_000_000_000))) }
fn native_timeunit_to_days(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(timeunit_scale(vm, args, 86_400_000_000_000))) }
fn native_timeunit_convert(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Java signature: target.convert(sourceDuration, sourceUnit) converts a
    // duration expressed in sourceUnit into this (target) unit.
    let target = args[0].as_ref();
    let dur = args.get(1).map(|x| x.as_long()).unwrap_or(0);
    let source = args.get(2).map(|x| x.as_ref()).unwrap_or(0);
    let sn = timeunit_nanos(vm, source);
    let tn = timeunit_nanos(vm, target);
    Ok(Val::Long(if sn >= tn { dur.saturating_mul(sn / tn) } else { dur / (tn / sn) }))
}
fn native_timeunit_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let unit = args[0].as_ref();
    match vm.get_instance_field(unit, "name") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => {
        let s = vm.alloc_string("NANOSECONDS"); Ok(Val::Ref(s))
    } }
}
fn native_timeunit_valueof(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match vm.get_static_field("Ljava/util/concurrent/TimeUnit;", &name) { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}
fn native_timeunit_values(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let names = ["NANOSECONDS", "MICROSECONDS", "MILLISECONDS", "SECONDS", "MINUTES", "HOURS", "DAYS"];
    let arr = vm.alloc_array("[Ljava/util/concurrent/TimeUnit;", names.len(), Val::Ref(0))?;
    for (i, n) in names.iter().enumerate() {
        let v = vm.get_static_field("Ljava/util/concurrent/TimeUnit;", n).unwrap_or(Val::Ref(0));
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = v; }
    }
    Ok(Val::Ref(arr))
}
fn native_true(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_false2(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_zero_long(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn native_null_ref(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_zero(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn jv_null_ref(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
/// Resolve a class-relative resource name to an APK zip entry path.
fn class_resource_path(vm: &Vm, desc: &str, name: &str) -> String {
    if name.starts_with('/') { return String::from(name.trim_start_matches('/')); }
    let pkg = desc.strip_prefix('L').unwrap_or(desc);
    let pkg = match pkg.rfind('/') { Some(i) => &pkg[..i], None => "" };
    if pkg.is_empty() { String::from(name) } else { alloc::format!("{}/{}", pkg, name) }
}
fn native_class_get_resource(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let path = class_resource_path(vm, &desc, &name);
    if vm.host.class_resource(&path).is_none() && vm.host.fs_read(&alloc::format!("/{}", path)).is_none() {
        return Ok(Val::Ref(0));
    }
    let u = vm.alloc_obj("Ljava/net/URL;")?;
    let spec = vm.alloc_string(&alloc::format!("file:/{}", path));
    vm.set_instance_field(u, "spec", Val::Ref(spec))?;
    Ok(Val::Ref(u))
}
fn native_class_get_resource_as_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let path = class_resource_path(vm, &desc, &name);
    let bytes = vm.host.class_resource(&path).or_else(|| vm.host.fs_read(&alloc::format!("/{}", path)));
    match bytes {
        Some(b) => {
            let arr = vm.alloc_array("[B", b.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
                for (i, x) in b.iter().enumerate() { v[i] = Val::Int(*x as i8 as i32); }
            }
            let s = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
            let _ = vm.invoke_virtual(s, "<init>([B)V", &[Val::Ref(arr)]);
            Ok(Val::Ref(s))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn jv_identity_arg1(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.get(1).map(|v| v.as_ref()).unwrap_or(0))) }
fn native_new_executor(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/concurrent/ThreadPoolExecutor;")?; Ok(Val::Ref(r))
}
fn native_new_scheduled_executor(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/concurrent/ScheduledThreadPoolExecutor;")?; Ok(Val::Ref(r))
}
fn run_on_worker_thread(vm: &mut Vm, task: u32) {
    // Executor tasks run "off the main thread" as far as app code can tell:
    // swap Thread.currentThread() to a worker Thread identity while running
    // (Room's assertNotMainThread, ArchTaskExecutor.isMainThread, etc.).
    let prev = vm.current_thread;
    let worker = if let Some(t) = prev {
        if Some(t) != vm.main_thread && vm.get_instance_field(t, "daemon").map(|v| v.as_int() == 0).unwrap_or(true) {
            Some(t)
        } else { None }
    } else { None };
    let w = match worker {
        Some(t) => t,
        None => {
            // Create a fresh Thread object for the task; the main thread object
            // (if any) must not match this identity.
            let t = match vm.alloc_obj("Ljava/lang/Thread;") {
                Ok(t) => t,
                Err(_) => { let _ = vm.invoke_virtual(task, "run()V", &[]); return; }
            };
            let n = vm.alloc_string("pool-1-thread-1");
            let _ = vm.set_instance_field(t, "name", Val::Ref(n));
            let _ = vm.set_instance_field(t, "tid", Val::Int(2));
            t
        }
    };
    vm.current_thread = Some(w);
    if let Err(e) = vm.invoke_virtual(task, "run()V", &[]) {
        // Exceptions from executor tasks are swallowed (as with a worker pool);
        // record them for diagnostics when throw tracing is on.
        if vm.throw_trace {
            let msg = match &e {
                VmError::Throw(r) => vm.exc_message(*r),
                VmError::Fatal(s) => s.clone(),
            };
            vm.log_lines.push(alloc::format!("[executor-throw] {}", msg));
        }
    }
    vm.current_thread = prev;
}
fn native_futuretask_init_callable(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "callable", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "state", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_futuretask_init_runnable(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let state = args.get(2).copied().unwrap_or(Val::Ref(0));
    vm.reg_inst_field("Ljava/util/concurrent/FutureTask;", "runnable", "Ljava/lang/Runnable;");
    let _ = vm.set_instance_field(r, "outcome", state);
    // Wrap the Runnable as a Callable-like: store it in callable; native run handles Runnable objects.
    let _ = vm.set_instance_field(r, "callable", args.get(1).copied().unwrap_or(Val::Ref(0)));
    vm.set_instance_field(r, "state", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_futuretask_run(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    let st = vm.get_instance_field(r, "state").map(|v| v.as_int()).unwrap_or(0);
    if st != 0 { return Ok(Val::Int(0)); }
    let c = vm.get_instance_field(r, "callable").map(|v| v.as_ref()).unwrap_or(0);
    let mut outcome = Val::Ref(0);
    if c != 0 {
        // If the stored object is a Callable (has call()), invoke call(); if it is a
        // plain Runnable (constructor(Runnable, result)), invoke run().
        let cls = vm.class_of(c).map(String::from).unwrap_or_default();
        let is_callable = vm.find_method(&cls, "call()Ljava/lang/Object;").is_some() && {
            // Runnable also can be a Callable only if it defines call(); use call if overridden.
            let m = vm.find_method(&cls, "call()Ljava/lang/Object;");
            m.map(|(o, _)| o != "Ljava/lang/Object;").unwrap_or(false)
        };
        if is_callable {
            outcome = match vm.invoke_virtual(c, "call()Ljava/lang/Object;", &[]) {
                Ok(v) => v,
                Err(_) => Val::Ref(0),
            };
        } else {
            let _ = vm.invoke_virtual(c, "run()V", &[]);
            outcome = vm.get_instance_field(r, "outcome").unwrap_or(Val::Ref(0));
        }
    }
    let _ = vm.set_instance_field(r, "outcome", outcome);
    vm.set_instance_field(r, "state", Val::Int(1))?;
    // Virtual dispatch: FutureTask subclasses (AsyncTask's) override done().
    let _ = vm.invoke_virtual(r, "done()V", &[]);
    Ok(Val::Int(0))
}
fn native_futuretask_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Ref(0)); }
    Ok(vm.get_instance_field(r, "outcome").unwrap_or(Val::Ref(0)))
}
fn native_futuretask_cancel(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    let st = vm.get_instance_field(r, "state").map(|v| v.as_int()).unwrap_or(0);
    if st == 0 {
        let _ = vm.set_instance_field(r, "state", Val::Int(3));
        let _ = vm.invoke_virtual(r, "done()V", &[]);
        return Ok(Val::Int(1));
    }
    Ok(Val::Int(0))
}
fn native_futuretask_is_done(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(if vm.get_instance_field(r, "state").map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))
}
fn native_futuretask_is_cancelled(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(if vm.get_instance_field(r, "state").map(|v| v.as_int()).unwrap_or(0) == 3 { 1 } else { 0 }))
}
fn exec_shutdown_val(vm: &mut Vm, r: u32) -> bool {
    match vm.get_instance_field(r, "shutdownValue") { Ok(Val::Int(v)) => v != 0, _ => false }
}
fn native_exec_shutdown(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let _ = vm.set_instance_field(args[0].as_ref(), "shutdownValue", Val::Int(1));
    Ok(Val::Int(0))
}
fn native_exec_shutdown_now(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let _ = vm.set_instance_field(args[0].as_ref(), "shutdownValue", Val::Int(1));
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?; let _ = vm.invoke_virtual(l, "<init>()V", &[]);
    Ok(Val::Ref(l))
}
fn native_exec_is_shutdown(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if exec_shutdown_val(vm, args[0].as_ref()) { 1 } else { 0 }))
}
fn native_exec_is_terminated(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if exec_shutdown_val(vm, args[0].as_ref()) { 1 } else { 0 }))
}
fn native_execute(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if task == 0 { return Ok(Val::Int(0)); }
    // OkHttp's TaskRunner coordinator is an infinite loop on its own daemon
    // thread. Run it inline (so queued tasks like TCP connects actually run)
    // but arm an idle-wait budget: once it has nothing to do and parks a few
    // times, abort the loop so the caller regains control.
    let cls = vm.class_of(task).map(String::from).unwrap_or_default();
    if cls == "Lokhttp3/internal/concurrent/TaskRunner$runnable$1;" {
        // On a real JVM each execute() starts a new coordinator thread; the
        // coordinator keeps looping and picks up ready tasks. Here the VM is
        // single-threaded: a nested execute() (from kickCoordinator while the
        // coordinator itself is running a task) must not run re-entrantly —
        // just ignore it, the outer loop drains ready tasks after each task.
        if vm.taskrunner_depth > 0 {
            return Ok(Val::Int(0));
        }
        vm.taskrunner_depth += 1;
        let prev = vm.idle_wait_budget;
        vm.idle_wait_budget = 16;
        let prev_cur = vm.current_thread;
        let t = vm.alloc_obj("Ljava/lang/Thread;").unwrap_or(0);
        if t != 0 {
            let n = vm.alloc_string("OkHttp TaskRunner");
            let _ = vm.set_instance_field(t, "name", Val::Ref(n));
            vm.current_thread = Some(t);
        }
        let res = vm.invoke_virtual(task, "run()V", &[]);
        // The inline runnable returns when idle (awaitTaskToRun() == null) or
        // unwinds from coordinatorWait (idle budget). In both cases the real
        // thread would keep running (or a new one be started later). Restore
        // the TaskRunner bookkeeping so a future kickCoordinator ->
        // startAnotherThread() can start a worker again:
        //  - coordinatorWaiting=false, or kickCoordinator only notifies;
        //  - executeCallCount=0, runCallCount=1 so startAnotherThread's guard
        //    (`executeCallCount >= runCallCount`) lets the next start through.
        // Without this, queued connect tasks never run and
        // FastFallbackExchangeFinder.awaitTcpConnect spins until the step limit.
        if let Ok(Val::Ref(tr)) = vm.get_instance_field(task, "this$0") {
            if tr != 0 {
                let _ = vm.set_instance_field(tr, "coordinatorWaiting", Val::Int(0));
                let _ = vm.set_instance_field(tr, "runCallCount", Val::Int(1));
                let _ = vm.set_instance_field(tr, "executeCallCount", Val::Int(0));
            }
        }
        if let Err(e) = res {
            if vm.throw_trace {
                let msg = match &e { VmError::Throw(r) => vm.exc_message(*r), VmError::Fatal(s) => s.clone() };
                vm.log_lines.push(alloc::format!("[executor-throw] {}", msg));
            }
        }
        vm.current_thread = prev_cur;
        vm.idle_wait_budget = prev;
        vm.taskrunner_depth -= 1;
        return Ok(Val::Int(0));
    }
    run_on_worker_thread(vm, task);
    Ok(Val::Int(0))
}
fn native_empty_set(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashSet;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    Ok(Val::Ref(r))
}
fn native_empty_map(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashMap;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    Ok(Val::Ref(r))
}
fn native_singleton_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // static method: args[0] is the element
    let r = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    let _ = vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[args.get(0).copied().unwrap_or(Val::Ref(0))]);
    Ok(Val::Ref(r))
}
fn native_singleton_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashSet;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    let _ = vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[args.get(0).copied().unwrap_or(Val::Ref(0))]);
    Ok(Val::Ref(r))
}
fn native_empty_list(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    Ok(Val::Ref(r))
}
fn native_submit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    // Executors.submit/schedule accept either a Runnable or a Callable. Run
    // the task off the main thread and return a completed FutureTask holding
    // the outcome (Callable.call() result, or the Runnable's result value).
    let r = vm.alloc_obj("Ljava/util/concurrent/FutureTask;")?;
    if task != 0 {
        // If the argument is a Callable, store it as callable; if it is a
        // Runnable (possibly with a result value), wrap it in a tiny callable
        // adapter implemented via a synthetic object with a call() method is
        // complex, so run it directly and record the outcome.
        let cls = vm.class_of(task).map(String::from).unwrap_or_default();
        let is_callable = vm.find_method(&cls, "call()Ljava/lang/Object;").is_some();
        if is_callable {
            let prev = vm.current_thread;
            let w = match vm.alloc_obj("Ljava/lang/Thread;") {
                Ok(t) => { let n = vm.alloc_string("pool-1-thread-1"); let _ = vm.set_instance_field(t, "name", Val::Ref(n)); let _ = vm.set_instance_field(t, "tid", Val::Int(2)); Some(t) }
                Err(_) => None,
            };
            if let Some(t) = w { vm.current_thread = Some(t); }
            let outcome = match vm.invoke_virtual(task, "call()Ljava/lang/Object;", &[]) {
                Ok(v) => v,
                Err(e) => {
                    if vm.throw_trace {
                        let msg = match &e { VmError::Throw(r) => vm.exc_message(*r), VmError::Fatal(s) => s.clone() };
                        vm.log_lines.push(alloc::format!("[executor-throw] {}", msg));
                    }
                    Val::Ref(0)
                }
            };
            vm.current_thread = prev;
            let _ = vm.set_instance_field(r, "callable", Val::Ref(task));
            let _ = vm.set_instance_field(r, "outcome", outcome);
            let _ = vm.set_instance_field(r, "state", Val::Int(1));
        } else {
            let result = args.get(2).copied().unwrap_or(Val::Ref(0));
            run_on_worker_thread(vm, task);
            let _ = vm.set_instance_field(r, "callable", Val::Ref(task));
            let _ = vm.set_instance_field(r, "outcome", result);
            let _ = vm.set_instance_field(r, "state", Val::Int(1));
        }
    } else {
        let _ = vm.set_instance_field(r, "state", Val::Int(1));
    }
    Ok(Val::Ref(r))
}
fn native_observable_notify(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arg = args.get(1).copied().unwrap_or(Val::Ref(0));
    let changed = vm.get_instance_field(r, "changed").map(|v| v.as_int()).unwrap_or(0);
    if changed == 0 { return Ok(Val::Int(0)); }
    vm.set_instance_field(r, "changed", Val::Int(0))?;
    let obs = vm.get_instance_field(r, "obs").map(|v| v.as_ref()).unwrap_or(0);
    if obs != 0 {
        let snap = vm.invoke_virtual(obs, "toArray()[Ljava/lang/Object;", &[])?;
        let items: Vec<Val> = match vm.obj(snap.as_ref()) { Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
        for o in items {
            if o.as_ref() != 0 {
                let _ = vm.invoke_virtual(o.as_ref(), "update(Ljava/util/Observable;Ljava/lang/Object;)V", &[Val::Ref(r), arg]);
            }
        }
    }
    Ok(Val::Int(0))
}
fn native_abstract_coll_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    // Subclasses of AbstractCollection implement size(); use the virtual call.
    vm.invoke_virtual(r, "size()I", &[])
}
fn native_abstract_coll_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = vm.invoke_virtual(r, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(if n == 0 { 1 } else { 0 }))
}
fn native_abstract_coll_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let needle = args.get(1).copied().unwrap_or(Val::Ref(0));
    let it = vm.invoke_virtual(r, "iterator()Ljava/util/Iterator;", &[])?;
    let ir = it.as_ref();
    if ir == 0 { return Ok(Val::Int(0)); }
    let mut guard = 0;
    loop {
        guard += 1; if guard > 1_000_000 { break; }
        let has = vm.invoke_virtual(ir, "hasNext()Z", &[])?.as_int();
        if has == 0 { break; }
        let v = vm.invoke_virtual(ir, "next()Ljava/lang/Object;", &[])?;
        if al_eq(vm, v, needle) { return Ok(Val::Int(1)); }
    }
    Ok(Val::Int(0))
}
fn native_abstract_coll_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let it = vm.invoke_virtual(r, "iterator()Ljava/util/Iterator;", &[])?;
    let ir = it.as_ref();
    let mut items: Vec<Val> = Vec::new();
    if ir != 0 {
        let mut guard = 0;
        loop {
            guard += 1; if guard > 1_000_000 { break; }
            let has = vm.invoke_virtual(ir, "hasNext()Z", &[])?.as_int();
            if has == 0 { break; }
            items.push(vm.invoke_virtual(ir, "next()Ljava/lang/Object;", &[])?);
        }
    }
    let arr = vm.alloc_array("[Ljava/lang/Object;", items.len(), Val::Ref(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, v) in items.into_iter().enumerate() { a[i] = v; }
    }
    Ok(Val::Ref(arr))
}
fn native_abstract_coll_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let mut s = String::from("[");
    for i in 0..size {
        if i > 0 { s.push_str(", "); }
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[i as usize] } else { Val::Ref(0) };
        let vr = v.as_ref();
        if vr == 0 { s.push_str("null"); }
        else if let Some(x) = vm.str_of(vr).map(String::from) { s.push_str(&x); }
        else { let t = vm.invoke_virtual(vr, "toString()Ljava/lang/String;", &[])?; if let Some(x) = vm.str_of(t.as_ref()).map(String::from) { s.push_str(&x); } }
    }
    s.push(']');
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn native_abstract_list_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // java.util.List.equals: same size and element-wise equals (in order).
    let a = args[0].as_ref();
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if b == 0 { return Ok(Val::Int(0)); }
    let bcls = vm.class_of(b).map(String::from).unwrap_or_default();
    if bcls.is_empty() { return Ok(Val::Int(0)); }
    let na = vm.invoke_virtual(a, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    let nb = vm.invoke_virtual(b, "size()I", &[]).map(|v| v.as_int()).unwrap_or(-1);
    if na != nb { return Ok(Val::Int(0)); }
    for i in 0..na {
        let va = vm.invoke_virtual(a, "get(I)Ljava/lang/Object;", &[Val::Int(i)]).unwrap_or(Val::Ref(0));
        let vb = vm.invoke_virtual(b, "get(I)Ljava/lang/Object;", &[Val::Int(i)]).unwrap_or(Val::Ref(0));
        let ar = va.as_ref(); let br = vb.as_ref();
        if ar == br { continue; }
        if ar == 0 || br == 0 { return Ok(Val::Int(0)); }
        let eq = if let (Some(sa), Some(sb)) = (vm.str_of(ar).map(String::from), vm.str_of(br).map(String::from)) {
            sa == sb
        } else {
            vm.invoke_virtual(ar, "equals(Ljava/lang/Object;)Z", &[Val::Ref(br)]).map(|v| v.as_int() != 0).unwrap_or(false)
        };
        if !eq { return Ok(Val::Int(0)); }
    }
    Ok(Val::Int(1))
}
fn native_abstract_list_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref();
    let (size, data) = al_state(vm, a);
    let mut h: i32 = 1;
    for i in 0..size {
        let v = if let crate::vm::ObjData::Array(ref arr) = vm.obj(data)?.data { arr[i as usize] } else { Val::Ref(0) };
        let vr = v.as_ref();
        let e = if vr == 0 { 0 } else if let Some(x) = vm.str_of(vr).map(String::from) { let mut y: i32 = 0; for c in x.chars() { y = y.wrapping_mul(31).wrapping_add(c as i32); } y } else { vm.invoke_virtual(vr, "hashCode()I", &[]).map(|v| v.as_int()).unwrap_or(0) };
        h = h.wrapping_mul(31).wrapping_add(e);
    }
    Ok(Val::Int(h))
}
fn native_al_add_void(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_al_add(vm, args)?; Ok(Val::Int(0)) }
fn native_ad_add_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_al_add_at(vm, &[args[0], Val::Int(0), args[1]])?;
    Ok(Val::Int(0))
}
fn native_ad_remove_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, _) = al_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    native_al_remove_at(vm, &[Val::Ref(r), Val::Int(size - 1)])
}
fn native_ad_poll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (mut size, _) = al_state(vm, r);
    if size <= 0 {
        if args.len() >= 3 {
            blocking_queue_wait(vm, r, args);
            let (s2, _) = al_state(vm, r);
            size = s2;
        }
        if size <= 0 { return Ok(Val::Ref(0)); }
    }
    native_al_remove_at(vm, &[Val::Ref(r), Val::Int(0)])
}
/// Blocking wait used by `poll(timeout, unit)` on blocking queues/deques.
/// On a real JVM the caller parks until an item arrives or the timeout
/// expires, while other threads (OkHttp's TaskRunner coordinator, background
/// workers) run. This VM is single-threaded, so while waiting we cooperatively
/// run the OkHttp TaskRunner coordinator and queued background tasks and let
/// real time elapse. Without this, callers like FastFallbackExchangeFinder spin
/// until the step limit waiting for a TCP connect result that never arrives.
fn blocking_queue_wait(vm: &mut Vm, r: u32, args: &[Val]) {
    let unit = args[2].as_ref();
    let timeout_ns = args[1].as_long().max(0).saturating_mul(timeunit_nanos(vm, unit).max(1));
    let timeout_ms = (timeout_ns / 1_000_000).clamp(1, 20);
    // Bounded real-time wait: OkHttp calls poll(250ms) in a loop while a
    // connect is in flight; cooperative pumping runs the TaskRunner
    // coordinator, and a short real sleep lets host I/O threads finish.
    let limit_steps = 6;
    let mut rounds = 0;
    while rounds < limit_steps {
        let (s2, _) = al_state(vm, r);
        if s2 > 0 { break; }
        pump_okhttp_taskrunner(vm);
        let _ = vm.pump_background_tasks(64) + vm.pump_daemon_threads(64);
        let (s3, _) = al_state(vm, r);
        if s3 > 0 { break; }
        let step = (timeout_ms / limit_steps).max(1);
        vm.host.sleep_ms(step);
        rounds += 1;
    }
}
/// Cooperatively run OkHttp's TaskRunner coordinator (the daemon thread that
/// executes queued connect/cleanup tasks) while another thread is parked.
fn pump_okhttp_taskrunner(vm: &mut Vm) {
    if vm.taskrunner_depth > 0 { return; }
    let tr = match vm.get_static_field("Lokhttp3/internal/concurrent/TaskRunner;", "INSTANCE") {
        Ok(Val::Ref(t)) if t != 0 => t,
        _ => return,
    };
    let runnable = match vm.get_instance_field(tr, "runnable") { Ok(Val::Ref(x)) if x != 0 => x, _ => return };
    vm.taskrunner_depth += 1;
    let prev = vm.idle_wait_budget;
    vm.idle_wait_budget = 8;
    let prev_cur = vm.current_thread;
    let t = vm.alloc_obj("Ljava/lang/Thread;").unwrap_or(0);
    if t != 0 {
        let n = vm.alloc_string("OkHttp TaskRunner");
        let _ = vm.set_instance_field(t, "name", Val::Ref(n));
        vm.current_thread = Some(t);
    }
    let _ = vm.invoke_virtual(runnable, "run()V", &[]);
    let _ = vm.set_instance_field(tr, "coordinatorWaiting", Val::Int(0));
    let _ = vm.set_instance_field(tr, "runCallCount", Val::Int(1));
    let _ = vm.set_instance_field(tr, "executeCallCount", Val::Int(0));
    vm.current_thread = prev_cur;
    vm.idle_wait_budget = prev;
    vm.taskrunner_depth -= 1;
}
fn native_ad_peek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { Ok(a[0]) } else { Ok(Val::Ref(0)) }
}
fn native_it_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, index) = it_list(vm, r);
    if it_reverse(vm, r) {
        if index < 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "iterator exhausted")); }
        vm.set_instance_field(r, "index", Val::Int(index - 1))?;
        let _ = vm.set_instance_field(r, "lastRet", Val::Int(index));
        return Ok(list_get_virtual(vm, list, index));
    }
    let size = list_size_virtual(vm, list);
    if index >= size { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "iterator exhausted")); }
    vm.set_instance_field(r, "index", Val::Int(index + 1))?;
    let _ = vm.set_instance_field(r, "lastRet", Val::Int(index));
    Ok(list_get_virtual(vm, list, index))
}
fn native_it_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, _index) = it_list(vm, r);
    let last = match vm.get_instance_field(r, "lastRet") { Ok(Val::Int(v)) => v, _ => -1 };
    if last < 0 { return Err(vm.make_exception("Ljava/lang/IllegalStateException;", "no last element")); }
    let _ = native_al_remove_at(vm, &[Val::Ref(list), Val::Int(last)])?;
    vm.set_instance_field(r, "index", Val::Int(last))?;
    vm.set_instance_field(r, "lastRet", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn native_it_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, _index) = it_list(vm, r);
    let last = match vm.get_instance_field(r, "lastRet") { Ok(Val::Int(v)) => v, _ => -1 };
    if last < 0 { return Err(vm.make_exception("Ljava/lang/IllegalStateException;", "no last element")); }
    let cls = vm.class_of(list).map(String::from).unwrap_or_default();
    if cls == "Ljava/util/ArrayList;" || cls == "Ljava/util/AbstractList;" || cls == "Ljava/util/List;" || cls == "Ljava/util/ArrayDeque;" {
        let _ = native_al_set(vm, &[Val::Ref(list), Val::Int(last), args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    } else {
        let _ = vm.invoke_virtual(list, "set(ILjava/lang/Object;)Ljava/lang/Object;", &[Val::Int(last), args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    }
    Ok(Val::Int(0))
}
fn native_it_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, index) = it_list(vm, r);
    let _ = native_al_add_at(vm, &[Val::Ref(list), Val::Int(index), args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    vm.set_instance_field(r, "index", Val::Int(index + 1))?;
    vm.set_instance_field(r, "lastRet", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn native_it_has_previous(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (_list, index) = it_list(vm, r);
    Ok(Val::Int(if index > 0 { 1 } else { 0 }))
}
fn native_it_previous(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, index) = it_list(vm, r);
    if index <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "no previous")); }
    vm.set_instance_field(r, "index", Val::Int(index - 1))?;
    vm.set_instance_field(r, "lastRet", Val::Int(index - 1))?;
    Ok(list_get_virtual(vm, list, index - 1))
}
fn native_it_next_index(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_list, index) = it_list(vm, args[0].as_ref());
    Ok(Val::Int(index))
}
fn native_it_previous_index(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_list, index) = it_list(vm, args[0].as_ref());
    Ok(Val::Int(index - 1))
}
fn native_abstract(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    if vm.throw_trace {
        let mut ctx = String::new();
        for f in vm.call_names.iter().rev().take(8) { ctx.push_str(" <- "); ctx.push_str(f); }
        vm.log_lines.push(alloc::format!("[absdbg]{}", ctx));
    }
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

pub const ACC_PROTECTED: u32 = 0x0004;
/// Native java.lang.Object.<init>: no-op (kept as a native so generic_android_stub
/// is never invoked for java.lang.Object.<init> and allocates a fresh object that
/// would overwrite the caller's newly-created `this`).
fn native_object_init(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_object_get_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args[0].as_ref();
    let cls = vm.class_of(o).map(String::from).unwrap_or_else(|_| String::from("Ljava/lang/Object;"));
    let r = vm.alloc_class_obj(&cls)?;
    Ok(Val::Ref(r))
}
fn native_object_clone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let data = match vm.obj(r)?.data { crate::vm::ObjData::Array(ref a) => crate::vm::ObjData::Array(a.clone()), _ => crate::vm::ObjData::None };
    let class = vm.obj(r)?.class.clone();
    let fields = vm.obj(r)?.fields.clone();
    let r = vm.alloc_raw(crate::vm::Obj { class, fields, data });
    Ok(Val::Ref(r))
}
fn native_object_hash_code(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    Ok(Val::Int(if r == 0 { 0 } else { (r as i32).wrapping_mul(0x9e3779b1u32 as i32) }))
}
fn native_object_equals(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if args[0].as_ref() == args.get(1).map(|v| v.as_ref()).unwrap_or(0) { 1 } else { 0 }))
}
fn native_object_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r0 = args[0].as_ref();
    let cls = vm.class_of(r0).map(String::from).unwrap_or_else(|_| String::from("?"));
    // JDK Object.toString(): getClass().getName() + "@" + hashCode (hex).
    let name = if cls.starts_with('[') {
        // array descriptors: "[I" -> "[I", "[Ljava.lang.String;" -> "[Ljava.lang.String;"
        let base = cls.replace('/', ".");
        base
    } else {
        cls.strip_prefix('L').unwrap_or(&cls).trim_end_matches(';').replace('/', ".")
    };
    let hash = crate::javautil::native_objects_hash_pub(vm, &[Val::Ref(r0)]).map(|v| v.as_int()).unwrap_or(0);
    let s = alloc::format!("{}@{:x}", name, hash as u32);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}

fn native_long_signum(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let v = a[0].as_long(); Ok(Val::Int(if v > 0 { 1 } else if v < 0 { -1 } else { 0 })) }
fn short_val(vm: &mut Vm, r: u32) -> i32 { vm.get_instance_field(r, "value").map(|x| x.as_int()).unwrap_or(0) }
fn native_short_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(short_val(vm, a[0].as_ref()) as i16 as i32)) }
fn native_short_int_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(short_val(vm, a[0].as_ref()) as i16 as i32)) }
fn native_short_long_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(short_val(vm, a[0].as_ref()) as i16 as i64)) }
fn native_short_float_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(short_val(vm, a[0].as_ref()) as i16 as f32)) }
fn native_short_double_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(short_val(vm, a[0].as_ref()) as i16 as f64)) }
fn native_short_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = short_val(vm, a[0].as_ref()) as i16 as i32;
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(1)); }
    let ov = vm.invoke_virtual(o, "shortValue()S", &[]).map(|x| x.as_int()).unwrap_or(0);
    Ok(Val::Int(if me < ov { -1 } else if me > ov { 1 } else { 0 }))
}
fn native_short_equals(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = short_val(vm, a[0].as_ref()) as i16 as i32;
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let ov = vm.invoke_virtual(o, "shortValue()S", &[]).map(|x| x.as_int()).unwrap_or(0);
    Ok(Val::Int(if me == ov { 1 } else { 0 }))
}
fn native_short_hash(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(short_val(vm, a[0].as_ref()) as i16 as i32)) }
fn native_long_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_long()).unwrap_or(0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(1)); }
    let ov = vm.invoke_virtual(o, "longValue()J", &[]).map(|v| v.as_long()).unwrap_or(0);
    Ok(Val::Int(if me < ov { -1 } else if me > ov { 1 } else { 0 }))
}
fn native_boolean_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_int() != 0).unwrap_or(false);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(1)); }
    let ov = vm.invoke_virtual(o, "booleanValue()Z", &[]).map(|v| v.as_int() != 0).unwrap_or(false);
    Ok(Val::Int(if me == ov { 0 } else if !me { -1 } else { 1 }))
}
fn native_integer_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_int()).unwrap_or(0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "compareTo")); }
    let ov = vm.invoke_virtual(o, "intValue()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(if me < ov { -1 } else if me > ov { 1 } else { 0 }))
}
fn native_integer_compare_to_obj(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_integer_compare_to(vm, a) }
fn native_float_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float()).unwrap_or(0.0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "compareTo")); }
    let ov = vm.invoke_virtual(o, "floatValue()F", &[]).map(|v| v.as_float()).unwrap_or(0.0);
    Ok(Val::Int(if me < ov { -1 } else if me > ov { 1 } else { 0 }))
}
fn native_float_compare_to_obj(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_float_compare_to(vm, a) }
fn native_double_compare_to(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double()).unwrap_or(0.0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "compareTo")); }
    let ov = vm.invoke_virtual(o, "doubleValue()D", &[]).map(|v| v.as_double()).unwrap_or(0.0);
    Ok(Val::Int(if me < ov { -1 } else if me > ov { 1 } else { 0 }))
}
fn native_double_compare_to_obj(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_double_compare_to(vm, a) }
fn native_float_hash(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let f = a[0].as_float(); Ok(Val::Int(if f.is_nan() { 0x7fc00000 } else { f.to_bits() as i32 })) }
fn native_float_hash_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float().is_nan()).unwrap_or(false) { 0x7fc00000 } else { vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float().to_bits() as i32).unwrap_or(0) })) }
fn native_float_equals(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float()).unwrap_or(0.0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let ov = vm.invoke_virtual(o, "floatValue()F", &[]).map(|v| v.as_float()).unwrap_or(f32::NAN);
    Ok(Val::Int(if (me.is_nan() && ov.is_nan()) || me.to_bits() == ov.to_bits() { 1 } else { 0 }))
}
fn native_float_int_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float() as i32).unwrap_or(0))) }
fn native_float_long_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float() as i64).unwrap_or(0))) }
fn native_float_double_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float() as f64).unwrap_or(0.0))) }
fn native_float_is_nan_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float().is_nan()).unwrap_or(false) { 1 } else { 0 })) }
fn native_float_is_infinite(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if a[0].as_float().is_infinite() { 1 } else { 0 })) }
fn native_float_to_string_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_float_to_string(vm, &[Val::Float(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_float()).unwrap_or(0.0))]) }
fn native_float_parse(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let s = vm.str_of(a[0].as_ref()).unwrap_or(""); Ok(Val::Float(parse_f64(s) as f32)) }
fn native_double_hash(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let d = a[0].as_double(); Ok(Val::Int(if d.is_nan() { 0x7ff80000 } else { let b = d.to_bits(); (b ^ (b >> 32)) as i32 })) }
fn native_double_hash_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let d = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double()).unwrap_or(0.0); native_double_hash(vm, &[Val::Double(d)]) }
fn native_double_equals(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let me = vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double()).unwrap_or(0.0);
    let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let ov = vm.invoke_virtual(o, "doubleValue()D", &[]).map(|v| v.as_double()).unwrap_or(f64::NAN);
    Ok(Val::Int(if (me.is_nan() && ov.is_nan()) || me.to_bits() == ov.to_bits() { 1 } else { 0 }))
}
fn native_double_int_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double() as i32).unwrap_or(0))) }
fn native_double_long_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double() as i64).unwrap_or(0))) }
fn native_double_float_value(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double() as f32).unwrap_or(0.0))) }
fn native_double_is_nan_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double().is_nan()).unwrap_or(false) { 1 } else { 0 })) }
fn native_double_is_infinite(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double().is_infinite()).unwrap_or(false) { 1 } else { 0 })) }
fn native_double_is_infinite_s(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if a[0].as_double().is_infinite() { 1 } else { 0 })) }
fn native_double_is_finite_s(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if a[0].as_double().is_finite() { 1 } else { 0 })) }
fn native_double_to_string_inst(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_double_to_string(vm, &[Val::Double(vm.get_instance_field(a[0].as_ref(), "value").map(|v| v.as_double()).unwrap_or(0.0))]) }
fn native_double_parse(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let s = vm.str_of(a[0].as_ref()).unwrap_or(""); Ok(Val::Double(parse_f64(s))) }
fn parse_f64(s: &str) -> f64 {
    let t = s.trim();
    match t { "NaN" => return f64::NAN, "Infinity" | "+Infinity" => return f64::INFINITY, "-Infinity" => return f64::NEG_INFINITY, _ => {} }
    let (neg, body) = if let Some(r) = t.strip_prefix('-') { (true, r) } else if let Some(r) = t.strip_prefix('+') { (false, r) } else { (false, t) };
    if body.eq_ignore_ascii_case("nan") { return f64::NAN; }
    if body.eq_ignore_ascii_case("infinity") || body.eq_ignore_ascii_case("inf") { return if neg { f64::NEG_INFINITY } else { f64::INFINITY }; }
    let bytes = body.as_bytes();
    let mut i = 0usize;
    let mut mant: f64 = 0.0;
    let mut any = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() { mant = mant * 10.0 + (bytes[i] - b'0') as f64; i += 1; any = true; }
    let mut frac: f64 = 1.0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() { mant = mant * 10.0 + (bytes[i] - b'0') as f64; frac *= 10.0; i += 1; any = true; }
    }
    if !any { return f64::NAN; }
    let mut val = mant / frac;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        let mut eneg = false;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') { eneg = bytes[i] == b'-'; i += 1; }
        let mut exp: i32 = 0;
        while i < bytes.len() && bytes[i].is_ascii_digit() { exp = exp.saturating_mul(10).saturating_add((bytes[i] - b'0') as i32); i += 1; }
        if eneg { exp = -exp; }
        let mut k = 0;
        while k < exp { val *= 10.0; k += 1; }
        let mut k = 0;
        while k < -exp { val /= 10.0; k += 1; }
    }
    if i != bytes.len() { return f64::NAN; }
    if neg { -val } else { val }
}
fn native_current_time_millis(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.host.wall_ms()))
}
fn native_math_floor_div_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_long(), a[1].as_long());
    let q = x.wrapping_div(y); let r = x.wrapping_rem(y);
    Ok(Val::Long(if (r != 0) && ((x ^ y) < 0) { q - 1 } else { q }))
}
fn native_math_floor_mod_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_long(), a[1].as_long());
    let r = x.wrapping_rem(y);
    Ok(Val::Long(if (r != 0) && ((x ^ y) < 0) { r + y } else { r }))
}
fn native_math_add_exact_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_int(), a[1].as_int());
    x.checked_add(y).map(Val::Int).ok_or(VmError::Fatal(String::from("integer overflow")))
}
fn native_math_add_exact_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_long(), a[1].as_long());
    x.checked_add(y).map(Val::Long).ok_or(VmError::Fatal(String::from("long overflow")))
}
fn native_math_sub_exact_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_int(), a[1].as_int());
    x.checked_sub(y).map(Val::Int).ok_or(VmError::Fatal(String::from("integer overflow")))
}
fn native_math_sub_exact_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_long(), a[1].as_long());
    x.checked_sub(y).map(Val::Long).ok_or(VmError::Fatal(String::from("long overflow")))
}
fn native_math_mul_exact_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_int(), a[1].as_int());
    x.checked_mul(y).map(Val::Int).ok_or(VmError::Fatal(String::from("integer overflow")))
}
fn native_math_mul_exact_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let (x, y) = (a[0].as_long(), a[1].as_long());
    x.checked_mul(y).map(Val::Long).ok_or(VmError::Fatal(String::from("long overflow")))
}
fn native_math_neg_exact_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    a[0].as_int().checked_neg().map(Val::Int).ok_or(VmError::Fatal(String::from("integer overflow")))
}
fn native_math_neg_exact_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    a[0].as_long().checked_neg().map(Val::Long).ok_or(VmError::Fatal(String::from("long overflow")))
}
fn native_math_to_int_exact(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_long();
    if x < i32::MIN as i64 || x > i32::MAX as i64 { return Err(VmError::Fatal(String::from("integer overflow"))); }
    Ok(Val::Int(x as i32))
}
fn native_math_get_exponent_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let bits = a[0].as_double().to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32;
    Ok(Val::Int(if exp == 0 { -1023 } else if exp == 0x7ff { 1024 } else { exp - 1023 }))
}
fn native_math_next_after(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_double(); let dir = a[1].as_double();
    if x.is_nan() || dir.is_nan() { return Ok(Val::Double(f64::NAN)); }
    if x == dir { return Ok(Val::Double(dir)); }
    if x == 0.0 { return Ok(Val::Double(f64::from_bits(if dir > 0.0 { 1 } else { 0x8000_0000_0000_0001 }))); }
    let mut bits = x.to_bits();
    if (x > 0.0) == (dir > x) { bits = bits.wrapping_add(1); } else { bits = bits.wrapping_sub(1); }
    Ok(Val::Double(f64::from_bits(bits)))
}
fn native_math_ulp(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_double();
    if x.is_nan() { return Ok(Val::Double(f64::NAN)); }
    if x.is_infinite() { return Ok(Val::Double(f64::INFINITY)); }
    let bits = x.abs().to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let ulp_exp = if exp == 0 { 1i64 } else { exp } - 1023 - 52 + 1023;
    if ulp_exp < -1022 { Ok(Val::Double(f64::from_bits(1))) } else { Ok(Val::Double(f64::from_bits((ulp_exp as u64) << 52))) }
}
fn math_scalb_d(x: f64, n: i32) -> f64 {
    if x == 0.0 || x.is_nan() || x.is_infinite() { return x; }
    // Clamp absurd shifts to the overflow/underflow result.
    if n > 2200 { return if x > 0.0 { f64::INFINITY } else { f64::NEG_INFINITY }; }
    if n < -2200 { return if x > 0.0 { 0.0 } else { -0.0 }; }
    let mut y = x; let mut k = n;
    // 2^512 and 2^-512 (exponent fields 1535 and 511)
    while k > 1023 { y *= f64::from_bits(0x5FF0_0000_0000_0000); k -= 512; }
    while k < -1022 { y *= f64::from_bits(0x1FF0_0000_0000_0000); k += 512; }
    y * f64::from_bits(((k + 1023) as u64) << 52)
}
fn native_math_scalb_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_double(); let n = a[1].as_int();
    Ok(Val::Double(math_scalb_d(x, n)))
}
fn math_scalb_f(x: f32, n: i32) -> f32 {
    if x == 0.0 || x.is_nan() || x.is_infinite() { return x; }
    if n > 300 { return if x > 0.0 { f32::INFINITY } else { f32::NEG_INFINITY }; }
    if n < -300 { return if x > 0.0 { 0.0 } else { -0.0 }; }
    let mut y = x; let mut k = n;
    // 2^127 (0x7F000000) and 2^-126 (0x00800000)
    while k > 127 { y *= f32::from_bits(0x7F00_0000); k -= 127; }
    while k < -126 { y *= f32::from_bits(0x0080_0000); k += 126; }
    y * f32::from_bits(((k + 127) as u32) << 23)
}
fn native_math_scalb_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float(); let n = a[1].as_int();
    Ok(Val::Float(math_scalb_f(x, n)))
}
fn native_math_get_exponent_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let bits = a[0].as_float().to_bits();
    let exp = ((bits >> 23) & 0xff) as i32;
    Ok(Val::Int(if exp == 0 { -127 } else if exp == 0xff { 128 } else { exp - 127 }))
}
fn native_math_ulp_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float();
    if x.is_nan() { return Ok(Val::Float(f32::NAN)); }
    if x.is_infinite() { return Ok(Val::Float(f32::INFINITY)); }
    let bits = x.abs().to_bits();
    let exp = ((bits >> 23) & 0xff) as i32;
    Ok(Val::Float(if exp == 0 { f32::from_bits(1) } else { f32::from_bits(((exp - 127 + 127 - 23) as u32) << 23) }))
}
fn native_math_next_after_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float(); let dir = a[1].as_float();
    if x.is_nan() || dir.is_nan() { return Ok(Val::Float(f32::NAN)); }
    if x == dir { return Ok(Val::Float(dir)); }
    if x == 0.0 { return Ok(Val::Float(f32::from_bits(if dir > 0.0 { 1 } else { 0x8000_0001 }))); }
    let mut bits = x.to_bits();
    if (x > 0.0) == (dir > x) { bits = bits.wrapping_add(1); } else { bits = bits.wrapping_sub(1); }
    Ok(Val::Float(f32::from_bits(bits)))
}
fn native_math_next_up_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float();
    if x.is_nan() || x == f32::INFINITY { return Ok(Val::Float(x)); }
    let bits = if x == 0.0 { 1 } else if x > 0.0 { x.to_bits() + 1 } else { x.to_bits() - 1 };
    Ok(Val::Float(f32::from_bits(bits)))
}
fn native_math_next_down_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float();
    if x.is_nan() || x == f32::NEG_INFINITY { return Ok(Val::Float(x)); }
    let bits = if x == 0.0 { 0x8000_0001 } else if x > 0.0 { x.to_bits() - 1 } else { x.to_bits() + 1 };
    Ok(Val::Float(f32::from_bits(bits)))
}
fn native_math_fma_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Float(a[0].as_float() * a[1].as_float() + a[2].as_float()))
}
fn native_math_fma_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Double(a[0].as_double() * a[1].as_double() + a[2].as_double()))
}
fn native_math_rint_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = a[0].as_float(); let f = crate::mathutil::floor(x as f64); let d = x as f64 - f;
    Ok(Val::Float(if d > 0.5 { (f + 1.0) as f32 } else if d < 0.5 { f as f32 } else if (f as i64) % 2 != 0 { (f + 1.0) as f32 } else { f as f32 }))
}
fn native_math_asinh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(if x >= 0.0 { crate::mathutil::ln(x + crate::mathutil::sqrt(x * x + 1.0)) } else { -crate::mathutil::ln(-x + crate::mathutil::sqrt(x * x + 1.0)) })) }
fn native_math_acosh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(crate::mathutil::ln(x + crate::mathutil::sqrt(x * x - 1.0)))) }
fn native_math_atanh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(0.5 * crate::mathutil::ln((1.0 + x) / (1.0 - x)))) }
fn native_math_sinh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); let e = crate::mathutil::pow(2.718281828459045, x); Ok(Val::Double((e - 1.0 / e) * 0.5)) }
fn native_math_cosh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); let e = crate::mathutil::pow(2.718281828459045, x); Ok(Val::Double((e + 1.0 / e) * 0.5)) }
fn native_math_tanh(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); let e = crate::mathutil::pow(2.718281828459045, 2.0 * x); Ok(Val::Double((e - 1.0) / (e + 1.0))) }
fn native_math_expm1(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(crate::mathutil::pow(2.718281828459045, x) - 1.0)) }
fn native_math_log1p(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(crate::mathutil::ln(1.0 + x))) }
fn native_math_next_up(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); if x.is_nan() || x == f64::INFINITY { return Ok(Val::Double(x)); } let bits = if x == 0.0 { 1 } else if x > 0.0 { x.to_bits() + 1 } else { x.to_bits() - 1 }; Ok(Val::Double(f64::from_bits(bits))) }
fn native_math_next_down(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); if x.is_nan() || x == f64::NEG_INFINITY { return Ok(Val::Double(x)); } let bits = if x == 0.0 { 0x8000_0000_0000_0001 } else if x > 0.0 { x.to_bits() - 1 } else { x.to_bits() + 1 }; Ok(Val::Double(f64::from_bits(bits))) }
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
    let a = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == 0 { s.push_str("null"); }
    else if let Some(add) = vm.str_of(a) { s.push_str(add); }
    else { s.push_str("null"); }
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
fn native_sb_reverse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = sb_state(vm, r);
    let rev: String = s.chars().rev().collect();
    sb_store(vm, r, &rev)?;
    Ok(Val::Ref(r))
}
fn native_sb_set_length(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s = sb_state(vm, r);
    let mut out: String = s.chars().take(n).collect();
    while out.chars().count() < n { out.push('\u{0}'); }
    sb_store(vm, r, &out)?;
    Ok(Val::Int(0))
}
fn native_sb_delete(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let start = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = sb_state(vm, r).chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i < start || i >= end { out.push(*c); }
    }
    sb_store(vm, r, &out)?;
    Ok(Val::Ref(r))
}
fn native_sb_delete_char_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = sb_state(vm, r).chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() { if i != idx { out.push(*c); } }
    sb_store(vm, r, &out)?;
    Ok(Val::Ref(r))
}
fn native_sb_insert_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let add = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let chars: Vec<char> = sb_state(vm, r).chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i == pos { out.push_str(&add); }
        out.push(*c);
    }
    if pos >= chars.len() { out.push_str(&add); }
    sb_store(vm, r, &out)?;
    Ok(Val::Ref(r))
}
fn native_sb_insert_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let ch = args.get(2).map(|v| v.as_int()).unwrap_or(0) as u32;
    let add = char::from_u32(ch).map(|c| String::from(c)).unwrap_or_default();
    let chars: Vec<char> = sb_state(vm, r).chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i == pos { out.push_str(&add); }
        out.push(*c);
    }
    if pos >= chars.len() { out.push_str(&add); }
    sb_store(vm, r, &out)?;
    Ok(Val::Ref(r))
}
fn native_sb_insert_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let add = alloc::format!("{}", args.get(2).map(|v| v.as_int()).unwrap_or(0));
    let chars: Vec<char> = sb_state(vm, r).chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i == pos { out.push_str(&add); }
        out.push(*c);
    }
    if pos >= chars.len() { out.push_str(&add); }
    sb_store(vm, r, &out)?;
    Ok(Val::Ref(r))
}
fn native_sb_set_char_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let ch = char::from_u32(args.get(2).map(|v| v.as_int()).unwrap_or(0) as u32).unwrap_or('\u{0}');
    let mut chars: Vec<char> = sb_state(vm, r).chars().collect();
    if idx < chars.len() { chars[idx] = ch; }
    let out: String = chars.into_iter().collect();
    sb_store(vm, r, &out)?;
    Ok(Val::Int(0))
}
fn native_sb_index_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = sb_state(vm, r);
    let needle = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let idx = s.find(&needle).map(|byte_idx| s[..byte_idx].chars().count() as i32).unwrap_or(-1);
    Ok(Val::Int(idx))
}
fn native_sb_subsequence(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = native_sb_substring2(vm, args)?;
    Ok(s)
}
fn native_sb_substring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let start = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s = sb_state(vm, r);
    let out: String = s.chars().skip(start).collect();
    let sr = vm.alloc_string(&out);
    Ok(Val::Ref(sr))
}
fn native_sb_substring2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let start = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s = sb_state(vm, r);
    let out: String = s.chars().skip(start).take(end.saturating_sub(start)).collect();
    let sr = vm.alloc_string(&out);
    Ok(Val::Ref(sr))
}
fn native_sb_codepoint_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let s = sb_state(vm, r);
    Ok(Val::Int(s.chars().nth(i).map(|c| c as i32).unwrap_or(0)))
}
fn native_sb_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if sb_state(vm, args[0].as_ref()).is_empty() { 1 } else { 0 }))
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
fn native_sb_append_bool(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    s.push_str(if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { "true" } else { "false" });
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    s.push_str(&alloc::format!("{}", args.get(1).map(|v| v.as_long()).unwrap_or(0)));
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_float(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    s.push_str(&alloc::format!("{}", args.get(1).map(|v| v.as_float()).unwrap_or(0.0)));
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    s.push_str(&alloc::format!("{}", args.get(1).map(|v| v.as_double()).unwrap_or(0.0)));
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let all: Vec<char> = match vm.obj(arr) { Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.iter().map(|v: &Val| char::from_u32(v.as_int() as u32).unwrap_or('\0')).collect::<Vec<char>>(), _ => Vec::new() }, Err(_) => Vec::new() };
    let (off, len) = if args.len() >= 4 {
        (args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize, args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize)
    } else { (0, all.len()) };
    let end = (off + len).min(all.len());
    if off <= end { for c in &all[off..end] { s.push(*c); } }
    sb_store(vm, r, &s)?;
    Ok(Val::Ref(r))
}
fn native_sb_append_seq(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut s = sb_state(vm, r);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let start = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(3).map(|v| v.as_int()).unwrap_or(i32::MAX).max(0) as usize;
    if let Some(x) = vm.str_of(o).map(String::from) {
        let ch: Vec<char> = x.chars().collect();
        let e = end.min(ch.len());
        for c in ch.iter().skip(start).take(e.saturating_sub(start)) { s.push(*c); }
    }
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

fn native_integer_long_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(native_integer_int_value(vm, args)?.as_int() as i64)) }
fn native_integer_float_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(native_integer_int_value(vm, args)?.as_int() as f32)) }
fn native_integer_double_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(native_integer_int_value(vm, args)?.as_int() as f64)) }
pub fn native_integer_to_string_inst(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_integer_int_value(vm, args)?.as_int();
    let s = alloc::format!("{}", v);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}
fn native_integer_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = native_integer_int_value(vm, args)?.as_int();
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let b = match vm.get_instance_field(o, "value") { Ok(Val::Int(b)) => b, _ => return Ok(Val::Int(0)) };
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn native_integer_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_integer_int_value(vm, args) }
fn native_integer_rotl(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int((args[0].as_int() as u32).rotate_left(args[1].as_int() as u32) as i32))
}
fn native_integer_rotr(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int((args[0].as_int() as u32).rotate_right(args[1].as_int() as u32) as i32))
}
fn native_integer_revbytes(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int((args[0].as_int() as u32).swap_bytes() as i32))
}
fn native_integer_signum(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_int();
    Ok(Val::Int(if v > 0 { 1 } else if v < 0 { -1 } else { 0 }))
}
fn native_integer_hex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(&alloc::format!("{:x}", args[0].as_int() as u32)); Ok(Val::Ref(r))
}
fn native_long_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("0");
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) { i64::from_str_radix(h, 16).unwrap_or(0) }
            else if let Some(h) = s.strip_prefix('#') { i64::from_str_radix(h, 16).unwrap_or(0) }
            else if let Some(o) = s.strip_prefix('0') { if o.is_empty() { 0 } else { i64::from_str_radix(o, 8).unwrap_or(0) } }
            else { s.parse().unwrap_or(0) };
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(v))?;
    Ok(Val::Ref(r))
}
fn native_integer_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("0");
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) { i32::from_str_radix(h, 16).unwrap_or(0) }
            else if let Some(h) = s.strip_prefix('#') { i32::from_str_radix(h, 16).unwrap_or(0) }
            else if let Some(o) = s.strip_prefix('0') { if o.is_empty() { 0 } else { i32::from_str_radix(o, 8).unwrap_or(0) } }
            else { s.parse().unwrap_or(0) };
    let r = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(r, "value", Val::Int(v))?;
    Ok(Val::Ref(r))
}
fn native_integer_value_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("0");
    let v: i32 = s.parse().unwrap_or(0);
    let r = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(r, "value", Val::Int(v))?;
    Ok(Val::Ref(r))
}
fn native_integer_value_of_str_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    let v = parse_radix_i64(&s, radix) as i32;
    let r = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(r, "value", Val::Int(v))?;
    Ok(Val::Ref(r))
}
fn native_long_value_of_str_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    let v = parse_radix_i64(&s, radix);
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(v))?;
    Ok(Val::Ref(r))
}
fn native_integer_nlz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).leading_zeros() as i32)) }
fn native_integer_ntz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).trailing_zeros() as i32)) }
fn native_integer_bit_count(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).count_ones() as i32)) }
fn native_integer_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_int(); let b = args[1].as_int();
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_integer_identity_int(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(args[0].as_int())) }
fn native_integer_parse_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("0");
    let v: i32 = s.trim().parse().unwrap_or(0);
    Ok(Val::Int(v))
}
fn native_long_nlz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_long() as u64).leading_zeros() as i32)) }
fn native_int_nlz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).leading_zeros() as i32)) }
fn native_long_rotate_left(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long((args[0].as_long() as u64).rotate_left((args[1].as_int() as u32) & 63) as i64)) }
fn native_long_rotate_right(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long((args[0].as_long() as u64).rotate_right((args[1].as_int() as u32) & 63) as i64)) }
fn native_int_rotate_left(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).rotate_left((args[1].as_int() as u32) & 31) as i32)) }
fn native_int_rotate_right(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).rotate_right((args[1].as_int() as u32) & 31) as i32)) }
fn native_long_ntz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_long() as u64).trailing_zeros() as i32)) }
fn native_long_bit_count(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_long() as u64).count_ones() as i32)) }
fn native_long_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_long(); let b = args[1].as_long();
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_long_compare_unsigned(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_long() as u64; let b = args[1].as_long() as u64;
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_long_divide_unsigned(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_long() as u64; let b = args[1].as_long() as u64;
    Ok(Val::Long(if b == 0 { 0 } else { (a / b) as i64 }))
}
fn native_long_remainder_unsigned(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_long() as u64; let b = args[1].as_long() as u64;
    Ok(Val::Long(if b == 0 { 0 } else { (a % b) as i64 }))
}
fn native_long_to_unsigned_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_long() as u64;
    let s = alloc::format!("{}", v);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_long_to_unsigned_string_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_long() as u64;
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    let r = if radix == 16 { let s = alloc::format!("{:x}", v); vm.alloc_string(&s) }
            else if radix == 2 { let s = alloc::format!("{:b}", v); vm.alloc_string(&s) }
            else if radix == 8 { let s = alloc::format!("{:o}", v); vm.alloc_string(&s) }
            else { let s = alloc::format!("{}", v); vm.alloc_string(&s) };
    Ok(Val::Ref(r))
}
fn native_long_parse_unsigned(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let v = s.parse::<u64>().unwrap_or(0);
    Ok(Val::Long(v as i64))
}
fn native_long_parse_unsigned_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10).clamp(2, 36) as u32;
    let v = u64::from_str_radix(s.trim(), radix).unwrap_or(0);
    Ok(Val::Long(v as i64))
}
fn native_long_hash(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_long() as u64;
    Ok(Val::Int((v ^ (v >> 32)) as i32))
}

fn native_long_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Long(args.get(1).map(|v| v.as_long()).unwrap_or(0)))?;
    Ok(Val::Int(0))
}
fn native_long_get(vm: &mut Vm, args: &[Val]) -> Result<i64, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Long(v) => Ok(v), Val::Int(v) => Ok(v as i64), _ => Ok(0) }
}
fn native_long_long_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(native_long_get(vm, args)?)) }
fn native_long_int_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(native_long_get(vm, args)? as i32)) }
fn native_long_float_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(native_long_get(vm, args)? as f32)) }
fn native_long_double_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(native_long_get(vm, args)? as f64)) }
fn native_long_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(args[0].as_long()))?;
    Ok(Val::Ref(r))
}
fn native_long_get_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let def = if args.len() >= 3 { args[2].as_long() } else { 0 };
    let val = if let Some(v) = sys_prop_str(vm, &k) { v.parse::<i64>().unwrap_or(def) } else { def };
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(val))?;
    Ok(Val::Ref(r))
}
fn native_long_get_long2(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.get(2).map(|v| v.as_ref()).unwrap_or(0))) }
fn native_long_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = native_long_get(vm, args)?;
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    match vm.get_instance_field(o, "value") { Ok(Val::Long(b)) => Ok(Val::Int(if a == b { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}
fn native_long_hash_inst(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_long_get(vm, args)? as u64;
    Ok(Val::Int((v ^ (v >> 32)) as i32))
}
fn native_long_to_string_inst(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = alloc::format!("{}", native_long_get(vm, args)?);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_long_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = String::from(vm.str_of(args[0].as_ref()).unwrap_or("0"));
    let radix = if args.len() >= 3 { args[2].as_int() } else { 10 };
    let v = i64::from_str_radix(s.trim(), radix as u32).unwrap_or(0);
    Ok(Val::Long(v))
}
fn native_long_value_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = String::from(vm.str_of(args[0].as_ref()).unwrap_or("0"));
    let v: i64 = s.trim().parse().unwrap_or(0);
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(v))?;
    Ok(Val::Ref(r))
}
fn native_long_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = alloc::format!("{}", args[0].as_long());
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}

fn native_boolean_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?;
    Ok(Val::Int(0))
}
fn native_boolean_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Int(v) => Ok(Val::Int(if v != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}
fn native_boolean_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Boolean;")?;
    vm.set_instance_field(r, "value", Val::Int(if args[0].as_int() != 0 { 1 } else { 0 }))?;
    Ok(Val::Ref(r))
}
fn native_boolean_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = if args[0].as_int() != 0 { "true" } else { "false" };
    let r = vm.alloc_string(s); Ok(Val::Ref(r))
}
fn native_boolean_to_string_inst(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_boolean_value(vm, args)?.as_int();
    let s = if v != 0 { "true" } else { "false" };
    let r = vm.alloc_string(s); Ok(Val::Ref(r))
}
fn native_boolean_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).unwrap_or("");
    Ok(Val::Int(if s.eq_ignore_ascii_case("true") { 1 } else { 0 }))
}
fn native_boolean_value_of_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_boolean_parse(vm, args)?.as_int();
    let r = vm.alloc_obj("Ljava/lang/Boolean;")?;
    vm.set_instance_field(r, "value", Val::Int(v))?;
    Ok(Val::Ref(r))
}
fn native_boolean_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = native_boolean_value(vm, args)?.as_int();
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    match vm.get_instance_field(o, "value") { Ok(Val::Int(b)) => Ok(Val::Int(if a == if b != 0 { 1 } else { 0 } { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}
fn native_boolean_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_boolean_value(vm, args) }

fn native_char_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?;
    Ok(Val::Int(0))
}
fn native_char_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn native_char_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Character;")?;
    vm.set_instance_field(r, "value", Val::Int(args[0].as_int()))?;
    Ok(Val::Ref(r))
}
fn native_char_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int() as u32;
    let s = match char::from_u32(c) { Some(ch) => alloc::format!("{}", ch), None => String::new() };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn char_digit(c: i32, radix: i32) -> i32 {
    if radix < 2 || radix > 36 { return -1; }
    let ch = c as u32;
    let v = if ch >= '0' as u32 && ch <= '9' as u32 { (ch - '0' as u32) as i32 }
        else if ch >= 'a' as u32 && ch <= 'z' as u32 { (ch - 'a' as u32) as i32 + 10 }
        else if ch >= 'A' as u32 && ch <= 'Z' as u32 { (ch - 'A' as u32) as i32 + 10 }
        else { -1 };
    if v >= 0 && v < radix { v } else { -1 }
}
fn native_char_digit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(char_digit(args[0].as_int(), args[1].as_int())))
}
fn native_char_digit_radix(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int();
    let radix = args[1].as_int();
    if radix == 10 { Ok(Val::Int(if c >= '0' as i32 && c <= '9' as i32 { c - '0' as i32 } else { -1 })) }
    else { Ok(Val::Int(char_digit(c, radix))) }
}
fn native_char_is_digit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int(); Ok(Val::Int(if c >= '0' as i32 && c <= '9' as i32 { 1 } else { 0 }))
}
fn native_char_is_letter(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int() as u32;
    let ok = (c >= 'a' as u32 && c <= 'z' as u32) || (c >= 'A' as u32 && c <= 'Z' as u32) || c >= 0x80;
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_char_is_letter_or_digit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int() as u32;
    let ok = (c >= '0' as u32 && c <= '9' as u32) || (c >= 'a' as u32 && c <= 'z' as u32) || (c >= 'A' as u32 && c <= 'Z' as u32) || c >= 0x80;
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_char_is_whitespace(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int();
    let ok = c == 32 || c == 9 || c == 10 || c == 11 || c == 12 || c == 13 || (c >= 0x1c && c <= 0x1f) || c == 0x1680 || (c >= 0x2000 && c <= 0x200a) || c == 0x2028 || c == 0x2029 || c == 0x205f || c == 0x3000;
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_char_is_upper(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int(); Ok(Val::Int(if c >= 'A' as i32 && c <= 'Z' as i32 { 1 } else { 0 }))
}
fn native_char_is_lower(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int(); Ok(Val::Int(if c >= 'a' as i32 && c <= 'z' as i32 { 1 } else { 0 }))
}
fn native_char_to_upper(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int();
    let r = if c >= 'a' as i32 && c <= 'z' as i32 { c - 32 } else if c >= 0x00e0 && c <= 0x00fe && c != 0x00f7 { c - 32 } else { c };
    Ok(Val::Int(r))
}
fn native_char_to_lower(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int();
    let r = if c >= 'A' as i32 && c <= 'Z' as i32 { c + 32 } else if c >= 0x00c0 && c <= 0x00de && c != 0x00d7 { c + 32 } else { c };
    Ok(Val::Int(r))
}
fn native_char_to_title(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args[0].as_int();
    let r = if c >= 'a' as i32 && c <= 'z' as i32 { c - 32 } else { c };
    Ok(Val::Int(r))
}
fn native_char_is_space_char(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if char::from_u32(a[0].as_int() as u32).map(|c| c == ' ' || c == '\u{00a0}' || c == '\u{2007}' || c == '\u{202f}').unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_space_char_i(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_char_is_space_char(vm, a) }
fn native_char_get_type(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let v = a[0].as_int();
    let ch = match char::from_u32(v as u32) { Some(c) => c, None => return Ok(Val::Int(0)) };
    let t = if ch.is_uppercase() { 1 } else if ch.is_lowercase() { 2 } else if ch.is_alphabetic() { 3 } else if ch.is_numeric() { 9 } else if ch.is_whitespace() { 12 } else if ch.is_control() { 15 } else { 0 };
    Ok(Val::Int(t))
}
fn native_char_for_digit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let d = args[0].as_int(); let radix = args[1].as_int();
    if radix < 2 || radix > 36 || d < 0 || d >= radix { return Ok(Val::Int(0)); }
    let c = if d < 10 { '0' as i32 + d } else { 'a' as i32 + d - 10 };
    Ok(Val::Int(c))
}
fn native_true3(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_char_to_chars(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let cp = a[0].as_int() as u32;
    let arr = vm.alloc_array("[C", if cp >= 0x10000 { 2 } else { 1 }, Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        if cp >= 0x10000 {
            let x = cp - 0x10000;
            v[0] = Val::Int((0xD800 + (x >> 10)) as i32);
            v[1] = Val::Int((0xDC00 + (x & 0x3FF)) as i32);
        } else { v[0] = Val::Int(cp as i32); }
    }
    Ok(Val::Ref(arr))
}
fn native_char_is_high_surrogate(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if (0xD800..0xDC00).contains(&c) { 1 } else { 0 })) }
fn native_char_is_low_surrogate(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if (0xDC00..0xE000).contains(&c) { 1 } else { 0 })) }
fn native_char_is_surrogate(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if (0xD800..0xE000).contains(&c) { 1 } else { 0 })) }
fn native_char_is_supplementary(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if c >= 0x10000 { 1 } else { 0 })) }

fn native_char_to_code_point(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let hi = a[0].as_int() as u32; let lo = a[1].as_int() as u32; Ok(Val::Int((0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)) as i32)) }
fn native_char_high_surrogate(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let cp = a[0].as_int() as u32; Ok(Val::Int((0xD800 + ((cp - 0x10000) >> 10)) as i32)) }
fn native_char_low_surrogate(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let cp = a[0].as_int() as u32; Ok(Val::Int((0xDC00 + ((cp - 0x10000) & 0x3FF)) as i32)) }
fn cs_utf16(vm: &mut Vm, r: u32) -> Vec<u16> {
    if let Some(s) = vm.str_of(r) { return s.encode_utf16().collect(); }
    let mut out = Vec::new();
    if r != 0 {
        let n = vm.get_instance_field(r, "size").or_else(|_| vm.get_instance_field(r, "count")).map(|v| v.as_int()).unwrap_or(0);
        for i in 0..n {
            let c = vm.invoke_virtual(r, "charAt(I)C", &[Val::Int(i)]).map(|v| v.as_int() as u16).unwrap_or(0);
            out.push(c);
        }
    }
    out
}
fn native_char_offset_by_cp(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let units = cs_utf16(vm, a[0].as_ref());
    let mut i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let mut n = a.get(2).map(|v| v.as_int()).unwrap_or(0);
    while n > 0 && i < units.len() { if (0xD800..0xDC00).contains(&units[i]) && i + 1 < units.len() { i += 2; } else { i += 1; } n -= 1; }
    while n < 0 && i > 0 { i -= 1; if (0xDC00..0xE000).contains(&units[i]) && i > 0 && (0xD800..0xDC00).contains(&units[i - 1]) { i -= 1; } n += 1; }
    Ok(Val::Int(i as i32))
}
fn native_char_cp_at_cs(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let units = cs_utf16(vm, a[0].as_ref());
    let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    if i >= units.len() { return Ok(Val::Int(-1)); }
    let u = units[i];
    if (0xD800..0xDC00).contains(&u) && i + 1 < units.len() && (0xDC00..0xE000).contains(&units[i + 1]) {
        return Ok(Val::Int((0x10000 + (((u as u32 - 0xD800) << 10) | (units[i + 1] as u32 - 0xDC00))) as i32));
    }
    Ok(Val::Int(u as i32))
}
fn native_char_cp_before_cs(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let units = cs_utf16(vm, a[0].as_ref());
    let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    if i == 0 || i > units.len() { return Ok(Val::Int(-1)); }
    let u = units[i - 1];
    if (0xDC00..0xE000).contains(&u) && i >= 2 && (0xD800..0xDC00).contains(&units[i - 2]) {
        return Ok(Val::Int((0x10000 + (((units[i - 2] as u32 - 0xD800) << 10) | (u as u32 - 0xDC00))) as i32));
    }
    Ok(Val::Int(u as i32))
}
fn native_char_is_whitespace_int(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_whitespace()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_alphabetic(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_alphabetic()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_letter_or_digit_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_alphanumeric()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_letter_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_alphabetic()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_digit_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_numeric()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_upper_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_uppercase()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_is_lower_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(if char::from_u32(c).map(|ch| ch.is_lowercase()).unwrap_or(false) { 1 } else { 0 })) }
fn native_char_to_upper_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(char::from_u32(c).and_then(|ch| ch.to_uppercase().next()).map(|ch| ch as i32).unwrap_or(a[0].as_int()))) }
fn native_char_to_lower_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int(char::from_u32(c).and_then(|ch| ch.to_lowercase().next()).map(|ch| ch as i32).unwrap_or(a[0].as_int()))) }
fn native_char_is_iso_control(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if (c >= 0 && c <= 0x1f) || (c >= 0x7f && c <= 0x9f) { 1 } else { 0 })) }
fn native_char_is_bmp(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if c >= 0 && c <= 0xffff { 1 } else { 0 })) }
fn native_char_is_valid_cp(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int(); Ok(Val::Int(if c >= 0 && c <= 0x10ffff { 1 } else { 0 })) }
fn native_char_reverse_bytes(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let c = a[0].as_int() as u32; Ok(Val::Int((((c & 0xff) << 8) | ((c >> 8) & 0xff)) as i32)) }
fn native_char_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_int(); let b = args[1].as_int();
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn radix_string(mut v: i64, radix: i32, signed: bool) -> String {
    let r = if radix < 2 || radix > 36 { 10 } else { radix };
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if v == 0 { return String::from("0"); }
    let neg = signed && v < 0;
    let mut u: u64 = if neg { (v as i128).unsigned_abs() as u64 } else { v as u64 };
    let mut buf: Vec<u8> = Vec::new();
    while u > 0 { buf.push(digits[(u % r as u64) as usize]); u /= r as u64; }
    if neg { buf.push(b'-'); }
    buf.reverse();
    String::from_utf8_lossy(&buf).into_owned()
}
fn native_long_to_string_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_long(); let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    let s = radix_string(v, radix, true);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_long_to_hex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = radix_string(args[0].as_long() as u64 as i64, 16, false);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_long_to_binary(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = radix_string(args[0].as_long() as u64 as i64, 2, false);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_int_to_string_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_int(); let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    let s = radix_string(v as i64, radix, true);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_int_to_hex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = radix_string(args[0].as_int() as u32 as i64, 16, false);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_int_to_binary(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = radix_string(args[0].as_int() as u32 as i64, 2, false);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
pub fn parse_radix_i64(s: &str, radix: i32) -> i64 {
    let r = if radix < 2 || radix > 36 { 10 } else { radix } as i64;
    let mut it = s.chars().peekable();
    let mut neg = false;
    if let Some(&c) = it.peek() { if c == '-' { neg = true; it.next(); } else if c == '+' { it.next(); } }
    let mut v: i64 = 0;
    for c in it {
        let d = match c { '0'..='9' => c as i64 - '0' as i64, 'a'..='z' => c as i64 - 'a' as i64 + 10, 'A'..='Z' => c as i64 - 'A' as i64 + 10, _ => break };
        if d >= r { break; }
        v = v.wrapping_mul(r).wrapping_add(d);
    }
    if neg { v.wrapping_neg() } else { v }
}
fn native_long_parse_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    Ok(Val::Long(parse_radix_i64(&s, radix)))
}
fn native_int_parse_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|x| x.as_int()).unwrap_or(10);
    Ok(Val::Int(parse_radix_i64(&s, radix) as i32))
}
fn native_int_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_int(); let b = args[1].as_int();
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_char_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_char_value(vm, args) }

fn native_float_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Float(args.get(1).map(|v| v.as_float()).unwrap_or(0.0)))?;
    Ok(Val::Int(0))
}
fn native_float_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Float(v) => Ok(Val::Float(v)), _ => Ok(Val::Float(0.0)) }
}
fn native_float_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Float;")?;
    vm.set_instance_field(r, "value", Val::Float(args[0].as_float()))?;
    Ok(Val::Ref(r))
}
fn native_float_to_bits(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(args[0].as_float().to_bits() as i32)) }
fn native_bits_to_float(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(f32::from_bits(args[0].as_int() as u32))) }
fn native_float_is_nan(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if args[0].as_float().is_nan() { 1 } else { 0 })) }
fn native_float_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_float(); let b = args[1].as_float();
    Ok(Val::Int(if a.is_nan() && b.is_nan() { 0 } else if a.is_nan() { 1 } else if b.is_nan() { -1 } else if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_double_to_bits(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(args[0].as_double().to_bits() as i64)) }
fn native_bits_to_double(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(f64::from_bits(args[0].as_long() as u64))) }
fn native_double_is_nan(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if args[0].as_double().is_nan() { 1 } else { 0 })) }
fn native_double_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_double(); let b = args[1].as_double();
    Ok(Val::Int(if a.is_nan() && b.is_nan() { 0 } else if a.is_nan() { 1 } else if b.is_nan() { -1 } else if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_float_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = alloc::format!("{}", args[0].as_float());
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}

fn native_double_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Double(args.get(1).map(|v| v.as_double()).unwrap_or(0.0)))?;
    Ok(Val::Int(0))
}
fn native_double_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Double(v) => Ok(Val::Double(v)), _ => Ok(Val::Double(0.0)) }
}
fn native_double_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Double;")?;
    vm.set_instance_field(r, "value", Val::Double(args[0].as_double()))?;
    Ok(Val::Ref(r))
}
fn native_double_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = alloc::format!("{}", args[0].as_double());
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}

// ---- framework natives (android.*) -----------------------------------------

fn kotlin_intrinsics(vm: &mut Vm) {
    use crate::vm::Val as V;
    // --- kotlin.jvm.internal.Intrinsics -------------------------------------
    let k_void_noop = |vm: &mut Vm, _a: &[V]| -> Result<V, VmError> { let _ = vm; Ok(V::Int(0)) };
    for c in ["Lkotlin/jvm/internal/Intrinsics;", "Lkotlin/ResultKt;"] {
        for (n, key) in [
            ("checkNotNullParameter", "(Ljava/lang/Object;Ljava/lang/String;)V"),
            ("checkParameterIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V"),
            ("checkNotNullExpressionValue", "(Ljava/lang/Object;Ljava/lang/String;)V"),
            ("checkExpressionValueIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V"),
            ("checkFieldIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V"),
            ("checkFieldIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)V"),
            ("checkNotNull", "(Ljava/lang/Object;)V"),
            ("checkNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V"),
        ] {
            vm.reg_intrinsic(c, n, key, k_void_noop);
        }
    }
    // Intrinsics.compare(II)I and (JJ)I
    vm.reg_intrinsic("Lkotlin/jvm/internal/Intrinsics;", "compare", "(II)I", |_vm, a| {
        let x = a[0].as_int(); let y = a[1].as_int();
        Ok(V::Int(if x < y { -1 } else if x > y { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/jvm/internal/Intrinsics;", "compare", "(JJ)I", |_vm, a| {
        let x = a[0].as_long(); let y = a[1].as_long();
        Ok(V::Int(if x < y { -1 } else if x > y { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/jvm/internal/Intrinsics;", "areEqual", "(Ljava/lang/Object;Ljava/lang/Object;)Z", crate::javautil::native_objects_equals_pub);
    // --- kotlin.text.CharsKt__CharJVMKt ------------------------------------
    vm.reg_intrinsic("Lkotlin/text/CharsKt__CharJVMKt;", "checkRadix", "(I)I", |_vm, a| {
        let r = a[0].as_int();
        if r < 2 || r > 36 { return Err(VmError::Fatal(String::from("radix out of range"))); }
        Ok(V::Int(r))
    });
    vm.reg_intrinsic("Lkotlin/text/CharsKt__CharJVMKt;", "digitOf", "(CI)I", |_vm, a| {
        Ok(V::Int(char_digit(a[0].as_int(), a[1].as_int())))
    });
    // --- kotlin.text.StringsKt__StringNumberConversionsKt -------------------
    fn to_int_or_null(vm: &mut Vm, s: &str, radix: i32) -> Val {
        if radix < 2 || radix > 36 { return Val::Ref(0); }
        let t = s;
        if t.is_empty() { return Val::Ref(0); }
        let mut it = t.chars().peekable();
        let mut neg = false;
        if let Some(&c) = it.peek() { if c == '-' { neg = true; it.next(); } else if c == '+' { it.next(); } }
        let mut acc: i64 = 0;
        let mut any = false;
        for c in it {
            let d = match c { '0'..='9' => c as i64 - '0' as i64, 'a'..='z' => c as i64 - 'a' as i64 + 10, 'A'..='Z' => c as i64 - 'A' as i64 + 10, _ => return Val::Ref(0) };
            if d >= radix as i64 { return Val::Ref(0); }
            acc = acc * radix as i64 + d;
            if acc > i32::MAX as i64 + 1 { return Val::Ref(0); }
            any = true;
        }
        if !any { return Val::Ref(0); }
        let v = if neg { -acc } else { acc };
        if v < i32::MIN as i64 || v > i32::MAX as i64 { return Val::Ref(0); }
        match vm.alloc_obj("Ljava/lang/Integer;") {
            Ok(o) => { let _ = vm.set_instance_field(o, "value", Val::Int(v as i32)); Val::Ref(o) }
            Err(_) => Val::Ref(0),
        }
    }
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringNumberConversionsKt;", "toIntOrNull", "(Ljava/lang/String;I)Ljava/lang/Integer;", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let r = a.get(1).map(|v| v.as_int()).unwrap_or(10);
        Ok(to_int_or_null(vm, &s, r))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringNumberConversionsKt;", "toIntOrNull", "(Ljava/lang/String;)Ljava/lang/Integer;", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        Ok(to_int_or_null(vm, &s, 10))
    });
    fn to_long_or_null(vm: &mut Vm, s: &str, radix: i32) -> Val {
        if radix < 2 || radix > 36 || s.is_empty() { return Val::Ref(0); }
        let mut it = s.chars().peekable();
        let mut neg = false;
        if let Some(&c) = it.peek() { if c == '-' { neg = true; it.next(); } else if c == '+' { it.next(); } }
        let mut acc: i128 = 0;
        let mut any = false;
        for c in it {
            let d = match c { '0'..='9' => c as i128 - '0' as i128, 'a'..='z' => c as i128 - 'a' as i128 + 10, 'A'..='Z' => c as i128 - 'A' as i128 + 10, _ => return Val::Ref(0) };
            if d >= radix as i128 { return Val::Ref(0); }
            acc = acc * radix as i128 + d;
            if acc > i64::MAX as i128 + 1 { return Val::Ref(0); }
            any = true;
        }
        if !any { return Val::Ref(0); }
        let v = if neg { -acc } else { acc };
        if v < i64::MIN as i128 || v > i64::MAX as i128 { return Val::Ref(0); }
        match vm.alloc_obj("Ljava/lang/Long;") {
            Ok(o) => { let _ = vm.set_instance_field(o, "value", Val::Long(v as i64)); Val::Ref(o) }
            Err(_) => Val::Ref(0),
        }
    }
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringNumberConversionsKt;", "toLongOrNull", "(Ljava/lang/String;I)Ljava/lang/Long;", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let r = a.get(1).map(|v| v.as_int()).unwrap_or(10);
        Ok(to_long_or_null(vm, &s, r))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringNumberConversionsKt;", "toLongOrNull", "(Ljava/lang/String;)Ljava/lang/Long;", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        Ok(to_long_or_null(vm, &s, 10))
    });
    // --- kotlin.text.StringsKt__StringsJVMKt --------------------------------
    fn starts_with_impl(s: &str, p: &str, ignore_case: bool, start: i32) -> bool {
        if start < 0 { return false; }
        let chars: Vec<char> = s.chars().collect();
        let at = start as usize;
        let pcs: Vec<char> = p.chars().collect();
        if at + pcs.len() > chars.len() { return false; }
        if !ignore_case { return chars[at..at + pcs.len()] == pcs[..]; }
        chars[at..at + pcs.len()].iter().zip(pcs.iter()).all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
    }
    fn ends_with_impl(s: &str, p: &str, ignore_case: bool) -> bool {
        let chars: Vec<char> = s.chars().collect();
        let pcs: Vec<char> = p.chars().collect();
        if pcs.len() > chars.len() { return false; }
        let at = chars.len() - pcs.len();
        if !ignore_case { return chars[at..] == pcs[..]; }
        chars[at..].iter().zip(pcs.iter()).all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
    }
    let stw3 = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        Ok(V::Int(if starts_with_impl(&s, &p, ic, 0) { 1 } else { 0 }))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "startsWith", "(Ljava/lang/String;Ljava/lang/String;Z)Z", stw3);
    let stw4 = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let st = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        let ic = a.get(3).map(|v| v.as_int() != 0).unwrap_or(false);
        Ok(V::Int(if starts_with_impl(&s, &p, ic, st) { 1 } else { 0 }))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "startsWith", "(Ljava/lang/String;Ljava/lang/String;IZ)Z", stw4);
    // $default variants: (String, String, Z, I, Object) and (String, String, I, Z, I, Object)
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "startsWith$default", "(Ljava/lang/String;Ljava/lang/String;ZILjava/lang/Object;)Z", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let flags = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let ic = if flags & 2 != 0 { false } else { a.get(2).map(|v| v.as_int() != 0).unwrap_or(false) };
        Ok(V::Int(if starts_with_impl(&s, &p, ic, 0) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "startsWith$default", "(Ljava/lang/String;Ljava/lang/String;IZILjava/lang/Object;)Z", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let flags = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let st = if flags & 2 != 0 { 0 } else { a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let ic = if flags & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        Ok(V::Int(if starts_with_impl(&s, &p, ic, st) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "endsWith", "(Ljava/lang/String;Ljava/lang/String;Z)Z", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        Ok(V::Int(if ends_with_impl(&s, &p, ic) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "endsWith$default", "(Ljava/lang/String;Ljava/lang/String;ZILjava/lang/Object;)Z", |vm, a| {
        let s = vm.str_of(a[0].as_ref()).map(String::from).unwrap_or_default();
        let p = vm.str_of(a[1].as_ref()).map(String::from).unwrap_or_default();
        let flags = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let ic = if flags & 2 != 0 { false } else { a.get(2).map(|v| v.as_int() != 0).unwrap_or(false) };
        Ok(V::Int(if ends_with_impl(&s, &p, ic) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsJVMKt;", "equals", "(Ljava/lang/String;Ljava/lang/String;Z)Z", |vm, a| {
        let x = vm.str_of(a[0].as_ref()).map(String::from);
        let y = vm.str_of(a[1].as_ref()).map(String::from);
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        let eq = match (x, y) {
            (None, None) => true,
            (Some(x), Some(y)) => if ic { x.eq_ignore_ascii_case(&y) || x.to_lowercase() == y.to_lowercase() } else { x == y },
            _ => false,
        };
        Ok(V::Int(if eq { 1 } else { 0 }))
    });
    // --- kotlin.text.StringsKt__StringsKt -----------------------------------
    fn cs_char_seq(vm: &Vm, r: u32) -> String {
        if let Some(s) = vm.str_of(r) { return String::from(s); }
        if let Ok(o) = vm.obj(r) {
            // StringBuffer/StringBuilder hold the text in `value` or are CharSequence impls
            if let Ok(V::Ref(v)) = vm.get_instance_field(r, "value") { if v != 0 { if let Some(s) = vm.str_of(v) { return String::from(s); } } }
            let _ = o;
        }
        String::new()
    }
    let idx_c = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = cs_char_seq(vm, a[0].as_ref());
        let c = char::from_u32(a[1].as_int() as u32).unwrap_or(' ');
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        let chars: Vec<char> = s.chars().collect();
        let pos = chars.iter().position(|x| if ic { x.eq_ignore_ascii_case(&c) || x.to_lowercase().eq(c.to_lowercase()) } else { *x == c });
        Ok(V::Int(pos.map(|i| i as i32).unwrap_or(-1)))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "indexOf", "(Ljava/lang/CharSequence;CIZ)I", idx_c);
    let idx_c_default = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = cs_char_seq(vm, a[0].as_ref());
        let c = char::from_u32(a[1].as_int() as u32).unwrap_or(' ');
        let mask = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let start = if mask & 2 != 0 { 0 } else { a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let ic = if mask & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        let chars: Vec<char> = s.chars().collect();
        if start < 0 || start as usize > chars.len() { return Ok(V::Int(-1)); }
        let pos = chars.iter().enumerate().skip(start as usize).find_map(|(i, x)| if ic { x.eq_ignore_ascii_case(&c) || x.to_lowercase().eq(c.to_lowercase()) } else { *x == c }.then_some(i));
        Ok(V::Int(pos.map(|i| i as i32).unwrap_or(-1)))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "indexOf$default", "(Ljava/lang/CharSequence;CIZILjava/lang/Object;)I", idx_c_default);
    let idx_s = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let start = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        let ic = a.get(3).map(|v| v.as_int() != 0).unwrap_or(false);
        if start < 0 { return Ok(V::Int(-1)); }
        let chars: Vec<char> = s.chars().collect();
        let at = start as usize;
        if at > chars.len() { return Ok(V::Int(-1)); }
        let subc: Vec<char> = sub.chars().collect();
        if subc.is_empty() { return Ok(V::Int(start)); }
        let mut i = at;
        while i + subc.len() <= chars.len() {
            let m = chars[i..i + subc.len()].iter().zip(subc.iter()).all(|(x, y)| if ic { x.eq_ignore_ascii_case(y) || x.to_lowercase().eq(y.to_lowercase()) } else { x == y });
            if m { return Ok(V::Int(i as i32)); }
            i += 1;
        }
        Ok(V::Int(-1))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "indexOf", "(Ljava/lang/CharSequence;Ljava/lang/String;IZ)I", idx_s);
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "indexOf$default", "(Ljava/lang/CharSequence;Ljava/lang/String;IZILjava/lang/Object;)I", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let mask = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let start = if mask & 2 != 0 { 0 } else { a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let ic = if mask & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        if start < 0 { return Ok(V::Int(-1)); }
        let chars: Vec<char> = s.chars().collect();
        let at = start as usize;
        if at > chars.len() { return Ok(V::Int(-1)); }
        let subc: Vec<char> = sub.chars().collect();
        if subc.is_empty() { return Ok(V::Int(start)); }
        let mut i = at;
        while i + subc.len() <= chars.len() {
            let m = chars[i..i + subc.len()].iter().zip(subc.iter()).all(|(x, y)| if ic { x.eq_ignore_ascii_case(y) || x.to_lowercase().eq(y.to_lowercase()) } else { x == y });
            if m { return Ok(V::Int(i as i32)); }
            i += 1;
        }
        Ok(V::Int(-1))
    });
    let last_idx_c = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = cs_char_seq(vm, a[0].as_ref());
        let c = char::from_u32(a[1].as_int() as u32).unwrap_or(' ');
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        let chars: Vec<char> = s.chars().collect();
        let pos = chars.iter().rposition(|x| if ic { x.eq_ignore_ascii_case(&c) || x.to_lowercase().eq(c.to_lowercase()) } else { *x == c });
        Ok(V::Int(pos.map(|i| i as i32).unwrap_or(-1)))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "lastIndexOf", "(Ljava/lang/CharSequence;CIZ)I", last_idx_c);
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "lastIndexOf$default", "(Ljava/lang/CharSequence;CIZILjava/lang/Object;)I", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let c = char::from_u32(a[1].as_int() as u32).unwrap_or('\0');
        let mask = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let start = if mask & 2 != 0 { s.chars().count() as i32 - 1 } else { a.get(2).map(|v| v.as_int()).unwrap_or(-1) };
        let ic = if mask & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        let chars: Vec<char> = s.chars().collect();
        if start < 0 { return Ok(V::Int(-1)); }
        let pos = chars.iter().enumerate().take((start as usize).min(chars.len().saturating_sub(1)) + 1).filter(|(_, x)| if ic { x.eq_ignore_ascii_case(&c) || x.to_lowercase().eq(c.to_lowercase()) } else { **x == c }).map(|(i, _)| i).last();
        Ok(V::Int(pos.map(|i| i as i32).unwrap_or(-1)))
    });
    let last_idx_s = |vm: &mut Vm, a: &[V]| -> Result<V, VmError> {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let start = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        let ic = a.get(3).map(|v| v.as_int() != 0).unwrap_or(false);
        let chars: Vec<char> = s.chars().collect();
        let subc: Vec<char> = sub.chars().collect();
        if subc.is_empty() { return Ok(V::Int(start.min(chars.len() as i32).max(0))); }
        if start < 0 { return Ok(V::Int(-1)); }
        let max_start = (start as usize).min(chars.len().saturating_sub(subc.len()));
        let mut i = max_start as i64;
        while i >= 0 {
            let iu = i as usize;
            if iu + subc.len() <= chars.len() {
                let m = chars[iu..iu + subc.len()].iter().zip(subc.iter()).all(|(x, y)| if ic { x.eq_ignore_ascii_case(y) || x.to_lowercase().eq(y.to_lowercase()) } else { x == y });
                if m { return Ok(V::Int(i as i32)); }
            }
            i -= 1;
        }
        Ok(V::Int(-1))
    };
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "lastIndexOf", "(Ljava/lang/CharSequence;Ljava/lang/String;IZ)I", last_idx_s);
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "lastIndexOf$default", "(Ljava/lang/CharSequence;Ljava/lang/String;IZILjava/lang/Object;)I", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let flags = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let start = if flags & 2 != 0 { s.chars().count() as i32 } else { a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let ic = if flags & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        let chars: Vec<char> = s.chars().collect();
        let subc: Vec<char> = sub.chars().collect();
        if subc.is_empty() { return Ok(V::Int(start.min(chars.len() as i32).max(0))); }
        if start < 0 { return Ok(V::Int(-1)); }
        let max_start = (start as usize).min(chars.len().saturating_sub(subc.len()));
        let mut i = max_start as i64;
        while i >= 0 {
            let iu = i as usize;
            if iu + subc.len() <= chars.len() {
                let m = chars[iu..iu + subc.len()].iter().zip(subc.iter()).all(|(x, y)| if ic { x.eq_ignore_ascii_case(y) || x.to_lowercase().eq(y.to_lowercase()) } else { x == y });
                if m { return Ok(V::Int(i as i32)); }
            }
            i -= 1;
        }
        Ok(V::Int(-1))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "getLastIndex", "(Ljava/lang/CharSequence;)I", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        Ok(V::Int(s.chars().count() as i32 - 1))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "contains", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Z)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        let ok = if ic { s.to_lowercase().contains(&sub.to_lowercase()) } else { s.contains(&sub) };
        Ok(V::Int(if ok { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "contains$default", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;ZILjava/lang/Object;)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let sub = cs_char_seq(vm, a[1].as_ref());
        let flags = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let ic = if flags & 2 != 0 { false } else { a.get(2).map(|v| v.as_int() != 0).unwrap_or(false) };
        let ok = if ic { s.to_lowercase().contains(&sub.to_lowercase()) } else { s.contains(&sub) };
        Ok(V::Int(if ok { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "startsWith", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Z)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let p = cs_char_seq(vm, a[1].as_ref());
        let ic = a.get(2).map(|v| v.as_int() != 0).unwrap_or(false);
        Ok(V::Int(if starts_with_impl(&s, &p, ic, 0) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "startsWith", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;IZ)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let p = cs_char_seq(vm, a[1].as_ref());
        let st = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        let ic = a.get(3).map(|v| v.as_int() != 0).unwrap_or(false);
        Ok(V::Int(if starts_with_impl(&s, &p, ic, st) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "startsWith$default", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;ZILjava/lang/Object;)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let p = cs_char_seq(vm, a[1].as_ref());
        let flags = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let ic = if flags & 2 != 0 { false } else { a.get(2).map(|v| v.as_int() != 0).unwrap_or(false) };
        Ok(V::Int(if starts_with_impl(&s, &p, ic, 0) { 1 } else { 0 }))
    });
    vm.reg_intrinsic("Lkotlin/text/StringsKt__StringsKt;", "startsWith$default", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;IZILjava/lang/Object;)Z", |vm, a| {
        let s = cs_char_seq(vm, a[0].as_ref());
        let p = cs_char_seq(vm, a[1].as_ref());
        let flags = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let st = if flags & 2 != 0 { 0 } else { a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let ic = if flags & 4 != 0 { false } else { a.get(3).map(|v| v.as_int() != 0).unwrap_or(false) };
        Ok(V::Int(if starts_with_impl(&s, &p, ic, st) { 1 } else { 0 }))
    });
}

fn framework_intrinsics(vm: &mut Vm) {
    // Native fast paths for hot Kotlin framework methods (android.view.View /
    // android.content.res.TypedArray / LayoutAttrResolver). These are pure
    // data-structure walks over fields our Kotlin framework defines; running
    // them natively avoids thousands of interpreted steps per view inflation.
    vm.reg_intrinsic("Landroid/view/View;", "findViewById", "(I)Landroid/view/View;", |vm, a| {
        let id = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let mut stack: alloc::vec::Vec<u32> = alloc::vec::Vec::new();
        let root = a[0].as_ref();
        let root_id = vm.get_instance_field(root, "mId").map(|v| v.as_int()).unwrap_or(-1);
        if root_id == id { return Ok(Val::Ref(root)); }
        stack.push(root);
        while let Some(node) = stack.pop() {
            let children = match vm.get_instance_field(node, "children") {
                Ok(Val::Ref(c)) if c != 0 => c,
                _ => continue,
            };
            let (data, size) = {
                let sz = vm.get_instance_field(children, "size").map(|v| v.as_int()).unwrap_or(0);
                let d = vm.get_instance_field(children, "data").map(|v| v.as_ref()).unwrap_or(0);
                (d, sz)
            };
            if data == 0 || size <= 0 { continue; }
            let items: alloc::vec::Vec<Val> = match vm.obj(data) {
                Ok(o) => match &o.data { crate::vm::ObjData::Array(arr) => arr.iter().take(size as usize).copied().collect(), _ => alloc::vec::Vec::new() },
                Err(_) => alloc::vec::Vec::new(),
            };
            for v in items.iter().rev() {
                let c = v.as_ref();
                if c == 0 { continue; }
                let cid = vm.get_instance_field(c, "mId").map(|x| x.as_int()).unwrap_or(-1);
                if cid == id { return Ok(Val::Ref(c)); }
                if let Ok(Val::Ref(ch)) = vm.get_instance_field(c, "children") {
                    if ch != 0 {
                        let n = vm.get_instance_field(ch, "size").map(|x| x.as_int()).unwrap_or(0);
                        if n > 0 { stack.push(c); }
                    }
                }
            }
        }
        Ok(Val::Ref(0))
    });
    vm.reg_intrinsic("Landroid/content/res/TypedArray;", "hasValue", "(I)Z", |vm, a| {
        let r = a[0].as_ref();
        let i = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if i < 0 { return Ok(Val::Int(0)); }
        let types = match vm.get_instance_field(r, "types") { Ok(Val::Ref(t)) if t != 0 => t, _ => return Ok(Val::Int(0)) };
        let v = match vm.obj(types) { Ok(o) => match &o.data { crate::vm::ObjData::Array(arr) => arr.get(i as usize).map(|x| x.as_int()).unwrap_or(0), _ => 0 }, Err(_) => 0 };
        Ok(Val::Int(if v != 0 { 1 } else { 0 }))
    });
    // LayoutAttrResolver.has(I)Z: unboxed lookup in the per-node cache / XML attrs map.
    vm.reg_intrinsic("Landroid/view/LayoutAttrResolver;", "has", "(I)Z", |vm, a| {
        let r = a[0].as_ref();
        let attr = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let last = vm.get_instance_field(r, "lastAttr").map(|v| v.as_int()).unwrap_or(i32::MIN);
        if attr == last {
            let v = vm.get_instance_field(r, "lastVal");
            return Ok(Val::Int(if matches!(v, Ok(Val::Ref(x)) if x != 0) { 1 } else { 0 }));
        }
        let typed = match vm.get_instance_field(r, "typed") { Ok(Val::Ref(t)) if t != 0 => t, _ => 0 };
        if typed != 0 {
            if let Some(v) = crate::javautil::map_get_int_key(vm, typed, attr) {
                if let Val::Ref(s) = v {
                    if s != 0 {
                        let _ = vm.set_instance_field(r, "lastAttr", Val::Int(attr));
                        let _ = vm.set_instance_field(r, "lastVal", Val::Ref(s));
                        let empty = vm.str_of(s).map(|x| x.is_empty()).unwrap_or(true);
                        return Ok(Val::Int(if empty { 0 } else { 1 }));
                    }
                }
            }
        }
        let node = vm.get_instance_field(r, "node").map(|v| v.as_ref()).unwrap_or(0);
        let attrs = if node != 0 { vm.get_instance_field(node, "attrs").map(|v| v.as_ref()).unwrap_or(0) } else { 0 };
        if attrs == 0 { return Ok(Val::Int(0)); }
        if crate::javautil::map_get_int_key(vm, attrs, attr).is_none() {
            if typed != 0 {
                let empty = vm.alloc_string("");
                let key = vm.alloc_obj("Ljava/lang/Integer;")?;
                vm.set_instance_field(key, "value", Val::Int(attr))?;
                let _ = crate::javautil::native_map_put_pub(vm, &[Val::Ref(typed), Val::Ref(key), Val::Ref(empty)]);
            }
            let _ = vm.set_instance_field(r, "lastAttr", Val::Int(attr));
            let _ = vm.set_instance_field(r, "lastVal", Val::Ref(0));
            return Ok(Val::Int(0));
        }
        let v = vm.invoke_virtual(r, "computeValue$main(I)Ljava/lang/String;", &[Val::Int(attr)])?;
        let present = match v { Val::Ref(x) if x != 0 => vm.str_of(x).map(|t| !t.is_empty()).unwrap_or(false), _ => false };
        Ok(Val::Int(if present { 1 } else { 0 }))
    });
    // LayoutAttrResolver.value(I)Ljava/lang/String;
    vm.reg_intrinsic("Landroid/view/LayoutAttrResolver;", "value", "(I)Ljava/lang/String;", |vm, a| {
        let r = a[0].as_ref();
        let attr = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let last = vm.get_instance_field(r, "lastAttr").map(|v| v.as_int()).unwrap_or(i32::MIN);
        if attr == last {
            let v = vm.get_instance_field(r, "lastVal");
            return Ok(match v { Ok(Val::Ref(x)) if x != 0 => Val::Ref(x), _ => Val::Ref(0) });
        }
        let typed = match vm.get_instance_field(r, "typed") { Ok(Val::Ref(t)) if t != 0 => t, _ => 0 };
        if typed != 0 {
            if let Some(Val::Ref(s)) = crate::javautil::map_get_int_key(vm, typed, attr) {
                if s != 0 {
                    let _ = vm.set_instance_field(r, "lastAttr", Val::Int(attr));
                    let _ = vm.set_instance_field(r, "lastVal", Val::Ref(s));
                    let empty = vm.str_of(s).map(|x| x.is_empty()).unwrap_or(true);
                    return Ok(if empty { Val::Ref(0) } else { Val::Ref(s) });
                }
            }
        }
        let v = vm.invoke_virtual(r, "computeValue$main(I)Ljava/lang/String;", &[Val::Int(attr)])?;
        let s = v.as_ref();
        if s != 0 { let _ = vm.set_instance_field(r, "lastAttr", Val::Int(attr)); let _ = vm.set_instance_field(r, "lastVal", Val::Ref(s)); }
        Ok(if s != 0 { Val::Ref(s) } else { Val::Ref(0) })
    });
    // LayoutNode.getTypedArrayCache(I[III)[Object / putTypedArrayCache:
    // native equivalent of the Kotlin cache keyed by identityHashCode(attrs).
    vm.reg_intrinsic("Landroid/view/LayoutNode;", "getTypedArrayCache", "(I[III)[Ljava/lang/Object;", |vm, a| {
        let r = a[0].as_ref();
        let theme_id = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let attrs = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let def_attr = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let def_res = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let la = vm.get_instance_field(r, "lastKeyAttrs").map(|v| v.as_ref()).unwrap_or(0);
        if la == attrs {
            let lt = vm.get_instance_field(r, "lastKeyTheme").map(|v| v.as_int()).unwrap_or(-1);
            let lda = vm.get_instance_field(r, "lastKeyAttr").map(|v| v.as_int()).unwrap_or(0);
            let ldr = vm.get_instance_field(r, "lastKeyRes").map(|v| v.as_int()).unwrap_or(0);
            if lt == theme_id && lda == def_attr && ldr == def_res {
                if let Ok(Val::Ref(v)) = vm.get_instance_field(r, "lastKeyVal") { if v != 0 { return Ok(Val::Ref(v)); } }
            }
        }
        let map = match vm.get_instance_field(r, "typedArrays") { Ok(Val::Ref(m)) if m != 0 => m, _ => return Ok(Val::Ref(0)) };
        let idh = (attrs as i32).wrapping_mul(0x9e3779b1u32 as i32) as u32;
        let key = (((idh as u64) << 32) | ((theme_id as u64 & 0xffff) << 16) | ((def_attr as u64 & 0xff) << 8) | (def_res as u64 & 0xff)) as i64;
        let kobj = vm.alloc_obj("Ljava/lang/Long;")?;
        vm.set_instance_field(kobj, "value", Val::Long(key))?;
        let e = match crate::javautil::native_map_get_pub(vm, &[Val::Ref(map), Val::Ref(kobj)]) { Ok(Val::Ref(x)) if x != 0 => x, _ => return Ok(Val::Ref(0)) };
        let arr: alloc::vec::Vec<Val> = match vm.obj(e) { Ok(o) => match &o.data { crate::vm::ObjData::Array(x) => x.clone(), _ => return Ok(Val::Ref(0)) }, Err(_) => return Ok(Val::Ref(0)) };
        if arr.len() < 5 || arr[0].as_ref() != attrs || arr[1].as_int() != theme_id || arr[2].as_int() != def_attr || arr[3].as_int() != def_res { return Ok(Val::Ref(0)); }
        let snap = arr[4];
        let _ = vm.set_instance_field(r, "lastKeyAttrs", Val::Ref(attrs));
        let _ = vm.set_instance_field(r, "lastKeyTheme", Val::Int(theme_id));
        let _ = vm.set_instance_field(r, "lastKeyAttr", Val::Int(def_attr));
        let _ = vm.set_instance_field(r, "lastKeyRes", Val::Int(def_res));
        let _ = vm.set_instance_field(r, "lastKeyVal", snap);
        Ok(snap)
    });
    vm.reg_intrinsic("Landroid/view/LayoutNode;", "putTypedArrayCache", "(I[III[Ljava/lang/Object;)V", |vm, a| {
        let r = a[0].as_ref();
        let theme_id = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let attrs = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let def_attr = a.get(3).map(|v| v.as_int()).unwrap_or(0);
        let def_res = a.get(4).map(|v| v.as_int()).unwrap_or(0);
        let snap = a.get(5).copied().unwrap_or(Val::Ref(0));
        let map = match vm.get_instance_field(r, "typedArrays") { Ok(Val::Ref(m)) if m != 0 => m, _ => return Ok(Val::Int(0)) };
        let sz = crate::javautil::native_map_size_pub(vm, &[Val::Ref(map)])?.as_int();
        if sz >= 32 { return Ok(Val::Int(0)); }
        let idh = (attrs as i32).wrapping_mul(0x9e3779b1u32 as i32) as u32;
        let key = (((idh as u64) << 32) | ((theme_id as u64 & 0xffff) << 16) | ((def_attr as u64 & 0xff) << 8) | (def_res as u64 & 0xff)) as i64;
        let kobj = vm.alloc_obj("Ljava/lang/Long;")?;
        vm.set_instance_field(kobj, "value", Val::Long(key))?;
        let entry = vm.alloc_array("[Ljava/lang/Object;", 5, Val::Ref(0))?;
        if let crate::vm::ObjData::Array(ref mut x) = vm.obj_mut(entry)?.data {
            x[0] = Val::Ref(attrs); x[1] = Val::Int(theme_id); x[2] = Val::Int(def_attr); x[3] = Val::Int(def_res); x[4] = snap;
        }
        let _ = crate::javautil::native_map_put_pub(vm, &[Val::Ref(map), Val::Ref(kobj), Val::Ref(entry)]);
        let _ = vm.set_instance_field(r, "lastKeyAttrs", Val::Ref(attrs));
        let _ = vm.set_instance_field(r, "lastKeyTheme", Val::Int(theme_id));
        let _ = vm.set_instance_field(r, "lastKeyAttr", Val::Int(def_attr));
        let _ = vm.set_instance_field(r, "lastKeyRes", Val::Int(def_res));
        let _ = vm.set_instance_field(r, "lastKeyVal", snap);
        Ok(Val::Int(0))
    });
    // AttributeSetImpl.getAttr(I)AttrValue: native lookup of the per-node attr cache.
    vm.reg_intrinsic("Landroid/view/AttributeSetImpl;", "getAttr", "(I)Landroid/util/AttrValue;", |vm, a| {
        let r = a[0].as_ref();
        let attr_id = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let node = match vm.get_instance_field(r, "node") { Ok(Val::Ref(n)) if n != 0 => n, _ => return Ok(Val::Ref(0)) };
        let cache = match vm.get_instance_field(node, "attrValueCache") { Ok(Val::Ref(m)) if m != 0 => m, _ => return Ok(Val::Ref(0)) };
        if let Some(v) = crate::javautil::map_get_int_key(vm, cache, attr_id) {
            if let Val::Ref(x) = v {
                if x != 0 {
                    let cls = vm.class_of(x).map(String::from).unwrap_or_default();
                    if cls == "Landroid/util/AttrValue;" && vm.get_instance_field(x, "type").map(|t| t.as_int()).unwrap_or(0) == 0 {
                        // MISSING_ATTR sentinel (type 0 & data 0 & string null) vs real type 0 impossible
                        if vm.get_instance_field(x, "data").map(|t| t.as_int()).unwrap_or(0) == 0 {
                            return Ok(Val::Ref(0));
                        }
                    }
                    return Ok(Val::Ref(x));
                }
            }
        }
        // Miss: delegate to the Kotlin implementation (builds and caches AttrValue).
        let v = vm.invoke_virtual(r, "getAttrImpl(I)Landroid/util/AttrValue;", &[Val::Int(attr_id)])?;
        Ok(v)
    });
    // LayoutInflater.nativeParseTree(String)LayoutNode: Rust parser for the
    // host's line-based layout encoding (same result as the Kotlin fallback).
    vm.reg_intrinsic("Landroid/view/LayoutInflater;", "nativeParseTree", "(Ljava/lang/String;)Landroid/view/LayoutNode;", native_parse_layout_tree);
    // TypedArray.adopt$main(Theme, [I, [Object])V: copy cached snapshot arrays into fields.
    vm.reg_intrinsic("Landroid/content/res/TypedArray;", "adopt$main", "(Landroid/content/res/Resources$Theme;[I[Ljava/lang/Object;)V", |vm, a| {
        let r = a[0].as_ref();
        let theme = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let attrs = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let snap = a.get(3).map(|v| v.as_ref()).unwrap_or(0);
        let res = vm.invoke_virtual(theme, "getRes()Landroid/content/res/Resources;", &[]).unwrap_or(Val::Ref(0));
        let _ = vm.set_instance_field(r, "resRef", res);
        let _ = vm.set_instance_field(r, "themeRef", Val::Ref(theme));
        let _ = vm.set_instance_field(r, "attrIds", Val::Ref(attrs));
        let n = match vm.obj(attrs) { Ok(o) => match &o.data { crate::vm::ObjData::Array(arr) => arr.len() as i32, _ => 0 }, Err(_) => 0 };
        let _ = vm.set_instance_field(r, "length", Val::Int(n));
        let items: alloc::vec::Vec<Val> = match vm.obj(snap) { Ok(o) => match &o.data { crate::vm::ObjData::Array(arr) => arr.clone(), _ => alloc::vec::Vec::new() }, Err(_) => alloc::vec::Vec::new() };
        let names = ["types", "datas", "strings", "resourceIds", "values"];
        for (i, name) in names.iter().enumerate() {
            if let Some(v) = items.get(i) { let _ = vm.set_instance_field(r, name, *v); }
        }
        Ok(Val::Int(0))
    });
}

fn mk_hashmap(vm: &mut Vm) -> Result<u32, VmError> {
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    crate::javautil::native_map_init_pub(vm, &[Val::Ref(m)])?;
    Ok(m)
}
fn mk_arraylist(vm: &mut Vm) -> Result<u32, VmError> {
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(l, "<init>()V", &[])?;
    Ok(l)
}
fn map_put_boxed_int(vm: &mut Vm, map: u32, key: i32, val: Val) -> Result<(), VmError> {
    let k = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(k, "value", Val::Int(key))?;
    crate::javautil::native_map_put_pub(vm, &[Val::Ref(map), Val::Ref(k), val])?;
    Ok(())
}
fn map_put_str(vm: &mut Vm, map: u32, key: &str, val: Val) -> Result<(), VmError> {
    let k = vm.alloc_string(key);
    crate::javautil::native_map_put_pub(vm, &[Val::Ref(map), Val::Ref(k), val])?;
    Ok(())
}
fn native_parse_layout_tree(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let raw = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    // Root container (not returned; its first child is the tree root).
    let root = vm.alloc_obj("Landroid/view/LayoutNode;")?;
    let rname = vm.alloc_string("");
    vm.set_instance_field(root, "name", Val::Ref(rname))?;
    let rattrs = mk_hashmap(vm)?;
    vm.set_instance_field(root, "attrs", Val::Ref(rattrs))?;
    let rchildren = mk_arraylist(vm)?;
    vm.set_instance_field(root, "children", Val::Ref(rchildren))?;
    let rnamed = mk_hashmap(vm)?;
    vm.set_instance_field(root, "named", Val::Ref(rnamed))?;
    let rtypes = mk_hashmap(vm)?;
    vm.set_instance_field(root, "attrTypes", Val::Ref(rtypes))?;
    let rntypes = mk_hashmap(vm)?;
    vm.set_instance_field(root, "namedTypes", Val::Ref(rntypes))?;
    let avc = mk_hashmap(vm)?; vm.set_instance_field(root, "attrValueCache", Val::Ref(avc))?;
    let tas = mk_hashmap(vm)?; vm.set_instance_field(root, "typedArrays", Val::Ref(tas))?;
    let rac = mk_hashmap(vm)?; vm.set_instance_field(root, "resolvedAttrCache", Val::Ref(rac))?;
    let r_idh = (rattrs as i32).wrapping_mul(0x9e3779b1u32 as i32);
    vm.set_instance_field(root, "attrsId", Val::Int(r_idh))?;
    vm.set_instance_field(root, "lastKeyTheme", Val::Int(-1))?;
    vm.set_instance_field(root, "lastObjTheme", Val::Int(-1))?;
    vm.set_instance_field(root, "lastKeyAttr", Val::Int(i32::MIN))?;
    vm.set_instance_field(root, "lastObjAttr", Val::Int(0))?;
    let mut stack: alloc::vec::Vec<u32> = alloc::vec![root];
    for line in raw.split('\n') {
        if line.is_empty() { continue; }
        let parts: alloc::vec::Vec<&str> = line.split('\u{1}').collect();
        if parts.len() < 2 { continue; }
        let depth: i32 = parts[0].trim().parse().unwrap_or(0);
        let name = parts[1];
        let attrs = mk_hashmap(vm)?;
        let named = mk_hashmap(vm)?;
        let attr_types = mk_hashmap(vm)?;
        let named_types = mk_hashmap(vm)?;
        if parts.len() >= 3 && !parts[2].is_empty() {
            for kv in parts[2].split('\u{2}') {
                let eq = match kv.find('=') { Some(i) if i > 0 => i, _ => continue };
                let k = &kv[..eq];
                let mut v: &str = &kv[eq + 1..];
                let mut vt: i32 = 0;
                if let Some(sep) = v.rfind('\u{4}') {
                    vt = v[sep + 1..].trim().parse().unwrap_or(0);
                    v = &v[..sep];
                }
                if let Some(n) = k.strip_prefix('@') {
                    let vs = vm.alloc_string(v);
                    map_put_str(vm, named, n, Val::Ref(vs))?;
                    // namedTypes stores Integer vt keyed by name string
                    let kobj = vm.alloc_string(n);
                    let vtobj = vm.alloc_obj("Ljava/lang/Integer;")?;
                    vm.set_instance_field(vtobj, "value", Val::Int(vt))?;
                    crate::javautil::native_map_put_pub(vm, &[Val::Ref(named_types), Val::Ref(kobj), Val::Ref(vtobj)])?;
                } else {
                    let ki: i32 = match k.trim().parse() { Ok(x) => x, Err(_) => continue };
                    let vs = vm.alloc_string(v);
                    map_put_boxed_int(vm, attrs, ki, Val::Ref(vs))?;
                    let vtobj = vm.alloc_obj("Ljava/lang/Integer;")?;
                    vm.set_instance_field(vtobj, "value", Val::Int(vt))?;
                    map_put_boxed_int(vm, attr_types, ki, Val::Ref(vtobj))?;
                }
            }
        }
        let node = vm.alloc_obj("Landroid/view/LayoutNode;")?;
        let ns = vm.alloc_string(name);
        vm.set_instance_field(node, "name", Val::Ref(ns))?;
        vm.set_instance_field(node, "attrs", Val::Ref(attrs))?;
        let children = mk_arraylist(vm)?;
        vm.set_instance_field(node, "children", Val::Ref(children))?;
        vm.set_instance_field(node, "named", Val::Ref(named))?;
        vm.set_instance_field(node, "attrTypes", Val::Ref(attr_types))?;
        vm.set_instance_field(node, "namedTypes", Val::Ref(named_types))?;
        let avc2 = mk_hashmap(vm)?; vm.set_instance_field(node, "attrValueCache", Val::Ref(avc2))?;
        let tas2 = mk_hashmap(vm)?; vm.set_instance_field(node, "typedArrays", Val::Ref(tas2))?;
        let rac2 = mk_hashmap(vm)?; vm.set_instance_field(node, "resolvedAttrCache", Val::Ref(rac2))?;
        let idh = (attrs as i32).wrapping_mul(0x9e3779b1u32 as i32);
        vm.set_instance_field(node, "attrsId", Val::Int(idh))?;
        vm.set_instance_field(node, "lastKeyTheme", Val::Int(-1))?;
        vm.set_instance_field(node, "lastObjTheme", Val::Int(-1))?;
        vm.set_instance_field(node, "lastKeyAttr", Val::Int(i32::MIN))?;
        vm.set_instance_field(node, "lastObjAttr", Val::Int(0))?;
        let need = (depth as usize) + 1;
        while stack.len() > need { stack.pop(); }
        let parent = *stack.last().unwrap();
        let pchildren = vm.get_instance_field(parent, "children")?.as_ref();
        vm.invoke_virtual(pchildren, "add(Ljava/lang/Object;)Z", &[Val::Ref(node)])?;
        stack.push(node);
    }
    let rchildren = vm.get_instance_field(root, "children")?.as_ref();
    let size = vm.get_instance_field(rchildren, "size").map(|v| v.as_int()).unwrap_or(0);
    let res = if size > 0 {
        vm.invoke_virtual(rchildren, "get(I)Ljava/lang/Object;", &[Val::Int(0)])?
    } else {
        Val::Ref(0)
    };
    Ok(res)
}

pub fn register_android_natives(vm: &mut Vm) {
    kotlin_intrinsics(vm);
    crate::jsbridge::register(vm);
    framework_intrinsics(vm);
    crate::net::register_android_net(vm);
    crate::linuxfs::register(vm);
    // `android.*` classes are defined by our own Kotlin framework DEX; here we
    // only register the native hooks their `external` methods resolve to.
    vm.register_native("Landroid/util/Log;", "nativeLog", "(Ljava/lang/String;Ljava/lang/String;)V", native_log_i);
    vm.register_native("Landroid/view/View;", "nativeCreateView", "(II)J", native_create_view);
    vm.register_native("Landroid/view/View;", "nativeRenderView", "(J)I", native_render_view);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawRect", "(JIIII)V", native_draw_rect);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawRectColor", "(JIIIII)V", native_draw_rect_color);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawCircleColor", "(JIIII)V", native_draw_circle_color);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawBitmapPixels", "(J[IIIIIII)V", native_draw_bitmap_pixels);
    vm.register_native("Landroid/graphics/Canvas;", "nativeClearColor", "(JI)V", native_clear_color);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawText", "(JIIILjava/lang/String;)V", native_draw_text);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawTextSized", "(JIIILjava/lang/String;F)V", native_draw_text_sized);
    vm.register_native("Landroid/graphics/Paint;", "nativeMeasureText", "(Ljava/lang/String;F)F", native_measure_text);
    vm.register_native("Landroid/os/GcStats;", "nativeStats", "()[J", native_gc_stats);
    vm.register_native("Landroid/os/VmStats;", "nativeStats", "()[J", native_vm_stats);
    vm.register_native("Landroid/graphics/Paint;", "nativeTextMetrics", "(F)[F", native_text_metrics);
    vm.register_native("Landroid/graphics/Paint;", "nativeBreakText", "(Ljava/lang/String;IIFF[F)I", native_break_text);
    vm.register_native("Landroid/view/View;", "nativeSetFrame", "(JIIII)V", native_set_frame);
    vm.register_native("Landroid/view/View;", "nativeSetColor", "(JI)V", native_set_color);
    vm.register_native("Landroid/content/Context;", "createServiceObject", "(Ljava/lang/String;)Ljava/lang/Object;", native_create_service);
    vm.register_native("Landru/stub/Stub;", "make", "(Ljava/lang/String;I)Ljava/lang/Object;", native_stub_make);
    register_reflection_natives(vm);
    vm.reg_class("Ljava/util/concurrent/ThreadLocalRandom;", Some("Ljava/util/Random;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "current", "()Ljava/util/concurrent/ThreadLocalRandom;", ACC_PUBLIC | ACC_STATIC, native_tlr_current);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextInt", "()I", ACC_PUBLIC, native_tlr_next_int);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextInt", "(I)I", ACC_PUBLIC, native_tlr_next_bound);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextInt", "(II)I", ACC_PUBLIC, native_tlr_next_origin_bound);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextLong", "()J", ACC_PUBLIC, native_tlr_next_long);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextLong", "(J)J", ACC_PUBLIC, native_tlr_next_long_bound);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextDouble", "()D", ACC_PUBLIC, native_tlr_next_double);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextDouble", "(D)D", ACC_PUBLIC, native_tlr_next_double_bound);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextBoolean", "()Z", ACC_PUBLIC, native_tlr_next_bool);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "nextFloat", "()F", ACC_PUBLIC, native_tlr_next_float);
    vm.reg_method("Ljava/util/concurrent/ThreadLocalRandom;", "setSeed", "(J)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Landroid/os/SystemProperties;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Landroid/os/SystemProperties;", "get", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, jv_empty_str);
    vm.reg_method("Landroid/os/SystemProperties;", "get", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, jv_arg1_str);
    vm.reg_method("Landroid/os/SystemProperties;", "getInt", "(Ljava/lang/String;I)I", ACC_PUBLIC | ACC_STATIC, jv_arg1_int);
    vm.reg_method("Landroid/os/SystemProperties;", "getLong", "(Ljava/lang/String;J)J", ACC_PUBLIC | ACC_STATIC, jv_arg1_long);
    vm.reg_method("Landroid/os/SystemProperties;", "getBoolean", "(Ljava/lang/String;Z)Z", ACC_PUBLIC | ACC_STATIC, jv_arg1_int);
    vm.reg_method("Landroid/os/SystemProperties;", "set", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Landroid/os/SystemProperties;", "addChangeCallback", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Landroid/os/SystemProperties;", "addChangeCallback", "(Ljava/lang/Runnable;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    register_extra_view_natives(vm);
    vm.register_native("Landroid/util/DisplayInfo;", "nativeWidth", "()I", native_display_width);
    vm.register_native("Landroid/util/DisplayInfo;", "nativeHeight", "()I", native_display_height);
    vm.register_native("Landroid/util/DisplayInfo;", "nativeDensityDpi", "()I", native_display_density);
    vm.register_native("Landroid/graphics/BitmapFactory;", "nativeDecodePng", "([BIZLandroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;", native_bitmap_decode_png);
    vm.register_native("Landroid/graphics/Bitmap;", "nativeScaleBitmap", "([IIIII)[I", native_bitmap_scale);
    vm.register_native("Landroid/graphics/Bitmap;", "nativeCompressPng", "([III)[B", native_bitmap_compress_png);
    vm.register_native("Landroid/graphics/Bitmap$Companion;", "nativeScaleBitmap", "([IIIII)[I", native_bitmap_scale);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetString", "(I)Ljava/lang/String;", native_get_string);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetQuantityString", "(II)Ljava/lang/String;", native_get_quantity_string);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetColor", "(I)I", native_get_color);
    vm.register_native("Landroid/content/res/Resources;", "nativeResolve", "(I)[Ljava/lang/Object;", native_res_resolve);
    vm.register_native("Landroid/content/res/Resources;", "nativeResolveType", "(I)I", native_res_type);
    vm.register_native("Landroid/content/res/Resources;", "nativeResolveData", "(I)I", native_res_data);
    vm.register_native("Landroid/content/res/Resources;", "nativeResolveString", "(I)Ljava/lang/String;", native_res_string);
    vm.register_native("Landroid/content/res/Resources;", "nativeRawString", "(I)Ljava/lang/String;", native_res_raw_string);
    vm.register_native("Landroid/content/res/Resources;", "nativeBagParent", "(I)I", native_res_bag_parent);
    vm.register_native("Landroid/content/res/Resources;", "nativeBagItems", "(I)[I", native_res_bag_items);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetTypeName", "(I)Ljava/lang/String;", native_res_type_name);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetEntryName", "(I)Ljava/lang/String;", native_res_entry_name);
    vm.register_native("Landroid/content/res/Resources;", "nativeFindIdentifier", "(Ljava/lang/String;Ljava/lang/String;)I", native_res_find_identifier);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetFile", "(I)[B", native_res_get_file);
    vm.register_native("Landroid/content/res/Resources;", "nativeInflateXml", "(I)Ljava/lang/String;", native_res_inflate_xml);
    vm.register_native("Lorg/xmlpull/v1/XmlPullParser;", "nativeParsePlainXml", "(Ljava/lang/String;)Ljava/lang/String;", native_parse_plain_xml);
    vm.register_native("Ljavax/xml/parsers/DomParser;", "nativeParseDom", "(Ljava/lang/String;)Ljava/lang/String;", native_parse_dom);
    vm.register_native("Landroid/view/LayoutInflater;", "nativeInflate", "(I)Ljava/lang/String;", native_layout_inflate);
    vm.register_native("Landroid/content/res/Resources;", "nativeGetThemeResId", "()I", native_res_theme_id);
    vm.register_native("Landroid/content/res/AssetManager;", "nativeOpen", "(Ljava/lang/String;)[B", native_asset_open);
    vm.register_native("Landroid/content/res/AssetManager;", "nativeList", "(Ljava/lang/String;)[Ljava/lang/String;", native_asset_list);
    vm.register_native("Landroid/os/SystemClock;", "nativeUptimeMillis", "()J", native_uptime_ms);
    vm.register_native("Landroid/os/SystemClock;", "nativeElapsedRealtimeNanos", "()J", native_elapsed_realtime_nanos);
    vm.register_native("Landroid/os/Looper;", "nativeNowMillis", "()J", native_uptime_ms);
    vm.register_native("Landroid/app/ActivityThread;", "sleepMillis", "(J)V", native_sleep_millis);
    vm.register_native("Landroid/app/ActivityThread;", "nativePumpBackgroundTasks", "(I)I", native_pump_background_tasks);
    vm.register_native("Landroid/app/ActivityThread;", "nativePumpPlatformLooper", "()I", native_pump_platform_looper);
    vm.register_native("Landroid/app/ActivityThread;", "nativeTakeTap", "(I)Ljava/lang/String;", native_take_tap);
    vm.register_native("Landroid/app/ActivityThread;", "nativeHasPendingTaps", "()Z", native_has_pending_taps);
    vm.register_native("Landroid/app/ActivityThread;", "nativeTakeText", "(I)Ljava/lang/String;", native_take_text);
    vm.register_native("Landroid/app/ActivityThread;", "nativeScheduleText", "(IIILjava/lang/String;)V", native_schedule_text);
    vm.register_native("Landroid/app/ActivityThread;", "nativeHasPendingTexts", "()Z", native_has_pending_texts);
    vm.register_native("Landroid/app/ActivityThread;", "nativeTakeBack", "(I)Z", native_take_back);
    vm.register_native("Landroid/app/ActivityThread;", "nativeHasPendingBacks", "()Z", native_has_pending_backs);
    vm.register_native("Landroid/app/ActivityThread;", "nativeNextTimerMs", "()J", native_next_timer_ms);
    vm.register_native("Landroid/app/ActivityThread;", "nativeFireNextTimerNow", "()Z", native_fire_next_timer_now);
    vm.register_native("Landroid/app/ActivityThread;", "nativeGetApplicationClass", "()Ljava/lang/String;", native_get_application_class);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetPackageName", "()Ljava/lang/String;", native_pm_package_name);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetActivities", "()[Ljava/lang/String;", native_pm_activities);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetActivityThemes", "()[Ljava/lang/String;", native_pm_activity_themes);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetInstalledApps", "()[Ljava/lang/String;", native_pm_installed_apps);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetActivityMeta", "(Ljava/lang/String;)[Ljava/lang/String;", native_pm_activity_meta);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeGetProviders", "()[Ljava/lang/String;", native_pm_providers);
    vm.register_native("Landroid/content/pm/PackageManager;", "nativeCheckPermission", "(Ljava/lang/String;Ljava/lang/String;)I", native_check_permission);
    vm.register_native("Landroid/content/Context;", "nativeCheckPermission", "(Ljava/lang/String;Ljava/lang/String;)I", native_check_permission);
    vm.register_native("Landroid/os/Looper;", "nativeMainThread", "()Ljava/lang/Thread;", native_looper_main_thread);
    vm.register_native("Landroid/os/Looper$Companion;", "nativeMainThread", "()Ljava/lang/Thread;", native_looper_main_thread);
    vm.register_native("Landroid/os/Looper;", "nativeEnterMainThread", "()Ljava/lang/Thread;", native_looper_enter_main_thread);
    vm.register_native("Landroid/os/Looper$Companion;", "nativeEnterMainThread", "()Ljava/lang/Thread;", native_looper_enter_main_thread);
    vm.register_native("Landroid/os/Looper;", "nativeRestoreThread", "(Ljava/lang/Thread;)V", native_looper_restore_thread);
    vm.register_native("Landroid/os/Looper$Companion;", "nativeRestoreThread", "(Ljava/lang/Thread;)V", native_looper_restore_thread);
    vm.register_native("Landroid/content/Context;", "nativeRequestPermission", "(Ljava/lang/String;Ljava/lang/String;)Z", native_request_permission);
    vm.register_native("Landroid/media/MediaExtractor;", "nativeSamplePts", "(Ljava/lang/String;)[J", native_extract_pts);
    vm.register_native("Landroid/media/MediaExtractor;", "nativeSampleKeys", "(Ljava/lang/String;)[I", native_extract_keys);
    vm.register_native("Landroid/media/MediaExtractor;", "nativeSamplePayloads", "(Ljava/lang/String;)[[B", native_extract_payloads);
    vm.register_native("Landroid/os/Binder;", "nativeBinderTransactBatch", "(Ljava/lang/String;[I[[B)[[B", native_binder_transact_batch);
    vm.register_native("Landroid/os/Binder;", "nativeBinderTransact", "(Ljava/lang/String;I[B)[B", native_binder_transact);
    vm.register_native("Landroid/media/MediaCodec;", "nativeDecodeVideoFrames", "(Ljava/lang/String;)[[B", native_media_decode_video_frames);
    vm.register_native("Landroid/media/MediaCodec;", "nativeDecodeVideo", "(Ljava/lang/String;)[B", native_media_decode_video);
    vm.register_native("Landroid/media/MediaCodec;", "nativeDecodeVideoWidth", "(Ljava/lang/String;)I", native_media_decode_video_w);
    vm.register_native("Landroid/media/MediaCodec;", "nativeDecodeVideoHeight", "(Ljava/lang/String;)I", native_media_decode_video_h);
    vm.register_native("Landroid/media/MediaPlayer;", "nativeDecodeAudio", "(Ljava/lang/String;)[B", native_media_decode);
    vm.register_native("Landroid/media/MediaPlayer;", "nativeDecodeAudioRate", "(Ljava/lang/String;)I", native_media_decode_rate);
    vm.register_native("Landroid/media/MediaPlayer;", "nativeDecodeAudioChannels", "(Ljava/lang/String;)I", native_media_decode_channels);
    vm.register_native("Landroid/content/SharedPreferences;", "nativeLoad", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", native_prefs_load);
    vm.register_native("Landroid/content/SharedPreferences;", "nativeSave", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z", native_prefs_save);
    vm.register_native("Landroid/app/NotificationManager;", "nativeNotify", "(Ljava/lang/String;Ljava/lang/String;)Z", native_notify);
    vm.register_native("Landroid/app/ActivityThread;", "nativeStartActivity", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", native_start_activity);
    vm.register_native("Landroid/app/ActivityThread;", "nativeStartService", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", native_start_service);
    vm.register_native("Landroid/app/ActivityThread;", "nativeStopService", "(Ljava/lang/String;)Ljava/lang/String;", native_stop_service);
    crate::fileio::register_android(vm);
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

fn native_draw_rect_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let l = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let t = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let r = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let b = args.get(5).map(|v| v.as_int()).unwrap_or(0);
    let c = args.get(6).map(|v| v.as_int()).unwrap_or(0) as u32;
    vm.host.draw_rect_color(h, l, t, r, b, c);
    Ok(Val::Int(0))
}
fn native_draw_bitmap_pixels(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let arr = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let w = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let hh = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let x = args.get(5).map(|v| v.as_int()).unwrap_or(0);
    let y = args.get(6).map(|v| v.as_int()).unwrap_or(0);
    let dw = args.get(7).map(|v| v.as_int()).unwrap_or(0);
    let dh = args.get(8).map(|v| v.as_int()).unwrap_or(0);
    let pixels: Vec<u32> = match vm.obj(arr) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.iter().map(|v| v.as_int() as u32).collect(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    vm.host.draw_bitmap(h, &pixels, w, hh, x, y, dw, dh);
    Ok(Val::Int(0))
}
fn native_draw_circle_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let cx = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let cy = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let rad = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let c = args.get(5).map(|v| v.as_int()).unwrap_or(0) as u32;
    vm.host.draw_circle_color(h, cx, cy, rad, c);
    Ok(Val::Int(0))
}
fn native_stub_make(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    if desc == "Ljava/lang/String;" { let r = vm.alloc_string(""); return Ok(Val::Ref(r)); }
    if desc.starts_with('[') {
        // Array-returning stubs get a real empty array so callers can iterate/use it.
        let elem = match desc.chars().nth(1) {
            Some('[') | Some('L') => Val::Ref(0),
            Some('J') => Val::Long(0),
            Some('F') => Val::Float(0.0),
            Some('D') => Val::Double(0.0),
            Some('Z') => Val::Int(0),
            _ => Val::Int(0),
        };
        return match vm.alloc_array(&desc, 0, elem) { Ok(r) => Ok(Val::Ref(r)), Err(_) => Ok(Val::Ref(0)) };
    }
    if desc.starts_with('L') {
        // Collection interfaces/abstract classes: allocate a real empty
        // implementation so callers can safely call isEmpty()/size()/iterator().
        let impl_desc = match desc.as_str() {
            "Ljava/util/List;" | "Ljava/util/Collection;" | "Ljava/lang/Iterable;" | "Ljava/util/ArrayList;" | "Ljava/util/AbstractList;" => Some("Ljava/util/ArrayList;"),
            "Ljava/util/Set;" | "Ljava/util/HashSet;" | "Ljava/util/AbstractSet;" => Some("Ljava/util/HashSet;"),
            "Ljava/util/Map;" | "Ljava/util/HashMap;" | "Ljava/util/AbstractMap;" => Some("Ljava/util/HashMap;"),
            "Ljava/util/concurrent/Executor;" | "Ljava/util/concurrent/ExecutorService;" | "Ljava/util/concurrent/AbstractExecutorService;" => Some("Ljava/util/concurrent/ThreadPoolExecutor;"),
            "Ljava/util/concurrent/ScheduledExecutorService;" => Some("Ljava/util/concurrent/ScheduledThreadPoolExecutor;"),
            _ => None,
        };
        let target = impl_desc.unwrap_or(&desc);
        match vm.alloc_obj(target) {
            Ok(r) => { let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) }
            Err(_) => Ok(Val::Ref(0)),
        }
    } else { Ok(Val::Ref(0)) }
}
fn native_create_service(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    match vm.alloc_obj(&desc) {
        Ok(r) => { let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) }
        Err(_) => Ok(Val::Ref(0)),
    }
}
fn native_draw_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let x = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let y = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let c = args.get(4).map(|v| v.as_int()).unwrap_or(0) as u32;
    let text = vm.str_of(args.get(5).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    vm.host.draw_text(h, x, y, c, &text, 12.0);
    Ok(Val::Int(0))
}
fn native_draw_text_sized(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let x = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let y = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let c = args.get(4).map(|v| v.as_int()).unwrap_or(0) as u32;
    let text = vm.str_of(args.get(5).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let size = args.get(6).map(|v| v.as_float()).unwrap_or(12.0);
    vm.host.draw_text(h, x, y, c, &text, size);
    Ok(Val::Int(0))
}
fn native_measure_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // instance method on Paint: args[0]=this, args[1]=text, args[2]=size
    let text = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let size = args.get(2).map(|v| v.as_float()).unwrap_or(12.0);
    Ok(Val::Float(vm.host.measure_text(&text, size)))
}
fn native_text_metrics(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let size = args.get(1).map(|v| v.as_float()).unwrap_or(12.0);
    let (asc, desc, lh) = vm.host.text_metrics(size);
    let arr = vm.alloc_array("[F", 3, Val::Float(0.0))?;
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        v[0] = Val::Float(asc); v[1] = Val::Float(desc); v[2] = Val::Float(lh);
    }
    Ok(Val::Ref(arr))
}
fn native_break_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // (text, start, end, maxWidth, size, measuredWidthOut)
    let text = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let start = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let end = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let max_w = args.get(4).map(|v| v.as_float()).unwrap_or(0.0);
    let size = args.get(5).map(|v| v.as_float()).unwrap_or(12.0);
    let (n, w) = vm.host.break_text(&text, start, end, max_w, size);
    let out = args.get(6).map(|v| v.as_ref()).unwrap_or(0);
    if out != 0 {
        if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(out)?.data {
            if !v.is_empty() { v[0] = Val::Float(w); }
        }
    }
    Ok(Val::Int(n as i32))
}
fn native_clear_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let c = args.get(2).map(|v| v.as_int()).unwrap_or(0) as u32;
    vm.host.clear_color(h, c);
    Ok(Val::Int(0))
}
fn native_set_frame(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let l = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let t = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let r = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let b = args.get(5).map(|v| v.as_int()).unwrap_or(0);
    vm.host.set_frame(h, l, t, r, b);
    Ok(Val::Int(0))
}
fn native_set_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let c = args.get(2).map(|v| v.as_int()).unwrap_or(0) as u32;
    vm.host.set_color(h, c);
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
fn native_get_quantity_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let q = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    if let Some(s) = vm.host.res_plural(id, q) { let r = vm.alloc_string(&s); return Ok(Val::Ref(r)); }
    match vm.host.get_string(id) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Err(vm.make_exception("Landroid/content/res/Resources$NotFoundException;", &alloc::format!("plural resource {:#x} not found", id))),
    }
}
fn native_get_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    if let Some(c) = vm.host.get_color(id) { return Ok(Val::Int(c as i32)); }
    if let Some(c) = framework_color(id) { return Ok(Val::Int(c as i32)); }
    Err(vm.make_exception("Landroid/content/res/Resources$NotFoundException;", &alloc::format!("color resource {:#x} not found", id)))
}
/// Fallback for common Android framework color resources (android.R.color.*)
/// when the app's resources.arsc does not contain the framework package.
/// Values follow AOSP frameworks/base/core/res/res/values/colors.xml.
pub fn framework_color(id: u32) -> Option<u32> {
    Some(match id {
        0x0106_000b => 0xffff_ffff, // white
        0x0106_000c => 0xff00_0000, // black
        0x0106_000d => 0x0000_0000, // transparent
        0x0106_001e => 0xfffa_fafa, // background_material_light
        0x0106_001f => 0xff30_3030, // background_material_dark
        0x0106_0027 => 0xff00_0000, // background_dark
        0x0106_0028 => 0xffff_ffff, // background_light
        0x0106_0038 => 0xff00_0000, // primary_text_default_material_light
        0x0106_0039 => 0xff00_0000,
        0x0106_003d => 0xff3f_51b5, // holo_blue_light-ish primary
        0x0106_003f => 0xff30_3f9f, // primary dark
        0x0106_0042 => 0xff00_0000, // neutral text
        0x0106_0046 => 0xff00_0000,
        0x0106_0047 => 0xff00_0000,
        0x0106_0060 => 0xff00_0000,
        0x0106_006c => 0xff00_0000,
        0x0106_006d => 0xff00_0000,
        // Material3 / dynamic-system color palette (android.R.color.system_*).
        // Compose Material3 DynamicColors reads these android.R.color entries to
        // build the dynamic ColorScheme; without them every scheme color is 0
        // (Color.Unspecified) and Compose Text paints with setColor(0).
        0x0106_005e => 0xffeaddff, // system_primary_container_light
        0x0106_005f => 0xff21005d, // system_on_primary_container_light
        0x0106_0060 => 0xff6750a4, // system_primary_light
        0x0106_0061 => 0xffffffff, // system_on_primary_light
        0x0106_0062 => 0xffe8def8, // system_secondary_container_light
        0x0106_0063 => 0xff1d192b, // system_on_secondary_container_light
        0x0106_0064 => 0xff625b71, // system_secondary_light
        0x0106_0065 => 0xffffffff, // system_on_secondary_light
        0x0106_0066 => 0xffeaddff, // system_tertiary_container_light
        0x0106_0067 => 0xff21005d, // system_on_tertiary_container_light
        0x0106_0068 => 0xff7d5260, // system_tertiary_light
        0x0106_0069 => 0xffffffff, // system_on_tertiary_light
        0x0106_006a => 0xfffffbfe, // system_background_light
        0x0106_006b => 0xff1c1b1f, // system_on_background_light
        0x0106_006c => 0xfffffbfe, // system_surface_light
        0x0106_006d => 0xff1c1b1f, // system_on_surface_light
        0x0106_006e => 0xff79747e, // system_surface_variant_light
        0x0106_006f => 0xff49454f, // system_on_surface_variant_light
        0x0106_0070 => 0xff79747e, // system_outline_light
        0x0106_0071 => 0xffc4c7c5, // system_outline_variant_light
        0x0106_0072 => 0xffe6e0e9, // system_surface_container_light
        0x0106_0073 => 0xfff7f2fa, // system_surface_container_high_light
        0x0106_0074 => 0xffece6f0, // system_surface_container_highest_light
        0x0106_0075 => 0xffe7e0ec, // system_surface_variant_light (alt)
        0x0106_0076 => 0xff49454f, // system_on_surface_variant_light (alt)
        // dark palette
        0x0106_0086 => 0xffd0bcff, // system_primary_dark
        0x0106_0087 => 0xff381e72, // system_on_primary_dark
        0x0106_0088 => 0xff4f378b, // system_primary_container_dark
        0x0106_0089 => 0xffeaddff, // system_on_primary_container_dark
        0x0106_008a => 0xffccc2dc, // system_secondary_dark
        0x0106_008b => 0xff332d41, // system_on_secondary_dark
        0x0106_008c => 0xff4a4458, // system_secondary_container_dark
        0x0106_008d => 0xffe8def8, // system_on_secondary_container_dark
        0x0106_008e => 0xffefb8c8, // system_tertiary_dark
        0x0106_008f => 0xff492532, // system_on_tertiary_dark
        0x0106_0090 => 0xff633b48, // system_tertiary_container_dark
        0x0106_0091 => 0xffffd8e4, // system_on_tertiary_container_dark
        0x0106_0092 => 0xff1c1b1f, // system_background_dark
        0x0106_0093 => 0xffe6e1e5, // system_on_background_dark
        0x0106_0094 => 0xff1c1b1f, // system_surface_dark
        0x0106_0095 => 0xffe6e1e5, // system_on_surface_dark
        0x0106_0096 => 0xff49454f, // system_surface_variant_dark
        0x0106_0097 => 0xffcac4d0, // system_on_surface_variant_dark
        0x0106_0098 => 0xff938f99, // system_outline_dark
        0x0106_0099 => 0xff49454f, // system_outline_variant_dark
        _ => return None,
    })
}
fn native_res_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    if let Some((t, _, _)) = vm.host.res_value(id) { if t != 0 { return Ok(Val::Int(t as i32)); } }
    if framework_color(id).is_some() { return Ok(Val::Int(0x1d)); }
    Ok(Val::Int(0))
}
fn native_res_data(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    if let Some((t, d, _)) = vm.host.res_value(id) { if t != 0 { return Ok(Val::Int(d as i32)); } }
    if let Some(c) = framework_color(id) { return Ok(Val::Int(c as i32)); }
    Ok(Val::Int(0))
}
fn native_res_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let sv = vm.host.res_value(id).map(|(_, _, s)| s).unwrap_or_default();
    let r = vm.alloc_string(&sv);
    Ok(Val::Ref(r))
}
fn native_res_raw_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let idx = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let sv = vm.host.res_raw_string(idx).unwrap_or_default();
    let r = vm.alloc_string(&sv);
    Ok(Val::Ref(r))
}
fn native_res_resolve(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 3, Val::Ref(0))?;
    let (ty, data, string) = match vm.host.res_value(id) {
        Some((t, d, s)) => (t as i32, d as i32, s),
        None => (0i32, 0i32, String::new()),
    };
    let sr = if string.is_empty() && ty != 3 { 0 } else { vm.alloc_string(&string) };
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        v[0] = Val::Int(ty); v[1] = Val::Int(data); v[2] = if sr != 0 { Val::Ref(sr) } else { Val::Ref(0) };
    }
    Ok(Val::Ref(arr))
}
fn native_res_bag_parent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    Ok(Val::Int(vm.host.res_bag(id).map(|(p, _)| p as i32).unwrap_or(0)))
}
fn native_res_bag_items(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let items = vm.host.res_bag(id).map(|(_, it)| it).unwrap_or_default();
    let arr = vm.alloc_array("[I", items.len() * 3, Val::Int(0))?;
    if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
        for (i, (a, t, d)) in items.iter().enumerate() {
            v[i * 3] = Val::Int(*a as i32);
            v[i * 3 + 1] = Val::Int(*t as i32);
            v[i * 3 + 2] = Val::Int(*d as i32);
        }
    }
    Ok(Val::Ref(arr))
}
fn native_res_type_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let t = vm.host.res_info(id).map(|(t, _)| t).unwrap_or_default();
    let r = vm.alloc_string(&t); Ok(Val::Ref(r))
}
fn native_res_entry_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let t = vm.host.res_info(id).map(|(_, e)| e).unwrap_or_default();
    let r = vm.alloc_string(&t); Ok(Val::Ref(r))
}
fn native_res_find_identifier(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // instance native on Resources: args[0] = receiver, args[1] = type (defType),
    // args[2] = name.
    let def_type = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let name = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let mut typ = String::new();
    let mut entry = String::new();
    // Strip an optional "package:" prefix (name returned by getResourceName).
    let name = match name.find(':') { Some(i) => String::from(&name[i + 1..]), None => name };
    if let Some(slash) = name.find('/') {
        typ = String::from(&name[..slash]);
        entry = String::from(&name[slash + 1..]);
    } else if def_type.is_empty() {
        // No type specified: Resources.getIdentifier(name, null, null) must
        // search every resource type (e.g. styles like "Theme.MaterialFiles").
        entry = name.clone();
        for t in ["style", "string", "color", "dimen", "id", "layout", "drawable", "array",
                  "attr", "bool", "integer", "plurals", "mipmap", "anim", "animator",
                  "xml", "menu", "raw", "fraction", "font", "interpolator", "transition",
                  "navigation", "colorstate", "tooltip"] {
            if let Some(id) = vm.host.res_find(t, &entry) { return Ok(Val::Int(id as i32)); }
        }
        return Ok(Val::Int(0));
    } else {
        typ = def_type;
        entry = name.clone();
    }
    let id = vm.host.res_find(&typ, &entry).unwrap_or(0);
    Ok(Val::Int(id as i32))
}
fn native_do_privileged(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let action = args.get(0).copied().unwrap_or(Val::Ref(0));
    if action.as_ref() == 0 { return Ok(Val::Ref(0)); }
    vm.invoke_virtual(action.as_ref(), "run()Ljava/lang/Object;", &[])
}
fn native_get_security_manager(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_system_getenv(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
/// MediaExtractor sample tables: nativeSamplePts(path) -> LongArray, nativeSampleKeys -> IntArray
/// (bit0 keyframe), nativeSamplePayloads(path) -> byte[][] (payload per sample).
fn extract_path(vm: &mut Vm, args: &[Val]) -> Option<Vec<(i64, bool, Vec<u8>)>> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    vm.host.media_extract_samples(&path)
}
fn native_extract_pts(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = extract_path(vm, args);
    let n = list.as_ref().map(|l| l.len()).unwrap_or(0);
    let arr = vm.alloc_array("[J", n, Val::Long(0))?;
    if let (Some(l), crate::vm::ObjData::Array(ref mut a)) = (list, &mut vm.obj_mut(arr)?.data) {
        for (i, (pts, _, _)) in l.iter().enumerate() { a[i] = Val::Long(*pts); }
    }
    Ok(Val::Ref(arr))
}
fn native_extract_keys(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = extract_path(vm, args);
    let n = list.as_ref().map(|l| l.len()).unwrap_or(0);
    let arr = vm.alloc_array("[I", n, Val::Int(0))?;
    if let (Some(l), crate::vm::ObjData::Array(ref mut a)) = (list, &mut vm.obj_mut(arr)?.data) {
        for (i, (_, key, _)) in l.iter().enumerate() { a[i] = Val::Int(if *key { 1 } else { 0 }); }
    }
    Ok(Val::Ref(arr))
}
fn native_extract_payloads(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = extract_path(vm, args);
    let n = list.as_ref().map(|l| l.len()).unwrap_or(0);
    let out = vm.alloc_array("[[B", n, Val::Ref(0))?;
    if let Some(l) = list {
        for (i, (_, _, payload)) in l.iter().enumerate() {
            let parr = vm.alloc_array("[B", payload.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(parr)?.data {
                for (j, b) in payload.iter().enumerate() { a[j] = Val::Int(*b as i8 as i32); }
            }
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = Val::Ref(parr); }
        }
    }
    Ok(Val::Ref(out))
}
fn native_binder_transact_batch(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // static native: args[0]=service, args[1]=int[] codes, args[2]=byte[][] datas -> byte[][] replies
    let svc = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let service = vm.str_of(svc).map(String::from).unwrap_or_default();
    let codes_ref = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let datas_ref = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let mut codes: Vec<i32> = Vec::new();
    if let Ok(o) = vm.obj(codes_ref) { if let crate::vm::ObjData::Array(ref a) = o.data { for v in a.iter() { codes.push(v.as_int()); } } }
    let mut datas: Vec<Vec<u8>> = Vec::new();
    if let Ok(o) = vm.obj(datas_ref) { if let crate::vm::ObjData::Array(ref a) = o.data {
        for v in a.iter() { let r = v.as_ref(); let mut b = Vec::new(); if let Ok(oo) = vm.obj(r) { if let crate::vm::ObjData::Array(ref aa) = oo.data { for x in aa.iter() { b.push((x.as_int() & 0xff) as u8); } } } datas.push(b); }
    } }
    vm.debug_log(&alloc::format!("[binder] batch svc={} codes={:?} datas={}", service, codes, datas.len()));
    match vm.host.binder_transact_batch(&service, &codes, &datas) {
        Some(list) => {
            let out = vm.alloc_array("[[B", list.len(), Val::Ref(0))?;
            for (i, item) in list.iter().enumerate() {
                if let Some(reply) = item {
                    let arr = vm.alloc_array("[B", reply.len(), Val::Int(0))?;
                    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (j, b) in reply.iter().enumerate() { a[j] = Val::Int(*b as i8 as i32); } }
                    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = Val::Ref(arr); }
                }
            }
            Ok(Val::Ref(out))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_binder_transact(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // static native: args[0]=service, args[1]=code, args[2]=byte[] -> byte[] (or null)
    let svc = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let service = vm.str_of(svc).map(String::from).unwrap_or_default();
    let code = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let arr_ref = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let mut data: Vec<u8> = Vec::new();
    if let Ok(o) = vm.obj(arr_ref) {
        if let crate::vm::ObjData::Array(ref a) = o.data {
            for v in a.iter() { data.push((v.as_int() & 0xff) as u8); }
        }
    }
    match vm.host.binder_transact(&service, code, &data) {
        Some(reply) => {
            let arr = vm.alloc_array("[B", reply.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
                for (i, b) in reply.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); }
            }
            Ok(Val::Ref(arr))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_media_decode_video_frames(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    match vm.host.media_decode_video_frames(&path) {
        Some((_w, _h, frames)) => {
            let out = vm.alloc_array("[[B", frames.len(), Val::Ref(0))?;
            for (i, rgba) in frames.iter().enumerate() {
                let arr = vm.alloc_array("[B", rgba.len(), Val::Int(0))?;
                if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
                    for (j, b) in rgba.iter().enumerate() { a[j] = Val::Int(*b as i8 as i32); }
                }
                if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = Val::Ref(arr); }
            }
            Ok(Val::Ref(out))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_media_decode_video(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    match vm.host.media_decode_video(&path) {
        Some((_w, _h, rgba)) => {
            let arr = vm.alloc_array("[B", rgba.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
                for (i, b) in rgba.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); }
            }
            Ok(Val::Ref(arr))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_media_decode_video_w(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    Ok(Val::Int(vm.host.media_decode_video(&path).map(|(w, _, _)| w as i32).unwrap_or(0)))
}
fn native_media_decode_video_h(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    Ok(Val::Int(vm.host.media_decode_video(&path).map(|(_, h, _)| h as i32).unwrap_or(0)))
}
fn native_media_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    match vm.host.media_decode_audio(&path) {
        Some((_rate, _ch, pcm)) => {
            let arr = vm.alloc_array("[B", pcm.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
                for (i, b) in pcm.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); }
            }
            Ok(Val::Ref(arr))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_media_decode_rate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    Ok(Val::Int(vm.host.media_decode_audio(&path).map(|(rate, _, _)| rate).unwrap_or(0)))
}
fn native_media_decode_channels(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let path = vm.str_of(r).map(String::from).unwrap_or_default();
    let path = String::from(path.trim_start_matches("file://"));
    Ok(Val::Int(vm.host.media_decode_audio(&path).map(|(_, ch, _)| ch).unwrap_or(0)))
}
fn native_system_load_library(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let name = vm.str_of(r).map(String::from).unwrap_or_default();
    let ok = if !name.is_empty() { crate::jni::load_library(vm, &name) } else { false };
    vm.debug_log(&alloc::format!("[vm] System.loadLibrary({:?}) -> {}", name, ok));
    Ok(Val::Int(0))
}
fn sys_prop_lookup(vm: &Vm, key: &str) -> Option<&'static str> {
    match key {
        "os.name" => Some("Linux"), "os.arch" => Some("aarch64"), "file.separator" => Some("/"), "path.separator" => Some(":"),
        "line.separator" => Some("\n"), "java.vm.version" => Some("2.1.0"), "java.version" => Some("17"), "user.dir" => Some("/"),
        "java.io.tmpdir" => Some("/tmp"), "user.home" => Some("/"), "user.name" => Some("u0_a0"),
        "java.vendor" => Some("The Android Project"), "java.vm.name" => Some("Dalvik"), "java.vm.vendor" => Some("The Android Project"),
        "java.specification.version" => Some("17"), "java.class.version" => Some("61.0"),
        "os.version" => Some("6.6.0"), "java.runtime.version" => Some("17.0.0"), "java.specification.name" => Some("Java Platform API Specification"),
        "java.ext.dirs" => Some(""), "java.class.path" => Some("."), "java.library.path" => Some("/vendor/lib:/system/lib"),
        _ => None,
    }
}
fn native_system_get_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let key = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if let Some(v) = vm.sys_props.get(&key).cloned() {
        let r = vm.alloc_string(&v); return Ok(Val::Ref(r));
    }
    // Unknown properties return null, as on Android/ART (not an empty string).
    match sys_prop_lookup(vm, &key) { Some(s) => { let r = vm.alloc_string(s); Ok(Val::Ref(r)) }, None => Ok(Val::Ref(0)) }
}
fn native_system_set_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let key = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let val = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let old = vm.sys_props.get(&key).cloned().or_else(|| sys_prop_lookup(vm, &key).map(String::from));
    vm.sys_props.insert(key, val);
    match old { Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }, None => Ok(Val::Ref(0)) }
}
fn native_props_get_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let v = vm.invoke_virtual(r, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if v.as_ref() == 0 { return Ok(Val::Ref(0)); }
    if vm.obj(v.as_ref()).map(|o| o.class == "Ljava/lang/String;").unwrap_or(false) { Ok(v) }
    else { let s = vm.str_of(v.as_ref()).map(String::from).unwrap_or_default(); let rs = vm.alloc_string(&s); Ok(Val::Ref(rs)) }
}
fn native_props_get_property_def(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_props_get_property(vm, args)?;
    if v.as_ref() == 0 { Ok(args.get(2).copied().unwrap_or(Val::Ref(0))) } else { Ok(v) }
}
fn native_props_set_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let v = args.get(2).copied().unwrap_or(Val::Ref(0));
    vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, v])
}
fn native_props_string_names(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let set = vm.alloc_obj("Ljava/util/HashSet;")?;
    vm.invoke_virtual(set, "<init>()V", &[])?;
    let ks = vm.invoke_virtual(r, "keySet()Ljava/util/Set;", &[])?;
    if ks.as_ref() != 0 {
        let it = vm.invoke_virtual(ks.as_ref(), "iterator()Ljava/util/Iterator;", &[])?;
        loop {
            let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[])?.as_int();
            if has == 0 { break; }
            let k = vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[])?;
            if k.as_ref() != 0 && vm.obj(k.as_ref()).map(|o| o.class == "Ljava/lang/String;").unwrap_or(false) {
                vm.invoke_virtual(set, "add(Ljava/lang/Object;)Z", &[k])?;
            }
        }
    }
    Ok(Val::Ref(set))
}
fn native_props_property_names(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let set = native_props_string_names(vm, args)?;
    let it = vm.invoke_virtual(set.as_ref(), "iterator()Ljava/util/Iterator;", &[])?;
    let en = vm.alloc_obj("Ljava/util/Collections$3;")?;
    let _ = vm.set_instance_field(en, "it", it);
    Ok(Val::Ref(en))
}
fn native_props_load(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let stream = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if stream == 0 { return Ok(Val::Int(0)); }
    // Read via a ByteArrayOutputStream if available, else simple read loop.
    let mut data: Vec<u8> = Vec::new();
    let tmp = vm.alloc_array("[B", 4096, Val::Int(0))?;
    loop {
        let n = match vm.invoke_virtual(stream, "read([BII)I", &[Val::Ref(tmp), Val::Int(0), Val::Int(4096)]) {
            Ok(v) => v.as_int(),
            Err(_) => break,
        };
        if n <= 0 { break; }
        if let crate::vm::ObjData::Array(ref a) = vm.obj(tmp)?.data {
            for i in 0..(n as usize).min(a.len()) { data.push((a[i].as_int() & 0xff) as u8); }
        }
    }
    let text = String::from_utf8_lossy(&data).replace("\r\n", "\n");
    let mut cont = String::new();
    for raw in text.split('\n') {
        let line = if cont.is_empty() { String::from(raw) } else { alloc::format!("{}{}", cont, raw.trim_start()) };
        cont.clear();
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('!') { continue; }
        // Handle trailing backslash continuation.
        let mut body = line.clone();
        while body.ends_with('\\') { cont = String::from(&body[..body.len()-1]); break; }
        if !cont.is_empty() { continue; }
        // Split key=value or key:value, respecting escapes.
        let bytes: Vec<char> = body.chars().collect();
        let mut i = 0usize;
        while i < bytes.len() && bytes[i].is_whitespace() { i += 1; }
        let mut key = String::new();
        while i < bytes.len() {
            let c = bytes[i];
            if c == '\\' && i + 1 < bytes.len() { key.push(bytes[i+1]); i += 2; continue; }
            if c == '=' || c == ':' || c.is_whitespace() { break; }
            key.push(c); i += 1;
        }
        while i < bytes.len() && bytes[i].is_whitespace() { i += 1; }
        if i < bytes.len() && (bytes[i] == '=' || bytes[i] == ':') { i += 1; }
        while i < bytes.len() && bytes[i].is_whitespace() { i += 1; }
        let mut val = String::new();
        while i < bytes.len() {
            let c = bytes[i];
            if c == '\\' && i + 1 < bytes.len() {
                let n = bytes[i+1];
                val.push(match n { 'n' => '\n', 'r' => '\r', 't' => '\t', 'f' => '\u{000c}', _ => n });
                i += 2; continue;
            }
            val.push(c); i += 1;
        }
        let ks = vm.alloc_string(&key);
        let vs = vm.alloc_string(&val);
        vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks), Val::Ref(vs)])?;
    }
    Ok(Val::Int(0))
}
fn native_system_get_properties(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/Properties;")?;
    vm.invoke_virtual(r, "<init>()V", &[])?;
    let keys = ["os.name", "os.arch", "java.io.tmpdir", "user.home", "user.dir", "line.separator", "file.separator", "path.separator", "java.version", "java.vm.version"];
    for k in keys.iter() {
        if let Some(v) = sys_prop_lookup(vm, k) {
            let ks = vm.alloc_string(k);
            let vs = vm.alloc_string(v);
            let _ = vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks), Val::Ref(vs)]);
        }
    }
    for (k, v) in vm.sys_props.clone() {
        let ks = vm.alloc_string(&k);
        let vs = vm.alloc_string(&v);
        let _ = vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks), Val::Ref(vs)]);
    }
    Ok(Val::Ref(r))
}
fn native_system_get_property_default(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let def = args.get(1).copied().unwrap_or(Val::Ref(0));
    let v = native_system_get_property(vm, args)?;
    if v.as_ref() == 0 { Ok(def) } else { Ok(v) }
}
fn native_line_separator(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string("\n"); Ok(Val::Ref(r)) }
fn native_get_application_class(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.application_class.clone();
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}
fn native_parse_plain_xml(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let raw = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = crate::xmltext::parse_plain_xml(&raw);
    let r = vm.alloc_string(&out);
    Ok(Val::Ref(r))
}
fn native_parse_dom(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let raw = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = crate::xmltext::parse_dom(&raw);
    let r = vm.alloc_string(&out);
    Ok(Val::Ref(r))
}
fn native_res_inflate_xml(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    match vm.host.res_layout(id) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_res_get_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    match vm.host.res_file(id) {
        Some(bytes) => {
            let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
                for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); }
            }
            Ok(Val::Ref(arr))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_layout_inflate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // instance method on LayoutInflater: args[0] = this, args[1] = resId
    let id = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    match vm.host.res_layout(id) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_asset_open(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match vm.host.asset_open(&name) {
        Some(bytes) => {
            let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
                for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); }
            }
            Ok(Val::Ref(arr))
        }
        None => Ok(Val::Ref(0)),
    }
}
fn native_asset_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let path = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let items = vm.host.asset_list(&path);
    let arr = vm.alloc_array("[Ljava/lang/String;", items.len(), Val::Ref(0))?;
    for (i, it) in items.iter().enumerate() {
        let sr = vm.alloc_string(it);
        if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn native_res_theme_id(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let id = vm.theme_res_id;
    Ok(Val::Int(if id != 0 { id as i32 } else { vm.host.theme_res_id() as i32 }))
}
fn native_uptime_ms(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.host.now_ms()))
}
fn native_elapsed_realtime_nanos(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.host.now_ms().saturating_mul(1_000_000)))
}
fn native_pump_platform_looper(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(vm.host.pump_platform_looper()))
}
fn native_pump_background_tasks(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let max = args.get(0).map(|v| v.as_int()).unwrap_or(8).clamp(0, 64) as usize;
    let n = vm.pump_background_tasks(max);
    Ok(Val::Int(n as i32))
}
fn native_fire_next_timer_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if vm.fire_next_timer_now() { 1 } else { 0 }))
}
fn native_next_timer_ms(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(vm.next_timer_ms()))
}
fn native_has_pending_taps(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if vm.has_pending_taps() { 1 } else { 0 }))
}
fn native_take_tap(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance method: args[0] is the receiver, args[1] is the frame number.
    let frame = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    if let Some(pos) = vm.pending_taps.iter().position(|(f, _, _)| *f <= frame) {
        let (_, x, y) = vm.pending_taps.remove(pos);
        let s = alloc::format!("{},{}", x, y);
        let r = vm.alloc_string(&s);
        return Ok(Val::Ref(r));
    }
    Ok(Val::Ref(0))
}
fn native_has_pending_texts(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if vm.has_pending_texts() { 1 } else { 0 }))
}
fn native_take_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance method: args[0] receiver, args[1] frame number.
    let frame = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    if let Some(pos) = vm.pending_texts.iter().position(|(f, _, _)| *f <= frame) {
        let (_, id, text) = vm.pending_texts.remove(pos);
        let s = alloc::format!("{},{}", id, text);
        let r = vm.alloc_string(&s);
        return Ok(Val::Ref(r));
    }
    Ok(Val::Ref(0))
}
fn native_schedule_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args[0] receiver, args[1] frame, args[2] view id, args[3] text
    let frame = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    let id = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let text = args.get(3).and_then(|v| vm.str_of(v.as_ref())).map(String::from).unwrap_or_default();
    vm.pending_texts.push((frame, id, text));
    Ok(Val::Int(0))
}
fn native_has_pending_backs(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if vm.has_pending_backs() { 1 } else { 0 }))
}
fn native_take_back(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let frame = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as u32;
    if let Some(pos) = vm.pending_backs.iter().position(|f| *f <= frame) {
        vm.pending_backs.remove(pos);
        return Ok(Val::Int(1));
    }
    Ok(Val::Int(0))
}
fn native_sleep_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ms = args.get(1).map(|v| v.as_long()).unwrap_or(0).max(0);
    vm.host.sleep_ms(ms);
    Ok(Val::Int(0))
}
fn native_pm_package_name(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.package_name.clone();
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}
fn fmt_desc_array(vm: &mut Vm, desc: &str, items: &[String]) -> Result<Val, VmError> {
    let arr = vm.alloc_array(desc, items.len(), Val::Ref(0))?;
    for (i, it) in items.iter().enumerate() {
        let sr = vm.alloc_string(it);
        if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn native_new_linked_blocking_queue(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/concurrent/LinkedBlockingQueue;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    Ok(Val::Ref(r))
}
fn native_pm_providers(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let ps = vm.providers.clone();
    fmt_desc_array(vm, "[Ljava/lang/String;", &ps)
}
fn native_pm_activity_meta(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance method: args[0] is the PackageManager receiver, the class name
    // is the last argument.
    let cls = vm.str_of(args.last().map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for (act, key, val) in vm.activity_meta.iter() {
        let matches = act == &cls
            || (!cls.contains('.') && act.ends_with(&alloc::format!(".{}", cls)))
            || (cls.starts_with('.') && act.ends_with(cls.as_str()));
        if matches { out.push(alloc::format!("{}={}", key, val)); }
    }
    fmt_desc_array(vm, "[Ljava/lang/String;", &out)
}
fn native_pm_installed_apps(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let apps = vm.installed_apps.clone();
    fmt_desc_array(vm, "[Ljava/lang/String;", &apps)
}
fn native_looper_main_thread(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    if let Some(t) = vm.main_thread { if t != 0 { return Ok(Val::Ref(t)); } }
    let r = vm.alloc_obj("Ljava/lang/Thread;")?;
    let n = vm.alloc_string("main");
    vm.set_instance_field(r, "name", Val::Ref(n))?;
    vm.set_instance_field(r, "tid", Val::Int(1))?;
    vm.main_thread = Some(r);
    Ok(Val::Ref(r))
}
fn native_looper_enter_main_thread(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let prev = vm.current_thread;
    if let Some(t) = vm.main_thread {
        if t != 0 { vm.current_thread = Some(t); return Ok(Val::Ref(prev.unwrap_or(0))); }
    }
    let r = vm.alloc_obj("Ljava/lang/Thread;")?;
    let n = vm.alloc_string("main");
    vm.set_instance_field(r, "name", Val::Ref(n))?;
    vm.set_instance_field(r, "tid", Val::Int(1))?;
    vm.main_thread = Some(r);
    vm.current_thread = Some(r);
    Ok(Val::Ref(prev.unwrap_or(0)))
}
fn native_looper_restore_thread(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let prev = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    vm.current_thread = if prev != 0 { Some(prev) } else { None };
    Ok(Val::Int(0))
}
fn native_check_permission(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pkg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let perm = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    // The current app's runtime-granted permissions plus normal (install-time)
    // permissions are granted; dangerous permissions not requested are denied.
    if pkg != vm.package_name { return Ok(Val::Int(-1)); }
    let normal = perm == "android.permission.INTERNET" || perm == "android.permission.ACCESS_NETWORK_STATE"
        || perm == "android.permission.VIBRATE" || perm == "android.permission.WAKE_LOCK";
    if normal || vm.granted_permissions.iter().any(|p| p == &perm) { return Ok(Val::Int(0)); }
    Ok(Val::Int(-1))
}
fn native_request_permission(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pkg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let perm = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if pkg == vm.package_name && !perm.is_empty() {
        if !vm.granted_permissions.iter().any(|p| p == &perm) { vm.granted_permissions.push(perm); }
        return Ok(Val::Int(1));
    }
    Ok(Val::Int(0))
}
fn native_prefs_load(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pkg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let name = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match vm.host.prefs_load(&pkg, &name) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_prefs_save(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pkg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let name = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let data = vm.str_of(args.get(3).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let ok = vm.host.prefs_save(&pkg, &name, &data);
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_notify(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pkg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let text = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let ok = vm.host.notify_post(&pkg, &text);
    Ok(Val::Int(if ok { 1 } else { 0 }))
}
fn native_start_activity(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // static native in a companion object: args[0] = component, args[1] = intent
    let comp = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let intent = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let res = vm.host.start_app(&comp, &intent);
    match res {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_start_service(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let comp = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let intent = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match vm.host.start_service(&comp, &intent) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_stop_service(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let comp = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match vm.host.stop_service(&comp) {
        Some(s) => { let r = vm.alloc_string(&s); Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
}
fn native_pm_activity_themes(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let ts: Vec<String> = vm.activity_themes.iter().map(|(c, t)| alloc::format!("{}|{}", c, t)).collect();
    fmt_desc_array(vm, "[Ljava/lang/String;", &ts)
}
fn native_pm_activities(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let acts = vm.activities.clone();
    let arr = vm.alloc_array("[Ljava/lang/String;", acts.len(), Val::Ref(0))?;
    for (i, a) in acts.iter().enumerate() {
        let sr = vm.alloc_string(a);
        if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}

/// A host that discards output; useful for parser/VM unit tests.
pub fn null_host() -> crate::vm::NullHost { crate::vm::NullHost }


/// Extra android.view natives used by Compose UI / AppCompat / lifecycle integration.
/// Most are no-ops; geometry/state accessors return stored View fields through the
/// public DEX-level implementation where present in the Kotlin framework; only the
/// methods absent from the Kotlin View are stubbed here.
fn register_extra_view_natives(vm: &mut Vm) {
    let noop = native_noop as NativeFn;
    let _ = noop;
    let view_methods: &[(&str, &str)] = &[
        ("setImportantForAutofill", "(I)V"),
        ("getImportantForAutofill", "()I"),
        ("setAccessibilityFocused", "(Z)V"),
        ("setAccessibilityLiveRegion", "(I)V"),
        ("setAccessibilityPaneTitle", "(Ljava/lang/CharSequence;)V"),
        ("setAccessibilityHeading", "(Z)V"),
        ("setAutoHandwritingEnabled", "(Z)V"),
        ("setHandwritingBoundsOffsets", "(FFFF)V"),
        ("setHandwritingDelegateFlags", "(I)V"),
        ("setImportantForContentCapture", "(I)V"),
        ("setWindowInsetsAnimationCallback", "(Ljava/lang/Object;)V"),
        ("setOnApplyWindowInsetsListener", "(Ljava/lang/Object;)V"),
        ("setOutlineProvider", "(Ljava/lang/Object;)V"),
        ("setRenderEffect", "(Ljava/lang/Object;)V"),
        ("setStateListAnimator", "(Ljava/lang/Object;)V"),
        ("setAnimationMatrix", "(Ljava/lang/Object;)V"),
        ("setForeground", "(Ljava/lang/Object;)V"),
        ("setBackground", "(Ljava/lang/Object;)V"),
        ("setForegroundGravity", "(I)V"),
        ("setForegroundTintList", "(Ljava/lang/Object;)V"),
        ("setBackgroundTintList", "(Ljava/lang/Object;)V"),
        ("setBackgroundTintMode", "(Ljava/lang/Object;)V"),
        ("setTooltipText", "(Ljava/lang/CharSequence;)V"),
        ("setContentDescription", "(Ljava/lang/CharSequence;)V"),
        ("setTextAlignment", "(I)V"),
        ("setTextDirection", "(I)V"),
        ("setLabelFor", "(I)V"),
        ("setNextFocusLeftId", "(I)V"),
        ("setNextFocusRightId", "(I)V"),
        ("setNextFocusUpId", "(I)V"),
        ("setNextFocusDownId", "(I)V"),
        ("setNextFocusForwardId", "(I)V"),
        ("setFocusedByDefault", "(Z)V"),
        ("setDefaultFocusHighlightEnabled", "(Z)V"),
        ("setKeyboardNavigationCluster", "(Z)V"),
        ("setTouchscreenBlocksFocus", "(Z)V"),
        ("setNestedScrollingEnabled", "(Z)V"),
        ("setScrollbarFadingEnabled", "(Z)V"),
        ("setFadingEdgeLength", "(I)V"),
        ("setVerticalFadingEdgeEnabled", "(Z)V"),
        ("setHorizontalFadingEdgeEnabled", "(Z)V"),
        ("setOverScrollMode", "(I)V"),
        ("setVerticalScrollBarEnabled", "(Z)V"),
        ("setHorizontalScrollBarEnabled", "(Z)V"),
        ("setScrollContainer", "(Z)V"),
        ("setHapticFeedbackEnabled", "(Z)V"),
        ("setSoundEffectsEnabled", "(Z)V"),
        ("setClickable", "(Z)V"),
        ("setLongClickable", "(Z)V"),
        ("setContextClickable", "(Z)V"),
        ("setFocusable", "(Z)V"),
        ("setFocusableInTouchMode", "(Z)V"),
        ("setSelected", "(Z)V"),
        ("setEnabled", "(Z)V"),
        ("setActivated", "(Z)V"),
        ("setPressed", "(Z)V"),
        ("setKeepScreenOn", "(Z)V"),
        ("setFilterTouchesWhenObscured", "(Z)V"),
        ("setSaveEnabled", "(Z)V"),
        ("setSaveFromParentEnabled", "(Z)V"),
        ("setDuplicateParentStateEnabled", "(Z)V"),
        ("setDrawingCacheEnabled", "(Z)V"),
        ("setChildrenDrawingOrderEnabled", "(Z)V"),
        ("setClipChildren", "(Z)V"),
        ("setClipToPadding", "(Z)V"),
        ("setWillNotDraw", "(Z)V"),
        ("setOpaque", "(Z)V"),
        ("setCameraDistance", "(F)V"),
        ("setRotation", "(F)V"),
        ("setRotationX", "(F)V"),
        ("setRotationY", "(F)V"),
        ("setScaleX", "(F)V"),
        ("setScaleY", "(F)V"),
        ("setTranslationX", "(F)V"),
        ("setTranslationY", "(F)V"),
        ("setTranslationZ", "(F)V"),
        ("setElevation", "(F)V"),
        ("setPivotX", "(F)V"),
        ("setPivotY", "(F)V"),
        ("setX", "(F)V"),
        ("setY", "(F)V"),
        ("setAlpha", "(F)V"),
        ("setLayerType", "(ILandroid/graphics/Paint;)V"),
        ("setVisibility", "(I)V"),
        ("setMinimumWidth", "(I)V"),
        ("setMinimumHeight", "(I)V"),
        ("setPaddingRelative", "(IIII)V"),
        ("setLayoutDirection", "(I)V"),
        ("setTextCursorDrawable", "(I)V"),
        ("setDrawingCacheQuality", "(I)V"),
        ("setAccessibilityDelegate", "(Landroid/view/View$AccessibilityDelegate;)V"),
        ("setOnClickListener", "(Landroid/view/View$OnClickListener;)V"),
        ("setOnLongClickListener", "(Landroid/view/View$OnLongClickListener;)V"),
        ("setOnKeyListener", "(Landroid/view/View$OnKeyListener;)V"),
        ("setOnTouchListener", "(Landroid/view/View$OnTouchListener;)V"),
        ("setOnDragListener", "(Landroid/view/View$OnDragListener;)V"),
        ("setOnHoverListener", "(Landroid/view/View$OnHoverListener;)V"),
        ("setOnGenericMotionListener", "(Landroid/view/View$OnGenericMotionListener;)V"),
        ("setOnScrollChangeListener", "(Landroid/view/View$OnScrollChangeListener;)V"),
        ("setOnApplyWindowInsetsListener", "(Landroid/view/View$OnApplyWindowInsetsListener;)V"),
        ("setOnFocusChangeListener", "(Landroid/view/View$OnFocusChangeListener;)V"),
        ("setOnCapturedPointerListener", "(Landroid/view/View$OnCapturedPointerListener;)V"),
        ("setOnContextClickListener", "(Landroid/view/View$OnContextClickListener;)V"),
        ("setAutofillHints", "([Ljava/lang/String;)V"),
        ("setAutofillId", "(Landroid/view/autofill/AutofillId;)V"),
        ("setTag", "(ILjava/lang/Object;)V"),
        ("setTag", "(Ljava/lang/Object;)V"),
        ("setRootView", "(Landroid/view/View;)V"),
        ("setWindowInsetsAnimationCallback", "(Landroid/view/WindowInsetsAnimation$Callback;)V"),
        ("setSystemGestureExclusionRects", "(Ljava/util/List;)V"),
        ("setLeftTopRightBottom", "(IIII)V"),
        ("setOutlineAmbientShadowColor", "(I)V"),
        ("setOutlineSpotShadowColor", "(I)V"),
        ("setForceDarkAllowed", "(Z)V"),
        ("setPreferKeepClear", "(Z)V"),
        ("setPreferKeepClearRects", "(Ljava/util/List;)V"),
        ("setAccessibilityDataSensitive", "(I)V"),
        ("setGestureExclusionRects", "(Ljava/util/List;)V"),
        ("setKeyboardNavigationCluster", "(Z)V"),
        ("setFocusedByDefault", "(Z)V"),
        ("setRequiresFadingEdge", "(II)V"),
        ("setScrollCaptureHint", "(I)V"),
        ("setPhysicsViewport", "(Landroid/view/View;)V"),
        ("setFrame", "(IIII)V"),
        ("setDrawingCacheBackgroundColor", "(I)V"),
        ("setBackgroundColor", "(I)V"),
        ("setBackgroundResource", "(I)V"),
        ("setForegroundResource", "(I)V"),
        ("setPadding", "(IIII)V"),
        ("setId", "(I)V"),
    ];
    // Overloads whose signatures differ from the Kotlin framework property setters.
    let view_extra: &[(&str, &str, bool)] = &[
        ("setFocusable", "(I)V", false),
        ("getFocusable", "()I", true),
        ("setFocusableInTouchMode", "(Z)V", false),
        ("isFocusable", "()Z", true),
        ("isFocusableInTouchMode", "()Z", true),
        ("setMeasuredDimension", "(II)V", false),
        ("getMeasuredWidth", "()I", true),
        ("getMeasuredHeight", "()I", true),
        ("getMeasuredWidthAndState", "()I", true),
        ("getMeasuredHeightAndState", "()I", true),
        ("getMeasuredState", "()I", true),
        ("resolveSize", "(II)I", true),
        ("resolveSizeAndState", "(III)I", true),
        ("combineMeasuredStates", "(II)I", true),
        ("getDefaultSize", "(II)I", true),
        ("getBaseline", "()I", true),
        ("setText", "(Ljava/lang/CharSequence;)V", false),
        ("setText", "(I)V", false),
        ("setText", "(Ljava/lang/CharSequence;Landroid/widget/TextView$BufferType;)V", false),
        ("setTextColor", "(I)V", false),
        ("setTextSize", "(I,F)V", false),
        ("setTextSize", "(F)V", false),
        ("setGravity", "(I)V", false),
        ("setSingleLine", "()V", false),
        ("setMaxLines", "(I)V", false),
        ("setLines", "(I)V", false),
        ("setTypeface", "(Landroid/graphics/Typeface;)V", false),
        ("setTypeface", "(Landroid/graphics/Typeface;I)V", false),
        ("setHint", "(Ljava/lang/CharSequence;)V", false),
        ("setHintTextColor", "(I)V", false),
        ("setHint", "(I)V", false),
        ("setTextIsSelectable", "(Z)V", false),
        ("setEditableFactory", "(Landroid/text/Editable$Factory;)V", false),
        ("setInputType", "(I)V", false),
        ("getInputType", "()I", true),
        ("setImeOptions", "(I)V", false),
        ("setRawInputType", "(I)V", false),
        ("setOnEditorActionListener", "(Ljava/lang/Object;)V", false),
        ("setLineSpacing", "(FF)V", false),
        ("setAllCaps", "(Z)V", false),
        ("setIncludeFontPadding", "(Z)V", false),
        ("setEms", "(I)V", false),
        ("setWidth", "(I)V", false),
        ("setHeight", "(I)V", false),
        ("setMinWidth", "(I)V", false),
        ("setMinHeight", "(I)V", false),
        ("setMaxWidth", "(I)V", false),
        ("setMaxHeight", "(I)V", false),
        ("setShadowLayer", "(FFFI)V", false),
        ("setCompoundDrawables", "(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V", false),
        ("setCompoundDrawablesRelative", "(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V", false),
        ("setCompoundDrawablesWithIntrinsicBounds", "(IIII)V", false),
        ("setCompoundDrawablePadding", "(I)V", false),
        ("setMovementMethod", "(Landroid/text/method/MovementMethod;)V", false),
        ("setKeyListener", "(Landroid/text/method/KeyListener;)V", false),
        ("setTransformationMethod", "(Landroid/text/method/TransformationMethod;)V", false),
        ("setFilters", "([Landroid/text/InputFilter;)V", false),
        ("setError", "(Ljava/lang/CharSequence;)V", false),
        ("setEllipsize", "(Landroid/text/TextUtils$TruncateAt;)V", false),
        ("setShowSoftInputOnFocus", "(Z)V", false),
        ("setHorizontallyScrolling", "(Z)V", false),
        ("setFreezesText", "(Z)V", false),
        ("getText", "()Ljava/lang/CharSequence;", true),
        ("getLayout", "()Landroid/text/Layout;", true),
        ("getLineCount", "()I", true),
        ("getLineHeight", "()I", true),
        ("setLineHeight", "(I)V", false),
        ("getCompoundPaddingLeft", "()I", true),
        ("getCompoundPaddingRight", "()I", true),
        ("getCompoundPaddingTop", "()I", true),
        ("getCompoundPaddingBottom", "()I", true),
        ("getTotalPaddingLeft", "()I", true),
        ("getTotalPaddingRight", "()I", true),
        ("getTotalPaddingTop", "()I", true),
        ("getTotalPaddingBottom", "()I", true),
        ("getExtendedPaddingTop", "()I", true),
        ("getExtendedPaddingBottom", "()I", true),
        ("setPaintFlags", "(I)V", false),
        ("bringPointIntoView", "(I)Z", true),
        ("setSelection", "(I)V", false),
        ("setSelection", "(II)V", false),
        ("getSelectionStart", "()I", true),
        ("getSelectionEnd", "()I", true),
        ("setCursorVisible", "(Z)V", false),
        ("onPreDraw", "()Z", true),
        ("getTag", "()Ljava/lang/Object;", true),
        ("getTag", "(I)Ljava/lang/Object;", true),
        ("setTag", "(Ljava/lang/Object;)V", false),
        ("setTag", "(ILjava/lang/Object;)V", false),
        ("getParent", "()Landroid/view/ViewParent;", true),
        ("getId", "()I", true),
        ("getRootView", "()Landroid/view/View;", true),
        ("getWindowToken", "()Landroid/os/IBinder;", true),
        ("getApplicationWindowToken", "()Landroid/os/IBinder;", true),
        ("getViewRootImpl", "()Landroid/view/ViewRootImpl;", true),
        ("getHandler", "()Landroid/os/Handler;", true),
        ("getLooper", "()Landroid/os/Looper;", true),
        ("getDisplay", "()Landroid/view/Display;", true),
        ("getResources", "()Landroid/content/res/Resources;", true),
        ("getContext", "()Landroid/content/Context;", true),
        ("getWidth", "()I", true),
        ("getHeight", "()I", true),
        ("getLeft", "()I", true),
        ("getRight", "()I", true),
        ("getTop", "()I", true),
        ("getBottom", "()I", true),
        ("getPaddingLeft", "()I", true),
        ("getPaddingTop", "()I", true),
        ("getPaddingRight", "()I", true),
        ("getPaddingBottom", "()I", true),
        ("getPaddingStart", "()I", true),
        ("getPaddingEnd", "()I", true),
        ("getAlpha", "()F", true),
        ("getElevation", "()F", true),
        ("getTranslationX", "()F", true),
        ("getTranslationY", "()F", true),
        ("getTranslationZ", "()F", true),
        ("getScaleX", "()F", true),
        ("getScaleY", "()F", true),
        ("getRotation", "()F", true),
        ("getRotationX", "()F", true),
        ("getRotationY", "()F", true),
        ("getPivotX", "()F", true),
        ("getPivotY", "()F", true),
        ("getX", "()F", true),
        ("getY", "()F", true),
        ("isAttachedToWindow", "()Z", true),
        ("isLaidOut", "()Z", true),
        ("isInLayout", "()Z", true),
        ("isShown", "()Z", true),
        ("isEnabled", "()Z", true),
        ("isSelected", "()Z", true),
        ("isFocused", "()Z", true),
        ("isClickable", "()Z", true),
        ("isLongClickable", "()Z", true),
        ("isPressed", "()Z", true),
        ("hasWindowFocus", "()Z", true),
        ("hasFocus", "()Z", true),
        ("hasOverlappingRendering", "()Z", true),
        ("isHardwareAccelerated", "()Z", true),
        ("requestFocus", "()Z", true),
        ("requestFocus", "(I)Z", true),
        ("requestFocusFromTouch", "()Z", true),
        ("requestFocus", "(ILandroid/graphics/Rect;)Z", true),
        ("layout", "(IIII)V", false),
        ("measure", "(II)V", false),
        ("draw", "(Landroid/graphics/Canvas;)V", false),
        ("dispatchDraw", "(Landroid/graphics/Canvas;)V", false),
        ("onDraw", "(Landroid/graphics/Canvas;)V", false),
        ("onMeasure", "(II)V", false),
        ("onLayout", "(ZIIII)V", false),
        ("onAttachedToWindow", "()V", false),
        ("onDetachedFromWindow", "()V", false),
        ("onWindowFocusChanged", "(Z)V", false),
        ("dispatchTouchEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("onTouchEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("dispatchKeyEvent", "(Landroid/view/KeyEvent;)Z", true),
        ("onKeyDown", "(ILandroid/view/KeyEvent;)Z", true),
        ("onKeyUp", "(ILandroid/view/KeyEvent;)Z", true),
        ("dispatchKeyEventPreIme", "(Landroid/view/KeyEvent;)Z", true),
        ("onGenericMotionEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("onHoverEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("onDragEvent", "(Landroid/view/DragEvent;)Z", true),
        ("dispatchHoverEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("dispatchGenericMotionEvent", "(Landroid/view/MotionEvent;)Z", true),
        ("dispatchDragEvent", "(Landroid/view/DragEvent;)Z", true),
        ("computeHorizontalScrollRange", "()I", true),
        ("computeVerticalScrollRange", "()I", true),
        ("computeHorizontalScrollOffset", "()I", true),
        ("computeVerticalScrollOffset", "()I", true),
        ("computeHorizontalScrollExtent", "()I", true),
        ("computeVerticalScrollExtent", "()I", true),
        ("awakenScrollBars", "()Z", true),
        ("awakenScrollBars", "(I)Z", true),
        ("awakenScrollBars", "(IZ)Z", true),
        ("postInvalidate", "()V", false),
        ("postInvalidateOnAnimation", "()V", false),
        ("postOnAnimationDelayed", "(Ljava/lang/Runnable;J)V", false),
        ("invalidate", "(IIII)V", false),
        ("invalidate", "(Landroid/graphics/Rect;)V", false),
        ("invalidateDrawable", "(Landroid/graphics/drawable/Drawable;)V", false),
        ("requestLayout", "()V", false),
        ("forceLayout", "()V", false),
        ("requestFocus", "(I)Z", true),
        ("clearFocus", "()V", false),
        ("setScrollX", "(I)V", false),
        ("setScrollY", "(I)V", false),
        ("scrollTo", "(II)V", false),
        ("scrollBy", "(II)V", false),
        ("getScrollX", "()I", true),
        ("getScrollY", "()I", true),
        ("canScrollHorizontally", "(I)Z", true),
        ("canScrollVertically", "(I)Z", true),
        ("getWindowSystemUiVisibility", "()I", true),
        ("getSystemUiVisibility", "()I", true),
        ("onApplyWindowInsets", "(Landroid/view/WindowInsets;)Landroid/view/WindowInsets;", true),
        ("dispatchApplyWindowInsets", "(Landroid/view/WindowInsets;)Landroid/view/WindowInsets;", true),
        ("fitSystemWindows", "(Landroid/graphics/Rect;)Z", true),
        ("getFitsSystemWindows", "()Z", true),
        ("setFitsSystemWindows", "(Z)V", false),
        ("getLocalVisibleRect", "(Landroid/graphics/Rect;)Z", true),
        ("getHitRect", "(Landroid/graphics/Rect;)V", false),
        ("getLocationInWindow", "([I)V", false),
        ("getLocationOnScreen", "([I)V", false),
        ("getWindowVisibleDisplayFrame", "(Landroid/graphics/Rect;)V", false),
        ("getGlobalVisibleRect", "(Landroid/graphics/Rect;)Z", true),
        ("offsetLeftAndRight", "(I)V", false),
        ("offsetTopAndBottom", "(I)V", false),
        ("setRight", "(I)V", false),
        ("setBottom", "(I)V", false),
        ("setX", "(F)V", false),
        ("setY", "(F)V", false),
        ("setTranslationZ", "(F)V", false),
        ("setZ", "(F)V", false),
        ("getZ", "()F", true),
        ("setOutlineProvider", "(Landroid/view/ViewOutlineProvider;)V", false),
        ("getOutlineProvider", "()Landroid/view/ViewOutlineProvider;", true),
        ("setBackgroundDrawable", "(Landroid/graphics/drawable/Drawable;)V", false),
        ("getBackground", "()Landroid/graphics/drawable/Drawable;", true),
        ("setForeground", "(Landroid/graphics/drawable/Drawable;)V", false),
        ("getForeground", "()Landroid/graphics/drawable/Drawable;", true),
        ("setBackgroundTintList", "(Landroid/content/res/ColorStateList;)V", false),
        ("setBackgroundTintMode", "(Landroid/graphics/PorterDuff$Mode;)V", false),
        ("setForegroundTintList", "(Landroid/content/res/ColorStateList;)V", false),
        ("setForegroundTintMode", "(Landroid/graphics/PorterDuff$Mode;)V", false),
        ("setStateListAnimator", "(Landroid/animation/StateListAnimator;)V", false),
        ("getStateListAnimator", "()Landroid/animation/StateListAnimator;", true),
        ("setPointerIcon", "(Landroid/view/PointerIcon;)V", false),
        ("setTooltipText", "(Ljava/lang/CharSequence;)V", false),
        ("setTooltip", "(Landroid/widget/TooltipCompat;)V", false),
        ("setContentDescription", "(Ljava/lang/CharSequence;)V", false),
        ("setAccessibilityDelegate", "(Landroid/view/View$AccessibilityDelegate;)V", false),
        ("setImportantForAccessibility", "(I)V", false),
        ("getImportantForAccessibility", "()I", true),
        ("setAccessibilityLiveRegion", "(I)V", false),
        ("setAccessibilityPaneTitle", "(Ljava/lang/CharSequence;)V", false),
        ("setAccessibilityHeading", "(Z)V", false),
        ("setAutoHandwritingEnabled", "(Z)V", false),
        ("setHandwritingBoundsOffsets", "(FFFF)V", false),
        ("setHandwritingDelegateFlags", "(I)V", false),
        ("setImportantForContentCapture", "(I)V", false),
        ("setWindowInsetsAnimationCallback", "(Landroid/view/WindowInsetsAnimation$Callback;)V", false),
        ("setOnApplyWindowInsetsListener", "(Landroid/view/View$OnApplyWindowInsetsListener;)V", false),
        ("setRenderEffect", "(Landroid/graphics/RenderEffect;)V", false),
        ("setForceDarkAllowed", "(Z)V", false),
        ("setPreferKeepClear", "(Z)V", false),
        ("setPreferKeepClearRects", "(Ljava/util/List;)V", false),
        ("setAccessibilityDataSensitive", "(I)V", false),
        ("setGestureExclusionRects", "(Ljava/util/List;)V", false),
        ("setSystemGestureExclusionRects", "(Ljava/util/List;)V", false),
        ("setRequiresFadingEdge", "(II)V", false),
        ("setScrollCaptureHint", "(I)V", false),
        ("setPhysicsViewport", "(Landroid/view/View;)V", false),
        ("setFrame", "(IIII)V", false),
        ("setDrawingCacheBackgroundColor", "(I)V", false),
        ("setBackgroundResource", "(I)V", false),
        ("setForegroundResource", "(I)V", false),
        ("setBackground", "(Landroid/graphics/drawable/Drawable;)V", false),
        ("setForegroundGravity", "(I)V", false),
        ("setAnimationMatrix", "(Landroid/graphics/Matrix;)V", false),
        ("getAnimationMatrix", "()Landroid/graphics/Matrix;", true),
        ("setClipBounds", "(Landroid/graphics/Rect;)V", false),
        ("getClipBounds", "()Landroid/graphics/Rect;", true),
        ("setChildrenDrawingOrderEnabled", "(Z)V", false),
        ("setAlwaysDrawnWithCacheEnabled", "(Z)V", false),
        ("setDrawsSystemBarBackgrounds", "(Z)V", false),
        ("onRtlPropertiesChanged", "(I)V", false),
        ("onVisibilityAggregated", "(Z)V", false),
        ("onScreenStateChanged", "(I)V", false),
        ("onWindowSystemUiVisibilityChanged", "(I)V", false),
        ("onWindowVisibilityChanged", "(I)V", false),
        ("onDisplayHint", "(I)V", false),
        ("onStartTemporaryDetach", "()V", false),
        ("onFinishTemporaryDetach", "()V", false),
        ("onConfigurationChanged", "(Landroid/content/res/Configuration;)V", false),
        ("onFocusChanged", "(ZILandroid/graphics/Rect;)V", false),
        ("onScrollChanged", "(IIII)V", false),
        ("onSizeChanged", "(IIII)V", false),
        ("onFinishInflate", "()V", false),
        ("onSaveInstanceState", "()Landroid/os/Parcelable;", true),
        ("onRestoreInstanceState", "(Landroid/os/Parcelable;)V", false),
        ("saveHierarchyState", "(Landroid/util/SparseArray;)V", false),
        ("restoreHierarchyState", "(Landroid/util/SparseArray;)V", false),
        ("dispatchSaveInstanceState", "(Landroid/util/SparseArray;)V", false),
        ("dispatchRestoreInstanceState", "(Landroid/util/SparseArray;)V", false),
        ("getAutofillId", "()Landroid/view/autofill/AutofillId;", true),
        ("getAutofillType", "()I", true),
        ("autofill", "(Landroid/view/autofill/AutofillValue;)V", false),
        ("getAccessibilityNodeProvider", "()Landroid/view/accessibility/AccessibilityNodeProvider;", true),
        ("sendAccessibilityEvent", "(I)V", false),
        ("sendAccessibilityEventUnchecked", "(Landroid/view/accessibility/AccessibilityEvent;)V", false),
        ("performAccessibilityAction", "(ILandroid/os/Bundle;)Z", true),
        ("getBoundsOnScreen", "(Landroid/graphics/Rect;)V", false),
        ("getSourceLayoutResId", "()I", true),
        ("setLabelFor", "(I)V", false),
        ("setNextFocusLeftId", "(I)V", false),
        ("setNextFocusRightId", "(I)V", false),
        ("setNextFocusUpId", "(I)V", false),
        ("setNextFocusDownId", "(I)V", false),
        ("setNextFocusForwardId", "(I)V", false),
        ("setFocusedByDefault", "(Z)V", false),
        ("setKeyboardNavigationCluster", "(Z)V", false),
        ("setTouchscreenBlocksFocus", "(Z)V", false),
        ("setDefaultFocusHighlightEnabled", "(Z)V", false),
        ("setTextAlignment", "(I)V", false),
        ("setTextDirection", "(I)V", false),
        ("setLayoutDirection", "(I)V", false),
        ("setPadding", "(IIII)V", false),
        ("setPaddingRelative", "(IIII)V", false),
        ("setMinimumWidth", "(I)V", false),
        ("setMinimumHeight", "(I)V", false),
        ("setAlpha", "(F)V", false),
        ("setClipToPadding", "(Z)V", false),
        ("setClipChildren", "(Z)V", false),
    ];
    // AutofillManager must be non-null for Compose's AndroidAutofill (it is cast and
    // only used when real autofill sessions are active).
    vm.reg_class("Landroid/view/autofill/AutofillManager;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Landroid/view/autofill/AutofillManager;", "<init>", "()V", ACC_PUBLIC, native_noop);
    let am_methods: &[(&str, &str)] = &[
        ("isEnabled", "()Z"), ("hasEnabledAutofillServices", "()Z"), ("isAutofillSupported", "()Z"),
        ("registerCallback", "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V"),
        ("unregisterCallback", "(Landroid/view/autofill/AutofillManager$AutofillCallback;)V"),
        ("notifyViewEntered", "(Landroid/view/View;)V"), ("notifyViewExited", "(Landroid/view/View;)V"),
        ("notifyViewEntered", "(Landroid/view/View;I)V"), ("notifyViewExited", "(Landroid/view/View;I)V"),
        ("notifyValueChanged", "(Landroid/view/View;)V"), ("notifyValueChanged", "(Landroid/view/View;I)V"),
        ("commit", "()V"), ("cancel", "()V"), ("requestAutofill", "(Landroid/view/View;)V"),
        ("requestAutofill", "(Landroid/view/View;IILandroid/graphics/Rect;)V"),
        ("setUserData", "(Landroid/view/autofill/AutofillId;Landroid/view/autofill/AutofillValue;)V"),
        ("getAutofillId", "(Landroid/view/View;)Landroid/view/autofill/AutofillId;"),
        ("getNextAutofillId", "()Landroid/view/autofill/AutofillId;"),
    ];
    for (name, sig) in am_methods {
        vm.register_native("Landroid/view/autofill/AutofillManager;", name, sig, native_noop);
    }
    // AutofillId is created/used by Compose/View; keep a real object with an id field.
    vm.reg_inst_field("Landroid/view/autofill/AutofillId;", "viewId", "I");
    vm.reg_method("Landroid/view/autofill/AutofillId;", "<init>", "(I)V", ACC_PUBLIC, native_autofill_id_init);
    vm.reg_method("Landroid/view/autofill/AutofillId;", "<init>", "(JI)V", ACC_PUBLIC, native_autofill_id_init);
    vm.reg_method("Landroid/view/autofill/AutofillId;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_object_equals);
    vm.reg_method("Landroid/view/autofill/AutofillId;", "hashCode", "()I", ACC_PUBLIC, native_integer_identity_int);
    for (name, sig, _is_get) in view_extra {
        vm.register_native("Landroid/view/View;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewGroup;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewParent;", name, sig, native_noop);
    }
    for (name, sig) in view_methods {
        vm.register_native("Landroid/view/View;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewGroup;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewParent;", name, sig, native_noop);
    }
    let _ = (native_noop as NativeFn);
}


/// java.lang.reflect Constructor / Method / Field support (generic, descriptor-driven).
fn register_reflection_natives(vm: &mut Vm) {
    // Generic type reflection (java.lang.reflect.Type and implementations
    // backed by DEX dalvik.annotation.Signature attributes).
    vm.reg_class("Ljava/lang/reflect/Type;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/reflect/GenericDeclaration;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/reflect/AnnotatedElement;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/reflect/ParameterizedType;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/Type;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/reflect/ParameterizedType;", "getRawType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/reflect/ParameterizedType;", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/reflect/ParameterizedType;", "getOwnerType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/reflect/GenericArrayType;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/Type;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/reflect/GenericArrayType;", "getGenericComponentType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/reflect/WildcardType;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/Type;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/reflect/WildcardType;", "getUpperBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/reflect/WildcardType;", "getLowerBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/reflect/TypeVariable;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/Type;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/reflect/TypeVariable;", "getName", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/reflect/TypeVariable;", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/lang/reflect/TypeVariable;", "getBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/Class;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/Type;", "Ljava/lang/reflect/GenericDeclaration;", "Ljava/lang/reflect/AnnotatedElement;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Landru/reflect/ParameterizedTypeImpl;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/ParameterizedType;"], ACC_PUBLIC);
    vm.reg_inst_field("Landru/reflect/ParameterizedTypeImpl;", "raw", "Ljava/lang/reflect/Type;");
    vm.reg_inst_field("Landru/reflect/ParameterizedTypeImpl;", "args", "[Ljava/lang/reflect/Type;");
    vm.reg_inst_field("Landru/reflect/ParameterizedTypeImpl;", "text", "Ljava/lang/String;");
    vm.reg_method("Landru/reflect/ParameterizedTypeImpl;", "getRawType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_raw);
    vm.reg_method("Landru/reflect/ParameterizedTypeImpl;", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_args);
    vm.reg_method("Landru/reflect/ParameterizedTypeImpl;", "getOwnerType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, jv_null_ref);
    vm.reg_class("Landru/reflect/GenericArrayTypeImpl;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/GenericArrayType;"], ACC_PUBLIC);
    vm.reg_inst_field("Landru/reflect/GenericArrayTypeImpl;", "component", "Ljava/lang/reflect/Type;");
    vm.reg_inst_field("Landru/reflect/GenericArrayTypeImpl;", "text", "Ljava/lang/String;");
    vm.reg_method("Landru/reflect/GenericArrayTypeImpl;", "getGenericComponentType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_component);
    vm.reg_class("Landru/reflect/WildcardTypeImpl;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/WildcardType;"], ACC_PUBLIC);
    vm.reg_inst_field("Landru/reflect/WildcardTypeImpl;", "upper", "[Ljava/lang/reflect/Type;");
    vm.reg_inst_field("Landru/reflect/WildcardTypeImpl;", "lower", "[Ljava/lang/reflect/Type;");
    vm.reg_inst_field("Landru/reflect/WildcardTypeImpl;", "text", "Ljava/lang/String;");
    vm.reg_method("Landru/reflect/WildcardTypeImpl;", "getUpperBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_upper);
    vm.reg_method("Landru/reflect/WildcardTypeImpl;", "getLowerBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_lower);
    vm.reg_class("Landru/reflect/TypeVariableImpl;", Some("Ljava/lang/Object;"), &["Ljava/lang/reflect/TypeVariable;"], ACC_PUBLIC);
    vm.reg_inst_field("Landru/reflect/TypeVariableImpl;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Landru/reflect/TypeVariableImpl;", "text", "Ljava/lang/String;");
    vm.reg_inst_field("Landru/reflect/TypeVariableImpl;", "decl", "Ljava/lang/reflect/GenericDeclaration;");
    vm.reg_inst_field("Landru/reflect/TypeVariableImpl;", "bounds", "[Ljava/lang/reflect/Type;");
    vm.reg_method("Landru/reflect/TypeVariableImpl;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_gtype_varname);
    vm.reg_method("Landru/reflect/TypeVariableImpl;", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", ACC_PUBLIC, native_gtype_vardecl);
    vm.reg_method("Landru/reflect/TypeVariableImpl;", "getBounds", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_gtype_varbounds);
    vm.reg_method("Ljava/lang/Class;", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", ACC_PUBLIC, native_class_get_type_parameters);
    for c in ["Landru/reflect/ParameterizedTypeImpl;", "Landru/reflect/GenericArrayTypeImpl;", "Landru/reflect/WildcardTypeImpl;", "Landru/reflect/TypeVariableImpl;"] {
        vm.reg_method(c, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(c, "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_gtype_equals);
        vm.reg_method(c, "hashCode", "()I", ACC_PUBLIC, native_gtype_hash);
        vm.reg_method(c, "getTypeName", "()Ljava/lang/String;", ACC_PUBLIC, native_gtype_text);
        vm.reg_method(c, "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_gtype_text);
    }
    vm.reg_method("Ljava/lang/reflect/Field;", "getGenericType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_field_generic_type);
    vm.reg_method("Ljava/lang/reflect/Method;", "getGenericReturnType", "()Ljava/lang/reflect/Type;", ACC_PUBLIC, native_method_generic_return);
    vm.reg_method("Ljava/lang/reflect/Method;", "getGenericParameterTypes", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_method_generic_params);

    // Runtime annotation proxies (java.lang.annotation.Annotation implementations
    // returned by Class/Method/Field.getAnnotation*).
    vm.reg_class("Ljava/lang/reflect/AnnotationInvocationHandler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/reflect/AnnotationInvocationHandler;", "type", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/AnnotationInvocationHandler;", "values", "Ljava/util/Map;");
    vm.reg_method("Ljava/lang/reflect/AnnotationInvocationHandler;", "invoke", "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Class;", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_class_get_annotations);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_class_get_annotations);
    vm.reg_method("Ljava/lang/Class;", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_class_get_annotation);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_class_get_annotation);
    vm.reg_method("Ljava/lang/Class;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_class_is_annotation_present);
    vm.reg_method("Ljava/lang/reflect/Method;", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_method_get_annotations);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_method_get_annotations);
    vm.reg_method("Ljava/lang/reflect/Method;", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_method_get_annotation);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_method_get_annotation);
    vm.reg_method("Ljava/lang/reflect/Method;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_method_is_annotation_present);
    vm.reg_method("Ljava/lang/reflect/Field;", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_field_get_annotations);
    vm.reg_method("Ljava/lang/reflect/Field;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_field_get_annotations);
    vm.reg_method("Ljava/lang/reflect/Field;", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_field_get_annotation);
    vm.reg_method("Ljava/lang/reflect/Field;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_field_get_annotation);
    vm.reg_method("Ljava/lang/reflect/Field;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_field_is_annotation_present);
    // Constructor
    vm.reg_inst_field("Ljava/lang/reflect/Constructor;", "declaringClass", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Constructor;", "proto", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Constructor;", "modifiers", "I");
    vm.reg_method("Ljava/lang/reflect/Constructor;", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_ctor_new_instance);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getDeclaringClass", "()Ljava/lang/Class;", ACC_PUBLIC, native_ctor_declaring_class);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getParameterTypes", "()[Ljava/lang/Class;", ACC_PUBLIC, native_ctor_param_types);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_member_name);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "setAccessible", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "isAccessible", "()Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getModifiers", "()I", ACC_PUBLIC, native_member_get_modifiers);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_empty_annotations);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getExceptionTypes", "()[Ljava/lang/Class;", ACC_PUBLIC, native_empty_classes);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getGenericParameterTypes", "()[Ljava/lang/reflect/Type;", ACC_PUBLIC, native_empty_types);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_empty_annotations);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_ctor_to_string);

    // Method
    vm.reg_inst_field("Ljava/lang/reflect/Method;", "declaringClass", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Method;", "key", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Method;", "modifiers", "I");
    vm.reg_method("Ljava/lang/reflect/Method;", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_method_invoke);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDeclaringClass", "()Ljava/lang/Class;", ACC_PUBLIC, native_method_declaring_class);
    vm.reg_method("Ljava/lang/reflect/Method;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_method_name);
    vm.reg_method("Ljava/lang/reflect/Method;", "getParameterTypes", "()[Ljava/lang/Class;", ACC_PUBLIC, native_method_param_types);
    vm.reg_method("Ljava/lang/reflect/Method;", "getReturnType", "()Ljava/lang/Class;", ACC_PUBLIC, native_method_return_type);
    vm.reg_method("Ljava/lang/reflect/Method;", "setAccessible", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/reflect/Method;", "isAccessible", "()Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/lang/reflect/Method;", "getModifiers", "()I", ACC_PUBLIC, native_member_get_modifiers);
    vm.reg_method("Ljava/lang/reflect/Method;", "getParameterAnnotations", "()[[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, jv_empty_annotations);
    vm.reg_method("Ljava/lang/reflect/Method;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_method_to_string);
    vm.reg_method("Ljava/lang/reflect/Field;", "isSynthetic", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Method;", "isDefault", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Method;", "isBridge", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Method;", "isVarArgs", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Method;", "getExceptionTypes", "()[Ljava/lang/Class;", ACC_PUBLIC, native_empty_classes);
    vm.reg_method("Ljava/lang/reflect/Method;", "isSynthetic", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "isSynthetic", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/reflect/Constructor;", "isVarArgs", "()Z", ACC_PUBLIC, native_zero);

    // java.lang.reflect.Proxy / InvocationHandler
    vm.reg_class("Ljava/lang/reflect/InvocationHandler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/reflect/InvocationHandler;", "invoke", "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/reflect/Proxy;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/reflect/Proxy;", "h", "Ljava/lang/reflect/InvocationHandler;");
    vm.reg_method("Ljava/lang/reflect/Proxy;", "<init>", "(Ljava/lang/reflect/InvocationHandler;)V", ACC_PROTECTED, native_proxy_init);
    vm.reg_method("Ljava/lang/reflect/Proxy;", "getInvocationHandler", "(Ljava/lang/Object;)Ljava/lang/reflect/InvocationHandler;", ACC_PUBLIC | ACC_STATIC, native_proxy_get_handler);
    vm.reg_method("Ljava/lang/reflect/Proxy;", "newProxyInstance", "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_proxy_new_instance);
    vm.reg_method("Ljava/lang/reflect/Proxy;", "isProxyClass", "(Ljava/lang/Class;)Z", ACC_PUBLIC | ACC_STATIC, native_proxy_is_proxy_class);

    // sun.misc.Unsafe (used by kotlinx.coroutines AtomicFU / StateFlowImpl on Android)
    vm.reg_class("Lsun/misc/Unsafe;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_static_field("Lsun/misc/Unsafe;", "theUnsafe", "Lsun/misc/Unsafe;");
    {
        let u = vm.alloc_obj("Lsun/misc/Unsafe;").unwrap_or(0);
        let _ = vm.set_static_field("Lsun/misc/Unsafe;", "theUnsafe", Val::Ref(u));
    }
    vm.reg_method("Lsun/misc/Unsafe;", "getUnsafe", "()Lsun/misc/Unsafe;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let u = vm.get_static_field("Lsun/misc/Unsafe;", "theUnsafe").unwrap_or(Val::Ref(0));
        Ok(u)
    });
    vm.reg_method("Lsun/misc/Unsafe;", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", ACC_PUBLIC, native_unsafe_field_offset);
    vm.reg_method("Lsun/misc/Unsafe;", "arrayBaseOffset", "(Ljava/lang/Class;)I", ACC_PUBLIC, native_zero);
    vm.reg_method("Lsun/misc/Unsafe;", "arrayIndexScale", "(Ljava/lang/Class;)I", ACC_PUBLIC, native_one);
    vm.reg_method("Lsun/misc/Unsafe;", "getObjectVolatile", "(Ljava/lang/Object;J)Ljava/lang/Object;", ACC_PUBLIC, native_unsafe_get_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "putObjectVolatile", "(Ljava/lang/Object;JLjava/lang/Object;)V", ACC_PUBLIC, native_unsafe_put_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "getObject", "(Ljava/lang/Object;J)Ljava/lang/Object;", ACC_PUBLIC, native_unsafe_get_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "putObject", "(Ljava/lang/Object;JLjava/lang/Object;)V", ACC_PUBLIC, native_unsafe_put_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "getIntVolatile", "(Ljava/lang/Object;J)I", ACC_PUBLIC, native_unsafe_get_int);
    vm.reg_method("Lsun/misc/Unsafe;", "putIntVolatile", "(Ljava/lang/Object;JI)V", ACC_PUBLIC, native_unsafe_put_int);
    vm.reg_method("Lsun/misc/Unsafe;", "getInt", "(Ljava/lang/Object;J)I", ACC_PUBLIC, native_unsafe_get_int);
    vm.reg_method("Lsun/misc/Unsafe;", "putInt", "(Ljava/lang/Object;JI)V", ACC_PUBLIC, native_unsafe_put_int);
    vm.reg_method("Lsun/misc/Unsafe;", "getLongVolatile", "(Ljava/lang/Object;J)J", ACC_PUBLIC, native_unsafe_get_long);
    vm.reg_method("Lsun/misc/Unsafe;", "putLongVolatile", "(Ljava/lang/Object;JJ)V", ACC_PUBLIC, native_unsafe_put_long);
    vm.reg_method("Lsun/misc/Unsafe;", "getLong", "(Ljava/lang/Object;J)J", ACC_PUBLIC, native_unsafe_get_long);
    vm.reg_method("Lsun/misc/Unsafe;", "putLong", "(Ljava/lang/Object;JJ)V", ACC_PUBLIC, native_unsafe_put_long);
    vm.reg_method("Lsun/misc/Unsafe;", "compareAndSwapObject", "(Ljava/lang/Object;JLjava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_unsafe_cas_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "compareAndSwapInt", "(Ljava/lang/Object;JII)Z", ACC_PUBLIC, native_unsafe_cas_int);
    vm.reg_method("Lsun/misc/Unsafe;", "compareAndSwapLong", "(Ljava/lang/Object;JJJ)Z", ACC_PUBLIC, native_unsafe_cas_long);
    vm.reg_method("Lsun/misc/Unsafe;", "getAndSetObject", "(Ljava/lang/Object;JLjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_unsafe_get_set_obj);
    vm.reg_method("Lsun/misc/Unsafe;", "getAndAddInt", "(Ljava/lang/Object;JI)I", ACC_PUBLIC, native_unsafe_get_add_int);
    vm.reg_method("Lsun/misc/Unsafe;", "getAndSetInt", "(Ljava/lang/Object;JI)I", ACC_PUBLIC, native_unsafe_get_set_int);
    // Absolute-address variants (used by hidden-API probes / direct memory libs).
    vm.reg_method("Lsun/misc/Unsafe;", "getInt", "(J)I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getLong", "(J)J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getBoolean", "(J)Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getByte", "(J)B", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getShort", "(J)S", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getChar", "(J)C", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getFloat", "(J)F", ACC_PUBLIC, |_vm, _a| Ok(Val::Float(0.0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getDouble", "(J)D", ACC_PUBLIC, |_vm, _a| Ok(Val::Double(0.0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getObject", "(J)Ljava/lang/Object;", ACC_PUBLIC, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "putInt", "(JI)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putLong", "(JJ)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putBoolean", "(JZ)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putByte", "(JB)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putShort", "(JS)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putChar", "(JC)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putFloat", "(JF)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putDouble", "(JD)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putObject", "(JLjava/lang/Object;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "getBoolean", "(Ljava/lang/Object;J)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Lsun/misc/Unsafe;", "getByte", "(Ljava/lang/Object;J)B", ACC_PUBLIC, native_zero);
    vm.reg_method("Lsun/misc/Unsafe;", "getShort", "(Ljava/lang/Object;J)S", ACC_PUBLIC, native_zero);
    vm.reg_method("Lsun/misc/Unsafe;", "getChar", "(Ljava/lang/Object;J)C", ACC_PUBLIC, native_zero);
    vm.reg_method("Lsun/misc/Unsafe;", "getFloat", "(Ljava/lang/Object;J)F", ACC_PUBLIC, |_vm, _a| Ok(Val::Float(0.0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getDouble", "(Ljava/lang/Object;J)D", ACC_PUBLIC, |_vm, _a| Ok(Val::Double(0.0)));
    vm.reg_method("Lsun/misc/Unsafe;", "putBoolean", "(Ljava/lang/Object;JZ)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putByte", "(Ljava/lang/Object;JB)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putShort", "(Ljava/lang/Object;JS)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putChar", "(Ljava/lang/Object;JC)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putFloat", "(Ljava/lang/Object;JF)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "putDouble", "(Ljava/lang/Object;JD)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Lsun/misc/Unsafe;", "getAndAddInt", "(Ljava/lang/Object;JI)I", ACC_PUBLIC, native_unsafe_get_add_int);
    vm.reg_method("Lsun/misc/Unsafe;", "getAndAddLong", "(Ljava/lang/Object;JJ)J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getAndSetLong", "(Ljava/lang/Object;JJ)J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(0)));
    vm.reg_method("Lsun/misc/Unsafe;", "getAndSetObject", "(Ljava/lang/Object;JLjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_unsafe_get_set_obj);

    // Field
    vm.reg_inst_field("Ljava/lang/reflect/Field;", "declaringClass", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Field;", "key", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/reflect/Field;", "modifiers", "I");
    vm.reg_method("Ljava/lang/reflect/Field;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_field_name);
    vm.reg_method("Ljava/lang/reflect/Field;", "getDeclaringClass", "()Ljava/lang/Class;", ACC_PUBLIC, native_field_declaring_class);
    vm.reg_method("Ljava/lang/reflect/Field;", "getType", "()Ljava/lang/Class;", ACC_PUBLIC, native_field_type);
    vm.reg_method("Ljava/lang/reflect/Field;", "setAccessible", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/reflect/Field;", "isAccessible", "()Z", ACC_PUBLIC, native_true);
    vm.reg_method("Ljava/lang/reflect/Field;", "getModifiers", "()I", ACC_PUBLIC, native_member_get_modifiers);

    vm.reg_method("Ljava/lang/reflect/Field;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_field_get);
    vm.reg_method("Ljava/lang/reflect/Field;", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_field_set);
    vm.reg_method("Ljava/lang/reflect/Field;", "getBoolean", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_field_get_z);
    vm.reg_method("Ljava/lang/reflect/Field;", "setBoolean", "(Ljava/lang/Object;Z)V", ACC_PUBLIC, native_field_set_z);
    vm.reg_method("Ljava/lang/reflect/Field;", "getInt", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_field_get_i);
    vm.reg_method("Ljava/lang/reflect/Field;", "setInt", "(Ljava/lang/Object;I)V", ACC_PUBLIC, native_field_set_i);
    vm.reg_method("Ljava/lang/reflect/Field;", "getLong", "(Ljava/lang/Object;)J", ACC_PUBLIC, native_field_get_l);
    vm.reg_method("Ljava/lang/reflect/Field;", "setLong", "(Ljava/lang/Object;J)V", ACC_PUBLIC, native_field_set_l);
    vm.reg_method("Ljava/lang/reflect/Field;", "getFloat", "(Ljava/lang/Object;)F", ACC_PUBLIC, native_field_get_f);
    vm.reg_method("Ljava/lang/reflect/Field;", "setFloat", "(Ljava/lang/Object;F)V", ACC_PUBLIC, native_field_set_f);
    vm.reg_method("Ljava/lang/reflect/Field;", "getDouble", "(Ljava/lang/Object;)D", ACC_PUBLIC, native_field_get_d);
    vm.reg_method("Ljava/lang/reflect/Field;", "setDouble", "(Ljava/lang/Object;D)V", ACC_PUBLIC, native_field_set_d);
    // Method extras
    vm.reg_method("Ljava/lang/reflect/Method;", "getReturnType", "()Ljava/lang/Class;", ACC_PUBLIC, native_method_return_type);
    vm.reg_method("Ljava/lang/reflect/Method;", "getParameterTypes", "()[Ljava/lang/Class;", ACC_PUBLIC, native_method_param_types);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDefaultValue", "()Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
}

fn process_empty_stream(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[B", 0, Val::Int(0))?;
    let s = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
    let _ = vm.invoke_virtual(s, "<init>([B)V", &[Val::Ref(arr)]);
    Ok(Val::Ref(s))
}
fn process_new(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/lang/Process;")?;
    Ok(Val::Ref(o))
}
fn field_read(vm: &mut Vm, args: &[Val]) -> Option<Val> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { vm.get_static_field(&dc, &n).ok() } else { vm.get_instance_field(o, &n).ok() }
}
fn field_write(vm: &mut Vm, args: &[Val], v: Val) {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
}
fn class_array_param_sig(vm: &mut Vm, arr: u32) -> String {
    if arr == 0 { return String::new(); }
    let mut out = String::new();
    let vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    for v in vals {
        if let Some(d) = vm.class_obj_desc(v.as_ref()) { out.push_str(&d); }
    }
    out
}

fn split_proto(proto: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes: Vec<char> = proto.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == 'L' {
            let mut j = i;
            while j < bytes.len() && bytes[j] != ';' { j += 1; }
            if j < bytes.len() { out.push(bytes[i..=j].iter().collect()); i = j + 1; } else { break; }
        } else if c == '[' {
            let mut j = i;
            while j < bytes.len() && bytes[j] == '[' { j += 1; }
            if j < bytes.len() && bytes[j] == 'L' {
                while j < bytes.len() && bytes[j] != ';' { j += 1; }
                if j < bytes.len() { out.push(bytes[i..=j].iter().collect()); i = j + 1; } else { break; }
            } else if j < bytes.len() {
                out.push(bytes[i..=j].iter().collect()); i = j + 1;
            } else { break; }
        } else { out.push(String::from(c)); i += 1; }
    }
    out
}

fn make_method_obj(vm: &mut Vm, declaring: &str, full_key: &str) -> Result<u32, VmError> {
    let r = vm.alloc_obj("Ljava/lang/reflect/Method;")?;
    let ds = vm.alloc_string(declaring);
    let ks = vm.alloc_string(full_key);
    vm.set_instance_field(r, "declaringClass", Val::Ref(ds))?;
    vm.set_instance_field(r, "key", Val::Ref(ks))?;
    Ok(r)
}

fn native_class_get_constructor(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if !desc.is_empty() {
        let _ = vm.ensure_hierarchy(&desc);
        if vm.class_info(&desc).is_none() && vm.native_methods.keys().all(|k| !k.starts_with(&alloc::format!("{}.<init>ÿ", desc))) {
            return Err(vm.make_exception("Ljava/lang/ClassNotFoundException;", &desc));
        }
    }
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let params = class_array_param_sig(vm, arr);
    // Java semantics: getConstructor throws NoSuchMethodException when no
    // matching public constructor exists. Desugaring code (e.g. j$.util
    // DesugarCollections) probes constructors reflectively and expects null /
    // exception on mismatch. Android stub classes keep permissive behaviour.
    let key = alloc::format!("<init>({})V", params);
    let has_ctor = if desc.is_empty() { true } else {
        let mut found = false;
        let mut cur = Some(desc.clone());
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1;
            if depth > 32 { break; }
            if let Some(c) = vm.class_info(&d) {
                if c.methods.contains_key(&key) { found = true; break; }
                cur = c.superclass.clone();
            } else { break; }
        }
        found || desc.starts_with("Landroid/") || vm.class_info(&desc).map(|c| c.auto_stub).unwrap_or(true)
    };
    if !has_ctor {
        return Err(vm.make_exception("Ljava/lang/NoSuchMethodException;", &alloc::format!("{}.{}", desc, key)));
    }
    let r = vm.alloc_obj("Ljava/lang/reflect/Constructor;")?;
    let ds = vm.alloc_string(&desc);
    let ps = vm.alloc_string(&params);
    vm.set_instance_field(r, "declaringClass", Val::Ref(ds))?;
    vm.set_instance_field(r, "proto", Val::Ref(ps))?;
    Ok(Val::Ref(r))
}
fn native_class_get_constructors(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(vm.alloc_array("[Ljava/lang/reflect/Constructor;", 0, Val::Ref(0))?)); }
    let _ = vm.ensure_hierarchy(&desc);
    // Real constructor list from the class's <init> methods (DEX direct methods
    // + native constructors registered on the class). SavedStateViewModelFactory
    // iterates getConstructors() and matches parameter types.
    let mut protos: Vec<String> = Vec::new();
    if let Some(c) = vm.class_info(&desc) {
        for k in c.methods.keys() {
            if let Some(rest) = k.strip_prefix("<init>(") {
                if let Some(end) = rest.find(')') {
                    let proto = String::from(&rest[..end]);
                    if !protos.contains(&proto) { protos.push(proto); }
                }
            }
        }
    }
    let arr = vm.alloc_array("[Ljava/lang/reflect/Constructor;", protos.len(), Val::Ref(0))?;
    for (i, proto) in protos.iter().enumerate() {
        let r = vm.alloc_obj("Ljava/lang/reflect/Constructor;")?;
        let ds = vm.alloc_string(&desc);
        let ps = vm.alloc_string(proto);
        vm.set_instance_field(r, "declaringClass", Val::Ref(ds))?;
        vm.set_instance_field(r, "proto", Val::Ref(ps))?;
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(r); }
    }
    Ok(Val::Ref(arr))
}
fn native_empty_types(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/reflect/Type;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}

// ---- generic type reflection (dalvik.annotation.Signature) ----
#[derive(Clone, Debug)]
enum GType {
    Cls(String),
    Param(String, Vec<GType>),
    Arr(Box<GType>),
    Wildcard(Vec<GType>, Vec<GType>),
    TypeVar(String),
}
struct SigParser<'a> { s: &'a [u8], i: usize }
impl<'a> SigParser<'a> {
    fn peek(&self) -> u8 { *self.s.get(self.i).unwrap_or(&0) }
    fn bump(&mut self) -> u8 { let c = self.peek(); self.i += 1; c }
    fn skip_type_params(&mut self) {
        if self.peek() != b'<' { return; }
        let mut depth = 0i32;
        while self.peek() != 0 {
            let c = self.bump();
            if c == b'<' { depth += 1; }
            else if c == b'>' { depth -= 1; if depth == 0 { break; } }
        }
    }
    fn parse_type(&mut self) -> Option<GType> {
        let mut c = self.peek();
        while c == b'+' || c == b'-' || c == b'*' {
            let k = self.bump();
            if k == b'*' {
                return Some(GType::Wildcard(vec![GType::Cls(String::from("Ljava/lang/Object;"))], Vec::new()));
            }
            let t = self.parse_type()?;
            if k == b'+' { return Some(GType::Wildcard(vec![t], Vec::new())); }
            return Some(GType::Wildcard(Vec::new(), vec![t]));
        }
        c = self.peek();
        match c {
            b'[' => { self.bump(); Some(GType::Arr(Box::new(self.parse_type()?))) }
            b'T' => {
                self.bump();
                let mut n = String::new();
                while self.peek() != b';' && self.peek() != 0 { n.push(self.bump() as char); }
                self.bump();
                Some(GType::TypeVar(n))
            }
            b'L' => {
                self.bump();
                let mut raw = String::from("L");
                while self.peek() != b'<' && self.peek() != b';' && self.peek() != 0 { raw.push(self.bump() as char); }
                raw.push(';');
                if self.peek() == b'<' {
                    self.bump();
                    let mut args = Vec::new();
                    while self.peek() != b'>' && self.peek() != 0 {
                        match self.parse_type() { Some(t) => args.push(t), None => break }
                    }
                    self.bump();
                    Some(GType::Param(raw, args))
                } else {
                    self.bump();
                    Some(GType::Cls(raw))
                }
            }
            _ => { self.bump(); Some(GType::Cls(String::from(c as char))) }
        }
    }
}
fn gtype_name(g: &GType) -> String {
    match g {
        GType::Cls(d) => {
            if d.starts_with('L') && d.ends_with(';') { d[1..d.len() - 1].replace('/', ".") } else { d.clone() }
        }
        GType::Param(raw, args) => {
            let mut s = gtype_name(&GType::Cls(raw.clone()));
            s.push('<');
            for (i, a) in args.iter().enumerate() { if i > 0 { s.push_str(", "); } s.push_str(&gtype_name(a)); }
            s.push('>');
            s
        }
        GType::Arr(c) => { let mut s = gtype_name(c); s.push_str("[]"); s }
        GType::Wildcard(up, lo) => {
            if !lo.is_empty() { let mut s = String::from("? super "); s.push_str(&gtype_name(&lo[0])); s }
            else if up.len() == 1 && gtype_name(&up[0]) == "java.lang.Object" { String::from("?") }
            else if !up.is_empty() { let mut s = String::from("? extends "); s.push_str(&gtype_name(&up[0])); s }
            else { String::from("?") }
        }
        GType::TypeVar(n) => n.clone(),
    }
}
fn sig_annotation(anns: &[crate::dex::Annotation]) -> Option<String> {
    use crate::dex::EncodedValue as EV;
    let a = anns.iter().find(|a| a.type_desc == "Ldalvik/annotation/Signature;")?;
    for (n, v) in a.elements.iter() {
        if n == "value" {
            if let EV::Array(items) = v {
                let mut out = String::new();
                for it in items { if let EV::String(s) = it { out.push_str(s); } }
                if !out.is_empty() { return Some(out); }
            } else if let EV::String(s) = v { return Some(s.clone()); }
        }
    }
    None
}
fn parse_class_sig(sig: &str) -> Vec<GType> {
    let mut p = SigParser { s: sig.as_bytes(), i: 0 };
    p.skip_type_params();
    let mut out = Vec::new();
    while p.peek() != 0 && out.len() < 64 {
        match p.parse_type() { Some(t) => out.push(t), None => break }
    }
    out
}
fn parse_method_sig(sig: &str) -> Option<(Vec<GType>, Option<GType>)> {
    let mut p = SigParser { s: sig.as_bytes(), i: 0 };
    p.skip_type_params();
    if p.peek() != b'(' { return None; }
    p.bump();
    let mut params = Vec::new();
    while p.peek() != b')' && p.peek() != 0 {
        match p.parse_type() { Some(t) => params.push(t), None => break }
    }
    if p.peek() == b')' { p.bump(); }
    let ret = if p.peek() == b'V' { p.bump(); None } else { p.parse_type() };
    Some((params, ret))
}
fn parse_type_params(sig: &str) -> Vec<(String, Vec<GType>)> {
    let mut p = SigParser { s: sig.as_bytes(), i: 0 };
    let mut out = Vec::new();
    if p.peek() != b'<' { return out; }
    p.bump();
    while p.peek() != b'>' && p.peek() != 0 {
        let mut name = String::new();
        while p.peek() != b':' && p.peek() != b'>' && p.peek() != 0 { name.push(p.bump() as char); }
        if name.is_empty() { break; }
        let mut bounds = Vec::new();
        if p.peek() == b':' {
            p.bump();
            if p.peek() != b':' && p.peek() != b'>' && p.peek() != 0 {
                if let Some(t) = p.parse_type() { bounds.push(t); }
            } else {
                bounds.push(GType::Cls(String::from("Ljava/lang/Object;")));
            }
        }
        while p.peek() == b':' {
            p.bump();
            if p.peek() == b':' || p.peek() == b'>' || p.peek() == 0 { break; }
            match p.parse_type() { Some(t) => bounds.push(t), None => break }
        }
        out.push((name, bounds));
    }
    if p.peek() == b'>' { p.bump(); }
    out
}
fn class_type_parameters(vm: &mut Vm, desc: &str) -> Result<Val, VmError> {
    use crate::vm::ObjData;
    let _ = vm.ensure_hierarchy(desc);
    let anns = vm.class_info(desc).map(|c| c.class_annotations.clone()).unwrap_or_default();
    let params = sig_annotation(&anns).map(|sig| parse_type_params(&sig)).unwrap_or_default();
    let arr = vm.alloc_array("[Ljava/lang/reflect/TypeVariable;", params.len(), Val::Ref(0))?;
    let decl = vm.alloc_class_obj(desc)?;
    for (i, (name, bounds)) in params.iter().enumerate() {
        let o = vm.alloc_obj("Landru/reflect/TypeVariableImpl;")?;
        let nr = vm.alloc_string(name);
        vm.set_instance_field(o, "name", Val::Ref(nr))?;
        let t = vm.alloc_string(name);
        vm.set_instance_field(o, "text", Val::Ref(t))?;
        vm.set_instance_field(o, "decl", Val::Ref(decl))?;
        let b = if bounds.is_empty() { vec![GType::Cls(String::from("Ljava/lang/Object;"))] } else { bounds.clone() };
        let barr = vm.alloc_array("[Ljava/lang/reflect/Type;", b.len(), Val::Ref(0))?;
        for (j, bg) in b.iter().enumerate() {
            let v = gtype_to_val_decl(vm, bg, decl)?;
            if let ObjData::Array(ref mut av) = vm.obj_mut(barr)?.data { av[j] = v; }
        }
        vm.set_instance_field(o, "bounds", Val::Ref(barr))?;
        if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = Val::Ref(o); }
    }
    Ok(Val::Ref(arr))
}
fn native_class_get_type_parameters(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() {
        let arr = vm.alloc_array("[Ljava/lang/reflect/TypeVariable;", 0, Val::Ref(0))?;
        return Ok(Val::Ref(arr));
    }
    class_type_parameters(vm, &desc)
}
fn gtype_to_val(vm: &mut Vm, g: &GType) -> Result<Val, VmError> {
    gtype_to_val_decl(vm, g, 0)
}
fn gtype_to_val_decl(vm: &mut Vm, g: &GType, decl: u32) -> Result<Val, VmError> {
    use crate::vm::ObjData;
    let txt = |vm: &mut Vm, s: String| { let r = vm.alloc_string(&s); Val::Ref(r) };
    match g {
        GType::Cls(d) => Ok(Val::Ref(vm.alloc_class_obj(d)?)),
        GType::Param(raw, args) => {
            let o = vm.alloc_obj("Landru/reflect/ParameterizedTypeImpl;")?;
            let rv = vm.alloc_class_obj(raw)?;
            vm.set_instance_field(o, "raw", Val::Ref(rv))?;
            let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", args.len(), Val::Ref(0))?;
            for (i, a) in args.iter().enumerate() {
                let v = gtype_to_val_decl(vm, a, decl)?;
                if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
            }
            vm.set_instance_field(o, "args", Val::Ref(arr))?;
            let t = txt(vm, gtype_name(g));
            vm.set_instance_field(o, "text", t)?;
            Ok(Val::Ref(o))
        }
        GType::Arr(c) => {
            let o = vm.alloc_obj("Landru/reflect/GenericArrayTypeImpl;")?;
            let cv = gtype_to_val_decl(vm, c, decl)?;
            vm.set_instance_field(o, "component", cv)?;
            let t = txt(vm, gtype_name(g));
            vm.set_instance_field(o, "text", t)?;
            Ok(Val::Ref(o))
        }
        GType::Wildcard(up, lo) => {
            let o = vm.alloc_obj("Landru/reflect/WildcardTypeImpl;")?;
            let mk = |vm: &mut Vm, xs: &[GType]| -> Result<Val, VmError> {
                let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", xs.len(), Val::Ref(0))?;
                for (i, a) in xs.iter().enumerate() {
                    let v = gtype_to_val_decl(vm, a, decl)?;
                    if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
                }
                Ok(Val::Ref(arr))
            };
            let uv = mk(vm, up)?; let lv = mk(vm, lo)?;
            vm.set_instance_field(o, "upper", uv)?;
            vm.set_instance_field(o, "lower", lv)?;
            let t = txt(vm, gtype_name(g));
            vm.set_instance_field(o, "text", t)?;
            Ok(Val::Ref(o))
        }
        GType::TypeVar(n) => {
            let o = vm.alloc_obj("Landru/reflect/TypeVariableImpl;")?;
            let nr = vm.alloc_string(n);
            vm.set_instance_field(o, "name", Val::Ref(nr))?;
            let t = txt(vm, n.clone());
            vm.set_instance_field(o, "text", t)?;
            if decl != 0 { vm.set_instance_field(o, "decl", Val::Ref(decl))?; }
            Ok(Val::Ref(o))
        }
    }
}
fn class_sig_types(vm: &mut Vm, desc: &str) -> Option<Vec<GType>> {
    let _ = vm.ensure_hierarchy(desc);
    let anns = vm.class_info(desc)?.class_annotations.clone();
    let sig = sig_annotation(&anns)?;
    let types = parse_class_sig(&sig);
    if types.is_empty() { None } else { Some(types) }
}
fn class_generic_super(vm: &mut Vm, desc: &str) -> Result<Val, VmError> {
    if let Some(types) = class_sig_types(vm, desc) {
        let decl = vm.alloc_class_obj(desc)?;
        return gtype_to_val_decl(vm, &types[0], decl);
    }
    match vm.superclass_of(desc) {
        Some(s) => Ok(Val::Ref(vm.alloc_class_obj(&s)?)),
        None => Ok(Val::Ref(0)),
    }
}
fn class_generic_ifaces(vm: &mut Vm, desc: &str) -> Result<Val, VmError> {
    use crate::vm::ObjData;
    if let Some(types) = class_sig_types(vm, desc) {
        if types.len() > 1 {
            let decl = vm.alloc_class_obj(desc)?;
            let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", types.len() - 1, Val::Ref(0))?;
            for (i, t) in types[1..].iter().enumerate() {
                let v = gtype_to_val_decl(vm, t, decl)?;
                if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
            }
            return Ok(Val::Ref(arr));
        }
    }
    let ifaces = vm.class_info(desc).map(|c| c.interfaces.clone()).unwrap_or_default();
    let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", ifaces.len(), Val::Ref(0))?;
    for (i, d) in ifaces.iter().enumerate() {
        let v = Val::Ref(vm.alloc_class_obj(d)?);
        if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
    }
    Ok(Val::Ref(arr))
}
fn native_class_get_generic_superclass(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    class_generic_super(vm, &desc)
}
fn native_class_get_generic_interfaces(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    class_generic_ifaces(vm, &desc)
}
fn native_field_generic_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (name, _) = field_parts(&key);
    let _ = vm.ensure_hierarchy(&dc);
    let anns = vm.class_info(&dc).and_then(|c| c.field_annotations.get(&name).cloned()).unwrap_or_default();
    if let Some(sig) = sig_annotation(&anns) {
        let mut p = SigParser { s: sig.as_bytes(), i: 0 };
        if let Some(g) = p.parse_type() {
            let decl = vm.alloc_class_obj(&dc).unwrap_or(0);
            return gtype_to_val_decl(vm, &g, decl);
        }
    }
    native_field_type(vm, args)
}
fn method_generic_sig(vm: &mut Vm, r: u32) -> Option<(Vec<GType>, Option<GType>)> {
    let (dc, key) = method_fields(vm, r);
    let _ = vm.ensure_hierarchy(&dc);
    let anns = vm.class_info(&dc).and_then(|c| c.method_annotations.get(&key).cloned()).unwrap_or_default();
    let sig = sig_annotation(&anns)?;
    parse_method_sig(&sig)
}
fn native_method_generic_return(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, _) = method_fields(vm, args[0].as_ref());
    if let Some((_, Some(ret))) = method_generic_sig(vm, args[0].as_ref()) {
        let decl = vm.alloc_class_obj(&dc).unwrap_or(0);
        return gtype_to_val_decl(vm, &ret, decl);
    }
    native_method_return_type(vm, args)
}
fn native_method_generic_params(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    use crate::vm::ObjData;
    let (dc, _) = method_fields(vm, args[0].as_ref());
    if let Some((params, _)) = method_generic_sig(vm, args[0].as_ref()) {
        let decl = vm.alloc_class_obj(&dc).unwrap_or(0);
        let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", params.len(), Val::Ref(0))?;
        for (i, g) in params.iter().enumerate() {
            let v = gtype_to_val_decl(vm, g, decl)?;
            if let ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[i] = v; }
        }
        return Ok(Val::Ref(arr));
    }
    native_method_param_types(vm, args)
}
fn gtype_text(vm: &mut Vm, r: u32) -> String {
    if let Ok(Val::Ref(s)) = vm.get_instance_field(r, "text") {
        if s != 0 { if let Some(t) = vm.str_of(s) { return String::from(t); } }
    }
    // fall back to a Class object descriptor
    if let Some(d) = vm.class_obj_desc(r) { return gtype_name(&GType::Cls(d)); }
    String::new()
}
fn native_gtype_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = gtype_text(vm, args[0].as_ref());
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}
fn native_gtype_raw(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "raw")
}
fn native_gtype_args(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "args")
}
fn native_gtype_component(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "component")
}
fn native_gtype_upper(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "upper")
}
fn native_gtype_lower(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "lower")
}
fn native_gtype_varname(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "name")
}
fn native_gtype_vardecl(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "decl") {
        Ok(v) => Ok(v),
        Err(_) => Ok(Val::Ref(0)),
    }
}
fn native_gtype_varbounds(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    if let Ok(Val::Ref(b)) = vm.get_instance_field(args[0].as_ref(), "bounds") {
        if b != 0 { return Ok(Val::Ref(b)); }
    }
    let arr = vm.alloc_array("[Ljava/lang/reflect/Type;", 1, Val::Ref(0))?;
    let o = vm.alloc_class_obj("Ljava/lang/Object;")?;
    if let crate::vm::ObjData::Array(ref mut av) = vm.obj_mut(arr)?.data { av[0] = Val::Ref(o); }
    Ok(Val::Ref(arr))
}
fn native_gtype_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref();
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if b == 0 { return Ok(Val::Int(0)); }
    let ca = vm.class_of(a).map(String::from).unwrap_or_default();
    let cb = vm.class_of(b).map(String::from).unwrap_or_default();
    if ca == "Landru/reflect/TypeVariableImpl;" && cb == "Landru/reflect/TypeVariableImpl;" {
        let na = vm.get_instance_field(a, "name").ok().map(|v| v.as_ref()).unwrap_or(0);
        let nb = vm.get_instance_field(b, "name").ok().map(|v| v.as_ref()).unwrap_or(0);
        let same_name = na == nb || (na != 0 && nb != 0 && vm.str_of(na) == vm.str_of(nb));
        if !same_name { return Ok(Val::Int(0)); }
        let da = vm.get_instance_field(a, "decl").ok().map(|v| v.as_ref()).unwrap_or(0);
        let db = vm.get_instance_field(b, "decl").ok().map(|v| v.as_ref()).unwrap_or(0);
        let same_decl = da == db || (da != 0 && db != 0 && match (vm.class_obj_desc(da), vm.class_obj_desc(db)) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        });
        return Ok(Val::Int(if same_name && same_decl { 1 } else { 0 }));
    }
    if ca.starts_with("Landru/reflect/") || cb.starts_with("Landru/reflect/") {
        return Ok(Val::Int(if ca == cb && gtype_text(vm, a) == gtype_text(vm, b) { 1 } else { 0 }));
    }
    Ok(Val::Int(0))
}
fn native_gtype_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = gtype_text(vm, args[0].as_ref());
    let mut h: i32 = 0;
    for b in t.bytes() { h = h.wrapping_mul(31).wrapping_add(b as i32); }
    Ok(Val::Int(h))
}
fn native_proxy_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args[0].as_ref();
    vm.set_instance_field(recv, "h", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_proxy_get_handler(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    if r == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "proxy is null")); }
    Ok(vm.get_instance_field(r, "h")?)
}
fn native_proxy_new_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ifaces_arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let handler = args.get(2).copied().unwrap_or(Val::Ref(0));
    let mut ifaces: Vec<String> = Vec::new();
    if ifaces_arr != 0 {
        let vals: Vec<Val> = match vm.obj(ifaces_arr)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        for v in vals {
            if let Some(d) = vm.class_obj_desc(v.as_ref()) { ifaces.push(d); }
        }
    }
    let mut name = String::from("L$Proxy;");
    if !ifaces.is_empty() {
        let base = ifaces[0].trim_start_matches('L').trim_end_matches(';').replace('/', "$");
        name = alloc::format!("Ljava/lang/reflect/Proxy${}$Proxy;", base);
    }
    if !vm.proxy_classes.contains_key(&name) {
        let iface_refs: Vec<&str> = ifaces.iter().map(|s| s.as_str()).collect();
        vm.reg_class(&name, Some("Ljava/lang/reflect/Proxy;"), &iface_refs, ACC_PUBLIC | ACC_FINAL);
        let _ = vm.ensure_hierarchy(&name);
        vm.proxy_classes.insert(name.clone(), ifaces.clone());
    }
    let obj = vm.alloc_obj(&name)?;
    vm.set_instance_field(obj, "h", handler)?;
    Ok(Val::Ref(obj))
}
fn native_proxy_is_proxy_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let d = vm.class_obj_desc(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    Ok(Val::Int(if vm.proxy_classes.contains_key(&d) { 1 } else { 0 }))
}
fn ctor_fields(vm: &Vm, r: u32) -> (String, String) {
    let dc = match vm.get_instance_field(r, "declaringClass") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let pr = match vm.get_instance_field(r, "proto") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    (dc, pr)
}
fn native_ctor_new_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, proto) = ctor_fields(vm, args[0].as_ref());
    if dc.is_empty() { return Err(vm.make_exception("Ljava/lang/InstantiationException;", "no class")); }
    let params = proto;
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let cargs: Vec<Val> = if arr != 0 {
        match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }
    } else { Vec::new() };
    vm.ensure_hierarchy(&dc)?;
    let obj = vm.alloc_obj(&dc)?;
    let key = alloc::format!("<init>({})V", params);
    vm.invoke_virtual(obj, &key, &cargs)?;
    Ok(Val::Ref(obj))
}
fn native_ctor_declaring_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, _) = ctor_fields(vm, args[0].as_ref());
    let r = vm.alloc_class_obj(&dc)?; Ok(Val::Ref(r))
}
fn descs_to_class_array(vm: &mut Vm, descs: &[String]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/Class;", descs.len(), Val::Ref(0))?;
    for (i, d) in descs.iter().enumerate() {
        let c = vm.alloc_class_obj(d)?;
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(c); }
    }
    Ok(Val::Ref(arr))
}
fn native_ctor_param_types(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, proto) = ctor_fields(vm, args[0].as_ref());
    let descs = split_proto(&proto);
    descs_to_class_array(vm, &descs)
}
fn native_member_name(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_string(""); Ok(Val::Ref(r))
}
fn native_ctor_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, proto) = ctor_fields(vm, args[0].as_ref());
    let s = alloc::format!("public {}.<init>({})", dc, proto);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}

fn method_fields(vm: &Vm, r: u32) -> (String, String) {
    let dc = match vm.get_instance_field(r, "declaringClass") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let k = match vm.get_instance_field(r, "key") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    (dc, k)
}
fn key_parts(key: &str) -> (String, String, String) {
    // "name(params)ret"
    if let Some(i) = key.find('(') {
        let name = String::from(&key[..i]);
        let rest = &key[i + 1..];
        if let Some(j) = rest.find(')') {
            return (name, String::from(&rest[..j]), String::from(&rest[j + 1..]));
        }
    }
    (String::from(key), String::new(), String::from("V"))
}
/// Box a primitive Val into its java.lang wrapper object (reflection returns
/// boxed Objects even for primitive return types / field types).
fn box_primitive(vm: &mut Vm, desc: &str, v: Val) -> Result<Val, VmError> {
    let boxed = match desc {
        "I" => ("Ljava/lang/Integer;", Val::Int(v.as_int())),
        "J" => ("Ljava/lang/Long;", Val::Long(v.as_long())),
        "Z" => ("Ljava/lang/Boolean;", Val::Int(if v.as_int() != 0 { 1 } else { 0 })),
        "B" => ("Ljava/lang/Byte;", Val::Int(v.as_int() as i8 as i32)),
        "S" => ("Ljava/lang/Short;", Val::Int(v.as_int() as i16 as i32)),
        "C" => ("Ljava/lang/Character;", Val::Int(v.as_int() as u16 as i32)),
        "F" => ("Ljava/lang/Float;", Val::Float(v.as_float())),
        "D" => ("Ljava/lang/Double;", Val::Double(v.as_double())),
        _ => return Ok(v),
    };
    let r = vm.alloc_obj(boxed.0)?;
    let _ = vm.set_instance_field(r, "value", boxed.1);
    Ok(Val::Ref(r))
}
fn unbox_primitive_arg(vm: &Vm, desc: &str, v: Val) -> Val {
    if !matches!(desc, "I" | "J" | "Z" | "B" | "S" | "C" | "F" | "D") { return v; }
    if let Val::Ref(r) = v {
        if r != 0 {
            if let Ok(inner) = vm.get_instance_field(r, "value") {
                return match desc {
                    "J" => Val::Long(inner.as_long()),
                    "F" => Val::Float(inner.as_float()),
                    "D" => Val::Double(inner.as_double()),
                    _ => Val::Int(inner.as_int()),
                };
            }
        }
    }
    v
}
fn native_method_invoke(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = method_fields(vm, args[0].as_ref());
    let target = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let arr = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let cargs: Vec<Val> = if arr != 0 {
        match vm.obj(arr)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }
    } else { Vec::new() };
    // Unbox wrapper arguments passed for primitive parameters.
    let cargs: Vec<Val> = if key.contains('(') {
        let lp = key.find('(').unwrap();
        let rp = key.find(')').unwrap_or(key.len());
        let params = split_proto(&key[lp + 1..rp]);
        cargs.iter().enumerate().map(|(i, v)| {
            match params.get(i) { Some(d) => unbox_primitive_arg(vm, d, *v), None => *v }
        }).collect()
    } else { cargs };
    let ret_desc = key.rfind(')').map(|i| String::from(&key[i + 1..])).unwrap_or_default();
    let static_key = key.clone();
    let out = if target == 0 {
        vm.invoke_static(&dc, &static_key, &cargs)?
    } else {
        // If the method is known to be static, use invoke_static; otherwise virtual.
        let is_static = vm.class_info(&dc).map(|c| {
            match c.methods.get(&key) { Some(m) => (m.access & 0x0008) != 0, None => false }
        }).unwrap_or(false);
        if is_static { vm.invoke_static(&dc, &static_key, &cargs)? } else { vm.invoke_virtual(target, &key, &cargs)? }
    };
    box_primitive(vm, &ret_desc, out)
}
fn native_method_declaring_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, _) = method_fields(vm, args[0].as_ref());
    let r = vm.alloc_class_obj(&dc)?; Ok(Val::Ref(r))
}
fn native_method_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, key) = method_fields(vm, args[0].as_ref());
    let (name, _, _) = key_parts(&key);
    let r = vm.alloc_string(&name); Ok(Val::Ref(r))
}
fn native_method_param_types(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, key) = method_fields(vm, args[0].as_ref());
    let (_, params, _) = key_parts(&key);
    let descs = split_proto(&params);
    descs_to_class_array(vm, &descs)
}
fn native_method_return_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, key) = method_fields(vm, args[0].as_ref());
    let (_, _, ret) = key_parts(&key);
    let r = vm.alloc_class_obj(&ret)?; Ok(Val::Ref(r))
}
fn native_method_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = method_fields(vm, args[0].as_ref());
    let s = alloc::format!("{}.{}", dc, key);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}

fn field_fields(vm: &Vm, r: u32) -> (String, String) {
    let dc = match vm.get_instance_field(r, "declaringClass") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let k = match vm.get_instance_field(r, "key") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    (dc, k)
}
fn field_parts(key: &str) -> (String, String) {
    if let Some(i) = key.rfind(':') { (String::from(&key[..i]), String::from(&key[i + 1..])) } else { (String::from(key), String::from("Ljava/lang/Object;")) }
}
fn native_field_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let r = vm.alloc_string(&n); Ok(Val::Ref(r))
}
fn native_field_declaring_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, _) = field_fields(vm, args[0].as_ref());
    let r = vm.alloc_class_obj(&dc)?; Ok(Val::Ref(r))
}
fn native_field_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, key) = field_fields(vm, args[0].as_ref());
    let (_, t) = field_parts(&key);
    let r = vm.alloc_class_obj(&t)?; Ok(Val::Ref(r))
}
fn native_field_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, typ) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    box_primitive(vm, &typ, v)
}
fn native_field_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = args.get(2).copied().unwrap_or(Val::Ref(0));
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}

fn jv_empty_annotations(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/annotation/Annotation;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}

fn native_autofill_id_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let id = args.iter().skip(1).filter_map(|v| match v { Val::Int(x) => Some(*x), _ => None }).next().unwrap_or(0);
    let _ = vm.set_instance_field(args[0].as_ref(), "viewId", Val::Int(id));
    Ok(Val::Int(0))
}

fn native_prim_type_clinit(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    for (bdesc, prim) in [
        ("Ljava/lang/Integer;", "I"), ("Ljava/lang/Long;", "J"), ("Ljava/lang/Boolean;", "Z"),
        ("Ljava/lang/Float;", "F"), ("Ljava/lang/Double;", "D"), ("Ljava/lang/Short;", "S"),
        ("Ljava/lang/Byte;", "B"), ("Ljava/lang/Character;", "C"), ("Ljava/lang/Void;", "V"),
    ] {
        let r = vm.alloc_class_obj(prim)?;
        let _ = vm.set_static_field(bdesc, "TYPE", Val::Ref(r));
    }
    Ok(Val::Int(0))
}

fn native_class_get_method(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let arr = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let params = class_array_param_sig(vm, arr);
    let _ = vm.ensure_hierarchy(&desc);
    let mut cur = Some(desc.clone());
    let mut depth = 0;
    while let Some(d) = cur {
        depth += 1;
        if depth > 64 { break; }
        let found: Option<String> = match vm.class_info(&d) {
            Some(c) => c.methods.keys().find(|k| {
                if let Some(i) = k.find('(') {
                    if k[..i] != name { return false; }
                    let rest = &k[i + 1..];
                    if let Some(j) = rest.find(')') {
                        return rest[..j] == params;
                    }
                }
                false
            }).cloned(),
            None => None,
        };
        if let Some(k) = found {
            let r = make_method_obj(vm, &d, &k)?;
            return Ok(Val::Ref(r));
        }
        cur = vm.superclass_of(&d);
    }
    // Native-fallback registrations (android.* framework methods implemented in
    // Rust) are not in the class method table; check the native_methods map for
    // a matching name+params before reporting NoSuchMethodException.
    let mut cur = Some(desc.clone());
    let mut depth = 0;
    while let Some(d) = cur {
        depth += 1;
        if depth > 64 { break; }
        let prefix = alloc::format!("{}.{}({}", d, name, params);
        let native_key = vm.native_methods.keys().find(|k| k.starts_with(&prefix)).cloned();
        if let Some(full) = native_key {
            let real = String::from(full.strip_prefix(&alloc::format!("{}.", d)).unwrap_or(&full));
            let r = make_method_obj(vm, &d, &real)?;
            return Ok(Val::Ref(r));
        }
        cur = vm.superclass_of(&d);
    }
    // Match real java.lang.Class semantics: a missing method throws
    // NoSuchMethodException (androidx probes optional hidden APIs this way).
    Err(vm.make_exception("Ljava/lang/NoSuchMethodException;", &alloc::format!("{}.{}", desc, name)))
}

fn jv_empty_str(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
fn jv_arg1_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a != 0 && vm.str_of(a).is_some() { return Ok(Val::Ref(a)); }
    let r = vm.alloc_string(""); Ok(Val::Ref(r))
}
fn jv_arg1_int(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(args.get(2).map(|v| v.as_int()).unwrap_or(0))) }
fn jv_arg1_long(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(args.get(2).map(|v| v.as_long()).unwrap_or(0))) }

/// Generic stub for unregistered Android API methods: returns a type-appropriate
/// default (0/false for primitives, empty string, or a freshly allocated object of
/// the declared return type so callers that immediately dereference/cast don't NPE).
pub fn generic_android_stub(vm: &mut Vm, _owner: &str, key: &str, _args: &[Val]) -> Result<Val, VmError> {
    let ret = match key.rfind(')') { Some(i) => &key[i + 1..], None => "V" };
    // Context-derivation APIs (createWindowContext / createConfigurationContext(Bundle)
    // / createDisplayContext / createDeviceProtectedStorageContext ...) return a
    // Context wrapper around the receiver on Android; returning a bare Context
    // breaks `getApplicationContext() as MyApplication` casts inside app code.
    if ret == "Landroid/content/Context;" {
        if let Some(recv) = _args.first() {
            if recv.as_ref() != 0 {
                let cls = vm.obj(recv.as_ref()).map(|o| o.class.clone()).unwrap_or_default();
                if cls == "Landroid/content/Context;" || cls == "Landroid/view/ContextThemeWrapper;" || cls == "Landroid/content/ContextWrapper;" || cls.ends_with("Activity;") || cls.ends_with("Application;") || cls.contains("ActivityBaseContext") {
                    return Ok(*recv);
                }
            }
        }
    }
    match ret {
        "V" => Ok(Val::Int(0)),
        "Z" | "B" | "C" | "S" | "I" => Ok(Val::Int(0)),
        "J" => Ok(Val::Long(0)),
        "F" => Ok(Val::Float(0.0)),
        "D" => Ok(Val::Double(0.0)),
        "Ljava/lang/String;" | "Ljava/lang/CharSequence;" => { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
        // Collection-returning stubs yield empty collections: callers routinely
        // iterate/filter the result (e.g. getRunningServices().iterator()), and
        // null would NPE where an empty result is the natural default.
        "Ljava/util/List;" | "Ljava/util/Collection;" | "Ljava/lang/Iterable;" => {
            let r = vm.alloc_obj("Ljava/util/ArrayList;")?;
            let _ = vm.invoke_virtual(r, "<init>()V", &[]);
            Ok(Val::Ref(r))
        }
        "Ljava/util/Set;" => {
            let r = vm.alloc_obj("Ljava/util/HashSet;")?;
            let _ = vm.invoke_virtual(r, "<init>()V", &[]);
            Ok(Val::Ref(r))
        }
        "Ljava/util/Map;" => {
            let r = vm.alloc_obj("Ljava/util/HashMap;")?;
            let _ = vm.invoke_virtual(r, "<init>()V", &[]);
            Ok(Val::Ref(r))
        }
        // Object-returning stubs yield null: a fresh Object would fail any
        // check-cast and "no instance / none" is the natural default.
        "Ljava/lang/Object;" => Ok(Val::Ref(0)),
        _ if ret.starts_with('[') => {
            // Array-returning stubs (e.g. TextView.getFilters, getCompoundDrawables)
            // yield an empty array; callers iterate/array-length it without null checks.
            let r = vm.alloc_array(ret, 0, Val::Int(0))?;
            Ok(Val::Ref(r))
        }
        _ => {
            // object/array return: allocate an instance so callers can safely cast/deref,
            // but never instantiate an interface or abstract class (that produces an
            // object whose class is an interface, which breaks later casts).
            if ret.starts_with("L") && ret.ends_with(';') && ret.len() > 2 {
                vm.ensure_hierarchy(ret)?;
                // The SDK overlay merges ACC_ABSTRACT from android.jar into hand
                // framework classes that are concrete Kotlin implementations
                // (e.g. android.net.Uri); those still have a usable no-arg
                // constructor in the boot DEX, so they remain instantiable.
                let instantiable = vm.class_info(ret).map(|c| {
                    (c.access & ACC_INTERFACE) == 0
                        && ((c.access & ACC_ABSTRACT) == 0 || vm.has_real_noarg_ctor(ret))
                }).unwrap_or(false);
                if instantiable {
                    let r = vm.alloc_obj(ret)?;
                    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
                    Ok(Val::Ref(r))
                } else {
                    Ok(Val::Ref(0))
                }
            } else {
                Ok(Val::Ref(0))
            }
        }
    }
}

fn native_int_lowest_one_bit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let v = args[0].as_int(); Ok(Val::Int(if v == 0 { 0 } else { v & v.wrapping_neg() })) }
fn native_int_highest_one_bit(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let v = args[0].as_int(); Ok(Val::Int(if v == 0 { 0 } else { 1i32 << (31 - (v as u32).leading_zeros()) })) }
fn native_int_leading_zeros(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).leading_zeros() as i32)) }
fn native_int_trailing_zeros(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).trailing_zeros() as i32)) }
fn native_int_bit_count(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).count_ones() as i32)) }
fn native_int_reverse(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).reverse_bits() as i32)) }
fn native_int_reverse_bytes(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_int() as u32).swap_bytes() as i32)) }

fn native_math_abs_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(a[0].as_double().abs())) }
fn native_math_abs_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(a[0].as_float().abs())) }
fn native_math_abs_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(a[0].as_long().wrapping_abs())) }
fn native_math_max_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(a[0].as_long().max(a[1].as_long()))) }
fn native_math_min_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(a[0].as_long().min(a[1].as_long()))) }
fn native_math_max_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(if a[0].as_float() > a[1].as_float() { a[0].as_float() } else { a[1].as_float() })) }
fn native_math_min_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Float(if a[0].as_float() < a[1].as_float() { a[0].as_float() } else { a[1].as_float() })) }
fn native_math_max_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(if a[0].as_double() > a[1].as_double() { a[0].as_double() } else { a[1].as_double() })) }
fn native_math_min_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(if a[0].as_double() < a[1].as_double() { a[0].as_double() } else { a[1].as_double() })) }
fn native_math_floor(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::floor(a[0].as_double()))) }
fn native_math_ceil(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::ceil(a[0].as_double()))) }
fn native_math_round_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(crate::mathutil::floor(a[0].as_double() + 0.5) as i64)) }
fn native_math_round_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(crate::mathutil::floor(a[0].as_float() as f64 + 0.5) as i32)) }
fn native_math_sqrt(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::sqrt(a[0].as_double()))) }
fn native_math_pow(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::pow(a[0].as_double(), a[1].as_double()))) }
fn native_math_sin(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::sin(a[0].as_double()))) }
fn native_math_cbrt(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); let y = if x < 0.0 { -crate::mathutil::pow(-x, 1.0 / 3.0) } else { crate::mathutil::pow(x, 1.0 / 3.0) }; Ok(Val::Double(y)) }
fn native_math_rint(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); let f = crate::mathutil::floor(x); let d = x - f; Ok(Val::Double(if d > 0.5 { f + 1.0 } else if d < 0.5 { f } else if (f as i64) % 2 != 0 { f + 1.0 } else { f })) }
fn native_math_cos(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::cos(a[0].as_double()))) }
fn native_math_tan(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::tan(a[0].as_double()))) }
fn native_math_atan(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::atan(args[0].as_double()))) }
fn native_math_asin(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let x = args[0].as_double(); Ok(Val::Double(crate::mathutil::atan2(x, crate::mathutil::sqrt(1.0 - x * x)))) }
fn native_math_acos(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let x = args[0].as_double(); Ok(Val::Double(core::f64::consts::FRAC_PI_2 - crate::mathutil::atan2(x, crate::mathutil::sqrt(1.0 - x * x)))) }
fn native_math_ieee_remainder(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let x = args[0].as_double(); let y = args[1].as_double(); let q = crate::mathutil::floor(x / y + 0.5) - if (x / y) - 0.5 == crate::mathutil::floor(x / y) && false { 1.0 } else { 0.0 }; Ok(Val::Double(x - q * y)) }
fn native_math_atan2(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::atan2(a[0].as_double(), a[1].as_double()))) }
fn native_math_hypot(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (x, y) = (a[0].as_double(), a[1].as_double()); Ok(Val::Double(crate::mathutil::sqrt(x * x + y * y))) }
fn native_math_exp(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::exp(a[0].as_double()))) }
fn native_math_log(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::ln(a[0].as_double()))) }
fn native_math_log10(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(crate::mathutil::ln(a[0].as_double()) / core::f64::consts::LN_10)) }
fn native_math_signum_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_double(); Ok(Val::Double(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x })) }
fn native_math_signum_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let x = a[0].as_float(); Ok(Val::Float(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x })) }
fn native_math_floor_div(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (x, y) = (a[0].as_int(), a[1].as_int()); Ok(Val::Int(if y == 0 { 0 } else { x.div_euclid(y) })) }
fn native_math_floor_mod(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (x, y) = (a[0].as_int(), a[1].as_int()); Ok(Val::Int(if y == 0 { 0 } else { x.rem_euclid(y) })) }
fn native_math_copy_sign_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (x, y) = (a[0].as_double(), a[1].as_double()); Ok(Val::Double(if y < 0.0 || (y == 0.0 && y.is_sign_negative()) { -x.abs() } else { x.abs() })) }
fn native_math_copy_sign_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (x, y) = (a[0].as_float(), a[1].as_float()); Ok(Val::Float(if y < 0.0 || (y == 0.0 && y.is_sign_negative()) { -x.abs() } else { x.abs() })) }
fn native_math_to_radians(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(a[0].as_double() * core::f64::consts::PI / 180.0)) }
fn native_math_to_degrees(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(a[0].as_double() * 180.0 / core::f64::consts::PI)) }
fn native_math_clamp_l(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (v, lo, hi) = (a[0].as_long(), a[1].as_long(), a[2].as_long()); Ok(Val::Long(v.max(lo).min(hi))) }
fn native_math_clamp_d(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (v, lo, hi) = (a[0].as_double(), a[1].as_double(), a[2].as_double()); Ok(Val::Double(v.max(lo).min(hi))) }
fn native_math_clamp_f(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (v, lo, hi) = (a[0].as_float(), a[1].as_float(), a[2].as_float()); Ok(Val::Float(v.max(lo).min(hi))) }
fn native_math_clamp_i(_vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { let (v, lo, hi) = (a[0].as_int(), a[1].as_int(), a[2].as_int()); Ok(Val::Int(v.max(lo).min(hi))) }
fn native_math_random(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(0.5)) }
fn native_math_clinit(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> {
    vm.set_static_field("Ljava/lang/Math;", "PI", Val::Double(core::f64::consts::PI))?;
    vm.set_static_field("Ljava/lang/Math;", "E", Val::Double(core::f64::consts::E))?;
    Ok(Val::Int(0))
}

fn native_class_get_fields(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&desc);
    let mut out: Vec<(String, String, String, bool)> = Vec::new();
    let mut cur = Some(desc.clone());
    let mut depth = 0;
    while let Some(d) = cur {
        depth += 1; if depth > 64 { break; }
        if let Some(c) = vm.class_info(&d) {
            for (n, t) in c.static_fields.iter() { out.push((d.clone(), n.clone(), t.clone(), true)); }
            for (n, t) in c.inst_fields.iter() { out.push((d.clone(), n.clone(), t.clone(), false)); }
        }
        cur = vm.superclass_of(&d);
    }
    let arr = vm.alloc_array("[Ljava/lang/reflect/Field;", out.len(), Val::Ref(0))?;
    for (i, (dc, n, t, is_static)) in out.iter().enumerate() {
        let f = vm.alloc_obj("Ljava/lang/reflect/Field;")?;
        let ds = vm.alloc_string(dc);
        let ks = vm.alloc_string(&alloc::format!("{}:{}", n, t));
        vm.set_instance_field(f, "declaringClass", Val::Ref(ds))?;
        vm.set_instance_field(f, "key", Val::Ref(ks))?;
        let _ = vm.set_instance_field(f, "modifiers", Val::Int(if *is_static { 0x0009 } else { 0x0001 }));
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(f); }
    }
    Ok(Val::Ref(arr))
}
fn native_class_get_declared_methods(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Class.getDeclaredMethods(): only methods declared by this class itself
    // (no superclass methods). EventBus' SubscriberMethodFinder walks the
    // superclass chain manually and treats duplicate subscriber methods as an
    // error, so returning inherited methods here causes a spurious
    // "already registered" exception.
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&desc);
    let mut out: Vec<(String, String, u32)> = Vec::new();
    if let Some(c) = vm.class_info(&desc) {
        for (k, m) in c.methods.iter() {
            if k.starts_with('<') { continue; }
            out.push((desc.clone(), k.clone(), m.access));
        }
    }
    let arr = vm.alloc_array("[Ljava/lang/reflect/Method;", out.len(), Val::Ref(0))?;
    for (i, (dc, k, acc)) in out.iter().enumerate() {
        let m = make_method_obj(vm, dc, k)?;
        let _ = vm.set_instance_field(m, "modifiers", Val::Int(*acc as i32));
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(m); }
    }
    Ok(Val::Ref(arr))
}
fn native_class_get_methods(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&desc);
    // java.lang.Class.getMethods(): public methods of the class and its
    // superclasses; for an interface, its public methods + superinterface
    // methods (NOT java.lang.Object's methods).
    let is_iface = vm.class_info(&desc).map(|c| (c.access & 0x0200) != 0).unwrap_or(false);
    let mut out: Vec<(String, String, u32)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    if is_iface {
        let mut stack: Vec<String> = vec![desc.clone()];
        let mut visited: Vec<String> = Vec::new();
        while let Some(d) = stack.pop() {
            if visited.contains(&d) { continue; }
            visited.push(d.clone());
            if let Some(c) = vm.class_info(&d) {
                for (k, m) in c.methods.iter() {
                    if k.starts_with('<') || (m.access & 0x0001) == 0 { continue; }
                    if seen.contains(k) { continue; }
                    seen.push(k.clone());
                    out.push((d.clone(), k.clone(), m.access));
                }
                for i in c.interfaces.iter() { stack.push(i.clone()); }
            }
        }
    } else {
        let mut cur = Some(desc.clone());
        let mut depth = 0;
        while let Some(d) = cur {
            depth += 1; if depth > 64 { break; }
            if let Some(c) = vm.class_info(&d) {
                for (k, m) in c.methods.iter() {
                    if k.starts_with('<') || (m.access & 0x0001) == 0 { continue; }
                    if seen.contains(k) { continue; }
                    seen.push(k.clone());
                    out.push((d.clone(), k.clone(), m.access));
                }
            }
            cur = vm.superclass_of(&d);
        }
    }
    let arr = vm.alloc_array("[Ljava/lang/reflect/Method;", out.len(), Val::Ref(0))?;
    for (i, (dc, k, acc)) in out.iter().enumerate() {
        let m = make_method_obj(vm, dc, k)?;
        let _ = vm.set_instance_field(m, "modifiers", Val::Int(*acc as i32));
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(m); }
    }
    Ok(Val::Ref(arr))
}
fn native_class_get_field(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&desc);
    let mut typ = String::from("Ljava/lang/Object;");
    let mut decl = String::new();
    let mut is_static = false;
    let mut found = false;
    let mut cur = Some(desc.clone());
    let mut depth = 0;
    while let Some(d) = cur {
        depth += 1; if depth > 64 { break; }
        if let Some(c) = vm.class_info(&d) {
            if let Some((_, t)) = c.static_fields.iter().find(|(n, _)| *n == name) {
                typ = t.clone(); decl = d.clone(); is_static = true; found = true; break;
            }
            if let Some((_, t)) = c.inst_fields.iter().find(|(n, _)| *n == name) {
                typ = t.clone(); decl = d.clone(); is_static = false; found = true; break;
            }
        }
        cur = vm.superclass_of(&d);
    }
    if !found {
        // java.lang.Class.getField throws NoSuchFieldException.
        return Err(vm.make_exception("Ljava/lang/NoSuchFieldException;", &alloc::format!("{}: {}", name, desc)));
    }
    let key = alloc::format!("{}:{}", name, typ);
    let r = vm.alloc_obj("Ljava/lang/reflect/Field;")?;
    let ds = vm.alloc_string(&decl); let ks = vm.alloc_string(&key);
    vm.set_instance_field(r, "declaringClass", Val::Ref(ds))?;
    vm.set_instance_field(r, "key", Val::Ref(ks))?;
    let mods: i32 = if is_static { 0x0009 } else { 0x0001 };
    let _ = vm.set_instance_field(r, "modifiers", Val::Int(mods));
    Ok(Val::Ref(r))
}

fn native_tlr_current(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.reg_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "INSTANCE", "Ljava/util/concurrent/ThreadLocalRandom;");
    if let Ok(Val::Ref(r)) = vm.get_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "INSTANCE") {
        if r != 0 { return Ok(Val::Ref(r)); }
    }
    let r = vm.alloc_obj("Ljava/util/concurrent/ThreadLocalRandom;")?;
    vm.set_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "INSTANCE", Val::Ref(r))?;
    Ok(Val::Ref(r))
}
/// Real PRNG state for java.util.Random / ThreadLocalRandom (SplitMix64).
/// A constant sequence made real apps' rejection-sampling loops (e.g. random
/// IDs while `set.contains(v)`) spin forever.
fn rng_next(vm: &mut Vm) -> u64 {
    let seed = match vm.get_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "seed") {
        Ok(Val::Long(v)) => v as u64,
        _ => {
            vm.reg_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "seed", "J");
            let init = (vm.host.now_ms() as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ 0x2545F4914F6CDD1D;
            let _ = vm.set_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "seed", Val::Long(init as i64));
            init
        }
    };
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    let _ = vm.set_static_field("Ljava/util/concurrent/ThreadLocalRandom;", "seed", Val::Long(z as i64));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
fn native_tlr_next_int(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(rng_next(vm) as i32)) }
fn native_tlr_next_bound(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = args[1].as_int();
    if b <= 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int((rng_next(vm) % (b as u64)) as i32))
}
fn native_tlr_next_origin_bound(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let lo = args[1].as_int(); let hi = args[2].as_int();
    if hi <= lo { return Ok(Val::Int(lo)); }
    let span = (hi as i64 - lo as i64) as u64;
    Ok(Val::Int(lo.wrapping_add((rng_next(vm) % span) as i32)))
}
fn native_tlr_next_long(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(rng_next(vm) as i64)) }
fn native_tlr_next_long_bound(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = args[1].as_long();
    if b <= 0 { return Ok(Val::Long(0)); }
    Ok(Val::Long((rng_next(vm) % (b as u64)) as i64))
}
fn native_tlr_next_double(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Double(((rng_next(vm) >> 11) as f64) / ((1u64 << 53) as f64))) }
fn native_tlr_next_double_bound(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = args[1].as_double();
    Ok(Val::Double(b * (((rng_next(vm) >> 11) as f64) / ((1u64 << 53) as f64))))
}
fn native_tlr_next_bool(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((rng_next(vm) & 1) as i32)) }
fn native_tlr_next_float(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Float((rng_next(vm) & 0xffffff) as f32 / 16777216.0)) }

pub fn native_coll_to_string_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let s = if cls.contains("Map") || cls.contains("Properties") {
        format_map_string(vm, r)
    } else {
        format_list_string(vm, r)
    };
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn format_list_string(vm: &mut Vm, r: u32) -> String {
    // Set views (HashSet/LinkedHashSet/etc.) may keep their elements in a
    // backing map (`backing` or `map`) rather than a `data` array.
    let backing = match vm.get_instance_field(r, "backing") { Ok(Val::Ref(d)) if d != 0 => d, _ => match vm.get_instance_field(r, "map") { Ok(Val::Ref(d)) if d != 0 => d, _ => 0 } };
    if backing != 0 {
        let cls = vm.class_of(backing).map(String::from).unwrap_or_default();
        if cls.contains("Map") {
            let size = match vm.get_instance_field(backing, "size") { Ok(Val::Int(n)) => n, _ => 0 };
            let keys = match vm.get_instance_field(backing, "keys") { Ok(Val::Ref(a)) => a, _ => 0 };
            let ks: Vec<Val> = if keys != 0 { match vm.obj(keys) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() } } else { Vec::new() };
            let mut out = String::from("[");
            let mut first = true;
            for i in 0..(size as usize).min(ks.len()) {
                let kr = ks[i].as_ref();
                if kr == 0 { continue; }
                if !first { out.push_str(", "); } first = false;
                if let Some(x) = vm.str_of(kr).map(String::from) { out.push_str(&x); }
                else if let Ok(t) = vm.invoke_virtual(kr, "toString()Ljava/lang/String;", &[]) { if let Some(x) = vm.str_of(t.as_ref()).map(String::from) { out.push_str(&x); } }
            }
            out.push(']');
            return out;
        }
    }
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    let mut out = String::from("[");
    if data != 0 {
        let vals: Vec<Val> = match vm.obj(data) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
        for i in 0..(size as usize).min(vals.len()) {
            if i > 0 { out.push_str(", "); }
            let v = vals[i].as_ref();
            if v == 0 { out.push_str("null"); }
            else if let Some(x) = vm.str_of(v).map(String::from) { out.push_str(&x); }
            else if let Ok(t) = vm.invoke_virtual(v, "toString()Ljava/lang/String;", &[]) { if let Some(x) = vm.str_of(t.as_ref()).map(String::from) { out.push_str(&x); } }
        }
    }
    out.push(']'); out
}
fn format_map_string(vm: &mut Vm, r: u32) -> String {
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    let keys = match vm.get_instance_field(r, "keys") { Ok(Val::Ref(a)) => a, _ => 0 };
    let vals = match vm.get_instance_field(r, "vals") { Ok(Val::Ref(a)) => a, _ => 0 };
    let mut out = String::from("{");
    if keys != 0 && vals != 0 {
        let ks: Vec<Val> = match vm.obj(keys) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
        let vs: Vec<Val> = match vm.obj(vals) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
        let mut first = true;
        for i in 0..(size as usize).min(ks.len()).min(vs.len()) {
            if ks[i].as_ref() == 0 { continue; }
            if !first { out.push_str(", "); } first = false;
            for v in [ks[i], vs[i]] {
                let vr = v.as_ref();
                if vr == 0 { out.push_str("null"); }
                else if let Some(x) = vm.str_of(vr).map(String::from) { out.push_str(&x); }
                else if let Ok(t) = vm.invoke_virtual(vr, "toString()Ljava/lang/String;", &[]) { if let Some(x) = vm.str_of(t.as_ref()).map(String::from) { out.push_str(&x); } }
                if v.as_ref() == ks[i].as_ref() { out.push('='); }
            }
        }
    }
    out.push('}'); out
}
fn native_coll_to_array_typed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out_r = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    // Fast path: our ArrayList-style collections store elements directly in
    // `data` with a `size` count. Other collections (HashSet, Kotlin
    // SetBuilder/MapBuilder views, etc.) keep their elements in a backing map
    // and may not have those fields; fall back to their iterator so
    // toArray(typed) never silently returns the caller's empty template array.
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => -1 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    let mut vals: Vec<Val> = if size >= 0 && data != 0 {
        match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a[..(size as usize).min(a.len())].to_vec(), _ => Vec::new() }
    } else {
        Vec::new()
    };
    if size < 0 || vals.is_empty() {
        let iter_vals = coll_items(vm, r);
        if !iter_vals.is_empty() || size < 0 { vals = iter_vals; }
    }
    let n = vals.len();
    let out_class = if out_r != 0 { vm.obj(out_r).ok().map(|o| o.class.clone()) } else { None };
    if out_r != 0 {
        let cap = match vm.obj(out_r)?.data { crate::vm::ObjData::Array(ref a) => a.len(), _ => 0 };
        if cap >= n {
            for i in 0..n { if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out_r)?.data { a[i] = vals[i]; } }
            if cap > n { if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out_r)?.data { a[n] = Val::Ref(0); } }
            return Ok(Val::Ref(out_r));
        }
    }
    let desc = out_class.unwrap_or_else(|| String::from("[Ljava/lang/Object;"));
    let alloc_desc = if desc.starts_with('[') { desc } else { String::from("[Ljava/lang/Object;") };
    let out = vm.alloc_array(&alloc_desc, n, Val::Ref(0))?;
    for i in 0..n { if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = vals[i]; } }
    Ok(Val::Ref(out))
}
fn native_coll_for_each(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cb = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) if d != 0 => match vm.obj(d)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, _ => Vec::new() };
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 } as usize;
    if cb != 0 { for i in 0..size.min(vals.len()) { let _ = vm.invoke_virtual(cb, "accept(Ljava/lang/Object;)V", &[vals[i]]); } }
    Ok(Val::Int(0))
}
fn native_coll_remove_if(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cb = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    let mut keep: Vec<Val> = Vec::new(); let mut removed = 0;
    if data != 0 {
        let vals: Vec<Val> = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        for i in 0..(size as usize).min(vals.len()) {
            let mut drop_it = false;
            if cb != 0 { if let Ok(v) = vm.invoke_virtual(cb, "test(Ljava/lang/Object;)Z", &[vals[i]]) { drop_it = v.as_int() != 0; } }
            if drop_it { removed += 1; } else { keep.push(vals[i]); }
        }
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { for (i, v) in keep.iter().enumerate() { a[i] = *v; } }
    }
    vm.set_instance_field(r, "size", Val::Int(keep.len() as i32))?;
    Ok(Val::Int(if removed > 0 { 1 } else { 0 }))
}
fn coll_contains_val(vm: &mut Vm, coll: u32, v: Val) -> bool {
    if coll == 0 { return false; }
    match vm.invoke_virtual(coll, "contains(Ljava/lang/Object;)Z", &[v]) {
        Ok(x) => x.as_int() != 0,
        Err(_) => false,
    }
}
fn coll_items(vm: &mut Vm, r: u32) -> Vec<Val> {
    // Generic collection snapshot using the object's own iterator.
    let mut out: Vec<Val> = Vec::new();
    if r == 0 { return out; }
    if let Ok(it) = vm.invoke_virtual(r, "iterator()Ljava/util/Iterator;", &[]) {
        let itr = it.as_ref();
        if itr != 0 {
            loop {
                match vm.invoke_virtual(itr, "hasNext()Z", &[]) {
                    Ok(v) if v.as_int() != 0 => {}
                    _ => break,
                }
                match vm.invoke_virtual(itr, "next()Ljava/lang/Object;", &[]) {
                    Ok(v) => out.push(v),
                    Err(_) => break,
                }
                if out.len() > 1_000_000 { break; }
            }
        }
    }
    out
}
fn native_coll_remove_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if other == 0 { return Ok(Val::Int(0)); }
    let vals = coll_items(vm, r);
    let mut removed = 0;
    for v in vals {
        if coll_contains_val(vm, other, v) {
            if vm.invoke_virtual(r, "remove(Ljava/lang/Object;)Z", &[v]).map(|x| x.as_int() != 0).unwrap_or(false) { removed += 1; }
        }
    }
    Ok(Val::Int(if removed > 0 { 1 } else { 0 }))
}
fn native_coll_retain_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if other == 0 { return Ok(Val::Int(0)); }
    let vals = coll_items(vm, r);
    let mut removed = 0;
    for v in vals {
        if !coll_contains_val(vm, other, v) {
            if vm.invoke_virtual(r, "remove(Ljava/lang/Object;)Z", &[v]).map(|x| x.as_int() != 0).unwrap_or(false) { removed += 1; }
        }
    }
    Ok(Val::Int(if removed > 0 { 1 } else { 0 }))
}
fn native_coll_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let needle = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = match vm.get_instance_field(r, "data") { Ok(Val::Ref(d)) if d != 0 => match vm.obj(d)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }, _ => Vec::new() };
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 } as usize;
    for i in 0..size.min(vals.len()) {
        if al_eq(vm, vals[i], Val::Ref(needle)) { return Ok(Val::Int(1)); }
    }
    Ok(Val::Int(0))
}
fn native_coll_add_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let other = args.iter().rev().next().map(|v| v.as_ref()).unwrap_or(0);
    if other == 0 { return Ok(Val::Int(0)); }
    let size = match vm.get_instance_field(other, "size") { Ok(Val::Int(n)) => n, _ => -1 };
    let data = match vm.get_instance_field(other, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    if data != 0 && size >= 0 {
        let vals: Vec<Val> = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
        for i in 0..(size as usize).min(vals.len()) { let _ = vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[vals[i]]); }
    } else {
        let arr = vm.invoke_virtual(other, "toArray()[Ljava/lang/Object;", &[])?;
        let ar = arr.as_ref();
        if ar != 0 {
            let vals: Vec<Val> = match vm.obj(ar)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
            for v in vals { let _ = vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[v]); }
        }
    }
    Ok(Val::Int(1))
}
fn native_coll_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if b == 0 { return Ok(Val::Int(0)); }
    let na = vm.invoke_virtual(a, "size()I", &[]).map(|v| v.as_int()).unwrap_or(-1);
    let nb = vm.invoke_virtual(b, "size()I", &[]).map(|v| v.as_int()).unwrap_or(-2);
    Ok(Val::Int(if na == nb { 1 } else { 0 }))
}
fn native_coll_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(n)) => n, _ => 0 };
    Ok(Val::Int(size.wrapping_mul(31)))
}
fn native_map_get_default(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = vm.invoke_virtual(args[0].as_ref(), "get(Ljava/lang/Object;)Ljava/lang/Object;", &[args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    if v.as_ref() == 0 { Ok(args.get(2).copied().unwrap_or(Val::Ref(0))) } else { Ok(v) }
}
fn native_map_remove_kv(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let v = args.get(2).copied().unwrap_or(Val::Ref(0));
    let cur = vm.invoke_virtual(r, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if cur.as_ref() == 0 || !vals_equal(vm, cur, v) { return Ok(Val::Int(0)); }
    vm.invoke_virtual(r, "remove(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    Ok(Val::Int(1))
}
fn vals_equal(vm: &Vm, a: Val, b: Val) -> bool {
    if a.as_ref() == b.as_ref() { return true; }
    let sa = vm.str_of(a.as_ref()).map(String::from);
    let sb = vm.str_of(b.as_ref()).map(String::from);
    if let (Some(x), Some(y)) = (sa, sb) { return x == y; }
    false
}
fn native_map_put_if_absent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).copied().unwrap_or(Val::Ref(0)); let v = args.get(2).copied().unwrap_or(Val::Ref(0));
    let prev = vm.invoke_virtual(r, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if prev.as_ref() != 0 { return Ok(prev); }
    vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, v])
}
fn native_map_compute_if_absent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).copied().unwrap_or(Val::Ref(0)); let fnobj = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let prev = vm.invoke_virtual(r, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if prev.as_ref() != 0 { return Ok(prev); }
    if fnobj == 0 { return Ok(Val::Ref(0)); }
    let nv = vm.invoke_virtual(fnobj, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    if nv.as_ref() != 0 { let _ = vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, nv]); }
    Ok(nv)
}

fn ts_state(vm: &Vm, r: u32) -> (i32, u32) {
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    (size, data)
}
fn ts_cmp(vm: &mut Vm, r: u32, a: Val, b: Val) -> i32 {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return 0; }
    let cmp = match vm.get_instance_field(r, "comparator") { Ok(Val::Ref(c)) => c, _ => 0 };
    if cmp != 0 {
        if let Ok(v) = vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[a, b]) { return v.as_int(); }
    }
    if ar == 0 { return -1; }
    if br == 0 { return 1; }
    if let (Some(x), Some(y)) = (vm.str_of(ar).map(String::from), vm.str_of(br).map(String::from)) { return match x.cmp(&y) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Equal => 0, core::cmp::Ordering::Greater => 1 }; }
    for m in ["compareTo(Ljava/lang/Object;)I", "compareTo(Ljava/lang/Object;)I"] {
        if let Ok(v) = vm.invoke_virtual(ar, m, &[b]) { return v.as_int(); }
    }
    // boxed numbers
    let an = match vm.get_instance_field(ar, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    let bn = match vm.get_instance_field(br, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    if an < bn { -1 } else if an > bn { 1 } else { 0 }
}
fn native_ts_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "size", Val::Int(0))?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 8, Val::Ref(0))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn native_ts_init_cmp(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_ts_init(vm, args)?;
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "comparator", c)?;
    Ok(Val::Int(0))
}
fn native_ts_init_coll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_ts_init(vm, args)?;
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    if c.as_ref() != 0 { let _ = vm.invoke_virtual(r, "addAll(Ljava/util/Collection;)Z", &[c]); }
    Ok(Val::Int(0))
}
fn ts_insert(vm: &mut Vm, r: u32, val: Val) -> Result<bool, VmError> {
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    let mut out: Vec<Val> = Vec::with_capacity(size as usize + 1);
    let mut inserted = false;
    for i in 0..(size as usize).min(vals.len()) {
        if !inserted {
            let c = ts_cmp(vm, r, val, vals[i]);
            if c == 0 { return Ok(false); }
            if c < 0 { out.push(val); inserted = true; }
        }
        out.push(vals[i]);
    }
    if !inserted { out.push(val); }
    let arr = vm.alloc_array("[Ljava/lang/Object;", out.len().max(8), Val::Ref(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in out.iter().enumerate() { a[i] = *v; } }
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    vm.set_instance_field(r, "size", Val::Int(out.len() as i32))?;
    Ok(true)
}
fn native_ts_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let v = args.get(1).copied().unwrap_or(Val::Ref(0));
    let added = ts_insert(vm, r, v)?;
    Ok(Val::Int(if added { 1 } else { 0 }))
}
fn native_ts_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let val = args.get(1).copied().unwrap_or(Val::Ref(0));
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    for i in 0..(size as usize).min(vals.len()) {
        if ts_cmp(vm, r, val, vals[i]) == 0 {
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { for k in i..(size as usize) - 1 { a[k] = a[k + 1]; } }
            vm.set_instance_field(r, "size", Val::Int(size - 1))?;
            return Ok(Val::Int(1));
        }
    }
    Ok(Val::Int(0))
}
fn native_ts_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let val = args.get(1).copied().unwrap_or(Val::Ref(0));
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    for i in 0..(size as usize).min(vals.len()) { if ts_cmp(vm, r, val, vals[i]) == 0 { return Ok(Val::Int(1)); } }
    Ok(Val::Int(0))
}
fn ts_get(vm: &Vm, r: u32, idx: i32) -> Val {
    let (size, data) = ts_state(vm, r);
    if data == 0 || idx < 0 || idx >= size { return Val::Ref(0); }
    if let Ok(o) = vm.obj(data) { if let crate::vm::ObjData::Array(ref a) = o.data { if (idx as usize) < a.len() { return a[idx as usize]; } } }
    Val::Ref(0)
}
fn native_ts_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, _) = ts_state(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "first")); }
    Ok(ts_get(vm, r, 0))
}
fn native_ts_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, _) = ts_state(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "last")); }
    Ok(ts_get(vm, r, size - 1))
}
fn native_ts_poll_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, data) = ts_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    let first = ts_get(vm, r, 0);
    if data != 0 { if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { for k in 0..(size as usize) - 1 { a[k] = a[k + 1]; } } }
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(first)
}
fn native_ts_peek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, _) = ts_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    Ok(ts_get(vm, r, 0))
}
fn native_ts_element(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, _) = ts_state(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "PriorityQueue is empty")); }
    Ok(ts_get(vm, r, 0))
}
fn native_pq_init_coll(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_ts_init(vm, args)?;
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    if c.as_ref() != 0 { let _ = vm.invoke_virtual(r, "addAll(Ljava/util/Collection;)Z", &[c]); }
    Ok(Val::Int(0))
}
fn pq_insert(vm: &mut Vm, r: u32, val: Val) -> Result<bool, VmError> {
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    let mut out: Vec<Val> = Vec::with_capacity(size as usize + 1);
    let mut inserted = false;
    for i in 0..(size as usize).min(vals.len()) {
        if !inserted && ts_cmp(vm, r, val, vals[i]) < 0 { out.push(val); inserted = true; }
        out.push(vals[i]);
    }
    if !inserted { out.push(val); }
    let arr = vm.alloc_array("[Ljava/lang/Object;", out.len().max(8), Val::Ref(0))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in out.iter().enumerate() { a[i] = *v; } }
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    vm.set_instance_field(r, "size", Val::Int(out.len() as i32))?;
    Ok(true)
}
fn native_pq_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let v = args.get(1).copied().unwrap_or(Val::Ref(0));
    let added = pq_insert(vm, r, v)?;
    Ok(Val::Int(if added { 1 } else { 0 }))
}
fn native_pq_remove_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let val = args.get(1).copied().unwrap_or(Val::Ref(0));
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    for i in 0..(size as usize).min(vals.len()) {
        if ts_cmp(vm, r, val, vals[i]) == 0 {
            if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { for k in i..(size as usize) - 1 { a[k] = a[k + 1]; } }
            vm.set_instance_field(r, "size", Val::Int(size - 1))?;
            return Ok(Val::Int(1));
        }
    }
    Ok(Val::Int(0))
}
fn native_pq_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let val = args.get(1).copied().unwrap_or(Val::Ref(0));
    let (size, data) = ts_state(vm, r);
    let vals: Vec<Val> = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    for i in 0..(size as usize).min(vals.len()) { if ts_cmp(vm, r, val, vals[i]) == 0 { return Ok(Val::Int(1)); } }
    Ok(Val::Int(0))
}
fn native_ts_poll_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let (size, _) = ts_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    let last = ts_get(vm, r, size - 1);
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(last)
}

fn native_field_get_z(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    Ok(Val::Int(if v.as_int() != 0 { 1 } else { 0 }))
}
fn native_field_set_z(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = Val::Int(if args.get(2).map(|x| x.as_int()).unwrap_or(0) != 0 { 1 } else { 0 });
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}
fn native_field_get_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    Ok(Val::Int(v.as_int()))
}
fn native_field_set_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = Val::Int(args.get(2).map(|x| x.as_int()).unwrap_or(0));
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}
fn native_field_get_l(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    Ok(Val::Long(v.as_long()))
}
fn native_field_set_l(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = Val::Long(args.get(2).map(|x| x.as_long()).unwrap_or(0));
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}
fn native_field_get_f(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    Ok(Val::Float(v.as_float()))
}
fn native_field_set_f(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = Val::Float(args.get(2).map(|x| x.as_float()).unwrap_or(0.0));
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}
fn native_field_get_d(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = if o == 0 { vm.get_static_field(&dc, &n).unwrap_or(Val::Ref(0)) } else { vm.get_instance_field(o, &n).unwrap_or(Val::Ref(0)) };
    Ok(Val::Double(v.as_double()))
}
fn native_field_set_d(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (dc, key) = field_fields(vm, args[0].as_ref());
    let (n, _) = field_parts(&key);
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let v = Val::Double(args.get(2).map(|x| x.as_double()).unwrap_or(0.0));
    if o == 0 { let _ = vm.set_static_field(&dc, &n, v); } else { let _ = vm.set_instance_field(o, &n, v); }
    Ok(Val::Int(0))
}


// ---- runtime annotation support ----
fn ann_defaults_for(vm: &mut Vm, type_desc: &str) -> alloc::collections::BTreeMap<String, crate::dex::EncodedValue> {
    let mut out = alloc::collections::BTreeMap::new();
    let _ = vm.ensure_hierarchy(type_desc);
    let anns = match vm.class_info(type_desc) { Some(c) => c.class_annotations.clone(), None => return out };
    for a in anns {
        if a.type_desc == "Ldalvik/annotation/AnnotationDefault;" {
            for (n, v) in a.elements {
                if n == "value" {
                    if let crate::dex::EncodedValue::Annotation(inner) = v {
                        for (en, ev) in inner.elements { out.insert(en, ev); }
                    }
                }
            }
        }
    }
    out
}

fn ann_value_to_val(vm: &mut Vm, ev: &crate::dex::EncodedValue, typ_hint: &str) -> Val {
    use crate::dex::EncodedValue as EV;
    match ev {
        EV::Int(x) => Val::Int(*x),
        EV::Long(x) => Val::Long(*x),
        EV::Float(x) => Val::Float(*x),
        EV::Double(x) => Val::Double(*x),
        EV::Bool(b) => Val::Int(if *b { 1 } else { 0 }),
        EV::String(s) => { let r = vm.alloc_string(s); Val::Ref(r) }
        EV::Enum(enum_type, name) => {
            // Resolve the enum constant's static field (initialized by <clinit>).
            if vm.ensure_hierarchy(enum_type).is_ok() {
                let _ = vm.ensure_clinit(enum_type);
                if let Ok(v) = vm.get_static_field(enum_type, name) { return v; }
            }
            // Fallback: construct an enum-like object with name field.
            if let Ok(r) = vm.alloc_obj(enum_type) {
                let n = vm.alloc_string(name);
                let _ = vm.set_instance_field(r, "name", Val::Ref(n));
                return Val::Ref(r);
            }
            Val::Ref(0)
        }
        EV::Type(t) => {
            let r = vm.alloc_class_obj(t).unwrap_or(0);
            Val::Ref(r)
        }
        EV::Null => Val::Ref(0),
        EV::Array(items) => {
            let elem_desc = if typ_hint.starts_with('[') { String::from(&typ_hint[1..]) } else { String::from("Ljava/lang/Object;") };
            let arr = vm.alloc_array(typ_hint, items.len(), Val::Ref(0)).unwrap_or(0);
            for (i, it) in items.iter().enumerate() {
                let v = ann_value_to_val(vm, it, &elem_desc);
                if let Ok(o) = vm.obj_mut(arr) { if let crate::vm::ObjData::Array(ref mut a) = o.data { if i < a.len() { a[i] = v; } } }
            }
            Val::Ref(arr)
        }
        EV::Annotation(a) => {
            let r = make_annotation_proxy(vm, a).unwrap_or(0);
            Val::Ref(r)
        }
        EV::Other => Val::Int(0),
    }
}

fn make_annotation_proxy(vm: &mut Vm, ann: &crate::dex::Annotation) -> Result<u32, VmError> {
    use crate::dex::EncodedValue as EV;
    // Determine element types from the annotation interface's methods.
    let mut elem_types: alloc::collections::BTreeMap<String, String> = alloc::collections::BTreeMap::new();
    let _ = vm.ensure_hierarchy(&ann.type_desc);
    if let Some(c) = vm.class_info(&ann.type_desc) {
        for k in c.methods.keys() {
            if let Some(i) = k.find('(') {
                let name = String::from(&k[..i]);
                if let Some(j) = k[i + 1..].find(')') {
                    let ret = String::from(&k[i + 1 + j + 1..]);
                    elem_types.insert(name, ret);
                }
            }
        }
    }
    let defaults = ann_defaults_for(vm, &ann.type_desc);
    let mut map: alloc::collections::BTreeMap<String, Val> = alloc::collections::BTreeMap::new();
    for (name, typ) in elem_types.iter() {
        let ev = ann.elements.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()).or_else(|| defaults.get(name).cloned());
        let v = match ev {
            Some(e) => ann_value_to_val(vm, &e, typ),
            None => Val::default_for(typ),
        };
        map.insert(name.clone(), v);
    }
    // Build the HashMap for the handler.
    let values = vm.alloc_obj("Ljava/util/HashMap;")?;
    vm.invoke_virtual(values, "<init>()V", &[])?;
    for (k, v) in map.iter() {
        let ks = vm.alloc_string(k);
        vm.invoke_virtual(values, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks), *v])?;
    }
    let handler = vm.alloc_obj("Ljava/lang/reflect/AnnotationInvocationHandler;")?;
    let ts = vm.alloc_string(&ann.type_desc);
    vm.set_instance_field(handler, "type", Val::Ref(ts))?;
    vm.set_instance_field(handler, "values", Val::Ref(values))?;
    // Create proxy implementing the annotation interface.
    let mut name = String::from("L$Proxy;");
    let base = ann.type_desc.trim_start_matches('L').trim_end_matches(';').replace('/', "$");
    name = alloc::format!("Ljava/lang/reflect/Proxy${}$Proxy;", base);
    if !vm.proxy_classes.contains_key(&name) {
        vm.reg_class(&name, Some("Ljava/lang/reflect/Proxy;"), &[ann.type_desc.as_str()], ACC_PUBLIC | ACC_FINAL);
        let _ = vm.ensure_hierarchy(&name);
        vm.proxy_classes.insert(name.clone(), alloc::vec![ann.type_desc.clone()]);
    }
    let obj = vm.alloc_obj(&name)?;
    vm.set_instance_field(obj, "h", Val::Ref(handler))?;
    Ok(obj)
}

/// Dispatch a method call on an annotation proxy (AnnotationInvocationHandler).
pub fn annotation_proxy_invoke(vm: &mut Vm, _recv: u32, handler: u32, key: &str) -> Result<Val, VmError> {
    let type_desc = match vm.get_instance_field(handler, "type") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let values = match vm.get_instance_field(handler, "values") { Ok(Val::Ref(v)) => v, _ => 0 };
    let name = key.split('(').next().unwrap_or(key);
    match name {
        "annotationType" => { let r = vm.alloc_class_obj(&type_desc)?; return Ok(Val::Ref(r)); }
        "toString" => {
            let mut s = String::from("@");
            s.push_str(&type_desc);
            let ks = vm.alloc_string("()");
            let _ = ks;
            let r = vm.alloc_string(&s); return Ok(Val::Ref(r));
        }
        "hashCode" => {
            let mut h: i32 = 0;
            if values != 0 {
                if let Ok(Val::Int(sz)) = vm.get_instance_field(values, "size") {
                    for i in 0..sz {
                        let ks = vm.alloc_string(&alloc::format!("{}", i));
                        let _ = ks;
                    }
                }
            }
            return Ok(Val::Int(h));
        }
        "equals" => { return Ok(Val::Int(0)); }
        _ => {}
    }
    if values != 0 {
        let ks = vm.alloc_string(name);
        let r = vm.invoke_virtual(values, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[Val::Ref(ks)])?;
        if r.as_ref() != 0 { return Ok(r); }
    }
    // Fall back to default value based on return descriptor.
    if let Some(i) = key.find(')') {
        let ret = &key[i + 1..];
        return Ok(match ret {
            "V" => Val::Int(0),
            "Z" | "B" | "C" | "S" | "I" => Val::Int(0),
            "J" => Val::Long(0),
            "F" => Val::Float(0.0),
            "D" => Val::Double(0.0),
            _ => Val::Ref(0),
        });
    }
    Ok(Val::Ref(0))
}

fn anns_to_array(vm: &mut Vm, anns: &[crate::dex::Annotation]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/annotation/Annotation;", anns.len(), Val::Ref(0))?;
    for (i, a) in anns.iter().enumerate() {
        let p = make_annotation_proxy(vm, a)?;
        if let crate::vm::ObjData::Array(ref mut arrv) = vm.obj_mut(arr)?.data { arrv[i] = Val::Ref(p); }
    }
    Ok(Val::Ref(arr))
}
fn anns_find(vm: &mut Vm, anns: &[crate::dex::Annotation], want: &str) -> Result<Val, VmError> {
    for a in anns.iter() {
        if a.type_desc == want {
            let p = make_annotation_proxy(vm, a)?;
            return Ok(Val::Ref(p));
        }
    }
    Ok(Val::Ref(0))
}
fn class_desc_arg(vm: &Vm, args: &[Val]) -> String {
    vm.class_obj_desc(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default()
}
fn native_class_get_annotations(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let _ = vm.ensure_hierarchy(&desc);
    let anns = vm.class_info(&desc).map(|c| c.class_annotations.clone()).unwrap_or_default();
    // only runtime-visible annotations are returned by reflection
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_to_array(vm, &vis)
}
fn native_class_get_annotation(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    let want = class_desc_arg(vm, args);
    let _ = vm.ensure_hierarchy(&desc);
    let anns = vm.class_info(&desc).map(|c| c.class_annotations.clone()).unwrap_or_default();
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_find(vm, &vis, &want)
}
fn native_class_is_annotation_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = native_class_get_annotation(vm, args)?;
    Ok(Val::Int(if r.as_ref() != 0 { 1 } else { 0 }))
}
fn method_anns_of(vm: &mut Vm, r: u32) -> Vec<crate::dex::Annotation> {
    let (dc, key) = method_fields(vm, r);
    let _ = vm.ensure_hierarchy(&dc);
    vm.class_info(&dc).and_then(|c| c.method_annotations.get(&key).cloned()).unwrap_or_default()
}
fn native_method_get_annotations(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let anns = method_anns_of(vm, args[0].as_ref());
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_to_array(vm, &vis)
}
fn native_method_get_annotation(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let want = class_desc_arg(vm, args);
    let anns = method_anns_of(vm, args[0].as_ref());
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_find(vm, &vis, &want)
}
fn native_method_is_annotation_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = native_method_get_annotation(vm, args)?;
    Ok(Val::Int(if r.as_ref() != 0 { 1 } else { 0 }))
}
fn field_anns_of(vm: &mut Vm, r: u32) -> Vec<crate::dex::Annotation> {
    let (dc, key) = field_fields(vm, r);
    let (name, _) = field_parts(&key);
    let _ = vm.ensure_hierarchy(&dc);
    vm.class_info(&dc).and_then(|c| c.field_annotations.get(&name).cloned()).unwrap_or_default()
}
fn native_field_get_annotations(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let anns = field_anns_of(vm, args[0].as_ref());
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_to_array(vm, &vis)
}
fn native_field_get_annotation(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let want = class_desc_arg(vm, args);
    let anns = field_anns_of(vm, args[0].as_ref());
    let vis: Vec<crate::dex::Annotation> = anns.into_iter().filter(|a| a.visibility == 1).collect();
    anns_find(vm, &vis, &want)
}
fn native_field_is_annotation_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = native_field_get_annotation(vm, args)?;
    Ok(Val::Int(if r.as_ref() != 0 { 1 } else { 0 }))
}

// ---- sun.misc.Unsafe ----
fn native_one(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let _ = vm; Ok(Val::Int(1)) }
fn unsafe_field_name(vm: &Vm, offset: i64) -> Option<String> {
    if offset <= 0 { return None; }
    let idx = (offset / 8 - 1) as usize;
    vm.unsafe_fields.get(idx).map(|(_, name)| name.clone())
}
fn unsafe_field_value(vm: &Vm, obj: u32, offset: i64) -> Val {
    // Array element access: the desugared j$.util.concurrent classes use
    // Unsafe.getObjectVolatile(array, baseOffset + index*scale) with
    // arrayBaseOffset=0 and arrayIndexScale=1 in our stub, so the byte offset
    // is the element index.
    if obj != 0 {
        if let Ok(o) = vm.obj(obj) {
            if let crate::vm::ObjData::Array(a) = &o.data {
                let idx = offset.max(0) as usize;
                return if idx < a.len() { a[idx] } else { Val::Int(0) };
            }
        }
    }
    if let Some(name) = unsafe_field_name(vm, offset) {
        if let Ok(v) = vm.get_instance_field(obj, &name) { return v; }
    }
    Val::Int(0)
}
/// Set an array element if `obj` is an array; returns true when handled.
fn unsafe_array_set(vm: &mut Vm, obj: u32, offset: i64, val: Val) -> bool {
    if obj == 0 { return false; }
    let is_arr = matches!(vm.obj(obj), Ok(o) if matches!(o.data, crate::vm::ObjData::Array(_)));
    if !is_arr { return false; }
    let idx = offset.max(0) as usize;
    if let Ok(o) = vm.obj_mut(obj) {
        if let crate::vm::ObjData::Array(a) = &mut o.data {
            if idx < a.len() { a[idx] = val; }
        }
    }
    true
}
fn native_unsafe_field_offset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let (dc, key) = field_fields(vm, f);
    let (name, _) = field_parts(&key);
    if let Some(pos) = vm.unsafe_fields.iter().position(|(c, n)| c == &dc && n == &name) {
        return Ok(Val::Long(((pos as i64) + 1) * 8));
    }
    vm.unsafe_fields.push((dc, name));
    Ok(Val::Long((vm.unsafe_fields.len() as i64) * 8))
}
fn native_unsafe_get_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Ref(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let v = unsafe_field_value(vm, obj, off);
    Ok(match v { Val::Int(0) => Val::Ref(0), other => other })
}
fn native_unsafe_put_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Int(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let val = args.get(3).copied().unwrap_or(Val::Ref(0));
    let val = if matches!(val, Val::Int(0)) { Val::Ref(0) } else { val };
    if unsafe_array_set(vm, obj, off, val) { return Ok(Val::Int(0)); }
    if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, val); }
    Ok(Val::Int(0))
}
fn native_unsafe_get_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Int(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    Ok(Val::Int(unsafe_field_value(vm, obj, off).as_int()))
}
fn native_unsafe_put_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Int(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let val = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    if unsafe_array_set(vm, obj, off, Val::Int(val)) { return Ok(Val::Int(0)); }
    if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, Val::Int(val)); }
    Ok(Val::Int(0))
}
fn native_unsafe_get_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Long(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let v = unsafe_field_value(vm, obj, off);
    Ok(match v { Val::Long(x) => Val::Long(x), Val::Int(x) => Val::Long(x as i64), Val::Double(x) => Val::Long(x.to_bits() as i64), _ => Val::Long(0) })
}
fn native_unsafe_put_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if obj == 0 { return Ok(Val::Int(0)); }
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let val = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    if unsafe_array_set(vm, obj, off, Val::Long(val)) { return Ok(Val::Int(0)); }
    if let Some(name) = unsafe_field_name(vm, off) {
        // preserve Double fields if the stored value was a Double constant
        let cur = vm.get_instance_field(obj, &name).unwrap_or(Val::Int(0));
        let nv = match cur { Val::Double(_) => Val::Double(f64::from_bits(val as u64)), _ => Val::Long(val) };
        let _ = vm.set_instance_field(obj, &name, nv);
    }
    Ok(Val::Int(0))
}
fn unsafe_same(a: Val, b: Val) -> bool {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar != 0 || br != 0 { return ar == br; }
    // both null-ish
    matches!(a, Val::Ref(_) | Val::Int(0)) && matches!(b, Val::Ref(_) | Val::Int(0))
}
fn native_unsafe_cas_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let expect = args.get(3).copied().unwrap_or(Val::Ref(0));
    let update = args.get(4).copied().unwrap_or(Val::Ref(0));
    let cur = unsafe_field_value(vm, obj, off);
    if unsafe_same(cur, expect) {
        let nv = if matches!(update, Val::Int(0)) { Val::Ref(0) } else { update };
        if unsafe_array_set(vm, obj, off, nv) { return Ok(Val::Int(1)); }
        if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, nv); }
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_unsafe_cas_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let expect = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let update = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let cur = unsafe_field_value(vm, obj, off).as_int();
    if cur == expect {
        if unsafe_array_set(vm, obj, off, Val::Int(update)) { return Ok(Val::Int(1)); }
        if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, Val::Int(update)); }
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_unsafe_cas_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let expect = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    let update = args.get(4).map(|v| v.as_long()).unwrap_or(0);
    let cur = unsafe_field_value(vm, obj, off).as_long();
    if cur == expect {
        if unsafe_array_set(vm, obj, off, Val::Long(update)) { return Ok(Val::Int(1)); }
        if let Some(name) = unsafe_field_name(vm, off) {
            let old = vm.get_instance_field(obj, &name).unwrap_or(Val::Int(0));
            let nv = match old { Val::Double(_) => Val::Double(f64::from_bits(update as u64)), _ => Val::Long(update) };
            let _ = vm.set_instance_field(obj, &name, nv);
        }
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_unsafe_get_set_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let update = args.get(3).copied().unwrap_or(Val::Ref(0));
    let cur = unsafe_field_value(vm, obj, off);
    let nv = if matches!(update, Val::Int(0)) { Val::Ref(0) } else { update };
    if !unsafe_array_set(vm, obj, off, nv) {
        if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, nv); }
    }
    let cur = if matches!(cur, Val::Int(0)) { Val::Ref(0) } else { cur };
    Ok(cur)
}
fn native_unsafe_get_add_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let delta = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let cur = unsafe_field_value(vm, obj, off).as_int();
    if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, Val::Int(cur.wrapping_add(delta))); }
    Ok(Val::Int(cur))
}
fn native_unsafe_get_set_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let update = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let cur = unsafe_field_value(vm, obj, off).as_int();
    if let Some(name) = unsafe_field_name(vm, off) { let _ = vm.set_instance_field(obj, &name, Val::Int(update)); }
    Ok(Val::Int(cur))
}

// ---- AtomicLongArray / AtomicIntegerArray ----
fn ala_arr(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "array") { Ok(Val::Ref(a)) => a, _ => 0 }
}
fn arr_long_get(vm: &Vm, arr: u32, i: i32) -> Result<i64, VmError> {
    if let crate::vm::ObjData::Array(ref a) = vm.obj(arr)?.data {
        if i >= 0 && (i as usize) < a.len() { return Ok(a[i as usize].as_long()); }
    }
    Ok(0)
}
fn arr_long_set(vm: &mut Vm, arr: u32, i: i32, v: i64) -> Result<(), VmError> {
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        if i >= 0 && (i as usize) < a.len() { a[i as usize] = Val::Long(v); }
    }
    Ok(())
}
fn arr_int_get(vm: &Vm, arr: u32, i: i32) -> Result<i32, VmError> {
    if let crate::vm::ObjData::Array(ref a) = vm.obj(arr)?.data {
        if i >= 0 && (i as usize) < a.len() { return Ok(a[i as usize].as_int()); }
    }
    Ok(0)
}
fn arr_int_set(vm: &mut Vm, arr: u32, i: i32, v: i32) -> Result<(), VmError> {
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        if i >= 0 && (i as usize) < a.len() { a[i as usize] = Val::Int(v); }
    }
    Ok(())
}
fn native_ala_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let a = vm.alloc_array("[J", n, Val::Long(0))?;
    vm.set_instance_field(r, "array", Val::Ref(a))?;
    Ok(Val::Int(0))
}
fn native_ala_init_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let src = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = match vm.obj(src)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    let a = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
    for (i, v) in vals.iter().enumerate() { arr_long_set(vm, a, i as i32, v.as_long())?; }
    vm.set_instance_field(r, "array", Val::Ref(a))?;
    Ok(Val::Int(0))
}
fn native_ala_len(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let n = if a != 0 { match vm.obj(a)?.data { crate::vm::ObjData::Array(ref v) => v.len() as i32, _ => 0 } } else { 0 };
    Ok(Val::Int(n))
}
fn native_ala_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Long(arr_long_get(vm, a, i)?))
}
fn native_ala_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    arr_long_set(vm, a, i, v)?;
    Ok(Val::Int(0))
}
fn native_ala_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let cur = arr_long_get(vm, a, i)?;
    arr_long_set(vm, a, i, v)?;
    Ok(Val::Long(cur))
}
fn native_ala_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let expect = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let update = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    let cur = arr_long_get(vm, a, i)?;
    if cur == expect { arr_long_set(vm, a, i, update)?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_ala_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let n = arr_long_get(vm, a, i)?.wrapping_add(1);
    arr_long_set(vm, a, i, n)?;
    Ok(Val::Long(n))
}
fn native_ala_get_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let cur = arr_long_get(vm, a, i)?;
    arr_long_set(vm, a, i, cur.wrapping_add(1))?;
    Ok(Val::Long(cur))
}
fn native_ala_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let n = arr_long_get(vm, a, i)?.wrapping_sub(1);
    arr_long_set(vm, a, i, n)?;
    Ok(Val::Long(n))
}
fn native_ala_get_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let d = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let cur = arr_long_get(vm, a, i)?;
    arr_long_set(vm, a, i, cur.wrapping_add(d))?;
    Ok(Val::Long(cur))
}
fn native_ala_add_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let d = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let n = arr_long_get(vm, a, i)?.wrapping_add(d);
    arr_long_set(vm, a, i, n)?;
    Ok(Val::Long(n))
}
fn native_ala_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ala_arr(vm, args[0].as_ref());
    let vals: Vec<i64> = if a != 0 { match vm.obj(a)?.data { crate::vm::ObjData::Array(ref v) => v.iter().map(|x| x.as_long()).collect(), _ => Vec::new() } } else { Vec::new() };
    let mut s = String::from("[");
    for (i, v) in vals.iter().enumerate() { if i > 0 { s.push_str(", "); } s.push_str(&alloc::format!("{}", v)); }
    s.push(']');
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn aia_arr(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "array") { Ok(Val::Ref(a)) => a, _ => 0 }
}
fn native_aia_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let a = vm.alloc_array("[I", n, Val::Int(0))?;
    vm.set_instance_field(r, "array", Val::Ref(a))?;
    Ok(Val::Int(0))
}
fn native_aia_init_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let src = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = match vm.obj(src)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    let a = vm.alloc_array("[I", vals.len(), Val::Int(0))?;
    for (i, v) in vals.iter().enumerate() { arr_int_set(vm, a, i as i32, v.as_int())?; }
    vm.set_instance_field(r, "array", Val::Ref(a))?;
    Ok(Val::Int(0))
}
fn native_aia_len(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let n = if a != 0 { match vm.obj(a)?.data { crate::vm::ObjData::Array(ref v) => v.len() as i32, _ => 0 } } else { 0 };
    Ok(Val::Int(n))
}
fn native_aia_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(arr_int_get(vm, a, i)?))
}
fn native_aia_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    arr_int_set(vm, a, i, v)?;
    Ok(Val::Int(0))
}
fn native_aia_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let v = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let cur = arr_int_get(vm, a, i)?;
    arr_int_set(vm, a, i, v)?;
    Ok(Val::Int(cur))
}
fn native_aia_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let expect = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let update = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let cur = arr_int_get(vm, a, i)?;
    if cur == expect { arr_int_set(vm, a, i, update)?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_aia_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let n = arr_int_get(vm, a, i)?.wrapping_add(1);
    arr_int_set(vm, a, i, n)?;
    Ok(Val::Int(n))
}
fn native_aia_get_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let cur = arr_int_get(vm, a, i)?;
    arr_int_set(vm, a, i, cur.wrapping_add(1))?;
    Ok(Val::Int(cur))
}
fn native_aia_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let n = arr_int_get(vm, a, i)?.wrapping_sub(1);
    arr_int_set(vm, a, i, n)?;
    Ok(Val::Int(n))
}
fn native_aia_get_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let d = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let cur = arr_int_get(vm, a, i)?;
    arr_int_set(vm, a, i, cur.wrapping_add(d))?;
    Ok(Val::Int(cur))
}
fn native_aia_add_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = aia_arr(vm, args[0].as_ref());
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let d = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let n = arr_int_get(vm, a, i)?.wrapping_add(d);
    arr_int_set(vm, a, i, n)?;
    Ok(Val::Int(n))
}

fn sys_prop_str(vm: &mut Vm, key: &str) -> Option<String> {
    if let Some(v) = vm.sys_props.get(key) { return Some(v.clone()); }
    let v: &str = match key {
        "os.name" => "Android", "os.version" => "15", "line.separator" => "\n",
        "java.vm.name" => "Dalvik", "file.separator" => "/", "path.separator" => ":",
        "user.language" => "en", "user.country" => "US", "user.dir" => "/",
        "java.io.tmpdir" => "/tmp", "user.home" => "/", "user.name" => "u0_a0",
        "java.vendor" => "The Android Project", "java.vm.vendor" => "The Android Project",
        "java.specification.version" => "17", "java.class.version" => "61.0",
        "java.runtime.version" => "17.0.0", "java.ext.dirs" => "", "java.class.path" => ".",
        "java.library.path" => "/vendor/lib:/system/lib", "os.arch" => "aarch64",
        "java.vm.version" => "2.1.0", "java.version" => "17",
        _ => "",
    };
    if v.is_empty() { None } else { Some(String::from(v)) }
}
fn native_boolean_get_boolean(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let v = sys_prop_str(vm, &k).unwrap_or_default();
    Ok(Val::Int(if v.eq_ignore_ascii_case("true") { 1 } else { 0 }))
}
fn native_integer_get_integer(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match sys_prop_str(vm, &k).and_then(|s| s.parse::<i32>().ok()) {
        Some(n) => Ok(Val::Ref(native_integer_value_of(vm, &[Val::Int(n)])?.as_ref())),
        None => Ok(Val::Ref(0)),
    }
}
fn native_integer_get_integer_def(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let def = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let n = sys_prop_str(vm, &k).and_then(|s| s.parse::<i32>().ok()).unwrap_or(def);
    Ok(Val::Ref(native_integer_value_of(vm, &[Val::Int(n)])?.as_ref()))
}


fn native_ad_get_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, _) = al_state(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "ArrayDeque empty")); }
    native_ad_peek(vm, args)
}
fn native_ad_get_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "ArrayDeque empty")); }
    if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { Ok(a[(size - 1) as usize]) } else { Ok(Val::Ref(0)) }
}
