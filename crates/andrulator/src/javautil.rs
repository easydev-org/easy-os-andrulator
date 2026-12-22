//! Extended Rust `java.*` builtins: collections, atomics, threading, boxing
//! helpers and functional interfaces.  All method bodies are Rust functions;
//! no Java or OpenJDK/libcore source is involved.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::java::{ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC};
use crate::vm::{Obj, ObjData, Val, Vm, VmError};

pub fn register(vm: &mut Vm) {
    // quick stubs for java.* types referenced by android framework DEX
    vm.reg_class("Ljava/util/Locale;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/Locale;", "getDefault", "()Ljava/util/Locale;", ACC_PUBLIC | ACC_STATIC, native_new_locale);
    vm.reg_method("Ljava/util/Locale;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/io/PrintStream;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/PrintStream;", "println", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_println);
    vm.reg_method("Ljava/io/PrintStream;", "println", "(Ljava/lang/String;)V", ACC_PUBLIC, native_println);
    vm.reg_method("Ljava/io/PrintStream;", "print", "(Ljava/lang/String;)V", ACC_PUBLIC, native_println);
    vm.reg_class("Ljava/io/File;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/File;", "path", "Ljava/lang/String;");
    vm.reg_method("Ljava/io/File;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_file_init);
    vm.reg_class("Ljava/lang/Runtime;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/Runtime;", "getRuntime", "()Ljava/lang/Runtime;", ACC_PUBLIC | ACC_STATIC, native_new_runtime);
    vm.reg_method("Ljava/lang/Runtime;", "availableProcessors", "()I", ACC_PUBLIC, native_available_processors);
    vm.reg_method("Ljava/lang/Runtime;", "maxMemory", "()J", ACC_PUBLIC, native_max_memory);
    vm.reg_method("Ljava/lang/Runtime;", "totalMemory", "()J", ACC_PUBLIC, native_max_memory);
    vm.reg_method("Ljava/lang/Runtime;", "freeMemory", "()J", ACC_PUBLIC, native_max_memory);
    vm.reg_method("Ljava/lang/Runtime;", "gc", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Runtime;", "addShutdownHook", "(Ljava/lang/Thread;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Runtime;", "removeShutdownHook", "(Ljava/lang/Thread;)Z", ACC_PUBLIC, native_false2);
    vm.reg_class("Ljava/lang/Throwable;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/Exception;", Some("Ljava/lang/Throwable;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/Throwable;", "detailMessage", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/Throwable;", "cause", "Ljava/lang/Throwable;");
    vm.reg_method("Ljava/lang/Throwable;", "getMessage", "()Ljava/lang/String;", ACC_PUBLIC, native_throwable_message);
    vm.reg_method("Ljava/lang/Throwable;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_throwable_tostring);
    vm.reg_method("Ljava/lang/Throwable;", "getStackTrace", "()[Ljava/lang/StackTraceElement;", ACC_PUBLIC, native_empty_stacktrace);
    vm.reg_method("Ljava/lang/Throwable;", "getCause", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/Throwable;", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", ACC_PUBLIC, native_identity_arg1);
    vm.reg_method("Ljava/lang/Throwable;", "addSuppressed", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "fillInStackTrace", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/lang/Throwable;", "printStackTrace", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "setStackTrace", "([Ljava/lang/StackTraceElement;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getClassName", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getMethodName", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getFileName", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getLineNumber", "()I", ACC_PUBLIC, native_false2);
    vm.reg_class("Ljava/lang/Error;", Some("Ljava/lang/Throwable;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/AssertionError;", Some("Ljava/lang/Error;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/InternalError;", Some("Ljava/lang/Error;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/NoClassDefFoundError;", Some("Ljava/lang/LinkageError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/NoSuchFieldError;", Some("Ljava/lang/IncompatibleClassChangeError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/NoSuchMethodError;", Some("Ljava/lang/IncompatibleClassChangeError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/LinkageError;", Some("Ljava/lang/Error;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/IncompatibleClassChangeError;", Some("Ljava/lang/LinkageError;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/SecurityException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/IllegalAccessException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/InstantiationException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/CloneNotSupportedException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/ArrayIndexOutOfBoundsException;", Some("Ljava/lang/IndexOutOfBoundsException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/AutoCloseable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/AutoCloseable;", "close", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/lang/annotation/Annotation;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/reflect/Method;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/reflect/Field;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/reflect/Constructor;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_empty_annotations);
    vm.reg_method("Ljava/lang/reflect/Method;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/reflect/Method;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_empty_annotations);
    vm.reg_method("Ljava/lang/Class;", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/Class;", "isAnnotationPresent", "(Ljava/lang/Class;)Z", ACC_PUBLIC, native_false2);
    vm.reg_class("Ljava/lang/reflect/Array;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/reflect/Modifier;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/reflect/Parameter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/lang/reflect/InvocationTargetException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/StackTraceElement;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/ref/Reference;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/ref/ReferenceQueue;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/CloneNotSupportedException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    // ---- functional interfaces ----
    for (d, mf, k) in [
        ("Ljava/util/function/Function;", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;"),
        ("Ljava/util/function/BiFunction;", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"),
        ("Ljava/util/function/Predicate;", "test", "(Ljava/lang/Object;)Z"),
        ("Ljava/util/Comparator;", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I"),
        ("Ljava/util/function/Supplier;", "get", "()Ljava/lang/Object;"),
        ("Ljava/util/function/Consumer;", "accept", "(Ljava/lang/Object;)V"),
    ] {
        vm.reg_class(d, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
        vm.reg_method(d, mf, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }

    // ---- java.lang.Enum ----
    vm.reg_class("Ljava/lang/Enum;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/lang/Enum;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/Enum;", "ordinal", "I");
    vm.reg_method("Ljava/lang/Enum;", "<init>", "(Ljava/lang/String;I)V", ACC_PUBLIC, native_enum_init);
    vm.reg_method("Ljava/lang/Enum;", "name", "()Ljava/lang/String;", ACC_PUBLIC | ACC_FINAL, native_enum_name);
    vm.reg_method("Ljava/lang/Enum;", "ordinal", "()I", ACC_PUBLIC | ACC_FINAL, native_enum_ordinal);
    vm.reg_method("Ljava/lang/Enum;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_enum_name);
    vm.reg_method("Ljava/lang/Enum;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_FINAL, native_object_equals);
    vm.reg_method("Ljava/lang/Enum;", "hashCode", "()I", ACC_PUBLIC | ACC_FINAL, native_enum_hash);
    vm.reg_method("Ljava/lang/Enum;", "compareTo", "(Ljava/lang/Enum;)I", ACC_PUBLIC | ACC_FINAL, native_enum_compare_to);
    vm.reg_method("Ljava/lang/Enum;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_enum_compare_to_obj);

    // ---- java.lang.Byte/Short/Void/ClassLoader/Thread/ThreadLocal/System extras ----
    vm.reg_class("Ljava/lang/Byte;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Byte;", "value", "B");
    vm.reg_method("Ljava/lang/Byte;", "valueOf", "(B)Ljava/lang/Byte;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of);
    vm.reg_method("Ljava/lang/Byte;", "byteValue", "()B", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Byte;", "intValue", "()I", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Short;", "valueOf", "(S)Ljava/lang/Short;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of);

    vm.reg_class("Ljava/lang/Short;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Short;", "value", "S");
    vm.reg_class("Ljava/lang/Void;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);

    vm.reg_class("Ljava/lang/ClassLoader;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC | ACC_STATIC, native_null);
    vm.reg_method("Ljava/lang/ClassLoader;", "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", ACC_PUBLIC, native_class_for_name);
    vm.reg_method("Ljava/lang/Class;", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", ACC_PUBLIC | ACC_STATIC, native_class_for_name);

    vm.reg_class("Ljava/lang/ThreadLocal;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/ThreadLocal;", "value", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/lang/ThreadLocal;", "set", "Z");
    vm.reg_method("Ljava/lang/ThreadLocal;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ThreadLocal;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_tl_get);
    vm.reg_method("Ljava/lang/ThreadLocal;", "set", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_tl_set);
    vm.reg_method("Ljava/lang/ThreadLocal;", "remove", "()V", ACC_PUBLIC, native_tl_remove);
    vm.reg_method("Ljava/lang/ThreadLocal;", "withInitial", "(Ljava/util/function/Supplier;)Ljava/lang/ThreadLocal;", ACC_PUBLIC | ACC_STATIC, native_tl_with_initial);

    vm.reg_class("Ljava/lang/Thread;", Some("Ljava/lang/Object;"), &["Ljava/lang/Runnable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/Thread;", "target", "Ljava/lang/Runnable;");
    vm.reg_inst_field("Ljava/lang/Thread;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/Thread;", "tid", "I");
    vm.reg_method("Ljava/lang/Thread;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "<init>", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_thread_init);
    vm.reg_method("Ljava/lang/Thread;", "<init>", "(Ljava/lang/Runnable;Ljava/lang/String;)V", ACC_PUBLIC, native_thread_init_named);
    vm.reg_method("Ljava/lang/Thread;", "start", "()V", ACC_PUBLIC, native_thread_start);
    vm.reg_method("Ljava/lang/Thread;", "run", "()V", ACC_PUBLIC, native_thread_run);
    vm.reg_method("Ljava/lang/Thread;", "join", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "currentThread", "()Ljava/lang/Thread;", ACC_PUBLIC | ACC_STATIC, native_thread_current);
    vm.reg_method("Ljava/lang/Thread;", "isInterrupted", "()Z", ACC_PUBLIC, native_false);
    vm.reg_method("Ljava/lang/Thread;", "interrupt", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_thread_get_name);
    vm.reg_method("Ljava/lang/Thread;", "setName", "(Ljava/lang/String;)V", ACC_PUBLIC, native_thread_set_name);
    vm.reg_method("Ljava/lang/Thread;", "getId", "()J", ACC_PUBLIC, native_thread_get_id);
    vm.reg_method("Ljava/lang/Thread;", "sleep", "(J)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "yield", "()V", ACC_PUBLIC | ACC_STATIC, native_noop);

    vm.reg_class("Ljava/lang/ref/WeakReference;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/ref/WeakReference;", "referent", "Ljava/lang/Object;");
    vm.reg_method("Ljava/lang/ref/WeakReference;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_wr_init);
    vm.reg_method("Ljava/lang/ref/WeakReference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_wr_get);

    // ---- java.util.Objects / Collections helpers ----
    vm.reg_class("Ljava/util/Objects;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/Objects;", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_require_non_null);
    vm.reg_method("Ljava/util/Objects;", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_require_non_null);
    vm.reg_method("Ljava/util/Objects;", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_objects_equals);
    vm.reg_method("Ljava/util/Objects;", "hashCode", "(Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_objects_hash);
    vm.reg_method("Ljava/util/Objects;", "hash", "([Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_objects_hash_arr);
    vm.reg_method("Ljava/util/Objects;", "toString", "(Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_objects_to_string);

    vm.reg_class("Ljava/util/Collections;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Collections;", "emptyList", "()Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_empty_list);
    vm.reg_method("Ljava/util/Collections;", "emptyMap", "()Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_empty_map);
    vm.reg_method("Ljava/util/Collections;", "emptySet", "()Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_empty_set);
    vm.reg_method("Ljava/util/Collections;", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_singleton_list);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity_arg1);
    vm.reg_method("Ljava/util/Collections;", "synchronizedList", "(Ljava/util/List;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity_arg1);

    // ---- java.util.HashMap / LinkedHashMap / HashSet / LinkedHashSet ----
    vm.reg_class("Ljava/util/HashMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;", "Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap;", "keys", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap;", "vals", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap;", "size", "I");
    vm.reg_method("Ljava/util/HashMap;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "size", "()I", ACC_PUBLIC, native_map_size);
    vm.reg_method("Ljava/util/HashMap;", "isEmpty", "()Z", ACC_PUBLIC, native_map_is_empty);
    vm.reg_method("Ljava/util/HashMap;", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_put);
    vm.reg_method("Ljava/util/HashMap;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get);
    vm.reg_method("Ljava/util/HashMap;", "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get_default);
    vm.reg_method("Ljava/util/HashMap;", "containsKey", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_key);
    vm.reg_method("Ljava/util/HashMap;", "containsValue", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_value);
    vm.reg_method("Ljava/util/HashMap;", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_remove);
    vm.reg_method("Ljava/util/HashMap;", "clear", "()V", ACC_PUBLIC, native_map_clear);
    vm.reg_method("Ljava/util/HashMap;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_key_set);
    vm.reg_method("Ljava/util/HashMap;", "values", "()Ljava/util/Collection;", ACC_PUBLIC, native_map_values);
    vm.reg_method("Ljava/util/HashMap;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_entry_set);
    vm.reg_method("Ljava/util/HashMap;", "putAll", "(Ljava/util/Map;)V", ACC_PUBLIC, native_map_put_all);
    vm.reg_method("Ljava/util/HashMap;", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", ACC_PUBLIC, native_map_compute_if_absent);

    vm.reg_class("Ljava/util/LinkedHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);

    vm.reg_class("Ljava/util/HashSet;", Some("Ljava/lang/Object;"), &["Ljava/util/Set;", "Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashSet;", "map", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/util/HashSet;", "<init>", "()V", ACC_PUBLIC, native_set_init);
    vm.reg_method("Ljava/util/HashSet;", "<init>", "(I)V", ACC_PUBLIC, native_set_init);
    vm.reg_method("Ljava/util/HashSet;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_add);
    vm.reg_method("Ljava/util/HashSet;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_contains);
    vm.reg_method("Ljava/util/HashSet;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_remove);
    vm.reg_method("Ljava/util/HashSet;", "size", "()I", ACC_PUBLIC, native_set_size);
    vm.reg_method("Ljava/util/HashSet;", "isEmpty", "()Z", ACC_PUBLIC, native_set_is_empty);
    vm.reg_method("Ljava/util/HashSet;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_set_iterator);
    vm.reg_class("Ljava/util/LinkedHashSet;", Some("Ljava/util/HashSet;"), &["Ljava/util/Set;"], ACC_PUBLIC);
    // ArrayList implements RandomAccess marker; comparator defaults
    vm.reg_class("Ljava/util/RandomAccess;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/List;", "sort", "(Ljava/util/Comparator;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/List;", "clear", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/List;", "containsAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);

    // ---- exceptions ----
    for e in ["Ljava/util/NoSuchElementException;", "Ljava/util/ConcurrentModificationException;",
              "Ljava/util/concurrent/CancellationException;", "Ljava/lang/NoSuchMethodException;",
              "Ljava/lang/ReflectiveOperationException;", "Ljava/lang/StackTraceElement;"] {
        vm.reg_class(e, Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    }

    // ---- Arrays extra: fill/sort/binarySearch/copy ----
fn native_arrays_fill_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int(); let to = args[2].as_int(); let v = args[3].as_int();
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in from.max(0) as usize..to.min(a.len() as i32) as usize { a[i] = Val::Int(v); }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_i_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    native_arrays_fill_i(vm, &[args[0], Val::Int(0), Val::Int(n), args[1]])
}
fn native_arrays_fill_l(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int(); let to = args[2].as_int(); let v = args[3].as_long();
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in from.max(0) as usize..to.min(a.len() as i32) as usize { a[i] = Val::Long(v); }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_f_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    if let ObjData::Array(ref mut a) = vm.obj_mut(args[0].as_ref())?.data {
        for i in 0..n.max(0) as usize { a[i] = args[1]; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_d_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    if let ObjData::Array(ref mut a) = vm.obj_mut(args[0].as_ref())?.data {
        for i in 0..n.max(0) as usize { a[i] = args[1]; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_byte_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    if let ObjData::Array(ref mut a) = vm.obj_mut(args[0].as_ref())?.data {
        for i in 0..n.max(0) as usize { a[i] = args[1]; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_l_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    native_arrays_fill_l(vm, &[args[0], Val::Int(0), Val::Int(n), args[1]])
}
fn native_arrays_fill_o(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int(); let to = args[2].as_int(); let v = args[3];
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in from.max(0) as usize..to.min(a.len() as i32) as usize { a[i] = v; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_o_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    native_arrays_fill_o(vm, &[args[0], Val::Int(0), Val::Int(n), args[1]])
}
fn native_arrays_sort_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut vals: Vec<i32> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() };
    vals.sort();
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Int(*v); } }
    Ok(Val::Int(0))
}
fn native_arrays_sort_l(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut vals: Vec<i64> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_long()).collect(), _ => Vec::new() };
    vals.sort();
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Long(*v); } }
    Ok(Val::Int(0))
}
fn native_arrays_sort_o(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_arrays_bsearch_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let key = args[1].as_int();
    let vals: Vec<i32> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() };
    match vals.binary_search(&key) { Ok(i) => Ok(Val::Int(i as i32)), Err(i) => Ok(Val::Int(-(i as i32) - 1)) }
}
fn native_arrays_copy_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let n = args[1].as_int().max(0) as usize;
    let out = vm.alloc_array("[I", n, Val::Int(0))?;
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    for i in 0..n.min(src.len()) { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = src[i]; } }
    Ok(Val::Ref(out))
}
fn native_arrays_copy_range_o(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int().max(0) as usize; let to = args[2].as_int().max(0).max(args[1].as_int().max(0)) as usize;
    let n = to.saturating_sub(from);
    let out = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    for i in 0..n { if from + i < src.len() { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = src[from + i]; } } }
    Ok(Val::Ref(out))
}
fn native_arrays_copy_generic(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // primitive arrays: copy first n elements, zero-fill the rest
    let arr = args[0].as_ref(); let n = args[1].as_int().max(0) as usize;
    let cls = vm.obj(arr).map(|o| o.class.clone()).unwrap_or_default();
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    let init = match src.first() { Some(v) => *v, None => Val::Int(0) };
    let out = vm.alloc_array(&cls, n, init)?;
    for i in 0..n.min(src.len()) { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = src[i]; } }
    Ok(Val::Ref(out))
}
fn native_arrays_copy_range_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int().max(0) as usize; let to = args[2].as_int().max(0) as usize;
    let n = to.saturating_sub(from);
    let out = vm.alloc_array("[I", n, Val::Int(0))?;
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    for i in 0..n { if from + i < src.len() { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = src[from + i]; } } }
    Ok(Val::Ref(out))
}

// ---- atomics ----
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicInteger;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicInteger;", "value", "I");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "<init>", "()V", ACC_PUBLIC, native_atomic_int_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "<init>", "(I)V", ACC_PUBLIC, native_atomic_int_init_val);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "get", "()I", ACC_PUBLIC, native_atomic_int_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "set", "(I)V", ACC_PUBLIC, native_atomic_int_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "incrementAndGet", "()I", ACC_PUBLIC, native_atomic_int_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getAndIncrement", "()I", ACC_PUBLIC, native_atomic_int_get_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "decrementAndGet", "()I", ACC_PUBLIC, native_atomic_int_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "addAndGet", "(I)I", ACC_PUBLIC, native_atomic_int_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getAndAdd", "(I)I", ACC_PUBLIC, native_atomic_int_get_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "compareAndSet", "(II)Z", ACC_PUBLIC, native_atomic_int_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getAndSet", "(I)I", ACC_PUBLIC, native_atomic_int_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "intValue", "()I", ACC_PUBLIC, native_atomic_int_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_atomic_int_to_string);

    vm.reg_class("Ljava/util/concurrent/atomic/AtomicLong;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicLong;", "value", "J");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "<init>", "()V", ACC_PUBLIC, native_atomic_long_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "<init>", "(J)V", ACC_PUBLIC, native_atomic_long_init_val);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "get", "()J", ACC_PUBLIC, native_atomic_long_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "set", "(J)V", ACC_PUBLIC, native_atomic_long_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "incrementAndGet", "()J", ACC_PUBLIC, native_atomic_long_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getAndIncrement", "()J", ACC_PUBLIC, native_atomic_long_get_inc);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "decrementAndGet", "()J", ACC_PUBLIC, native_atomic_long_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "addAndGet", "(J)J", ACC_PUBLIC, native_atomic_long_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getAndAdd", "(J)J", ACC_PUBLIC, native_atomic_long_get_add);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "compareAndSet", "(JJ)Z", ACC_PUBLIC, native_atomic_long_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getAndSet", "(J)J", ACC_PUBLIC, native_atomic_long_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "longValue", "()J", ACC_PUBLIC, native_atomic_long_get);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicBoolean;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicBoolean;", "value", "Z");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "<init>", "()V", ACC_PUBLIC, native_atomic_bool_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "<init>", "(Z)V", ACC_PUBLIC, native_atomic_bool_init_val);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "get", "()Z", ACC_PUBLIC, native_atomic_bool_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "set", "(Z)V", ACC_PUBLIC, native_atomic_bool_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "compareAndSet", "(ZZ)Z", ACC_PUBLIC, native_atomic_bool_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "getAndSet", "(Z)Z", ACC_PUBLIC, native_atomic_bool_get_set);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "newUpdater", "(Ljava/lang/Class;Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", ACC_PUBLIC | ACC_STATIC, native_updater_new);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "field",
        "Ljava/lang/String;");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_updater_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_updater_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_updater_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "lazySet", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_updater_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "getAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_updater_get_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", "weakCompareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_updater_cas);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicReference;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicReference;", "value", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_atomic_ref_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_atomic_ref_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "set", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_atomic_ref_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_atomic_ref_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "getAndSet", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_atomic_ref_get_set);

    // ---- java.lang.System extras ----
    vm.reg_method("Ljava/lang/System;", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_get_property);
    vm.reg_method("Ljava/lang/System;", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_get_property2);
    vm.reg_method("Ljava/lang/System;", "getenv", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/lang/System;", "exit", "(I)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/System;", "identityHashCode", "(Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_identity_hash);
    vm.reg_method("Ljava/lang/System;", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", ACC_PUBLIC | ACC_STATIC, native_arraycopy);
    vm.reg_method("Ljava/lang/System;", "nanoTime", "()J", ACC_PUBLIC | ACC_STATIC, native_nano_time);
    vm.reg_method("Ljava/lang/System;", "lineSeparator", "()Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_line_separator);

    // ---- java.util.Arrays extras ----
    vm.reg_method("Ljava/util/Arrays;", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_arrays_equals);
    vm.reg_method("Ljava/util/Arrays;", "hashCode", "([Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_arrays_hashcode);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_of2);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([IIII)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JIIJ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([II)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JJ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([FF)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_f_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([DD)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_d_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([BI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([CI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([SI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([ZI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o_all);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([I)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_i);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([J)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_l);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_o);
    vm.reg_method("Ljava/util/Arrays;", "binarySearch", "([II)I", ACC_PUBLIC | ACC_STATIC, native_arrays_bsearch_i);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([II)[I", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_i);
    vm.reg_method("Ljava/util/Arrays;", "copyOfRange", "([III)[I", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_i);
    vm.reg_method("Ljava/util/Arrays;", "copyOfRange", "([Ljava/lang/Object;II)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_o);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([BI)[B", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([CI)[C", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([SI)[S", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([JI)[J", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([FI)[F", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([DI)[D", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([ZI)[Z", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);

    // ---- kotlin.ranges.IntRange helpers used by loops (defined by stdlib) ----
    vm.reg_class("Ljava/util/Comparator;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/Comparator;", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    // Collections.reverse etc. not needed yet
}

fn native_abstract(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Err(VmError::Fatal(String::from("abstract/native method called"))) }
fn native_new_runtime(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_obj("Ljava/lang/Runtime;")?; Ok(Val::Ref(r)) }
fn native_available_processors(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_max_memory(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(64 * 1024 * 1024)) }
fn native_new_locale(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_obj("Ljava/util/Locale;")?; Ok(Val::Ref(r)) }
fn native_println(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let s = if o == 0 { String::from("null") } else if let Some(x) = vm.str_of(o).map(String::from) { x } else { vm.invoke_virtual(o, "toString()Ljava/lang/String;", &[]).ok().and_then(|v| vm.str_of(v.as_ref()).map(String::from)).unwrap_or_default() };
    vm.host.log("stdout", &s);
    Ok(Val::Int(0))
}
fn native_file_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "path", args.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0))
}
fn native_throwable_message(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "detailMessage")? { Val::Ref(r) => Ok(Val::Ref(r)), _ => Ok(Val::Ref(0)) }
}
fn native_empty_stacktrace(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/StackTraceElement;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_identity_self(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args[0].as_ref())) }
fn native_throwable_init_msg(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "detailMessage", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    if let Some(c) = args.get(2) { vm.set_instance_field(args[0].as_ref(), "cause", *c)?; }
    Ok(Val::Int(0))
}
fn native_throwable_tostring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cls = vm.class_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let r = vm.alloc_string(&cls); Ok(Val::Ref(r))
}
fn native_empty_annotations(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/annotation/Annotation;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_null_ref(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_false2(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_null(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_object_equals(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if args[0].as_ref() == args.get(1).map(|v| v.as_ref()).unwrap_or(0) { 1 } else { 0 }))
}
fn native_identity_arg1(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.get(1).map(|v| v.as_ref()).unwrap_or(0))) }
fn native_get_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = alloc::string::String::from(vm.str_of(args[0].as_ref()).unwrap_or(""));
    let v: &str = match k.as_str() {
        "os.name" => "Android", "os.version" => "15", "line.separator" => "\n",
        "java.vm.name" => "andrulator", "file.separator" => "/", "path.separator" => ":",
        "user.language" => "en", "user.country" => "US", "user.dir" => "/",
        _ => return Ok(Val::Ref(0)),
    };
    let r = vm.alloc_string(v); Ok(Val::Ref(r))
}
fn native_get_property2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = native_get_property(vm, args)?.as_ref();
    if r == 0 { Ok(Val::Ref(args.get(1).map(|v| v.as_ref()).unwrap_or(0))) } else { Ok(Val::Ref(r)) }
}
fn native_identity_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    Ok(Val::Int(if r == 0 { 0 } else { (r as i32).wrapping_mul(0x9e3779b1u32 as i32) }))
}
fn native_nano_time(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(vm.host.now_ms().saturating_mul(1_000_000))) }
fn native_line_separator(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string("\n"); Ok(Val::Ref(r)) }

// ---- Enum ----
fn native_enum_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "name", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "ordinal", Val::Int(args.get(2).map(|v| v.as_int()).unwrap_or(0)))?;
    Ok(Val::Int(0))
}
fn native_enum_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "name")? { Val::Ref(r) => Ok(Val::Ref(r)), _ => { let r = vm.alloc_string(""); Ok(Val::Ref(r)) } }
}
fn native_enum_ordinal(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "ordinal")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn native_enum_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(native_enum_ordinal(vm, args)?.as_int()))
}
fn native_enum_compare_to(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = native_enum_ordinal(vm, args)?.as_int();
    let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "ordinal")? { Val::Int(v) => v, _ => 0 };
    Ok(Val::Int(a - b))
}
fn native_enum_compare_to_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_enum_compare_to(vm, args) }

// ---- Byte/Short ----
fn native_byte_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/Byte;")?;
    vm.set_instance_field(r, "value", Val::Int(args[0].as_int()))?;
    Ok(Val::Ref(r))
}
fn native_number_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}

// ---- ClassLoader / Class.forName ----
fn native_class_for_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(args.len() - 1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or("").replace('.', "/");
    let desc = alloc::format!("L{};", n);
    let r = vm.alloc_class_obj(&desc)?;
    Ok(Val::Ref(r))
}

// ---- ThreadLocal ----
fn native_tl_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let set = match vm.get_instance_field(r, "set")? { Val::Int(v) => v != 0, _ => false };
    if !set {
        let v = vm.alloc_obj("Ljava/lang/Object;")?;
        vm.set_instance_field(r, "value", Val::Ref(v))?;
        vm.set_instance_field(r, "set", Val::Int(1))?;
        return Ok(Val::Ref(v));
    }
    match vm.get_instance_field(r, "value")? { Val::Ref(v) => Ok(Val::Ref(v)), _ => Ok(Val::Ref(0)) }
}
fn native_tl_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "value", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "set", Val::Int(1))?;
    Ok(Val::Int(0))
}
fn native_tl_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "set", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_tl_with_initial(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/ThreadLocal;")?;
    Ok(Val::Ref(r))
}

// ---- Thread ----
fn native_thread_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "target", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_thread_init_named(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "target", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "name", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_thread_start(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Single-threaded Phase 1 VM: run the target inline when it is a Runnable.
    let r = args[0].as_ref();
    let target = match vm.get_instance_field(r, "target")? { Val::Ref(t) => t, _ => 0 };
    if target != 0 {
        let _ = vm.invoke_virtual(target, "run()V", &[]);
    }
    Ok(Val::Int(0))
}
fn native_thread_run(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_thread_start(vm, args) }
fn native_thread_current(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    if let Some(t) = vm.main_thread {
        return Ok(Val::Ref(t));
    }
    let r = vm.alloc_obj("Ljava/lang/Thread;")?;
    let n = vm.alloc_string("main");
    vm.set_instance_field(r, "name", Val::Ref(n))?;
    vm.set_instance_field(r, "tid", Val::Int(1))?;
    vm.main_thread = Some(r);
    Ok(Val::Ref(r))
}
fn native_thread_get_id(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    match vm.get_instance_field(r, "tid") {
        Ok(Val::Int(v)) => Ok(Val::Long(if v == 0 { 1 } else { v as i64 })),
        _ => Ok(Val::Long(1)),
    }
}
fn native_thread_get_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "name")? {
        Val::Ref(r) if r != 0 => Ok(Val::Ref(r)),
        _ => { let r = vm.alloc_string("main"); Ok(Val::Ref(r)) }
    }
}
fn native_thread_set_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "name", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}

// ---- WeakReference ----
fn native_wr_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "referent", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_wr_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "referent")? { Val::Ref(v) => Ok(Val::Ref(v)), _ => Ok(Val::Ref(0)) }
}

// ---- Objects ----
fn native_require_non_null(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args[0].as_ref();
    if v == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "requireNonNull")); }
    Ok(Val::Ref(v))
}
fn native_objects_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args[1].as_ref();
    if a == b { return Ok(Val::Int(1)); }
    if a == 0 || b == 0 { return Ok(Val::Int(0)); }
    // string value equality fast path
    if let (Some(x), Some(y)) = (vm.str_of(a).map(String::from), vm.str_of(b).map(String::from)) {
        return Ok(Val::Int(if x == y { 1 } else { 0 }));
    }
    let res = vm.invoke_virtual(a, "equals(Ljava/lang/Object;)Z", &[Val::Ref(b)])?;
    Ok(Val::Int(if res.as_int() != 0 { 1 } else { 0 }))
}
fn native_objects_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args[0].as_ref();
    if o == 0 { return Ok(Val::Int(0)); }
    if let Some(s) = vm.str_of(o).map(String::from) {
        let mut h: i32 = 0;
        for c in s.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); }
        return Ok(Val::Int(h));
    }
    let r = vm.invoke_virtual(o, "hashCode()I", &[])?;
    Ok(Val::Int(r.as_int()))
}
fn native_objects_hash_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut h: i32 = 1;
    let __vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    {
        {
            for v in __vals.iter() {
                let o2 = v.as_ref();
                let e = if o2 == 0 { 0 } else if let Some(s) = vm.str_of(o2).map(String::from) {
                    let mut x: i32 = 0; for c in s.chars() { x = x.wrapping_mul(31).wrapping_add(c as i32); } x
                } else { vm.invoke_virtual(o2, "hashCode()I", &[]).map(|v| v.as_int()).unwrap_or(0) };
                h = h.wrapping_mul(31).wrapping_add(e);
            }
        }
    }
    Ok(Val::Int(h))
}
fn native_objects_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args[0].as_ref();
    if o == 0 { let r = vm.alloc_string("null"); return Ok(Val::Ref(r)); }
    if let Some(s) = vm.str_of(o).map(String::from) { let r = vm.alloc_string(&s); return Ok(Val::Ref(r)); }
    let v = vm.invoke_virtual(o, "toString()Ljava/lang/String;", &[])?;
    Ok(v)
}

// ---- Collections ----
fn native_empty_list(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?;
    vm.set_instance_field(r, "size", Val::Int(0))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Ref(r))
}
fn native_empty_map(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashMap;")?;
    let k = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?;
    let v = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?;
    vm.set_instance_field(r, "keys", Val::Ref(k))?;
    vm.set_instance_field(r, "vals", Val::Ref(v))?;
    vm.set_instance_field(r, "size", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn native_empty_set(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashSet;")?;
    let m = native_empty_map(vm, _args)?.as_ref();
    vm.set_instance_field(r, "map", Val::Ref(m))?;
    Ok(Val::Ref(r))
}
fn native_singleton_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let arr = vm.alloc_array("[Ljava/lang/Object;", 1, args[0]);
    let arr = arr?;
    vm.set_instance_field(r, "size", Val::Int(1))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Ref(r))
}

// ---- HashMap ----
fn map_size(vm: &Vm, r: u32) -> i32 {
    match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 }
}
fn map_arrays(vm: &Vm, r: u32) -> (u32, u32, i32) {
    let keys = match vm.get_instance_field(r, "keys") { Ok(Val::Ref(k)) => k, _ => 0 };
    let vals = match vm.get_instance_field(r, "vals") { Ok(Val::Ref(v)) => v, _ => 0 };
    (keys, vals, map_size(vm, r))
}
fn map_find(vm: &Vm, r: u32, k: Val) -> Option<usize> {
    let (keys, _vals, size) = map_arrays(vm, r);
    let kr = k.as_ref();
    if let Ok(o) = vm.obj(keys) {
        if let ObjData::Array(a) = &o.data {
            for i in 0..size.min(a.len() as i32) { if a[i as usize].as_ref() == kr { return Some(i as usize); } }
        }
    }
    None
}
fn map_ensure(vm: &mut Vm, r: u32, need: i32) -> Result<(), VmError> {
    let (keys, vals, size) = map_arrays(vm, r);
    let cap = if keys != 0 { match vm.obj(keys)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 } } else { 0 };
    if need <= cap && cap > 0 { return Ok(()); }
    let ncap = (need * 2).max(8);
    let nk = vm.alloc_array("[Ljava/lang/Object;", ncap as usize, Val::Ref(0))?;
    let nv = vm.alloc_array("[Ljava/lang/Object;", ncap as usize, Val::Ref(0))?;
    for i in 0..size {
        let (k, v) = {
            let ko = match vm.obj(keys)?.data { ObjData::Array(ref a) => a[i as usize], _ => Val::Ref(0) };
            let vo = match vm.obj(vals)?.data { ObjData::Array(ref a) => a[i as usize], _ => Val::Ref(0) };
            (ko, vo)
        };
        if let ObjData::Array(ref mut a) = vm.obj_mut(nk)?.data { a[i as usize] = k; }
        if let ObjData::Array(ref mut a) = vm.obj_mut(nv)?.data { a[i as usize] = v; }
    }
    vm.set_instance_field(r, "keys", Val::Ref(nk))?;
    vm.set_instance_field(r, "vals", Val::Ref(nv))?;
    Ok(())
}
fn native_map_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?;
    let v = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?;
    vm.set_instance_field(r, "keys", Val::Ref(k))?;
    vm.set_instance_field(r, "vals", Val::Ref(v))?;
    vm.set_instance_field(r, "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_map_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(map_size(vm, args[0].as_ref()))) }
fn native_map_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if map_size(vm, args[0].as_ref()) == 0 { 1 } else { 0 })) }
fn native_map_put(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Int(0));
    let v = args.get(2).copied().unwrap_or(Val::Int(0));
    if let Some(i) = map_find(vm, r, k) {
        let (_, vals, _) = map_arrays(vm, r);
        let old = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i] } else { Val::Ref(0) };
        if let ObjData::Array(ref mut a) = vm.obj_mut(vals)?.data { a[i] = v; }
        return Ok(old);
    }
    let size = map_size(vm, r);
    map_ensure(vm, r, size + 1)?;
    let (keys, vals, _) = map_arrays(vm, r);
    if let ObjData::Array(ref mut a) = vm.obj_mut(keys)?.data { a[size as usize] = k; }
    if let ObjData::Array(ref mut a) = vm.obj_mut(vals)?.data { a[size as usize] = v; }
    vm.set_instance_field(r, "size", Val::Int(size + 1))?;
    Ok(Val::Ref(0))
}
fn native_map_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    if let Some(i) = map_find(vm, r, k) {
        let (_, vals, _) = map_arrays(vm, r);
        if let ObjData::Array(ref a) = vm.obj(vals)?.data { return Ok(a[i]); }
    }
    Ok(Val::Ref(0))
}
fn native_map_get_default(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_map_get(vm, args)?.as_ref();
    if v == 0 { Ok(Val::Ref(args.get(2).map(|x| x.as_ref()).unwrap_or(0))) } else { Ok(Val::Ref(v)) }
}
fn native_map_contains_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    Ok(Val::Int(if map_find(vm, r, args.get(1).copied().unwrap_or(Val::Ref(0))).is_some() { 1 } else { 0 }))
}
fn native_map_contains_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let needle = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let (_, vals, size) = map_arrays(vm, r);
    if let ObjData::Array(ref a) = vm.obj(vals)?.data {
        for i in 0..size.min(a.len() as i32) { if a[i as usize].as_ref() == needle { return Ok(Val::Int(1)); } }
    }
    Ok(Val::Int(0))
}
fn native_map_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let i = match map_find(vm, r, k) { Some(i) => i, None => return Ok(Val::Ref(0)) };
    let (keys, vals, size) = map_arrays(vm, r);
    let old = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i] } else { Val::Ref(0) };
    for j in i..(size as usize - 1) {
        let (kk, vv) = {
            let ka = match vm.obj(keys)?.data { ObjData::Array(ref a) => a[j + 1], _ => Val::Ref(0) };
            let va = match vm.obj(vals)?.data { ObjData::Array(ref a) => a[j + 1], _ => Val::Ref(0) };
            (ka, va)
        };
        if let ObjData::Array(ref mut a) = vm.obj_mut(keys)?.data { a[j] = kk; }
        if let ObjData::Array(ref mut a) = vm.obj_mut(vals)?.data { a[j] = vv; }
    }
    vm.set_instance_field(r, "size", Val::Int(size - 1))?;
    Ok(old)
}
fn native_map_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_map_key_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, _, size) = map_arrays(vm, r);
    let set = vm.alloc_obj("Ljava/util/HashSet;")?;
    let nm = vm.alloc_obj("Ljava/util/HashMap;")?;
    vm.set_instance_field(nm, "keys", Val::Ref(keys))?;
    let nv = vm.alloc_array("[Ljava/lang/Object;", size.max(1) as usize, Val::Int(1))?;
    vm.set_instance_field(nm, "vals", Val::Ref(nv))?;
    vm.set_instance_field(nm, "size", Val::Int(size))?;
    vm.set_instance_field(set, "map", Val::Ref(nm))?;
    Ok(Val::Ref(set))
}
fn native_map_values(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (_, vals, size) = map_arrays(vm, r);
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let data = vm.alloc_array("[Ljava/lang/Object;", size.max(0) as usize, Val::Ref(0))?;
    for i in 0..size {
        let v = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i as usize] } else { Val::Ref(0) };
        if let ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[i as usize] = v; }
    }
    vm.set_instance_field(list, "size", Val::Int(size))?;
    vm.set_instance_field(list, "data", Val::Ref(data))?;
    Ok(Val::Ref(list))
}
fn native_map_entry_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, vals, size) = map_arrays(vm, r);
    let set = vm.alloc_obj("Ljava/util/HashSet;")?;
    let nm = vm.alloc_obj("Ljava/util/HashMap;")?;
    let nk = vm.alloc_array("[Ljava/lang/Object;", size.max(1) as usize, Val::Ref(0))?;
    let nv = vm.alloc_array("[Ljava/lang/Object;", size.max(1) as usize, Val::Ref(0))?;
    for i in 0..size {
        let k = if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[i as usize] } else { Val::Ref(0) };
        let v = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i as usize] } else { Val::Ref(0) };
        let e = vm.alloc_obj("Ljava/util/HashMap$Entry;")?;
        vm.set_instance_field(e, "key", k)?;
        vm.set_instance_field(e, "value", v)?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(nk)?.data { a[i as usize] = Val::Ref(e); }
        if let ObjData::Array(ref mut a) = vm.obj_mut(nv)?.data { a[i as usize] = Val::Ref(e); }
    }
    vm.set_instance_field(nm, "keys", Val::Ref(nk))?;
    vm.set_instance_field(nm, "vals", Val::Ref(nv))?;
    vm.set_instance_field(nm, "size", Val::Int(size))?;
    vm.set_instance_field(set, "map", Val::Ref(nm))?;
    Ok(Val::Ref(set))
}
fn native_map_put_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // iterate the other map
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if other != 0 {
        let entries = vm.invoke_virtual(other, "entrySet()Ljava/util/Set;", &[])?;
        let it = vm.invoke_virtual(entries.as_ref(), "iterator()Ljava/util/Iterator;", &[])?;
        loop {
            let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[])?.as_int();
            if has == 0 { break; }
            let e = vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[])?;
            let k = vm.invoke_virtual(e.as_ref(), "getKey()Ljava/lang/Object;", &[])?;
            let v = vm.invoke_virtual(e.as_ref(), "getValue()Ljava/lang/Object;", &[])?;
            vm.invoke_virtual(args[0].as_ref(), "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, v])?;
        }
    }
    Ok(Val::Int(0))
}
fn native_map_compute_if_absent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let f = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let cur = native_map_get(vm, &[Val::Ref(r), k])?.as_ref();
    if cur != 0 { return Ok(Val::Ref(cur)); }
    let nv = vm.invoke_virtual(f, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    vm.invoke_virtual(r, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, nv])?;
    Ok(nv)
}

// ---- HashSet ----
fn set_map(vm: &mut Vm, r: u32) -> Result<u32, VmError> {
    match vm.get_instance_field(r, "map")? { Val::Ref(m) => Ok(m), _ => Ok(0) }
}
fn native_set_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    vm.invoke_virtual(m, "<init>()V", &[])?;
    vm.set_instance_field(r, "map", Val::Ref(m))?;
    Ok(Val::Int(0))
}
fn native_set_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = set_map(vm, r)?;
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    if map_find(vm, m, k).is_some() { return Ok(Val::Int(0)); }
    vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, Val::Ref(r)])?;
    Ok(Val::Int(1))
}
fn native_set_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    Ok(Val::Int(if map_find(vm, m, args.get(1).copied().unwrap_or(Val::Ref(0))).is_some() { 1 } else { 0 }))
}
fn native_set_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    if map_find(vm, m, k).is_none() { return Ok(Val::Int(0)); }
    vm.invoke_virtual(m, "remove(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    Ok(Val::Int(1))
}
fn native_set_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    Ok(Val::Int(map_size(vm, m)))
}
fn native_set_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    Ok(Val::Int(if map_size(vm, m) == 0 { 1 } else { 0 }))
}
fn native_set_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    let ks = vm.invoke_virtual(m, "keySet()Ljava/util/Set;", &[])?;
    // keySet returns a set whose map has keys; build an array iterator over its keys
    let hm = set_map(vm, ks.as_ref())?;
    let (keys, _, size) = map_arrays(vm, hm);
    let it = vm.alloc_obj("Ljava/util/HashMap$KeyIterator;")?;
    vm.set_instance_field(it, "keys", Val::Ref(keys))?;
    vm.set_instance_field(it, "size", Val::Int(size))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    Ok(Val::Ref(it))
}

// ---- Arrays extras ----
fn native_arrays_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args[1].as_ref();
    let (la, lb) = {
        let ia = match vm.obj(a)?.data { ObjData::Array(ref x) => x.clone(), _ => return Err(VmError::Fatal(String::from("Arrays.equals non-array"))) };
        let ib = match vm.obj(b)?.data { ObjData::Array(ref x) => x.clone(), _ => return Err(VmError::Fatal(String::from("Arrays.equals non-array"))) };
        (ia, ib)
    };
    if la.len() != lb.len() { return Ok(Val::Int(0)); }
    for i in 0..la.len() {
        if la[i].as_ref() != lb[i].as_ref() {
            if let (Some(x), Some(y)) = (vm.str_of(la[i].as_ref()).map(String::from), vm.str_of(lb[i].as_ref()).map(String::from)) {
                if x == y { continue; }
            }
            return Ok(Val::Int(0));
        }
    }
    Ok(Val::Int(1))
}
fn native_arrays_hashcode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut h: i32 = 1;
    let __vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    {
        {
            for v in __vals.iter() {
                let o2 = v.as_ref();
                let e = if o2 == 0 { 0 } else if let Some(s) = vm.str_of(o2).map(String::from) {
                    let mut x: i32 = 0; for c in s.chars() { x = x.wrapping_mul(31).wrapping_add(c as i32); } x
                } else { vm.invoke_virtual(o2, "hashCode()I", &[]).map(|v| v.as_int()).unwrap_or(0) };
                h = h.wrapping_mul(31).wrapping_add(e);
            }
        }
    }
    Ok(Val::Int(h))
}
fn native_arrays_copy_of2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let out = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    let srclen = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len(), _ => 0 };
    for i in 0..n.min(srclen) {
        let v = if let ObjData::Array(ref a) = vm.obj(arr)?.data { a[i] } else { Val::Ref(0) };
        if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = v; }
    }
    Ok(Val::Ref(out))
}
fn native_arrays_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut s = String::from("[");
    let __vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    {
        {
            for (i, v) in __vals.iter().enumerate() {
                if i > 0 { s.push_str(", "); }
                let o2 = v.as_ref();
                if o2 == 0 { s.push_str("null"); }
                else if let Some(x) = vm.str_of(o2) { s.push_str(x); }
                else { let t = vm.invoke_virtual(o2, "toString()Ljava/lang/String;", &[])?; if let Some(x) = vm.str_of(t.as_ref()) { s.push_str(x); } }
            }
        }
    }
    s.push(']');
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}

// ---- atomics ----
fn native_atomic_int_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(0))?; Ok(Val::Int(0))
}
fn native_atomic_int_init_val(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0))
}
fn atomic_get(vm: &Vm, r: u32) -> i32 { match vm.get_instance_field(r, "value") { Ok(Val::Int(v)) => v, _ => 0 } }
fn native_atomic_int_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(atomic_get(vm, args[0].as_ref()))) }
fn native_atomic_int_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0))
}
fn native_atomic_int_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let v = atomic_get(vm, r).wrapping_add(1);
    vm.set_instance_field(r, "value", Val::Int(v))?; Ok(Val::Int(v))
}
fn native_atomic_int_get_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let v = atomic_get(vm, r);
    vm.set_instance_field(r, "value", Val::Int(v.wrapping_add(1)))?; Ok(Val::Int(v))
}
fn native_atomic_int_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let v = atomic_get(vm, r).wrapping_sub(1);
    vm.set_instance_field(r, "value", Val::Int(v))?; Ok(Val::Int(v))
}
fn native_atomic_int_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let v = atomic_get(vm, r).wrapping_add(args.get(1).map(|v| v.as_int()).unwrap_or(0));
    vm.set_instance_field(r, "value", Val::Int(v))?; Ok(Val::Int(v))
}
fn native_atomic_int_get_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let v = atomic_get(vm, r);
    vm.set_instance_field(r, "value", Val::Int(v.wrapping_add(args.get(1).map(|v| v.as_int()).unwrap_or(0))))?; Ok(Val::Int(v))
}
fn native_atomic_int_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = atomic_get(vm, r);
    let expect = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if cur == expect { vm.set_instance_field(r, "value", Val::Int(args.get(2).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_atomic_int_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = atomic_get(vm, r);
    vm.set_instance_field(r, "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(cur))
}
fn native_atomic_int_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = format!("{}", atomic_get(vm, args[0].as_ref()));
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_atomic_ref_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", args.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0))
}
fn native_atomic_ref_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(vm.get_instance_field(args[0].as_ref(), "value")?)
}
fn native_atomic_ref_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", args.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0))
}
fn native_atomic_ref_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cur = vm.get_instance_field(r, "value")?.as_ref();
    let expect = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if cur == expect {
        vm.set_instance_field(r, "value", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_atomic_ref_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = vm.get_instance_field(r, "value")?;
    vm.set_instance_field(r, "value", args.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(cur)
}

// ---- AtomicLong / AtomicBoolean ----
fn native_atomic_long_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Long(0))?; Ok(Val::Int(0)) }
fn native_atomic_long_init_val(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Long(args.get(1).map(|v| v.as_long()).unwrap_or(0)))?; Ok(Val::Int(0)) }
fn atomic_long_get(vm: &Vm, r: u32) -> i64 { match vm.get_instance_field(r, "value") { Ok(Val::Long(v)) => v, Ok(Val::Int(v)) => v as i64, _ => 0 } }
fn native_atomic_long_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(atomic_long_get(vm, args[0].as_ref()))) }
fn native_atomic_long_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Long(args.get(1).map(|v| v.as_long()).unwrap_or(0)))?; Ok(Val::Int(0)) }
fn native_atomic_long_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let v = atomic_long_get(vm, r).wrapping_add(1); vm.set_instance_field(r, "value", Val::Long(v))?; Ok(Val::Long(v)) }
fn native_atomic_long_get_inc(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let v = atomic_long_get(vm, r); vm.set_instance_field(r, "value", Val::Long(v.wrapping_add(1)))?; Ok(Val::Long(v)) }
fn native_atomic_long_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let v = atomic_long_get(vm, r).wrapping_sub(1); vm.set_instance_field(r, "value", Val::Long(v))?; Ok(Val::Long(v)) }
fn native_atomic_long_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let v = atomic_long_get(vm, r).wrapping_add(args.get(1).map(|v| v.as_long()).unwrap_or(0)); vm.set_instance_field(r, "value", Val::Long(v))?; Ok(Val::Long(v)) }
fn native_atomic_long_get_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let v = atomic_long_get(vm, r); vm.set_instance_field(r, "value", Val::Long(v.wrapping_add(args.get(1).map(|v| v.as_long()).unwrap_or(0))))?; Ok(Val::Long(v)) }
fn native_atomic_long_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = atomic_long_get(vm, r);
    let expect = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    if cur == expect { vm.set_instance_field(r, "value", Val::Long(args.get(2).map(|v| v.as_long()).unwrap_or(0)))?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_atomic_long_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0].as_ref(); let cur = atomic_long_get(vm, r); vm.set_instance_field(r, "value", Val::Long(args.get(1).map(|v| v.as_long()).unwrap_or(0)))?; Ok(Val::Long(cur)) }
fn atomic_bool_get(vm: &Vm, r: u32) -> i32 { match vm.get_instance_field(r, "value") { Ok(Val::Int(v)) => v, _ => 0 } }
fn native_atomic_bool_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Int(0))?; Ok(Val::Int(0)) }
fn native_atomic_bool_init_val(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Int(if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?; Ok(Val::Int(0)) }
fn native_atomic_bool_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if atomic_bool_get(vm, args[0].as_ref()) != 0 { 1 } else { 0 })) }
fn native_atomic_bool_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { vm.set_instance_field(args[0].as_ref(), "value", Val::Int(if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?; Ok(Val::Int(0)) }
fn native_atomic_bool_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = atomic_bool_get(vm, r) != 0;
    let expect = args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0;
    if cur == expect { vm.set_instance_field(r, "value", Val::Int(if args.get(2).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?; Ok(Val::Int(1)) } else { Ok(Val::Int(0)) }
}
fn native_atomic_bool_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let cur = atomic_bool_get(vm, r);
    vm.set_instance_field(r, "value", Val::Int(if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?;
    Ok(Val::Int(if cur != 0 { 1 } else { 0 }))
}

// ---- AtomicReferenceFieldUpdater (field reflection on VM objects) ----
fn native_updater_new(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args: tclass, vclass, fieldName
    let name = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?;
    let s = vm.alloc_string(&name);
    vm.set_instance_field(r, "field", Val::Ref(s))?;
    Ok(Val::Ref(r))
}
fn updater_field(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "field") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn native_updater_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_field(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if f.is_empty() || obj == 0 { return Ok(Val::Ref(0)); }
    match vm.get_instance_field(obj, &f) { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}
fn native_updater_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_field(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let val = args.get(2).copied().unwrap_or(Val::Ref(0));
    if !f.is_empty() && obj != 0 { let _ = vm.set_instance_field(obj, &f, val); }
    Ok(Val::Int(0))
}
fn native_updater_cas(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_field(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let expect = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let new = args.get(3).copied().unwrap_or(Val::Ref(0));
    if f.is_empty() || obj == 0 { return Ok(Val::Int(0)); }
    let cur = match vm.get_instance_field(obj, &f) { Ok(Val::Ref(r)) => r, _ => 0 };
    if cur == expect {
        let _ = vm.set_instance_field(obj, &f, new);
        Ok(Val::Int(1))
    } else { Ok(Val::Int(0)) }
}
fn native_updater_get_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = updater_field(vm, args[0].as_ref());
    let obj = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let new = args.get(2).copied().unwrap_or(Val::Ref(0));
    if f.is_empty() || obj == 0 { return Ok(Val::Ref(0)); }
    let cur = match vm.get_instance_field(obj, &f) { Ok(Val::Ref(r)) => r, _ => 0 };
    let _ = vm.set_instance_field(obj, &f, new);
    Ok(Val::Ref(cur))
}

// ---- System extras ----
fn native_arraycopy(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let src = args[0].as_ref(); let sp = args[1].as_int();
    let dst = args[2].as_ref(); let dp = args[3].as_int();
    let len = args[4].as_int();
    if src == 0 || dst == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "arraycopy")); }
    let vals: Vec<Val> = {
        let o = vm.obj(src)?;
        match &o.data { ObjData::Array(a) => {
            let end = (sp + len) as usize;
            if sp < 0 || len < 0 || end > a.len() { return Err(vm.make_exception("Ljava/lang/ArrayIndexOutOfBoundsException;", "arraycopy")); }
            a[sp as usize..end].to_vec()
        }, _ => return Err(VmError::Fatal(String::from("arraycopy non-array"))) }
    };
    {
        let o = vm.obj(dst)?;
        match &o.data { ObjData::Array(a) => {
            let end = (dp + len) as usize;
            if dp < 0 || len < 0 || end > a.len() { return Err(vm.make_exception("Ljava/lang/ArrayIndexOutOfBoundsException;", "arraycopy")); }
        }, _ => return Err(VmError::Fatal(String::from("arraycopy non-array"))) }
    }
    for (i, v) in vals.iter().enumerate() {
        if let ObjData::Array(ref mut a) = vm.obj_mut(dst)?.data { a[dp as usize + i] = *v; }
    }
    Ok(Val::Int(0))
}

// HashMap$Entry + HashMap$KeyIterator (needed by entrySet/keySet iterators)
pub fn register_map_helpers(vm: &mut Vm) {
    vm.reg_class("Ljava/util/HashMap$Entry;", Some("Ljava/lang/Object;"), &["Ljava/util/Map$Entry;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap$Entry;", "key", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap$Entry;", "value", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/HashMap$Entry;", "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_entry_init);
    vm.reg_method("Ljava/util/HashMap$Entry;", "getKey", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_key);
    vm.reg_method("Ljava/util/HashMap$Entry;", "getValue", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_value);
    vm.reg_method("Ljava/util/HashMap$Entry;", "setValue", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_entry_set_value);
    vm.reg_method("Ljava/util/HashMap$Entry;", "hashCode", "()I", ACC_PUBLIC, native_entry_hash);
    vm.reg_method("Ljava/util/HashMap$Entry;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_entry_to_string);

    vm.reg_class("Ljava/util/HashMap$KeyIterator;", Some("Ljava/lang/Object;"), &["Ljava/util/Iterator;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "keys", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "size", "I");
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "index", "I");
    vm.reg_method("Ljava/util/HashMap$KeyIterator;", "hasNext", "()Z", ACC_PUBLIC, native_keyit_has_next);
    vm.reg_method("Ljava/util/HashMap$KeyIterator;", "next", "()Ljava/lang/Object;", ACC_PUBLIC, native_keyit_next);
}

fn native_entry_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "key", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "value", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_entry_get_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(vm.get_instance_field(args[0].as_ref(), "key")?) }
fn native_entry_get_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(vm.get_instance_field(args[0].as_ref(), "value")?) }
fn native_entry_set_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let old = vm.get_instance_field(args[0].as_ref(), "value")?;
    vm.set_instance_field(args[0].as_ref(), "value", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(old)
}
fn native_entry_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = vm.get_instance_field(args[0].as_ref(), "key")?.as_ref();
    let v = vm.get_instance_field(args[0].as_ref(), "value")?.as_ref();
    let hk = if k == 0 { 0 } else if let Some(s) = vm.str_of(k).map(String::from) { let mut x: i32 = 0; for c in s.chars() { x = x.wrapping_mul(31).wrapping_add(c as i32); } x } else { vm.invoke_virtual(k, "hashCode()I", &[]).map(|v| v.as_int()).unwrap_or(0) };
    let hv = if v == 0 { 0 } else if let Some(s) = vm.str_of(v).map(String::from) { let mut x: i32 = 0; for c in s.chars() { x = x.wrapping_mul(31).wrapping_add(c as i32); } x } else { vm.invoke_virtual(v, "hashCode()I", &[]).map(|v| v.as_int()).unwrap_or(0) };
    Ok(Val::Int(hk ^ hv))
}
fn native_entry_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = String::from("entry");
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_keyit_has_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match vm.get_instance_field(r, "index")? { Val::Int(v) => v, _ => 0 };
    let size = match vm.get_instance_field(r, "size")? { Val::Int(v) => v, _ => 0 };
    Ok(Val::Int(if idx < size { 1 } else { 0 }))
}
fn native_keyit_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match vm.get_instance_field(r, "index")? { Val::Int(v) => v, _ => 0 };
    let keys = match vm.get_instance_field(r, "keys")? { Val::Ref(k) => k, _ => 0 };
    let size = match vm.get_instance_field(r, "size")? { Val::Int(v) => v, _ => 0 };
    if idx >= size { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "key iterator exhausted")); }
    vm.set_instance_field(r, "index", Val::Int(idx + 1))?;
    if let ObjData::Array(ref a) = vm.obj(keys)?.data { Ok(a[idx as usize]) } else { Ok(Val::Ref(0)) }
}
