//! Rust `java.*` builtin classes for the andrulator VM.
//!
//! Every class here is registered as a normal DEX-visible class with fields
//! and method signatures; the method bodies are Rust functions.  No Java
//! sources and no OpenJDK/libcore code are involved.

use alloc::string::String;
use alloc::vec::Vec;

use crate::vm::{NativeFn, Val, Vm, VmError};

pub const ACC_PUBLIC: u32 = 0x0001;
pub const ACC_STATIC: u32 = 0x0008;
pub const ACC_NATIVE: u32 = 0x0100;
pub const ACC_FINAL: u32 = 0x0010;
pub const ACC_INTERFACE: u32 = 0x0200;
pub const ACC_ABSTRACT: u32 = 0x0400;

pub fn register_builtins(vm: &mut Vm) {
    crate::javautil::register(vm);
    crate::javautil::register_map_helpers(vm);
    // java.lang.Object
    vm.reg_class("Ljava/lang/Object;", None, &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/Object;", "<init>", "()V", ACC_PUBLIC, native_noop);

    // java.lang.String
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
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_exc_init_msg);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_exc_init_msg);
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
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(C)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_char);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Z)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_bool);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(J)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_long);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(F)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_float);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(D)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_double);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_seq);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "()V", ACC_PUBLIC, native_sb_new);
    vm.reg_method("Ljava/lang/StringBuilder;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_sb_new_with_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_string);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/StringBuilder;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_object);
    vm.reg_method("Ljava/lang/StringBuilder;", "append", "(I)Ljava/lang/StringBuilder;", ACC_PUBLIC, native_sb_append_int);
    vm.reg_method("Ljava/lang/StringBuilder;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_sb_to_string);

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
    vm.reg_method("Ljava/lang/Integer;", "hashCode", "()I", ACC_PUBLIC, native_integer_hash);
    vm.reg_method("Ljava/lang/Integer;", "numberOfLeadingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_nlz);
    vm.reg_method("Ljava/lang/Integer;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_integer_equals);
    vm.reg_method("Ljava/lang/Integer;", "numberOfTrailingZeros", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_ntz);
    vm.reg_method("Ljava/lang/Integer;", "bitCount", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_bit_count);
    vm.reg_method("Ljava/lang/Integer;", "compare", "(II)I", ACC_PUBLIC | ACC_STATIC, native_integer_compare);
    vm.reg_method("Ljava/lang/Integer;", "hashCode", "(I)I", ACC_PUBLIC | ACC_STATIC, native_integer_identity_int);
    vm.reg_method("Ljava/lang/Integer;", "parseInt", "(Ljava/lang/String;)I", ACC_PUBLIC | ACC_STATIC, native_integer_parse_int);
    vm.reg_method("Ljava/lang/Long;", "numberOfLeadingZeros", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_nlz);
    vm.reg_method("Ljava/lang/Long;", "numberOfTrailingZeros", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_ntz);
    vm.reg_method("Ljava/lang/Long;", "bitCount", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_bit_count);
    vm.reg_method("Ljava/lang/Long;", "compare", "(JJ)I", ACC_PUBLIC | ACC_STATIC, native_long_compare);
    vm.reg_method("Ljava/lang/Long;", "hashCode", "(J)I", ACC_PUBLIC | ACC_STATIC, native_long_hash);

    vm.reg_class("Ljava/lang/Long;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Long;", "value", "J");
    vm.reg_method("Ljava/lang/Long;", "<init>", "(J)V", ACC_PUBLIC, native_long_init);
    vm.reg_method("Ljava/lang/Long;", "longValue", "()J", ACC_PUBLIC, native_long_long_value);
    vm.reg_method("Ljava/lang/Long;", "intValue", "()I", ACC_PUBLIC, native_long_int_value);
    vm.reg_method("Ljava/lang/Long;", "floatValue", "()F", ACC_PUBLIC, native_long_float_value);
    vm.reg_method("Ljava/lang/Long;", "doubleValue", "()D", ACC_PUBLIC, native_long_double_value);
    vm.reg_method("Ljava/lang/Long;", "valueOf", "(J)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_value_of);
    vm.reg_method("Ljava/lang/Long;", "toString", "(J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_long_to_string);

    vm.reg_class("Ljava/lang/Boolean;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Boolean;", "value", "Z");
    vm.reg_method("Ljava/lang/Boolean;", "<init>", "(Z)V", ACC_PUBLIC, native_boolean_init);
    vm.reg_method("Ljava/lang/Boolean;", "booleanValue", "()Z", ACC_PUBLIC, native_boolean_value);
    vm.reg_method("Ljava/lang/Boolean;", "valueOf", "(Z)Ljava/lang/Boolean;", ACC_PUBLIC | ACC_STATIC, native_boolean_value_of);
    vm.reg_method("Ljava/lang/Boolean;", "toString", "(Z)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_boolean_to_string);
    vm.reg_method("Ljava/lang/Boolean;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_boolean_to_string_inst);
    vm.reg_method("Ljava/lang/Boolean;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;", ACC_PUBLIC | ACC_STATIC, native_boolean_value_of_string);
    vm.reg_method("Ljava/lang/Boolean;", "parseBoolean", "(Ljava/lang/String;)Z", ACC_PUBLIC | ACC_STATIC, native_boolean_parse);
    vm.reg_method("Ljava/lang/Boolean;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_boolean_equals);
    vm.reg_method("Ljava/lang/Boolean;", "hashCode", "()I", ACC_PUBLIC, native_boolean_hash);

    vm.reg_class("Ljava/lang/Character;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Character;", "value", "C");
    vm.reg_method("Ljava/lang/Character;", "<init>", "(C)V", ACC_PUBLIC, native_char_init);
    vm.reg_method("Ljava/lang/Character;", "charValue", "()C", ACC_PUBLIC, native_char_value);
    vm.reg_method("Ljava/lang/Character;", "valueOf", "(C)Ljava/lang/Character;", ACC_PUBLIC | ACC_STATIC, native_char_value_of);
    vm.reg_method("Ljava/lang/Character;", "toString", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_char_to_string);
    vm.reg_method("Ljava/lang/Character;", "hashCode", "()I", ACC_PUBLIC, native_char_hash);

    vm.reg_class("Ljava/lang/Float;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Float;", "value", "F");
    vm.reg_method("Ljava/lang/Float;", "<init>", "(F)V", ACC_PUBLIC, native_float_init);
    vm.reg_method("Ljava/lang/Float;", "floatValue", "()F", ACC_PUBLIC, native_float_value);
    vm.reg_method("Ljava/lang/Float;", "valueOf", "(F)Ljava/lang/Float;", ACC_PUBLIC | ACC_STATIC, native_float_value_of);
    vm.reg_method("Ljava/lang/Float;", "toString", "(F)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_float_to_string);
    vm.reg_method("Ljava/lang/Float;", "floatToRawIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "floatToIntBits", "(F)I", ACC_PUBLIC | ACC_STATIC, native_float_to_bits);
    vm.reg_method("Ljava/lang/Float;", "intBitsToFloat", "(I)F", ACC_PUBLIC | ACC_STATIC, native_bits_to_float);
    vm.reg_method("Ljava/lang/Float;", "isNaN", "(F)Z", ACC_PUBLIC | ACC_STATIC, native_float_is_nan);
    vm.reg_method("Ljava/lang/Float;", "compare", "(FF)I", ACC_PUBLIC | ACC_STATIC, native_float_compare);

    vm.reg_class("Ljava/lang/Double;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Double;", "value", "D");
    vm.reg_method("Ljava/lang/Double;", "<init>", "(D)V", ACC_PUBLIC, native_double_init);
    vm.reg_method("Ljava/lang/Double;", "doubleValue", "()D", ACC_PUBLIC, native_double_value);
    vm.reg_method("Ljava/lang/Double;", "valueOf", "(D)Ljava/lang/Double;", ACC_PUBLIC | ACC_STATIC, native_double_value_of);
    vm.reg_method("Ljava/lang/Double;", "toString", "(D)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_double_to_string);
    vm.reg_method("Ljava/lang/Double;", "doubleToRawLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, native_double_to_bits);
    vm.reg_method("Ljava/lang/Double;", "doubleToLongBits", "(D)J", ACC_PUBLIC | ACC_STATIC, native_double_to_bits);
    vm.reg_method("Ljava/lang/Double;", "longBitsToDouble", "(J)D", ACC_PUBLIC | ACC_STATIC, native_bits_to_double);
    vm.reg_method("Ljava/lang/Double;", "isNaN", "(D)Z", ACC_PUBLIC | ACC_STATIC, native_double_is_nan);
    vm.reg_method("Ljava/lang/Double;", "compare", "(DD)I", ACC_PUBLIC | ACC_STATIC, native_double_compare);

    // java.lang.Class
    vm.reg_class("Ljava/lang/Class;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Class;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/Class;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "getSimpleName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_simple_name);
    vm.reg_method("Ljava/lang/Class;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_class_to_string);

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
    ] {
        vm.reg_method("Ljava/util/Collection;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
        vm.reg_method("Ljava/util/List;", m, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }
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
    vm.reg_method("Ljava/util/ArrayList;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/ArrayList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_method("Ljava/util/ArrayList;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_al_to_array);
    vm.reg_method("Ljava/util/ArrayList;", "add", "(ILjava/lang/Object;)V", ACC_PUBLIC, native_al_add_at);
    vm.reg_method("Ljava/util/ArrayList;", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_al_set);
    vm.reg_method("Ljava/util/ArrayList;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_remove_obj);
    vm.reg_method("Ljava/util/ArrayList;", "addAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_add_all);
    vm.reg_method("Ljava/util/ArrayList;", "containsAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC, native_al_contains_all);
    vm.reg_method("Ljava/util/ArrayList;", "listIterator", "()Ljava/util/ListIterator;", ACC_PUBLIC, native_al_iterator);
    vm.reg_method("Ljava/util/ArrayList;", "subList", "(II)Ljava/util/List;", ACC_PUBLIC, native_al_sub_list);
    vm.reg_method("Ljava/util/ArrayList;", "sort", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_al_sort);
    vm.reg_method("Ljava/util/ArrayList;", "hashCode", "()I", ACC_PUBLIC, native_al_hash);
    vm.reg_method("Ljava/util/ArrayList;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_al_tostring);
    // abstract/interface view of ArrayList methods for static type List calls is virtual dispatch; add interface defs above.
    // java.util.Arrays.asList(Object[])
    vm.reg_class("Ljava/util/Arrays;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Arrays;", "asList", "([Ljava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_arrays_as_list);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_of);

    // java.util.ArrayList$Itr (iterator)
    vm.reg_class("Ljava/util/ArrayList$Itr;", Some("Ljava/lang/Object;"), &["Ljava/util/Iterator;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "list", "Ljava/util/ArrayList;");
    vm.reg_inst_field("Ljava/util/ArrayList$Itr;", "index", "I");
    vm.reg_method("Ljava/util/ArrayList$Itr;", "<init>", "(Ljava/util/ArrayList;)V", ACC_PUBLIC, native_it_new);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "hasNext", "()Z", ACC_PUBLIC, native_it_has_next);
    vm.reg_method("Ljava/util/ArrayList$Itr;", "next", "()Ljava/lang/Object;", ACC_PUBLIC, native_it_next);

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
fn native_al_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "size", Val::Int(0))?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 8, Val::Ref(0))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn native_al_new_collection(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_al_new(vm, args)?;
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
    let (size, data) = al_state(vm, r);
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if i < 0 || i >= size { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "ArrayList.get")); }
    if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { Ok(a[i as usize]) } else { Ok(Val::Ref(0)) }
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
        let vr = v.as_ref();
        if vr == needle { return Ok(Val::Int(i)); }
        if vr != 0 && needle != 0 {
            if vm.str_of(vr).is_some() && vm.str_of(vr) == vm.str_of(needle) { return Ok(Val::Int(i)); }
        }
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
    Ok(Val::Int(0))
}
fn it_list(vm: &Vm, r: u32) -> (u32, i32) {
    let list = match vm.get_instance_field(r, "list") { Ok(Val::Ref(l)) => l, _ => 0 };
    let index = match vm.get_instance_field(r, "index") { Ok(Val::Int(i)) => i, _ => 0 };
    (list, index)
}
fn native_it_has_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (list, index) = it_list(vm, args[0].as_ref());
    let (size, _) = al_state(vm, list);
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
fn native_al_sub_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (size, data) = al_state(vm, r);
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0).min(size);
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(from).min(size);
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let n = (to - from) as usize;
    let arr = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    for i in 0..n {
        let v = if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { a[(from as usize) + i] } else { Val::Ref(0) };
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = v; }
    }
    vm.set_instance_field(list, "size", Val::Int(n as i32))?;
    vm.set_instance_field(list, "data", Val::Ref(arr))?;
    Ok(Val::Ref(list))
}
fn native_al_sort(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_al_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_al_tostring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = svm_list_size(vm, args[0].as_ref());
    let _ = r;
    let s = String::from("[]");
    let x = vm.alloc_string(&s); Ok(Val::Ref(x))
}
fn svm_list_size(vm: &mut Vm, r: u32) -> i32 { let (s, _) = al_state(vm, r); s }

fn native_it_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (list, index) = it_list(vm, r);
    let (size, data) = al_state(vm, list);
    if index >= size { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "iterator exhausted")); }
    vm.set_instance_field(r, "index", Val::Int(index + 1))?;
    if let crate::vm::ObjData::Array(ref a) = vm.obj(data)?.data { Ok(a[index as usize]) } else { Ok(Val::Ref(0)) }
}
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
fn native_integer_to_string_inst(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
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
fn native_long_ntz(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_long() as u64).trailing_zeros() as i32)) }
fn native_long_bit_count(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int((args[0].as_long() as u64).count_ones() as i32)) }
fn native_long_compare(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_long(); let b = args[1].as_long();
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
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

pub fn register_android_natives(vm: &mut Vm) {
    // `android.*` classes are defined by our own Kotlin framework DEX; here we
    // only register the native hooks their `external` methods resolve to.
    vm.register_native("Landroid/util/Log;", "nativeLog", "(Ljava/lang/String;Ljava/lang/String;)V", native_log_i);
    vm.register_native("Landroid/view/View;", "nativeCreateView", "(II)J", native_create_view);
    vm.register_native("Landroid/view/View;", "nativeRenderView", "(J)I", native_render_view);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawRect", "(JIIII)V", native_draw_rect);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawRectColor", "(JIIIII)V", native_draw_rect_color);
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawCircleColor", "(JIIII)V", native_draw_circle_color);
    vm.register_native("Landroid/graphics/Canvas;", "nativeClearColor", "(JI)V", native_clear_color);
    vm.register_native("Landroid/view/View;", "nativeSetFrame", "(JIIII)V", native_set_frame);
    vm.register_native("Landroid/view/View;", "nativeSetColor", "(JI)V", native_set_color);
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
fn native_draw_circle_color(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let h = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let cx = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let cy = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let rad = args.get(4).map(|v| v.as_int()).unwrap_or(0);
    let c = args.get(5).map(|v| v.as_int()).unwrap_or(0) as u32;
    vm.host.draw_circle_color(h, cx, cy, rad, c);
    Ok(Val::Int(0))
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
pub fn null_host() -> crate::vm::NullHost { crate::vm::NullHost }
