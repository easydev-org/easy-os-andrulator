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
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;J)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long);
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long);
    vm.reg_method("Ljava/lang/Long;", "getLong", "(Ljava/lang/String;Ljava/lang/Long;)Ljava/lang/Long;", ACC_PUBLIC | ACC_STATIC, native_long_get_long2);
    vm.reg_method("Ljava/lang/Long;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_long_equals);
    vm.reg_method("Ljava/lang/Long;", "hashCode", "()I", ACC_PUBLIC, native_long_hash_inst);
    vm.reg_method("Ljava/lang/Long;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_long_to_string_inst);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;)J", ACC_PUBLIC | ACC_STATIC, native_long_parse);
    vm.reg_method("Ljava/lang/Long;", "parseLong", "(Ljava/lang/String;I)J", ACC_PUBLIC | ACC_STATIC, native_long_parse);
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
    vm.reg_method("Ljava/lang/Class;", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", ACC_PUBLIC | ACC_STATIC, native_class_for_name);
    vm.reg_method("Ljava/lang/Class;", "forName", "(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;", ACC_PUBLIC | ACC_STATIC, native_class_for_name2);
    vm.reg_method("Ljava/lang/Class;", "newInstance", "()Ljava/lang/Object;", ACC_PUBLIC, native_class_new_instance);
    vm.reg_method("Ljava/lang/Class;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "getSimpleName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_simple_name);
    vm.reg_method("Ljava/lang/Class;", "getCanonicalName", "()Ljava/lang/String;", ACC_PUBLIC, native_class_get_name);
    vm.reg_method("Ljava/lang/Class;", "isInstance", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_class_is_instance);
    vm.reg_method("Ljava/lang/Class;", "isAssignableFrom", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_class_is_assignable);
    vm.reg_method("Ljava/lang/Class;", "getSuperclass", "()Ljava/lang/Class;", ACC_PUBLIC, native_class_get_superclass);
    vm.reg_method("Ljava/lang/Class;", "isInterface", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isPrimitive", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/Class;", "isArray", "()Z", ACC_PUBLIC, native_class_is_array);
    vm.reg_method("Ljava/lang/Class;", "getComponentType", "()Ljava/lang/Class;", ACC_PUBLIC, native_class_component_type);
    vm.reg_method("Ljava/lang/Class;", "getClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredMethods", "()[Ljava/lang/reflect/Method;", ACC_PUBLIC, native_empty_methods);
    vm.reg_method("Ljava/lang/Class;", "getMethods", "()[Ljava/lang/reflect/Method;", ACC_PUBLIC, native_empty_methods);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", ACC_PUBLIC, native_empty_fields);
    vm.reg_method("Ljava/lang/Class;", "getFields", "()[Ljava/lang/reflect/Field;", ACC_PUBLIC, native_empty_fields);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredClasses", "()[Ljava/lang/Class;", ACC_PUBLIC, native_empty_classes);
    vm.reg_method("Ljava/lang/Class;", "getModifiers", "()I", ACC_PUBLIC, native_integer_identity_int);
    vm.reg_method("Ljava/lang/Class;", "cast", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, jv_identity_arg1);
    vm.reg_method("Ljava/lang/Class;", "getEnumConstants", "()[Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/lang/Class;", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", ACC_PUBLIC, native_abstract);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", ACC_PUBLIC, native_abstract);
    vm.reg_method("Ljava/lang/Class;", "getField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", ACC_PUBLIC, native_abstract);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", ACC_PUBLIC, native_abstract);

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
    vm.reg_method("Ljava/lang/String;", "replace", "(CC)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_char);
    vm.reg_method("Ljava/lang/String;", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_seq);
    vm.reg_method("Ljava/lang/String;", "trim", "()Ljava/lang/String;", ACC_PUBLIC, native_string_trim);
    vm.reg_method("Ljava/lang/String;", "toCharArray", "()[C", ACC_PUBLIC, native_string_to_char_array);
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
    vm.reg_method("Ljava/lang/String;", "intern", "()Ljava/lang/String;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/lang/String;", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_format);
    vm.reg_method("Ljava/lang/String;", "join", "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_join);
    vm.reg_method("Ljava/lang/String;", "valueOf", "(C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_char);
    vm.reg_method("Ljava/lang/String;", "valueOf", "([C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_string_value_of_chars);
    vm.reg_method("Ljava/lang/String;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_string_init_str);
    vm.reg_method("Ljava/lang/String;", "<init>", "([C)V", ACC_PUBLIC, native_string_init_chars);
    vm.reg_method("Ljava/lang/String;", "<init>", "([CII)V", ACC_PUBLIC, native_string_init_chars_range);
    vm.reg_method("Ljava/lang/String;", "<init>", "([B)V", ACC_PUBLIC, native_string_init_bytes);
    vm.reg_method("Ljava/lang/String;", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_seq);
    vm.reg_method("Ljava/lang/String;", "matches", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/lang/String;", "contentEquals", "(Ljava/lang/CharSequence;)Z", ACC_PUBLIC, native_string_content_equals);
    vm.reg_method("Ljava/lang/String;", "regionMatches", "(ILjava/lang/String;II)Z", ACC_PUBLIC, native_string_region_matches);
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
    // Abstract collection hierarchy, deques, concurrent collections and executors.
    vm.reg_class("Ljava/util/AbstractCollection;", Some("Ljava/lang/Object;"), &["Ljava/util/Collection;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractCollection;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/AbstractCollection;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_abstract_coll_to_string);
    vm.reg_class("Ljava/util/AbstractList;", Some("Ljava/util/ArrayList;"), &["Ljava/util/List;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/AbstractList;", "modCount", "I");
    vm.reg_method("Ljava/util/AbstractList;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/AbstractList;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_abstract_list_equals);
    vm.reg_method("Ljava/util/AbstractList;", "hashCode", "()I", ACC_PUBLIC, native_abstract_list_hash);
    vm.reg_method("Ljava/util/AbstractList;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_contains);
    vm.reg_method("Ljava/util/AbstractList;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_class("Ljava/util/AbstractMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractMap;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/AbstractSet;", Some("Ljava/util/AbstractCollection;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/AbstractSet;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/TreeSet;", Some("Ljava/util/AbstractSet;"), &["Ljava/util/Set;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/TreeSet;", "map", "Ljava/util/TreeMap;");
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "(Ljava/util/Comparator;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/TreeSet;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/TreeSet;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/TreeSet;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/TreeSet;", "size", "()I", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/TreeSet;", "isEmpty", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_method("Ljava/util/TreeSet;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_zero);
    vm.reg_class("Ljava/util/TreeMap;", Some("Ljava/util/AbstractMap;"), &["Ljava/util/Map;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/TreeMap;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/lang/StrictMath;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/StrictMath;", "max", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_max);
    vm.reg_method("Ljava/lang/StrictMath;", "min", "(II)I", ACC_PUBLIC | ACC_STATIC, native_math_min);
    vm.reg_method("Ljava/lang/StrictMath;", "abs", "(I)I", ACC_PUBLIC | ACC_STATIC, native_math_abs);
    vm.reg_class("Ljava/lang/Iterable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Enumeration;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/Enumeration;", "hasMoreElements", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_method("Ljava/util/Enumeration;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, jv_null_ref);
    vm.reg_class("Ljava/util/Properties;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Properties;", "<init>", "()V", ACC_PUBLIC, crate::javautil::native_map_init_pub);
    vm.reg_method("Ljava/util/Properties;", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/util/Properties;", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, jv_identity_arg1);
    vm.reg_method("Ljava/util/Properties;", "setProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC, jv_null_ref);
    vm.reg_method("Ljava/util/Properties;", "load", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Properties;", "stringPropertyNames", "()Ljava/util/Set;", ACC_PUBLIC, jv_null_ref);
    vm.reg_class("Ljava/lang/ThreadGroup;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/Module;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/Process;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/ProcessBuilder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/Readable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/Appendable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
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
    vm.reg_method("Ljava/util/ArrayDeque;", "get", "(I)Ljava/lang/Object;", ACC_PUBLIC, native_al_get);
    vm.reg_method("Ljava/util/ArrayDeque;", "size", "()I", ACC_PUBLIC, native_al_size);
    vm.reg_method("Ljava/util/ArrayDeque;", "isEmpty", "()Z", ACC_PUBLIC, native_al_is_empty);
    vm.reg_method("Ljava/util/ArrayDeque;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/ArrayDeque;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_al_iterator);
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
    // concurrent
    vm.reg_class("Ljava/util/concurrent/Executor;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Executor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/ExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Executor;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "shutdown", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_noop);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "isShutdown", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_method("Ljava/util/concurrent/ExecutorService;", "submit", "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;", ACC_PUBLIC | ACC_ABSTRACT, native_submit);
    vm.reg_class("Ljava/util/concurrent/Callable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Callable;", "call", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/Future;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/Future;", "get", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/concurrent/Future;", "cancel", "(Z)Z", ACC_PUBLIC | ACC_ABSTRACT, native_zero);
    vm.reg_method("Ljava/util/concurrent/Future;", "isDone", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_true);
    vm.reg_class("Ljava/util/concurrent/FutureTask;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Future;", "Ljava/lang/Runnable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "<init>", "(Ljava/util/concurrent/Callable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "<init>", "(Ljava/lang/Runnable;Ljava/lang/Object;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "run", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/FutureTask;", "cancel", "(Z)Z", ACC_PUBLIC, native_zero);
    vm.reg_class("Ljava/util/concurrent/TimeUnit;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    for f in ["NANOSECONDS", "MICROSECONDS", "MILLISECONDS", "SECONDS", "MINUTES", "HOURS", "DAYS"] {
        vm.reg_static_field("Ljava/util/concurrent/TimeUnit;", f, "Ljava/util/concurrent/TimeUnit;");
    }
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "<clinit>", "()V", ACC_STATIC, native_timeunit_clinit);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toMillis", "(J)J", ACC_PUBLIC, native_identity_long);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "toNanos", "(J)J", ACC_PUBLIC, native_identity_long);
    vm.reg_method("Ljava/util/concurrent/TimeUnit;", "sleep", "(J)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/ExecutorCompletionService;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/AbstractExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/ScheduledExecutorService;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "shutdown", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ScheduledThreadPoolExecutor;", "schedule", "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", ACC_PUBLIC, native_submit);
    vm.reg_class("Ljava/util/concurrent/ScheduledFuture;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/Future;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/Delayed;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/Executors;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadExecutor", "()Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newFixedThreadPool", "(I)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newCachedThreadPool", "()Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "directExecutor", "()Ljava/util/concurrent/Executor;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newFixedThreadPool", "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_method("Ljava/util/concurrent/Executors;", "newSingleThreadExecutor", "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", ACC_PUBLIC | ACC_STATIC, native_new_executor);
    vm.reg_class("Ljava/util/concurrent/ThreadPoolExecutor;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/ExecutorService;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "execute", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_execute);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "shutdown", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/ThreadPoolExecutor;", "isShutdown", "()Z", ACC_PUBLIC, native_zero);
    vm.reg_class("Ljava/util/concurrent/ConcurrentHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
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
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArrayList;", "clear", "()V", ACC_PUBLIC, native_al_clear);
    vm.reg_class("Ljava/util/concurrent/CopyOnWriteArraySet;", Some("Ljava/lang/Object;"), &["Ljava/util/Set;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/CopyOnWriteArraySet;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/ThreadFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/ThreadFactory;", "newThread", "(Ljava/lang/Runnable;)Ljava/lang/Thread;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/concurrent/RejectedExecutionException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/CancellationException;", Some("Ljava/lang/IllegalStateException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/ExecutionException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/TimeoutException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/CountDownLatch;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "<init>", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "countDown", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/CountDownLatch;", "await", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/concurrent/BlockingQueue;", Some("Ljava/lang/Object;"), &["Ljava/util/Queue;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/concurrent/LinkedBlockingDeque;", Some("Ljava/util/AbstractList;"), &["Ljava/util/Deque;", "Ljava/util/concurrent/BlockingQueue;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "<init>", "()V", ACC_PUBLIC, native_al_new);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "offer", "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z", ACC_PUBLIC, native_al_add);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "poll", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "poll", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
    vm.reg_method("Ljava/util/concurrent/LinkedBlockingDeque;", "take", "()Ljava/lang/Object;", ACC_PUBLIC, native_ad_poll);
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
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicIntegerArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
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
    vm.reg_method("Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", ACC_PROTECTED, native_object_clone);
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
fn native_class_for_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(args.len() - 1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default().replace('.', "/");
    let desc = alloc::format!("L{};", n);
    let r = vm.alloc_class_obj(&desc)?;
    Ok(Val::Ref(r))
}
fn native_class_for_name2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default().replace('.', "/");
    let desc = alloc::format!("L{};", n);
    let r = vm.alloc_class_obj(&desc)?;
    Ok(Val::Ref(r))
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
    Ok(Val::Int(if vm.is_instance_of(&sub, &sup) { 1 } else { 0 }))
}
fn native_class_get_superclass(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.class_obj_desc(args[0].as_ref()).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    let _ = vm.ensure_hierarchy(&desc);
    let sup = vm.superclass_of(&desc);
    match sup {
        Some(s) => { let r = vm.alloc_class_obj(&s)?; Ok(Val::Ref(r)) }
        None => Ok(Val::Ref(0)),
    }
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
    let parts: Vec<&str> = if pat.is_empty() { alloc::vec![s.as_str()] } else { s.split(&pat).collect() };
    let arr = vm.alloc_array("[Ljava/lang/String;", parts.len(), Val::Ref(0))?;
    for (i, p) in parts.iter().enumerate() {
        let sr = vm.alloc_string(p);
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn native_string_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fmt = str_arg(vm, args, 0);
    let r = vm.alloc_string(&fmt); Ok(Val::Ref(r))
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
    let cur = native_ara_get(vm, args)?.as_ref();
    let expect = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if cur == expect { native_ara_set(vm, args)?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_identity_long(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(args.get(1).unwrap_or(&args[0]).as_long())) }
fn native_timeunit_clinit(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    for f in ["NANOSECONDS", "MICROSECONDS", "MILLISECONDS", "SECONDS", "MINUTES", "HOURS", "DAYS"] {
        let v = vm.alloc_obj("Ljava/util/concurrent/TimeUnit;")?;
        vm.set_static_field("Ljava/util/concurrent/TimeUnit;", f, Val::Ref(v))?;
    }
    Ok(Val::Int(0))
}
fn native_true(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_zero(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn jv_null_ref(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn jv_identity_arg1(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.get(1).map(|v| v.as_ref()).unwrap_or(0))) }
fn native_new_executor(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/concurrent/ThreadPoolExecutor;")?; Ok(Val::Ref(r))
}
fn native_execute(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if task != 0 { let _ = vm.invoke_virtual(task, "run()V", &[]); }
    Ok(Val::Int(0))
}
fn native_submit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if task != 0 { let _ = vm.invoke_virtual(task, "run()V", &[]); }
    let r = vm.alloc_obj("Ljava/util/concurrent/FutureTask;")?;
    Ok(Val::Ref(r))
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
    let a = args[0].as_ref();
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if b == 0 { return Ok(Val::Int(0)); }
    let na = al_state(vm, a).0;
    let nb = vm.invoke_virtual(b, "size()I", &[]).map(|v| v.as_int()).unwrap_or(-1);
    Ok(Val::Int(if na == nb { 1 } else { 0 }))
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
    let (size, _) = al_state(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    native_al_remove_at(vm, &[Val::Ref(r), Val::Int(0)])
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

pub const ACC_PROTECTED: u32 = 0x0004;
fn native_object_clone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let data = match vm.obj(r)?.data { crate::vm::ObjData::Array(ref a) => crate::vm::ObjData::Array(a.clone()), _ => crate::vm::ObjData::None };
    let class = vm.obj(r)?.class.clone();
    let fields = vm.obj(r)?.fields.clone();
    vm.objs.push(crate::vm::Obj { class, fields, data });
    Ok(Val::Ref((vm.objs.len()) as u32))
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
fn native_long_get_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // System property lookup: never set in this runtime -> returns the default.
    let def = if args.len() >= 3 { args[2].as_long() } else { 0 };
    let r = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(r, "value", Val::Long(def))?;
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
    vm.register_native("Landroid/graphics/Canvas;", "nativeDrawText", "(JIIILjava/lang/String;)V", native_draw_text);
    vm.register_native("Landroid/view/View;", "nativeSetFrame", "(JIIII)V", native_set_frame);
    vm.register_native("Landroid/view/View;", "nativeSetColor", "(JI)V", native_set_color);
    vm.register_native("Landroid/content/Context;", "createServiceObject", "(Ljava/lang/String;)Ljava/lang/Object;", native_create_service);
    vm.register_native("Landru/stub/Stub;", "make", "(Ljava/lang/String;I)Ljava/lang/Object;", native_stub_make);
    register_extra_view_natives(vm);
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
fn native_stub_make(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let desc = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if desc.is_empty() { return Ok(Val::Ref(0)); }
    if desc == "Ljava/lang/String;" { let r = vm.alloc_string(""); return Ok(Val::Ref(r)); }
    if desc.starts_with("L") {
        match vm.alloc_obj(&desc) {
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
    vm.host.draw_text(h, x, y, c, &text);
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
    for (name, sig) in view_methods {
        vm.register_native("Landroid/view/View;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewGroup;", name, sig, native_noop);
        vm.register_native("Landroid/view/ViewParent;", name, sig, native_noop);
    }
    let _ = (native_noop as NativeFn);
}
