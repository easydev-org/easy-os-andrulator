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
    vm.reg_inst_field("Ljava/util/Locale;", "tag", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/Locale;", "getDefault", "()Ljava/util/Locale;", ACC_PUBLIC | ACC_STATIC, native_locale_get_default);
    vm.reg_method("Ljava/util/Locale;", "getDefault", "(Ljava/util/Locale$Category;)Ljava/util/Locale;", ACC_PUBLIC | ACC_STATIC, native_locale_get_default);
    vm.reg_method("Ljava/util/Locale;", "setDefault", "(Ljava/util/Locale;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Locale;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_locale_init_tag);
    vm.reg_method("Ljava/util/Locale;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_locale_init_lang_country);
    vm.reg_method("Ljava/util/Locale;", "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_locale_init_lang_country);
    vm.reg_method("Ljava/util/Locale;", "forLanguageTag", "(Ljava/lang/String;)Ljava/util/Locale;", ACC_PUBLIC | ACC_STATIC, native_locale_for_language_tag);
    vm.reg_method("Ljava/util/Locale;", "toLanguageTag", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_to_language_tag);
    vm.reg_method("Ljava/util/Locale;", "getLanguage", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_language);
    vm.reg_method("Ljava/util/Locale;", "getISOCountries", "()[Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let cs = ["US","GB","DE","FR","IT","ES","CA","AU","JP","CN","KR","IN","BR","RU","NL","PL","SE","NO","FI","DK","CZ","AT","CH","BE","GR","PT","MX","AR","TR","UA","IL","SA","AE","EG","ZA","NG","ID","TH","VN","PH","MY","SG","NZ","IE","HU","RO","BG","HR","SK","SI","LT","LV","EE"];
        let arr = vm.alloc_array("[Ljava/lang/String;", cs.len(), Val::Ref(0))?;
        for (i, c) in cs.iter().enumerate() { let sr = vm.alloc_string(c); if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(sr); } }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/util/Locale;", "getISOLanguages", "()[Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let ls = ["en","de","fr","it","es","pt","ru","zh","ja","ko","nl","pl","sv","no","fi","da","cs","sk","hu","ro","bg","el","tr","uk","iw","ar","hi","th","vi","id","ms"];
        let arr = vm.alloc_array("[Ljava/lang/String;", ls.len(), Val::Ref(0))?;
        for (i, c) in ls.iter().enumerate() { let sr = vm.alloc_string(c); if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[i] = Val::Ref(sr); } }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/util/Locale;", "getCountry", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_country);
    vm.reg_method("Ljava/util/Locale;", "getISO3Language", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_language);
    vm.reg_method("Ljava/util/Locale;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_to_string);
    vm.reg_method("Ljava/util/Locale;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_locale_equals);
    vm.reg_method("Ljava/util/Locale;", "hashCode", "()I", ACC_PUBLIC, native_locale_hash);
    vm.reg_method("Ljava/util/Locale;", "getScript", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let t = locale_tag(vm, args[0].as_ref());
        let parts: Vec<&str> = t.split('-').collect();
        let script = parts.get(1).filter(|x| x.len() == 4).copied().unwrap_or("");
        let r = vm.alloc_string(script); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/util/Locale;", "getVariant", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _args| { let r = vm.alloc_string(""); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/util/Locale;", "getISO3Country", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_country);
    vm.reg_method("Ljava/util/Locale;", "getDisplayName", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_to_language_tag);
    vm.reg_method("Ljava/util/Locale;", "getDisplayName", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_locale_to_language_tag);
    vm.reg_method("Ljava/util/Locale;", "getDisplayLanguage", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_language);
    vm.reg_method("Ljava/util/Locale;", "getDisplayCountry", "()Ljava/lang/String;", ACC_PUBLIC, native_locale_get_country);
    vm.reg_method("Ljava/util/Locale;", "getDisplayCountry", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_locale_get_country);
    vm.reg_method("Ljava/util/Locale;", "getDisplayLanguage", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_locale_get_language);
    vm.reg_method("Ljava/util/Locale;", "getDisplayVariant", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/util/Locale;", "getDisplayVariant", "(Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/util/Locale;", "getAvailableLocales", "()[Ljava/util/Locale;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let arr = vm.alloc_array("[Ljava/util/Locale;", 2, Val::Ref(0))?;
        let a = vm.alloc_obj("Ljava/util/Locale;")?; let s1 = vm.alloc_string("en_US"); vm.set_instance_field(a, "tag", Val::Ref(s1))?;
        let b = vm.alloc_obj("Ljava/util/Locale;")?; let s2 = vm.alloc_string("en_GB"); vm.set_instance_field(b, "tag", Val::Ref(s2))?;
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[0] = Val::Ref(a); v[1] = Val::Ref(b); }
        Ok(Val::Ref(arr))
    });
    vm.reg_class("Ljava/util/Locale$Builder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/Locale$Builder;", "tag", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/Locale$Builder;", "<init>", "()V", ACC_PUBLIC, |vm, args| {
        let s = vm.alloc_string(""); vm.set_instance_field(args[0].as_ref(), "tag", Val::Ref(s))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Locale$Builder;", "setLanguage", "(Ljava/lang/String;)Ljava/util/Locale$Builder;", ACC_PUBLIC, |vm, args| {
        let lang = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let s = vm.alloc_string(&lang); let r = args[0].as_ref(); vm.set_instance_field(r, "tag", Val::Ref(s))?; Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/util/Locale$Builder;", "setScript", "(Ljava/lang/String;)Ljava/util/Locale$Builder;", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let cur = match vm.get_instance_field(r, "tag") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        let sc = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let tag = if cur.is_empty() { sc } else { alloc::format!("{}-{}", cur, sc) };
        let s = vm.alloc_string(&tag); vm.set_instance_field(r, "tag", Val::Ref(s))?; Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/util/Locale$Builder;", "setRegion", "(Ljava/lang/String;)Ljava/util/Locale$Builder;", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let cur = match vm.get_instance_field(r, "tag") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        let rg = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let tag = if cur.is_empty() { rg } else { alloc::format!("{}-{}", cur, rg) };
        let s = vm.alloc_string(&tag); vm.set_instance_field(r, "tag", Val::Ref(s))?; Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/util/Locale$Builder;", "build", "()Ljava/util/Locale;", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let tag = match vm.get_instance_field(r, "tag") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::from("en") };
        let loc = vm.alloc_obj("Ljava/util/Locale;")?;
        let ts = vm.alloc_string(&tag); vm.set_instance_field(loc, "tag", Val::Ref(ts))?; Ok(Val::Ref(loc))
    });
    vm.reg_class("Ljava/io/PrintStream;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/PrintStream;", "println", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_println);
    vm.reg_method("Ljava/io/PrintStream;", "println", "(Ljava/lang/String;)V", ACC_PUBLIC, native_println);
    vm.reg_method("Ljava/io/PrintStream;", "print", "(Ljava/lang/String;)V", ACC_PUBLIC, native_println);
    vm.reg_class("Ljava/io/File;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/File;", "path", "Ljava/lang/String;");
    vm.reg_method("Ljava/io/File;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_file_init);
    vm.reg_method("Ljava/io/File;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_file_init2);
    vm.reg_method("Ljava/io/File;", "<init>", "(Ljava/io/File;Ljava/lang/String;)V", ACC_PUBLIC, native_file_init_parent);
    vm.reg_method("Ljava/io/File;", "exists", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "isFile", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "isDirectory", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "canRead", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "canWrite", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "length", "()J", ACC_PUBLIC, native_long_zero);
    vm.reg_method("Ljava/io/File;", "lastModified", "()J", ACC_PUBLIC, native_long_zero);
    vm.reg_method("Ljava/io/File;", "mkdir", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "mkdirs", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "delete", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "createNewFile", "()Z", ACC_PUBLIC, native_file_false);
    vm.reg_method("Ljava/io/File;", "getPath", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_path);
    vm.reg_method("Ljava/io/File;", "getAbsolutePath", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_path);
    vm.reg_method("Ljava/io/File;", "getCanonicalPath", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_path);
    vm.reg_method("Ljava/io/File;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_name);
    vm.reg_method("Ljava/io/File;", "getParent", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_parent);
    vm.reg_method("Ljava/io/File;", "getParentFile", "()Ljava/io/File;", ACC_PUBLIC, native_file_get_parent_file);
    vm.reg_method("Ljava/io/File;", "getAbsoluteFile", "()Ljava/io/File;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/io/File;", "getCanonicalFile", "()Ljava/io/File;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/io/File;", "listFiles", "()[Ljava/io/File;", ACC_PUBLIC, native_file_list_files);
    vm.reg_method("Ljava/io/File;", "list", "()[Ljava/lang/String;", ACC_PUBLIC, native_file_list);
    vm.reg_method("Ljava/io/File;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_file_get_path);
    vm.reg_method("Ljava/io/File;", "hashCode", "()I", ACC_PUBLIC, native_file_hash);
    vm.reg_method("Ljava/io/File;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_file_equals);
    vm.reg_method("Ljava/io/File;", "isAbsolute", "()Z", ACC_PUBLIC, native_file_true);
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
    vm.reg_method("Ljava/lang/Throwable;", "getLocalizedMessage", "()Ljava/lang/String;", ACC_PUBLIC, native_throwable_message);
    vm.reg_method("Ljava/lang/Throwable;", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", ACC_PUBLIC, native_throwable_init_cause);
    vm.reg_method("Ljava/lang/Throwable;", "getCause", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_throwable_get_cause);
    vm.reg_method("Ljava/lang/Throwable;", "addSuppressed", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "getSuppressed", "()[Ljava/lang/Throwable;", ACC_PUBLIC, native_empty_suppressed);
    vm.reg_method("Ljava/lang/Throwable;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_throwable_tostring);
    vm.reg_method("Ljava/lang/Throwable;", "getStackTrace", "()[Ljava/lang/StackTraceElement;", ACC_PUBLIC, native_empty_stacktrace);
    vm.reg_method("Ljava/lang/Throwable;", "getCause", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_throwable_get_cause);
    vm.reg_method("Ljava/lang/Throwable;", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", ACC_PUBLIC, native_identity_arg1);
    vm.reg_method("Ljava/lang/Throwable;", "addSuppressed", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "getSuppressed", "()[Ljava/lang/Throwable;", ACC_PUBLIC, native_empty_throwables);
    vm.reg_method("Ljava/lang/Throwable;", "fillInStackTrace", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/lang/Throwable;", "printStackTrace", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "printStackTrace", "(Ljava/io/PrintStream;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "printStackTrace", "(Ljava/io/PrintWriter;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "setStackTrace", "([Ljava/lang/StackTraceElement;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_throwable_init_cause2);
    vm.reg_method("Ljava/lang/Throwable;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_inst_field("Ljava/lang/StackTraceElement;", "declaringClass", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/StackTraceElement;", "methodName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/StackTraceElement;", "fileName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/StackTraceElement;", "lineNumber", "I");
    vm.reg_method("Ljava/lang/StackTraceElement;", "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)V", ACC_PUBLIC, native_ste_init);
    vm.reg_method("Ljava/lang/StackTraceElement;", "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_ste_init3);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getClassName", "()Ljava/lang/String;", ACC_PUBLIC, native_ste_class);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getMethodName", "()Ljava/lang/String;", ACC_PUBLIC, native_ste_method);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getFileName", "()Ljava/lang/String;", ACC_PUBLIC, native_ste_file);
    vm.reg_method("Ljava/lang/StackTraceElement;", "getLineNumber", "()I", ACC_PUBLIC, native_ste_line);
    vm.reg_method("Ljava/lang/StackTraceElement;", "isNativeMethod", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/StackTraceElement;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_ste_tostring);
    vm.reg_class("Ljava/lang/Error;", Some("Ljava/lang/Throwable;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/AssertionError;", Some("Ljava/lang/Error;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/AssertionError;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| {
        let msg = if let Some(Val::Ref(r)) = a.get(1) {
            if *r != 0 { vm.invoke_virtual(*r, "toString()Ljava/lang/String;", &[]).ok().and_then(|v| vm.str_of(v.as_ref()).map(String::from)).unwrap_or_default() } else { String::new() }
        } else { String::new() };
        let sr = vm.alloc_string(&msg); vm.set_instance_field(a[0].as_ref(), "detailMessage", Val::Ref(sr))?; Ok(Val::Int(0))
    });
    for sig in ["()V", "(Ljava/lang/String;)V", "(Ljava/lang/String;Ljava/lang/Throwable;)V", "(Z)V", "(ZI)V", "(ZLjava/lang/String;)V", "(ZLjava/lang/Object;)V"] {
        vm.reg_method("Ljava/lang/AssertionError;", "<init>", sig, ACC_PUBLIC, native_noop);
    }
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
    vm.reg_method("Ljava/lang/ref/Reference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_wr_get);
    vm.reg_method("Ljava/lang/ref/Reference;", "clear", "()V", ACC_PUBLIC, native_wr_clear);
    vm.reg_method("Ljava/lang/ref/Reference;", "enqueue", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/ref/Reference;", "isEnqueued", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_class("Ljava/lang/ref/ReferenceQueue;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/ref/ReferenceQueue;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ref/ReferenceQueue;", "poll", "()Ljava/lang/ref/Reference;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/ref/ReferenceQueue;", "remove", "()Ljava/lang/ref/Reference;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/ref/ReferenceQueue;", "remove", "(J)Ljava/lang/ref/Reference;", ACC_PUBLIC, native_null_ref);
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
    // More java.util.function functional interfaces (used by streams/APIs).
    for (d, mf, k) in [
        ("Ljava/util/function/ToLongFunction;", "applyAsLong", "(Ljava/lang/Object;)J"),
        ("Ljava/util/function/ToIntFunction;", "applyAsInt", "(Ljava/lang/Object;)I"),
        ("Ljava/util/function/ToDoubleFunction;", "applyAsDouble", "(Ljava/lang/Object;)D"),
        ("Ljava/util/function/IntFunction;", "apply", "(I)Ljava/lang/Object;"),
        ("Ljava/util/function/LongFunction;", "apply", "(J)Ljava/lang/Object;"),
        ("Ljava/util/function/DoubleFunction;", "apply", "(D)Ljava/lang/Object;"),
        ("Ljava/util/function/IntPredicate;", "test", "(I)Z"),
        ("Ljava/util/function/LongPredicate;", "test", "(J)Z"),
        ("Ljava/util/function/DoublePredicate;", "test", "(D)Z"),
        ("Ljava/util/function/IntConsumer;", "accept", "(I)V"),
        ("Ljava/util/function/LongConsumer;", "accept", "(J)V"),
        ("Ljava/util/function/DoubleConsumer;", "accept", "(D)V"),
        ("Ljava/util/function/IntSupplier;", "getAsInt", "()I"),
        ("Ljava/util/function/LongSupplier;", "getAsLong", "()J"),
        ("Ljava/util/function/DoubleSupplier;", "getAsDouble", "()D"),
        ("Ljava/util/function/IntBinaryOperator;", "applyAsInt", "(II)I"),
        ("Ljava/util/function/LongBinaryOperator;", "applyAsLong", "(JJ)J"),
        ("Ljava/util/function/DoubleBinaryOperator;", "applyAsDouble", "(DD)D"),
        ("Ljava/util/function/BinaryOperator;", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"),
        ("Ljava/util/function/UnaryOperator;", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;"),
        ("Ljava/util/function/BiConsumer;", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V"),
        ("Ljava/util/function/BiPredicate;", "test", "(Ljava/lang/Object;Ljava/lang/Object;)Z"),
        ("Ljava/util/function/ObjIntConsumer;", "accept", "(Ljava/lang/Object;I)V"),
        ("Ljava/util/function/ObjLongConsumer;", "accept", "(Ljava/lang/Object;J)V"),
        ("Ljava/util/function/ObjDoubleConsumer;", "accept", "(Ljava/lang/Object;D)V"),
        ("Ljava/util/function/BooleanSupplier;", "getAsBoolean", "()Z"),
        ("Ljava/lang/Runnable;", "run", "()V"),
        ("Ljava/util/concurrent/Callable;", "call", "()Ljava/lang/Object;"),
    ] {
        if vm.class_info(d).is_none() {
            vm.reg_class(d, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
        }
        vm.reg_method(d, mf, k, ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    }

    // ---- java.util.Timer / TimerTask ----
    vm.reg_class("Ljava/util/TimerTask;", Some("Ljava/lang/Object;"), &["Ljava/lang/Runnable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/TimerTask;", "cancelled", "I");
    vm.reg_inst_field("Ljava/util/TimerTask;", "when", "J");
    vm.reg_method("Ljava/util/TimerTask;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/TimerTask;", "cancel", "()Z", ACC_PUBLIC, native_timertask_cancel);
    vm.reg_method("Ljava/util/TimerTask;", "scheduledExecutionTime", "()J", ACC_PUBLIC, native_timertask_when);
    vm.reg_class("Ljava/util/Timer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Timer;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Timer;", "<init>", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Timer;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Timer;", "<init>", "(Ljava/lang/String;Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;J)V", ACC_PUBLIC, native_timer_schedule);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;JLjava/util/Date;)V", ACC_PUBLIC, native_timer_schedule_date);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;J)Ljava/util/TimerTask;", ACC_PUBLIC, native_timer_schedule_ret);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;JJ)V", ACC_PUBLIC, native_timer_schedule_period);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;JLjava/util/Date;)V", ACC_PUBLIC, native_timer_schedule_date);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;Ljava/util/Date;)V", ACC_PUBLIC, native_timer_schedule_at);
    vm.reg_method("Ljava/util/Timer;", "schedule", "(Ljava/util/TimerTask;Ljava/util/Date;J)V", ACC_PUBLIC, native_timer_schedule_at_period);
    vm.reg_method("Ljava/util/Timer;", "scheduleAtFixedRate", "(Ljava/util/TimerTask;JJ)V", ACC_PUBLIC, native_timer_schedule_fixed);
    vm.reg_method("Ljava/util/Timer;", "scheduleAtFixedRate", "(Ljava/util/TimerTask;Ljava/util/Date;J)V", ACC_PUBLIC, native_timer_schedule_fixed_date);
    vm.reg_method("Ljava/util/Timer;", "cancel", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Timer;", "purge", "()I", ACC_PUBLIC, native_zero2);

    // ---- java.util.StringTokenizer ----
    vm.reg_class("Ljava/util/StringTokenizer;", Some("Ljava/lang/Object;"), &["Ljava/util/Enumeration;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/StringTokenizer;", "str", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/StringTokenizer;", "delim", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/StringTokenizer;", "pos", "I");
    vm.reg_inst_field("Ljava/util/StringTokenizer;", "retDelims", "I");
    vm.reg_method("Ljava/util/StringTokenizer;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_st_init);
    vm.reg_method("Ljava/util/StringTokenizer;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_st_init);
    vm.reg_method("Ljava/util/StringTokenizer;", "<init>", "(Ljava/lang/String;Ljava/lang/String;Z)V", ACC_PUBLIC, native_st_init);
    vm.reg_method("Ljava/util/StringTokenizer;", "hasMoreTokens", "()Z", ACC_PUBLIC, native_st_has_more);
    vm.reg_method("Ljava/util/StringTokenizer;", "nextToken", "()Ljava/lang/String;", ACC_PUBLIC, native_st_next);
    vm.reg_method("Ljava/util/StringTokenizer;", "nextToken", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_st_next_delim);
    vm.reg_method("Ljava/util/StringTokenizer;", "hasMoreElements", "()Z", ACC_PUBLIC, native_st_has_more);
    vm.reg_method("Ljava/util/StringTokenizer;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC, native_st_next);
    vm.reg_method("Ljava/util/StringTokenizer;", "countTokens", "()I", ACC_PUBLIC, native_st_count);
    vm.reg_method("Ljava/util/StringTokenizer;", "isDelimiter", "(I)Z", ACC_PUBLIC | ACC_STATIC, native_st_is_delimiter);
    vm.reg_method("Ljava/util/StringTokenizer;", "isDelimiter", "(ILjava/lang/String;)Z", ACC_PUBLIC | ACC_STATIC, native_st_is_delimiter_str);

    // ---- java.io.ObjectInputStream / ObjectOutputStream (no-op serialization) ----
    vm.reg_class("Ljava/io/ObjectInputStream;", Some("Ljava/io/InputStream;"), &["Ljava/io/ObjectInput;"], ACC_PUBLIC);
    vm.reg_method("Ljava/io/ObjectInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readObject", "()Ljava/lang/Object;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/io/ObjectInputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectInputStream;", "available", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "defaultReadObject", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readInt", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readLong", "()J", ACC_PUBLIC, native_zero_long);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readBoolean", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readUTF", "()Ljava/lang/String;", ACC_PUBLIC, native_empty_str);
    vm.reg_class("Ljava/io/ObjectOutputStream;", Some("Ljava/io/OutputStream;"), &["Ljava/io/ObjectOutput;"], ACC_PUBLIC);
    vm.reg_method("Ljava/io/ObjectOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectOutputStream;", "writeObject", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectOutputStream;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectOutputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectOutputStream;", "defaultWriteObject", "()V", ACC_PUBLIC, native_noop);
    for (n, sig) in [("writeInt", "(I)V"), ("writeLong", "(J)V"), ("writeBoolean", "(Z)V"), ("writeByte", "(I)V"), ("writeShort", "(I)V"), ("writeChar", "(I)V"), ("writeFloat", "(F)V"), ("writeDouble", "(D)V"), ("writeUTF", "(Ljava/lang/String;)V"), ("write", "([B)V"), ("write", "([BII)V"), ("writeBytes", "(Ljava/lang/String;)V"), ("writeChars", "(Ljava/lang/String;)V"), ("writeInt", "(I)V")] {
        vm.reg_method("Ljava/io/ObjectOutputStream;", n, sig, ACC_PUBLIC, native_noop);
    }
    vm.reg_method("Ljava/io/ObjectInputStream;", "readByte", "()B", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readShort", "()S", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readChar", "()C", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readFloat", "()F", ACC_PUBLIC, |_vm, _a| Ok(Val::Float(0.0)));
    vm.reg_method("Ljava/io/ObjectInputStream;", "readDouble", "()D", ACC_PUBLIC, |_vm, _a| Ok(Val::Double(0.0)));
    vm.reg_method("Ljava/io/ObjectInputStream;", "readFully", "([B)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readFully", "([BII)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readUnsignedByte", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "readUnsignedShort", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectInputStream;", "skipBytes", "(I)I", ACC_PUBLIC, native_zero2);

    // java.io.StringWriter / StringReader (in-memory char streams)
    vm.reg_class("Ljava/io/StringWriter;", Some("Ljava/io/Writer;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/StringWriter;", "buf", "Ljava/lang/StringBuilder;");
    vm.reg_method("Ljava/io/StringWriter;", "<init>", "()V", ACC_PUBLIC, |vm, a| {
        let sb = vm.alloc_obj("Ljava/lang/StringBuilder;")?; vm.invoke_virtual(sb, "<init>()V", &[])?;
        vm.set_instance_field(a[0].as_ref(), "buf", Val::Ref(sb))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringWriter;", "<init>", "(I)V", ACC_PUBLIC, |vm, a| {
        let sb = vm.alloc_obj("Ljava/lang/StringBuilder;")?; vm.invoke_virtual(sb, "<init>()V", &[])?;
        vm.set_instance_field(a[0].as_ref(), "buf", Val::Ref(sb))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringWriter;", "write", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        if sb != 0 { vm.invoke_virtual(sb, "append(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[a.get(1).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringWriter;", "write", "(I)V", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        if sb != 0 { vm.invoke_virtual(sb, "append(C)Ljava/lang/StringBuilder;", &[a.get(1).copied().unwrap_or(Val::Int(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringWriter;", "write", "([CII)V", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        if sb != 0 { vm.invoke_virtual(sb, "append([CII)Ljava/lang/StringBuilder;", &[a.get(1).copied().unwrap_or(Val::Ref(0)), a.get(2).copied().unwrap_or(Val::Int(0)), a.get(3).copied().unwrap_or(Val::Int(0))])?; }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringWriter;", "append", "(Ljava/lang/CharSequence;)Ljava/io/StringWriter;", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        if sb != 0 { vm.invoke_virtual(sb, "append(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;", &[a.get(1).copied().unwrap_or(Val::Ref(0))])?; }
        Ok(a[0])
    });
    vm.reg_method("Ljava/io/StringWriter;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        if sb != 0 { return vm.invoke_virtual(sb, "toString()Ljava/lang/String;", &[]); }
        Ok(Val::Ref(vm.alloc_string("")))
    });
    vm.reg_method("Ljava/io/StringWriter;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/StringWriter;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/StringWriter;", "getBuffer", "()Ljava/lang/StringBuffer;", ACC_PUBLIC, |vm, a| {
        let sb = vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0);
        let b = vm.alloc_obj("Ljava/lang/StringBuffer;")?;
        vm.invoke_virtual(b, "<init>()V", &[])?;
        if sb != 0 { let s = vm.invoke_virtual(sb, "toString()Ljava/lang/String;", &[])?; vm.invoke_virtual(b, "append(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[s])?; }
        Ok(Val::Ref(b))
    });
    vm.reg_class("Ljava/io/StringReader;", Some("Ljava/io/Reader;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/StringReader;", "buf", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/StringReader;", "pos", "I");
    vm.reg_method("Ljava/io/StringReader;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        vm.set_instance_field(a[0].as_ref(), "buf", a.get(1).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(a[0].as_ref(), "pos", Val::Int(0))?; Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/io/StringReader;", "read", "()I", ACC_PUBLIC, |vm, a| {
        let s = vm.str_of(vm.get_instance_field(a[0].as_ref(), "buf").ok().map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let pos = vm.get_instance_field(a[0].as_ref(), "pos").map(|v| v.as_int()).unwrap_or(0);
        let chars: Vec<char> = s.chars().collect();
        if pos < 0 || pos as usize >= chars.len() { return Ok(Val::Int(-1)); }
        vm.set_instance_field(a[0].as_ref(), "pos", Val::Int(pos + 1))?;
        Ok(Val::Int(chars[pos as usize] as i32))
    });
    vm.reg_method("Ljava/io/StringReader;", "read", "([CII)I", ACC_PUBLIC, native_string_reader_read_arr);
    vm.reg_method("Ljava/io/StringReader;", "read", "([C)I", ACC_PUBLIC, native_string_reader_read_arr_all);
    vm.reg_method("Ljava/io/StringReader;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/StringReader;", "ready", "()Z", ACC_PUBLIC, native_true2);

    vm.reg_class("Ljava/io/ObjectInput;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/ObjectOutput;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/NotSerializableException;", Some("Ljava/io/ObjectStreamException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/ObjectStreamException;", Some("Ljava/io/IOException;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/InvalidObjectException;", Some("Ljava/io/ObjectStreamException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/StreamCorruptedException;", Some("Ljava/io/ObjectStreamException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/Externalizable;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/SerializablePermission;", Some("Ljava/security/BasicPermission;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/SerializablePermission2;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/BufferedInputStream;", Some("Ljava/io/FilterInputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/BufferedInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_inst_field("Ljava/io/BufferedInputStream;", "pb", "[B");
    vm.reg_inst_field("Ljava/io/BufferedInputStream;", "pbpos", "I");
    vm.reg_inst_field("Ljava/io/BufferedInputStream;", "pblen", "I");
    vm.reg_inst_field("Ljava/io/BufferedInputStream;", "marking", "Z");
    vm.reg_method("Ljava/io/BufferedInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_bis_init);
    vm.reg_method("Ljava/io/BufferedInputStream;", "<init>", "(Ljava/io/InputStream;I)V", ACC_PUBLIC, native_bis_init);
    vm.reg_method("Ljava/io/BufferedInputStream;", "read", "()I", ACC_PUBLIC, native_bis_read);
    vm.reg_method("Ljava/io/BufferedInputStream;", "read", "([BII)I", ACC_PUBLIC, native_bis_read_arr);
    vm.reg_method("Ljava/io/BufferedInputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/BufferedInputStream;", "available", "()I", ACC_PUBLIC, native_bis_available);
    vm.reg_method("Ljava/io/BufferedInputStream;", "mark", "(I)V", ACC_PUBLIC, native_bis_mark);
    vm.reg_method("Ljava/io/BufferedInputStream;", "reset", "()V", ACC_PUBLIC, native_bis_reset);
    vm.reg_method("Ljava/io/BufferedInputStream;", "markSupported", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_class("Ljava/io/BufferedOutputStream;", Some("Ljava/io/FilterOutputStream;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_dos_init);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "<init>", "(Ljava/io/OutputStream;I)V", ACC_PUBLIC, native_dos_init);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "write", "(I)V", ACC_PUBLIC, native_dos_write_byte);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "write", "([B)V", ACC_PUBLIC, native_dos_write_bytes);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "write", "([BII)V", ACC_PUBLIC, native_dos_write_bytes_range);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "flush", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_method("Ljava/io/BufferedOutputStream;", "close", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_class("Ljava/io/BufferedReader;", Some("Ljava/io/Reader;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/BufferedReader;", "in", "Ljava/io/Reader;");
    vm.reg_inst_field("Ljava/io/BufferedReader;", "pushback", "I");
    vm.reg_method("Ljava/io/BufferedReader;", "<init>", "(Ljava/io/Reader;)V", ACC_PUBLIC, native_reader_init);
    vm.reg_method("Ljava/io/BufferedReader;", "<init>", "(Ljava/io/Reader;I)V", ACC_PUBLIC, native_reader_init);
    vm.reg_method("Ljava/io/BufferedReader;", "read", "()I", ACC_PUBLIC, native_reader_read);
    vm.reg_method("Ljava/io/BufferedReader;", "read", "([CII)I", ACC_PUBLIC, native_reader_read_arr);
    vm.reg_method("Ljava/io/BufferedReader;", "read", "([C)I", ACC_PUBLIC, native_reader_read_arr_all);
    vm.reg_method("Ljava/io/BufferedReader;", "readLine", "()Ljava/lang/String;", ACC_PUBLIC, native_buffered_read_line);
    vm.reg_method("Ljava/io/BufferedReader;", "ready", "()Z", ACC_PUBLIC, native_reader_ready);
    vm.reg_method("Ljava/io/BufferedReader;", "close", "()V", ACC_PUBLIC, native_reader_close);
    vm.reg_method("Ljava/io/BufferedReader;", "skip", "(J)J", ACC_PUBLIC, native_reader_skip);
    vm.reg_method("Ljava/io/BufferedReader;", "markSupported", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/io/BufferedReader;", "mark", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/BufferedReader;", "reset", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/BufferedReader;", "lines", "()Ljava/util/stream/Stream;", ACC_PUBLIC, native_reader_lines);
    vm.reg_class("Ljava/io/InputStreamReader;", Some("Ljava/io/Reader;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/InputStreamReader;", "in", "Ljava/io/InputStream;");
    vm.reg_inst_field("Ljava/io/InputStreamReader;", "pending", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/InputStreamReader;", "ppos", "I");
    vm.reg_inst_field("Ljava/io/InputStreamReader;", "pushback", "I");
    vm.reg_method("Ljava/io/InputStreamReader;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_isr_init);
    vm.reg_method("Ljava/io/InputStreamReader;", "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V", ACC_PUBLIC, native_isr_init);
    vm.reg_method("Ljava/io/InputStreamReader;", "<init>", "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V", ACC_PUBLIC, native_isr_init);
    vm.reg_method("Ljava/io/InputStreamReader;", "read", "()I", ACC_PUBLIC, native_reader_read);
    vm.reg_method("Ljava/io/InputStreamReader;", "read", "([CII)I", ACC_PUBLIC, native_reader_read_arr);
    vm.reg_method("Ljava/io/InputStreamReader;", "read", "([C)I", ACC_PUBLIC, native_reader_read_arr_all);
    vm.reg_method("Ljava/io/InputStreamReader;", "ready", "()Z", ACC_PUBLIC, native_reader_ready);
    vm.reg_method("Ljava/io/InputStreamReader;", "close", "()V", ACC_PUBLIC, native_reader_close);
    vm.reg_method("Ljava/io/InputStreamReader;", "skip", "(J)J", ACC_PUBLIC, native_reader_skip);
    vm.reg_method("Ljava/io/InputStreamReader;", "getEncoding", "()Ljava/lang/String;", ACC_PUBLIC, native_isr_encoding);
    // java.io.FileReader: InputStreamReader over a FileInputStream
    vm.reg_class("Ljava/io/FileReader;", Some("Ljava/io/InputStreamReader;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/FileReader;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_fr_init);
    vm.reg_method("Ljava/io/FileReader;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, native_fr_init);
    vm.reg_method("Ljava/io/FileReader;", "<init>", "(Ljava/io/FileDescriptor;)V", ACC_PUBLIC, native_fr_init);
    vm.reg_class("Ljava/io/FileWriter;", Some("Ljava/io/OutputStreamWriter;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/FileWriter;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_fw_init);
    vm.reg_method("Ljava/io/FileWriter;", "<init>", "(Ljava/io/File;)V", ACC_PUBLIC, native_fw_init);
    vm.reg_method("Ljava/io/FileWriter;", "<init>", "(Ljava/lang/String;Z)V", ACC_PUBLIC, native_fw_init);
    vm.reg_method("Ljava/io/FileWriter;", "<init>", "(Ljava/io/File;Z)V", ACC_PUBLIC, native_fw_init);
    // java.io.BufferedWriter: forwards chars to the wrapped Writer
    vm.reg_class("Ljava/io/BufferedWriter;", Some("Ljava/io/Writer;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/BufferedWriter;", "out", "Ljava/io/Writer;");
    for sig in ["(Ljava/io/Writer;)V", "(Ljava/io/Writer;I)V"] {
        vm.reg_method("Ljava/io/BufferedWriter;", "<init>", sig, ACC_PUBLIC, |vm, a| {
            vm.set_instance_field(a[0].as_ref(), "out", a.get(1).copied().unwrap_or(Val::Ref(0)))?;
            Ok(Val::Int(0))
        });
    }
    for (n, sig) in [("write", "(I)V"), ("write", "([CII)V"), ("write", "([C)V"), ("write", "(Ljava/lang/String;)V"), ("write", "(Ljava/lang/String;II)V"), ("newLine", "()V"), ("flush", "()V"), ("close", "()V")] {
        vm.reg_method("Ljava/io/BufferedWriter;", n, sig, ACC_PUBLIC, native_bw_write);
    }
    vm.reg_class("Ljava/io/OutputStreamWriter;", Some("Ljava/io/Writer;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/OutputStreamWriter;", "out", "Ljava/io/OutputStream;");
    vm.reg_method("Ljava/io/OutputStreamWriter;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_osw_init);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "<init>", "(Ljava/io/OutputStream;Ljava/lang/String;)V", ACC_PUBLIC, native_osw_init);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "<init>", "(Ljava/io/OutputStream;Ljava/nio/charset/Charset;)V", ACC_PUBLIC, native_osw_init);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "write", "(Ljava/lang/String;)V", ACC_PUBLIC, native_osw_write);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "write", "(Ljava/lang/String;II)V", ACC_PUBLIC, native_osw_write_range);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "write", "([CII)V", ACC_PUBLIC, native_osw_write_chars);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "write", "(I)V", ACC_PUBLIC, native_osw_write_char);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "flush", "()V", ACC_PUBLIC, native_osw_flush);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "close", "()V", ACC_PUBLIC, native_osw_flush);
    vm.reg_method("Ljava/io/OutputStreamWriter;", "getEncoding", "()Ljava/lang/String;", ACC_PUBLIC, native_isr_encoding);

    // ---- java.util.concurrent.locks.ReentrantReadWriteLock ----
    vm.reg_class("Ljava/util/concurrent/locks/ReadWriteLock;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/concurrent/locks/ReadWriteLock;", "readLock", "()Ljava/util/concurrent/locks/Lock;", ACC_PUBLIC | ACC_ABSTRACT, native_null_ref);
    vm.reg_method("Ljava/util/concurrent/locks/ReadWriteLock;", "writeLock", "()Ljava/util/concurrent/locks/Lock;", ACC_PUBLIC | ACC_ABSTRACT, native_null_ref);
    vm.reg_class("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", Some("Ljava/lang/Object;"), &["Ljava/util/concurrent/locks/ReadWriteLock;", "Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "readLock", "Ljava/util/concurrent/locks/Lock;");
    vm.reg_inst_field("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "writeLock", "Ljava/util/concurrent/locks/Lock;");
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "<init>", "()V", ACC_PUBLIC, native_rrwl_init);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "<init>", "(Z)V", ACC_PUBLIC, native_rrwl_init);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "readLock", "()Ljava/util/concurrent/locks/Lock;", ACC_PUBLIC, native_rrwl_read_lock);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "writeLock", "()Ljava/util/concurrent/locks/Lock;", ACC_PUBLIC, native_rrwl_write_lock);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "isWriteLocked", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "isWriteLockedByCurrentThread", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "getReadHoldCount", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/util/concurrent/locks/ReentrantReadWriteLock;", "getWriteHoldCount", "()I", ACC_PUBLIC, native_zero2);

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
    vm.reg_method("Ljava/lang/Enum;", "valueOf", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;", ACC_PUBLIC | ACC_STATIC, native_enum_value_of);
    vm.reg_method("Ljava/lang/Enum;", "compareTo", "(Ljava/lang/Enum;)I", ACC_PUBLIC | ACC_FINAL, native_enum_compare_to);
    vm.reg_method("Ljava/lang/Enum;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_enum_compare_to_obj);

    // ---- java.lang.Byte/Short/Void/ClassLoader/Thread/ThreadLocal/System extras ----
    vm.reg_class("Ljava/lang/ClassLoader;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC | ACC_STATIC, native_new_classloader);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemResource", "(Ljava/lang/String;)Ljava/net/URL;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemResourceAsStream", "(Ljava/lang/String;)Ljava/io/InputStream;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemResources", "(Ljava/lang/String;)Ljava/util/Enumeration;", ACC_PUBLIC | ACC_STATIC, native_empty_enumeration);
    vm.reg_method("Ljava/lang/ClassLoader;", "getResource", "(Ljava/lang/String;)Ljava/net/URL;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/ClassLoader;", "getResources", "(Ljava/lang/String;)Ljava/util/Enumeration;", ACC_PUBLIC, native_empty_enumeration);
    vm.reg_method("Ljava/lang/ClassLoader;", "getResourceAsStream", "(Ljava/lang/String;)Ljava/io/InputStream;", ACC_PUBLIC, native_null_ref);
    // ---- java.text: SimpleDateFormat / DecimalFormat / ParsePosition ----
    // java.util.Date (OkHttp Date header parsing / F-Droid index timestamps)
    vm.reg_class("Ljava/util/Date;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Cloneable;", "Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Date;", "value", "J");
    vm.reg_method("Ljava/util/Date;", "<init>", "()V", ACC_PUBLIC, |vm, args| {
        let now = vm.host.wall_ms();
        vm.set_instance_field(args[0].as_ref(), "value", Val::Long(now))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Date;", "<init>", "(J)V", ACC_PUBLIC, |vm, args| {
        let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
        vm.set_instance_field(args[0].as_ref(), "value", Val::Long(v))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Date;", "<init>", "(IIIIII)V", ACC_PUBLIC, |vm, args| {
        // year (since 1900), month, date, hours, minutes, seconds (local; treat as UTC)
        let y = args.get(1).map(|x| x.as_int()).unwrap_or(70) + 1900;
        let mo = args.get(2).map(|x| x.as_int()).unwrap_or(0) + 1;
        let d = args.get(3).map(|x| x.as_int()).unwrap_or(1);
        let h = args.get(4).map(|x| x.as_int()).unwrap_or(0);
        let mi = args.get(5).map(|x| x.as_int()).unwrap_or(0);
        let se = args.get(6).map(|x| x.as_int()).unwrap_or(0);
        let ms = days_from_civil(y, mo, d) * 86_400_000 + ((h as i64) * 3600 + (mi as i64) * 60 + se as i64) * 1000;
        vm.set_instance_field(args[0].as_ref(), "value", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Date;", "getTime", "()J", ACC_PUBLIC, |vm, args| {
        match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => Ok(Val::Long(v)), _ => Ok(Val::Long(0)) }
    });
    vm.reg_method("Ljava/util/Date;", "setTime", "(J)V", ACC_PUBLIC, |vm, args| {
        let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
        vm.set_instance_field(args[0].as_ref(), "value", Val::Long(v))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Date;", "before", "(Ljava/util/Date;)Z", ACC_PUBLIC, |vm, args| {
        let a = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        Ok(Val::Int(if a < b { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/Date;", "after", "(Ljava/util/Date;)Z", ACC_PUBLIC, |vm, args| {
        let a = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        Ok(Val::Int(if a > b { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/Date;", "compareTo", "(Ljava/util/Date;)I", ACC_PUBLIC, |vm, args| {
        let a = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/Date;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, args| {
        let a = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "value") { Ok(Val::Long(v)) => v, _ => -1 };
        Ok(Val::Int(if a == b { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/util/Date;", "hashCode", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        Ok(Val::Int((v ^ (v >> 32)) as i32))
    });
    vm.reg_method("Ljava/util/Date;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let s = fmt_date_rfc(v);
        let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
    });
    vm.reg_method("Ljava/util/Date;", "parse", "(Ljava/lang/String;)J", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let text = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        Ok(Val::Long(parse_date_simple(&text)))
    });
    vm.reg_method("Ljava/util/Date;", "getYear", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (y, _, _, _, _, _, _) = civil_from_ms(v);
        Ok(Val::Int(y - 1900))
    });
    vm.reg_method("Ljava/util/Date;", "getMonth", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, mo, _, _, _, _, _) = civil_from_ms(v);
        Ok(Val::Int(mo - 1))
    });
    vm.reg_method("Ljava/util/Date;", "getDate", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, _, d, _, _, _, _) = civil_from_ms(v);
        Ok(Val::Int(d))
    });
    vm.reg_method("Ljava/util/Date;", "getHours", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, _, _, h, _, _, _) = civil_from_ms(v);
        Ok(Val::Int(h))
    });
    vm.reg_method("Ljava/util/Date;", "getMinutes", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, _, _, _, mi, _, _) = civil_from_ms(v);
        Ok(Val::Int(mi))
    });
    vm.reg_method("Ljava/util/Date;", "getSeconds", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, _, _, _, _, s, _) = civil_from_ms(v);
        Ok(Val::Int(s))
    });
    vm.reg_method("Ljava/util/Date;", "getDay", "()I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        let (_, _, _, _, _, _, wd) = civil_from_ms(v);
        Ok(Val::Int(wd))
    });
    vm.reg_method("Ljava/util/Date;", "getTimezoneOffset", "()I", ACC_PUBLIC, |vm, _args| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/Date;", "getTimeZoneOffset", "()I", ACC_PUBLIC, |vm, _args| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/Date;", "from", "(Ljava/time/Instant;)Ljava/util/Date;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/util/Date;", "toInstant", "()Ljava/time/Instant;", ACC_PUBLIC, native_null_ref);
    // java.util.Calendar (used by F-Droid date formatting / index parsing)
    vm.reg_class("Ljava/util/Calendar;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Cloneable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_static_field("Ljava/util/Calendar;", "YEAR", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "MONTH", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "DAY_OF_MONTH", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "HOUR_OF_DAY", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "MINUTE", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "SECOND", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "MILLISECOND", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "DAY_OF_WEEK", "I");
    vm.reg_static_field("Ljava/util/Calendar;", "DAY_OF_YEAR", "I");
    vm.set_static_field("Ljava/util/Calendar;", "YEAR", Val::Int(1)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "MONTH", Val::Int(2)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "DAY_OF_MONTH", Val::Int(5)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "HOUR_OF_DAY", Val::Int(11)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "MINUTE", Val::Int(12)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "SECOND", Val::Int(13)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "MILLISECOND", Val::Int(14)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "DAY_OF_WEEK", Val::Int(7)).ok();
    vm.set_static_field("Ljava/util/Calendar;", "DAY_OF_YEAR", Val::Int(6)).ok();
    vm.reg_inst_field("Ljava/util/Calendar;", "timeMs", "J");
    vm.reg_method("Ljava/util/Calendar;", "getInstance", "()Ljava/util/Calendar;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/Calendar;")?;
        let now = vm.host.wall_ms();
        vm.set_instance_field(o, "timeMs", Val::Long(now))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/Calendar;", "getInstance", "(Ljava/util/TimeZone;)Ljava/util/Calendar;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/Calendar;")?;
        let now = vm.host.wall_ms();
        vm.set_instance_field(o, "timeMs", Val::Long(now))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/Calendar;", "getInstance", "(Ljava/util/Locale;)Ljava/util/Calendar;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/Calendar;")?;
        let now = vm.host.wall_ms();
        vm.set_instance_field(o, "timeMs", Val::Long(now))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/Calendar;", "getInstance", "(Ljava/util/TimeZone;Ljava/util/Locale;)Ljava/util/Calendar;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/Calendar;")?;
        let now = vm.host.wall_ms();
        vm.set_instance_field(o, "timeMs", Val::Long(now))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/Calendar;", "clear", "()V", ACC_PUBLIC, |vm, args| {
        let _ = vm.set_instance_field(args[0].as_ref(), "timeMs", Val::Long(0));
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "set", "(II)V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let field = args.get(1).map(|x| x.as_int()).unwrap_or(0);
        let value = args.get(2).map(|x| x.as_int()).unwrap_or(0);
        let cur = match vm.get_instance_field(r, "timeMs") { Ok(Val::Long(v)) => v, _ => 0 };
        let (y, mo, d, h, mi, sec, _) = civil_from_ms(cur);
        let mut ny = y; let mut nmo = mo; let mut nd = d; let mut nh = h; let mut nmi = mi; let mut nsec = sec;
        match field {
            1 => ny = value, 2 => nmo = value + 1, 5 => nd = value,
            11 => nh = value, 12 => nmi = value, 13 => nsec = value,
            _ => {}
        }
        let ms = days_from_civil(ny, nmo, nd) * 86_400_000 + ((nh as i64) * 3600 + (nmi as i64) * 60 + nsec as i64) * 1000;
        vm.set_instance_field(r, "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "set", "(IIIIII)V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let y = args.get(1).map(|x| x.as_int()).unwrap_or(1970);
        let mo = args.get(2).map(|x| x.as_int()).unwrap_or(0) + 1;
        let d = args.get(3).map(|x| x.as_int()).unwrap_or(1);
        let h = args.get(4).map(|x| x.as_int()).unwrap_or(0);
        let mi = args.get(5).map(|x| x.as_int()).unwrap_or(0);
        let sec = args.get(6).map(|x| x.as_int()).unwrap_or(0);
        let ms = days_from_civil(y, mo, d) * 86_400_000 + ((h as i64) * 3600 + (mi as i64) * 60 + sec as i64) * 1000;
        vm.set_instance_field(r, "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "setLenient", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Calendar;", "isLenient", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/util/Calendar;", "setFirstDayOfWeek", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Calendar;", "getFirstDayOfWeek", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/Calendar;", "roll", "(II)V", ACC_PUBLIC, |vm, args| {
        // Simplified roll: same as set for the given field (clamped
        // arithmetic wrap is rarely observed by UI code that just calls roll to
        // advance a date).
        let r = args[0].as_ref();
        let field = args.get(1).map(|x| x.as_int()).unwrap_or(0);
        let amount = args.get(2).map(|x| x.as_int()).unwrap_or(0);
        let cur = match vm.get_instance_field(r, "timeMs") { Ok(Val::Long(v)) => v, _ => 0 };
        let (y, mo, d, h, mi, sec, _) = civil_from_ms(cur);
        let mut ny = y; let mut nmo = mo; let mut nd = d; let mut nh = h; let mut nmi = mi; let mut nsec = sec;
        match field {
            1 => ny += amount, 2 => { nmo += amount; while nmo > 12 { nmo -= 12; ny += 1; } while nmo < 1 { nmo += 12; ny -= 1; } }
            5 => nd += amount, 11 => nh = (nh + amount).rem_euclid(24), 12 => nmi = (nmi + amount).rem_euclid(60), 13 => nsec = (nsec + amount).rem_euclid(60),
            _ => {}
        }
        let ms = days_from_civil(ny, nmo, nd) * 86_400_000 + ((nh as i64) * 3600 + (nmi as i64) * 60 + nsec as i64) * 1000;
        vm.set_instance_field(r, "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "getTimeInMillis", "()J", ACC_PUBLIC, |vm, args| {
        match vm.get_instance_field(args[0].as_ref(), "timeMs") { Ok(Val::Long(v)) => Ok(Val::Long(v)), _ => Ok(Val::Long(0)) }
    });
    vm.reg_method("Ljava/util/Calendar;", "setTimeInMillis", "(J)V", ACC_PUBLIC, |vm, args| {
        let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
        vm.set_instance_field(args[0].as_ref(), "timeMs", Val::Long(v))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "setTime", "(Ljava/util/Date;)V", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "value") { Ok(Val::Long(v)) => v, _ => 0 };
        vm.set_instance_field(args[0].as_ref(), "timeMs", Val::Long(v))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "getTime", "()Ljava/util/Date;", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "timeMs") { Ok(Val::Long(v)) => v, _ => 0 };
        let d = vm.alloc_obj("Ljava/util/Date;")?;
        vm.set_instance_field(d, "value", Val::Long(v))?;
        Ok(Val::Ref(d))
    });
    vm.reg_method("Ljava/util/Calendar;", "get", "(I)I", ACC_PUBLIC, |vm, args| {
        let v = match vm.get_instance_field(args[0].as_ref(), "timeMs") { Ok(Val::Long(v)) => v, _ => 0 };
        let f = args.get(1).map(|x| x.as_int()).unwrap_or(0);
        let (y, mo, d, h, mi, s, wd) = civil_from_ms(v);
        let out = match f {
            1 => y, 2 => mo - 1, 5 => d, 11 => h, 12 => mi, 13 => s, 14 => (v.rem_euclid(1000)) as i32,
            7 => wd, 6 => 0, _ => 0,
        };
        Ok(Val::Int(out))
    });
    vm.reg_method("Ljava/util/Calendar;", "set", "(IIIII)V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let y = args.get(1).map(|x| x.as_int()).unwrap_or(1970);
        let mo = args.get(2).map(|x| x.as_int()).unwrap_or(0) + 1;
        let d = args.get(3).map(|x| x.as_int()).unwrap_or(1);
        let h = args.get(4).map(|x| x.as_int()).unwrap_or(0);
        let mi = args.get(5).map(|x| x.as_int()).unwrap_or(0);
        let ms = days_from_civil(y, mo, d) * 86_400_000 + ((h as i64) * 3600 + (mi as i64) * 60) * 1000;
        vm.set_instance_field(r, "timeMs", Val::Long(ms))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/Calendar;", "add", "(II)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Calendar;", "getActualMaximum", "(I)I", ACC_PUBLIC, |vm, args| {
        let f = args.get(1).map(|x| x.as_int()).unwrap_or(0);
        Ok(Val::Int(match f { 5 => 31, 11 => 23, 12 => 59, 13 => 59, 7 => 7, _ => 0 }))
    });
    vm.reg_method("Ljava/util/Calendar;", "setFirstDayOfWeek", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Calendar;", "getFirstDayOfWeek", "()I", ACC_PUBLIC, |vm, _args| Ok(Val::Int(1)));
    vm.reg_method("Ljava/util/Calendar;", "setTimeZone", "(Ljava/util/TimeZone;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/Calendar;", "getTimeZone", "()Ljava/util/TimeZone;", ACC_PUBLIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/TimeZone;")?;
        let s = vm.alloc_string("UTC");
        vm.set_instance_field(o, "id", Val::Ref(s))?;
        Ok(Val::Ref(o))
    });

    // java.util.TimeZone (OkHttp Dispatcher / logging / date formatting)
    vm.reg_class("Ljava/util/TimeZone;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/TimeZone;", "id", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/TimeZone;", "getTimeZone", "(Ljava/lang/String;)Ljava/util/TimeZone;", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let id = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_else(|| String::from("GMT"));
        let o = vm.alloc_obj("Ljava/util/TimeZone;")?;
        let s = vm.alloc_string(&id);
        vm.set_instance_field(o, "id", Val::Ref(s))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/TimeZone;", "getDefault", "()Ljava/util/TimeZone;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/TimeZone;")?;
        let s = vm.alloc_string("UTC");
        vm.set_instance_field(o, "id", Val::Ref(s))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/util/TimeZone;", "getID", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        match vm.get_instance_field(args[0].as_ref(), "id") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => { let s = vm.alloc_string("UTC"); Ok(Val::Ref(s)) } }
    });
    vm.reg_method("Ljava/util/TimeZone;", "setID", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, args| {
        let s = args.get(1).copied().unwrap_or(Val::Ref(0));
        let _ = vm.set_instance_field(args[0].as_ref(), "id", s);
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/TimeZone;", "getRawOffset", "()I", ACC_PUBLIC, |_vm: &mut Vm, _a: &[Val]| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/TimeZone;", "getOffset", "(IIIIII)I", ACC_PUBLIC, |_vm: &mut Vm, _a: &[Val]| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/TimeZone;", "getOffset", "(J)I", ACC_PUBLIC, |_vm: &mut Vm, _a: &[Val]| Ok(Val::Int(0)));
    vm.reg_method("Ljava/util/TimeZone;", "useDaylightTime", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/TimeZone;", "inDaylightTime", "(Ljava/util/Date;)Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/TimeZone;", "getDisplayName", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        match vm.get_instance_field(args[0].as_ref(), "id") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => { let s = vm.alloc_string("UTC"); Ok(Val::Ref(s)) } }
    });
    vm.reg_method("Ljava/util/TimeZone;", "getDisplayName", "(ZILjava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        match vm.get_instance_field(args[0].as_ref(), "id") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => { let s = vm.alloc_string("UTC"); Ok(Val::Ref(s)) } }
    });
    vm.reg_method("Ljava/util/TimeZone;", "getAvailableIDs", "()[Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let arr = vm.alloc_array("[Ljava/lang/String;", 2, Val::Ref(0))?;
        let a = vm.alloc_string("UTC"); let b = vm.alloc_string("GMT");
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[0] = Val::Ref(a); v[1] = Val::Ref(b); }
        Ok(Val::Ref(arr))
    });
    // java.text.Normalizer + Form (used by Ktor URL/path utilities)
    vm.reg_class("Ljava/text/Normalizer$Form;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    for n in ["NFC", "NFD", "NFKC", "NFKD"] {
        vm.reg_static_field("Ljava/text/Normalizer$Form;", n, "Ljava/text/Normalizer$Form;");
        let o = vm.alloc_obj("Ljava/text/Normalizer$Form;").unwrap_or(0);
        let ns = vm.alloc_string(n);
        let _ = vm.set_instance_field(o, "name", Val::Ref(ns));
        let _ = vm.set_static_field("Ljava/text/Normalizer$Form;", n, Val::Ref(o));
    }
    vm.reg_method("Ljava/text/Normalizer$Form;", "values", "()[Ljava/text/Normalizer$Form;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let arr = vm.alloc_array("[Ljava/text/Normalizer$Form;", 4, Val::Ref(0))?;
        for (i, n) in ["NFC", "NFD", "NFKC", "NFKD"].iter().enumerate() {
            let v = vm.get_static_field("Ljava/text/Normalizer$Form;", n).unwrap_or(Val::Ref(0));
            if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = v; }
        }
        Ok(Val::Ref(arr))
    });
    vm.reg_class("Ljava/text/Normalizer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/text/Normalizer;", "normalize", "(Ljava/lang/CharSequence;Ljava/text/Normalizer$Form;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let s = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/text/Normalizer;", "isNormalized", "(Ljava/lang/CharSequence;Ljava/text/Normalizer$Form;)Z", ACC_PUBLIC | ACC_STATIC, native_true2);
    vm.reg_class("Ljava/text/Format;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/text/ParseException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/text/ParseException;", "<init>", "()V", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/text/ParseException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg_pub);
    vm.reg_class("Ljava/text/Format$Field;", Some("Ljava/text/AttributedCharacterIterator$Attribute;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/text/Format;", "format", "(Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC, native_format_format_obj);
    vm.reg_class("Ljava/text/DateFormat;", Some("Ljava/text/Format;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/text/DateFormat;", "pattern", "Ljava/lang/String;");
    vm.reg_method("Ljava/text/DateFormat;", "format", "(Ljava/util/Date;)Ljava/lang/String;", ACC_PUBLIC, native_sdf_format);
    vm.reg_method("Ljava/text/DateFormat;", "parse", "(Ljava/lang/String;)Ljava/util/Date;", ACC_PUBLIC, native_sdf_parse);
    vm.reg_method("Ljava/text/DateFormat;", "parse", "(Ljava/lang/String;Ljava/text/ParsePosition;)Ljava/util/Date;", ACC_PUBLIC, native_sdf_parse_pos);
    vm.reg_method("Ljava/text/DateFormat;", "setTimeZone", "(Ljava/util/TimeZone;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/DateFormat;", "setLenient", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/DateFormat;", "isLenient", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/text/DateFormat;", "getDateInstance", "()Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_method("Ljava/text/DateFormat;", "getDateInstance", "(I)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_method("Ljava/text/DateFormat;", "getDateInstance", "(ILjava/util/Locale;)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_method("Ljava/text/DateFormat;", "getTimeInstance", "()Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_time_default);
    vm.reg_method("Ljava/text/DateFormat;", "getTimeInstance", "(I)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_time_default);
    vm.reg_method("Ljava/text/DateFormat;", "getTimeInstance", "(ILjava/util/Locale;)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_time_default);
    vm.reg_method("Ljava/text/DateFormat;", "getDateTimeInstance", "()Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_method("Ljava/text/DateFormat;", "getDateTimeInstance", "(II)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_method("Ljava/text/DateFormat;", "getDateTimeInstance", "(IILjava/util/Locale;)Ljava/text/DateFormat;", ACC_PUBLIC | ACC_STATIC, native_sdf_default);
    vm.reg_class("Ljava/text/ParsePosition;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/text/ParsePosition;", "index", "I");
    vm.reg_method("Ljava/text/ParsePosition;", "<init>", "(I)V", ACC_PUBLIC, native_pp_init);
    vm.reg_method("Ljava/text/ParsePosition;", "getIndex", "()I", ACC_PUBLIC, native_pp_get);
    vm.reg_method("Ljava/text/ParsePosition;", "setIndex", "(I)V", ACC_PUBLIC, native_pp_set);
    vm.reg_class("Ljava/text/NumberFormat;", Some("Ljava/text/Format;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/text/NumberFormat;", "format", "(J)Ljava/lang/String;", ACC_PUBLIC, native_nf_format_long);
    vm.reg_method("Ljava/text/NumberFormat;", "format", "(D)Ljava/lang/String;", ACC_PUBLIC, native_nf_format_double);
    for sig in ["()Ljava/text/NumberFormat;", "(Ljava/util/Locale;)Ljava/text/NumberFormat;"] {
        vm.reg_method("Ljava/text/NumberFormat;", "getInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, _a| {
            let o = vm.alloc_obj("Ljava/text/DecimalFormat;")?;
            let pat = vm.alloc_string(""); let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
            let _ = vm.set_instance_field(o, "groupingUsed", Val::Int(1));
            Ok(Val::Ref(o))
        });
        vm.reg_method("Ljava/text/NumberFormat;", "getNumberInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, _a| {
            let o = vm.alloc_obj("Ljava/text/DecimalFormat;")?;
            let pat = vm.alloc_string(""); let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
            let _ = vm.set_instance_field(o, "groupingUsed", Val::Int(1));
            Ok(Val::Ref(o))
        });
        vm.reg_method("Ljava/text/NumberFormat;", "getIntegerInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, _a| {
            let o = vm.alloc_obj("Ljava/text/DecimalFormat;")?;
            let pat = vm.alloc_string("#0"); let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
            let _ = vm.set_instance_field(o, "groupingUsed", Val::Int(1));
            let _ = vm.set_instance_field(o, "maximumFractionDigits", Val::Int(0));
            Ok(Val::Ref(o))
        });
        vm.reg_method("Ljava/text/NumberFormat;", "getPercentInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, _a| {
            let o = vm.alloc_obj("Ljava/text/DecimalFormat;")?;
            let pat = vm.alloc_string("#%"); let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
            let _ = vm.set_instance_field(o, "groupingUsed", Val::Int(1));
            Ok(Val::Ref(o))
        });
        vm.reg_method("Ljava/text/NumberFormat;", "getCurrencyInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, _a| {
            let o = vm.alloc_obj("Ljava/text/DecimalFormat;")?;
            let pat = vm.alloc_string(""); let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
            Ok(Val::Ref(o))
        });
    }
    vm.reg_inst_field("Ljava/text/NumberFormat;", "groupingUsed", "Z");
    vm.reg_method("Ljava/text/NumberFormat;", "setGroupingUsed", "(Z)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "groupingUsed", Val::Int(if a.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 }))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/text/NumberFormat;", "setMaximumFractionDigits", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/NumberFormat;", "setMinimumFractionDigits", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/NumberFormat;", "setMaximumIntegerDigits", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/NumberFormat;", "setMinimumIntegerDigits", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/NumberFormat;", "setRoundingMode", "(Ljava/math/RoundingMode;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/NumberFormat;", "isGroupingUsed", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/text/NumberFormat;", "parse", "(Ljava/lang/String;)Ljava/lang/Number;", ACC_PUBLIC, native_nf_parse);
    vm.reg_method("Ljava/text/NumberFormat;", "parseObject", "(Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC, native_nf_parse);
    vm.reg_class("Ljava/text/DecimalFormat;", Some("Ljava/text/NumberFormat;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/text/DecimalFormat;", "pattern", "Ljava/lang/String;");
    vm.reg_method("Ljava/text/DecimalFormat;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/DecimalFormat;", "<init>", "(Ljava/lang/String;Ljava/text/DecimalFormatSymbols;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/DecimalFormat;", "<init>", "()V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/DecimalFormat;", "format", "(D)Ljava/lang/String;", ACC_PUBLIC, native_decimal_format_double);
    vm.reg_method("Ljava/text/DecimalFormat;", "format", "(J)Ljava/lang/String;", ACC_PUBLIC, native_decimal_format_long);
    vm.reg_class("Ljava/text/DecimalFormatSymbols;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "zeroDigit", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "decimalSeparator", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "groupingSeparator", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "minusSign", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "perMill", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "percent", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "nan", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "infinity", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "currencySymbol", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "intlCurrencySymbol", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "monetarySeparator", "C");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "exponentSeparator", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/DecimalFormatSymbols;", "patternSeparator", "C");
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "<init>", "()V", ACC_PUBLIC, native_decimal_fs_init);
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "<init>", "(Ljava/util/Locale;)V", ACC_PUBLIC, native_decimal_fs_init);
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "getInstance", "()Ljava/text/DecimalFormatSymbols;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/text/DecimalFormatSymbols;")?; native_decimal_fs_init(vm, &[Val::Ref(o)])?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "getInstance", "(Ljava/util/Locale;)Ljava/text/DecimalFormatSymbols;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/text/DecimalFormatSymbols;")?; native_decimal_fs_init(vm, &[Val::Ref(o)])?; Ok(Val::Ref(o)) });
    for (n, f) in [("getZeroDigit","zeroDigit"),("getDecimalSeparator","decimalSeparator"),("getGroupingSeparator","groupingSeparator"),("getMinusSign","minusSign"),("getPerMill","perMill"),("getPercent","percent"),("getMonetaryDecimalSeparator","monetarySeparator"),("getPatternSeparator","patternSeparator")] {
        vm.reg_method("Ljava/text/DecimalFormatSymbols;", n, "()C", ACC_PUBLIC, dfs_char_getter(f));
    }
    for (n, f) in [("getNaN","nan"),("getInfinity","infinity"),("getCurrencySymbol","currencySymbol"),("getInternationalCurrencySymbol","intlCurrencySymbol"),("getExponentSeparator","exponentSeparator")] {
        vm.reg_method("Ljava/text/DecimalFormatSymbols;", n, "()Ljava/lang/String;", ACC_PUBLIC, dfs_str_getter(f));
    }
    for (n, f) in [("setZeroDigit","zeroDigit"),("setDecimalSeparator","decimalSeparator"),("setGroupingSeparator","groupingSeparator"),("setMinusSign","minusSign"),("setPerMill","perMill"),("setPercent","percent"),("setMonetaryDecimalSeparator","monetarySeparator"),("setPatternSeparator","patternSeparator")] {
        vm.reg_method("Ljava/text/DecimalFormatSymbols;", n, "(C)V", ACC_PUBLIC, dfs_char_setter(f));
    }
    for (n, f) in [("setNaN","nan"),("setInfinity","infinity"),("setCurrencySymbol","currencySymbol"),("setInternationalCurrencySymbol","intlCurrencySymbol"),("setExponentSeparator","exponentSeparator")] {
        vm.reg_method("Ljava/text/DecimalFormatSymbols;", n, "(Ljava/lang/String;)V", ACC_PUBLIC, dfs_str_setter(f));
    }
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_object_equals);
    vm.reg_method("Ljava/text/DecimalFormatSymbols;", "hashCode", "()I", ACC_PUBLIC, |_vm, a| Ok(Val::Int(a[0].as_ref() as i32)));
    // java.text.Collator (F-Droid sorts categories/app lists with it)
    vm.reg_class("Ljava/text/MessageFormat;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/text/MessageFormat;", "pattern", "Ljava/lang/String;");
    vm.reg_method("Ljava/text/MessageFormat;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/MessageFormat;", "<init>", "(Ljava/lang/String;Ljava/util/Locale;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/MessageFormat;", "format", "(Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC, native_message_format_one);
    vm.reg_method("Ljava/text/MessageFormat;", "format", "([Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC, native_message_format_arr);
    vm.reg_method("Ljava/text/MessageFormat;", "format", "(Ljava/lang/Object;Ljava/lang/StringBuffer;Ljava/text/FieldPosition;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_message_format_fp);
    vm.reg_method("Ljava/text/MessageFormat;", "parse", "(Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC, native_message_parse);
    vm.reg_method("Ljava/text/MessageFormat;", "parse", "(Ljava/lang/String;Ljava/text/ParsePosition;)Ljava/lang/Object;", ACC_PUBLIC, native_message_parse_pos);
    vm.reg_method("Ljava/text/MessageFormat;", "setLocale", "(Ljava/util/Locale;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/MessageFormat;", "getLocale", "()Ljava/util/Locale;", ACC_PUBLIC, |vm, _a| vm.invoke_static("Ljava/util/Locale;", "getDefault()Ljava/util/Locale;", &[]));
    vm.reg_method("Ljava/text/MessageFormat;", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_message_format_static);
    vm.reg_class("Ljava/text/Collator;", Some("Ljava/lang/Object;"), &["Ljava/util/Comparator;", "Ljava/lang/Cloneable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_static_field("Ljava/text/Collator;", "PRIMARY", "I");
    vm.reg_static_field("Ljava/text/Collator;", "SECONDARY", "I");
    vm.reg_static_field("Ljava/text/Collator;", "TERTIARY", "I");
    vm.reg_static_field("Ljava/text/Collator;", "IDENTICAL", "I");
    let _ = vm.set_static_field("Ljava/text/Collator;", "PRIMARY", Val::Int(0));
    let _ = vm.set_static_field("Ljava/text/Collator;", "SECONDARY", Val::Int(1));
    let _ = vm.set_static_field("Ljava/text/Collator;", "TERTIARY", Val::Int(2));
    let _ = vm.set_static_field("Ljava/text/Collator;", "IDENTICAL", Val::Int(3));
    vm.reg_method("Ljava/text/Collator;", "getInstance", "()Ljava/text/Collator;", ACC_PUBLIC | ACC_STATIC, native_collator_instance);
    vm.reg_method("Ljava/text/Collator;", "getInstance", "(Ljava/util/Locale;)Ljava/text/Collator;", ACC_PUBLIC | ACC_STATIC, native_collator_instance);
    vm.reg_method("Ljava/text/Collator;", "compare", "(Ljava/lang/String;Ljava/lang/String;)I", ACC_PUBLIC, native_collator_compare);
    vm.reg_method("Ljava/text/Collator;", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", ACC_PUBLIC, native_collator_compare_obj);
    vm.reg_method("Ljava/text/Collator;", "setStrength", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/Collator;", "getStrength", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/text/Collator;", "setDecomposition", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/text/Collator;", "getDecomposition", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/text/Collator;", "getCollationKey", "(Ljava/lang/String;)Ljava/text/CollationKey;", ACC_PUBLIC, native_collator_key);
    vm.reg_class("Ljava/text/CollationKey;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC);
    // java.text.DateFormatSymbols (TextClock / Joda / date formatters)
    vm.reg_class("Ljava/text/DateFormatSymbols;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "<init>", "()V", ACC_PUBLIC, native_dfs_init);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "<init>", "(Ljava/util/Locale;)V", ACC_PUBLIC, native_dfs_init);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getInstance", "()Ljava/text/DateFormatSymbols;", ACC_PUBLIC | ACC_STATIC, native_dfs_get_instance);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getInstance", "(Ljava/util/Locale;)Ljava/text/DateFormatSymbols;", ACC_PUBLIC | ACC_STATIC, native_dfs_get_instance);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getAmPmStrings", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_ampm);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getEras", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_eras);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getWeekdays", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_weekdays);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getShortWeekdays", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_short_weekdays);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getMonths", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_months);
    vm.reg_method("Ljava/text/DateFormatSymbols;", "getShortMonths", "()[Ljava/lang/String;", ACC_PUBLIC, native_dfs_short_months);
    vm.reg_class("Ljava/text/SimpleDateFormat;", Some("Ljava/text/DateFormat;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "<init>", "()V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "<init>", "(Ljava/lang/String;Ljava/util/Locale;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "toLocalizedPattern", "()Ljava/lang/String;", ACC_PUBLIC, native_df_get_pattern);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "toPattern", "()Ljava/lang/String;", ACC_PUBLIC, native_df_get_pattern);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "applyLocalizedPattern", "(Ljava/lang/String;)V", ACC_PUBLIC, native_df_init);
    vm.reg_method("Ljava/text/SimpleDateFormat;", "applyPattern", "(Ljava/lang/String;)V", ACC_PUBLIC, native_df_init);
    vm.reg_class("Ljava/util/EmptyEnumeration;", Some("Ljava/lang/Object;"), &["Ljava/util/Enumeration;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/EmptyEnumeration;", "hasMoreElements", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/EmptyEnumeration;", "nextElement", "()Ljava/lang/Object;", ACC_PUBLIC, native_null_ref);
    vm.reg_class("Ljava/lang/Byte;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Byte;", "value", "B");
    vm.reg_method("Ljava/lang/Byte;", "valueOf", "(B)Ljava/lang/Byte;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of);
    vm.reg_method("Ljava/lang/Byte;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Byte;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of_str);
    vm.reg_method("Ljava/lang/Byte;", "valueOf", "(Ljava/lang/String;I)Ljava/lang/Byte;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of_str_radix);
    vm.reg_method("Ljava/lang/Byte;", "parseByte", "(Ljava/lang/String;)B", ACC_PUBLIC | ACC_STATIC, native_byte_parse);
    vm.reg_method("Ljava/lang/Byte;", "parseByte", "(Ljava/lang/String;I)B", ACC_PUBLIC | ACC_STATIC, native_byte_parse_radix);
    vm.reg_method("Ljava/lang/Byte;", "decode", "(Ljava/lang/String;)Ljava/lang/Byte;", ACC_PUBLIC | ACC_STATIC, native_byte_decode);
    vm.reg_method("Ljava/lang/Byte;", "byteValue", "()B", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Byte;", "intValue", "()I", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Byte;", "compare", "(BB)I", ACC_PUBLIC | ACC_STATIC, |_vm, a| { let x = a[0].as_int(); let y = a[1].as_int(); Ok(Val::Int(if x < y { -1 } else if x > y { 1 } else { 0 })) });
    vm.reg_method("Ljava/lang/Byte;", "compareTo", "(Ljava/lang/Byte;)I", ACC_PUBLIC, |vm, a| { let x = match vm.get_instance_field(a[0].as_ref(), "value") { Ok(Val::Int(v)) => v, _ => 0 }; let y = match a.get(1).map(|v| v.as_ref()).unwrap_or(0) { 0 => 0, r => match vm.get_instance_field(r, "value") { Ok(Val::Int(v)) => v, _ => 0 } }; Ok(Val::Int(if x < y { -1 } else if x > y { 1 } else { 0 })) });
    vm.reg_method("Ljava/lang/Byte;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| { let x = match vm.get_instance_field(a[0].as_ref(), "value") { Ok(Val::Int(v)) => v, _ => 0 }; let r = a.get(1).map(|v| v.as_ref()).unwrap_or(0); if r == 0 { return Ok(Val::Int(0)); } let y = match vm.get_instance_field(r, "value") { Ok(Val::Int(v)) => v, _ => return Ok(Val::Int(0)) }; Ok(Val::Int(if x == y { 1 } else { 0 })) });
    vm.reg_method("Ljava/lang/Byte;", "hashCode", "()I", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Byte;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, crate::java::native_integer_to_string_inst);
    vm.reg_method("Ljava/lang/Byte;", "toString", "(B)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, crate::java::native_integer_to_string_inst);
    vm.reg_method("Ljava/lang/Byte;", "<init>", "(B)V", ACC_PUBLIC, native_byte_init);
    vm.reg_method("Ljava/lang/Byte;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_byte_init_str);
    vm.reg_method("Ljava/lang/Short;", "valueOf", "(S)Ljava/lang/Short;", ACC_PUBLIC | ACC_STATIC, native_byte_value_of);
    vm.reg_method("Ljava/lang/Short;", "valueOf", "(Ljava/lang/String;)Ljava/lang/Short;", ACC_PUBLIC | ACC_STATIC, native_short_value_of_str);
    vm.reg_method("Ljava/lang/Short;", "valueOf", "(Ljava/lang/String;I)Ljava/lang/Short;", ACC_PUBLIC | ACC_STATIC, native_short_value_of_str_radix);
    vm.reg_method("Ljava/lang/Short;", "parseShort", "(Ljava/lang/String;)S", ACC_PUBLIC | ACC_STATIC, native_short_parse);
    vm.reg_method("Ljava/lang/Short;", "parseShort", "(Ljava/lang/String;I)S", ACC_PUBLIC | ACC_STATIC, native_short_parse_radix);
    vm.reg_method("Ljava/lang/Short;", "decode", "(Ljava/lang/String;)Ljava/lang/Short;", ACC_PUBLIC | ACC_STATIC, native_short_decode);
    vm.reg_method("Ljava/lang/Short;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, crate::java::native_integer_to_string_inst);
    vm.reg_method("Ljava/lang/Short;", "hashCode", "()I", ACC_PUBLIC, native_number_int);
    vm.reg_method("Ljava/lang/Short;", "<init>", "(S)V", ACC_PUBLIC, native_short_init);
    vm.reg_method("Ljava/lang/Short;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_short_init_str);

    vm.reg_class("Ljava/lang/Short;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/lang/Short;", "value", "S");
    vm.reg_class("Ljava/lang/Void;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);

    vm.reg_class("Ljava/lang/ClassLoader;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/ClassLoader;", "getSystemClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC | ACC_STATIC, native_new_classloader);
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
    vm.reg_class("Ljava/lang/InheritableThreadLocal;", Some("Ljava/lang/ThreadLocal;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/InheritableThreadLocal;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/InheritableThreadLocal;", "childValue", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_identity_arg1);
    vm.reg_method("Ljava/lang/InheritableThreadLocal;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_tl_get);
    vm.reg_method("Ljava/lang/InheritableThreadLocal;", "set", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_tl_set);
    vm.reg_method("Ljava/lang/InheritableThreadLocal;", "remove", "()V", ACC_PUBLIC, native_tl_remove);

    vm.reg_class("Ljava/lang/Thread;", Some("Ljava/lang/Object;"), &["Ljava/lang/Runnable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/Thread;", "target", "Ljava/lang/Runnable;");
    vm.reg_inst_field("Ljava/lang/Thread;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/lang/Thread;", "tid", "I");
    vm.reg_inst_field("Ljava/lang/Thread;", "daemon", "Z");
    vm.reg_inst_field("Ljava/lang/Thread;", "started", "Z");
    vm.reg_method("Ljava/lang/Thread;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "<init>", "(Ljava/lang/Runnable;)V", ACC_PUBLIC, native_thread_init);
    vm.reg_method("Ljava/lang/Thread;", "<init>", "(Ljava/lang/Runnable;Ljava/lang/String;)V", ACC_PUBLIC, native_thread_init_named);
    vm.reg_method("Ljava/lang/Thread;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_thread_init_name_only);
    vm.reg_method("Ljava/lang/Thread;", "start", "()V", ACC_PUBLIC, native_thread_start);
    vm.reg_method("Ljava/lang/Thread;", "run", "()V", ACC_PUBLIC, native_thread_run);
    vm.reg_method("Ljava/lang/Thread;", "join", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "join", "(J)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "join", "(JI)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "isAlive", "()Z", ACC_PUBLIC, native_false);
    vm.reg_method("Ljava/lang/Thread;", "checkAccess", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "currentThread", "()Ljava/lang/Thread;", ACC_PUBLIC | ACC_STATIC, native_thread_current);
    vm.reg_method("Ljava/lang/Thread;", "isInterrupted", "()Z", ACC_PUBLIC, native_false);
    vm.reg_method("Ljava/lang/Thread;", "interrupt", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "interrupted", "()Z", ACC_PUBLIC | ACC_STATIC, native_false);
    vm.reg_method("Ljava/lang/Thread;", "sleep", "(J)V", ACC_PUBLIC | ACC_STATIC, native_thread_sleep);
    vm.reg_method("Ljava/lang/Thread;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_thread_get_name);
    vm.reg_method("Ljava/lang/Thread;", "setName", "(Ljava/lang/String;)V", ACC_PUBLIC, native_thread_set_name);
    vm.reg_method("Ljava/lang/Thread;", "getId", "()J", ACC_PUBLIC, native_thread_get_id);
    vm.reg_method("Ljava/lang/Thread;", "yield", "()V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "setDaemon", "(Z)V", ACC_PUBLIC, native_thread_set_daemon);
    vm.reg_method("Ljava/lang/Thread;", "isDaemon", "()Z", ACC_PUBLIC, native_thread_is_daemon);
    vm.reg_method("Ljava/lang/Thread;", "setPriority", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "getPriority", "()I", ACC_PUBLIC, native_thread_priority);
    vm.reg_method("Ljava/lang/Thread;", "setContextClassLoader", "(Ljava/lang/ClassLoader;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "getContextClassLoader", "()Ljava/lang/ClassLoader;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/Thread;", "setUncaughtExceptionHandler", "(Ljava/lang/Thread$UncaughtExceptionHandler;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "getStackTrace", "()[Ljava/lang/StackTraceElement;", ACC_PUBLIC, native_empty_stack_trace);
    vm.reg_method("Ljava/lang/Thread;", "dumpStack", "()V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "holdsLock", "(Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_false);
    vm.reg_method("Ljava/lang/Thread;", "getState", "()Ljava/lang/Thread$State;", ACC_PUBLIC, native_thread_state);
    vm.reg_method("Ljava/lang/Thread;", "getUncaughtExceptionHandler", "()Ljava/lang/Thread$UncaughtExceptionHandler;", ACC_PUBLIC, native_thread_default_handler);
    vm.reg_method("Ljava/lang/Thread;", "getDefaultUncaughtExceptionHandler", "()Ljava/lang/Thread$UncaughtExceptionHandler;", ACC_PUBLIC | ACC_STATIC, native_thread_default_handler);
    vm.reg_method("Ljava/lang/Thread;", "setDefaultUncaughtExceptionHandler", "(Ljava/lang/Thread$UncaughtExceptionHandler;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_class("Ljava/lang/ThreadGroup;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicReferenceArray;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    // CopyOnWrite variants, Weak sets, enums helpers
    vm.reg_class("Ljava/util/EnumMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/EnumMap;", "size", "I");
    vm.reg_inst_field("Ljava/util/EnumMap;", "data", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/EnumMap;", "keyType", "Ljava/lang/Class;");
    vm.reg_method("Ljava/util/EnumMap;", "<init>", "(Ljava/lang/Class;)V", ACC_PUBLIC, native_enummap_init);
    vm.reg_method("Ljava/util/EnumMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, native_enummap_init_map);
    vm.reg_method("Ljava/util/EnumMap;", "<init>", "(Ljava/util/EnumMap;)V", ACC_PUBLIC, native_enummap_init_map);
    vm.reg_class("Ljava/util/EnumSet;", Some("Ljava/util/HashSet;"), &["Ljava/util/Set;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/util/EnumSet;", "size", "I");
    vm.reg_inst_field("Ljava/util/EnumSet;", "data", "[Ljava/lang/Object;");
    vm.reg_method("Ljava/util/EnumSet;", "<init>", "()V", ACC_PUBLIC, native_enummap_init_plain);
    vm.reg_method("Ljava/util/EnumSet;", "<init>", "(Ljava/lang/Class;)V", ACC_PUBLIC, native_enummap_init_plain);
    // EnumSet.of overloads (1..5 explicit elements, varargs, and copyOf)
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_method("Ljava/util/EnumSet;", "of", "(Ljava/lang/Enum;[Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of_varargs);
    vm.reg_method("Ljava/util/EnumSet;", "copyOf", "(Ljava/util/Collection;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_copy_of);
    vm.reg_method("Ljava/util/EnumSet;", "copyOf", "(Ljava/util/EnumSet;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_copy_of);
    vm.reg_method("Ljava/util/EnumSet;", "noneOf", "(Ljava/lang/Class;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, |vm, _a| native_new_enumset(vm, &[]));
    vm.reg_method("Ljava/util/EnumSet;", "allOf", "(Ljava/lang/Class;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let cls = a.get(0).map(|v| v.as_ref()).unwrap_or(0);
        let arr = vm.invoke_virtual(cls, "getEnumConstants()[Ljava/lang/Object;", &[])?;
        let mut elems: Vec<Val> = Vec::new();
        if let Val::Ref(ar) = arr {
            if ar != 0 { if let Ok(ObjData::Array(ref v)) = vm.obj(ar).map(|o| &o.data) { elems = v.clone(); } }
        }
        native_new_enumset(vm, &elems)
    });
    vm.reg_method("Ljava/util/EnumSet;", "complementOf", "(Ljava/util/EnumSet;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, |vm, a| native_new_enumset(vm, &[]));
    vm.reg_method("Ljava/util/EnumSet;", "range", "(Ljava/lang/Enum;Ljava/lang/Enum;)Ljava/util/EnumSet;", ACC_PUBLIC | ACC_STATIC, native_enumset_of);
    vm.reg_class("Ljava/util/concurrent/CopyOnWriteArrayList;", Some("Ljava/util/ArrayList;"), &["Ljava/util/List;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicLongArray;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicIntegerArray;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/regex/Matcher;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/util/BitSet;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/BitSet;", "bits", "[J");
    vm.reg_inst_field("Ljava/util/BitSet;", "len", "I");
    vm.reg_method("Ljava/util/BitSet;", "<init>", "()V", ACC_PUBLIC, native_bitset_init);
    vm.reg_method("Ljava/util/BitSet;", "<init>", "(I)V", ACC_PUBLIC, native_bitset_init);
    vm.reg_method("Ljava/util/BitSet;", "set", "(I)V", ACC_PUBLIC, native_bitset_set);
    vm.reg_method("Ljava/util/BitSet;", "set", "(IZ)V", ACC_PUBLIC, native_bitset_set_value);
    vm.reg_method("Ljava/util/BitSet;", "set", "(II)V", ACC_PUBLIC, native_bitset_set_range);
    vm.reg_method("Ljava/util/BitSet;", "set", "(IIZ)V", ACC_PUBLIC, native_bitset_set_range_value);
    vm.reg_method("Ljava/util/BitSet;", "clear", "(I)V", ACC_PUBLIC, native_bitset_clear);
    vm.reg_method("Ljava/util/BitSet;", "clear", "()V", ACC_PUBLIC, native_bitset_clear_all);
    vm.reg_method("Ljava/util/BitSet;", "clear", "(II)V", ACC_PUBLIC, native_bitset_clear_range);
    vm.reg_method("Ljava/util/BitSet;", "get", "(I)Z", ACC_PUBLIC, native_bitset_get);
    vm.reg_method("Ljava/util/BitSet;", "get", "(II)Ljava/util/BitSet;", ACC_PUBLIC, native_bitset_get_range);
    vm.reg_method("Ljava/util/BitSet;", "flip", "(I)V", ACC_PUBLIC, native_bitset_flip);
    vm.reg_method("Ljava/util/BitSet;", "flip", "(II)V", ACC_PUBLIC, native_bitset_flip_range);
    vm.reg_method("Ljava/util/BitSet;", "cardinality", "()I", ACC_PUBLIC, native_bitset_cardinality);
    vm.reg_method("Ljava/util/BitSet;", "isEmpty", "()Z", ACC_PUBLIC, native_bitset_is_empty);
    vm.reg_method("Ljava/util/BitSet;", "nextSetBit", "(I)I", ACC_PUBLIC, native_bitset_next_set);
    vm.reg_method("Ljava/util/BitSet;", "nextClearBit", "(I)I", ACC_PUBLIC, native_bitset_next_clear);
    vm.reg_method("Ljava/util/BitSet;", "previousSetBit", "(I)I", ACC_PUBLIC, native_bitset_prev_set);
    vm.reg_method("Ljava/util/BitSet;", "length", "()I", ACC_PUBLIC, native_bitset_length);
    vm.reg_method("Ljava/util/BitSet;", "size", "()I", ACC_PUBLIC, native_bitset_size);
    vm.reg_method("Ljava/util/BitSet;", "and", "(Ljava/util/BitSet;)V", ACC_PUBLIC, native_bitset_and);
    vm.reg_method("Ljava/util/BitSet;", "or", "(Ljava/util/BitSet;)V", ACC_PUBLIC, native_bitset_or);
    vm.reg_method("Ljava/util/BitSet;", "xor", "(Ljava/util/BitSet;)V", ACC_PUBLIC, native_bitset_xor);
    vm.reg_method("Ljava/util/BitSet;", "andNot", "(Ljava/util/BitSet;)V", ACC_PUBLIC, native_bitset_and_not);
    vm.reg_method("Ljava/util/BitSet;", "clone", "()Ljava/lang/Object;", ACC_PUBLIC, native_bitset_clone);
    vm.reg_class("Ljava/util/StringJoiner;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/StringJoiner;", "<init>", "(Ljava/lang/CharSequence;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/StringJoiner;", "<init>", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Ljava/lang/CharSequence;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/StringJoiner;", "add", "(Ljava/lang/CharSequence;)Ljava/util/StringJoiner;", ACC_PUBLIC, native_identity);
    vm.reg_method("Ljava/util/StringJoiner;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_empty_string);
    vm.reg_class("Ljava/util/Optional;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/Optional;", "value", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/Optional;", "empty", "()Ljava/util/Optional;", ACC_PUBLIC | ACC_STATIC, native_optional_empty);
    vm.reg_method("Ljava/util/Optional;", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", ACC_PUBLIC | ACC_STATIC, native_optional_of);
    vm.reg_method("Ljava/util/Optional;", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", ACC_PUBLIC | ACC_STATIC, native_optional_of);
    vm.reg_method("Ljava/util/Optional;", "isPresent", "()Z", ACC_PUBLIC, native_optional_is_present);
    vm.reg_method("Ljava/util/Optional;", "isEmpty", "()Z", ACC_PUBLIC, native_optional_is_empty);
    vm.reg_method("Ljava/util/Optional;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_optional_get);
    vm.reg_method("Ljava/util/Optional;", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_optional_or_else);
    vm.reg_method("Ljava/util/Optional;", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", ACC_PUBLIC, native_optional_or_else_get);
    vm.reg_method("Ljava/util/Optional;", "orElseThrow", "()Ljava/lang/Object;", ACC_PUBLIC, native_optional_or_else_throw);
    vm.reg_method("Ljava/util/Optional;", "filter", "(Ljava/util/function/Predicate;)Ljava/util/Optional;", ACC_PUBLIC, native_optional_filter);
    vm.reg_method("Ljava/util/Optional;", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", ACC_PUBLIC, native_optional_map);
    vm.reg_method("Ljava/util/Optional;", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", ACC_PUBLIC, native_optional_flat_map);
    vm.reg_method("Ljava/util/Optional;", "ifPresent", "(Ljava/util/function/Consumer;)V", ACC_PUBLIC, native_optional_if_present);
    vm.reg_method("Ljava/util/Optional;", "ifPresentOrElse", "(Ljava/util/function/Consumer;Ljava/lang/Runnable;)V", ACC_PUBLIC, native_optional_if_present_or_else);
    vm.reg_method("Ljava/util/Optional;", "stream", "()Ljava/util/stream/Stream;", ACC_PUBLIC, native_optional_stream);
    vm.reg_method("Ljava/util/Optional;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_optional_equals);
    vm.reg_method("Ljava/util/Optional;", "hashCode", "()I", ACC_PUBLIC, native_optional_hash);
    vm.reg_method("Ljava/util/Optional;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_optional_to_string);
    vm.reg_class("Ljava/util/OptionalInt;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/OptionalLong;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/OptionalDouble;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/Objects;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/Objects;", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_objects_require_non_null);
    vm.reg_method("Ljava/util/Objects;", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_objects_require_non_null);
    vm.reg_method("Ljava/util/Objects;", "requireNonNullElse", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_objects_require_non_null_else);
    vm.reg_method("Ljava/util/Objects;", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_objects_equals);
    vm.reg_method("Ljava/util/Objects;", "hashCode", "(Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_objects_hash);
    vm.reg_method("Ljava/util/Objects;", "hash", "([Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_objects_hash_arr);
    vm.reg_method("Ljava/util/Objects;", "toString", "(Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_objects_to_string);
    vm.reg_method("Ljava/util/Objects;", "toString", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_objects_to_string2);
    vm.reg_method("Ljava/util/Objects;", "isNull", "(Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_objects_is_null);
    vm.reg_method("Ljava/util/Objects;", "nonNull", "(Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_objects_non_null);
    vm.reg_class("Ljava/util/UUID;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/UUID;", "text", "Ljava/lang/String;");
    vm.reg_method("Ljava/util/UUID;", "randomUUID", "()Ljava/util/UUID;", ACC_PUBLIC | ACC_STATIC, native_uuid_random);
    vm.reg_method("Ljava/util/UUID;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_uuid_to_string);
    vm.reg_method("Ljava/util/UUID;", "fromString", "(Ljava/lang/String;)Ljava/util/UUID;", ACC_PUBLIC | ACC_STATIC, native_uuid_from_string);
    vm.reg_method("Ljava/util/UUID;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_uuid_equals);
    vm.reg_method("Ljava/util/UUID;", "hashCode", "()I", ACC_PUBLIC, native_uuid_hash);
    vm.reg_method("Ljava/util/UUID;", "getMostSignificantBits", "()J", ACC_PUBLIC, native_uuid_msb);
    vm.reg_method("Ljava/util/UUID;", "getLeastSignificantBits", "()J", ACC_PUBLIC, native_uuid_lsb);

    vm.reg_inst_field("Ljava/lang/ThreadGroup;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljava/lang/ThreadGroup;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ThreadGroup;", "uncaughtException", "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ThreadGroup;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_thread_get_name);
    vm.reg_method("Ljava/lang/Thread;", "checkAccess", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/Thread;", "isAlive", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/Thread;", "getState", "()Ljava/lang/Thread$State;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/lang/Thread;", "setName", "(Ljava/lang/String;)V", ACC_PUBLIC, native_thread_set_name);
    vm.reg_class("Ljava/lang/Thread$UncaughtExceptionHandler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/lang/Thread$State;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);

    vm.reg_class("Ljava/lang/ref/WeakReference;", Some("Ljava/lang/ref/Reference;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/ref/WeakReference;", "referent", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/lang/ref/WeakReference;", "queue", "Ljava/lang/ref/ReferenceQueue;");
    vm.reg_method("Ljava/lang/ref/WeakReference;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_wr_init);
    vm.reg_method("Ljava/lang/ref/WeakReference;", "<init>", "(Ljava/lang/Object;Ljava/lang/ref/ReferenceQueue;)V", ACC_PUBLIC, native_wr_init_queue);
    vm.reg_method("Ljava/lang/ref/WeakReference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_wr_get);
    vm.reg_method("Ljava/lang/ref/WeakReference;", "clear", "()V", ACC_PUBLIC, native_wr_clear);
    vm.reg_class("Ljava/lang/ref/SoftReference;", Some("Ljava/lang/ref/Reference;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/lang/ref/SoftReference;", "referent", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/lang/ref/SoftReference;", "queue", "Ljava/lang/ref/ReferenceQueue;");
    vm.reg_method("Ljava/lang/ref/SoftReference;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_wr_init);
    vm.reg_method("Ljava/lang/ref/SoftReference;", "<init>", "(Ljava/lang/Object;Ljava/lang/ref/ReferenceQueue;)V", ACC_PUBLIC, native_wr_init_queue);
    vm.reg_method("Ljava/lang/ref/SoftReference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_wr_get);
    vm.reg_method("Ljava/lang/ref/SoftReference;", "clear", "()V", ACC_PUBLIC, native_wr_clear);
    vm.reg_class("Ljava/lang/ref/Reference;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/ref/Reference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, native_wr_get);
    vm.reg_method("Ljava/lang/ref/Reference;", "clear", "()V", ACC_PUBLIC, native_wr_clear);
    vm.reg_method("Ljava/lang/ref/Reference;", "enqueue", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/lang/ref/Reference;", "isEnqueued", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_inst_field("Ljava/lang/ref/Reference;", "referent", "Ljava/lang/Object;");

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
    vm.reg_method("Ljava/util/Collections;", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedList", "(Ljava/util/List;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedMap", "(Ljava/util/Map;)Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedSet", "(Ljava/util/Set;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedCollection", "(Ljava/util/Collection;)Ljava/util/Collection;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedSortedSet", "(Ljava/util/SortedSet;)Ljava/util/SortedSet;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "synchronizedSortedMap", "(Ljava/util/SortedMap;)Ljava/util/SortedMap;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableSortedSet", "(Ljava/util/SortedSet;)Ljava/util/SortedSet;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableSortedMap", "(Ljava/util/SortedMap;)Ljava/util/SortedMap;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableNavigableSet", "(Ljava/util/NavigableSet;)Ljava/util/NavigableSet;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableNavigableMap", "(Ljava/util/NavigableMap;)Ljava/util/NavigableMap;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_coll_binary_search);
    vm.reg_method("Ljava/util/Collections;", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", ACC_PUBLIC | ACC_STATIC, native_coll_binary_search_cmp);
    vm.reg_method("Ljava/util/Collections;", "list", "(Ljava/util/Enumeration;)Ljava/util/ArrayList;", ACC_PUBLIC | ACC_STATIC, native_coll_list_enum);
    vm.reg_method("Ljava/util/Collections;", "enumeration", "(Ljava/util/Collection;)Ljava/util/Enumeration;", ACC_PUBLIC | ACC_STATIC, native_coll_enumeration);
    vm.reg_method("Ljava/util/Collections;", "newSetFromMap", "(Ljava/util/Map;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_new_set_from_map);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableSet", "(Ljava/util/Set;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "unmodifiableCollection", "(Ljava/util/Collection;)Ljava/util/Collection;", ACC_PUBLIC | ACC_STATIC, native_identity_arg0);
    vm.reg_method("Ljava/util/Collections;", "newSetFromMap", "(Ljava/util/Map;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_new_set_from_map);
    vm.reg_method("Ljava/util/Collections;", "newIdentityHashMap", "(I)Ljava/util/IdentityHashMap;", ACC_PUBLIC | ACC_STATIC, native_new_identity_map);
    vm.reg_method("Ljava/util/Collections;", "singleton", "(Ljava/lang/Object;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_singleton_list);
    vm.reg_method("Ljava/util/Collections;", "singletonMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_singleton_map);
    vm.reg_method("Ljava/util/Collections;", "emptyIterator", "()Ljava/util/Iterator;", ACC_PUBLIC | ACC_STATIC, native_empty_iterator);
    vm.reg_method("Ljava/util/Collections;", "emptyListIterator", "()Ljava/util/ListIterator;", ACC_PUBLIC | ACC_STATIC, native_empty_iterator);
    vm.reg_method("Ljava/util/Collections;", "reverse", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "reverseOrder", "()Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/util/Collections;", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "sort", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", ACC_PUBLIC | ACC_STATIC, native_zero2);
    vm.reg_method("Ljava/util/Collections;", "max", "(Ljava/util/Collection;Ljava/util/Comparator;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/util/Collections;", "min", "(Ljava/util/Collection;Ljava/util/Comparator;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_null_ref);
    vm.reg_method("Ljava/util/Collections;", "copy", "(Ljava/util/List;Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "fill", "(Ljava/util/List;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "shuffle", "(Ljava/util/List;)V", ACC_PUBLIC | ACC_STATIC, native_noop);
    vm.reg_method("Ljava/util/Collections;", "addAll", "(Ljava/util/Collection;[Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_native_false);
    vm.reg_method("Ljava/util/Collections;", "nCopies", "(ILjava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_ncopies);
    vm.reg_method("Ljava/util/Collections;", "disjoint", "(Ljava/util/Collection;Ljava/util/Collection;)Z", ACC_PUBLIC | ACC_STATIC, native_zero2);
    vm.reg_method("Ljava/util/Collections;", "frequency", "(Ljava/util/Collection;Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_zero2);
    for m in ["checkedList", "checkedMap", "checkedSet", "checkedCollection", "checkedSortedSet", "checkedSortedMap"] {
        let _ = m;
    }
    vm.reg_method("Ljava/util/Collections;", "checkedList", "(Ljava/util/List;Ljava/lang/Class;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_identity_arg1);
    vm.reg_method("Ljava/util/Collections;", "checkedMap", "(Ljava/util/Map;Ljava/lang/Class;Ljava/lang/Class;)Ljava/util/Map;", ACC_PUBLIC | ACC_STATIC, native_identity_arg1);
    vm.reg_method("Ljava/util/Collections;", "checkedSet", "(Ljava/util/Set;Ljava/lang/Class;)Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_identity_arg1);

    // ---- java.util.HashMap / LinkedHashMap / HashSet / LinkedHashSet ----
    vm.reg_class("Ljava/util/Hashtable;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;", "Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Hashtable;", "keys", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/Hashtable;", "vals", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/Hashtable;", "size", "I");
    vm.reg_method("Ljava/util/Hashtable;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/Hashtable;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/Hashtable;", "<init>", "(IF)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/Hashtable;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, native_map_init_map);
    vm.reg_method("Ljava/util/Hashtable;", "size", "()I", ACC_PUBLIC, native_map_size);
    vm.reg_method("Ljava/util/Hashtable;", "isEmpty", "()Z", ACC_PUBLIC, native_map_is_empty);
    vm.reg_method("Ljava/util/Hashtable;", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_put);
    vm.reg_method("Ljava/util/Hashtable;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get);
    vm.reg_method("Ljava/util/Hashtable;", "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get_default);
    vm.reg_method("Ljava/util/Hashtable;", "containsKey", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_key);
    vm.reg_method("Ljava/util/Hashtable;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_value);
    vm.reg_method("Ljava/util/Hashtable;", "containsValue", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_value);
    vm.reg_method("Ljava/util/Hashtable;", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_remove);
    vm.reg_method("Ljava/util/Hashtable;", "clear", "()V", ACC_PUBLIC, native_map_clear);
    vm.reg_method("Ljava/util/Hashtable;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_key_set);
    vm.reg_method("Ljava/util/Hashtable;", "values", "()Ljava/util/Collection;", ACC_PUBLIC, native_map_values);
    vm.reg_method("Ljava/util/Hashtable;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_entry_set);
    vm.reg_method("Ljava/util/Hashtable;", "putAll", "(Ljava/util/Map;)V", ACC_PUBLIC, native_map_put_all);
    vm.reg_method("Ljava/util/Hashtable;", "keys", "()Ljava/util/Enumeration;", ACC_PUBLIC, native_hashtable_keys);
    vm.reg_method("Ljava/util/Hashtable;", "elements", "()Ljava/util/Enumeration;", ACC_PUBLIC, native_hashtable_elements);
    vm.reg_class("Ljava/util/HashMap;", Some("Ljava/lang/Object;"), &["Ljava/util/Map;", "Ljava/io/Serializable;", "Ljava/lang/Cloneable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap;", "keys", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap;", "vals", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap;", "size", "I");
    vm.reg_method("Ljava/util/HashMap;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "<init>", "(IF)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "<init>", "(IFZ)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/HashMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, native_map_init_map);
    vm.reg_method("Ljava/util/LinkedHashMap;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/LinkedHashMap;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/LinkedHashMap;", "<init>", "(IF)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/LinkedHashMap;", "<init>", "(IFZ)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/LinkedHashMap;", "<init>", "(Ljava/util/Map;)V", ACC_PUBLIC, native_map_init_map);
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
    vm.reg_inst_field("Ljava/util/HashSet;", "backing", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/util/HashSet;", "<init>", "()V", ACC_PUBLIC, native_set_init);
    vm.reg_method("Ljava/util/HashSet;", "<init>", "(I)V", ACC_PUBLIC, native_set_init);
    vm.reg_method("Ljava/util/HashSet;", "<init>", "(Ljava/util/Collection;)V", ACC_PUBLIC, native_set_init);
    vm.reg_method("Ljava/util/HashSet;", "toArray", "()[Ljava/lang/Object;", ACC_PUBLIC, native_set_to_array);
    vm.reg_method("Ljava/util/HashSet;", "clear", "()V", ACC_PUBLIC, native_set_clear);
    vm.reg_method("Ljava/util/HashSet;", "add", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_add);
    vm.reg_method("Ljava/util/HashSet;", "contains", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_contains);
    vm.reg_method("Ljava/util/HashSet;", "remove", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_set_remove);
    vm.reg_method("Ljava/util/HashSet;", "size", "()I", ACC_PUBLIC, native_set_size);
    vm.reg_method("Ljava/util/HashSet;", "isEmpty", "()Z", ACC_PUBLIC, native_set_is_empty);
    vm.reg_method("Ljava/util/HashSet;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_set_iterator);
    vm.reg_class("Ljava/util/LinkedHashSet;", Some("Ljava/util/HashSet;"), &["Ljava/util/Set;"], ACC_PUBLIC);
    vm.reg_class("Ljava/util/LinkedHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    // ArrayList implements RandomAccess marker; comparator defaults
    vm.reg_class("Ljava/util/RandomAccess;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/List;", "sort", "(Ljava/util/Comparator;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/List;", "clear", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_method("Ljava/util/List;", "containsAll", "(Ljava/util/Collection;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);

    // ---- exceptions ----
    for e in ["Ljava/util/NoSuchElementException;", "Ljava/util/ConcurrentModificationException;",
              "Ljava/util/concurrent/CancellationException;", "Ljava/lang/StackTraceElement;"] {
        vm.reg_class(e, Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
        vm.reg_method(e, "<init>", "()V", ACC_PUBLIC, native_noop);
        vm.reg_method(e, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    }
    // ReflectiveOperationException extends Exception (not RuntimeException);
    // NoSuchMethodException / NoSuchFieldException / ClassNotFoundException /
    // IllegalAccessException / InstantiationException / InvocationTargetException
    // extend it. Reflection-based libraries catch ReflectiveOperationException.
    vm.reg_class("Ljava/lang/ReflectiveOperationException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/ReflectiveOperationException;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/ReflectiveOperationException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/lang/NoSuchMethodException;", Some("Ljava/lang/ReflectiveOperationException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/lang/NoSuchMethodException;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/lang/NoSuchMethodException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg);

    // ---- Arrays extra: fill/sort/binarySearch/copy ----
fn native_noop3(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn arrays_sort_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(i32::MAX);
    let cmp = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = {
        let o = vm.obj(arr)?;
        match &o.data {
            ObjData::Array(a) => a.clone(),
            _ => return Ok(Val::Int(0)),
        }
    };
    let len = vals.len() as i32;
    let start = from.clamp(0, len);
    let end = to.clamp(start, len);
    if end - start <= 1 { return Ok(Val::Int(0)); }
    let mut seg: Vec<Val> = vals[start as usize..end as usize].to_vec();
    let n = seg.len();
    let mut buf: Vec<Val> = alloc::vec![Val::Ref(0); n];
    let mut width = 1usize;
    while width < n {
        let mut i = 0usize;
        while i < n {
            let mid = (i + width).min(n);
            let e = (i + 2 * width).min(n);
            let (mut l, mut rr, mut k) = (i, mid, i);
            while l < mid && rr < e {
                let c = if cmp != 0 {
                    vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[seg[l], seg[rr]]).map(|v| v.as_int()).unwrap_or(0)
                } else {
                    arrays_default_cmp(vm, seg[l], seg[rr])
                };
                if c <= 0 { buf[k] = seg[l]; l += 1; } else { buf[k] = seg[rr]; rr += 1; }
                k += 1;
            }
            while l < mid { buf[k] = seg[l]; l += 1; k += 1; }
            while rr < e { buf[k] = seg[rr]; rr += 1; k += 1; }
            i += 2 * width;
        }
        core::mem::swap(&mut seg, &mut buf);
        width *= 2;
    }
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, v) in seg.into_iter().enumerate() { a[start as usize + i] = v; }
    }
    Ok(Val::Int(0))
}
fn arrays_default_cmp(vm: &mut Vm, a: Val, b: Val) -> i32 {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return 0; }
    if ar == 0 { return -1; }
    if br == 0 { return 1; }
    if let Ok(v) = vm.invoke_virtual(ar, "compareTo(Ljava/lang/Object;)I", &[b]) { return v.as_int(); }
    let an = match vm.get_instance_field(ar, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    let bn = match vm.get_instance_field(br, "value") { Ok(v) => v.as_long(), Err(_) => 0 };
    if an < bn { -1 } else if an > bn { 1 } else { 0 }
}
fn native_arrays_sort_o_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    if args.len() >= 4 {
        arrays_sort_range(vm, args)
    } else if args.len() == 3 {
        // Arrays.sort(Object[] a, int fromIndex, int toIndex) — no comparator
        arrays_sort_range(vm, &[args[0], args[1], args[2], Val::Ref(0)])
    } else if args.len() == 2 {
        // Arrays.sort(Object[] a, Comparator c)
        let len = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
        arrays_sort_range(vm, &[args[0], Val::Int(0), Val::Int(len), args[1]])
    } else {
        arrays_sort_range(vm, args)
    }
}
fn native_arrays_sort_i_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let to = args.get(2).map(|v| v.as_int()).unwrap_or(i32::MAX).max(0) as usize;
    let mut vals: Vec<i32> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() };
    let end = to.min(vals.len());
    if from < end { vals[from..end].sort(); }
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Int(*v); } }
    Ok(Val::Int(0))
}
fn native_arrays_sort_l_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_arrays_bsearch_o(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }
fn native_arrays_fill_f_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int(); let to = args[2].as_int(); let v = args[3];
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in from.max(0) as usize..to.min(a.len() as i32) as usize { a[i] = v; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_fill_d_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int(); let to = args[2].as_int(); let v = args[3];
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in from.max(0) as usize..to.min(a.len() as i32) as usize { a[i] = v; }
    }
    Ok(Val::Int(0))
}
fn native_arrays_to_string_prim(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let vals: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    let mut s = String::from("[");
    for (i, v) in vals.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        match v { Val::Int(x) => s.push_str(&alloc::format!("{}", x)), Val::Long(x) => s.push_str(&alloc::format!("{}", x)), Val::Float(x) => s.push_str(&alloc::format!("{}", x)), Val::Double(x) => s.push_str(&alloc::format!("{}", x)), _ => s.push_str("null") }
    }
    s.push(']');
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_arrays_equals_prim(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args[1].as_ref();
    // Like Java Arrays.equals: both null -> true, exactly one null -> false.
    if a == b { return Ok(Val::Int(1)); }
    if a == 0 || b == 0 { return Ok(Val::Int(0)); }
    let (va, vb) = {
        let x = match vm.obj(a)?.data { ObjData::Array(ref v) => v.clone(), _ => return Ok(Val::Int(0)) };
        let y = match vm.obj(b)?.data { ObjData::Array(ref v) => v.clone(), _ => return Ok(Val::Int(0)) };
        (x, y)
    };
    if va.len() != vb.len() { return Ok(Val::Int(0)); }
    for i in 0..va.len() { if va[i].as_long() != vb[i].as_long() { return Ok(Val::Int(0)); } }
    Ok(Val::Int(1))
}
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
fn native_arrays_sort_o(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let len = match vm.obj(args[0].as_ref())?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    arrays_sort_range(vm, &[args[0], Val::Int(0), Val::Int(len), Val::Ref(0)])
}
fn native_arrays_bsearch_i(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let key = args[1].as_int();
    let vals: Vec<i32> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() };
    match vals.binary_search(&key) { Ok(i) => Ok(Val::Int(i as i32)), Err(i) => Ok(Val::Int(-(i as i32) - 1)) }
}
fn native_arrays_bsearch_i_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref(); let from = args[1].as_int().max(0) as usize; let to = args[2].as_int().max(0) as usize; let key = args[3].as_int();
    let vals: Vec<i32> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() };
    let to = to.min(vals.len()); let from = from.min(to);
    match vals[from..to].binary_search(&key) { Ok(i) => Ok(Val::Int((from + i) as i32)), Err(i) => Ok(Val::Int(-((from + i) as i32) - 1)) }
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
fn native_arrays_copy_range_generic(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let from = args[1].as_int().max(0) as usize;
    let to = args[2].as_int().max(args[1].as_int().max(0)) as usize;
    let n = to.saturating_sub(from);
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    let elem = if src.first().map(|v| matches!(v, Val::Long(_) | Val::Double(_))).unwrap_or(false) { Val::Long(0) } else { Val::Int(0) };
    // Pick the zero element based on the array descriptor: J/D use wide zero.
    let cls = vm.obj(arr).map(|o| o.class.clone()).unwrap_or_default();
    let init = if cls == "[J" { Val::Long(0) } else if cls == "[D" { Val::Double(0.0) } else if cls == "[F" { Val::Float(0.0) } else { elem };
    let out = vm.alloc_array(&cls, n, init)?;
    for i in 0..n { if from + i < src.len() { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = src[from + i]; } } }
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
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "lazySet", "(I)V", ACC_PUBLIC, native_atomic_int_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "weakCompareAndSet", "(II)Z", ACC_PUBLIC, native_atomic_int_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "weakCompareAndSetPlain", "(II)Z", ACC_PUBLIC, native_atomic_int_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "weakCompareAndSetVolatile", "(II)Z", ACC_PUBLIC, native_atomic_int_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getPlain", "()I", ACC_PUBLIC, native_atomic_int_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "setPlain", "(I)V", ACC_PUBLIC, native_atomic_int_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getOpaque", "()I", ACC_PUBLIC, native_atomic_int_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "setOpaque", "(I)V", ACC_PUBLIC, native_atomic_int_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getAcquire", "()I", ACC_PUBLIC, native_atomic_int_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "setRelease", "(I)V", ACC_PUBLIC, native_atomic_int_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "getAndDecrement", "()I", ACC_PUBLIC, native_atomic_int_get_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "longValue", "()J", ACC_PUBLIC, |vm, a| Ok(Val::Long(atomic_get(vm, a[0].as_ref()) as i64)));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(atomic_get(vm, a[0].as_ref()) as f32)));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicInteger;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(atomic_get(vm, a[0].as_ref()) as f64)));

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
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "lazySet", "(J)V", ACC_PUBLIC, native_atomic_long_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "weakCompareAndSet", "(JJ)Z", ACC_PUBLIC, native_atomic_long_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "weakCompareAndSetPlain", "(JJ)Z", ACC_PUBLIC, native_atomic_long_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "weakCompareAndSetVolatile", "(JJ)Z", ACC_PUBLIC, native_atomic_long_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getPlain", "()J", ACC_PUBLIC, native_atomic_long_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "setPlain", "(J)V", ACC_PUBLIC, native_atomic_long_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getOpaque", "()J", ACC_PUBLIC, native_atomic_long_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "setOpaque", "(J)V", ACC_PUBLIC, native_atomic_long_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getAcquire", "()J", ACC_PUBLIC, native_atomic_long_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "setRelease", "(J)V", ACC_PUBLIC, native_atomic_long_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "getAndDecrement", "()J", ACC_PUBLIC, native_atomic_long_get_dec);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "intValue", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(atomic_long_get(vm, a[0].as_ref()) as i32)));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(atomic_long_get(vm, a[0].as_ref()) as f32)));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(atomic_long_get(vm, a[0].as_ref()) as f64)));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLong;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let s = alloc::format!("{}", atomic_long_get(vm, a[0].as_ref())); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicBoolean;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicBoolean;", "value", "Z");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "<init>", "()V", ACC_PUBLIC, native_atomic_bool_init);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "<init>", "(Z)V", ACC_PUBLIC, native_atomic_bool_init_val);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "get", "()Z", ACC_PUBLIC, native_atomic_bool_get);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "set", "(Z)V", ACC_PUBLIC, native_atomic_bool_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "compareAndSet", "(ZZ)Z", ACC_PUBLIC, native_atomic_bool_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicBoolean;", "getAndSet", "(Z)Z", ACC_PUBLIC, native_atomic_bool_get_set);
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicReference;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicReference;", "value", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "<init>", "()V", ACC_PUBLIC, |vm, a| { let _ = vm.set_instance_field(a[0].as_ref(), "value", Val::Ref(0)); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "<init>", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| { let _ = vm.set_instance_field(a[0].as_ref(), "value", a.get(1).copied().unwrap_or(Val::Ref(0))); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "get", "()Ljava/lang/Object;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "value"));
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "set", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| { let _ = vm.set_instance_field(a[0].as_ref(), "value", a.get(1).copied().unwrap_or(Val::Ref(0))); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "lazySet", "(Ljava/lang/Object;)V", ACC_PUBLIC, |vm, a| { let _ = vm.set_instance_field(a[0].as_ref(), "value", a.get(1).copied().unwrap_or(Val::Ref(0))); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let cur = vm.get_instance_field(a[0].as_ref(), "value")?;
        if cur.as_ref() == a.get(1).map(|v| v.as_ref()).unwrap_or(0) {
            let _ = vm.set_instance_field(a[0].as_ref(), "value", a.get(2).copied().unwrap_or(Val::Ref(0)));
            Ok(Val::Int(1))
        } else { Ok(Val::Int(0)) }
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "getAndSet", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, |vm, a| {
        let cur = vm.get_instance_field(a[0].as_ref(), "value")?;
        let _ = vm.set_instance_field(a[0].as_ref(), "value", a.get(1).copied().unwrap_or(Val::Ref(0)));
        Ok(cur)
    });

    vm.reg_class("Ljava/util/concurrent/atomic/AtomicIntegerArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "array", "[I");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "<init>", "(I)V", ACC_PUBLIC, |vm, a| {
        let n = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let arr = vm.alloc_array("[I", n, Val::Int(0))?;
        let _ = vm.set_instance_field(a[0].as_ref(), "array", Val::Ref(arr));
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "<init>", "([I)V", ACC_PUBLIC, |vm, a| { let _ = vm.set_instance_field(a[0].as_ref(), "array", a.get(1).copied().unwrap_or(Val::Ref(0))); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "length", "()I", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref();
        let n = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(v) => v.len(), _ => 0 }, Err(_) => 0 };
        Ok(Val::Int(n as i32))
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "get", "(I)I", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(v) => Ok(v.get(i).copied().unwrap_or(Val::Int(0))), _ => Ok(Val::Int(0)) }, Err(_) => Ok(Val::Int(0)) }
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicIntegerArray;", "set", "(II)V", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let v = a.get(2).copied().unwrap_or(Val::Int(0));
        if let Ok(o) = vm.obj_mut(arr) { if let ObjData::Array(ref mut arrv) = o.data { if i < arrv.len() { arrv[i] = v; } } }
        Ok(Val::Int(0))
    });
    vm.reg_class("Ljava/util/concurrent/atomic/AtomicLongArray;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/concurrent/atomic/AtomicLongArray;", "array", "[J");
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "<init>", "(I)V", ACC_PUBLIC, |vm, a| {
        let n = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let arr = vm.alloc_array("[J", n, Val::Long(0))?;
        let _ = vm.set_instance_field(a[0].as_ref(), "array", Val::Ref(arr));
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "length", "()I", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref();
        let n = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(v) => v.len(), _ => 0 }, Err(_) => 0 };
        Ok(Val::Int(n as i32))
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "get", "(I)J", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(v) => Ok(v.get(i).copied().unwrap_or(Val::Long(0))), _ => Ok(Val::Long(0)) }, Err(_) => Ok(Val::Long(0)) }
    });
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicLongArray;", "set", "(IJ)V", ACC_PUBLIC, |vm, a| {
        let arr = vm.get_instance_field(a[0].as_ref(), "array")?.as_ref(); let i = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let v = a.get(2).copied().unwrap_or(Val::Long(0));
        if let Ok(o) = vm.obj_mut(arr) { if let ObjData::Array(ref mut arrv) = o.data { if i < arrv.len() { arrv[i] = v; } } }
        Ok(Val::Int(0))
    });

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
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "lazySet", "(Ljava/lang/Object;)V", ACC_PUBLIC, native_atomic_ref_set);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "weakCompareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_atomic_ref_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "weakCompareAndSetPlain", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_atomic_ref_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC, native_atomic_ref_cas);
    vm.reg_method("Ljava/util/concurrent/atomic/AtomicReference;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_atomic_ref_to_string);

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
    // ---- minimal java.io / regex / time stubs ----
    // java.io.ObjectStreamField (used by Kotlin data class serialization helpers)
    vm.reg_class("Ljava/io/ObjectStreamField;", Some("Ljava/lang/Object;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/ObjectStreamField;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/io/ObjectStreamField;", "type", "Ljava/lang/Class;");
    vm.reg_inst_field("Ljava/io/ObjectStreamField;", "typeString", "Ljava/lang/String;");
    vm.reg_method("Ljava/io/ObjectStreamField;", "<init>", "(Ljava/lang/String;Ljava/lang/Class;)V", ACC_PUBLIC, native_osf_init);
    vm.reg_method("Ljava/io/ObjectStreamField;", "<init>", "(Ljava/lang/String;Ljava/lang/Class;ZZ)V", ACC_PUBLIC, native_osf_init4);
    vm.reg_method("Ljava/io/ObjectStreamField;", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, native_osf_init_str);
    vm.reg_method("Ljava/io/ObjectStreamField;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_osf_name);
    vm.reg_method("Ljava/io/ObjectStreamField;", "getType", "()Ljava/lang/Class;", ACC_PUBLIC, native_osf_type);
    vm.reg_method("Ljava/io/ObjectStreamField;", "getTypeString", "()Ljava/lang/String;", ACC_PUBLIC, native_osf_name);
    vm.reg_method("Ljava/io/ObjectStreamField;", "getTypeCode", "()C", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/io/ObjectStreamField;", "isPrimitive", "()Z", ACC_PUBLIC, native_false);
    vm.reg_method("Ljava/io/ObjectStreamField;", "isFinal", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/io/ObjectStreamField;", "isUnshared", "()Z", ACC_PUBLIC, native_false);
    vm.reg_method("Ljava/io/ObjectStreamField;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_osf_compare);
    vm.reg_method("Ljava/io/ObjectStreamField;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_osf_name);

    vm.reg_class("Ljava/io/Closeable;", Some("Ljava/lang/Object;"), &["Ljava/lang/AutoCloseable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/Closeable;", "close", "()V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/io/Flushable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/IOException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/IOException;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/IOException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_class("Ljava/io/FileNotFoundException;", Some("Ljava/io/IOException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/UnsupportedEncodingException;", Some("Ljava/io/IOException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/io/EOFException;", Some("Ljava/io/IOException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/EOFException;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/EOFException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_throwable_init_msg);
    vm.reg_class("Ljava/io/InputStream;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/InputStream;", "read", "()I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/InputStream;", "read", "([B)I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/InputStream;", "read", "([BII)I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/InputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/io/OutputStream;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;", "Ljava/io/Flushable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/OutputStream;", "write", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/OutputStream;", "write", "([B)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/OutputStream;", "write", "([BII)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/OutputStream;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/OutputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    // java.io.DataOutput / DataInput interfaces
    vm.reg_class("Ljava/io/DataOutput;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/io/DataInput;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    // DataOutputStream writes through its wrapped OutputStream ("out" field).
    vm.reg_class("Ljava/io/DataOutputStream;", Some("Ljava/io/FilterOutputStream;"), &["Ljava/io/DataOutput;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/DataOutputStream;", "out", "Ljava/io/OutputStream;");
    vm.reg_inst_field("Ljava/io/DataOutputStream;", "written", "I");
    vm.reg_method("Ljava/io/DataOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_dos_init);
    vm.reg_method("Ljava/io/DataOutputStream;", "write", "(I)V", ACC_PUBLIC, native_dos_write_byte);
    vm.reg_method("Ljava/io/DataOutputStream;", "write", "([B)V", ACC_PUBLIC, native_dos_write_bytes);
    vm.reg_method("Ljava/io/DataOutputStream;", "write", "([BII)V", ACC_PUBLIC, native_dos_write_bytes_range);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeBoolean", "(Z)V", ACC_PUBLIC, native_dos_write_bool);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeByte", "(I)V", ACC_PUBLIC, native_dos_write_byte);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeShort", "(I)V", ACC_PUBLIC, native_dos_write_short);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeChar", "(I)V", ACC_PUBLIC, native_dos_write_short);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeInt", "(I)V", ACC_PUBLIC, native_dos_write_int);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeLong", "(J)V", ACC_PUBLIC, native_dos_write_long);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeFloat", "(F)V", ACC_PUBLIC, native_dos_write_float);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeDouble", "(D)V", ACC_PUBLIC, native_dos_write_double);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeUTF", "(Ljava/lang/String;)V", ACC_PUBLIC, native_dos_write_utf);
    vm.reg_method("Ljava/io/DataOutputStream;", "writeChars", "(Ljava/lang/String;)V", ACC_PUBLIC, native_dos_write_chars);
    vm.reg_method("Ljava/io/DataOutputStream;", "flush", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_method("Ljava/io/DataOutputStream;", "close", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_method("Ljava/io/DataOutputStream;", "size", "()I", ACC_PUBLIC, native_dos_size);
    vm.reg_class("Ljava/io/FilterOutputStream;", Some("Ljava/io/OutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/FilterOutputStream;", "out", "Ljava/io/OutputStream;");
    vm.reg_method("Ljava/io/FilterOutputStream;", "<init>", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_dos_init);
    vm.reg_method("Ljava/io/FilterOutputStream;", "write", "(I)V", ACC_PUBLIC, native_dos_write_byte);
    vm.reg_method("Ljava/io/FilterOutputStream;", "write", "([BII)V", ACC_PUBLIC, native_dos_write_bytes_range);
    vm.reg_method("Ljava/io/FilterOutputStream;", "write", "([B)V", ACC_PUBLIC, native_dos_write_bytes);
    vm.reg_method("Ljava/io/FilterOutputStream;", "flush", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_method("Ljava/io/FilterOutputStream;", "close", "()V", ACC_PUBLIC, native_dos_flush);
    vm.reg_class("Ljava/io/ByteArrayInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/ByteArrayInputStream;", "buf", "[B");
    vm.reg_inst_field("Ljava/io/ByteArrayInputStream;", "pos", "I");
    vm.reg_inst_field("Ljava/io/ByteArrayInputStream;", "count", "I");
    vm.reg_inst_field("Ljava/io/ByteArrayInputStream;", "mark", "I");
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "<init>", "([B)V", ACC_PUBLIC, native_bais_init);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "<init>", "([BII)V", ACC_PUBLIC, native_bais_init);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "read", "()I", ACC_PUBLIC, native_bais_read);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "read", "([BII)I", ACC_PUBLIC, native_bais_read_arr);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "read", "([B)I", ACC_PUBLIC, native_bais_read_arr1);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "available", "()I", ACC_PUBLIC, native_bais_available);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "markSupported", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "mark", "(I)V", ACC_PUBLIC, native_bais_mark);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "reset", "()V", ACC_PUBLIC, native_bais_reset);
    vm.reg_method("Ljava/io/ByteArrayInputStream;", "skip", "(J)J", ACC_PUBLIC, native_bais_skip);
    // DataInputStream reads through its wrapped InputStream ("in" field).
    vm.reg_class("Ljava/io/DataInputStream;", Some("Ljava/io/FilterInputStream;"), &["Ljava/io/DataInput;"], ACC_PUBLIC);
    vm.reg_class("Ljava/io/FilterInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/FilterInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_method("Ljava/io/FilterInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_dis_init);
    vm.reg_method("Ljava/io/FilterInputStream;", "read", "()I", ACC_PUBLIC, native_dis_read);
    vm.reg_method("Ljava/io/FilterInputStream;", "read", "([B)I", ACC_PUBLIC, native_fis_read_arr);
    vm.reg_method("Ljava/io/FilterInputStream;", "read", "([BII)I", ACC_PUBLIC, native_fis_read_range);
    vm.reg_method("Ljava/io/FilterInputStream;", "close", "()V", ACC_PUBLIC, native_dis_close);
    vm.reg_method("Ljava/io/FilterInputStream;", "available", "()I", ACC_PUBLIC, native_fis_available);
    vm.reg_method("Ljava/io/FilterInputStream;", "skip", "(J)J", ACC_PUBLIC, native_fis_skip);
    vm.reg_method("Ljava/io/FilterInputStream;", "mark", "(I)V", ACC_PUBLIC, native_fis_mark);
    vm.reg_method("Ljava/io/FilterInputStream;", "reset", "()V", ACC_PUBLIC, native_fis_reset);
    vm.reg_method("Ljava/io/FilterInputStream;", "markSupported", "()Z", ACC_PUBLIC, native_fis_mark_supported);
    vm.reg_inst_field("Ljava/io/DataInputStream;", "in", "Ljava/io/InputStream;");
    vm.reg_method("Ljava/io/DataInputStream;", "<init>", "(Ljava/io/InputStream;)V", ACC_PUBLIC, native_dis_init);
    vm.reg_method("Ljava/io/DataInputStream;", "read", "()I", ACC_PUBLIC, native_dis_read);
    vm.reg_method("Ljava/io/DataInputStream;", "readByte", "()B", ACC_PUBLIC, native_dis_read_byte);
    vm.reg_method("Ljava/io/DataInputStream;", "readBoolean", "()Z", ACC_PUBLIC, native_dis_read_bool);
    vm.reg_method("Ljava/io/DataInputStream;", "readShort", "()S", ACC_PUBLIC, native_dis_read_short);
    vm.reg_method("Ljava/io/DataInputStream;", "readUnsignedShort", "()I", ACC_PUBLIC, native_dis_read_ushort);
    vm.reg_method("Ljava/io/DataInputStream;", "readChar", "()C", ACC_PUBLIC, native_dis_read_ushort);
    vm.reg_method("Ljava/io/DataInputStream;", "readUnsignedByte", "()I", ACC_PUBLIC, native_dis_read_ubyte);
    vm.reg_method("Ljava/io/DataInputStream;", "readFully", "([B)V", ACC_PUBLIC, native_dis_read_fully);
    vm.reg_method("Ljava/io/DataInputStream;", "readFully", "([BII)V", ACC_PUBLIC, native_dis_read_fully_range);
    vm.reg_method("Ljava/io/DataInputStream;", "skipBytes", "(I)I", ACC_PUBLIC, native_dis_skip_bytes);
    vm.reg_method("Ljava/io/DataInputStream;", "readInt", "()I", ACC_PUBLIC, native_dis_read_int);
    vm.reg_method("Ljava/io/DataInputStream;", "readLong", "()J", ACC_PUBLIC, native_dis_read_long);
    vm.reg_method("Ljava/io/DataInputStream;", "readFloat", "()F", ACC_PUBLIC, native_dis_read_float);
    vm.reg_method("Ljava/io/DataInputStream;", "readDouble", "()D", ACC_PUBLIC, native_dis_read_double);
    vm.reg_method("Ljava/io/DataInputStream;", "readUTF", "()Ljava/lang/String;", ACC_PUBLIC, native_dis_read_utf);
    vm.reg_method("Ljava/io/DataInputStream;", "close", "()V", ACC_PUBLIC, native_dis_close);
    vm.reg_class("Ljava/io/ByteArrayOutputStream;", Some("Ljava/io/OutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/io/ByteArrayOutputStream;", "size", "I");
    vm.reg_inst_field("Ljava/io/ByteArrayOutputStream;", "data", "[B");
    // Java's ByteArrayOutputStream exposes `protected byte[] buf` and `protected int count`.
    vm.reg_field_alias("Ljava/io/ByteArrayOutputStream;", "buf", "data");
    vm.reg_field_alias("Ljava/io/ByteArrayOutputStream;", "count", "size");
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "<init>", "()V", ACC_PUBLIC, native_baos_init);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "<init>", "(I)V", ACC_PUBLIC, native_baos_init);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "write", "(I)V", ACC_PUBLIC, native_baos_write);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "write", "([BII)V", ACC_PUBLIC, native_baos_write_range);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "write", "([B)V", ACC_PUBLIC, native_baos_write_all);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "size", "()I", ACC_PUBLIC, native_baos_size);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "toByteArray", "()[B", ACC_PUBLIC, native_baos_to_bytes);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "writeTo", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, native_baos_write_to);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_baos_to_string);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "toString", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_baos_to_string);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "reset", "()V", ACC_PUBLIC, native_baos_reset);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/ByteArrayOutputStream;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/io/Reader;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;", "Ljava/lang/Readable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/Reader;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Reader;", "read", "()I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/Reader;", "read", "([C)I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/Reader;", "read", "([CII)I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/Reader;", "read", "(Ljava/nio/CharBuffer;)I", ACC_PUBLIC, native_minus_one);
    vm.reg_method("Ljava/io/Reader;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Reader;", "ready", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/io/Reader;", "skip", "(J)J", ACC_PUBLIC, native_zero_long);
    vm.reg_class("Ljava/lang/Readable;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/lang/Readable;", "read", "(Ljava/nio/CharBuffer;)I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    vm.reg_class("Ljava/io/Writer;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;", "Ljava/io/Flushable;", "Ljava/lang/Appendable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/io/Writer;", "write", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Writer;", "write", "(I)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Writer;", "write", "([CII)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Writer;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/Writer;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/io/PrintWriter;", Some("Ljava/io/Writer;"), &[], ACC_PUBLIC);
    for ctor in ["(Ljava/io/Writer;)V", "(Ljava/io/Writer;Z)V", "(Ljava/io/OutputStream;)V", "(Ljava/io/OutputStream;Z)V",
                 "(Ljava/io/File;)V", "(Ljava/io/File;Ljava/lang/String;)V", "(Ljava/io/File;Ljava/nio/charset/Charset;)V",
                 "(Ljava/lang/String;)V", "(Ljava/lang/String;Ljava/lang/String;)V"] {
        vm.reg_method("Ljava/io/PrintWriter;", "<init>", ctor, ACC_PUBLIC, native_noop);
    }
    for m in ["print", "println", "printf", "format"] {
        vm.reg_method("Ljava/io/PrintWriter;", m, "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
        vm.reg_method("Ljava/io/PrintWriter;", m, "(Ljava/lang/Object;)V", ACC_PUBLIC, native_noop);
        vm.reg_method("Ljava/io/PrintWriter;", m, "()V", ACC_PUBLIC, native_noop);
    }
    vm.reg_method("Ljava/io/PrintWriter;", "append", "(Ljava/lang/CharSequence;)Ljava/io/PrintWriter;", ACC_PUBLIC, |vm, args| Ok(args[0]));
    vm.reg_method("Ljava/io/PrintWriter;", "checkError", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/io/PrintWriter;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/io/PrintWriter;", "close", "()V", ACC_PUBLIC, native_noop);
    // java.util.regex (backed by our clean-room engine in crate::regex)
    vm.reg_class("Ljava/util/regex/Pattern;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/regex/Pattern;", "pattern", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/regex/Pattern;", "flags", "I");
    vm.reg_method("Ljava/util/regex/Pattern;", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", ACC_PUBLIC | ACC_STATIC, native_pattern_compile);
    vm.reg_method("Ljava/util/regex/Pattern;", "compile", "(Ljava/lang/String;I)Ljava/util/regex/Pattern;", ACC_PUBLIC | ACC_STATIC, native_pattern_compile);
    vm.reg_method("Ljava/util/regex/Pattern;", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_pattern_matcher);
    vm.reg_method("Ljava/util/regex/Pattern;", "matches", "(Ljava/lang/CharSequence;)Z", ACC_PUBLIC, native_pattern_matches);
    vm.reg_method("Ljava/util/regex/Pattern;", "matches", "(Ljava/lang/String;Ljava/lang/CharSequence;)Z", ACC_PUBLIC | ACC_STATIC, native_pattern_matches_static);
    vm.reg_method("Ljava/util/regex/Pattern;", "pattern", "()Ljava/lang/String;", ACC_PUBLIC, native_pattern_pattern);
    vm.reg_method("Ljava/util/regex/Pattern;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_pattern_pattern);
    vm.reg_method("Ljava/util/regex/Pattern;", "flags", "()I", ACC_PUBLIC, |vm, args| { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "flags") { Ok(Val::Int(v)) => v, _ => 0 })) });
    vm.reg_method("Ljava/util/regex/Pattern;", "quote", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_pattern_quote);
    vm.reg_method("Ljava/util/regex/Pattern;", "split", "(Ljava/lang/CharSequence;)[Ljava/lang/String;", ACC_PUBLIC, native_pattern_split);
    vm.reg_method("Ljava/util/regex/Pattern;", "split", "(Ljava/lang/CharSequence;I)[Ljava/lang/String;", ACC_PUBLIC, native_pattern_split_limit);
    vm.reg_class("Ljava/util/regex/Matcher;", Some("Ljava/lang/Object;"), &["Ljava/util/regex/MatchResult;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "pattern", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "flags", "I");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "input", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "groups", "[J");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "regionStart", "I");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "regionEnd", "I");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "findPos", "I");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "matched", "Z");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "anchor", "Z");
    vm.reg_inst_field("Ljava/util/regex/Matcher;", "lastAppendPos", "I");
    vm.reg_method("Ljava/util/regex/Matcher;", "matches", "()Z", ACC_PUBLIC, native_matcher_matches);
    vm.reg_method("Ljava/util/regex/Matcher;", "lookingAt", "()Z", ACC_PUBLIC, native_matcher_looking_at);
    vm.reg_method("Ljava/util/regex/Matcher;", "find", "()Z", ACC_PUBLIC, native_matcher_find);
    vm.reg_method("Ljava/util/regex/Matcher;", "find", "(I)Z", ACC_PUBLIC, native_matcher_find_from);
    vm.reg_method("Ljava/util/regex/Matcher;", "group", "()Ljava/lang/String;", ACC_PUBLIC, native_matcher_group);
    vm.reg_method("Ljava/util/regex/Matcher;", "group", "(I)Ljava/lang/String;", ACC_PUBLIC, native_matcher_group);
    vm.reg_method("Ljava/util/regex/Matcher;", "group", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_matcher_group);
    vm.reg_method("Ljava/util/regex/Matcher;", "groupCount", "()I", ACC_PUBLIC, native_matcher_group_count);
    vm.reg_method("Ljava/util/regex/Matcher;", "replaceAll", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_matcher_replace_all);
    vm.reg_method("Ljava/util/regex/Matcher;", "replaceFirst", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_matcher_replace_first);
    vm.reg_method("Ljava/util/regex/Matcher;", "appendReplacement", "(Ljava/lang/StringBuffer;Ljava/lang/String;)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_append_replacement);
    vm.reg_method("Ljava/util/regex/Matcher;", "appendTail", "(Ljava/lang/StringBuffer;)Ljava/lang/StringBuffer;", ACC_PUBLIC, native_matcher_append_tail);
    vm.reg_method("Ljava/util/regex/Matcher;", "start", "()I", ACC_PUBLIC, native_matcher_start);
    vm.reg_method("Ljava/util/regex/Matcher;", "end", "()I", ACC_PUBLIC, native_matcher_end);
    vm.reg_method("Ljava/util/regex/Matcher;", "start", "(I)I", ACC_PUBLIC, native_matcher_start);
    vm.reg_method("Ljava/util/regex/Matcher;", "end", "(I)I", ACC_PUBLIC, native_matcher_end);
    vm.reg_method("Ljava/util/regex/Matcher;", "useAnchoringBounds", "(Z)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_identity);
    vm.reg_method("Ljava/util/regex/Matcher;", "useTransparentBounds", "(Z)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_identity);
    vm.reg_method("Ljava/util/regex/Matcher;", "hasAnchoringBounds", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/util/regex/Matcher;", "hasTransparentBounds", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/regex/Matcher;", "region", "(II)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_region);
    vm.reg_method("Ljava/util/regex/Matcher;", "regionStart", "()I", ACC_PUBLIC, |vm, args| { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "regionStart") { Ok(Val::Int(v)) => v, _ => 0 })) });
    vm.reg_method("Ljava/util/regex/Matcher;", "regionEnd", "()I", ACC_PUBLIC, |vm, args| { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "regionEnd") { Ok(Val::Int(v)) if v >= 0 => v, _ => -1 })) });
    vm.reg_method("Ljava/util/regex/Matcher;", "reset", "()Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_reset);
    vm.reg_method("Ljava/util/regex/Matcher;", "reset", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_reset_input);
    vm.reg_method("Ljava/util/regex/Matcher;", "usePattern", "(Ljava/util/regex/Pattern;)Ljava/util/regex/Matcher;", ACC_PUBLIC, native_matcher_use_pattern);
    vm.reg_method("Ljava/util/regex/Matcher;", "hitEnd", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/regex/Matcher;", "requireEnd", "()Z", ACC_PUBLIC, native_false2);
    vm.reg_method("Ljava/util/regex/Matcher;", "pattern", "()Ljava/util/regex/Pattern;", ACC_PUBLIC, native_matcher_pattern);
    vm.reg_method("Ljava/util/regex/Matcher;", "toMatchResult", "()Ljava/util/regex/MatchResult;", ACC_PUBLIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/util/regex/MatchResult;")?;
        Ok(Val::Ref(o))
    });
    // java.util.regex.MatchResult interface
    vm.reg_class("Ljava/util/regex/MatchResult;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/regex/MatchResult;", "start", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    vm.reg_method("Ljava/util/regex/MatchResult;", "end", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    vm.reg_method("Ljava/util/regex/MatchResult;", "start", "(I)I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    vm.reg_method("Ljava/util/regex/MatchResult;", "end", "(I)I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    vm.reg_method("Ljava/util/regex/MatchResult;", "group", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, native_null_ref);
    vm.reg_method("Ljava/util/regex/MatchResult;", "group", "(I)Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, native_null_ref);
    vm.reg_method("Ljava/util/regex/MatchResult;", "groupCount", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_zero2);
    // PatternSyntaxException
    vm.reg_class("Ljava/util/regex/PatternSyntaxException;", Some("Ljava/lang/IllegalArgumentException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/regex/PatternSyntaxException;", "getDescription", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/regex/PatternSyntaxException;", "getPattern", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/regex/PatternSyntaxException;", "getIndex", "()I", ACC_PUBLIC, native_zero2);
    // Matcher.quoteReplacement
    vm.reg_method("Ljava/util/regex/Matcher;", "quoteReplacement", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_identity);
    // String.replaceAll/replaceFirst/matches implemented natively (regex engine)
    vm.reg_method("Ljava/lang/String;", "matches", "(Ljava/lang/String;)Z", ACC_PUBLIC, native_string_matches_regex);
    vm.reg_method("Ljava/lang/String;", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_all_regex);
    vm.reg_method("Ljava/lang/String;", "replaceFirst", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_first_regex);
    vm.reg_method("Ljava/lang/String;", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", ACC_PUBLIC, native_string_replace_seq);
    vm.reg_method("Ljava/lang/String;", "split", "(Ljava/lang/String;)[Ljava/lang/String;", ACC_PUBLIC, native_string_split_regex);
    vm.reg_method("Ljava/lang/String;", "split", "(Ljava/lang/String;I)[Ljava/lang/String;", ACC_PUBLIC, native_string_split_regex_limit);
    // java.util.logging minimal surface (ACRA / third-party libs)
    vm.reg_class("Ljava/util/logging/Level;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/logging/Level;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/logging/Level;", "value", "I");
    vm.reg_method("Ljava/util/logging/Level;", "intValue", "()I", ACC_PUBLIC, native_logging_level_value);
    vm.reg_method("Ljava/util/logging/Level;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_logging_level_name);
    vm.reg_method("Ljava/util/logging/Level;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_logging_level_name);
    vm.reg_method("Ljava/util/logging/Level;", "parse", "(Ljava/lang/String;)Ljava/util/logging/Level;", ACC_PUBLIC | ACC_STATIC, native_logging_level_parse);
    for (fname, fval) in [("OFF", 2147483647i32), ("SEVERE", 1000i32), ("WARNING", 900i32), ("INFO", 800i32), ("CONFIG", 700i32), ("FINE", 500i32), ("FINER", 400i32), ("FINEST", 300i32), ("ALL", -2147483648i32)] {
        vm.reg_static_field("Ljava/util/logging/Level;", fname, "Ljava/util/logging/Level;");
        if let Ok(l) = vm.alloc_obj("Ljava/util/logging/Level;") {
            if let Ok(ns) = Ok::<_, VmError>(vm.alloc_string(fname)) { let _ = vm.set_instance_field(l, "name", Val::Ref(ns)); }
            let _ = vm.set_instance_field(l, "value", Val::Int(fval));
            let _ = vm.set_static_field("Ljava/util/logging/Level;", fname, Val::Ref(l));
        }
    }
    vm.reg_class("Ljava/util/logging/Handler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/logging/Handler;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Handler;", "publish", "(Ljava/util/logging/LogRecord;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Handler;", "flush", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Handler;", "close", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/logging/LogRecord;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/logging/LogRecord;", "level", "Ljava/util/logging/Level;");
    vm.reg_inst_field("Ljava/util/logging/LogRecord;", "message", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/logging/LogRecord;", "loggerName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/logging/LogRecord;", "thrown", "Ljava/lang/Throwable;");
    vm.reg_method("Ljava/util/logging/LogRecord;", "<init>", "(Ljava/util/logging/Level;Ljava/lang/String;)V", ACC_PUBLIC, native_logging_record_init);
    vm.reg_method("Ljava/util/logging/LogRecord;", "getLevel", "()Ljava/util/logging/Level;", ACC_PUBLIC, native_logging_record_get_level);
    vm.reg_method("Ljava/util/logging/LogRecord;", "getMessage", "()Ljava/lang/String;", ACC_PUBLIC, native_logging_record_get_message);
    vm.reg_method("Ljava/util/logging/LogRecord;", "getLoggerName", "()Ljava/lang/String;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/logging/LogRecord;", "getThrown", "()Ljava/lang/Throwable;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/logging/LogRecord;", "setLevel", "(Ljava/util/logging/Level;)V", ACC_PUBLIC, native_logging_record_set_level);
    vm.reg_method("Ljava/util/logging/LogRecord;", "setThrown", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/logging/Logger;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/logging/Logger;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/logging/Logger;", "level", "Ljava/util/logging/Level;");
    vm.reg_inst_field("Ljava/util/logging/Logger;", "handlers", "Ljava/util/List;");
    vm.reg_method("Ljava/util/logging/Logger;", "getLogger", "(Ljava/lang/String;)Ljava/util/logging/Logger;", ACC_PUBLIC | ACC_STATIC, native_logger_get);
    vm.reg_method("Ljava/util/logging/Logger;", "getLogger", "(Ljava/lang/String;Ljava/lang/String;)Ljava/util/logging/Logger;", ACC_PUBLIC | ACC_STATIC, native_logger_get);
    vm.reg_method("Ljava/util/logging/Logger;", "log", "(Ljava/util/logging/Level;Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Object;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "log", "(Ljava/util/logging/LogRecord;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "fine", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "finer", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "finest", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "info", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "warning", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "severe", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "isLoggable", "(Ljava/util/logging/Level;)Z", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/util/logging/Logger;", "setLevel", "(Ljava/util/logging/Level;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "addHandler", "(Ljava/util/logging/Handler;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "removeHandler", "(Ljava/util/logging/Handler;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "getHandlers", "()[Ljava/util/logging/Handler;", ACC_PUBLIC, native_empty_handlers);
    vm.reg_method("Ljava/util/logging/Logger;", "setUseParentHandlers", "(Z)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, native_logging_level_name);
    vm.reg_method("Ljava/util/logging/Logger;", "getLevel", "()Ljava/util/logging/Level;", ACC_PUBLIC, native_logger_get_level);
    vm.reg_method("Ljava/util/logging/Logger;", "setLevel", "(Ljava/util/logging/Level;)V", ACC_PUBLIC, native_logger_set_level);
    vm.reg_method("Ljava/util/logging/Logger;", "isLoggable", "(Ljava/util/logging/Level;)Z", ACC_PUBLIC, native_true2);
    vm.reg_class("Ljava/util/logging/FileHandler;", Some("Ljava/util/logging/Handler;"), &[], ACC_PUBLIC);
    for sig in ["()V", "(Ljava/lang/String;)V", "(Ljava/lang/String;Z)V", "(Ljava/lang/String;II)V", "(Ljava/lang/String;IIZ)V", "(Ljava/lang/String;ZLjava/lang/String;Z)V"] {
        vm.reg_method("Ljava/util/logging/FileHandler;", "<init>", sig, ACC_PUBLIC, native_noop);
    }
    vm.reg_method("Ljava/util/logging/FileHandler;", "setFormatter", "(Ljava/util/logging/Formatter;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/FileHandler;", "setEncoding", "(Ljava/lang/String;)V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/logging/Formatter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/logging/Formatter;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Formatter;", "format", "(Ljava/util/logging/LogRecord;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/util/logging/Formatter;", "formatMessage", "(Ljava/util/logging/LogRecord;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_class("Ljava/util/logging/SimpleFormatter;", Some("Ljava/util/logging/Formatter;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/logging/SimpleFormatter;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/logging/ConsoleHandler;", Some("Ljava/util/logging/Handler;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/logging/ConsoleHandler;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/logging/StreamHandler;", Some("Ljava/util/logging/Handler;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/logging/StreamHandler;", "<init>", "()V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/StreamHandler;", "<init>", "(Ljava/io/OutputStream;Ljava/util/logging/Formatter;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "getUseParentHandlers", "()Z", ACC_PUBLIC, native_true2);
    vm.reg_method("Ljava/util/logging/Logger;", "setFilter", "(Ljava/util/logging/Filter;)V", ACC_PUBLIC, native_noop);
    vm.reg_method("Ljava/util/logging/Logger;", "getFilter", "()Ljava/util/logging/Filter;", ACC_PUBLIC, native_null_ref);
    vm.reg_class("Ljava/util/logging/Filter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/logging/Filter;", "isLoggable", "(Ljava/util/logging/LogRecord;)Z", ACC_PUBLIC, native_true2);

    // java.time minimal (DayOfWeek, WeekFields) used by Fossify/AndroidX.
    vm.reg_class("Ljava/time/DayOfWeek;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/DayOfWeek;", "value", "I");
    vm.reg_class("Ljava/time/temporal/WeekFields;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/temporal/WeekFields;", "firstDayOfWeek", "Ljava/time/DayOfWeek;");
    vm.reg_method("Ljava/time/temporal/WeekFields;", "of", "(Ljava/util/Locale;)Ljava/time/temporal/WeekFields;", ACC_PUBLIC | ACC_STATIC, native_weekfields_of);
    vm.reg_method("Ljava/time/temporal/WeekFields;", "getFirstDayOfWeek", "()Ljava/time/DayOfWeek;", ACC_PUBLIC, native_weekfields_first_day);
    vm.reg_method("Ljava/time/DayOfWeek;", "getValue", "()I", ACC_PUBLIC, native_dayofweek_value);
    vm.reg_method("Ljava/time/DayOfWeek;", "of", "(I)Ljava/time/DayOfWeek;", ACC_PUBLIC | ACC_STATIC, native_dayofweek_of);
    vm.reg_method("Ljava/time/DayOfWeek;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_dayofweek_name);
    vm.reg_class("Ljava/time/Duration;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/Duration;", "seconds", "J");
    vm.reg_inst_field("Ljava/time/Duration;", "nanos", "I");
    vm.reg_method("Ljava/time/Duration;", "ofMillis", "(J)Ljava/time/Duration;", ACC_PUBLIC | ACC_STATIC, native_duration_of_millis);
    vm.reg_method("Ljava/time/Duration;", "ofSeconds", "(J)Ljava/time/Duration;", ACC_PUBLIC | ACC_STATIC, native_duration_of_millis);
    vm.reg_method("Ljava/time/Duration;", "toMillis", "()J", ACC_PUBLIC, native_duration_to_millis);
    vm.reg_method("Ljava/time/Duration;", "getSeconds", "()J", ACC_PUBLIC, native_duration_to_millis);
    vm.reg_method("Ljava/time/Duration;", "compareTo", "(Ljava/time/Duration;)I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/time/Duration;", "minusMillis", "(J)Ljava/time/Duration;", ACC_PUBLIC, native_duration_of_millis);
    vm.reg_method("Ljava/time/Duration;", "plusMillis", "(J)Ljava/time/Duration;", ACC_PUBLIC, native_duration_of_millis);
    vm.reg_method("Ljava/time/Duration;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_object_equals);
    vm.reg_method("Ljava/time/Duration;", "hashCode", "()I", ACC_PUBLIC, native_zero2);
    // java.time.Clock / Instant / LocalDate / Month / TextStyle (used by Compose apps)
    // kotlin.ResultKt.checkNotNullParameter (R8-rewritten references: Kotlin
    // stdlib's checkNotNullParameter lives on Intrinsics, but some apps call it on ResultKt)
    vm.reg_method("Lkotlin/ResultKt;", "checkNotNullParameter", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkNotNullExpressionValue", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkNotNull", "(Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkExpressionValueIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkFieldIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "checkNotNullExpressionValue", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/jvm/internal/Intrinsics;", "checkNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/jvm/internal/Intrinsics;", "checkExpressionValueIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/jvm/internal/Intrinsics;", "checkFieldIsNotNull", "(Ljava/lang/Object;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "throwOnFailure", "(Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_throwable_init_noop_void);
    vm.reg_method("Lkotlin/ResultKt;", "createFailure", "(Ljava/lang/Throwable;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Lkotlin/ResultKt;", "getOrThrow", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_identity);
    vm.reg_method("Lkotlin/ResultKt;", "areEqual", "(Ljava/lang/Object;Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_objects_equals);

    // java.text.CharacterIterator + StringCharacterIterator
    vm.reg_class("Ljava/text/CharacterIterator;", Some("Ljava/lang/Object;"), &["Ljava/lang/Cloneable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/text/CharacterIterator;", "first", "()C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_first);
    vm.reg_method("Ljava/text/CharacterIterator;", "last", "()C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_last);
    vm.reg_method("Ljava/text/CharacterIterator;", "current", "()C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_current);
    vm.reg_method("Ljava/text/CharacterIterator;", "next", "()C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_next);
    vm.reg_method("Ljava/text/CharacterIterator;", "previous", "()C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_previous);
    vm.reg_method("Ljava/text/CharacterIterator;", "getBeginIndex", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_cti_begin);
    vm.reg_method("Ljava/text/CharacterIterator;", "getEndIndex", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_cti_end);
    vm.reg_method("Ljava/text/CharacterIterator;", "getIndex", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_cti_index);
    vm.reg_method("Ljava/text/CharacterIterator;", "setIndex", "(I)C", ACC_PUBLIC | ACC_ABSTRACT, native_cti_set_index);
    vm.reg_class("Ljava/text/StringCharacterIterator;", Some("Ljava/lang/Object;"), &["Ljava/text/CharacterIterator;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/text/StringCharacterIterator;", "text", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/StringCharacterIterator;", "pos", "I");
    vm.reg_inst_field("Ljava/text/StringCharacterIterator;", "begin", "I");
    vm.reg_inst_field("Ljava/text/StringCharacterIterator;", "end", "I");
    vm.reg_method("Ljava/text/StringCharacterIterator;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_scip_init);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "<init>", "(Ljava/lang/String;I)V", ACC_PUBLIC, native_scip_init_idx);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "<init>", "(Ljava/lang/String;III)V", ACC_PUBLIC, native_scip_init_range);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "first", "()C", ACC_PUBLIC, native_cti_first);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "last", "()C", ACC_PUBLIC, native_cti_last);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "current", "()C", ACC_PUBLIC, native_cti_current);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "next", "()C", ACC_PUBLIC, native_cti_next);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "previous", "()C", ACC_PUBLIC, native_cti_previous);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "getBeginIndex", "()I", ACC_PUBLIC, native_cti_begin);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "getEndIndex", "()I", ACC_PUBLIC, native_cti_end);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "getIndex", "()I", ACC_PUBLIC, native_cti_index);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "setIndex", "(I)C", ACC_PUBLIC, native_cti_set_index);
    vm.reg_method("Ljava/text/StringCharacterIterator;", "clone", "()Ljava/lang/Object;", ACC_PUBLIC, native_breakiterator_clone);

    // java.text.BreakIterator (used by text layout/wrapping in some apps)
    vm.reg_class("Ljava/text/BreakIterator;", Some("Ljava/lang/Object;"), &["Ljava/lang/Cloneable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/text/BreakIterator;", "text", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/text/BreakIterator;", "pos", "I");
    vm.reg_method("Ljava/text/BreakIterator;", "getInstance", "()Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getWordInstance", "()Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getWordInstance", "(Ljava/util/Locale;)Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getCharacterInstance", "()Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getCharacterInstance", "(Ljava/util/Locale;)Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getLineInstance", "()Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getLineInstance", "(Ljava/util/Locale;)Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getSentenceInstance", "()Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "getSentenceInstance", "(Ljava/util/Locale;)Ljava/text/BreakIterator;", ACC_PUBLIC | ACC_STATIC, native_breakiterator_make);
    vm.reg_method("Ljava/text/BreakIterator;", "setText", "(Ljava/lang/String;)V", ACC_PUBLIC, native_breakiterator_set_text);
    vm.reg_method("Ljava/text/BreakIterator;", "setText", "(Ljava/text/CharacterIterator;)V", ACC_PUBLIC, native_breakiterator_set_text);
    vm.reg_method("Ljava/text/BreakIterator;", "getText", "()Ljava/text/CharacterIterator;", ACC_PUBLIC | ACC_ABSTRACT, native_null_ref);
    vm.reg_method("Ljava/text/BreakIterator;", "current", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_current);
    vm.reg_method("Ljava/text/BreakIterator;", "first", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_first);
    vm.reg_method("Ljava/text/BreakIterator;", "last", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_last);
    vm.reg_method("Ljava/text/BreakIterator;", "next", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_next);
    vm.reg_method("Ljava/text/BreakIterator;", "next", "(I)I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_next_n);
    vm.reg_method("Ljava/text/BreakIterator;", "previous", "()I", ACC_PUBLIC | ACC_ABSTRACT, native_breakiterator_previous);
    vm.reg_method("Ljava/text/BreakIterator;", "isBoundary", "(I)Z", ACC_PUBLIC, native_breakiterator_is_boundary);
    vm.reg_method("Ljava/text/BreakIterator;", "following", "(I)I", ACC_PUBLIC, native_breakiterator_following);
    vm.reg_method("Ljava/text/BreakIterator;", "preceding", "(I)I", ACC_PUBLIC, native_breakiterator_preceding);
    vm.reg_method("Ljava/text/BreakIterator;", "clone", "()Ljava/lang/Object;", ACC_PUBLIC, native_breakiterator_clone);
    vm.reg_static_field("Ljava/text/BreakIterator;", "DONE", "I");
    let _ = vm.set_static_field("Ljava/text/BreakIterator;", "DONE", Val::Int(-1));

    vm.reg_class("Ljava/time/format/FormatStyle;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/format/FormatStyle;", "name", "Ljava/lang/String;");
    for n in ["FULL", "LONG", "MEDIUM", "SHORT"] {
        vm.reg_static_field("Ljava/time/format/FormatStyle;", n, "Ljava/time/format/FormatStyle;");
        let o = vm.alloc_obj("Ljava/time/format/FormatStyle;").unwrap_or(0);
        let sr = vm.alloc_string(n);
        let _ = vm.set_instance_field(o, "name", Val::Ref(sr));
        let _ = vm.set_static_field("Ljava/time/format/FormatStyle;", n, Val::Ref(o));
    }
    vm.reg_class("Ljava/time/format/DateTimeFormatter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/format/DateTimeFormatter;", "pattern", "Ljava/lang/String;");
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofPattern", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_pattern);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofPattern", "(Ljava/lang/String;Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_pattern);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofLocalizedDateTime", "(Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_localized);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofLocalizedDate", "(Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_localized);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofLocalizedTime", "(Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_localized);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "ofLocalizedDateTime", "(Ljava/time/format/FormatStyle;Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC | ACC_STATIC, native_dtf_of_localized);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "withZone", "(Ljava/time/ZoneId;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "withLocale", "(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "withPattern", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;", ACC_PUBLIC, native_dtf_of_pattern);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "format", "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/String;", ACC_PUBLIC, native_dtf_format);
    vm.reg_method("Ljava/time/format/DateTimeFormatter;", "formatTo", "(Ljava/time/temporal/TemporalAccessor;Ljava/lang/Appendable;)V", ACC_PUBLIC, native_dtf_format_to);
    vm.reg_class("Ljava/time/temporal/TemporalAccessor;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/time/temporal/TemporalAccessor;", "isSupported", "(Ljava/time/temporal/TemporalField;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_false2);
    vm.reg_class("Ljava/time/temporal/TemporalField;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/time/temporal/ChronoField;", Some("Ljava/lang/Enum;"), &["Ljava/time/temporal/TemporalField;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/temporal/ChronoField;", "name", "Ljava/lang/String;");
    for n in ["NANO_OF_SECOND", "MICRO_OF_SECOND", "MILLI_OF_SECOND", "INSTANT_SECONDS", "SECOND_OF_MINUTE", "MINUTE_OF_HOUR", "HOUR_OF_DAY", "DAY_OF_MONTH", "MONTH_OF_YEAR", "YEAR", "DAY_OF_WEEK", "DAY_OF_YEAR", "EPOCH_DAY", "PROLEPTIC_MONTH", "YEAR_OF_ERA", "ERA", "AMPM_OF_DAY", "CLOCK_HOUR_OF_DAY", "CLOCK_HOUR_OF_AMPM", "HOUR_OF_AMPM", "MINUTE_OF_DAY", "SECOND_OF_DAY", "OFFSET_SECONDS", "ALIGNED_DAY_OF_WEEK_IN_MONTH", "ALIGNED_DAY_OF_WEEK_IN_YEAR", "ALIGNED_WEEK_OF_MONTH", "ALIGNED_WEEK_OF_YEAR", "DAY_OF_YEAR2"] {
        vm.reg_static_field("Ljava/time/temporal/ChronoField;", n, "Ljava/time/temporal/ChronoField;");
        let o = vm.alloc_obj("Ljava/time/temporal/ChronoField;").unwrap_or(0);
        let sr = vm.alloc_string(n);
        let _ = vm.set_instance_field(o, "name", Val::Ref(sr));
        let _ = vm.set_static_field("Ljava/time/temporal/ChronoField;", n, Val::Ref(o));
    }
    vm.reg_class("Ljava/time/format/TextStyle;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/format/TextStyle;", "name", "Ljava/lang/String;");
    for n in ["FULL", "FULL_STANDALONE", "SHORT", "SHORT_STANDALONE", "NARROW", "NARROW_STANDALONE"] {
        vm.reg_static_field("Ljava/time/format/TextStyle;", n, "Ljava/time/format/TextStyle;");
        let o = vm.alloc_obj("Ljava/time/format/TextStyle;").unwrap_or(0);
        let sr = vm.alloc_string(n);
        let _ = vm.set_instance_field(o, "name", Val::Ref(sr));
        let _ = vm.set_static_field("Ljava/time/format/TextStyle;", n, Val::Ref(o));
    }
    vm.reg_class("Ljava/time/ZoneId;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/time/ZoneId;", "id", "Ljava/lang/String;");
    vm.reg_method("Ljava/time/ZoneId;", "systemDefault", "()Ljava/time/ZoneId;", ACC_PUBLIC | ACC_STATIC, native_zoneid_system_default);
    vm.reg_method("Ljava/time/ZoneId;", "of", "(Ljava/lang/String;)Ljava/time/ZoneId;", ACC_PUBLIC | ACC_STATIC, native_zoneid_of);
    vm.reg_method("Ljava/time/ZoneId;", "getId", "()Ljava/lang/String;", ACC_PUBLIC, native_zoneid_get_id);
    vm.reg_method("Ljava/time/ZoneId;", "getDisplayName", "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_zoneid_get_display_name);
    vm.reg_method("Ljava/time/ZoneId;", "getRules", "()Ljava/time/zone/ZoneRules;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/time/ZoneId;", "normalized", "()Ljava/time/ZoneId;", ACC_PUBLIC, native_identity_self);
    vm.reg_method("Ljava/time/ZoneId;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_zoneid_equals);
    vm.reg_method("Ljava/time/ZoneId;", "hashCode", "()I", ACC_PUBLIC, native_zoneid_hash);
    vm.reg_method("Ljava/time/ZoneId;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_zoneid_get_id);
    vm.reg_method("Ljava/time/ZoneId;", "ofOffset", "(Ljava/lang/String;Ljava/time/ZoneOffset;)Ljava/time/ZoneId;", ACC_PUBLIC | ACC_STATIC, native_zoneid_of);
    vm.reg_method("Ljava/time/ZoneId;", "getAvailableZoneIds", "()Ljava/util/Set;", ACC_PUBLIC | ACC_STATIC, native_zoneid_available);
    vm.reg_class("Ljava/time/Instant;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/Instant;", "millis", "J");
    vm.reg_method("Ljava/time/Instant;", "now", "()Ljava/time/Instant;", ACC_PUBLIC | ACC_STATIC, native_instant_now);
    vm.reg_method("Ljava/time/Instant;", "ofEpochMilli", "(J)Ljava/time/Instant;", ACC_PUBLIC | ACC_STATIC, native_instant_of_millis);
    vm.reg_method("Ljava/time/Instant;", "toEpochMilli", "()J", ACC_PUBLIC, native_instant_to_millis);
    vm.reg_method("Ljava/time/Instant;", "getEpochSecond", "()J", ACC_PUBLIC, native_instant_epoch_second);
    vm.reg_method("Ljava/time/Instant;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_instant_to_string);
    vm.reg_method("Ljava/time/Instant;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_instant_equals);
    vm.reg_method("Ljava/time/Instant;", "hashCode", "()I", ACC_PUBLIC, native_instant_hash);
    vm.reg_method("Ljava/time/Instant;", "compareTo", "(Ljava/time/Instant;)I", ACC_PUBLIC, native_instant_compare);
    vm.reg_method("Ljava/time/Instant;", "atZone", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_instant_at_zone);
    vm.reg_method("Ljava/time/Instant;", "atOffset", "(Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;", ACC_PUBLIC, native_instant_at_zone);
    vm.reg_method("Ljava/time/Instant;", "plusSeconds", "(J)Ljava/time/Instant;", ACC_PUBLIC, native_instant_plus_seconds);
    vm.reg_method("Ljava/time/Instant;", "minusSeconds", "(J)Ljava/time/Instant;", ACC_PUBLIC, native_instant_minus_seconds);
    vm.reg_method("Ljava/time/Instant;", "plusMillis", "(J)Ljava/time/Instant;", ACC_PUBLIC, native_instant_plus_millis);
    vm.reg_method("Ljava/time/Instant;", "minusMillis", "(J)Ljava/time/Instant;", ACC_PUBLIC, native_instant_minus_millis);
    vm.reg_method("Ljava/time/Instant;", "getNano", "()I", ACC_PUBLIC, native_zero2);
    vm.reg_method("Ljava/time/Instant;", "isBefore", "(Ljava/time/Instant;)Z", ACC_PUBLIC, native_instant_is_before);
    vm.reg_method("Ljava/time/Instant;", "isAfter", "(Ljava/time/Instant;)Z", ACC_PUBLIC, native_instant_is_after);
    vm.reg_method("Ljava/time/Instant;", "parse", "(Ljava/lang/CharSequence;)Ljava/time/Instant;", ACC_PUBLIC | ACC_STATIC, native_instant_parse);
    // ZonedDateTime: instant millis + zone id (UTC offsets treated as UTC)
    vm.reg_class("Ljava/time/ZonedDateTime;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/ZonedDateTime;", "millis", "J");
    vm.reg_inst_field("Ljava/time/ZonedDateTime;", "zone", "Ljava/lang/String;");
    vm.reg_method("Ljava/time/ZonedDateTime;", "now", "()Ljava/time/ZonedDateTime;", ACC_PUBLIC | ACC_STATIC, native_zoneddt_now);
    vm.reg_method("Ljava/time/ZonedDateTime;", "now", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC | ACC_STATIC, native_zoneddt_now_zone);
    vm.reg_method("Ljava/time/ZonedDateTime;", "of", "(Ljava/time/LocalDate;Ljava/time/LocalTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC | ACC_STATIC, native_zoneddt_of);
    vm.reg_method("Ljava/time/ZonedDateTime;", "of", "(Ljava/time/LocalDateTime;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC | ACC_STATIC, native_zoneddt_of2);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toInstant", "()Ljava/time/Instant;", ACC_PUBLIC, native_zoneddt_to_instant);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toLocalDate", "()Ljava/time/LocalDate;", ACC_PUBLIC, native_zoneddt_to_localdate);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toLocalTime", "()Ljava/time/LocalTime;", ACC_PUBLIC, native_zoneddt_to_localtime);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toLocalDateTime", "()Ljava/time/LocalDateTime;", ACC_PUBLIC, native_zoneddt_to_localdatetime);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toEpochSecond", "()J", ACC_PUBLIC, native_instant_epoch_second);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getYear", "()I", ACC_PUBLIC, native_zoneddt_year);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getMonthValue", "()I", ACC_PUBLIC, native_zoneddt_month);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getDayOfMonth", "()I", ACC_PUBLIC, native_zoneddt_day);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getHour", "()I", ACC_PUBLIC, native_zoneddt_hour);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getMinute", "()I", ACC_PUBLIC, native_zoneddt_minute);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getSecond", "()I", ACC_PUBLIC, native_zoneddt_second);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getDayOfWeek", "()Ljava/time/DayOfWeek;", ACC_PUBLIC, native_zoneddt_day_of_week);
    vm.reg_method("Ljava/time/ZonedDateTime;", "getZone", "()Ljava/time/ZoneId;", ACC_PUBLIC, native_zoneddt_get_zone);
    vm.reg_method("Ljava/time/ZonedDateTime;", "plusDays", "(J)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_plus_days);
    vm.reg_method("Ljava/time/ZonedDateTime;", "minusDays", "(J)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_minus_days);
    vm.reg_method("Ljava/time/ZonedDateTime;", "plusHours", "(J)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_plus_hours);
    vm.reg_method("Ljava/time/ZonedDateTime;", "plusMinutes", "(J)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_plus_minutes);
    vm.reg_method("Ljava/time/ZonedDateTime;", "plusSeconds", "(J)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_plus_seconds);
    vm.reg_method("Ljava/time/ZonedDateTime;", "withZoneSameInstant", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_zoneddt_with_zone);
    vm.reg_method("Ljava/time/ZonedDateTime;", "compareTo", "(Ljava/time/ZonedDateTime;)I", ACC_PUBLIC, native_instant_compare);
    vm.reg_method("Ljava/time/ZonedDateTime;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_instant_equals);
    vm.reg_method("Ljava/time/ZonedDateTime;", "hashCode", "()I", ACC_PUBLIC, native_instant_hash);
    vm.reg_method("Ljava/time/ZonedDateTime;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_zoneddt_to_string);
    vm.reg_class("Ljava/time/ZoneOffset;", Some("Ljava/time/ZoneId;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/time/ZoneOffset;", "of", "(Ljava/lang/String;)Ljava/time/ZoneOffset;", ACC_PUBLIC | ACC_STATIC, native_zoneid_of);
    vm.reg_method("Ljava/time/ZoneOffset;", "ofHours", "(I)Ljava/time/ZoneOffset;", ACC_PUBLIC | ACC_STATIC, native_zoneid_of);
    vm.reg_method("Ljava/time/ZoneOffset;", "UTC", "()Ljava/time/ZoneOffset;", ACC_PUBLIC | ACC_STATIC, native_zoneid_system_default);
    // LocalDateTime / LocalTime
    vm.reg_class("Ljava/time/LocalDateTime;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "year", "I");
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "month", "I");
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "day", "I");
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "hour", "I");
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "minute", "I");
    vm.reg_inst_field("Ljava/time/LocalDateTime;", "second", "I");
    vm.reg_method("Ljava/time/LocalDateTime;", "now", "()Ljava/time/LocalDateTime;", ACC_PUBLIC | ACC_STATIC, native_ldt_now);
    vm.reg_method("Ljava/time/LocalDateTime;", "now", "(Ljava/time/ZoneId;)Ljava/time/LocalDateTime;", ACC_PUBLIC | ACC_STATIC, native_ldt_now);
    vm.reg_method("Ljava/time/LocalDateTime;", "of", "(IIIIII)Ljava/time/LocalDateTime;", ACC_PUBLIC | ACC_STATIC, native_ldt_of);
    vm.reg_method("Ljava/time/LocalDateTime;", "of", "(Ljava/time/LocalDate;Ljava/time/LocalTime;)Ljava/time/LocalDateTime;", ACC_PUBLIC | ACC_STATIC, native_ldt_of2);
    vm.reg_method("Ljava/time/LocalDateTime;", "toLocalDate", "()Ljava/time/LocalDate;", ACC_PUBLIC, native_ldt_to_localdate);
    vm.reg_method("Ljava/time/LocalDateTime;", "toLocalTime", "()Ljava/time/LocalTime;", ACC_PUBLIC, native_ldt_to_localtime);
    vm.reg_method("Ljava/time/LocalDateTime;", "getYear", "()I", ACC_PUBLIC, native_ldt_year);
    vm.reg_method("Ljava/time/LocalDateTime;", "getMonthValue", "()I", ACC_PUBLIC, native_ldt_month);
    vm.reg_method("Ljava/time/LocalDateTime;", "getDayOfMonth", "()I", ACC_PUBLIC, native_ldt_day);
    vm.reg_method("Ljava/time/LocalDateTime;", "getHour", "()I", ACC_PUBLIC, native_ldt_hour);
    vm.reg_method("Ljava/time/LocalDateTime;", "getMinute", "()I", ACC_PUBLIC, native_ldt_minute);
    vm.reg_method("Ljava/time/LocalDateTime;", "getSecond", "()I", ACC_PUBLIC, native_ldt_second);
    vm.reg_method("Ljava/time/LocalDateTime;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_ldt_to_string);
    vm.reg_class("Ljava/time/LocalTime;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/LocalTime;", "hour", "I");
    vm.reg_inst_field("Ljava/time/LocalTime;", "minute", "I");
    vm.reg_inst_field("Ljava/time/LocalTime;", "second", "I");
    vm.reg_method("Ljava/time/LocalTime;", "of", "(II)Ljava/time/LocalTime;", ACC_PUBLIC | ACC_STATIC, native_lt_of);
    vm.reg_method("Ljava/time/LocalTime;", "of", "(III)Ljava/time/LocalTime;", ACC_PUBLIC | ACC_STATIC, native_lt_of);
    vm.reg_method("Ljava/time/LocalTime;", "now", "()Ljava/time/LocalTime;", ACC_PUBLIC | ACC_STATIC, native_lt_now);
    vm.reg_method("Ljava/time/LocalTime;", "getHour", "()I", ACC_PUBLIC, native_lt_hour);
    vm.reg_method("Ljava/time/LocalTime;", "getMinute", "()I", ACC_PUBLIC, native_lt_minute);
    vm.reg_method("Ljava/time/LocalTime;", "getSecond", "()I", ACC_PUBLIC, native_lt_second);
    vm.reg_method("Ljava/time/LocalTime;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_lt_to_string);
    vm.reg_class("Ljava/time/Clock;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/time/Clock;", "millis", "J");
    vm.reg_method("Ljava/time/Clock;", "systemDefaultZone", "()Ljava/time/Clock;", ACC_PUBLIC | ACC_STATIC, native_clock_system_default);
    vm.reg_method("Ljava/time/Clock;", "systemUTC", "()Ljava/time/Clock;", ACC_PUBLIC | ACC_STATIC, native_clock_system_default);
    vm.reg_method("Ljava/time/Clock;", "fixed", "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/Clock;", ACC_PUBLIC | ACC_STATIC, native_clock_fixed);
    vm.reg_method("Ljava/time/Clock;", "millis", "()J", ACC_PUBLIC, native_clock_millis);
    vm.reg_method("Ljava/time/Clock;", "instant", "()Ljava/time/Instant;", ACC_PUBLIC, native_clock_instant);
    vm.reg_method("Ljava/time/Clock;", "getZone", "()Ljava/time/ZoneId;", ACC_PUBLIC, native_clock_get_zone);
    vm.reg_class("Ljava/time/temporal/TemporalAdjuster;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/time/temporal/TemporalAdjuster;", "adjustInto", "(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/time/temporal/Temporal;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/time/chrono/ChronoLocalDate;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/time/Month;", Some("Ljava/lang/Enum;"), &["Ljava/time/temporal/TemporalAccessor;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/Month;", "value", "I");
    vm.reg_method("Ljava/time/Month;", "of", "(I)Ljava/time/Month;", ACC_PUBLIC | ACC_STATIC, native_month_of);
    vm.reg_method("Ljava/time/Month;", "getValue", "()I", ACC_PUBLIC, native_month_value);
    vm.reg_method("Ljava/time/Month;", "getDisplayName", "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_month_display_name);
    vm.reg_method("Ljava/time/Month;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_month_display_name);
    vm.reg_method("Ljava/time/Month;", "name", "()Ljava/lang/String;", ACC_PUBLIC, native_month_display_name);
    vm.reg_class("Ljava/time/LocalDate;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;", "Ljava/lang/Comparable;", "Ljava/time/chrono/ChronoLocalDate;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/time/LocalDate;", "year", "I");
    vm.reg_inst_field("Ljava/time/LocalDate;", "month", "I");
    vm.reg_inst_field("Ljava/time/LocalDate;", "day", "I");
    vm.reg_method("Ljava/time/LocalDate;", "of", "(III)Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_of);
    vm.reg_method("Ljava/time/LocalDate;", "now", "()Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_now);
    vm.reg_method("Ljava/time/LocalDate;", "now", "(Ljava/time/Clock;)Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_now_clock);
    vm.reg_method("Ljava/time/LocalDate;", "now", "(Ljava/time/ZoneId;)Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_now);
    vm.reg_method("Ljava/time/LocalDate;", "parse", "(Ljava/lang/CharSequence;)Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_parse);
    vm.reg_method("Ljava/time/LocalDate;", "getYear", "()I", ACC_PUBLIC, native_localdate_year);
    vm.reg_method("Ljava/time/LocalDate;", "getMonthValue", "()I", ACC_PUBLIC, native_localdate_month_value);
    vm.reg_method("Ljava/time/LocalDate;", "getMonth", "()Ljava/time/Month;", ACC_PUBLIC, native_localdate_month);
    vm.reg_method("Ljava/time/LocalDate;", "getDayOfMonth", "()I", ACC_PUBLIC, native_localdate_day);
    vm.reg_method("Ljava/time/LocalDate;", "getDayOfWeek", "()Ljava/time/DayOfWeek;", ACC_PUBLIC, native_localdate_day_of_week);
    vm.reg_method("Ljava/time/LocalDate;", "plusDays", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_plus_days);
    vm.reg_method("Ljava/time/LocalDate;", "minusDays", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_minus_days);
    vm.reg_method("Ljava/time/LocalDate;", "plusWeeks", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_plus_weeks);
    vm.reg_method("Ljava/time/LocalDate;", "plusMonths", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_plus_months);
    vm.reg_method("Ljava/time/LocalDate;", "minusMonths", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_minus_months);
    vm.reg_method("Ljava/time/LocalDate;", "withDayOfMonth", "(I)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_with_day);
    vm.reg_method("Ljava/time/LocalDate;", "withYear", "(I)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_with_year);
    vm.reg_method("Ljava/time/LocalDate;", "withMonth", "(I)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_with_month);
    vm.reg_method("Ljava/time/LocalDate;", "with", "(Ljava/time/temporal/TemporalAdjuster;)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_with_adjuster);
    vm.reg_method("Ljava/time/LocalDate;", "format", "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;", ACC_PUBLIC, native_localdate_format);
    vm.reg_method("Ljava/time/LocalDate;", "atStartOfDay", "()Ljava/time/LocalDateTime;", ACC_PUBLIC, native_localdate_at_start_of_day);
    vm.reg_method("Ljava/time/LocalDate;", "atStartOfDay", "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", ACC_PUBLIC, native_localdate_at_start_of_day_zone);
    vm.reg_method("Ljava/time/LocalDate;", "atTime", "(II)Ljava/time/LocalDateTime;", ACC_PUBLIC, native_localdate_at_time);
    vm.reg_method("Ljava/time/LocalDate;", "atTime", "(III)Ljava/time/LocalDateTime;", ACC_PUBLIC, native_localdate_at_time);
    vm.reg_method("Ljava/time/LocalDate;", "atTime", "(Ljava/time/LocalTime;)Ljava/time/LocalDateTime;", ACC_PUBLIC, native_localdate_at_time_lt);
    vm.reg_method("Ljava/time/LocalDate;", "minusWeeks", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_minus_weeks);
    vm.reg_method("Ljava/time/LocalDate;", "minusYears", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_minus_years);
    vm.reg_method("Ljava/time/LocalDate;", "plusYears", "(J)Ljava/time/LocalDate;", ACC_PUBLIC, native_localdate_plus_years);
    vm.reg_method("Ljava/time/LocalDate;", "getDayOfYear", "()I", ACC_PUBLIC, native_localdate_day_of_year);
    vm.reg_method("Ljava/time/LocalDate;", "getChronology", "()Ljava/time/chrono/Chronology;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/time/LocalDate;", "toEpochDay", "()J", ACC_PUBLIC, native_localdate_to_epoch_day);
    vm.reg_method("Ljava/time/LocalDate;", "isLeapYear", "()Z", ACC_PUBLIC, native_localdate_is_leap_year);
    vm.reg_method("Ljava/time/LocalDate;", "lengthOfMonth", "()I", ACC_PUBLIC, native_localdate_length_of_month);
    vm.reg_method("Ljava/time/LocalDate;", "ofEpochDay", "(J)Ljava/time/LocalDate;", ACC_PUBLIC | ACC_STATIC, native_localdate_of_epoch_day);
    vm.reg_method("Ljava/time/LocalDate;", "compareTo", "(Ljava/time/chrono/ChronoLocalDate;)I", ACC_PUBLIC, native_localdate_compare);
    vm.reg_method("Ljava/time/LocalDate;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, native_localdate_compare_obj);
    vm.reg_method("Ljava/time/LocalDate;", "isAfter", "(Ljava/time/chrono/ChronoLocalDate;)Z", ACC_PUBLIC, native_localdate_is_after);
    vm.reg_method("Ljava/time/LocalDate;", "isBefore", "(Ljava/time/chrono/ChronoLocalDate;)Z", ACC_PUBLIC, native_localdate_is_before);
    vm.reg_method("Ljava/time/LocalDate;", "isEqual", "(Ljava/time/chrono/ChronoLocalDate;)Z", ACC_PUBLIC, native_localdate_is_equal);
    vm.reg_method("Ljava/time/LocalDate;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_localdate_equals);
    vm.reg_method("Ljava/time/LocalDate;", "hashCode", "()I", ACC_PUBLIC, native_localdate_hash);
    vm.reg_method("Ljava/time/LocalDate;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_localdate_to_string);
    vm.reg_method("Ljava/time/DayOfWeek;", "getDisplayName", "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;", ACC_PUBLIC, native_dayofweek_display_name);
    vm.reg_method("Ljava/time/DayOfWeek;", "name", "()Ljava/lang/String;", ACC_PUBLIC, native_dayofweek_name);
    vm.reg_class("Ljava/nio/charset/Charset;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/nio/charset/Charset;", "forName", "(Ljava/lang/String;)Ljava/nio/charset/Charset;", ACC_PUBLIC | ACC_STATIC, native_charset_for_name);
    vm.reg_method("Ljava/nio/charset/Charset;", "defaultCharset", "()Ljava/nio/charset/Charset;", ACC_PUBLIC | ACC_STATIC, native_charset_for_name);
    vm.reg_method("Ljava/nio/charset/Charset;", "name", "()Ljava/lang/String;", ACC_PUBLIC, native_charset_name);
    vm.reg_inst_field("Ljava/nio/charset/Charset;", "name", "Ljava/lang/String;");
    vm.reg_class("Ljava/nio/charset/StandardCharsets;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    for (f, name) in [("UTF_8", "UTF-8"), ("ISO_8859_1", "ISO-8859-1"), ("US_ASCII", "US-ASCII"), ("UTF_16", "UTF-16"), ("UTF_16BE", "UTF-16BE"), ("UTF_16LE", "UTF-16LE")] {
        vm.reg_static_field("Ljava/nio/charset/StandardCharsets;", f, "Ljava/nio/charset/Charset;");
        let o = match vm.ensure_hierarchy("Ljava/nio/charset/Charset;").and_then(|_| { let r = vm.alloc_obj("Ljava/nio/charset/Charset;")?; let sr = vm.alloc_string(name); vm.set_instance_field(r, "name", Val::Ref(sr))?; Ok(r) }) { Ok(r) => r, Err(_) => 0 };
        let _ = vm.set_static_field("Ljava/nio/charset/StandardCharsets;", f, Val::Ref(o));
    }
    vm.reg_class("Ljava/util/function/Supplier;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/function/Supplier;", "get", "()Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/function/Consumer;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/function/Consumer;", "accept", "(Ljava/lang/Object;)V", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/function/Predicate;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/util/function/Predicate;", "test", "(Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_abstract);
    vm.reg_class("Ljava/util/Locale$Category;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/Locale$Category;", "name", "Ljava/lang/String;");
    for (f, nm) in [("DISPLAY", "DISPLAY"), ("FORMAT", "FORMAT")] {
        vm.reg_static_field("Ljava/util/Locale$Category;", f, "Ljava/util/Locale$Category;");
        let r = vm.alloc_obj("Ljava/util/Locale$Category;").unwrap_or(0);
        if r != 0 { let sr = vm.alloc_string(nm); let _ = vm.set_instance_field(r, "name", Val::Ref(sr)); let _ = vm.set_static_field("Ljava/util/Locale$Category;", f, Val::Ref(r)); }
    }
    vm.reg_method("Ljava/util/Locale$Category;", "name", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        match vm.get_instance_field(a[0].as_ref(), "name") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("FORMAT"))) }
    });
    vm.reg_class("Ljava/lang/ref/WeakReference;", Some("Ljava/lang/ref/Reference;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/lang/ref/SoftReference;", Some("Ljava/lang/ref/Reference;"), &[], ACC_PUBLIC);

    // java.util.WeakHashMap: delegates to HashMap-like storage on the same fields
    vm.reg_class("Ljava/util/ServiceLoader;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/ServiceLoader;", "iface", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/ServiceLoader;", "providers", "Ljava/util/ArrayList;");
    vm.reg_method("Ljava/util/ServiceLoader;", "load", "(Ljava/lang/Class;)Ljava/util/ServiceLoader;", ACC_PUBLIC | ACC_STATIC, native_serviceloader_load);
    vm.reg_method("Ljava/util/ServiceLoader;", "load", "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;", ACC_PUBLIC | ACC_STATIC, native_serviceloader_load);
    vm.reg_method("Ljava/util/ServiceLoader;", "iterator", "()Ljava/util/Iterator;", ACC_PUBLIC, native_serviceloader_iterator);
    vm.reg_method("Ljava/util/ServiceLoader;", "stream", "()Ljava/util/stream/Stream;", ACC_PUBLIC, native_null_ref);
    vm.reg_method("Ljava/util/ServiceLoader;", "reload", "()V", ACC_PUBLIC, native_noop);
    vm.reg_class("Ljava/util/IdentityHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/IdentityHashMap;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/IdentityHashMap;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/IdentityHashMap;", "size", "()I", ACC_PUBLIC, native_map_size);
    vm.reg_method("Ljava/util/IdentityHashMap;", "isEmpty", "()Z", ACC_PUBLIC, native_map_is_empty);
    vm.reg_method("Ljava/util/IdentityHashMap;", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_put);
    vm.reg_method("Ljava/util/IdentityHashMap;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get);
    vm.reg_method("Ljava/util/IdentityHashMap;", "containsKey", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_key);
    vm.reg_method("Ljava/util/IdentityHashMap;", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_remove);
    vm.reg_method("Ljava/util/IdentityHashMap;", "clear", "()V", ACC_PUBLIC, native_map_clear);
    vm.reg_method("Ljava/util/IdentityHashMap;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_key_set);
    vm.reg_method("Ljava/util/IdentityHashMap;", "values", "()Ljava/util/Collection;", ACC_PUBLIC, native_map_values);
    vm.reg_method("Ljava/util/IdentityHashMap;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_entry_set);
    vm.reg_class("Ljava/util/WeakHashMap;", Some("Ljava/util/HashMap;"), &["Ljava/util/Map;"], ACC_PUBLIC);
    vm.reg_method("Ljava/util/WeakHashMap;", "<init>", "()V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/WeakHashMap;", "<init>", "(I)V", ACC_PUBLIC, native_map_init);
    vm.reg_method("Ljava/util/WeakHashMap;", "size", "()I", ACC_PUBLIC, native_map_size);
    vm.reg_method("Ljava/util/WeakHashMap;", "isEmpty", "()Z", ACC_PUBLIC, native_map_is_empty);
    vm.reg_method("Ljava/util/WeakHashMap;", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_put);
    vm.reg_method("Ljava/util/WeakHashMap;", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_get);
    vm.reg_method("Ljava/util/WeakHashMap;", "containsKey", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_map_contains_key);
    vm.reg_method("Ljava/util/WeakHashMap;", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_map_remove);
    vm.reg_method("Ljava/util/WeakHashMap;", "clear", "()V", ACC_PUBLIC, native_map_clear);
    vm.reg_method("Ljava/util/WeakHashMap;", "keySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_key_set);
    vm.reg_method("Ljava/util/WeakHashMap;", "values", "()Ljava/util/Collection;", ACC_PUBLIC, native_map_values);
    vm.reg_method("Ljava/util/WeakHashMap;", "entrySet", "()Ljava/util/Set;", ACC_PUBLIC, native_map_entry_set);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([IIII)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_o_range);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([Ljava/lang/Object;Ljava/util/Comparator;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_o_range);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([III)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_i_range);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([JII)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_l_range);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([Ljava/lang/Object;II)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_o_range);
    vm.reg_method("Ljava/util/Arrays;", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_STATIC, crate::stream::native_array_stream);
    vm.reg_method("Ljava/util/Arrays;", "asList", "([Ljava/lang/Object;)Ljava/util/List;", ACC_PUBLIC | ACC_STATIC, native_arrays_as_list2);
    vm.reg_method("Ljava/util/Arrays;", "deepEquals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", ACC_PUBLIC | ACC_STATIC, native_arrays_equals);
    vm.reg_method("Ljava/util/Arrays;", "deepToString", "([Ljava/lang/Object;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_deep_to_string);
    vm.reg_method("Ljava/util/Arrays;", "deepHashCode", "([Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_arrays_hashcode);
    vm.reg_method("Ljava/util/Arrays;", "checkOffsetAndCount", "(III)V", ACC_PUBLIC | ACC_STATIC, native_noop3);
    vm.reg_method("Ljava/util/Arrays;", "binarySearch", "([Ljava/lang/Object;Ljava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_arrays_bsearch_o);
    vm.reg_method("Ljava/util/Arrays;", "binarySearch", "([Ljava/lang/Object;IILjava/lang/Object;)I", ACC_PUBLIC | ACC_STATIC, native_arrays_bsearch_o);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([ZIIZ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([BIIB)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([CIIC)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([SIIS)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([FIIF)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_f_range);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([DIID)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_d_range);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([I)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([J)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([B)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([Z)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([F)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([D)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([C)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([S)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    vm.reg_method("Ljava/util/Arrays;", "toString", "([B)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, native_arrays_to_string_prim);
    for desc in ["[I", "[B", "[C", "[S", "[Z", "[J", "[F", "[D"] {
        let hk = alloc::format!("({})I", desc);
        vm.reg_method("Ljava/util/Arrays;", "hashCode", &hk, ACC_PUBLIC | ACC_STATIC, native_arrays_hashcode);
        let ek = alloc::format!("({}{})Z", desc, desc);
        vm.reg_method("Ljava/util/Arrays;", "equals", &ek, ACC_PUBLIC | ACC_STATIC, native_arrays_equals_prim);
    }
    vm.reg_method("Ljava/util/Arrays;", "hashCode", "([I)I", ACC_PUBLIC | ACC_STATIC, native_arrays_hashcode);
    vm.reg_method("Ljava/util/Arrays;", "equals", "([I[I)Z", ACC_PUBLIC | ACC_STATIC, native_arrays_equals_prim);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([Ljava/lang/Object;ILjava/lang/Class;)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_of2);
    vm.reg_method("Ljava/util/Arrays;", "copyOfRange", "([Ljava/lang/Object;II)[Ljava/lang/Object;", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_o);
    vm.reg_method("Ljava/util/Arrays;", "copyOfRange", "([IIII)[I", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_i);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JIIJ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([II)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_i_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([JJ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_l_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([FF)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_f_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([DD)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_d_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([BI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([BB)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([SS)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([CC)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([ZZ)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([CI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([SI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([ZI)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_byte_all);
    vm.reg_method("Ljava/util/Arrays;", "fill", "([Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_fill_o_all);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([I)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_i);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([J)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_l);
    vm.reg_method("Ljava/util/Arrays;", "sort", "([Ljava/lang/Object;)V", ACC_PUBLIC | ACC_STATIC, native_arrays_sort_o);
    vm.reg_method("Ljava/util/Arrays;", "binarySearch", "([II)I", ACC_PUBLIC | ACC_STATIC, native_arrays_bsearch_i);
    vm.reg_method("Ljava/util/Arrays;", "binarySearch", "([IIII)I", ACC_PUBLIC | ACC_STATIC, native_arrays_bsearch_i_range);
    vm.reg_method("Ljava/util/Arrays;", "copyOf", "([II)[I", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_i);
    vm.reg_method("Ljava/util/Arrays;", "copyOfRange", "([III)[I", ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_i);
    for (desc, ret) in [("[B", "[B"), ("[C", "[C"), ("[J", "[J"), ("[S", "[S"), ("[Z", "[Z"), ("[F", "[F"), ("[D", "[D")] {
        let k = alloc::format!("({}II){}", desc, ret);
        vm.reg_method("Ljava/util/Arrays;", "copyOfRange", &k, ACC_PUBLIC | ACC_STATIC, native_arrays_copy_range_generic);
        let k2 = alloc::format!("({}I){}", desc, ret);
        vm.reg_method("Ljava/util/Arrays;", "copyOf", &k2, ACC_PUBLIC | ACC_STATIC, native_arrays_copy_generic);
    }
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
    vm.reg_inst_field("Ljava/util/Comparator;", "kind", "I");
    vm.reg_inst_field("Ljava/util/Comparator;", "extractor", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/Comparator;", "delegate", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/Comparator;", "other", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/Comparator;", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", ACC_PUBLIC, native_comparator_compare);
    vm.reg_method("Ljava/util/Comparator;", "reversed", "()Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_reversed);
    vm.reg_method("Ljava/util/Comparator;", "thenComparing", "(Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_cmp);
    vm.reg_method("Ljava/util/Comparator;", "thenComparing", "(Ljava/util/function/Function;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_fn);
    vm.reg_method("Ljava/util/Comparator;", "thenComparing", "(Ljava/util/function/Function;Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_fn2);
    vm.reg_method("Ljava/util/Comparator;", "thenComparingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_int);
    vm.reg_method("Ljava/util/Comparator;", "thenComparingLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_long);
    vm.reg_method("Ljava/util/Comparator;", "thenComparingDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/Comparator;", ACC_PUBLIC, native_comparator_then_double);
    vm.reg_method("Ljava/util/Comparator;", "naturalOrder", "()Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_natural);
    vm.reg_method("Ljava/util/Comparator;", "reverseOrder", "()Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_reverse_order);
    vm.reg_method("Ljava/util/Comparator;", "reverseOrder", "(Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_reverse_order_of);
    vm.reg_method("Ljava/util/Comparator;", "comparing", "(Ljava/util/function/Function;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_comparing);
    vm.reg_method("Ljava/util/Comparator;", "comparing", "(Ljava/util/function/Function;Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_comparing2);
    vm.reg_method("Ljava/util/Comparator;", "comparingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_comparing_int);
    vm.reg_method("Ljava/util/Comparator;", "comparingLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_comparing_long);
    vm.reg_method("Ljava/util/Comparator;", "comparingDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_comparing_double);
    vm.reg_method("Ljava/util/Comparator;", "nullsFirst", "(Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_nulls_first);
    vm.reg_method("Ljava/util/Comparator;", "nullsLast", "(Ljava/util/Comparator;)Ljava/util/Comparator;", ACC_PUBLIC | ACC_STATIC, native_comparator_nulls_last);
    // Collections.reverse etc. not needed yet
}

fn cmp_obj_new(vm: &mut Vm, kind: i32, extractor: Val, delegate: Val, other: Val) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/Comparator;")?;
    let _ = vm.set_instance_field(o, "kind", Val::Int(kind));
    let _ = vm.set_instance_field(o, "extractor", extractor);
    let _ = vm.set_instance_field(o, "delegate", delegate);
    let _ = vm.set_instance_field(o, "other", other);
    Ok(Val::Ref(o))
}
fn cmp_field(vm: &Vm, r: u32, name: &str) -> Val {
    match vm.get_instance_field(r, name) { Ok(v) => v, Err(_) => Val::Ref(0) }
}
fn cmp_vals(vm: &mut Vm, a: Val, b: Val) -> i32 {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return 0; }
    if ar == 0 { return -1; }
    if br == 0 { return 1; }
    if let Ok(v) = vm.invoke_virtual(ar, "compareTo(Ljava/lang/Object;)I", &[b]) { return v.as_int(); }
    match (a, b) {
        (Val::Int(x), Val::Int(y)) => if x < y { -1 } else if x > y { 1 } else { 0 },
        (Val::Long(x), Val::Long(y)) => if x < y { -1 } else if x > y { 1 } else { 0 },
        (Val::Float(x), Val::Float(y)) => if x < y { -1 } else if x > y { 1 } else { 0 },
        (Val::Double(x), Val::Double(y)) => if x < y { -1 } else if x > y { 1 } else { 0 },
        _ => 0,
    }
}
fn cmp_invoke(vm: &mut Vm, cmp: u32, a: Val, b: Val) -> i32 {
    if cmp == 0 { return cmp_vals(vm, a, b); }
    vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[a, b]).map(|v| v.as_int()).unwrap_or(0)
}
fn native_comparator_compare(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let a = args.get(1).copied().unwrap_or(Val::Ref(0));
    let b = args.get(2).copied().unwrap_or(Val::Ref(0));
    let kind = match vm.get_instance_field(r, "kind") { Ok(Val::Int(k)) => k, _ => 0 };
    let ex = cmp_field(vm, r, "extractor");
    let del = cmp_field(vm, r, "delegate").as_ref();
    let oth = cmp_field(vm, r, "other").as_ref();
    let res = match kind {
        0 => cmp_vals(vm, a, b),
        1 => {
            let ea = vm.invoke_virtual(ex.as_ref(), "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[a]).unwrap_or(Val::Ref(0));
            let eb = vm.invoke_virtual(ex.as_ref(), "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[b]).unwrap_or(Val::Ref(0));
            if del != 0 { cmp_invoke(vm, del, ea, eb) } else { cmp_vals(vm, ea, eb) }
        }
        2 => {
            let ea = vm.invoke_virtual(ex.as_ref(), "applyAsInt(Ljava/lang/Object;)I", &[a]).map(|v| v.as_int()).unwrap_or(0);
            let eb = vm.invoke_virtual(ex.as_ref(), "applyAsInt(Ljava/lang/Object;)I", &[b]).map(|v| v.as_int()).unwrap_or(0);
            if ea < eb { -1 } else if ea > eb { 1 } else { 0 }
        }
        3 => {
            let ea = vm.invoke_virtual(ex.as_ref(), "applyAsLong(Ljava/lang/Object;)J", &[a]).map(|v| v.as_long()).unwrap_or(0);
            let eb = vm.invoke_virtual(ex.as_ref(), "applyAsLong(Ljava/lang/Object;)J", &[b]).map(|v| v.as_long()).unwrap_or(0);
            if ea < eb { -1 } else if ea > eb { 1 } else { 0 }
        }
        4 => {
            let ea = vm.invoke_virtual(ex.as_ref(), "applyAsDouble(Ljava/lang/Object;)D", &[a]).map(|v| v.as_double()).unwrap_or(0.0);
            let eb = vm.invoke_virtual(ex.as_ref(), "applyAsDouble(Ljava/lang/Object;)D", &[b]).map(|v| v.as_double()).unwrap_or(0.0);
            if ea < eb { -1 } else if ea > eb { 1 } else { 0 }
        }
        5 => -cmp_invoke(vm, del, a, b),
        6 => {
            let c = cmp_invoke(vm, del, a, b);
            if c != 0 { c } else { cmp_invoke(vm, oth, a, b) }
        }
        7 => {
            if a.as_ref() == 0 { if b.as_ref() == 0 { 0 } else { -1 } }
            else if b.as_ref() == 0 { 1 }
            else { cmp_invoke(vm, del, a, b) }
        }
        8 => {
            if a.as_ref() == 0 { if b.as_ref() == 0 { 0 } else { 1 } }
            else if b.as_ref() == 0 { -1 }
            else { cmp_invoke(vm, del, a, b) }
        }
        _ => 0,
    };
    Ok(Val::Int(res))
}
fn native_comparator_reversed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    cmp_obj_new(vm, 5, Val::Ref(0), Val::Ref(r), Val::Ref(0))
}
fn native_comparator_then_cmp(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), Val::Ref(o))
}
fn native_comparator_then_fn(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let f = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sub = cmp_obj_new(vm, 1, f, Val::Ref(0), Val::Ref(0))?;
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), sub)
}
fn native_comparator_then_fn2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let f = args.get(1).copied().unwrap_or(Val::Ref(0));
    let c = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let sub = cmp_obj_new(vm, 1, f, Val::Ref(c), Val::Ref(0))?;
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), sub)
}
fn native_comparator_then_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let f = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sub = cmp_obj_new(vm, 2, f, Val::Ref(0), Val::Ref(0))?;
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), sub)
}
fn native_comparator_then_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let f = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sub = cmp_obj_new(vm, 3, f, Val::Ref(0), Val::Ref(0))?;
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), sub)
}
fn native_comparator_then_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let f = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sub = cmp_obj_new(vm, 4, f, Val::Ref(0), Val::Ref(0))?;
    cmp_obj_new(vm, 6, Val::Ref(0), Val::Ref(r), sub)
}
fn native_comparator_natural(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    cmp_obj_new(vm, 0, Val::Ref(0), Val::Ref(0), Val::Ref(0))
}
fn native_comparator_reverse_order(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    cmp_obj_new(vm, 5, Val::Ref(0), Val::Ref(0), Val::Ref(0))
}
fn native_comparator_reverse_order_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    cmp_obj_new(vm, 5, Val::Ref(0), Val::Ref(c), Val::Ref(0))
}
fn native_comparator_comparing(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(0).copied().unwrap_or(Val::Ref(0));
    cmp_obj_new(vm, 1, f, Val::Ref(0), Val::Ref(0))
}
fn native_comparator_comparing2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(0).copied().unwrap_or(Val::Ref(0));
    let c = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    cmp_obj_new(vm, 1, f, Val::Ref(c), Val::Ref(0))
}
fn native_comparator_comparing_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(0).copied().unwrap_or(Val::Ref(0));
    cmp_obj_new(vm, 2, f, Val::Ref(0), Val::Ref(0))
}
fn native_comparator_comparing_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(0).copied().unwrap_or(Val::Ref(0));
    cmp_obj_new(vm, 3, f, Val::Ref(0), Val::Ref(0))
}
fn native_comparator_comparing_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let f = args.get(0).copied().unwrap_or(Val::Ref(0));
    cmp_obj_new(vm, 4, f, Val::Ref(0), Val::Ref(0))
}
fn native_comparator_nulls_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    cmp_obj_new(vm, 7, Val::Ref(0), Val::Ref(c), Val::Ref(0))
}
fn native_comparator_nulls_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    cmp_obj_new(vm, 8, Val::Ref(0), Val::Ref(c), Val::Ref(0))
}

fn native_collator_instance(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/text/Collator;")?;
    Ok(Val::Ref(o))
}
fn collator_cmp(a: &str, b: &str) -> i32 {
    // Case-insensitive primary comparison with tie-break on original order.
    let la = a.to_lowercase(); let lb = b.to_lowercase();
    match la.cmp(&lb) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Greater => 1, core::cmp::Ordering::Equal => match a.cmp(b) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Greater => 1, core::cmp::Ordering::Equal => 0 } }
}
fn native_collator_compare(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let b = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    Ok(Val::Int(collator_cmp(&a, &b)))
}
fn native_collator_compare_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let b = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    Ok(Val::Int(collator_cmp(&a, &b)))
}
fn native_collator_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let k = vm.alloc_obj("Ljava/text/CollationKey;")?;
    let kr = vm.alloc_string(&s);
    vm.set_instance_field(k, "key", Val::Ref(kr))?;
    Ok(Val::Ref(k))
}
fn native_abstract(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    if vm.throw_trace {
        let mut ctx = String::new();
        for f in vm.call_names.iter().rev().take(10) { ctx.push_str(" <- "); ctx.push_str(f); }
        vm.log_lines.push(alloc::format!("[absdbg] abstract method called {}", ctx));
    }
    Err(VmError::Fatal(String::from("abstract/native method called")))
}
fn native_new_runtime(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_obj("Ljava/lang/Runtime;")?; Ok(Val::Ref(r)) }
fn native_available_processors(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_max_memory(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(64 * 1024 * 1024)) }
fn locale_tag(vm: &Vm, r: u32) -> String {
    vm.get_instance_field(r, "tag").ok().and_then(|v| if let Val::Ref(s) = v { vm.str_of(s).map(String::from) } else { None }).unwrap_or_default()
}
fn native_locale_get_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/Locale;")?;
    let ts = vm.alloc_string("en-US");
    vm.set_instance_field(r, "tag", Val::Ref(ts))?;
    Ok(Val::Ref(r))
}
fn native_locale_init_tag(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let t = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_else(|| String::from("en"));
    let ts = vm.alloc_string(&t.replace('_', "-"));
    vm.set_instance_field(r, "tag", Val::Ref(ts))?; Ok(Val::Int(0))
}
fn native_locale_init_lang_country(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let lang = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_else(|| String::from("en"));
    let country = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let tag = if country.is_empty() { lang } else { alloc::format!("{}-{}", lang, country) };
    let ts = vm.alloc_string(&tag);
    vm.set_instance_field(r, "tag", Val::Ref(ts))?; Ok(Val::Int(0))
}
fn native_locale_for_language_tag(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_else(|| String::from("en"));
    let r = vm.alloc_obj("Ljava/util/Locale;")?;
    let ts = vm.alloc_string(&t);
    vm.set_instance_field(r, "tag", Val::Ref(ts))?; Ok(Val::Ref(r))
}
fn native_locale_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Locale tags may arrive as "en-US" or "en_US"; Locale.toString() always
    // uses underscores (language_COUNTRY[_variant]).
    let t = locale_tag(vm, args[0].as_ref()).replace('-', "_");
    let mut parts = t.split('_');
    let lang = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    let mut out = String::from(lang);
    if let Some(first) = rest.first() {
        if !first.is_empty() { out.push('_'); out.push_str(first); }
    }
    if rest.len() >= 2 { out.push('_'); out.push_str(rest[1]); }
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_locale_to_language_tag(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = locale_tag(vm, args[0].as_ref());
    let r = vm.alloc_string(if t.is_empty() { "en" } else { &t });
    Ok(Val::Ref(r))
}
fn native_locale_get_language(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = locale_tag(vm, args[0].as_ref()).replace('_', "-");
    let lang = String::from(t.split('-').next().unwrap_or("en"));
    let r = vm.alloc_string(&lang); Ok(Val::Ref(r))
}
fn native_locale_get_country(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = locale_tag(vm, args[0].as_ref()).replace('_', "-");
    let c = String::from(t.split('-').nth(1).unwrap_or(""));
    let r = vm.alloc_string(&c); Ok(Val::Ref(r))
}
fn native_locale_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = locale_tag(vm, args[0].as_ref());
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(Val::Int(0)); }
    let b = locale_tag(vm, o);
    Ok(Val::Int(if a.eq_ignore_ascii_case(&b) { 1 } else { 0 }))
}
fn native_locale_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = locale_tag(vm, args[0].as_ref()).to_lowercase();
    let mut h: i32 = 0;
    for b in a.bytes() { h = h.wrapping_mul(31).wrapping_add(b as i32); }
    Ok(Val::Int(h))
}
fn native_println(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let s = if o == 0 { String::from("null") } else if let Some(x) = vm.str_of(o).map(String::from) { x } else { vm.invoke_virtual(o, "toString()Ljava/lang/String;", &[]).ok().and_then(|v| vm.str_of(v.as_ref()).map(String::from)).unwrap_or_default() };
    vm.host.log("stdout", &s);
    Ok(Val::Int(0))
}
fn native_file_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "path", args.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0))
}
fn file_path_str(vm: &mut Vm, r: u32) -> String {
    match vm.get_instance_field(r, "path") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn native_file_init2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let b = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let p = if a.is_empty() { b } else if a.ends_with('/') { format!("{}{}", a, b) } else { format!("{}/{}", a, b) };
    let s = vm.alloc_string(&p);
    vm.set_instance_field(args[0].as_ref(), "path", Val::Ref(s))?; Ok(Val::Int(0))
}
fn native_file_init_parent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = file_path_str(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    let b = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let p = if a.is_empty() { b } else if a.ends_with('/') { format!("{}{}", a, b) } else { format!("{}/{}", a, b) };
    let s = vm.alloc_string(&p);
    vm.set_instance_field(args[0].as_ref(), "path", Val::Ref(s))?; Ok(Val::Int(0))
}
fn native_file_true(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_file_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_long_zero(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn native_file_get_path(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "path") { Ok(Val::Ref(p)) if p != 0 => Ok(Val::Ref(p)), _ => { let s = vm.alloc_string(""); Ok(Val::Ref(s)) } }
}
fn native_file_get_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = file_path_str(vm, args[0].as_ref());
    let name = match p.rfind('/') { Some(i) => &p[i + 1..], None => p.as_str() };
    let s = vm.alloc_string(name); Ok(Val::Ref(s))
}
fn native_file_get_parent(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = file_path_str(vm, args[0].as_ref());
    match p.rfind('/') { Some(i) => { let s = vm.alloc_string(&p[..i]); Ok(Val::Ref(s)) }, None => Ok(Val::Ref(0)) }
}
fn native_file_get_parent_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = file_path_str(vm, args[0].as_ref());
    let parent = match p.rfind('/') { Some(i) => String::from(&p[..i]), None => return Ok(Val::Ref(0)) };
    let f = vm.alloc_obj("Ljava/io/File;")?;
    let s = vm.alloc_string(&parent);
    vm.set_instance_field(f, "path", Val::Ref(s))?;
    Ok(Val::Ref(f))
}
fn native_file_list_files(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/io/File;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_file_list(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/String;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_file_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = file_path_str(vm, args[0].as_ref());
    let mut h: i32 = 0;
    for c in p.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); }
    Ok(Val::Int(h))
}
fn native_file_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = file_path_str(vm, args[0].as_ref());
    let ob = args.get(1).copied().unwrap_or(Val::Ref(0)).as_ref();
    if ob == 0 { return Ok(Val::Int(0)); }
    let b = file_path_str(vm, ob);
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn native_throwable_get_cause(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    match vm.get_instance_field(r, "cause") { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}
fn native_throwable_message(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    match vm.get_instance_field(r, "detailMessage") { Ok(Val::Ref(x)) if x != 0 => return Ok(Val::Ref(x)), _ => {} }
    // Some exception subclasses (e.g. ComposeRuntimeError) override getMessage
    // in DEX; call it when invoked through Throwable.getMessage().
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let key = "getMessage()Ljava/lang/String;";
    if let Some((owner, _)) = vm.find_method(&cls, key) {
        if owner != "Ljava/lang/Throwable;" {
            let mut full = Vec::with_capacity(1);
            full.push(Val::Ref(r));
            return vm.call_def(&owner, key, &full);
        }
    }
    Ok(Val::Ref(0))
}
fn native_empty_stacktrace(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // Exceptions carry a synthetic single frame (coroutine debugging helpers
    // index stackTrace[0] without checking length).
    let r = vm.alloc_array("[Ljava/lang/StackTraceElement;", 1, Val::Ref(0))?;
    let ste = vm.alloc_obj("Ljava/lang/StackTraceElement;")?;
    let cls = vm.alloc_string("java.lang.Thread"); let m = vm.alloc_string("run");
    let f = vm.alloc_string("Thread.java");
    vm.set_instance_field(ste, "declaringClass", Val::Ref(cls))?;
    vm.set_instance_field(ste, "methodName", Val::Ref(m))?;
    vm.set_instance_field(ste, "fileName", Val::Ref(f))?;
    vm.set_instance_field(ste, "lineNumber", Val::Int(-1))?;
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(r)?.data { a[0] = Val::Ref(ste); }
    Ok(Val::Ref(r))
}
fn native_ste_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "declaringClass", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "methodName", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "fileName", args.get(3).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "lineNumber", args.get(4).copied().unwrap_or(Val::Int(0)))?;
    Ok(Val::Int(0))
}
fn native_ste_init3(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_ste_init(vm, &[args[0], args.get(1).copied().unwrap_or(Val::Ref(0)), args.get(2).copied().unwrap_or(Val::Ref(0)), args.get(3).copied().unwrap_or(Val::Ref(0)), Val::Int(-1)])
}
fn native_ste_class(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "declaringClass") { Ok(v) => v, Err(_) => Val::Ref(0) })
}
fn native_ste_method(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "methodName") { Ok(v) => v, Err(_) => Val::Ref(0) })
}
fn native_ste_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "fileName") { Ok(v) => v, Err(_) => Val::Ref(0) })
}
fn native_ste_line(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "lineNumber") { Ok(v) => v, Err(_) => Val::Int(0) })
}
fn native_ste_tostring(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let c = match vm.get_instance_field(args[0].as_ref(), "declaringClass") { Ok(v) => String::from(vm.str_of(v.as_ref()).unwrap_or("")), Err(_) => String::new() };
    let m = match vm.get_instance_field(args[0].as_ref(), "methodName") { Ok(v) => String::from(vm.str_of(v.as_ref()).unwrap_or("")), Err(_) => String::new() };
    let s = format!("{}.{}", c, m);
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn native_identity_self(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args[0].as_ref())) }
pub fn native_throwable_init_msg_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_throwable_init_msg(vm, args) }
fn native_throwable_init_msg(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "detailMessage", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    if let Some(c) = args.get(2) { vm.set_instance_field(args[0].as_ref(), "cause", *c)?; }
    Ok(Val::Int(0))
}
fn native_throwable_init_cause2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "cause", c)?;
    Ok(Val::Int(0))
}
fn native_throwable_init_cause(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let c = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "cause", c)?;
    Ok(Val::Ref(r))
}
fn native_empty_suppressed(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/Throwable;", 0, Val::Ref(0))?;
    Ok(Val::Ref(r))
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
fn native_timertask_cancel(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let _ = vm.set_instance_field(r, "cancelled", Val::Int(1));
    Ok(Val::Int(1))
}
fn native_timertask_when(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Long(match vm.get_instance_field(args[0].as_ref(), "when") { Ok(Val::Long(v)) => v, _ => 0 }))
}
fn timer_schedule_impl(vm: &mut Vm, task: u32, delay: i64, period: i64) -> Result<Val, VmError> {
    if task == 0 { return Ok(Val::Int(0)); }
    let now = vm.host.now_ms();
    let due = now + delay.max(0);
    let _ = vm.set_instance_field(task, "when", Val::Long(due));
    vm.timers.push((due, period, task));
    Ok(Val::Int(0))
}
fn native_timer_schedule(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, 0)
}
fn native_timer_schedule_period(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let period = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, period)
}
fn native_timer_schedule_ret(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, 0)?;
    Ok(Val::Ref(task))
}
fn native_timer_schedule_date(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // (TimerTask, long delay, Date) — period variant with Date ignored
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let period = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, period)
}
fn timer_date_delay(vm: &mut Vm, date: Val) -> i64 {
    let d = date.as_ref();
    if d == 0 { return 0; }
    let ms = vm.invoke_virtual(d, "getTime()J", &[]).map(|v| v.as_long()).unwrap_or(0);
    (ms - vm.host.wall_ms()).max(0)
}
fn native_timer_schedule_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = timer_date_delay(vm, args.get(2).copied().unwrap_or(Val::Ref(0)));
    timer_schedule_impl(vm, task, delay, 0)
}
fn native_timer_schedule_at_period(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = timer_date_delay(vm, args.get(2).copied().unwrap_or(Val::Ref(0)));
    let period = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, period)
}
fn native_timer_schedule_fixed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = args.get(2).map(|v| v.as_long()).unwrap_or(0);
    let period = args.get(4).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, period)
}
fn native_timer_schedule_fixed_date(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let task = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let delay = timer_date_delay(vm, args.get(2).copied().unwrap_or(Val::Ref(0)));
    let period = args.get(3).map(|v| v.as_long()).unwrap_or(0);
    timer_schedule_impl(vm, task, delay, period)
}

fn native_zero_long(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(0)) }
fn native_empty_str(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
fn native_st_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = args.get(1).copied().unwrap_or(Val::Ref(0));
    let d = args.get(2).copied().unwrap_or(Val::Ref(0));
    let rd = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    vm.set_instance_field(r, "str", s)?;
    vm.set_instance_field(r, "delim", d)?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    vm.set_instance_field(r, "retDelims", Val::Int(rd))?;
    Ok(Val::Int(0))
}
fn st_fields(vm: &Vm, r: u32) -> (String, String, i32) {
    let s = match vm.get_instance_field(r, "str") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let d = match vm.get_instance_field(r, "delim") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from(" \t\n\r\u{000c}") };
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(p)) => p, _ => 0 };
    (s, d, pos)
}
fn st_next_tok(vm: &mut Vm, r: u32, delim: &str) -> Result<Option<String>, VmError> {
    let (s, _, pos) = st_fields(vm, r);
    let chars: Vec<char> = s.chars().collect();
    let mut i = pos.max(0) as usize;
    while i < chars.len() && delim.contains(chars[i]) { i += 1; }
    if i >= chars.len() { return Ok(None); }
    let start = i;
    while i < chars.len() && !delim.contains(chars[i]) { i += 1; }
    let tok: String = chars[start..i].iter().collect();
    vm.set_instance_field(r, "pos", Val::Int(i as i32))?;
    Ok(Some(tok))
}
fn native_st_has_more(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (s, d, pos) = st_fields(vm, r);
    let chars: Vec<char> = s.chars().collect();
    let mut i = pos.max(0) as usize;
    while i < chars.len() && d.contains(chars[i]) { i += 1; }
    Ok(Val::Int(if i < chars.len() { 1 } else { 0 }))
}
fn native_st_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (_, d, _) = st_fields(vm, r);
    match st_next_tok(vm, r, &d)? {
        Some(t) => { let sr = vm.alloc_string(&t); Ok(Val::Ref(sr)) }
        None => Err(vm.make_exception("Ljava/util/NoSuchElementException;", "")),
    }
}
fn native_st_next_delim(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let d = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    match st_next_tok(vm, r, &d)? {
        Some(t) => { let sr = vm.alloc_string(&t); Ok(Val::Ref(sr)) }
        None => Err(vm.make_exception("Ljava/util/NoSuchElementException;", "")),
    }
}
fn native_st_count(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (s, d, pos) = st_fields(vm, r);
    let chars: Vec<char> = s.chars().collect();
    let mut i = pos.max(0) as usize;
    let mut n = 0;
    while i < chars.len() {
        while i < chars.len() && d.contains(chars[i]) { i += 1; }
        if i >= chars.len() { break; }
        n += 1;
        while i < chars.len() && !d.contains(chars[i]) { i += 1; }
    }
    Ok(Val::Int(n))
}
fn native_st_is_delimiter(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_st_is_delimiter_str(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_bis_available(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pbpos") { Ok(Val::Int(v)) => v, _ => 0 };
    let len = match vm.get_instance_field(r, "pblen") { Ok(Val::Int(v)) => v, _ => 0 };
    if pos < len { return Ok(Val::Int(len - pos)); }
    let inner = match vm.get_instance_field(r, "in") { Ok(Val::Ref(p)) if p != 0 => p, _ => 0 };
    if inner == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(vm.invoke_virtual(inner, "available()I", &[]).map(|v| v.as_int()).unwrap_or(0)))
}
fn native_bis_mark(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let lim = args.get(1).map(|v| v.as_int()).unwrap_or(1).max(1) as usize;
    let arr = vm.alloc_array("[B", lim, Val::Int(0))?;
    vm.set_instance_field(r, "pb", Val::Ref(arr))?;
    vm.set_instance_field(r, "pbpos", Val::Int(0))?;
    vm.set_instance_field(r, "pblen", Val::Int(0))?;
    vm.set_instance_field(r, "marking", Val::Int(1))?;
    Ok(Val::Int(0))
}
fn native_bis_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    // Replay buffered bytes from the last mark, then resume the inner stream.
    vm.set_instance_field(r, "pbpos", Val::Int(0))?;
    vm.set_instance_field(r, "marking", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_bis_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inps = args.get(1).copied().unwrap_or(Val::Ref(0));
    let _ = vm.set_instance_field(r, "in", inps);
    Ok(Val::Int(0))
}
fn native_bis_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pbpos") { Ok(Val::Int(v)) => v, _ => 0 };
    let len = match vm.get_instance_field(r, "pblen") { Ok(Val::Int(v)) => v, _ => 0 };
    if pos < len {
        let arr = match vm.get_instance_field(r, "pb") { Ok(Val::Ref(a)) => a, _ => 0 };
        if arr != 0 {
            let b = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.get(pos as usize).map(|v| v.as_int()).unwrap_or(-1), _ => -1 };
            vm.set_instance_field(r, "pbpos", Val::Int(pos + 1))?;
            return Ok(Val::Int(b));
        }
    }
    let inner = match vm.get_instance_field(r, "in") { Ok(Val::Ref(p)) if p != 0 => p, _ => 0 };
    if inner == 0 { return Ok(Val::Int(-1)); }
    let b = vm.invoke_virtual(inner, "read()I", &[])?.as_int();
    let marking = matches!(vm.get_instance_field(r, "marking"), Ok(Val::Int(v)) if v != 0);
    if marking && b >= 0 {
        let arr = match vm.get_instance_field(r, "pb") { Ok(Val::Ref(a)) => a, _ => 0 };
        if arr != 0 {
            let cap = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len(), _ => 0 };
            if (len as usize) < cap {
                if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[len as usize] = Val::Int(b); }
                vm.set_instance_field(r, "pblen", Val::Int(len + 1))?;
            } else {
                vm.set_instance_field(r, "marking", Val::Int(0))?;
            }
        }
    }
    Ok(Val::Int(b))
}
fn native_bis_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pbpos") { Ok(Val::Int(v)) => v, _ => 0 };
    let plen = match vm.get_instance_field(r, "pblen") { Ok(Val::Int(v)) => v, _ => 0 };
    if pos < plen {
        let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let arr = match vm.get_instance_field(r, "pb") { Ok(Val::Ref(a)) => a, _ => 0 };
        let mut n = 0usize;
        if arr != 0 {
            let src: Vec<i8> = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.iter().map(|v| v.as_int() as i8).collect(), _ => Vec::new() };
            let end = (pos as usize + len).min(plen as usize).min(src.len());
            if b != 0 {
                if let ObjData::Array(ref mut dst) = vm.obj_mut(b)?.data {
                    let mut i = pos as usize;
                    while i < end && off + n < dst.len() { dst[off + n] = Val::Int(src[i] as i32); n += 1; i += 1; }
                }
            }
        }
        vm.set_instance_field(r, "pbpos", Val::Int(pos + n as i32))?;
        if n > 0 { return Ok(Val::Int(n as i32)); }
    }
    let inner = match vm.get_instance_field(r, "in") { Ok(Val::Ref(p)) if p != 0 => p, _ => 0 };
    if inner == 0 { return Ok(Val::Int(-1)); }
    let b = args.get(1).copied().unwrap_or(Val::Ref(0));
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    vm.invoke_virtual(inner, "read([BII)I", &[b, Val::Int(off), Val::Int(len)])
}
// ---- java.io.Reader / BufferedReader / InputStreamReader / OutputStreamWriter ----
fn native_reader_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inner = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "in", inner)?;
    // No pushed-back char yet (0 would be treated as a pending NUL char).
    vm.set_instance_field(r, "pushback", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn native_isr_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inner = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "in", inner)?;
    let empty = vm.alloc_string("");
    vm.set_instance_field(r, "pending", Val::Ref(empty))?;
    vm.set_instance_field(r, "ppos", Val::Int(0))?;
    vm.set_instance_field(r, "pushback", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn native_isr_encoding(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("UTF-8"); Ok(Val::Ref(s))
}
fn reader_in(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "in") { Ok(Val::Ref(p)) => p, _ => 0 }
}
fn reader_next(vm: &mut Vm, r: u32) -> Result<i32, VmError> {
    // One-char pushback (used by readLine for CRLF handling).
    if let Ok(Val::Int(pb)) = vm.get_instance_field(r, "pushback") {
        if pb >= 0 {
            let _ = vm.set_instance_field(r, "pushback", Val::Int(-1));
            return Ok(pb);
        }
    }
    // InputStreamReader: decode bytes from the wrapped InputStream.
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls == "Ljava/io/InputStreamReader;" {
        // pending decoded chars?
        let pend = match vm.get_instance_field(r, "pending") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
        let ppos = match vm.get_instance_field(r, "ppos") { Ok(Val::Int(v)) => v, _ => 0 };
        let chars: Vec<char> = pend.chars().collect();
        if ppos < chars.len() as i32 { return Ok(chars[ppos as usize] as i32); }
        let inner = reader_in(vm, r);
        if inner == 0 { return Ok(-1); }
        let b0 = vm.invoke_virtual(inner, "read()I", &[])?.as_int();
        if b0 < 0 { return Ok(-1); }
        let b0u = b0 as u32 & 0xff;
        let need = if b0u < 0x80 { 0 } else if b0u >= 0xc0 && b0u < 0xe0 { 1 } else if b0u >= 0xe0 && b0u < 0xf0 { 2 } else if b0u >= 0xf0 { 3 } else { 0 };
        let mut bytes = alloc::vec![b0u as u8];
        for _ in 0..need {
            let bn = vm.invoke_virtual(inner, "read()I", &[])?.as_int();
            if bn < 0 { break; }
            bytes.push((bn as u32 & 0xff) as u8);
        }
        let s = String::from_utf8_lossy(&bytes);
        let ch = s.chars().next().unwrap_or('\u{fffd}');
        Ok(ch as i32)
    } else {
        let inner = reader_in(vm, r);
        if inner == 0 { return Ok(-1); }
        let c = vm.invoke_virtual(inner, "read()I", &[])?.as_int();
        Ok(c)
    }
}
fn string_reader_read_into(vm: &mut Vm, r: u32, arr: u32, off: i32, len: i32) -> Result<i32, VmError> {
    if len <= 0 { return Ok(0); }
    let s = vm.str_of(vm.get_instance_field(r, "buf").ok().map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let pos = vm.get_instance_field(r, "pos").map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = s.chars().collect();
    if pos >= chars.len() { return Ok(-1); }
    let n = len.min((chars.len() - pos) as i32) as usize;
    if arr != 0 {
        let off = off.max(0) as usize;
        if let ObjData::Array(ref mut dst) = vm.obj_mut(arr)?.data {
            let mut i = 0usize;
            while i < n && off + i < dst.len() {
                dst[off + i] = Val::Int(chars[pos + i] as i32);
                i += 1;
            }
        }
    }
    vm.set_instance_field(r, "pos", Val::Int((pos + n) as i32))?;
    Ok(n as i32)
}
fn native_string_reader_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(string_reader_read_into(vm, r, arr, off, len)?))
}
fn native_string_reader_read_arr_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(c) => c.len() as i32, _ => 0 }, Err(_) => 0 };
    Ok(Val::Int(string_reader_read_into(vm, r, arr, 0, len)?))
}
fn native_reader_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    Ok(Val::Int(reader_next(vm, r)?))
}
fn reader_read_into(vm: &mut Vm, r: u32, arr: u32, off: i32, len: i32) -> Result<i32, VmError> {
    if len <= 0 { return Ok(0); }
    let mut n = 0i32;
    while n < len {
        let c = reader_next(vm, r)?;
        if c < 0 { break; }
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
            let idx = (off + n) as usize;
            if idx < a.len() { a[idx] = Val::Int(c); } else { break; }
        }
        n += 1;
    }
    if n == 0 { Ok(-1) } else { Ok(n) }
}
fn native_reader_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(reader_read_into(vm, r, arr, off, len)?))
}
fn native_reader_read_arr_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 };
    Ok(Val::Int(reader_read_into(vm, r, arr, 0, len)?))
}
fn native_buffered_read_line(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut out = String::new();
    let mut got = false;
    loop {
        let c = reader_next(vm, r)?;
        if c < 0 { break; }
        got = true;
        if c == 10 { break; }
        if c == 13 {
            // CRLF: consume the following LF if present.
            let n = reader_next(vm, r)?;
            if n >= 0 && n != 10 {
                let _ = vm.set_instance_field(r, "pushback", Val::Int(n));
            }
            break;
        }
        if let Some(ch) = char::from_u32(c as u32) { out.push(ch); }
    }
    if !got { return Ok(Val::Ref(0)); }
    let sr = vm.alloc_string(&out);
    Ok(Val::Ref(sr))
}
fn native_reader_ready(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_reader_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let inner = reader_in(vm, args[0].as_ref());
    if inner != 0 { let _ = vm.invoke_virtual(inner, "close()V", &[]); }
    Ok(Val::Int(0))
}
fn native_reader_skip(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_long()).unwrap_or(0).max(0);
    let mut k = 0i64;
    while k < n {
        let c = reader_next(vm, r)?;
        if c < 0 { break; }
        k += 1;
    }
    Ok(Val::Long(k))
}
fn native_reader_lines(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Minimal Stream<String> support: collect lines into an ArrayList-backed
    // object whose toList/forEach are handled by java.util.stream stubs.
    let r = args[0].as_ref();
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(list, "<init>()V", &[]);
    for _ in 0..100000 {
        let line = native_buffered_read_line(vm, &[Val::Ref(r)])?;
        if line.as_ref() == 0 { break; }
        let _ = vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[line]);
    }
    let st = vm.alloc_obj("Ljava/util/stream/Stream;")?;
    vm.set_instance_field(st, "list", Val::Ref(list))?;
    Ok(Val::Ref(st))
}
fn native_osw_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "out", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn osw_write_str(vm: &mut Vm, r: u32, s: &str) -> Result<(), VmError> {
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(p)) => p, _ => 0 };
    if out == 0 { return Ok(()); }
    let bytes = s.as_bytes();
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i32); }
    }
    let _ = vm.invoke_virtual(out, "write([BII)V", &[Val::Ref(arr), Val::Int(0), Val::Int(bytes.len() as i32)]);
    Ok(())
}
fn native_osw_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    osw_write_str(vm, r, &s)?;
    Ok(Val::Int(0))
}
fn native_osw_write_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let chars: Vec<char> = s.chars().collect();
    let a = off.min(chars.len());
    let b = (off + len).min(chars.len());
    let sub: String = chars[a..b].iter().collect();
    osw_write_str(vm, r, &sub)?;
    Ok(Val::Int(0))
}
fn native_osw_write_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let vals: Vec<Val> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
    let mut s = String::new();
    for i in off..(off + len).min(vals.len()) {
        if let Some(ch) = char::from_u32(vals[i].as_int() as u32) { s.push(ch); }
    }
    osw_write_str(vm, r, &s)?;
    Ok(Val::Int(0))
}
fn native_osw_write_char(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let c = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    let s: String = char::from_u32(c).map(|ch| alloc::string::String::from(ch)).unwrap_or_default();
    osw_write_str(vm, r, &s)?;
    Ok(Val::Int(0))
}
fn native_osw_flush(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let out = match vm.get_instance_field(args[0].as_ref(), "out") { Ok(Val::Ref(p)) => p, _ => 0 };
    if out != 0 { let _ = vm.invoke_virtual(out, "flush()V", &[]); }
    Ok(Val::Int(0))
}

fn native_rrwl_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let rl = vm.alloc_obj("Ljava/util/concurrent/locks/ReentrantLock;")?;
    let wl = vm.alloc_obj("Ljava/util/concurrent/locks/ReentrantLock;")?;
    let _ = vm.set_instance_field(r, "readLock", Val::Ref(rl));
    let _ = vm.set_instance_field(r, "writeLock", Val::Ref(wl));
    Ok(Val::Int(0))
}
fn native_rrwl_read_lock(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "readLock") { Ok(Val::Ref(p)) if p != 0 => Ok(Val::Ref(p)), _ => Ok(Val::Ref(0)) }
}
fn native_rrwl_write_lock(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "writeLock") { Ok(Val::Ref(p)) if p != 0 => Ok(Val::Ref(p)), _ => Ok(Val::Ref(0)) }
}
fn native_zero2(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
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
fn native_noop(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_null(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_object_equals(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if args[0].as_ref() == args.get(1).map(|v| v.as_ref()).unwrap_or(0) { 1 } else { 0 }))
}
fn native_identity_arg1(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.get(1).map(|v| v.as_ref()).unwrap_or(0))) }
fn native_identity_arg0(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(args.first().map(|v| v.as_ref()).unwrap_or(0))) }
fn native_get_property(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let k = alloc::string::String::from(vm.str_of(args[0].as_ref()).unwrap_or(""));
    if let Some(v) = vm.sys_props.get(&k).cloned() { let r = vm.alloc_string(&v); return Ok(Val::Ref(r)); }
    let v: &str = match k.as_str() {
        "os.name" => "Android", "os.version" => "15", "line.separator" => "\n",
        "java.vm.name" => "andrulator", "file.separator" => "/", "path.separator" => ":",
        "user.language" => "en", "user.country" => "US", "user.dir" => "/",
        "java.io.tmpdir" => "/tmp", "user.home" => "/", "user.name" => "u0_a0",
        "java.vendor" => "The Android Project", "java.vm.name" => "Dalvik", "java.vm.vendor" => "The Android Project",
        "java.specification.version" => "17", "java.class.version" => "61.0",
        "java.runtime.version" => "17.0.0", "java.ext.dirs" => "", "java.class.path" => ".",
        "java.library.path" => "/vendor/lib:/system/lib", "os.arch" => "aarch64",
        "java.vm.version" => "2.1.0", "java.version" => "17",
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
fn native_enum_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cls = vm.class_obj_desc(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let want = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    if cls.is_empty() { return Err(vm.make_exception("Ljava/lang/IllegalArgumentException;", "enum class is null")); }
    vm.ensure_hierarchy(&cls)?;
    let _ = vm.ensure_clinit(&cls);
    // Look through the $VALUES array (works for enums whose constants are
    // stored in a plain array field rather than static enum fields).
    let mut cand: Vec<Val> = Vec::new();
    let arr_typ = alloc::format!("[{}", cls);
    // Collect static fields that hold arrays of the enum type or instances of
    // it (R8-renamed enums may name the values array e.g. `i` and constants
    // `f/g/h`; there is no `$VALUES` field then).
    let mut arr_fields: Vec<String> = Vec::new();
    let mut inst_fields: Vec<String> = Vec::new();
    if let Some(c) = vm.class_info(&cls) {
        for (n, t) in c.static_fields.iter() {
            if *t == arr_typ { arr_fields.push(n.clone()); }
            else if *t == cls { inst_fields.push(n.clone()); }
        }
    }
    for f in arr_fields.iter() {
        if let Ok(Val::Ref(a)) = vm.get_static_field(&cls, f) {
            if a != 0 {
                if let Ok(o) = vm.obj(a) { if let crate::vm::ObjData::Array(ref arr) = o.data { cand.extend(arr.iter().cloned()); } }
            }
        }
    }
    for f in inst_fields.iter() {
        if let Ok(v) = vm.get_static_field(&cls, f) {
            if v.as_ref() != 0 { cand.push(v); }
        }
    }
    for v in cand {
        let vr = v.as_ref();
        if vr == 0 { continue; }
        let nm = vm.invoke_virtual(vr, "name()Ljava/lang/String;", &[]).ok();
        if let Some(Val::Ref(sr)) = nm {
            if vm.str_of(sr) == Some(want.as_str()) { return Ok(Val::Ref(vr)); }
        }
    }
    // Fall back to a static field with the requested name.
    if let Ok(v) = vm.get_static_field(&cls, &want) {
        if v.as_ref() != 0 { return Ok(v); }
    }
    Err(vm.make_exception("Ljava/lang/IllegalArgumentException;", &alloc::format!("No enum constant {}.{}", cls, want)))
}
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
fn native_enum_hash(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // java.lang.Enum.hashCode() is final and returns super.hashCode() (identity
    // hash), not ordinal. Using ordinal made every enum constant with the same
    // ordinal collide across enum classes.
    let r = args[0].as_ref();
    Ok(Val::Int(if r == 0 { 0 } else { (r as i32).wrapping_mul(0x9e3779b1u32 as i32) }))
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
fn native_byte_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0))
}
fn native_byte_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let v: i32 = s.trim().parse().unwrap_or(0);
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(v))?; Ok(Val::Int(0))
}
fn native_byte_value_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let v: i32 = s.trim().parse().unwrap_or(0);
    native_byte_value_of(vm, &[Val::Int(v)])
}
fn native_byte_value_of_str_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|v| v.as_int()).unwrap_or(10);
    let v = crate::java::parse_radix_i64(s.trim(), radix) as i32;
    native_byte_value_of(vm, &[Val::Int(v)])
}
fn native_byte_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    Ok(Val::Int(s.trim().parse::<i32>().unwrap_or(0)))
}
fn native_byte_parse_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|v| v.as_int()).unwrap_or(10);
    Ok(Val::Int(crate::java::parse_radix_i64(s.trim(), radix) as i32))
}
fn native_byte_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let t = s.trim();
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') { (true, r) } else if let Some(r) = t.strip_prefix('+') { (false, r) } else { (false, t) };
    let (radix, digits) = if let Some(r) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) { (16, r) } else if rest.len() > 1 && rest.starts_with('0') { (8, &rest[1..]) } else { (10, rest) };
    let v = crate::java::parse_radix_i64(digits, radix) as i32;
    native_byte_value_of(vm, &[Val::Int(if neg { -v } else { v })])
}
fn native_short_value_of_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let v: i32 = s.trim().parse().unwrap_or(0);
    let r = vm.alloc_obj("Ljava/lang/Short;")?; vm.set_instance_field(r, "value", Val::Int(v))?; Ok(Val::Ref(r))
}
fn native_short_value_of_str_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|v| v.as_int()).unwrap_or(10);
    let v = crate::java::parse_radix_i64(s.trim(), radix) as i32;
    let r = vm.alloc_obj("Ljava/lang/Short;")?; vm.set_instance_field(r, "value", Val::Int(v))?; Ok(Val::Ref(r))
}
fn native_short_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    Ok(Val::Int(s.trim().parse::<i32>().unwrap_or(0)))
}
fn native_short_parse_radix(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let radix = args.get(1).map(|v| v.as_int()).unwrap_or(10);
    Ok(Val::Int(crate::java::parse_radix_i64(s.trim(), radix) as i32))
}
fn native_short_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let t = s.trim();
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') { (true, r) } else if let Some(r) = t.strip_prefix('+') { (false, r) } else { (false, t) };
    let (radix, digits) = if let Some(r) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) { (16, r) } else if rest.len() > 1 && rest.starts_with('0') { (8, &rest[1..]) } else { (10, rest) };
    let v = crate::java::parse_radix_i64(digits, radix) as i32;
    let r = vm.alloc_obj("Ljava/lang/Short;")?; vm.set_instance_field(r, "value", Val::Int(if neg { -v } else { v }))?; Ok(Val::Ref(r))
}
fn native_short_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0))
}
fn native_short_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(s.trim().parse::<i32>().unwrap_or(0)))?; Ok(Val::Int(0))
}
fn native_number_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value")? { Val::Int(v) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}

// ---- ClassLoader / Class.forName ----
fn native_class_for_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = vm.str_of(args.get(args.len() - 1).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or("").replace('.', "/");
    let desc = alloc::format!("L{};", n);
    // Android's Class.forName throws ClassNotFoundException for classes that are
    // not on the classpath; it must NOT synthesize an auto-stub. Optional
    // dependency probes (e.g. kotlin-reflect's ReflectionFactoryImpl) rely on
    // the exception to fall back to their pure-Kotlin implementation.
    // Only classes really defined by a loaded DEX or registered builtin count.
    let known = match vm.class_info(&desc) {
        Some(c) => !c.auto_stub,
        None => {
            if vm.dex_defines(&desc) {
                vm.ensure_class(&desc).is_ok() && vm.class_info(&desc).map(|c| !c.auto_stub).unwrap_or(false)
            } else { false }
        }
    };
    if !known {
        return Err(vm.make_exception("Ljava/lang/ClassNotFoundException;", &n.replace('/', ".")));
    }
    let r = vm.alloc_class_obj(&desc)?;
    Ok(Val::Ref(r))
}

// ---- ThreadLocal ----
// Keyed by (ThreadLocal object, current thread identity object): the VM runs
// all guest threads on one host thread, so a single `value` field would leak
// between the main thread, inline worker threads and coroutine loop threads.
fn tl_thread_key(vm: &mut Vm) -> Result<u32, VmError> {
    if let Some(t) = vm.current_thread { if t != 0 { return Ok(t); } }
    if let Some(t) = vm.main_thread { if t != 0 { return Ok(t); } }
    let r = vm.alloc_obj("Ljava/lang/Thread;")?;
    let n = vm.alloc_string("main");
    vm.set_instance_field(r, "name", Val::Ref(n))?;
    vm.set_instance_field(r, "tid", Val::Int(1))?;
    vm.main_thread = Some(r);
    Ok(r)
}
fn native_tl_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let tid = tl_thread_key(vm)?;
    if let Some(v) = vm.tl_values.get(&(r, tid)).copied() { return Ok(v); }
    let v = vm.invoke_virtual(r, "initialValue()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0));
    vm.tl_values.insert((r, tid), v);
    Ok(v)
}
fn native_tl_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let tid = tl_thread_key(vm)?;
    let v = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.tl_values.insert((r, tid), v);
    Ok(Val::Int(0))
}
fn native_tl_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let tid = tl_thread_key(vm)?;
    vm.tl_values.remove(&(r, tid));
    Ok(Val::Int(0))
}
fn native_tl_with_initial(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/ThreadLocal;")?;
    let sup = args.get(0).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "value", sup)?;
    vm.set_instance_field(r, "set", Val::Int(0))?;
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
fn native_empty_stack_trace(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // Kotlin's Throwable stack-trace helpers read element 0 unconditionally, so
    // return a single synthetic frame describing the top of the guest stack.
    let mut cls = String::from("Unknown");
    let mut meth = String::from("<unknown>");
    if let Some(top) = vm.call_names.last() {
        // key format: class.method(proto)ret
        if let Some(i) = top.find('.') {
            cls = String::from(&top[..i]);
            let rest = &top[i + 1..];
            let j = rest.find('(').unwrap_or(rest.len());
            meth = String::from(&rest[..j]);
        }
    }
    let r = vm.alloc_array("[Ljava/lang/StackTraceElement;", 1, Val::Ref(0))?;
    let el = vm.alloc_obj("Ljava/lang/StackTraceElement;")?;
    let cn = vm.alloc_string(&cls);
    let mn = vm.alloc_string(&meth);
    let _ = vm.set_instance_field(el, "declaringClass", Val::Ref(cn));
    let _ = vm.set_instance_field(el, "methodName", Val::Ref(mn));
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(r)?.data { a[0] = Val::Ref(el); }
    Ok(Val::Ref(r))
}
fn native_thread_state(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // java.lang.Thread$State.RUNNABLE
    let _ = vm.ensure_hierarchy("Ljava/lang/Thread$State;");
    if let Ok(Val::Ref(f)) = vm.get_static_field("Ljava/lang/Thread$State;", "RUNNABLE") {
        if f != 0 { return Ok(Val::Ref(f)); }
    }
    Ok(Val::Ref(0))
}
fn native_thread_set_daemon(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let v = args.get(1).map(|x| x.as_int()).unwrap_or(0);
    vm.set_instance_field(r, "daemon", Val::Int(if v != 0 { 1 } else { 0 }))?;
    Ok(Val::Int(0))
}
fn native_thread_is_daemon(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "daemon") {
        Ok(Val::Int(v)) => Ok(Val::Int(if v != 0 { 1 } else { 0 })),
        _ => Ok(Val::Int(0)),
    }
}
fn native_thread_init_name_only(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let name = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "name", name)?;
    vm.set_instance_field(r, "daemon", Val::Int(0))?;
    vm.set_instance_field(r, "started", Val::Int(0))?;
    let tid = (vm.uuid_counter as i32).wrapping_add(1000);
    vm.uuid_counter = vm.uuid_counter.wrapping_add(1);
    vm.set_instance_field(r, "tid", Val::Int(tid))?;
    Ok(Val::Int(0))
}
fn native_thread_sleep(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ms = args.get(0).map(|v| v.as_long()).unwrap_or(0).max(0);
    if ms > 0 { vm.host.sleep_ms(ms); }
    // Single-threaded VM: a worker Thread that sleeps repeatedly (e.g. OsMand's
    // tile loader polling its empty request queue every 50ms) is a yield point.
    // Let the worker make a few passes so one-shot sleep-and-continue workers
    // (e.g. Notes' loaders) still complete, then abandon it instead of spinning
    // until the inline budget is exhausted, burning millions of interpreter
    // steps the main thread needs. The main loop continues without it.
    if vm.thread_step_deadline != 0 {
        vm.thread_sleep_count += 1;
        if vm.thread_sleep_count >= 12 {
            return Err(VmError::Fatal(String::from("inline thread budget exceeded")));
        }
    }
    Ok(Val::Int(0))
}
fn native_thread_start(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Single-threaded VM: run the Thread's run() inline. A Thread subclass
    // (e.g. kotlinx.coroutines scheduling Worker) overrides run(); the default
    // Thread.run() delegates to the Runnable target in `target`.
    // Swap Thread.currentThread() identity while running so code that checks
    // "am I on the main thread?" (Room, WorkManager) sees a worker thread.
    let r = args[0].as_ref();
    if r == 0 { return Ok(Val::Int(0)); }
    if let Ok(Val::Int(1)) = vm.get_instance_field(r, "started") {
        // Thread.start() called twice on an already started thread.
        return Err(vm.make_exception("Ljava/lang/IllegalThreadStateException;", "thread already started"));
    }
    vm.set_instance_field(r, "started", Val::Int(1))?;
    // Daemon event-loop threads (kotlinx.coroutines DefaultExecutor and
    // CoroutineScheduler workers) never return from run(): do not execute
    // them inline in this single-threaded VM. Code that dispatches to them
    // is driven by the main/blocking path or frame pump instead.
    let daemon = matches!(vm.get_instance_field(r, "daemon"), Ok(Val::Int(v)) if v != 0);
    if daemon {
        // Daemon threads split into two kinds in real apps:
        //  - endless event-loop workers (kotlinx.coroutines DefaultExecutor /
        //    CoroutineScheduler, HandlerThread, Timer, render threads): running
        //    them inline would never return, so just record and skip;
        //  - short-lived helper threads (e.g. Apache HttpClient's
        //    TimeoutController "Timeout guard" around a socket connect): they
        //    do work and finish, and the caller (Thread.join + isAlive) needs
        //    their side effects, so run them inline with a bounded budget.
        let mut endless = false;
        let tcls = vm.class_of(r).map(String::from).unwrap_or_default();
        let tgt = match vm.get_instance_field(r, "target") { Ok(Val::Ref(t)) if t != 0 => t, _ => 0 };
        let tgt_cls = if tgt != 0 { vm.class_of(tgt).map(String::from).unwrap_or_default() } else { String::new() };
        for c in [tcls.as_str(), tgt_cls.as_str()] {
            if c.contains("kotlinx/coroutines") || c.contains("HandlerThread") || c.contains("DefaultExecutor")
                || c.contains("CoroutineScheduler") || c.contains("Timer") || c.contains("RenderThread")
                || c.contains("Finalizer") || c.contains("ReferenceQueue") {
                endless = true;
            }
        }
        if endless {
            if !vm.daemon_threads.contains(&r) { vm.daemon_threads.push(r); }
            return Ok(Val::Int(0));
        }
    }
    let prev = vm.current_thread;
    vm.current_thread = Some(r);
    // Single-threaded VM: a Thread that runs an endless loop (e.g.
    // a SurfaceView render thread cycling lockCanvas/unlockCanvasAndPost) must
    // not block the main loop forever. Run it with a bounded step budget and
    // abandon the thread when it is exhausted.
    let prev_deadline = vm.thread_step_deadline;
    let prev_sleeps = vm.thread_sleep_count;
    if prev_deadline == 0 {
        let budget: u64 = if daemon { 600_000 } else { 5_000_000 };
        vm.thread_step_deadline = vm.steps.saturating_add(budget);
        vm.thread_sleep_count = 0;
    }
    let res = vm.invoke_virtual(r, "run()V", &[]);
    vm.thread_step_deadline = prev_deadline;
    vm.thread_sleep_count = prev_sleeps;
    if let Err(VmError::Fatal(ref msg)) = res {
        if !msg.contains("inline thread budget exceeded") {
            vm.current_thread = prev;
            return Ok(Val::Int(0));
        }
    } else if let Err(_) = res {
        vm.current_thread = prev;
        return Ok(Val::Int(0));
    }
    vm.current_thread = prev;
    Ok(Val::Int(0))
}
fn native_thread_run(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Default Thread.run(): execute the Runnable target, if any. Subclasses
    // (e.g. kotlinx.coroutines Worker) override run() and are dispatched by
    // invoke_virtual from native_thread_start.
    let r = args[0].as_ref();
    let target = match vm.get_instance_field(r, "target")? { Val::Ref(t) => t, _ => 0 };
    if target != 0 {
        let _ = vm.invoke_virtual(target, "run()V", &[]);
    }
    Ok(Val::Int(0))
}
fn native_thread_current(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    if let Some(t) = vm.current_thread {
        return Ok(Val::Ref(t));
    }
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
fn native_wr_init_queue(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "referent", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(args[0].as_ref(), "queue", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_wr_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "referent", Val::Ref(0))?; Ok(Val::Int(0))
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
fn boxed_value_of(vm: &Vm, r: u32) -> Option<i64> {
    if r == 0 { return None; }
    let o = vm.obj(r).ok()?;
    if o.class.starts_with("Ljava/lang/Integer;") || o.class.starts_with("Ljava/lang/Long;") || o.class.starts_with("Ljava/lang/Short;") || o.class.starts_with("Ljava/lang/Byte;") || o.class.starts_with("Ljava/lang/Character;") {
        return vm.get_instance_field(r, "value").ok().map(|v| v.as_long());
    }
    None
}
fn val_key_eq(vm: &mut Vm, a: Val, b: Val) -> bool {
    let (ar, br) = (a.as_ref(), b.as_ref());
    if ar == br {
        // distinct raw Ints/Longs stored in an untyped slot: compare values
        return match (a, b) { (Val::Int(x), Val::Int(y)) => x == y, (Val::Long(x), Val::Long(y)) => x == y, _ => true };
    }
    // raw primitive key vs boxed key (e.g. View.setTag(int, Object) keys)
    match (a, b) {
        (Val::Int(x), _) => { if let Some(y) = boxed_value_of(vm, br) { return x as i64 == y; } return false; }
        (_, Val::Int(y)) => { if let Some(x) = boxed_value_of(vm, ar) { return x == y as i64; } return false; }
        (Val::Long(x), _) => { if let Some(y) = boxed_value_of(vm, br) { return x == y; } return false; }
        (_, Val::Long(y)) => { if let Some(x) = boxed_value_of(vm, ar) { return x == y; } return false; }
        _ => {}
    }
    if ar == 0 || br == 0 { return false; }
    if let (Some(x), Some(y)) = (vm.str_of(ar).map(String::from), vm.str_of(br).map(String::from)) { return x == y; }
    // boxed primitives (Integer/Long/Boolean/Character/Short/Byte): compare `value` field
    let ac = vm.obj(ar).ok().map(|o| o.class.clone()).unwrap_or_default();
    let bc = vm.obj(br).ok().map(|o| o.class.clone()).unwrap_or_default();
    // java.lang.Class values are compared by the class descriptor they denote.
    if ac == "Ljava/lang/Class;" && bc == "Ljava/lang/Class;" {
        return vm.class_obj_desc(ar) == vm.class_obj_desc(br);
    }
    if ac == bc && (ac.starts_with("Ljava/lang/Integer;") || ac.starts_with("Ljava/lang/Long;") || ac.starts_with("Ljava/lang/Boolean;") || ac.starts_with("Ljava/lang/Character;") || ac.starts_with("Ljava/lang/Short;") || ac.starts_with("Ljava/lang/Byte;")) {
        let av = vm.get_instance_field(ar, "value").ok().map(|v| v.as_long());
        let bv = vm.get_instance_field(br, "value").ok().map(|v| v.as_long());
        return av.is_some() && av == bv;
    }
    // Kotlin reflection KClass wrappers (kotlin.reflect.jvm.internal.KClassImpl and
    // its r8-renamed forms): compare the underlying Class held in `jClass`.
    // Structural check avoids invoking user equals on every hash-map probe.
    if let (Ok(Val::Ref(ca)), Ok(Val::Ref(cb))) = (vm.get_instance_field(ar, "jClass"), vm.get_instance_field(br, "jClass")) {
        if ca != 0 && cb != 0 { return vm.class_obj_desc(ca) == vm.class_obj_desc(cb); }
    }
    false
}
fn map_find(vm: &mut Vm, r: u32, k: Val) -> Option<usize> {
    let (keys, _vals, size) = map_arrays(vm, r);
    let n = match vm.obj(keys) {
        Ok(o) => match &o.data { ObjData::Array(a) => size.min(a.len() as i32).max(0) as usize, _ => 0 },
        Err(_) => 0,
    };
    for i in 0..n {
        let kv = match vm.obj(keys) { Ok(o) => match &o.data { ObjData::Array(a) => a[i], _ => Val::Ref(0) }, Err(_) => Val::Ref(0) };
        if val_key_eq(vm, kv, k) { return Some(i); }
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
fn native_map_init_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_map_init(vm, args)?;
    let src = args.get(1).copied().unwrap_or(Val::Ref(0));
    if src.as_ref() != 0 { let _ = vm.invoke_virtual(args[0].as_ref(), "putAll(Ljava/util/Map;)V", &[src]); }
    Ok(Val::Int(0))
}
fn native_map_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(map_size(vm, args[0].as_ref()))) }
fn native_map_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if map_size(vm, args[0].as_ref()) == 0 { 1 } else { 0 })) }
fn map_key_cmp(vm: &mut Vm, map: u32, a: Val, b: Val) -> i32 {
    let ar = a.as_ref(); let br = b.as_ref();
    if ar == br { return match (a, b) { (Val::Int(x), Val::Int(y)) => if x < y { -1 } else if x > y { 1 } else { 0 }, (Val::Long(x), Val::Long(y)) => if x < y { -1 } else if x > y { 1 } else { 0 }, _ => 0 }; }
    let cmp = match vm.get_instance_field(map, "comparator") { Ok(Val::Ref(c)) => c, _ => 0 };
    if cmp != 0 {
        if let Ok(v) = vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[a, b]) { return v.as_int(); }
    }
    if ar == 0 { return -1; }
    if br == 0 { return 1; }
    if let (Some(x), Some(y)) = (vm.str_of(ar).map(String::from), vm.str_of(br).map(String::from)) { return match x.cmp(&y) { core::cmp::Ordering::Less => -1, core::cmp::Ordering::Equal => 0, core::cmp::Ordering::Greater => 1 }; }
    let (an, bn) = match (boxed_value_of(vm, ar), boxed_value_of(vm, br)) { (Some(x), Some(y)) => (x, y), _ => {
        let av = vm.invoke_virtual(ar, "compareTo(Ljava/lang/Object;)I", &[b]).map(|v| v.as_int()).unwrap_or(0);
        return av;
    } };
    if an < bn { -1 } else if an > bn { 1 } else { 0 }
}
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
    let is_tree = vm.class_of(r).map(|c| c.contains("TreeMap")).unwrap_or(false);
    let mut pos = size as usize;
    if is_tree {
        for i in 0..size as usize {
            let ki = match vm.obj(keys)?.data { ObjData::Array(ref a) => a[i], _ => Val::Ref(0) };
            let c = map_key_cmp(vm, r, k, ki);
            if c < 0 { pos = i; break; }
        }
    }
    // shift entries [pos..size) right by one
    for i in (pos..size as usize).rev() {
        let (ok, ov) = {
            let ko = match vm.obj(keys)?.data { ObjData::Array(ref a) => a[i], _ => Val::Ref(0) };
            let vo = match vm.obj(vals)?.data { ObjData::Array(ref a) => a[i], _ => Val::Ref(0) };
            (ko, vo)
        };
        if let ObjData::Array(ref mut a) = vm.obj_mut(keys)?.data { a[i + 1] = ok; }
        if let ObjData::Array(ref mut a) = vm.obj_mut(vals)?.data { a[i + 1] = ov; }
    }
    if let ObjData::Array(ref mut a) = vm.obj_mut(keys)?.data { a[pos] = k; }
    if let ObjData::Array(ref mut a) = vm.obj_mut(vals)?.data { a[pos] = v; }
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
    let set = vm.alloc_obj("Ljava/util/HashSet;")?;
    vm.set_instance_field(set, "backing", Val::Ref(r))?;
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
    if let Ok(Val::Ref(b)) = vm.get_instance_field(r, "backing") { if b != 0 { return Ok(b); } }
    match vm.get_instance_field(r, "map")? { Val::Ref(m) => Ok(m), _ => Ok(0) }
}
fn set_backing(vm: &Vm, r: u32) -> u32 {
    if let Ok(Val::Ref(b)) = vm.get_instance_field(r, "backing") { if b != 0 { return b; } }
    0
}
pub fn native_set_init_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_set_init(vm, args) }
fn native_set_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    vm.invoke_virtual(m, "<init>()V", &[])?;
    vm.set_instance_field(r, "map", Val::Ref(m))?;
    // Only the (Collection) constructor has an object argument; (I) is a
    // capacity hint whose Val::Int must not be treated as a reference.
    if let Some(c @ Val::Ref(cr)) = args.get(1) {
        if *cr != 0 && vm.class_of(*cr).map(|k| k != "Ljava/lang/Object;").unwrap_or(false) {
            let _ = vm.invoke_virtual(r, "addAll(Ljava/util/Collection;)Z", &[*c]);
        }
    }
    Ok(Val::Int(0))
}
fn native_set_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    vm.set_instance_field(m, "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_set_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = set_map(vm, args[0].as_ref())?;
    let (keys, _, size) = map_arrays(vm, m);
    let out = vm.alloc_array("[Ljava/lang/Object;", size.max(0) as usize, Val::Ref(0))?;
    let vals: Vec<Val> = if keys != 0 { match vm.obj(keys)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    for i in 0..(size as usize).min(vals.len()) { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = vals[i]; } }
    Ok(Val::Ref(out))
}
fn native_set_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = set_map(vm, r)?;
    let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    if map_find(vm, m, k).is_some() { return Ok(Val::Int(0)); }
    let view = set_backing(vm, r) != 0;
    let val = if view { k } else { Val::Ref(r) };
    vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, val])?;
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
    let (keys, _, size) = map_arrays(vm, m);
    let it = vm.alloc_obj("Ljava/util/HashMap$KeyIterator;")?;
    vm.set_instance_field(it, "keys", Val::Ref(keys))?;
    vm.set_instance_field(it, "size", Val::Int(size))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    vm.set_instance_field(it, "backing", Val::Ref(m))?;
    Ok(Val::Ref(it))
}

// ---- Arrays extras ----
fn native_arrays_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args[1].as_ref();
    if a == b { return Ok(Val::Int(1)); }
    if a == 0 || b == 0 { return Ok(Val::Int(0)); }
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
fn arrays_deep_string(vm: &mut Vm, v: Val, depth: usize) -> Result<String, VmError> {
    let r = v.as_ref();
    if r == 0 { return Ok(String::from("null")); }
    let arr_vals: Option<Vec<Val>> = match vm.obj(r) {
        Ok(o) => match &o.data { ObjData::Array(a) => Some(a.clone()), _ => None },
        Err(_) => None,
    };
    if let Some(vals) = arr_vals {
        let is_prim = vm.obj(r).ok().map(|o| o.class.starts_with('[') && !o.class.starts_with("[L") && !o.class.starts_with("[[")).unwrap_or(false);
        if is_prim {
            let mut out = String::from("[");
            for (i, x) in vals.iter().enumerate() {
                if i > 0 { out.push_str(", "); }
                match x { Val::Int(n) => out.push_str(&alloc::format!("{}", n)), Val::Long(n) => out.push_str(&alloc::format!("{}", n)), Val::Float(n) => out.push_str(&alloc::format!("{}", n)), Val::Double(n) => out.push_str(&alloc::format!("{}", n)), _ => out.push_str("null") }
            }
            out.push(']');
            return Ok(out);
        }
        if depth > 32 { return Ok(String::from("[...]")); }
        let mut out = String::from("[");
        for (i, x) in vals.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            out.push_str(&arrays_deep_string(vm, *x, depth + 1)?);
        }
        out.push(']');
        return Ok(out);
    }
    if let Some(s) = vm.str_of(r).map(String::from) { return Ok(s); }
    let t = vm.invoke_virtual(r, "toString()Ljava/lang/String;", &[])?;
    Ok(vm.str_of(t.as_ref()).map(String::from).unwrap_or_default())
}
fn native_arrays_deep_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = arrays_deep_string(vm, args[0], 0)?;
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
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
fn native_atomic_int_get_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = atomic_get(vm, args[0].as_ref());
    vm.set_instance_field(args[0].as_ref(), "value", Val::Int(cur.wrapping_sub(1)))?;
    Ok(Val::Int(cur))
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
fn native_atomic_ref_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = vm.get_instance_field(args[0].as_ref(), "value").unwrap_or(Val::Ref(0));
    let s = if let Val::Ref(r) = v {
        if r != 0 { vm.str_of(r).map(String::from).unwrap_or_else(|| format!("@{}", r)) } else { String::from("null") }
    } else { String::from("") };
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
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
fn native_atomic_long_get_dec(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let cur = atomic_long_get(vm, args[0].as_ref());
    vm.set_instance_field(args[0].as_ref(), "value", Val::Long(cur.wrapping_sub(1)))?;
    Ok(Val::Long(cur))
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
fn ju_str_arg(vm: &Vm, args: &[Val], i: usize) -> String {
    vm.str_of(args.get(i).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default()
}
// ---- java.util.Base64 (Encoder/Decoder) ----
const B64_STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const B64_URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64_encode_bytes(data: &[u8], url_safe: bool, padding: bool) -> String {
    let table = if url_safe { B64_URL } else { B64_STD };
    let mut out = String::new();
    let mut i = 0usize;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };
        out.push(table[(b0 >> 2) as usize] as char);
        out.push(table[(((b0 & 3) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < data.len() { out.push(table[(((b1 & 0xf) << 2) | (b2 >> 6)) as usize] as char); }
        else if padding { out.push('='); }
        if i + 2 < data.len() { out.push(table[(b2 & 0x3f) as usize] as char); }
        else if padding { out.push('='); }
        i += 3;
    }
    out
}
fn b64_decode_str(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a') as u32 + 26,
            b'0'..=b'9' => (c - b'0') as u32 + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    out
}
fn b64_encoder_make(vm: &mut Vm, url: bool, pad: bool) -> Result<u32, VmError> {
    let o = vm.alloc_obj("Ljava/util/Base64$Encoder;")?;
    vm.set_instance_field(o, "url", Val::Int(if url { 1 } else { 0 }))?;
    vm.set_instance_field(o, "pad", Val::Int(if pad { 1 } else { 0 }))?;
    Ok(o)
}
fn b64_write_bytes(vm: &mut Vm, arr: u32, out: &mut String, url: bool, pad: bool) {
    let data: Vec<u8> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() }, Err(_) => Vec::new() };
    out.push_str(&b64_encode_bytes(&data, url, pad));
}
fn b64_encoder_val(vm: &Vm, r: u32) -> (bool, bool) {
    let url = matches!(vm.get_instance_field(r, "url"), Ok(Val::Int(1)));
    let pad = !matches!(vm.get_instance_field(r, "pad"), Ok(Val::Int(0)));
    (url, pad)
}
fn native_b64_encoder(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { let o = b64_encoder_make(vm, false, true)?; Ok(Val::Ref(o)) }
fn native_b64_url_encoder(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { let o = b64_encoder_make(vm, true, true)?; Ok(Val::Ref(o)) }
fn native_b64_mime_encoder(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { let o = b64_encoder_make(vm, false, true)?; Ok(Val::Ref(o)) }
fn b64_toggle(vm: &mut Vm, args: &[Val], field: &str, v: bool) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = vm.alloc_obj("Ljava/util/Base64$Encoder;")?;
    let url = matches!(vm.get_instance_field(r, "url"), Ok(Val::Int(1)));
    let pad = matches!(vm.get_instance_field(r, "pad"), Ok(Val::Int(1)));
    vm.set_instance_field(n, "url", Val::Int(if url { 1 } else { 0 }))?;
    vm.set_instance_field(n, "pad", Val::Int(if field == "pad" { if v { 1 } else { 0 } } else if pad { 1 } else { 0 }))?;
    if field == "url" { vm.set_instance_field(n, "url", Val::Int(if v { 1 } else { 0 }))?; }
    Ok(Val::Ref(n))
}
fn native_b64_enc_padding(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { b64_toggle(vm, args, "pad", true) }
fn native_b64_enc_no_padding(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { b64_toggle(vm, args, "pad", false) }
fn native_b64_enc_url(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { b64_toggle(vm, args, "url", true) }
fn native_b64_encode_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (url, pad) = b64_encoder_val(vm, args[0].as_ref());
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut out = String::new();
    b64_write_bytes(vm, arr, &mut out, url, pad);
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_b64_encode_to_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (url, pad) = b64_encoder_val(vm, args[0].as_ref());
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut out = String::new();
    b64_write_bytes(vm, arr, &mut out, url, pad);
    let bytes = out.into_bytes();
    let a = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(a)?.data { for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); } }
    Ok(Val::Ref(a))
}
fn native_b64_encode_into(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (url, pad) = b64_encoder_val(vm, args[0].as_ref());
    let src = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut out = String::new();
    b64_write_bytes(vm, src, &mut out, url, pad);
    let dst = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if dst != 0 {
        if let ObjData::Array(ref mut v) = vm.obj_mut(dst)?.data {
            for (i, b) in out.bytes().enumerate() { if i < v.len() { v[i] = Val::Int(b as i32); } }
        }
    }
    Ok(Val::Int(out.len() as i32))
}
fn native_b64_encode_to_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (url, pad) = b64_encoder_val(vm, args[0].as_ref());
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut out = String::new();
    b64_write_bytes(vm, arr, &mut out, url, pad);
    let sr = vm.alloc_string(&out);
    let stream = vm.alloc_obj("Ljava/io/ByteArrayOutputStream;")?;
    vm.invoke_virtual(stream, "<init>()V", &[])?;
    vm.invoke_virtual(stream, "write([B)V", &[Val::Ref(sr)])?;
    Ok(Val::Ref(stream))
}
fn native_b64_decoder(vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/Base64$Decoder;")?; Ok(Val::Ref(o))
}
fn native_b64_decode_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ju_str_arg(vm, args, 1);
    let bytes = b64_decode_str(&s);
    let a = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(a)?.data { for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); } }
    Ok(Val::Ref(a))
}
fn native_b64_decode_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let s: String = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| (v.as_int() as u8) as char).collect(), _ => String::new() }, Err(_) => String::new() };
    let bytes = b64_decode_str(&s);
    let a = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut v) = vm.obj_mut(a)?.data { for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); } }
    Ok(Val::Ref(a))
}
fn native_md_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let alg = ju_str_arg(vm, args, 1);
    let s = vm.alloc_string(&alg);
    vm.set_instance_field(r, "algorithm", Val::Ref(s))?;
    Ok(Val::Int(0))
}
fn native_md_get_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let alg = ju_str_arg(vm, args, 0);
    let o = vm.alloc_obj("Ljava/security/MessageDigest;")?;
    let s = vm.alloc_string(&alg);
    vm.set_instance_field(o, "algorithm", Val::Ref(s))?;
    Ok(Val::Ref(o))
}

pub fn register_map_helpers(vm: &mut Vm) {
    // java.util.Base64
    vm.reg_class("Ljava/util/Base64;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/util/Base64;", "getEncoder", "()Ljava/util/Base64$Encoder;", ACC_PUBLIC | ACC_STATIC, native_b64_encoder);
    vm.reg_method("Ljava/util/Base64;", "getUrlEncoder", "()Ljava/util/Base64$Encoder;", ACC_PUBLIC | ACC_STATIC, native_b64_url_encoder);
    vm.reg_method("Ljava/util/Base64;", "getMimeEncoder", "()Ljava/util/Base64$Encoder;", ACC_PUBLIC | ACC_STATIC, native_b64_mime_encoder);
    vm.reg_method("Ljava/util/Base64;", "getMimeEncoder", "(I[B)Ljava/util/Base64$Encoder;", ACC_PUBLIC | ACC_STATIC, native_b64_mime_encoder);
    vm.reg_method("Ljava/util/Base64;", "getDecoder", "()Ljava/util/Base64$Decoder;", ACC_PUBLIC | ACC_STATIC, native_b64_decoder);
    vm.reg_method("Ljava/util/Base64;", "getUrlDecoder", "()Ljava/util/Base64$Decoder;", ACC_PUBLIC | ACC_STATIC, native_b64_decoder);
    vm.reg_method("Ljava/util/Base64;", "getMimeDecoder", "()Ljava/util/Base64$Decoder;", ACC_PUBLIC | ACC_STATIC, native_b64_decoder);
    vm.reg_class("Ljava/util/Base64$Encoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Base64$Encoder;", "url", "I");
    vm.reg_inst_field("Ljava/util/Base64$Encoder;", "pad", "I");
    vm.reg_method("Ljava/util/Base64$Encoder;", "encodeToString", "([B)Ljava/lang/String;", ACC_PUBLIC, native_b64_encode_to_string);
    vm.reg_method("Ljava/util/Base64$Encoder;", "encode", "([B)[B", ACC_PUBLIC, native_b64_encode_to_bytes);
    vm.reg_method("Ljava/util/Base64$Encoder;", "encode", "([B[B)I", ACC_PUBLIC, native_b64_encode_into);
    vm.reg_method("Ljava/util/Base64$Encoder;", "encode", "([B)Ljava/nio/ByteBuffer;", ACC_PUBLIC, native_b64_encode_to_bytes);
    vm.reg_method("Ljava/util/Base64$Encoder;", "encodeToString", "([B)Ljava/lang/String;", ACC_PUBLIC, native_b64_encode_to_string);
    vm.reg_method("Ljava/util/Base64$Encoder;", "withoutPadding", "()Ljava/util/Base64$Encoder;", ACC_PUBLIC, native_b64_enc_no_padding);
    vm.reg_method("Ljava/util/Base64$Encoder;", "withPadding", "()Ljava/util/Base64$Encoder;", ACC_PUBLIC, native_b64_enc_padding);
    vm.reg_method("Ljava/util/Base64$Encoder;", "encode", "([B)[B", ACC_PUBLIC, native_b64_encode_to_bytes);
    vm.reg_class("Ljava/util/Base64$Decoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/Base64$Decoder;", "url", "I");
    vm.reg_method("Ljava/util/Base64$Decoder;", "decode", "(Ljava/lang/String;)[B", ACC_PUBLIC, native_b64_decode_str);
    vm.reg_method("Ljava/util/Base64$Decoder;", "decode", "([B)[B", ACC_PUBLIC, native_b64_decode_bytes);
    vm.reg_method("Ljava/security/MessageDigest;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, native_md_init);
    vm.reg_inst_field("Ljava/security/MessageDigest;", "algorithm", "Ljava/lang/String;");
    vm.reg_method("Ljava/security/MessageDigest;", "getInstance", "(Ljava/lang/String;)Ljava/security/MessageDigest;", ACC_PUBLIC | ACC_STATIC, native_md_get_instance);
    vm.reg_method("Ljava/security/MessageDigest;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/MessageDigest;", ACC_PUBLIC | ACC_STATIC, native_md_get_instance);
    vm.reg_method("Ljava/security/MessageDigest;", "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/MessageDigest;", ACC_PUBLIC | ACC_STATIC, native_md_get_instance);
    vm.reg_method("Ljava/security/MessageDigest;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "algorithm"));

    vm.reg_class("Ljava/util/HashMap$Entry;", Some("Ljava/lang/Object;"), &["Ljava/util/Map$Entry;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap$Entry;", "key", "Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap$Entry;", "value", "Ljava/lang/Object;");
    vm.reg_method("Ljava/util/HashMap$Entry;", "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_entry_init);
    vm.reg_method("Ljava/util/HashMap$Entry;", "getKey", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_key);
    vm.reg_method("Ljava/util/HashMap$Entry;", "getValue", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_value);
    vm.reg_method("Ljava/util/HashMap$Entry;", "setValue", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_entry_set_value);
    vm.reg_method("Ljava/util/HashMap$Entry;", "hashCode", "()I", ACC_PUBLIC, native_entry_hash);
    vm.reg_method("Ljava/util/HashMap$Entry;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_entry_to_string);

    for cls in ["Ljava/util/AbstractMap$SimpleEntry;", "Ljava/util/AbstractMap$SimpleImmutableEntry;"] {
        vm.reg_class(cls, Some("Ljava/lang/Object;"), &["Ljava/util/Map$Entry;", "Ljava/io/Serializable;"], ACC_PUBLIC);
        vm.reg_inst_field(cls, "key", "Ljava/lang/Object;");
        vm.reg_inst_field(cls, "value", "Ljava/lang/Object;");
        vm.reg_method(cls, "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V", ACC_PUBLIC, native_entry_init);
        vm.reg_method(cls, "<init>", "(Ljava/util/Map$Entry;)V", ACC_PUBLIC, native_entry_init_entry);
        vm.reg_method(cls, "getKey", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_key);
        vm.reg_method(cls, "getValue", "()Ljava/lang/Object;", ACC_PUBLIC, native_entry_get_value);
        vm.reg_method(cls, "setValue", "(Ljava/lang/Object;)Ljava/lang/Object;", ACC_PUBLIC, native_entry_set_value);
        vm.reg_method(cls, "hashCode", "()I", ACC_PUBLIC, native_entry_hash);
        vm.reg_method(cls, "toString", "()Ljava/lang/String;", ACC_PUBLIC, native_entry_to_string);
        vm.reg_method(cls, "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_entry_equals);
    }
    vm.reg_method("Ljava/util/HashMap$Entry;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, native_entry_equals);

    vm.reg_class("Ljava/util/HashMap$KeyIterator;", Some("Ljava/lang/Object;"), &["Ljava/util/Iterator;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "keys", "[Ljava/lang/Object;");
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "size", "I");
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "index", "I");
    vm.reg_inst_field("Ljava/util/HashMap$KeyIterator;", "backing", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/util/HashMap$KeyIterator;", "hasNext", "()Z", ACC_PUBLIC, native_keyit_has_next);
    vm.reg_method("Ljava/util/HashMap$KeyIterator;", "next", "()Ljava/lang/Object;", ACC_PUBLIC, native_keyit_next);
    vm.reg_method("Ljava/util/HashMap$KeyIterator;", "remove", "()V", ACC_PUBLIC, native_keyit_remove);
}

fn native_entry_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "key", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "value", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_entry_init_entry(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let src = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let k = if src != 0 { vm.invoke_virtual(src, "getKey()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0)) } else { Val::Ref(0) };
    let v = if src != 0 { vm.invoke_virtual(src, "getValue()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0)) } else { Val::Ref(0) };
    vm.set_instance_field(r, "key", k)?;
    vm.set_instance_field(r, "value", v)?;
    Ok(Val::Int(0))
}
fn native_entry_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref();
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if b == 0 { return Ok(Val::Int(0)); }
    let cls = vm.class_of(b).map(String::from).unwrap_or_default();
    if !vm.is_instance_of(&cls, "Ljava/util/Map$Entry;") { return Ok(Val::Int(0)); }
    let ka = vm.get_instance_field(a, "key").unwrap_or(Val::Ref(0));
    let va = vm.get_instance_field(a, "value").unwrap_or(Val::Ref(0));
    let kb = vm.invoke_virtual(b, "getKey()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0));
    let vb = vm.invoke_virtual(b, "getValue()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0));
    let eq = |x: Val, y: Val| -> bool {
        if x.as_ref() == y.as_ref() { return true; }
        let sx = vm.str_of(x.as_ref()).map(String::from);
        let sy = vm.str_of(y.as_ref()).map(String::from);
        if let (Some(p), Some(q)) = (sx, sy) { return p == q; }
        false
    };
    Ok(Val::Int(if eq(ka, kb) && eq(va, vb) { 1 } else { 0 }))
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
fn native_keyit_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match vm.get_instance_field(r, "index")? { Val::Int(v) => v, _ => 0 };
    let keys = match vm.get_instance_field(r, "keys")? { Val::Ref(k) => k, _ => 0 };
    let backing = match vm.get_instance_field(r, "backing")? { Val::Ref(k) => k, _ => 0 };
    if idx <= 0 || keys == 0 { return Err(vm.make_exception("Ljava/lang/IllegalStateException;", "iterator remove before next")); }
    let key = if let ObjData::Array(ref a) = vm.obj(keys)?.data { a.get((idx - 1) as usize).copied().unwrap_or(Val::Ref(0)) } else { Val::Ref(0) };
    if backing != 0 {
        // Remove from the backing map (keys array shifts left; iterator index
        // steps back so the next element is visited).
        let _ = native_map_remove(vm, &[Val::Ref(backing), key]);
        vm.set_instance_field(r, "index", Val::Int(idx - 1))?;
    }
    Ok(Val::Int(0))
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


// Public wrappers so java.rs can register concurrent map subclasses.
pub fn native_map_init_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_init(vm, a) }
pub fn native_map_init_map_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_init_map(vm, a) }
pub fn native_map_size_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_size(vm, a) }
pub fn native_map_is_empty_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_is_empty(vm, a) }
pub fn native_map_put_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_put(vm, a) }
pub fn native_map_put_if_absent_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let r = a[0].as_ref();
    let k = a.get(1).copied().unwrap_or(Val::Int(0));
    if map_find(vm, r, k).is_some() { return native_map_get(vm, a); }
    native_map_put(vm, a)
}
pub fn native_map_get_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_get(vm, a) }
/// Unboxed `HashMap.get(Integer.valueOf(key))` for hot framework lookups.
pub fn map_get_int_key(vm: &mut Vm, map: u32, key: i32) -> Option<Val> {
    let (keys, vals, size) = map_arrays(vm, map);
    if keys == 0 { return None; }
    let n = match vm.obj(keys) {
        Ok(o) => match &o.data { ObjData::Array(a) => size.min(a.len() as i32).max(0) as usize, _ => 0 },
        Err(_) => 0,
    };
    for i in 0..n {
        let kv = match vm.obj(keys) { Ok(o) => match &o.data { ObjData::Array(a) => a[i], _ => Val::Ref(0) }, Err(_) => Val::Ref(0) };
        let matched = match kv {
            Val::Int(x) => x == key,
            Val::Ref(r) => {
                if r == 0 { false } else {
                    match vm.obj(r) {
                        Ok(o) if o.class.starts_with("Ljava/lang/Integer;") || o.class.starts_with("Ljava/lang/Short;") || o.class.starts_with("Ljava/lang/Byte;") => vm.get_instance_field(r, "value").map(|v| v.as_int() == key).unwrap_or(false),
                        _ => false,
                    }
                }
            }
            _ => false,
        };
        if matched {
            return match vm.obj(vals) { Ok(o) => match &o.data { ObjData::Array(a) => a.get(i).copied(), _ => None }, Err(_) => None };
        }
    }
    None
}
pub fn native_map_contains_key_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_contains_key(vm, a) }
pub fn native_map_remove_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_remove(vm, a) }
pub fn native_map_clear_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_clear(vm, a) }
pub fn native_map_key_set_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_key_set(vm, a) }
pub fn native_map_values_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_values(vm, a) }
pub fn native_map_entry_set_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_entry_set(vm, a) }
pub fn native_map_put_all_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_put_all(vm, a) }
pub fn native_map_get_default_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_get_default(vm, a) }
pub fn native_map_contains_value_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_map_contains_value(vm, a) }
fn treemap_entry(vm: &mut Vm, k: Val, v: Val) -> Result<Val, VmError> {
    let e = vm.alloc_obj("Ljava/util/HashMap$Entry;")?;
    vm.set_instance_field(e, "key", k)?;
    vm.set_instance_field(e, "value", v)?;
    Ok(Val::Ref(e))
}
// TreeMap is HashMap-backed (insertion order); ceilingEntry returns the first
// entry whose key is >= the given key (or the first entry), which is enough
// for F-Droid's "next scheduled update" queries over timestamp keys.
pub fn native_treemap_ceiling_entry_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let want = args.get(1).copied().unwrap_or(Val::Ref(0));
    let (keys, vals, size) = map_arrays(vm, r);
    let mut best: Option<(Val, Val, i32)> = None;
    for i in 0..size as usize {
        let k = if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[i] } else { Val::Ref(0) };
        let v = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i] } else { Val::Ref(0) };
        let cmp = if want.as_ref() != 0 {
            vm.invoke_virtual(k.as_ref(), "compareTo(Ljava/lang/Object;)I", &[want]).map(|x| x.as_int()).unwrap_or(0)
        } else { 0 };
        if cmp >= 0 {
            let better = match &best {
                None => true,
                Some((bk, _, _)) => vm.invoke_virtual(k.as_ref(), "compareTo(Ljava/lang/Object;)I", &[*bk]).map(|x| x.as_int() < 0).unwrap_or(false),
            };
            if better { best = Some((k, v, cmp)); }
        }
    }
    match best {
        Some((k, v, _)) => treemap_entry(vm, k, v),
        None => Ok(Val::Ref(0)),
    }
}
pub fn native_treemap_first_key_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, _, size) = map_arrays(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "TreeMap empty")); }
    Ok(if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[0] } else { Val::Ref(0) })
}
pub fn native_treemap_last_key_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, _, size) = map_arrays(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "TreeMap empty")); }
    let i = (size - 1) as usize;
    Ok(if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[i] } else { Val::Ref(0) })
}
pub fn native_treemap_first_entry_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, vals, size) = map_arrays(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    let k = if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[0] } else { Val::Ref(0) };
    let v = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[0] } else { Val::Ref(0) };
    treemap_entry(vm, k, v)
}
pub fn native_treemap_last_entry_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, vals, size) = map_arrays(vm, r);
    if size <= 0 { return Ok(Val::Ref(0)); }
    let i = (size - 1) as usize;
    let k = if let ObjData::Array(ref a) = vm.obj(keys)?.data { a[i] } else { Val::Ref(0) };
    let v = if let ObjData::Array(ref a) = vm.obj(vals)?.data { a[i] } else { Val::Ref(0) };
    treemap_entry(vm, k, v)
}


fn native_minus_one(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }
fn native_dos_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(r, "out", out)?;
    let _ = vm.set_instance_field(r, "written", Val::Int(0));
    Ok(Val::Int(0))
}
fn dos_out(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "out") { Ok(Val::Ref(o)) => o, _ => 0 }
}
fn dos_write_byte_to(vm: &mut Vm, out: u32, b: i32) -> Result<(), VmError> {
    if out == 0 { return Ok(()); }
    let _ = vm.invoke_virtual(out, "write(I)V", &[Val::Int(b)])?;
    Ok(())
}
fn native_dos_write_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    dos_write_byte_to(vm, out, args.get(1).map(|v| v.as_int()).unwrap_or(0))?;
    Ok(Val::Int(0))
}
fn native_dos_write_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let arr = args.get(1).copied().unwrap_or(Val::Ref(0));
    if out != 0 { let _ = vm.invoke_virtual(out, "write([B)V", &[arr]); }
    Ok(Val::Int(0))
}
fn native_dos_write_bytes_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let arr = args.get(1).copied().unwrap_or(Val::Ref(0));
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    if out != 0 { let _ = vm.invoke_virtual(out, "write([BII)V", &[arr, Val::Int(off), Val::Int(len)]); }
    Ok(Val::Int(0))
}
fn native_dos_write_bool(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let b = if args.get(1).map(|v| v.as_int()).unwrap_or(0) != 0 { 1 } else { 0 };
    dos_write_byte_to(vm, out, b)?;
    Ok(Val::Int(0))
}
fn native_dos_write_short(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let v = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u16;
    dos_write_byte_to(vm, out, ((v >> 8) & 0xff) as i32)?;
    dos_write_byte_to(vm, out, (v & 0xff) as i32)?;
    Ok(Val::Int(0))
}
fn native_dos_write_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let v = args.get(1).map(|v| v.as_int()).unwrap_or(0) as u32;
    for shift in [24, 16, 8, 0] { dos_write_byte_to(vm, out, ((v >> shift) & 0xff) as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_write_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let v = args.get(1).map(|v| v.as_long()).unwrap_or(0) as u64;
    for shift in [56u32, 48, 40, 32, 24, 16, 8, 0] { dos_write_byte_to(vm, out, ((v >> shift) & 0xff) as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_write_float(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let v = args.get(1).map(|v| v.as_float()).unwrap_or(0.0).to_bits();
    for shift in [24, 16, 8, 0] { dos_write_byte_to(vm, out, ((v >> shift) & 0xff) as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_write_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let v = args.get(1).map(|v| v.as_double()).unwrap_or(0.0).to_bits();
    for shift in [56u32, 48, 40, 32, 24, 16, 8, 0] { dos_write_byte_to(vm, out, ((v >> shift) & 0xff) as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_write_utf(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let bytes: Vec<u8> = s.as_bytes().to_vec();
    let n = bytes.len().min(65535);
    dos_write_byte_to(vm, out, ((n >> 8) & 0xff) as i32)?;
    dos_write_byte_to(vm, out, (n & 0xff) as i32)?;
    for b in &bytes[..n] { dos_write_byte_to(vm, out, *b as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_write_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    for c in s.chars() { let v = c as u32 as u16; dos_write_byte_to(vm, out, ((v >> 8) & 0xff) as i32)?; dos_write_byte_to(vm, out, (v & 0xff) as i32)?; }
    Ok(Val::Int(0))
}
fn native_dos_flush(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = dos_out(vm, r);
    if out != 0 { let _ = vm.invoke_virtual(out, "flush()V", &[]); }
    Ok(Val::Int(0))
}
fn native_dos_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(0))
}
fn native_bais_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let buf = args.get(1).copied().unwrap_or(Val::Ref(0));
    let len = match buf.as_ref() { 0 => 0, b => match vm.obj(b)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 } };
    let off = if args.len() > 3 { args.get(2).map(|v| v.as_int()).unwrap_or(0) } else { 0 };
    let count = if args.len() > 3 { args.get(3).map(|v| v.as_int()).unwrap_or(len - off) } else { len };
    vm.set_instance_field(r, "buf", buf)?;
    vm.set_instance_field(r, "pos", Val::Int(off))?;
    vm.set_instance_field(r, "count", Val::Int(off + count))?;
    vm.set_instance_field(r, "mark", Val::Int(off))?;
    Ok(Val::Int(0))
}
fn native_bais_mark(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    vm.set_instance_field(r, "mark", Val::Int(pos))?;
    Ok(Val::Int(0))
}
fn native_bais_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = match vm.get_instance_field(r, "mark") { Ok(Val::Int(v)) => v, _ => 0 };
    vm.set_instance_field(r, "pos", Val::Int(m))?;
    Ok(Val::Int(0))
}
fn native_bais_skip(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_long()).unwrap_or(0).max(0);
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    let count = match vm.get_instance_field(r, "count") { Ok(Val::Int(v)) => v, _ => 0 };
    let k = n.min((count - pos).max(0) as i64);
    vm.set_instance_field(r, "pos", Val::Int(pos + k as i32))?;
    Ok(Val::Long(k))
}
fn native_bais_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    let count = match vm.get_instance_field(r, "count") { Ok(Val::Int(v)) => v, _ => 0 };
    let buf = match vm.get_instance_field(r, "buf") { Ok(Val::Ref(b)) => b, _ => 0 };
    if pos >= count || buf == 0 { return Ok(Val::Int(-1)); }
    let b = match vm.obj(buf)?.data { ObjData::Array(ref a) => a.get(pos as usize).map(|v| v.as_int()).unwrap_or(-1), _ => -1 };
    vm.set_instance_field(r, "pos", Val::Int(pos + 1))?;
    Ok(Val::Int(b & 0xff))
}
fn native_bais_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    native_bais_read_arr1(vm, &[args[0], Val::Ref(arr), Val::Int(0), Val::Int(len)])
}
fn native_bais_read_arr1(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    // (byte[]) overload has only 2 args; (byte[], int, int) passes explicit offset/len.
    let has_range = args.len() >= 4;
    let off = if has_range { args.get(2).map(|v| v.as_int()).unwrap_or(0) } else { 0 };
    let len = if has_range { args.get(3).map(|v| v.as_int()).unwrap_or(0) } else {
        match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 }
    };
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    let count = match vm.get_instance_field(r, "count") { Ok(Val::Int(v)) => v, _ => 0 };
    let buf = match vm.get_instance_field(r, "buf") { Ok(Val::Ref(b)) => b, _ => 0 };
    if pos >= count || buf == 0 { return Ok(Val::Int(-1)); }
    let n = len.min(count - pos);
    let src: Vec<Val> = match vm.obj(buf)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() };
    for i in 0..n as usize {
        let v = src.get(pos as usize + i).copied().unwrap_or(Val::Int(0));
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { let idx = (off + i as i32) as usize; if idx < a.len() { a[idx] = Val::Int(v.as_int() & 0xff); } }
    }
    vm.set_instance_field(r, "pos", Val::Int(pos + n))?;
    Ok(Val::Int(n))
}
fn native_bais_available(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    let count = match vm.get_instance_field(r, "count") { Ok(Val::Int(v)) => v, _ => 0 };
    Ok(Val::Int((count - pos).max(0)))
}
fn dis_in(vm: &Vm, r: u32) -> u32 {
    match vm.get_instance_field(r, "in") { Ok(Val::Ref(o)) => o, _ => 0 }
}
fn native_dis_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "in", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_dis_read(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(-1)); }
    vm.invoke_virtual(inp, "read()I", &[])
}
fn native_fis_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(-1)); }
    vm.invoke_virtual(inp, "read([B)I", &[args.get(1).copied().unwrap_or(Val::Ref(0))])
}
fn native_fis_read_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(-1)); }
    vm.invoke_virtual(inp, "read([BII)I", &[
        args.get(1).copied().unwrap_or(Val::Ref(0)),
        Val::Int(args.get(2).map(|v| v.as_int()).unwrap_or(0)),
        Val::Int(args.get(3).map(|v| v.as_int()).unwrap_or(0)),
    ])
}
fn native_fis_available(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(vm.invoke_virtual(inp, "available()I", &[]).map(|v| v.as_int()).unwrap_or(0)))
}
fn native_fis_skip(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Long(0)); }
    let n = args.get(1).map(|v| v.as_long()).unwrap_or(0);
    vm.invoke_virtual(inp, "skip(J)J", &[Val::Long(n)])
}
fn native_fis_mark(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp != 0 { let _ = vm.invoke_virtual(inp, "mark(I)V", &[Val::Int(args.get(1).map(|v| v.as_int()).unwrap_or(0))]); }
    Ok(Val::Int(0))
}
fn native_fis_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp != 0 { let _ = vm.invoke_virtual(inp, "reset()V", &[]); }
    Ok(Val::Int(0))
}
fn native_fis_mark_supported(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(if vm.invoke_virtual(inp, "markSupported()Z", &[]).map(|v| v.as_int() != 0).unwrap_or(false) { 1 } else { 0 }))
}
fn native_dis_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let inp = dis_in(vm, r);
    if inp != 0 { let _ = vm.invoke_virtual(inp, "close()V", &[]); }
    Ok(Val::Int(0))
}
fn native_dis_read_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_dis_read(vm, args)?.as_int();
    if v < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    Ok(Val::Int((v & 0xff) as i8 as i32))
}
fn native_dis_read_bool(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(if native_dis_read(vm, args)?.as_int() != 0 { 1 } else { 0 }))
}
fn native_dis_read_short(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let hi = native_dis_read(vm, args)?.as_int();
    let lo = native_dis_read(vm, args)?.as_int();
    if hi < 0 || lo < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    Ok(Val::Int((((hi & 0xff) << 8) | (lo & 0xff)) as i16 as i32))
}
fn native_dis_read_ushort(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let hi = native_dis_read(vm, args)?.as_int();
    let lo = native_dis_read(vm, args)?.as_int();
    if hi < 0 || lo < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    Ok(Val::Int(((hi & 0xff) << 8) | (lo & 0xff)))
}
fn native_dis_read_ubyte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_dis_read(vm, args)?.as_int();
    if v < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    Ok(Val::Int(v & 0xff))
}
fn native_dis_read_fully_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let inp = dis_in(vm, r);
    if inp == 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    for i in 0..len {
        let b = vm.invoke_virtual(inp, "read()I", &[])?.as_int();
        if b < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { if off + i < a.len() { a[off + i] = Val::Int((b & 0xff) as i8 as i32); } }
    }
    Ok(Val::Int(0))
}
fn native_dis_read_fully(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    native_dis_read_fully_range(vm, &[args[0], Val::Ref(arr), Val::Int(0), Val::Int(len)])
}
fn native_dis_skip_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let inp = dis_in(vm, r);
    if inp == 0 { return Ok(Val::Int(0)); }
    let mut skipped = 0;
    for _ in 0..n {
        if vm.invoke_virtual(inp, "read()I", &[])?.as_int() < 0 { break; }
        skipped += 1;
    }
    Ok(Val::Int(skipped))
}
fn native_dis_read_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut v: u32 = 0;
    for _ in 0..4 { let b = native_dis_read(vm, args)?.as_int(); if b < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); } v = (v << 8) | ((b & 0xff) as u32); }
    Ok(Val::Int(v as i32))
}
fn native_dis_read_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut v: u64 = 0;
    for _ in 0..8 { let b = native_dis_read(vm, args)?.as_int(); if b < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); } v = (v << 8) | ((b & 0xff) as u64); }
    Ok(Val::Long(v as i64))
}
fn native_dis_read_float(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_dis_read_int(vm, args)?.as_int() as u32;
    Ok(Val::Float(f32::from_bits(v)))
}
fn native_dis_read_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_dis_read_long(vm, args)?.as_long() as u64;
    Ok(Val::Double(f64::from_bits(v)))
}
fn native_dis_read_utf(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b1 = native_dis_read(vm, args)?.as_int();
    let b2 = native_dis_read(vm, args)?.as_int();
    if b1 < 0 || b2 < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); }
    let n = ((b1 & 0xff) << 8) | (b2 & 0xff);
    let mut bytes: Vec<u8> = Vec::with_capacity(n as usize);
    for _ in 0..n { let b = native_dis_read(vm, args)?.as_int(); if b < 0 { return Err(vm.make_exception("Ljava/io/EOFException;", "eof")); } bytes.push((b & 0xff) as u8); }
    let s = String::from_utf8_lossy(&bytes).into_owned();
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}
fn native_logging_level_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let name = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    for f in ["OFF", "SEVERE", "WARNING", "INFO", "CONFIG", "FINE", "FINER", "FINEST", "ALL"] {
        if f.eq_ignore_ascii_case(&name) {
            if let Ok(v) = vm.get_static_field("Ljava/util/logging/Level;", f) { if v.as_ref() != 0 { return Ok(v); } }
        }
    }
    Ok(Val::Ref(0))
}
fn native_logging_level_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Int(v)) => v, _ => 0 }))
}
fn native_logging_level_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "name") { Ok(Val::Ref(s)) => Ok(Val::Ref(s)), _ => { let r = vm.alloc_string(""); Ok(Val::Ref(r)) } }
}
fn native_logging_record_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "level", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(r, "message", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_logging_record_get_level(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "level")
}
fn native_logging_record_get_message(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.get_instance_field(args[0].as_ref(), "message")
}
fn native_logging_record_set_level(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "level", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Int(0))
}
fn native_logger_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let name = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/logging/Logger;")?;
    let ns = vm.alloc_string(&name);
    vm.set_instance_field(r, "name", Val::Ref(ns))?;
    Ok(Val::Ref(r))
}
fn native_logger_get_level(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "level") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => {
        vm.get_static_field("Ljava/util/logging/Level;", "INFO")
    } }
}
fn native_logger_set_level(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(args[0].as_ref(), "level", v)?;
    Ok(Val::Int(0))
}
fn native_empty_handlers(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/util/logging/Handler;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_empty_throwables(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_array("[Ljava/lang/Throwable;", 0, Val::Ref(0))?; Ok(Val::Ref(r))
}
fn native_baos_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "size") { Ok(Val::Int(v)) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn native_baos_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "size", Val::Int(0))?;
    let arr = vm.alloc_array("[B", 64, Val::Int(0))?;
    vm.set_instance_field(r, "data", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn native_baos_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    let b = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if data == 0 { return Ok(Val::Int(0)); }
    let cap = match vm.obj(data)?.data { ObjData::Array(ref v) => v.len(), _ => 0 };
    if size as usize >= cap {
        let ncap = (cap * 2).max(64);
        let narr = vm.alloc_array("[B", ncap, Val::Int(0))?;
        for i in 0..cap {
            let v = match vm.obj(data)?.data { ObjData::Array(ref a) => a[i], _ => Val::Int(0) };
            if let ObjData::Array(ref mut a) = vm.obj_mut(narr)?.data { a[i] = v; }
        }
        vm.set_instance_field(r, "data", Val::Ref(narr))?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(narr)?.data { a[size as usize] = Val::Int(b); }
    } else {
        if let ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[size as usize] = Val::Int(b); }
    }
    vm.set_instance_field(r, "size", Val::Int(size + 1))?;
    Ok(Val::Int(0))
}
fn baos_ensure(vm: &mut Vm, r: u32, need: i32) -> Result<(), VmError> {
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    let cap = if data != 0 { match vm.obj(data)?.data { ObjData::Array(ref v) => v.len() as i32, _ => 0 } } else { 0 };
    if need <= cap && data != 0 { return Ok(()); }
    let mut ncap = (cap * 2).max(64);
    while ncap < need { ncap *= 2; }
    let narr = vm.alloc_array("[B", ncap as usize, Val::Int(0))?;
    if data != 0 {
        for i in 0..size.min(cap) {
            let v = match vm.obj(data)?.data { ObjData::Array(ref a) => a[i as usize], _ => Val::Int(0) };
            if let ObjData::Array(ref mut a) = vm.obj_mut(narr)?.data { a[i as usize] = v; }
        }
    }
    vm.set_instance_field(r, "data", Val::Ref(narr))?;
    Ok(())
}
fn native_baos_write_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
    if arr == 0 || len == 0 { return Ok(Val::Int(0)); }
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 };
    baos_ensure(vm, r, size + len as i32)?;
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    let src: Vec<Val> = match vm.obj(arr)?.data { ObjData::Array(ref v) => v.clone(), _ => Vec::new() };
    for i in 0..len {
        if off + i < src.len() {
            if let ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { let idx = (size as usize) + i; if idx < a.len() { a[idx] = src[off + i]; } }
        }
    }
    vm.set_instance_field(r, "size", Val::Int(size + len as i32))?;
    Ok(Val::Int(0))
}
fn native_baos_write_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = if arr != 0 { match vm.obj(arr)?.data { ObjData::Array(ref v) => v.len() as i32, _ => 0 } } else { 0 };
    native_baos_write_range(vm, &[args[0], args.get(1).copied().unwrap_or(Val::Ref(0)), Val::Int(0), Val::Int(len)])
}
fn native_baos_write_to(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if out == 0 { return Ok(Val::Int(0)); }
    let bytes = native_baos_to_bytes(vm, &[Val::Ref(r)])?;
    if let Val::Ref(b) = bytes {
        if b != 0 {
            let _ = vm.invoke_virtual(out, "write([B)V", &[Val::Ref(b)]);
        }
    }
    Ok(Val::Int(0))
}
fn native_baos_to_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 } as usize;
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    let out = vm.alloc_array("[B", size, Val::Int(0))?;
    if data != 0 {
        let vals: Vec<Val> = match vm.obj(data)?.data { ObjData::Array(ref v) => v.clone(), _ => Vec::new() };
        for i in 0..size.min(vals.len()) { if let ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = vals[i]; } }
    }
    Ok(Val::Ref(out))
}
fn native_baos_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let size = match vm.get_instance_field(r, "size") { Ok(Val::Int(v)) => v, _ => 0 } as usize;
    let data = match vm.get_instance_field(r, "data") { Ok(Val::Ref(a)) => a, _ => 0 };
    let bytes_vec: Vec<u8> = if data != 0 {
        match vm.obj(data)?.data { ObjData::Array(ref v) => v.iter().take(size).map(|x| x.as_int() as u8).collect(), _ => Vec::new() }
    } else { Vec::new() };
    let s = String::from_utf8_lossy(&bytes_vec).into_owned();
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn native_baos_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.set_instance_field(args[0].as_ref(), "size", Val::Int(0))?; Ok(Val::Int(0))
}
fn regex_flags_from_java(java_flags: i32) -> crate::regex::Flags {
    // Java Pattern flag bits
    crate::regex::Flags {
        case_insensitive: (java_flags & 0x02) != 0, // CASE_INSENSITIVE
        multiline: (java_flags & 0x08) != 0,        // MULTILINE
        dotall: (java_flags & 0x20) != 0,           // DOTALL
        find_longest: false,
    }
}
fn regex_compile(vm: &mut Vm, pat: &str, flags: i32) -> Result<crate::regex::Regex, VmError> {
    crate::regex::Regex::compile(pat, regex_flags_from_java(flags)).map_err(|e| vm.make_exception("Ljava/util/regex/PatternSyntaxException;", &e))
}
fn regex_pattern_of(vm: &Vm, r: u32) -> (String, i32) {
    let pat = match vm.get_instance_field(r, "pattern") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    (pat, flags)
}
fn regex_matcher_str(vm: &Vm, r: u32, name: &str) -> String {
    match vm.get_instance_field(r, name) { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn regex_store_groups(vm: &mut Vm, r: u32, m: &crate::regex::Match) -> Result<(), VmError> {
    let mut flat: Vec<i64> = Vec::new();
    for g in m.groups.iter() {
        match g { Some((a, b)) => { flat.push(*a as i64); flat.push(*b as i64); }, None => { flat.push(-1); flat.push(-1); } }
    }
    let arr = vm.alloc_array("[J", flat.len(), Val::Long(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, v) in flat.iter().enumerate() { a[i] = Val::Long(*v); }
    }
    vm.set_instance_field(r, "groups", Val::Ref(arr))?;
    vm.set_instance_field(r, "matched", Val::Int(1))?;
    Ok(())
}
fn regex_clear_match(vm: &mut Vm, r: u32) -> Result<(), VmError> {
    vm.set_instance_field(r, "matched", Val::Int(0))?;
    let arr = vm.alloc_array("[J", 0, Val::Long(0))?;
    vm.set_instance_field(r, "groups", Val::Ref(arr))?;
    Ok(())
}
fn regex_group_span(vm: &Vm, r: u32, idx: i32) -> Option<(usize, usize)> {
    if idx < 0 { return None; }
    let arr = match vm.get_instance_field(r, "groups") { Ok(Val::Ref(a)) if a != 0 => a, _ => return None };
    let vals: Vec<i64> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_long()).collect(), _ => return None }, Err(_) => return None };
    let i = (idx as usize) * 2;
    if i + 1 >= vals.len() { return None; }
    let (a, b) = (vals[i], vals[i + 1]);
    if a < 0 || b < 0 || b < a { return None; }
    Some((a as usize, b as usize))
}
fn regex_to_char_slice(s: &str) -> Vec<char> { s.chars().collect() }
fn regex_from_chars(c: &[char], a: usize, b: usize) -> String {
    if a > b || b > c.len() { return String::new(); }
    c[a..b].iter().collect()
}
fn native_pattern_compile(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let flags = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let _ = regex_compile(vm, &pat, flags)?;
    let r = vm.alloc_obj("Ljava/util/regex/Pattern;")?;
    let sr = vm.alloc_string(&pat);
    vm.set_instance_field(r, "pattern", Val::Ref(sr))?;
    vm.set_instance_field(r, "flags", Val::Int(flags))?;
    Ok(Val::Ref(r))
}
fn native_pattern_pattern(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (pat, _) = regex_pattern_of(vm, args[0].as_ref());
    let sr = vm.alloc_string(&pat); Ok(Val::Ref(sr))
}
fn native_pattern_quote(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let mut out = String::from("\\Q");
    out.push_str(&s.replace("\\E", "\\E\\\\E\\Q"));
    out.push_str("\\E");
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_pattern_matcher(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (pat, flags) = regex_pattern_of(vm, args[0].as_ref());
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let _ = regex_compile(vm, &pat, flags)?;
    let m = vm.alloc_obj("Ljava/util/regex/Matcher;")?;
    let p1 = vm.alloc_string(&pat); let p2 = vm.alloc_string(&input);
    vm.set_instance_field(m, "pattern", Val::Ref(p1))?;
    vm.set_instance_field(m, "flags", Val::Int(flags))?;
    vm.set_instance_field(m, "input", Val::Ref(p2))?;
    vm.set_instance_field(m, "regionStart", Val::Int(0))?;
    vm.set_instance_field(m, "regionEnd", Val::Int(-1))?;
    vm.set_instance_field(m, "findPos", Val::Int(0))?;
    vm.set_instance_field(m, "matched", Val::Int(0))?;
    Ok(Val::Ref(m))
}
fn native_pattern_matches_static(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let re = regex_compile(vm, &pat, 0)?;
    Ok(Val::Int(if re.match_full(&input).is_some() { 1 } else { 0 }))
}
fn native_pattern_matches(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (pat, flags) = regex_pattern_of(vm, args[0].as_ref());
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let re = regex_compile(vm, &pat, flags)?;
    Ok(Val::Int(if re.match_full(&input).is_some() { 1 } else { 0 }))
}
fn native_pattern_split_impl(vm: &mut Vm, pat: &str, flags: i32, input: &str, limit: i32) -> Result<Val, VmError> {
    let re = regex_compile(vm, pat, flags)?;
    let chars = regex_to_char_slice(input);
    let mut parts: Vec<String> = Vec::new();
    let mut pos = 0usize;
    let max_parts = if limit > 0 { limit as usize } else { usize::MAX };
    let mut produced = 0usize;
    while produced + 1 < max_parts {
        match re.find_from(input, pos) {
            Some(m) if m.end > m.start => {
                parts.push(regex_from_chars(&chars, pos, m.start));
                pos = m.end; produced += 1;
            }
            Some(m) => {
                // zero-width split
                parts.push(regex_from_chars(&chars, pos, m.start));
                if m.start >= chars.len() { pos = chars.len(); break; }
                pos = m.end + 1; produced += 1;
            }
            None => break,
        }
    }
    parts.push(regex_from_chars(&chars, pos.min(chars.len()), chars.len()));
    let arr = vm.alloc_array("[Ljava/lang/String;", parts.len(), Val::Ref(0))?;
    for (i, p) in parts.iter().enumerate() { let sr = vm.alloc_string(p); if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(sr); } }
    Ok(Val::Ref(arr))
}
fn native_pattern_split(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (pat, flags) = regex_pattern_of(vm, args[0].as_ref());
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    native_pattern_split_impl(vm, &pat, flags, &input, 0)
}
fn native_pattern_split_limit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (pat, flags) = regex_pattern_of(vm, args[0].as_ref());
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let limit = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    native_pattern_split_impl(vm, &pat, flags, &input, limit)
}
fn matcher_region(vm: &Vm, r: u32, input_len: usize) -> (usize, usize) {
    let rs = match vm.get_instance_field(r, "regionStart") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => 0 };
    let re = match vm.get_instance_field(r, "regionEnd") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => input_len };
    (rs.min(input_len), re.min(input_len))
}
fn native_matcher_identity(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(args[0]) }
fn native_matcher_matches(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pat = regex_matcher_str(vm, r, "pattern");
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    let input = regex_matcher_str(vm, r, "input");
    let re = regex_compile(vm, &pat, flags)?;
    let chars = regex_to_char_slice(&input);
    let (rs, re_end) = matcher_region(vm, r, chars.len());
    let slice: String = chars[rs..re_end].iter().collect();
    match re.match_full(&slice) {
        Some(m) => {
            let mut mm = m.clone();
            for g in mm.groups.iter_mut() { if let Some((a, b)) = g { *a += rs; *b += rs; } }
            mm.start += rs; mm.end += rs;
            regex_store_groups(vm, r, &mm)?;
            Ok(Val::Int(1))
        }
        None => { regex_clear_match(vm, r)?; Ok(Val::Int(0)) }
    }
}
fn native_matcher_looking_at(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pat = regex_matcher_str(vm, r, "pattern");
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    let input = regex_matcher_str(vm, r, "input");
    let re = regex_compile(vm, &pat, flags)?;
    let chars = regex_to_char_slice(&input);
    let (rs, re_end) = matcher_region(vm, r, chars.len());
    let slice: String = chars[rs..re_end].iter().collect();
    match re.looking_at(&slice, 0) {
        Some(m) => {
            let mut mm = m.clone();
            for g in mm.groups.iter_mut() { if let Some((a, b)) = g { *a += rs; *b += rs; } }
            mm.start += rs; mm.end += rs;
            regex_store_groups(vm, r, &mm)?;
            Ok(Val::Int(1))
        }
        None => { regex_clear_match(vm, r)?; Ok(Val::Int(0)) }
    }
}
fn native_matcher_find(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pat = regex_matcher_str(vm, r, "pattern");
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    let input = regex_matcher_str(vm, r, "input");
    let re = regex_compile(vm, &pat, flags)?;
    let chars = regex_to_char_slice(&input);
    let (rs, re_end) = matcher_region(vm, r, chars.len());
    let from = match vm.get_instance_field(r, "findPos") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => rs };
    if from > re_end { regex_clear_match(vm, r)?; return Ok(Val::Int(0)); }
    let slice: String = chars[rs..re_end].iter().collect();
    match re.find_from(&slice, from.saturating_sub(rs)) {
        Some(m) => {
            let mut mm = m.clone();
            for g in mm.groups.iter_mut() { if let Some((a, b)) = g { *a += rs; *b += rs; } }
            mm.start += rs; mm.end += rs;
            regex_store_groups(vm, r, &mm)?;
            vm.set_instance_field(r, "findPos", Val::Int(if mm.end > mm.start { mm.end as i32 } else { mm.end as i32 + 1 }))?;
            Ok(Val::Int(1))
        }
        None => { regex_clear_match(vm, r)?; Ok(Val::Int(0)) }
    }
}
fn native_matcher_find_from(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    vm.set_instance_field(r, "findPos", Val::Int(pos))?;
    native_matcher_find(vm, args)
}
fn native_matcher_group(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match args.get(1) { Some(v) => v.as_int(), None => 0 };
    let input = regex_matcher_str(vm, r, "input");
    let chars = regex_to_char_slice(&input);
    match regex_group_span(vm, r, idx) {
        Some((a, b)) => {
            let s = regex_from_chars(&chars, a, b);
            let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
        }
        None => {
            if idx == 0 {
                let sr = vm.alloc_string(""); Ok(Val::Ref(sr))
            } else {
                // group didn't participate -> null (Java semantics)
                Ok(Val::Ref(0))
            }
        }
    }
}
fn native_matcher_group_count(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pat = regex_matcher_str(vm, r, "pattern");
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    let re = regex_compile(vm, &pat, flags)?;
    Ok(Val::Int(re.ngroups as i32))
}
fn native_matcher_start(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match args.get(1) { Some(v) => v.as_int(), None => 0 };
    match regex_group_span(vm, r, idx) { Some((a, _)) => Ok(Val::Int(a as i32)), None => Ok(Val::Int(-1)) }
}
fn native_matcher_end(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let idx = match args.get(1) { Some(v) => v.as_int(), None => 0 };
    match regex_group_span(vm, r, idx) { Some((_, b)) => Ok(Val::Int(b as i32)), None => Ok(Val::Int(-1)) }
}
fn matcher_replace_impl(vm: &mut Vm, r: u32, repl: &str, first_only: bool) -> Result<String, VmError> {
    let pat = regex_matcher_str(vm, r, "pattern");
    let flags = match vm.get_instance_field(r, "flags") { Ok(Val::Int(v)) => v, _ => 0 };
    let input = regex_matcher_str(vm, r, "input");
    let re = regex_compile(vm, &pat, flags)?;
    let chars = regex_to_char_slice(&input);
    let (rs, re_end) = matcher_region(vm, r, chars.len());
    let slice: String = chars[rs..re_end].iter().collect();
    let slice_chars = regex_to_char_slice(&slice);
    let mut out = String::new();
    for c in &chars[..rs] { out.push(*c); }
    let mut pos = 0usize;
    loop {
        match re.find_from(&slice, pos) {
            Some(m) => {
                for c in &slice_chars[pos..m.start] { out.push(*c); }
                out.push_str(&crate::regex::expand_replacement(repl, &slice_chars, &m));
                if m.end > m.start { pos = m.end; } else { if m.end < slice_chars.len() { out.push(slice_chars[m.end]); pos = m.end + 1; } else { pos = m.end; break; } }
                if first_only { break; }
            }
            None => break,
        }
    }
    if pos <= slice_chars.len() { for c in &slice_chars[pos..] { out.push(*c); } }
    for c in &chars[re_end..] { out.push(*c); }
    Ok(out)
}
fn sb_append_any(vm: &mut Vm, sb: u32, text: &str) -> Result<(), VmError> {
    let sr = vm.alloc_string(text);
    let cls = vm.class_of(sb).map(String::from).unwrap_or_default();
    let key = if cls == "Ljava/lang/StringBuffer;" {
        "append(Ljava/lang/String;)Ljava/lang/StringBuffer;"
    } else { "append(Ljava/lang/String;)Ljava/lang/StringBuilder;" };
    let _ = vm.invoke_virtual(sb, key, &[Val::Ref(sr)])?;
    Ok(())
}
fn native_matcher_append_replacement(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let sb = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let repl = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let input = regex_matcher_str(vm, r, "input");
    let chars = regex_to_char_slice(&input);
    let m = match regex_group_span(vm, r, 0) {
        Some((a, b)) => crate::regex::Match { start: a, end: b, groups: regex_all_spans(vm, r) },
        None => return Err(vm.make_exception("Ljava/lang/IllegalStateException;", "No match available")),
    };
    let last = match vm.get_instance_field(r, "lastAppendPos") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => 0 };
    if last > m.start || last > chars.len() { return Err(vm.make_exception("Ljava/lang/IndexOutOfBoundsException;", "appendReplacement")); }
    if sb != 0 {
        let prefix = regex_from_chars(&chars, last, m.start);
        sb_append_any(vm, sb, &prefix)?;
        for c in repl.chars() {
            if c == '$' { /* handled by expand_replacement below */ }
        }
        let expanded = crate::regex::expand_replacement(&repl, &chars, &m);
        sb_append_any(vm, sb, &expanded)?;
    }
    vm.set_instance_field(r, "lastAppendPos", Val::Int(m.end as i32))?;
    Ok(Val::Ref(r))
}
fn regex_all_spans(vm: &Vm, r: u32) -> Vec<Option<(usize, usize)>> {
    let arr = match vm.get_instance_field(r, "groups") { Ok(Val::Ref(a)) if a != 0 => a, _ => return Vec::new() };
    let vals: Vec<i64> = match vm.obj(arr) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_long()).collect(), _ => Vec::new() }, Err(_) => Vec::new() };
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < vals.len() {
        if vals[i] >= 0 && vals[i + 1] >= 0 { out.push(Some((vals[i] as usize, vals[i + 1] as usize))); } else { out.push(None); }
        i += 2;
    }
    out
}
fn native_matcher_append_tail(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let sb = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let input = regex_matcher_str(vm, r, "input");
    let chars = regex_to_char_slice(&input);
    let last = match vm.get_instance_field(r, "lastAppendPos") { Ok(Val::Int(v)) if v >= 0 => v as usize, _ => 0 };
    if sb != 0 {
        if last < chars.len() {
            let tail = regex_from_chars(&chars, last, chars.len());
            sb_append_any(vm, sb, &tail)?;
        }
    }
    Ok(Val::Ref(sb))
}
fn native_matcher_replace_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let repl = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = matcher_replace_impl(vm, r, &repl, false)?;
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_matcher_replace_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let repl = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = matcher_replace_impl(vm, r, &repl, true)?;
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_matcher_region(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let s = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let e = args.get(2).map(|v| v.as_int()).unwrap_or(-1);
    vm.set_instance_field(r, "regionStart", Val::Int(s))?;
    vm.set_instance_field(r, "regionEnd", Val::Int(e))?;
    vm.set_instance_field(r, "findPos", Val::Int(s))?;
    Ok(Val::Ref(r))
}
fn native_matcher_reset(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "matched", Val::Int(0))?;
    vm.set_instance_field(r, "findPos", Val::Int(0))?;
    vm.set_instance_field(r, "regionStart", Val::Int(0))?;
    vm.set_instance_field(r, "regionEnd", Val::Int(-1))?;
    vm.set_instance_field(r, "lastAppendPos", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn native_matcher_reset_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let input = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let s = vm.alloc_string(&input);
    vm.set_instance_field(r, "input", Val::Ref(s))?;
    let _ = native_matcher_reset(vm, args)?;
    Ok(Val::Ref(r))
}
fn native_matcher_use_pattern(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let p = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if p != 0 {
        let (pat, flags) = regex_pattern_of(vm, p);
        let s = vm.alloc_string(&pat);
        vm.set_instance_field(r, "pattern", Val::Ref(s))?;
        vm.set_instance_field(r, "flags", Val::Int(flags))?;
    }
    let _ = native_matcher_reset(vm, args)?;
    Ok(Val::Ref(r))
}
fn native_matcher_pattern(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (pat, flags) = regex_pattern_of(vm, r);
    let p = vm.alloc_obj("Ljava/util/regex/Pattern;")?;
    let sr = vm.alloc_string(&pat);
    vm.set_instance_field(p, "pattern", Val::Ref(sr))?;
    vm.set_instance_field(p, "flags", Val::Int(flags))?;
    Ok(Val::Ref(p))
}
fn native_string_matches_regex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let pat = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let re = regex_compile(vm, &pat, 0)?;
    Ok(Val::Int(if re.match_full(&input).is_some() { 1 } else { 0 }))
}
fn native_string_replace_all_regex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let pat = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let repl = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let re = regex_compile(vm, &pat, 0)?;
    let chars = regex_to_char_slice(&input);
    let mut out = String::new();
    let mut pos = 0usize;
    loop {
        match re.find_from(&input, pos) {
            Some(m) => {
                for c in &chars[pos..m.start] { out.push(*c); }
                out.push_str(&crate::regex::expand_replacement(&repl, &chars, &m));
                if m.end > m.start { pos = m.end; } else { if m.end < chars.len() { out.push(chars[m.end]); pos = m.end + 1; } else { pos = m.end; break; } }
            }
            None => break,
        }
    }
    if pos <= chars.len() { for c in &chars[pos..] { out.push(*c); } }
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_string_replace_first_regex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let pat = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let repl = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let re = regex_compile(vm, &pat, 0)?;
    let chars = regex_to_char_slice(&input);
    match re.find_from(&input, 0) {
        Some(m) => {
            let mut out = String::new();
            for c in &chars[..m.start] { out.push(*c); }
            out.push_str(&crate::regex::expand_replacement(&repl, &chars, &m));
            for c in &chars[m.end..] { out.push(*c); }
            let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
        }
        None => { let sr = vm.alloc_string(&input); Ok(Val::Ref(sr)) }
    }
}
fn native_string_replace_seq(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let target = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let repl = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = if target.is_empty() { input } else { input.replace(&target, &repl) };
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_string_split_regex(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let pat = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    native_pattern_split_impl(vm, &pat, 0, &input, 0)
}
fn native_string_split_regex_limit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let input = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let pat = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let limit = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    native_pattern_split_impl(vm, &pat, 0, &input, limit)
}

fn native_dayofweek_make(vm: &mut Vm, value: i32) -> Result<Val, VmError> {
    let v = ((value - 1).rem_euclid(7)) + 1;
    vm.ensure_hierarchy("Ljava/time/DayOfWeek;")?;
    let o = vm.alloc_obj("Ljava/time/DayOfWeek;")?;
    vm.set_instance_field(o, "value", Val::Int(v))?;
    Ok(Val::Ref(o))
}
fn native_dayofweek_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_dayofweek_make(vm, args.get(0).map(|v| v.as_int()).unwrap_or(1))
}
fn native_weekfields_of(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/temporal/WeekFields;")?;
    let o = vm.alloc_obj("Ljava/time/temporal/WeekFields;")?;
    let dow = native_dayofweek_make(vm, 1)?;
    vm.set_instance_field(o, "firstDayOfWeek", dow)?;
    Ok(Val::Ref(o))
}
fn native_weekfields_first_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "firstDayOfWeek") {
        Ok(v @ Val::Ref(r)) if r != 0 => Ok(v),
        _ => native_dayofweek_make(vm, 1),
    }
}
fn native_dayofweek_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Int(v)) => Ok(Val::Int(v)), _ => Ok(Val::Int(1)) }
}
fn native_dayofweek_name(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn native_duration_of_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/time/Duration;")?;
    vm.set_instance_field(r, "seconds", Val::Long(args[0].as_long()))?;
    vm.set_instance_field(r, "nanos", Val::Int(0))?;
    Ok(Val::Ref(r))
}
fn native_duration_to_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "seconds") { Ok(Val::Long(v)) => Ok(Val::Long(v)), _ => Ok(Val::Long(0)) }
}
fn native_charset_for_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut name = String::from("UTF-8");
    if let Some(v) = args.get(1) {
        if let Some(s) = vm.str_of(v.as_ref()) {
            let u = s.to_uppercase();
            name = if u.contains("ISO-8859-1") || u.contains("LATIN1") { String::from("ISO-8859-1") }
                else if u.contains("ASCII") { String::from("US-ASCII") }
                else if u.contains("UTF-16LE") { String::from("UTF-16LE") }
                else if u.contains("UTF-16BE") { String::from("UTF-16BE") }
                else if u.contains("UTF-16") { String::from("UTF-16") }
                else { String::from("UTF-8") };
        }
    }
    let r = vm.alloc_obj("Ljava/nio/charset/Charset;")?;
    let sr = vm.alloc_string(&name);
    vm.set_instance_field(r, "name", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_charset_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "name") { Ok(Val::Ref(s)) => Ok(Val::Ref(s)), _ => { let r = vm.alloc_string("UTF-8"); Ok(Val::Ref(r)) } }
}

fn native_arrays_as_list2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let n = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len(), _ => 0 };
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.set_instance_field(list, "size", Val::Int(n as i32))?;
    let data = vm.alloc_array("[Ljava/lang/Object;", n, Val::Ref(0))?;
    for i in 0..n {
        let v = if let ObjData::Array(ref a) = vm.obj(arr)?.data { a[i] } else { Val::Ref(0) };
        if let ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[i] = v; }
    }
    vm.set_instance_field(list, "data", Val::Ref(data))?;
    Ok(Val::Ref(list))
}

fn native_thread_priority(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(5)) }

fn native_new_set_from_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashSet;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    let _ = args;
    Ok(Val::Ref(r))
}
fn native_new_identity_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/IdentityHashMap;")?;
    let _ = vm.invoke_virtual(r, "<init>(I)V", &[]);
    let _ = args;
    Ok(Val::Ref(r))
}
fn native_singleton_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    let _ = vm.invoke_virtual(m, "<init>()V", &[]);
    let _ = vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[args.get(0).copied().unwrap_or(Val::Ref(0)), args.get(1).copied().unwrap_or(Val::Ref(0))]);
    Ok(Val::Ref(m))
}
fn native_hashset_init(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = _args[0].as_ref();
    let m = vm.alloc_obj("Ljava/util/HashMap;")?;
    let _ = vm.invoke_virtual(m, "<init>()V", &[]);
    vm.set_instance_field(r, "map", Val::Ref(m))?;
    Ok(Val::Int(0))
}
fn native_hashset_add(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    if m == 0 { return Ok(Val::Int(0)); }
    let prev = vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, k])?;
    Ok(Val::Int(if prev.as_ref() == 0 { 1 } else { 0 }))
}
fn native_hashset_contains(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    if m == 0 { return Ok(Val::Int(0)); }
    let v = vm.invoke_virtual(m, "containsKey(Ljava/lang/Object;)Z", &[k])?;
    Ok(Val::Int(if v.as_int() != 0 { 1 } else { 0 }))
}
fn native_hashset_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    if m == 0 { return Ok(Val::Int(0)); }
    vm.invoke_virtual(m, "size()I", &[])
}
fn native_hashset_remove(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let k = args.get(1).copied().unwrap_or(Val::Ref(0));
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    if m == 0 { return Ok(Val::Int(0)); }
    let v = vm.invoke_virtual(m, "remove(Ljava/lang/Object;)Ljava/lang/Object;", &[k])?;
    Ok(Val::Int(if v.as_ref() != 0 { 1 } else { 0 }))
}
fn native_hashset_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    if m != 0 { let _ = vm.invoke_virtual(m, "clear()V", &[]); }
    Ok(Val::Int(0))
}
fn native_hashset_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let m = match vm.get_instance_field(r, "map") { Ok(Val::Ref(m)) => m, _ => 0 };
    // hashmap keySet is a HashSet-less view: build list of keys into ArrayList
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(l, "<init>()V", &[]);
    if m != 0 {
        let size = vm.invoke_virtual(m, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
        for i in 0..size {
            // HashMap stores keys array in fields keys/vals/size
            let keys = match vm.get_instance_field(m, "keys") { Ok(Val::Ref(a)) => a, _ => 0 };
            if keys != 0 { if let crate::vm::ObjData::Array(ref arr) = vm.obj(keys)?.data { if (i as usize) < arr.len() { let _ = vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[arr[i as usize]]); } } }
        }
    }
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(l))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    Ok(Val::Ref(it))
}
fn native_empty_iterator(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(l, "<init>()V", &[]);
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(l))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    Ok(Val::Ref(it))
}
fn native_ncopies(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = args[0].as_int().max(0);
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(l, "<init>()V", &[]);
    for _ in 0..n { let _ = vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[args.get(1).copied().unwrap_or(Val::Ref(0))]); }
    Ok(Val::Ref(l))
}
fn native_native_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }

fn serviceloader_build(vm: &mut Vm, iface_desc: &str) -> Result<u32, VmError> {
    // Convert "Lpkg/Foo;" -> "pkg.Foo" to look up META-INF/services/<iface>.
    let mut iface = String::from(iface_desc);
    if iface.starts_with('L') && iface.ends_with(';') { iface = String::from(&iface[1..iface.len()-1]); }
    iface = iface.replace('/', ".");
    let providers = vm.host.service_providers(&iface);
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(l, "<init>()V", &[]);
    for p in providers {
        let desc = alloc::format!("L{};", p.replace('.', "/"));
        if let Ok(obj) = vm.alloc_obj(&desc) {
            let _ = vm.invoke_virtual(obj, "<init>()V", &[]);
            let _ = vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[Val::Ref(obj)]);
        }
    }
    Ok(l)
}
fn native_serviceloader_load(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let iface_desc = vm.class_obj_desc(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/ServiceLoader;")?;
    let list = serviceloader_build(vm, &iface_desc)?;
    vm.set_instance_field(r, "providers", Val::Ref(list))?;
    let s = vm.alloc_string(&iface_desc);
    vm.set_instance_field(r, "iface", Val::Ref(s))?;
    Ok(Val::Ref(r))
}
fn native_serviceloader_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let sl = args[0].as_ref();
    let l = match vm.get_instance_field(sl, "providers") { Ok(Val::Ref(l)) if l != 0 => l, _ => {
        let iface = match vm.get_instance_field(sl, "iface") { Ok(Val::Ref(s)) => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        serviceloader_build(vm, &iface)?
    } };
    let it = vm.alloc_obj("Ljava/util/ArrayList$Itr;")?;
    vm.set_instance_field(it, "list", Val::Ref(l))?;
    vm.set_instance_field(it, "index", Val::Int(0))?;
    Ok(Val::Ref(it))
}

fn native_thread_default_handler(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/ThreadGroup;")?;
    let nm = vm.alloc_string("main");
    let _ = vm.set_instance_field(r, "name", Val::Ref(nm));
    Ok(Val::Ref(r))
}

fn native_hashset_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = native_hashset_size(vm, args)?.as_int();
    Ok(Val::Int(if n == 0 { 1 } else { 0 }))
}

fn native_hashset_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let it = native_hashset_iterator(vm, args)?;
    let l = match vm.get_instance_field(it.as_ref(), "list") { Ok(Val::Ref(l)) => l, _ => 0 };
    if l == 0 { let a = vm.alloc_array("[Ljava/lang/Object;", 0, Val::Ref(0))?; return Ok(Val::Ref(a)); }
    let size = match vm.get_instance_field(l, "size") { Ok(Val::Int(n)) => n, _ => 0 } as usize;
    let data = match vm.get_instance_field(l, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
    let out = vm.alloc_array("[Ljava/lang/Object;", size, Val::Ref(0))?;
    if data != 0 { let vals: Vec<Val> = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.clone(), _ => Vec::new() }; for i in 0..size.min(vals.len()) { if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(out)?.data { a[i] = vals[i]; } } }
    Ok(Val::Ref(out))
}

fn native_identity(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(*args.last().unwrap_or(&Val::Ref(0))) }
fn native_empty_string(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { let r = vm.alloc_string(""); Ok(Val::Ref(r)) }
fn native_new_classloader(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/lang/ClassLoader;")?; Ok(Val::Ref(r))
}
fn native_true2(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_pp_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    vm.set_instance_field(args[0].as_ref(), "index", Val::Int(i))?; Ok(Val::Int(0))
}
fn native_pp_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "index") { Ok(Val::Int(i)) => Ok(Val::Int(i)), _ => Ok(Val::Int(0)) }
}
fn native_pp_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let i = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    vm.set_instance_field(args[0].as_ref(), "index", Val::Int(i))?; Ok(Val::Int(0))
}
fn native_df_get_pattern(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pat = fmt_pattern(vm, r);
    let out = vm.alloc_string(&pat); Ok(Val::Ref(out))
}
fn native_df_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = args.get(1).copied().filter(|v| v.as_ref() != 0).unwrap_or_else(|| { let r = vm.alloc_string(""); Val::Ref(r) });
    let _ = vm.set_instance_field(args[0].as_ref(), "pattern", pat); Ok(Val::Int(0))
}
fn decimal_round(x: f64) -> f64 {
    // Round half away from zero without std-only f64::round.
    if x >= 0.0 { let f = x as i64 as f64; if x - f >= 0.5 { f + 1.0 } else { f } }
    else { let f = x as i64 as f64; if f - x >= 0.5 { f - 1.0 } else { f } }
}
fn decimal_quantize(v: f64, frac: usize) -> (String, f64) {
    let mut factor = 1.0f64;
    for _ in 0..frac { factor *= 10.0; }
    let scaled = decimal_round(v * factor);
    let iv = scaled as i64;
    let neg = iv < 0;
    let a = iv.unsigned_abs();
    let digits = alloc::format!("{}", a);
    let (int_part, frac_part) = if frac == 0 { (digits, String::new()) } else if digits.len() <= frac {
        let pad = alloc::format!("{}{}", "0".repeat(frac - digits.len()), digits);
        (String::from("0"), pad)
    } else {
        (String::from(&digits[..digits.len() - frac]), String::from(&digits[digits.len() - frac..]))
    };
    let mut out = String::new();
    if neg && a != 0 { out.push('-'); }
    out.push_str(&int_part);
    if frac > 0 { out.push('.'); out.push_str(&frac_part); }
    (out, (a as f64) / factor)
}
fn decimal_format(vm: &mut Vm, r: u32, v: f64) -> Result<String, VmError> {
    let mut pat = match vm.get_instance_field(r, "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    if pat.is_empty() { pat = String::from("0"); }
    let percent = pat.contains('%');
    let value = if percent { v * 100.0 } else { v };
    let frac = match pat.find('.') { Some(d) => pat[d + 1..].chars().take_while(|c| *c == '0' || *c == '#').count(), None => 0 };
    let grouping = pat.contains(',') || matches!(vm.get_instance_field(r, "groupingUsed"), Ok(Val::Int(1)));
    let (mut out, _) = decimal_quantize(value, frac);
    if grouping {
        let neg = out.starts_with('-');
        let s0 = String::from(if neg { &out[1..] } else { &out[..] });
        let (ip, fp) = match s0.find('.') { Some(i) => (String::from(&s0[..i]), Some(String::from(&s0[i..]))), None => (s0.clone(), None) };
        let mut g = String::new();
        for (i, c) in ip.chars().enumerate() {
            if i > 0 && (ip.len() - i) % 3 == 0 { g.push(','); }
            g.push(c);
        }
        out = String::new();
        if neg { out.push('-'); }
        out.push_str(&g);
        if let Some(fp) = fp { out.push_str(&fp); }
    }
    if percent { out.push('%'); }
    Ok(out)
}
fn native_decimal_format_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let v = args.get(1).map(|x| x.as_double()).unwrap_or(0.0);
    let s = decimal_format(vm, r, v)?;
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn native_decimal_format_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let v = args.get(1).map(|x| x.as_long()).unwrap_or(0) as f64;
    let s = decimal_format(vm, r, v)?;
    let sr = vm.alloc_string(&s); Ok(Val::Ref(sr))
}
fn native_sdf_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/text/SimpleDateFormat;")?;
    let pat = vm.alloc_string("yyyy-MM-dd");
    let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
    Ok(Val::Ref(o))
}
fn native_sdf_time_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/text/SimpleDateFormat;")?;
    let pat = vm.alloc_string("HH:mm:ss");
    let _ = vm.set_instance_field(o, "pattern", Val::Ref(pat));
    Ok(Val::Ref(o))
}
fn native_coll_binary_search(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = args.first().map(|v| v.as_ref()).unwrap_or(0);
    let key = args.get(1).copied().unwrap_or(Val::Ref(0));
    if list == 0 { return Ok(Val::Int(-1)); }
    let sz = vm.invoke_virtual(list, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    for i in 0..sz {
        let e = vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(i)])?;
        let eq = if key.as_ref() != 0 && e.as_ref() != 0 {
            vm.invoke_virtual(e.as_ref(), "equals(Ljava/lang/Object;)Z", &[key]).map(|v| v.as_int() != 0).unwrap_or(false)
        } else { e.as_ref() == key.as_ref() };
        if eq { return Ok(Val::Int(i)); }
    }
    Ok(Val::Int(-1))
}
fn native_coll_binary_search_cmp(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = args.first().map(|v| v.as_ref()).unwrap_or(0);
    let key = args.get(1).copied().unwrap_or(Val::Ref(0));
    let cmp = args.get(2).copied().unwrap_or(Val::Ref(0)).as_ref();
    if list == 0 { return Ok(Val::Int(-1)); }
    let sz = vm.invoke_virtual(list, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0);
    for i in 0..sz {
        let e = vm.invoke_virtual(list, "get(I)Ljava/lang/Object;", &[Val::Int(i)])?;
        if cmp != 0 {
            let c = vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[e, key]).map(|v| v.as_int()).unwrap_or(1);
            if c == 0 { return Ok(Val::Int(i)); }
        }
    }
    Ok(Val::Int(-1))
}
fn native_coll_list_enum(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let out = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(out, "<init>()V", &[]);
    let en = args.first().map(|v| v.as_ref()).unwrap_or(0);
    if en != 0 {
        for _ in 0..100000 {
            let has = vm.invoke_virtual(en, "hasMoreElements()Z", &[]).map(|v| v.as_int() != 0).unwrap_or(false);
            if !has { break; }
            let v = vm.invoke_virtual(en, "nextElement()Ljava/lang/Object;", &[])?;
            let _ = vm.invoke_virtual(out, "add(Ljava/lang/Object;)Z", &[v]);
        }
    }
    Ok(Val::Ref(out))
}
fn native_hashtable_keys(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let set = native_map_key_set(vm, args)?;
    native_coll_enumeration(vm, &[set])
}
fn native_hashtable_elements(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let list = native_map_values(vm, args)?;
    native_coll_enumeration(vm, &[list])
}
fn native_coll_enumeration(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let coll = args.first().map(|v| v.as_ref()).unwrap_or(0);
    let it = if coll != 0 { vm.invoke_virtual(coll, "iterator()Ljava/util/Iterator;", &[])? } else { Val::Ref(0) };
    let en = vm.alloc_obj("Ljava/util/Enumeration;")?;
    let _ = vm.set_instance_field(en, "it", it);
    Ok(Val::Ref(en))
}
fn fmt_pattern(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn pad2(v: i32) -> String { if v < 10 { alloc::format!("0{}", v) } else { alloc::format!("{}", v) } }
fn civil_from_days(z: i64) -> (i32, i32, i32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100);
    let mp = (5*doy + 2) / 153;
    let d = doy - (153*mp + 2)/5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + if m <= 2 { 1 } else { 0 }) as i32, m as i32, d as i32)
}
fn format_date_ms(pattern: &str, ms: i64) -> String {
    let total_secs = ms.div_euclid(1000);
    let days = total_secs.div_euclid(86400);
    let secs = total_secs.rem_euclid(86400);
    let (y, mo, d) = civil_from_days(days);
    let hh = (secs / 3600) as i32; let mi = ((secs % 3600) / 60) as i32; let ss = (secs % 60) as i32;
    const MONTHS: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"];
    const WEEKDAYS: [&str; 7] = ["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
    let mut out = String::new();
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let mut n = 1;
        while i + n < chars.len() && chars[i + n] == c { n += 1; }
        match c {
            'y' => {
                if n == 2 { out.push_str(&alloc::format!("{:02}", y % 100)); }
                else { let s = alloc::format!("{}", y); for _ in s.len()..n { out.push('0'); } out.push_str(&s); }
            }
            'M' => { if n >= 2 { out.push_str(&pad2(mo)); } else { out.push_str(MONTHS[(mo - 1) as usize]); } }
            'd' => { out.push_str(&pad2(d)); }
            'H' => { out.push_str(&pad2(hh)); }
            'h' => { let h12 = if hh % 12 == 0 { 12 } else { hh % 12 }; out.push_str(&pad2(h12)); }
            'm' => { out.push_str(&pad2(mi)); }
            's' => { out.push_str(&pad2(ss)); }
            'S' => { let frac = ms.rem_euclid(1000); if n >= 3 { out.push_str(&alloc::format!("{:03}", frac)); } else { out.push_str(&pad2((frac / 10) as i32)); } }
            'a' => { out.push_str(if hh < 12 { "AM" } else { "PM" }); }
            'E' => { let wd = (days + 4).rem_euclid(7) as usize; out.push_str(WEEKDAYS[wd]); }
            '\'' => {
                i += 1;
                while i < chars.len() && chars[i] != '\'' { out.push(chars[i]); i += 1; }
                if i < chars.len() { i += 1; continue; }
                continue;
            }
            _ => { for _ in 0..n { out.push(c); } }
        }
        i += n;
    }
    out
}
fn native_sdf_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let date = args.get(1).copied().unwrap_or(Val::Ref(0));
    let ms = if date.as_ref() != 0 {
        match vm.invoke_virtual(date.as_ref(), "getTime()J", &[]) { Ok(v) => v.as_long(), Err(_) => 0 }
    } else { 0 };
    let pat = fmt_pattern(vm, r);
    let s = format_date_ms(&pat, ms);
    let out = vm.alloc_string(&s); Ok(Val::Ref(out))
}
fn parse_date_simple(text: &str) -> i64 {
    let nums: Vec<i64> = text.split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter(|s| !s.is_empty()).filter_map(|s| s.parse::<i64>().ok()).collect();
    if nums.len() >= 3 {
        let (y, mo, d) = (nums[0], nums[1], nums[2]);
        let (h, mi, s) = if nums.len() >= 6 { (nums[3], nums[4], nums[5]) } else if nums.len() >= 5 { (nums[3], nums[4], 0) } else { (0, 0, 0) };
        return days_from_civil(y as i32, mo as i32, d as i32) * 86400_000 + (h * 3600 + mi * 60 + s) * 1000;
    }
    0
}
pub fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
/// Broken-down civil time from epoch milliseconds (UTC): (year, month1, day, hour, min, sec, weekday(0=Sun)).
pub fn civil_from_ms(ms: i64) -> (i32, i32, i32, i32, i32, i32, i32) {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let h = (rem / 3_600_000) as i32;
    let mi = ((rem % 3_600_000) / 60_000) as i32;
    let s = ((rem % 60_000) / 1000) as i32;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = (y + if m <= 2 { 1 } else { 0 }) as i32;
    let wd = ((days + 4).rem_euclid(7)) as i32;
    (y, m as i32, d as i32, h, mi, s, wd)
}
fn fmt_date_rfc(ms: i64) -> String {
    let (y, mo, d, h, mi, s, _) = civil_from_ms(ms);
    let wd = ["Sun","Mon","Tue","Wed","Thu","Fri","Sat"][(((ms / 86_400_000) + 4).rem_euclid(7)) as usize];
    let mon = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][((mo - 1).clamp(0, 11)) as usize];
    alloc::format!("{} {} {:02} {:02}:{:02}:{:02} UTC {}", wd, mon, d, h, mi, s, y)
}
fn native_sdf_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let text = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let ms = parse_date_simple(&text);
    let d = vm.alloc_obj("Ljava/util/Date;")?;
    let _ = vm.invoke_virtual(d, "<init>(J)V", &[Val::Long(ms)]);
    Ok(Val::Ref(d))
}
fn native_sdf_parse_pos(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let text = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let ms = parse_date_simple(&text);
    if let Some(pp) = args.get(2).map(|v| v.as_ref()) { let _ = vm.set_instance_field(pp, "index", Val::Int(1)); }
    let d = vm.alloc_obj("Ljava/util/Date;")?;
    let _ = vm.invoke_virtual(d, "<init>(J)V", &[Val::Long(ms)]);
    Ok(Val::Ref(d))
}
fn native_nf_grouped(vm: &Vm, r: u32) -> bool {
    match vm.get_instance_field(r, "groupingUsed") { Ok(Val::Int(g)) => g != 0, _ => true }
}
fn group_digits(s: &str) -> String {
    let neg = s.starts_with('-');
    let digits = if neg { &s[1..] } else { s };
    let mut out = String::new();
    let n = digits.len();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    if neg { alloc::format!("-{}", out) } else { out }
}
fn native_nf_format_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args.get(1).map(|x| x.as_long()).unwrap_or(0);
    let s0 = alloc::format!("{}", v);
    let s = if native_nf_grouped(vm, args.get(0).map(|x| x.as_ref()).unwrap_or(0)) { group_digits(&s0) } else { s0 };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_nf_format_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = args.get(1).map(|x| x.as_double()).unwrap_or(0.0);
    let s = alloc::format!("{}", v);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_format_format_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(1).copied().unwrap_or(Val::Ref(0));
    if o.as_ref() == 0 { let r = vm.alloc_string("null"); return Ok(Val::Ref(r)); }
    let s = match vm.invoke_virtual(o.as_ref(), "toString()Ljava/lang/String;", &[]) { Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(), _ => String::new() };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
pub fn native_empty_enumeration_pub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { native_empty_enumeration(vm, a) }
fn native_empty_enumeration(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/EmptyEnumeration;")?; Ok(Val::Ref(r))
}
fn native_enummap_init_plain(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let k = vm.alloc_array("[Ljava/lang/Object;", 8, Val::Ref(0))?;
    vm.set_instance_field(r, "data", Val::Ref(k))?;
    vm.set_instance_field(r, "size", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_enummap_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_enummap_init_plain(vm, args)?;
    let kt = args.get(1).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(args[0].as_ref(), "keyType", kt)?;
    Ok(Val::Int(0))
}
fn native_enummap_init_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_enummap_init_plain(vm, args)?;
    let src = args.get(1).copied().unwrap_or(Val::Ref(0));
    if src.as_ref() != 0 { let _ = vm.invoke_virtual(args[0].as_ref(), "putAll(Ljava/util/Map;)V", &[src]); }
    Ok(Val::Int(0))
}
fn native_bitset_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let _ = n;
    vm.set_instance_field(r, "len", Val::Int(0))?;
    let arr = vm.alloc_array("[J", 2, Val::Long(0))?;
    vm.set_instance_field(r, "bits", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn bitset_ensure(vm: &mut Vm, r: u32, bit: i32) -> Result<u32, VmError> {
    if bit < 0 { return Ok(0); }
    let need = (bit as usize) / 64 + 1;
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    if data == 0 { return Ok(0); }
    let cap = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.len(), _ => 0 };
    if need > cap {
        let ncap = need.next_power_of_two().max(2);
        let narr = vm.alloc_array("[J", ncap, Val::Long(0))?;
        for i in 0..cap { let v = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a[i], _ => Val::Long(0) }; if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(narr)?.data { a[i] = v; } }
        vm.set_instance_field(r, "bits", Val::Ref(narr))?;
        return Ok(narr);
    }
    Ok(data)
}
fn bitset_pop(vm: &mut Vm, args: &[Val], bit: i32, on: bool) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let data = bitset_ensure(vm, r, bit)?;
    if data == 0 { return Ok(Val::Int(0)); }
    let w = (bit as usize) / 64; let b = (bit as usize) % 64;
    let mut word = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a[w].as_long(), _ => 0 } as u64;
    if on { word |= 1u64 << b; } else { word &= !(1u64 << b); }
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { a[w] = Val::Long(word as i64); }
    Ok(Val::Int(0))
}
fn native_bitset_set_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    if args.get(2).map(|v| v.as_int()).unwrap_or(0) != 0 { native_bitset_set(vm, args) } else { native_bitset_clear(vm, args) }
}
fn native_bitset_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { bitset_pop(vm, args, args.get(1).map(|v| v.as_int()).unwrap_or(0), true) }
fn native_bitset_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { bitset_pop(vm, args, args.get(1).map(|v| v.as_int()).unwrap_or(0), false) }
fn native_bitset_set_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0); let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    for b in from..to { let _ = native_bitset_set(vm, &[args[0], Val::Int(b)]); }
    Ok(Val::Int(0))
}
fn native_bitset_set_range_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let on = args.get(3).map(|v| v.as_int()).unwrap_or(1) != 0;
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0); let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    for b in from..to { let _ = bitset_pop(vm, &args[..1], b, on); }
    Ok(Val::Int(0))
}
fn native_bitset_clear_all(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    if data != 0 { let n = match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.len(), _ => 0 }; if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(data)?.data { for i in 0..n { a[i] = Val::Long(0); } } }
    Ok(Val::Int(0))
}
fn native_bitset_clear_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let from = args.get(1).map(|v| v.as_int()).unwrap_or(0); let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    for b in from..to { let _ = bitset_pop(vm, &args[..1], b, false); }
    Ok(Val::Int(0))
}
fn bitset_get_bit(vm: &Vm, r: u32, bit: i32) -> bool {
    if bit < 0 { return false; }
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    if data == 0 { return false; }
    let w = (bit as usize) / 64; let b = (bit as usize) % 64;
    if let Ok(o) = vm.obj(data) { if let crate::vm::ObjData::Array(ref a) = o.data { if w < a.len() { return ((a[w].as_long() as u64) >> b) & 1 != 0; } } }
    false
}
fn native_bitset_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let bit = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    Ok(Val::Int(if bitset_get_bit(vm, r, bit) { 1 } else { 0 }))
}
fn native_bitset_get_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let from = args.get(1).map(|v| v.as_int()).unwrap_or(0); let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let n = vm.alloc_obj("Ljava/util/BitSet;")?;
    let _ = native_bitset_init(vm, &[Val::Ref(n)]);
    for b in from..to { if bitset_get_bit(vm, r, b) { let _ = native_bitset_set(vm, &[Val::Ref(n), Val::Int(b)]); } }
    Ok(Val::Ref(n))
}
fn native_bitset_flip(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let bit = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let cur = bitset_get_bit(vm, r, bit);
    bitset_pop(vm, args, bit, !cur)
}
fn native_bitset_flip_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let from = args.get(1).map(|v| v.as_int()).unwrap_or(0); let to = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    for b in from..to { let cur = bitset_get_bit(vm, r, b); let _ = bitset_pop(vm, &args[..1], b, !cur); }
    Ok(Val::Int(0))
}
fn bitset_max_bit(vm: &Vm, r: u32) -> i32 {
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    if data == 0 { return -1; }
    let vals: Vec<u64> = match vm.obj(data) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| v.as_long() as u64).collect(), _ => Vec::new() }, Err(_) => Vec::new() };
    for (wi, w) in vals.iter().enumerate().rev() { if *w != 0 { for b in (0..64).rev() { if (*w >> b) & 1 != 0 { return (wi * 64 + b) as i32; } } } }
    -1
}
fn bitset_words(vm: &Vm, r: u32) -> Vec<u64> {
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    if data == 0 { return Vec::new(); }
    match vm.obj(data) { Ok(o) => match &o.data { crate::vm::ObjData::Array(ref a) => a.iter().map(|v| v.as_long() as u64).collect(), _ => Vec::new() }, Err(_) => Vec::new() }
}
fn native_bitset_binop(vm: &mut Vm, args: &[Val], op: u8) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let o = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let a = bitset_words(vm, r);
    let b = if o != 0 { bitset_words(vm, o) } else { Vec::new() };
    let n = a.len().max(b.len());
    let mut out = alloc::vec![0u64; n];
    for i in 0..n {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        out[i] = match op { 0 => x & y, 1 => x | y, 2 => x ^ y, _ => x & !y };
    }
    // Store back with capacity at least n (and keep at least 2 words like init).
    let cap = n.max(2);
    let arr = vm.alloc_array("[J", cap, Val::Long(0))?;
    if let crate::vm::ObjData::Array(ref mut dst) = vm.obj_mut(arr)?.data {
        for i in 0..n { dst[i] = Val::Long(out[i] as i64); }
    }
    vm.set_instance_field(r, "bits", Val::Ref(arr))?;
    Ok(Val::Int(0))
}
fn native_bitset_and(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_bitset_binop(vm, args, 0) }
fn native_bitset_or(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_bitset_binop(vm, args, 1) }
fn native_bitset_xor(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_bitset_binop(vm, args, 2) }
fn native_bitset_and_not(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_bitset_binop(vm, args, 3) }
fn native_bitset_clone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = vm.alloc_obj("Ljava/util/BitSet;")?;
    let _ = native_bitset_init(vm, &[Val::Ref(n)])?;
    let _ = native_bitset_binop(vm, &[Val::Ref(n), Val::Ref(r)], 1)?;
    Ok(Val::Ref(n))
}
fn native_bitset_cardinality(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let data = match vm.get_instance_field(r, "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    let mut c = 0i32;
    if data != 0 { if let Ok(o) = vm.obj(data) { if let crate::vm::ObjData::Array(ref a) = o.data { for v in a { c += (v.as_long() as u64).count_ones() as i32; } } } }
    Ok(Val::Int(c))
}
fn native_bitset_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if bitset_max_bit(vm, args[0].as_ref()) < 0 { 1 } else { 0 })) }
fn native_bitset_next_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let mut b = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    let max = bitset_max_bit(vm, r);
    while b <= max { if bitset_get_bit(vm, r, b) { return Ok(Val::Int(b)); } b += 1; }
    Ok(Val::Int(-1))
}
fn native_bitset_next_clear(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let mut b = args.get(1).map(|v| v.as_int()).unwrap_or(0).max(0);
    while bitset_get_bit(vm, r, b) { b += 1; }
    Ok(Val::Int(b))
}
fn native_bitset_prev_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let mut b = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if b < 0 { return Ok(Val::Int(-1)); }
    let max = bitset_max_bit(vm, r); if b > max { b = max; }
    while b >= 0 { if bitset_get_bit(vm, r, b) { return Ok(Val::Int(b)); } b -= 1; }
    Ok(Val::Int(-1))
}
fn native_bitset_length(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(bitset_max_bit(vm, args[0].as_ref()) + 1)) }
fn native_bitset_size(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let data = match vm.get_instance_field(args[0].as_ref(), "bits") { Ok(Val::Ref(a)) => a, _ => 0 };
    let n = if data != 0 { match vm.obj(data)?.data { crate::vm::ObjData::Array(ref a) => a.len() as i32, _ => 0 } } else { 0 };
    Ok(Val::Int(n * 64))
}
fn native_optional_empty(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/Optional;")?; Ok(Val::Ref(r))
}
fn native_optional_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/Optional;")?;
    vm.reg_inst_field("Ljava/util/Optional;", "value", "Ljava/lang/Object;");
    vm.set_instance_field(r, "value", args.get(0).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Ref(r))
}
fn native_optional_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value") { Ok(v) => Ok(v), Err(_) => Ok(Val::Ref(0)) }
}
fn native_optional_is_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?; Ok(Val::Int(if v.as_ref() != 0 { 1 } else { 0 }))
}
fn native_optional_is_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_is_present(vm, args)?; Ok(Val::Int(if v.as_int() == 0 { 1 } else { 0 }))
}
fn native_optional_or_else(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() != 0 { Ok(v) } else { Ok(args.get(1).copied().unwrap_or(Val::Ref(0))) }
}
fn native_optional_or_else_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() != 0 { return Ok(v); }
    let sup = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if sup == 0 { return Ok(Val::Ref(0)); }
    vm.invoke_virtual(sup, "get()Ljava/lang/Object;", &[])
}
fn native_optional_or_else_throw(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() != 0 { return Ok(v); }
    Err(vm.make_exception("Ljava/util/NoSuchElementException;", "No value present"))
}
fn native_optional_filter(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args[0].as_ref();
    let v = native_optional_get(vm, args)?;
    if v.as_ref() == 0 { return Ok(Val::Ref(recv)); }
    let pred = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if pred == 0 { return Ok(Val::Ref(recv)); }
    let keep = vm.invoke_virtual(pred, "test(Ljava/lang/Object;)Z", &[v])?.as_int() != 0;
    if keep { Ok(Val::Ref(recv)) } else { native_optional_empty(vm, &[]) }
}
fn native_optional_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() == 0 { return native_optional_empty(vm, &[]); }
    let f = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if f == 0 { return native_optional_empty(vm, &[]); }
    let nv = vm.invoke_virtual(f, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[v])?;
    if nv.as_ref() == 0 { return Ok(Val::Ref(vm.alloc_obj("Ljava/util/Optional;")?)); }
    native_optional_of(vm, &[nv])
}
fn native_optional_flat_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() == 0 { return native_optional_empty(vm, &[]); }
    let f = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if f == 0 { return native_optional_empty(vm, &[]); }
    let res = vm.invoke_virtual(f, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[v])?;
    if res.as_ref() == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "flatMap returns null Optional")); }
    Ok(res)
}
fn native_optional_if_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() == 0 { return Ok(Val::Int(0)); }
    let c = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if c != 0 { let _ = vm.invoke_virtual(c, "accept(Ljava/lang/Object;)V", &[v]); }
    Ok(Val::Int(0))
}
fn native_optional_if_present_or_else(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() != 0 {
        let c = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
        if c != 0 { let _ = vm.invoke_virtual(c, "accept(Ljava/lang/Object;)V", &[v]); }
    } else {
        let r = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
        if r != 0 { let _ = vm.invoke_virtual(r, "run()V", &[]); }
    }
    Ok(Val::Int(0))
}
fn native_optional_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    use crate::vm::ObjData;
    let v = native_optional_get(vm, args)?;
    let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(list, "<init>()V", &[])?;
    if v.as_ref() != 0 { let _ = vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[v]); }
    let st = vm.alloc_obj("Ljava/util/stream/ReferencePipeline;")?;
    let _ = vm.set_instance_field(st, "list", Val::Ref(list));
    Ok(Val::Ref(st))
}
fn native_optional_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args[0].as_ref();
    let other = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if recv == other { return Ok(Val::Int(1)); }
    if other == 0 { return Ok(Val::Int(0)); }
    let oc = vm.class_of(other).map(String::from).unwrap_or_default();
    if oc != "Ljava/util/Optional;" { return Ok(Val::Int(0)); }
    let a = vm.get_instance_field(recv, "value").ok().map(|v| v.as_ref()).unwrap_or(0);
    let b = vm.get_instance_field(other, "value").ok().map(|v| v.as_ref()).unwrap_or(0);
    if a == b { return Ok(Val::Int(1)); }
    if a == 0 || b == 0 { return Ok(Val::Int(0)); }
    let eq = vm.invoke_virtual(a, "equals(Ljava/lang/Object;)Z", &[Val::Ref(b)])?.as_int();
    Ok(Val::Int(eq))
}
fn native_optional_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    if v.as_ref() == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(vm.invoke_virtual(v.as_ref(), "hashCode()I", &[])?.as_int()))
}
fn native_optional_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = native_optional_get(vm, args)?;
    let s = if v.as_ref() == 0 { String::from("Optional.empty") } else {
        let inner = match vm.invoke_virtual(v.as_ref(), "toString()Ljava/lang/String;", &[]) {
            Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(),
            _ => String::new(),
        };
        alloc::format!("Optional[{}]", inner)
    };
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_objects_require_non_null(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(0).copied().unwrap_or(Val::Ref(0));
    if o.as_ref() == 0 { return Err(vm.make_exception("Ljava/lang/NullPointerException;", "requireNonNull")); }
    Ok(o)
}
fn native_objects_require_non_null_else(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(0).copied().unwrap_or(Val::Ref(0));
    if o.as_ref() != 0 { Ok(o) } else { Ok(args.get(1).copied().unwrap_or(Val::Ref(0))) }
}
fn native_objects_to_string2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    if o == 0 { return Ok(args.get(1).copied().unwrap_or(Val::Ref(0))); }
    native_objects_to_string(vm, args)
}
fn native_objects_is_null(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if args.get(0).map(|v| v.as_ref()).unwrap_or(0) == 0 { 1 } else { 0 })) }
fn native_objects_non_null(_vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(if args.get(0).map(|v| v.as_ref()).unwrap_or(0) != 0 { 1 } else { 0 })) }
fn native_uuid_random(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    // Unique-per-call UUID derived from wall time and a VM counter.
    vm.uuid_counter = vm.uuid_counter.wrapping_add(1);
    let mut a = (vm.host.wall_ms() as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ (vm.uuid_counter.wrapping_mul(0xbf58476d1ce4e5b9));
    let mut b = a;
    a ^= a >> 30; a = a.wrapping_mul(0xbf58476d1ce4e5b9); a ^= a >> 27; a = a.wrapping_mul(0x94d049bb133111eb); a ^= a >> 31;
    b = b.rotate_left(23) ^ 0xa5a5a5a5a5a5a5a5;
    b ^= b >> 30; b = b.wrapping_mul(0xbf58476d1ce4e5b9); b ^= b >> 27; b = b.wrapping_mul(0x94d049bb133111eb); b ^= b >> 31;
    // Set version 4 and variant bits.
    a = (a & !0xf000u64) | 0x4000u64;
    b = (b & !0xc000_0000_0000_0000u64) | 0x8000_0000_0000_0000u64;
    let s = alloc::format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (a >> 32) as u32, ((a >> 16) & 0xffff) as u16, (a & 0xffff) as u16,
        ((b >> 48) & 0xffff) as u16, (b & 0xffff_ffff_ffff) as u64);
    let r = vm.alloc_obj("Ljava/util/UUID;")?;
    let sr = vm.alloc_string(&s);
    vm.set_instance_field(r, "text", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn uuid_text(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "text") { Ok(Val::Ref(t)) if t != 0 => vm.str_of(t).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn native_uuid_from_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let r = vm.alloc_obj("Ljava/util/UUID;")?;
    let sr = vm.alloc_string(&s);
    vm.set_instance_field(r, "text", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}
fn native_uuid_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if b == 0 { return Ok(Val::Int(0)); }
    let ta = uuid_text(vm, a); let tb = uuid_text(vm, b);
    Ok(Val::Int(if !ta.is_empty() && ta.eq_ignore_ascii_case(&tb) { 1 } else { 0 }))
}
fn uuid_hash_text(t: &str) -> i32 {
    let mut lo: i64 = 0; let mut hi: i64 = 0;
    for (i, c) in t.chars().enumerate() {
        if i >= 16 { break; }
        let v = c.to_digit(16).unwrap_or(0) as i64;
        if i < 8 { hi |= v << (4 * (7 - i)); } else { lo |= v << (4 * (15 - i)); }
    }
    (hi ^ lo) as i32
}
fn native_uuid_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = uuid_text(vm, args[0].as_ref());
    Ok(Val::Int(uuid_hash_text(&t)))
}
fn native_uuid_msb(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = uuid_text(vm, args[0].as_ref());
    let h = t.replace('-', "");
    let mut v: i64 = 0;
    for (i, c) in h.chars().take(16).enumerate() {
        v |= (c.to_digit(16).unwrap_or(0) as i64) << (4 * (15 - i));
    }
    Ok(Val::Long(v))
}
fn native_uuid_lsb(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let t = uuid_text(vm, args[0].as_ref());
    let h = t.replace('-', "");
    let mut v: i64 = 0;
    for (i, c) in h.chars().skip(16).take(16).enumerate() {
        v |= (c.to_digit(16).unwrap_or(0) as i64) << (4 * (15 - i));
    }
    Ok(Val::Long(v))
}
fn native_uuid_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    if let Ok(Val::Ref(t)) = vm.get_instance_field(r, "text") {
        if t != 0 { return Ok(Val::Ref(t)); }
    }
    let s = vm.alloc_string("00000000-0000-0000-0000-000000000000"); Ok(Val::Ref(s))
}

// ---- java.text.DateFormatSymbols ----
fn native_dfs_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let loc = args.get(1).copied().unwrap_or(Val::Ref(0));
    if loc.as_ref() != 0 { let _ = vm.set_instance_field(r, "locale", loc); }
    Ok(Val::Int(0))
}
fn native_dfs_get_instance(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/text/DateFormatSymbols;")?;
    let loc = if args.len() > 1 { args[1] } else { Val::Ref(0) };
    if loc.as_ref() != 0 { let _ = vm.set_instance_field(r, "locale", loc); }
    Ok(Val::Ref(r))
}
fn dfs_str_array(vm: &mut Vm, items: &[&str], leading_empty: bool) -> Result<Val, VmError> {
    let n = items.len() + if leading_empty { 1 } else { 0 };
    let arr = vm.alloc_array("[Ljava/lang/String;", n, Val::Ref(0))?;
    let mut idx = 0usize;
    if leading_empty { idx = 1; }
    for (i, s) in items.iter().enumerate() {
        let sr = vm.alloc_string(s);
        if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[idx + i] = Val::Ref(sr); }
    }
    Ok(Val::Ref(arr))
}
fn native_dfs_ampm(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["AM", "PM"], false)
}
fn native_dfs_eras(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["BC", "AD"], false)
}
fn native_dfs_weekdays(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"], true)
}
fn native_dfs_short_weekdays(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["Sun","Mon","Tue","Wed","Thu","Fri","Sat"], true)
}
fn native_dfs_months(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["January","February","March","April","May","June","July","August","September","October","November","December"], false)
}
fn native_dfs_short_months(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    dfs_str_array(vm, &["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"], false)
}

// ---- java.time (Clock / Instant / LocalDate / Month) ----
fn native_zoneid_system_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/ZoneId;")?;
    let o = vm.alloc_obj("Ljava/time/ZoneId;")?;
    let s = vm.alloc_string("UTC");
    vm.set_instance_field(o, "id", Val::Ref(s))?;
    Ok(Val::Ref(o))
}
fn native_zoneid_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/ZoneId;")?;
    let o = vm.alloc_obj("Ljava/time/ZoneId;")?;
    let id = args.get(0).copied().unwrap_or(Val::Ref(0));
    vm.set_instance_field(o, "id", id)?;
    Ok(Val::Ref(o))
}
fn native_zoneid_get_id(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "id") { Ok(v @ Val::Ref(r)) if r != 0 => Ok(v), _ => { let s = vm.alloc_string("UTC"); Ok(Val::Ref(s)) } }
}
fn native_dtf_of_pattern(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = if args.len() >= 2 && vm.str_of(args[0].as_ref()).is_none() {
        // instance method withPattern: receiver is args[0]
        args.get(1).copied().unwrap_or(Val::Ref(0))
    } else { args.get(0).copied().unwrap_or(Val::Ref(0)) };
    vm.ensure_hierarchy("Ljava/time/format/DateTimeFormatter;")?;
    let o = vm.alloc_obj("Ljava/time/format/DateTimeFormatter;")?;
    vm.set_instance_field(o, "pattern", pat)?;
    Ok(Val::Ref(o))
}
fn native_dtf_of_localized(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/format/DateTimeFormatter;")?;
    let o = vm.alloc_obj("Ljava/time/format/DateTimeFormatter;")?;
    let p = vm.alloc_string("yyyy-MM-dd HH:mm:ss");
    vm.set_instance_field(o, "pattern", Val::Ref(p))?;
    Ok(Val::Ref(o))
}
fn temporal_field(vm: &Vm, t: u32, name: &str) -> i64 {
    // Read common accessors on the TemporalAccessor (LocalDate/LocalTime/Instant/ZonedDateTime/LocalDateTime).
    let cls = match vm.class_of(t) { Ok(c) => String::from(c), Err(_) => return 0 };
    let (y, mo, d, h, mi, sec) = if cls == "Ljava/time/Instant;" {
        let ms = instant_millis(vm, t);
        let (y, mo, d, h, mi, s, _) = civil_from_ms(ms);
        (y, mo, d, h, mi, s)
    } else if cls == "Ljava/time/ZonedDateTime;" {
        let (y, mo, d, h, mi, s, _) = civil_from_ms(zdt_local_ms(vm, t));
        (y, mo, d, h, mi, s)
    } else {
        let g = |f: &str, dflt: i32| match vm.get_instance_field(t, f) { Ok(Val::Int(v)) => v, _ => dflt };
        if cls == "Ljava/time/LocalTime;" {
            let (_, _, _, h, mi, s, _) = civil_from_ms(0);
            let hh = g("hour", h); let mm = g("minute", mi); let ss = g("second", s);
            (1970, 1, 1, hh, mm, ss)
        } else if cls == "Ljava/time/LocalDateTime;" {
            (g("year", 1970), g("month", 1), g("day", 1), g("hour", 0), g("minute", 0), g("second", 0))
        } else {
            (g("year", 1970), g("month", 1), g("day", 1), 0, 0, 0)
        }
    };
    match name {
        "YEAR" => y as i64,
        "MONTH_OF_YEAR" => mo as i64,
        "DAY_OF_MONTH" => d as i64,
        "HOUR_OF_DAY" | "CLOCK_HOUR_OF_DAY" => h as i64,
        "MINUTE_OF_HOUR" => mi as i64,
        "SECOND_OF_MINUTE" => sec as i64,
        _ => 0,
    }
}
fn dtf_format_str(vm: &mut Vm, pat: &str, t: u32) -> String {
    let cls = match vm.class_of(t) { Ok(c) => String::from(c), Err(_) => String::new() };
    let (y, mo, d, h, mi, sec) = if cls == "Ljava/time/Instant;" || cls == "Ljava/time/ZonedDateTime;" {
        let ms = if cls == "Ljava/time/ZonedDateTime;" { zdt_local_ms(vm, t) } else { instant_millis(vm, t) };
        let (y, mo, d, h, mi, s, _) = civil_from_ms(ms);
        (y, mo, d, h, mi, s)
    } else {
        let g = |f: &str, dflt: i32| match vm.get_instance_field(t, f) { Ok(Val::Int(v)) => v, _ => dflt };
        if cls == "Ljava/time/LocalTime;" {
            let (_, _, _, h, mi, s, _) = civil_from_ms(0);
            (1970, 1, 1, g("hour", h), g("minute", mi), g("second", s))
        } else if cls == "Ljava/time/LocalDateTime;" {
            (g("year", 1970), g("month", 1), g("day", 1), g("hour", 0), g("minute", 0), g("second", 0))
        } else { (g("year", 1970), g("month", 1), g("day", 1), 0, 0, 0) }
    };
    let ms_val = if cls == "Ljava/time/Instant;" { instant_millis(vm, t) } else { 0 };
    let mut out = String::new();
    let chars: Vec<char> = pat.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != '\'' { out.push(chars[i]); i += 1; }
            i += 1;
            continue;
        }
        if c == 'y' || c == 'M' || c == 'd' || c == 'H' || c == 'm' || c == 's' || c == 'h' || c == 'S' {
            let start = i;
            while i < chars.len() && chars[i] == c { i += 1; }
            let n = i - start;
            match c {
                'y' => { if n == 2 { out.push_str(&alloc::format!("{:02}", y % 100)); } else { out.push_str(&alloc::format!("{:0width$}", y, width = n)); } }
                'M' => { if n >= 3 { const N: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"]; out.push_str(N[((mo - 1).clamp(0, 11)) as usize]); } else { out.push_str(&alloc::format!("{:0width$}", mo, width = n)); } }
                'd' => { out.push_str(&alloc::format!("{:0width$}", d, width = n)); }
                'H' => { out.push_str(&alloc::format!("{:0width$}", h, width = n)); }
                'h' => { let hh = if h % 12 == 0 { 12 } else { h % 12 }; out.push_str(&alloc::format!("{:0width$}", hh, width = n)); }
                'm' => { out.push_str(&alloc::format!("{:0width$}", mi, width = n)); }
                's' => { out.push_str(&alloc::format!("{:0width$}", sec, width = n)); }
                'S' => { let frac = ms_val.rem_euclid(1000) as i32; let mut s = alloc::format!("{:03}", frac); while s.len() < n { s.push('0'); } s.truncate(n); out.push_str(&s); }
                _ => {}
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}
fn native_dtf_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = match vm.get_instance_field(args[0].as_ref(), "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("yyyy-MM-dd") };
    let t = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let out = dtf_format_str(vm, &pat, t);
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_dtf_format_to(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = match vm.get_instance_field(args[0].as_ref(), "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("yyyy-MM-dd") };
    let t = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let out = dtf_format_str(vm, &pat, t);
    let app = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if app != 0 { let sr = vm.alloc_string(&out); let _ = vm.invoke_virtual(app, "append(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Val::Ref(sr)]); }
    Ok(Val::Int(0))
}
fn native_instant_at_zone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ms = instant_millis(vm, args[0].as_ref());
    let z = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let zid = if z != 0 {
        vm.invoke_virtual(z, "getId()Ljava/lang/String;", &[]).ok()
            .and_then(|v| if let Val::Ref(r) = v { vm.str_of(r).map(String::from) } else { None })
            .unwrap_or_else(|| String::from("UTC"))
    } else { String::from("UTC") };
    zoneddt_make(vm, ms, &zid)
}
fn zoneddt_make(vm: &mut Vm, ms: i64, zid: &str) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/ZonedDateTime;")?;
    let o = vm.alloc_obj("Ljava/time/ZonedDateTime;")?;
    vm.set_instance_field(o, "millis", Val::Long(ms))?;
    let s = vm.alloc_string(zid);
    vm.set_instance_field(o, "zone", Val::Ref(s))?;
    Ok(Val::Ref(o))
}
fn zdt_offset_ms(vm: &Vm, r: u32) -> i64 {
    // Zone ids like "+02:00" / "-05:00" carry an offset; "UTC"/"Z" are zero.
    let zid = match vm.get_instance_field(r, "zone") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    parse_zone_offset_ms(&zid)
}
fn parse_zone_offset_ms(zid: &str) -> i64 {
    let b = zid.as_bytes();
    if b.len() >= 3 && (b[0] == b'+' || b[0] == b'-') {
        let sign = if b[0] == b'-' { -1 } else { 1 };
        let rest = &zid[1..];
        let (h, m) = if let Some((hh, mm)) = rest.split_once(':') {
            (hh.parse::<i64>().unwrap_or(0), mm.parse::<i64>().unwrap_or(0))
        } else if rest.len() == 4 {
            (rest[..2].parse::<i64>().unwrap_or(0), rest[2..].parse::<i64>().unwrap_or(0))
        } else { (rest.parse::<i64>().unwrap_or(0), 0) };
        return sign * (h * 3600_000 + m * 60_000);
    }
    0
}
fn zdt_local_ms(vm: &Vm, r: u32) -> i64 { instant_millis(vm, r) + zdt_offset_ms(vm, r) }
fn native_instant_plus_seconds(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_instant_make(vm, instant_millis(vm, args[0].as_ref()) + args.get(1).map(|v| v.as_long()).unwrap_or(0) * 1000)
}
fn native_instant_minus_seconds(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_instant_make(vm, instant_millis(vm, args[0].as_ref()) - args.get(1).map(|v| v.as_long()).unwrap_or(0) * 1000)
}
fn native_instant_plus_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_instant_make(vm, instant_millis(vm, args[0].as_ref()) + args.get(1).map(|v| v.as_long()).unwrap_or(0))
}
fn native_instant_minus_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_instant_make(vm, instant_millis(vm, args[0].as_ref()) - args.get(1).map(|v| v.as_long()).unwrap_or(0))
}
fn native_instant_is_before(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = instant_millis(vm, args[0].as_ref());
    let b = instant_millis(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a < b { 1 } else { 0 }))
}
fn native_instant_is_after(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = instant_millis(vm, args[0].as_ref());
    let b = instant_millis(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a > b { 1 } else { 0 }))
}
fn native_instant_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let ms = parse_iso_instant_ms(&s);
    native_instant_make(vm, ms)
}
fn parse_iso_instant_ms(s: &str) -> i64 {
    // yyyy-MM-ddTHH:mm:ss[.SSS][Z|+hh:mm]
    let t = s.trim();
    let (date, rest) = match t.split_once('T') { Some(x) => x, None => (t, "") };
    let dp: Vec<&str> = date.split('-').collect();
    if dp.len() < 3 { return 0; }
    let y: i32 = dp[0].parse().unwrap_or(1970);
    let mo: i32 = dp[1].parse().unwrap_or(1);
    let d: i32 = dp[2].parse().unwrap_or(1);
    let mut h = 0i64; let mut mi = 0i64; let mut sec = 0i64; let mut ms = 0i64; let mut off = 0i64;
    if !rest.is_empty() {
        let (time, zone) = if let Some(i) = rest.find(|c| c == 'Z' || c == '+' || c == '-') { (&rest[..i], &rest[i..]) } else { (rest, "") };
        let tp: Vec<&str> = time.split(':').collect();
        if tp.len() >= 2 { h = tp[0].parse().unwrap_or(0); mi = tp[1].parse().unwrap_or(0); }
        if tp.len() >= 3 {
            if let Some((ss, frac)) = tp[2].split_once('.') {
                sec = ss.parse().unwrap_or(0);
                let f = format!("{:0<3}", &frac[..frac.len().min(3)]);
                ms = f.parse().unwrap_or(0);
            } else { sec = tp[2].parse().unwrap_or(0); }
        }
        if !zone.is_empty() && zone != "Z" { off = parse_zone_offset_ms(zone); }
    }
    let days = days_from_civil(y, mo, d);
    days * 86_400_000 + h * 3_600_000 + mi * 60_000 + sec * 1000 + ms - off
}
fn native_zoneddt_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let ms = vm.host.wall_ms();
    zoneddt_make(vm, ms, "UTC")
}
fn native_zoneddt_now_zone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let z = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let zid = if z != 0 { vm.invoke_virtual(z, "getId()Ljava/lang/String;", &[]).ok().and_then(|v| if let Val::Ref(r) = v { vm.str_of(r).map(String::from) } else { None }).unwrap_or_else(|| String::from("UTC")) } else { String::from("UTC") };
    let ms = vm.host.wall_ms();
    zoneddt_make(vm, ms, &zid)
}
fn zdt_of_parts(vm: &mut Vm, ld: u32, lt: u32, z: u32) -> Result<Val, VmError> {
    let y = match vm.get_instance_field(ld, "year") { Ok(Val::Int(v)) => v, _ => 1970 };
    let mo = match vm.get_instance_field(ld, "month") { Ok(Val::Int(v)) => v, _ => 1 };
    let d = match vm.get_instance_field(ld, "day") { Ok(Val::Int(v)) => v, _ => 1 };
    let h = match vm.get_instance_field(lt, "hour") { Ok(Val::Int(v)) => v, _ => 0 };
    let mi = match vm.get_instance_field(lt, "minute") { Ok(Val::Int(v)) => v, _ => 0 };
    let s = match vm.get_instance_field(lt, "second") { Ok(Val::Int(v)) => v, _ => 0 };
    let zid = if z != 0 { vm.invoke_virtual(z, "getId()Ljava/lang/String;", &[]).ok().and_then(|v| if let Val::Ref(r) = v { vm.str_of(r).map(String::from) } else { None }).unwrap_or_else(|| String::from("UTC")) } else { String::from("UTC") };
    let off = parse_zone_offset_ms(&zid);
    let ms = days_from_civil(y, mo, d) * 86_400_000 + h as i64 * 3_600_000 + mi as i64 * 60_000 + s as i64 * 1000 - off;
    zoneddt_make(vm, ms, &zid)
}
fn native_zoneddt_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    zdt_of_parts(vm, args.get(0).map(|v| v.as_ref()).unwrap_or(0), args.get(1).map(|v| v.as_ref()).unwrap_or(0), args.get(2).map(|v| v.as_ref()).unwrap_or(0))
}
fn native_zoneddt_of2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ldt = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let ld = vm.invoke_virtual(ldt, "toLocalDate()Ljava/time/LocalDate;", &[])?.as_ref();
    let lt = vm.invoke_virtual(ldt, "toLocalTime()Ljava/time/LocalTime;", &[])?.as_ref();
    zdt_of_parts(vm, ld, lt, args.get(1).map(|v| v.as_ref()).unwrap_or(0))
}
fn native_zoneddt_to_instant(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_instant_make(vm, instant_millis(vm, args[0].as_ref())) }
fn native_zoneddt_to_localdate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d, _, _, _, _) = civil_from_ms(zdt_local_ms(vm, args[0].as_ref()));
    localdate_make(vm, y, mo, d)
}
fn native_zoneddt_to_localtime(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, _, _, h, mi, s, _) = civil_from_ms(zdt_local_ms(vm, args[0].as_ref()));
    localtime_make(vm, h, mi, s)
}
fn native_zoneddt_to_localdatetime(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d, h, mi, s, _) = civil_from_ms(zdt_local_ms(vm, args[0].as_ref()));
    localdt_make(vm, y, mo, d, h, mi, s)
}
fn native_zoneddt_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).0)) }
fn native_zoneddt_month(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).1)) }
fn native_zoneddt_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).2)) }
fn native_zoneddt_hour(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).3)) }
fn native_zoneddt_minute(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).4)) }
fn native_zoneddt_second(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).5)) }
fn native_zoneddt_day_of_week(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let wd = civil_from_ms(zdt_local_ms(vm, args[0].as_ref())).6; // 0=Sunday
    let iso = if wd == 0 { 7 } else { wd };
    let o = vm.alloc_obj("Ljava/time/DayOfWeek;")?;
    vm.set_instance_field(o, "value", Val::Int(iso))?;
    Ok(Val::Ref(o))
}
fn native_zoneddt_get_zone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let zid = match vm.get_instance_field(args[0].as_ref(), "zone") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("UTC") };
    let zs = vm.alloc_string(&zid);
    native_zoneid_of(vm, &[Val::Ref(zs)])
}
fn zdt_add(vm: &mut Vm, args: &[Val], delta_ms: i64) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let ms = instant_millis(vm, r) + delta_ms;
    let zid = match vm.get_instance_field(r, "zone") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("UTC") };
    zoneddt_make(vm, ms, &zid)
}
fn native_zoneddt_plus_days(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { zdt_add(vm, args, args.get(1).map(|v| v.as_long()).unwrap_or(0) * 86_400_000) }
fn native_zoneddt_minus_days(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { zdt_add(vm, args, -args.get(1).map(|v| v.as_long()).unwrap_or(0) * 86_400_000) }
fn native_zoneddt_plus_hours(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { zdt_add(vm, args, args.get(1).map(|v| v.as_long()).unwrap_or(0) * 3_600_000) }
fn native_zoneddt_plus_minutes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { zdt_add(vm, args, args.get(1).map(|v| v.as_long()).unwrap_or(0) * 60_000) }
fn native_zoneddt_plus_seconds(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { zdt_add(vm, args, args.get(1).map(|v| v.as_long()).unwrap_or(0) * 1000) }
fn native_zoneddt_with_zone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let z = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let zid = if z != 0 { vm.invoke_virtual(z, "getId()Ljava/lang/String;", &[]).ok().and_then(|v| if let Val::Ref(r) = v { vm.str_of(r).map(String::from) } else { None }).unwrap_or_else(|| String::from("UTC")) } else { String::from("UTC") };
    zoneddt_make(vm, instant_millis(vm, args[0].as_ref()), &zid)
}
fn native_zoneddt_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (y, mo, d, h, mi, s, _) = civil_from_ms(zdt_local_ms(vm, r));
    let zid = match vm.get_instance_field(r, "zone") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("UTC") };
    let out = if zid == "UTC" || zid == "Z" { alloc::format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, mi, s) } else { alloc::format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}", y, mo, d, h, mi, s, zid) };
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn localdt_make(vm: &mut Vm, y: i32, mo: i32, d: i32, h: i32, mi: i32, s: i32) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/LocalDateTime;")?;
    let o = vm.alloc_obj("Ljava/time/LocalDateTime;")?;
    vm.set_instance_field(o, "year", Val::Int(y))?;
    vm.set_instance_field(o, "month", Val::Int(mo))?;
    vm.set_instance_field(o, "day", Val::Int(d))?;
    vm.set_instance_field(o, "hour", Val::Int(h))?;
    vm.set_instance_field(o, "minute", Val::Int(mi))?;
    vm.set_instance_field(o, "second", Val::Int(s))?;
    Ok(Val::Ref(o))
}
fn native_ldt_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d, h, mi, s, _) = civil_from_ms(vm.host.wall_ms());
    localdt_make(vm, y, mo, d, h, mi, s)
}
fn native_ldt_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    localdt_make(vm, args.get(0).map(|v| v.as_int()).unwrap_or(1970), args.get(1).map(|v| v.as_int()).unwrap_or(1), args.get(2).map(|v| v.as_int()).unwrap_or(1), args.get(3).map(|v| v.as_int()).unwrap_or(0), args.get(4).map(|v| v.as_int()).unwrap_or(0), args.get(5).map(|v| v.as_int()).unwrap_or(0))
}
fn native_ldt_of2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ld = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let lt = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let y = match vm.get_instance_field(ld, "year") { Ok(Val::Int(v)) => v, _ => 1970 };
    let mo = match vm.get_instance_field(ld, "month") { Ok(Val::Int(v)) => v, _ => 1 };
    let d = match vm.get_instance_field(ld, "day") { Ok(Val::Int(v)) => v, _ => 1 };
    let h = match vm.get_instance_field(lt, "hour") { Ok(Val::Int(v)) => v, _ => 0 };
    let mi = match vm.get_instance_field(lt, "minute") { Ok(Val::Int(v)) => v, _ => 0 };
    let s = match vm.get_instance_field(lt, "second") { Ok(Val::Int(v)) => v, _ => 0 };
    localdt_make(vm, y, mo, d, h, mi, s)
}
fn native_ldt_to_localdate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let y = match vm.get_instance_field(r, "year") { Ok(Val::Int(v)) => v, _ => 1970 };
    let mo = match vm.get_instance_field(r, "month") { Ok(Val::Int(v)) => v, _ => 1 };
    let d = match vm.get_instance_field(r, "day") { Ok(Val::Int(v)) => v, _ => 1 };
    localdate_make(vm, y, mo, d)
}
fn native_ldt_to_localtime(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let h = match vm.get_instance_field(r, "hour") { Ok(Val::Int(v)) => v, _ => 0 };
    let mi = match vm.get_instance_field(r, "minute") { Ok(Val::Int(v)) => v, _ => 0 };
    let s = match vm.get_instance_field(r, "second") { Ok(Val::Int(v)) => v, _ => 0 };
    localtime_make(vm, h, mi, s)
}
fn native_ldt_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "year") { Ok(Val::Int(v)) => v, _ => 1970 })) }
fn native_ldt_month(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "month") { Ok(Val::Int(v)) => v, _ => 1 })) }
fn native_ldt_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "day") { Ok(Val::Int(v)) => v, _ => 1 })) }
fn native_ldt_hour(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "hour") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_ldt_minute(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "minute") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_ldt_second(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "second") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_ldt_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let g = |f: &str, d: i32| match vm.get_instance_field(r, f) { Ok(Val::Int(v)) => v, _ => d };
    let out = alloc::format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", g("year", 1970), g("month", 1), g("day", 1), g("hour", 0), g("minute", 0), g("second", 0));
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn localtime_make(vm: &mut Vm, h: i32, mi: i32, s: i32) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/LocalTime;")?;
    let o = vm.alloc_obj("Ljava/time/LocalTime;")?;
    vm.set_instance_field(o, "hour", Val::Int(h))?;
    vm.set_instance_field(o, "minute", Val::Int(mi))?;
    vm.set_instance_field(o, "second", Val::Int(s))?;
    Ok(Val::Ref(o))
}
fn native_lt_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    localtime_make(vm, args.get(0).map(|v| v.as_int()).unwrap_or(0), args.get(1).map(|v| v.as_int()).unwrap_or(0), args.get(2).map(|v| v.as_int()).unwrap_or(0))
}
fn native_lt_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let (_, _, _, h, mi, s, _) = civil_from_ms(vm.host.wall_ms());
    localtime_make(vm, h, mi, s)
}
fn native_lt_hour(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "hour") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_lt_minute(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "minute") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_lt_second(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(match vm.get_instance_field(args[0].as_ref(), "second") { Ok(Val::Int(v)) => v, _ => 0 })) }
fn native_lt_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let g = |f: &str| match vm.get_instance_field(r, f) { Ok(Val::Int(v)) => v, _ => 0 };
    let out = alloc::format!("{:02}:{:02}:{:02}", g("hour"), g("minute"), g("second"));
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_zoneid_get_display_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "id") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => { let s = vm.alloc_string("UTC"); Ok(Val::Ref(s)) } }
}
fn native_zoneid_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref();
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if b == 0 { return Ok(Val::Int(0)); }
    let ia = match vm.get_instance_field(a, "id") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    let ib = match vm.get_instance_field(b, "id") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    Ok(Val::Int(if ia == ib { 1 } else { 0 }))
}
fn native_zoneid_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = match vm.get_instance_field(args[0].as_ref(), "id") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() };
    Ok(Val::Int(s.bytes().fold(0i32, |h, b| h.wrapping_mul(31).wrapping_add(b as i32))))
}
fn native_zoneid_available(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/util/HashSet;")?;
    let _ = vm.invoke_virtual(r, "<init>()V", &[]);
    for z in ["UTC", "GMT", "Etc/UTC"] {
        let s = vm.alloc_string(z);
        let _ = vm.invoke_virtual(r, "add(Ljava/lang/Object;)Z", &[Val::Ref(s)]);
    }
    Ok(Val::Ref(r))
}
fn native_instant_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let ms = vm.host.wall_ms();
    native_instant_make(vm, ms)
}
fn native_instant_make(vm: &mut Vm, ms: i64) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/Instant;")?;
    let o = vm.alloc_obj("Ljava/time/Instant;")?;
    vm.set_instance_field(o, "millis", Val::Long(ms))?;
    Ok(Val::Ref(o))
}
fn native_instant_of_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_instant_make(vm, args.get(0).map(|v| v.as_long()).unwrap_or(0))
}
fn instant_millis(vm: &Vm, r: u32) -> i64 {
    match vm.get_instance_field(r, "millis") { Ok(Val::Long(v)) => v, Ok(Val::Int(v)) => v as i64, _ => 0 }
}
fn native_instant_to_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(instant_millis(vm, args[0].as_ref()))) }
fn native_instant_epoch_second(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Long(instant_millis(vm, args[0].as_ref()).div_euclid(1000))) }
fn native_instant_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ms = instant_millis(vm, args[0].as_ref());
    let (y, mo, d, h, mi, sec, _) = civil_from_ms(ms);
    let s = alloc::format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, mi, sec);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_instant_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_ref(); let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if b == 0 { return Ok(Val::Int(0)); }
    Ok(Val::Int(if instant_millis(vm, a) == instant_millis(vm, b) { 1 } else { 0 }))
}
fn native_instant_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(instant_millis(vm, args[0].as_ref()) as i32)) }
fn native_instant_compare(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = instant_millis(vm, args[0].as_ref());
    let b = instant_millis(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_clock_system_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/Clock;")?;
    let o = vm.alloc_obj("Ljava/time/Clock;")?;
    let ms = vm.host.wall_ms();
    vm.set_instance_field(o, "millis", Val::Long(ms))?;
    Ok(Val::Ref(o))
}
fn native_clock_fixed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/time/Clock;")?;
    let o = vm.alloc_obj("Ljava/time/Clock;")?;
    let ms = instant_millis(vm, args.get(0).map(|v| v.as_ref()).unwrap_or(0));
    vm.set_instance_field(o, "millis", Val::Long(ms))?;
    Ok(Val::Ref(o))
}
fn native_clock_millis(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "millis") { Ok(Val::Long(v)) => Ok(Val::Long(v)), _ => Ok(Val::Long(vm.host.wall_ms())) }
}
fn native_clock_instant(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let ms = match vm.get_instance_field(args[0].as_ref(), "millis") { Ok(Val::Long(v)) => v, _ => vm.host.wall_ms() };
    native_instant_make(vm, ms)
}
fn native_clock_get_zone(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { native_zoneid_system_default(vm, &[]) }
fn native_month_make(vm: &mut Vm, m: i32) -> Result<Val, VmError> {
    let v = ((m - 1).rem_euclid(12)) + 1;
    vm.ensure_hierarchy("Ljava/time/Month;")?;
    let o = vm.alloc_obj("Ljava/time/Month;")?;
    vm.set_instance_field(o, "value", Val::Int(v))?;
    Ok(Val::Ref(o))
}
fn native_month_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_month_make(vm, args.get(0).map(|v| v.as_int()).unwrap_or(1)) }
fn native_month_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Int(v)) => Ok(Val::Int(v)), _ => Ok(Val::Int(1)) }
}
fn native_month_display_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Int(v)) => v, _ => 1 };
    const NAMES: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"];
    let s = NAMES[(v - 1).clamp(0, 11) as usize];
    let r = vm.alloc_string(s); Ok(Val::Ref(r))
}
fn localdate_make(vm: &mut Vm, y: i32, m: i32, d: i32) -> Result<Val, VmError> {
    let (y2, m2, d2) = normalize_ymd(y, m, d);
    vm.ensure_hierarchy("Ljava/time/LocalDate;")?;
    let o = vm.alloc_obj("Ljava/time/LocalDate;")?;
    vm.set_instance_field(o, "year", Val::Int(y2))?;
    vm.set_instance_field(o, "month", Val::Int(m2))?;
    vm.set_instance_field(o, "day", Val::Int(d2))?;
    Ok(Val::Ref(o))
}
fn normalize_ymd(y: i32, m: i32, d: i32) -> (i32, i32, i32) {
    let mut y = y as i64;
    let mut m = m as i64;
    // normalize month into 1..12
    let mo = (m - 1).rem_euclid(12) + 1;
    y += (m - mo).div_euclid(12);
    m = mo;
    let days = days_from_civil(y as i32, m as i32, 1) + (d as i64 - 1);
    let (yy, mm, dd) = civil_from_days(days);
    (yy, mm, dd)
}
fn localdate_ymd(vm: &Vm, r: u32) -> (i32, i32, i32) {
    let y = match vm.get_instance_field(r, "year") { Ok(Val::Int(v)) => v, _ => 1970 };
    let m = match vm.get_instance_field(r, "month") { Ok(Val::Int(v)) => v, _ => 1 };
    let d = match vm.get_instance_field(r, "day") { Ok(Val::Int(v)) => v, _ => 1 };
    (y, m, d)
}
fn localdate_days(vm: &Vm, r: u32) -> i64 {
    let (y, m, d) = localdate_ymd(vm, r);
    days_from_civil(y, m, d)
}
fn native_localdate_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let y = args.get(0).map(|v| v.as_int()).unwrap_or(1970);
    let m = args.get(1).map(|v| v.as_int()).unwrap_or(1);
    let d = args.get(2).map(|v| v.as_int()).unwrap_or(1);
    localdate_make(vm, y, m, d)
}
fn native_localdate_now(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let ms = vm.host.wall_ms();
    let (y, mo, d, _, _, _, _) = civil_from_ms(ms);
    localdate_make(vm, y, mo, d)
}
fn native_localdate_now_clock(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let clk = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let ms = if clk != 0 {
        match vm.get_instance_field(clk, "millis") { Ok(Val::Long(v)) => v, _ => vm.host.wall_ms() }
    } else { vm.host.wall_ms() };
    let (y, mo, d, _, _, _, _) = civil_from_ms(ms);
    localdate_make(vm, y, mo, d)
}
fn native_localdate_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let parts: Vec<i32> = s.split('-').filter_map(|p| p.parse::<i32>().ok()).collect();
    if parts.len() >= 3 { localdate_make(vm, parts[0], parts[1], parts[2]) } else { localdate_make(vm, 1970, 1, 1) }
}
fn native_localdate_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(localdate_ymd(vm, args[0].as_ref()).0)) }
fn native_localdate_month_value(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(localdate_ymd(vm, args[0].as_ref()).1)) }
fn native_localdate_month(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_month_make(vm, localdate_ymd(vm, args[0].as_ref()).1) }
fn native_localdate_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(localdate_ymd(vm, args[0].as_ref()).2)) }
fn native_localdate_day_of_week(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // days_from_civil: 1970-01-01 = Thursday (ISO 4). Monday=1..Sunday=7.
    let days = localdate_days(vm, args[0].as_ref());
    native_dayofweek_make(vm, (((days + 3).rem_euclid(7)) + 1) as i32)
}
fn localdate_fields(vm: &Vm, r: u32) -> (i32, i32, i32) {
    let y = match vm.get_instance_field(r, "year") { Ok(Val::Int(v)) => v, _ => 1970 };
    let m = match vm.get_instance_field(r, "month") { Ok(Val::Int(v)) => v, _ => 1 };
    let d = match vm.get_instance_field(r, "day") { Ok(Val::Int(v)) => v, _ => 1 };
    (y, m, d)
}
fn native_localdate_format(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let fmt = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let pat = if fmt != 0 { match vm.get_instance_field(fmt, "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::from("yyyy-MM-dd") } } else { String::from("yyyy-MM-dd") };
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let (y, mo, d) = (y, mo, d);
    let mut out = String::new();
    let chars: Vec<char> = pat.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' { i += 1; while i < chars.len() && chars[i] != '\'' { out.push(chars[i]); i += 1; } i += 1; continue; }
        if c == 'y' || c == 'M' || c == 'd' || c == 'E' || c == 'u' {
            let st = i; while i < chars.len() && chars[i] == c { i += 1; }
            let n = i - st;
            match c {
                'y' => { if n == 2 { out.push_str(&alloc::format!("{:02}", y % 100)); } else { out.push_str(&alloc::format!("{:0width$}", y, width = n)); } }
                'M' => { if n >= 3 { const N: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"]; out.push_str(N[((mo - 1).clamp(0, 11)) as usize]); } else { out.push_str(&alloc::format!("{:0width$}", mo, width = n)); } }
                'd' => { out.push_str(&alloc::format!("{:0width$}", d, width = n)); }
                'E' | 'u' => { let wd = (days_from_civil(y, mo, d) + 4).rem_euclid(7); let iso = if wd == 0 { 7 } else { wd }; if c == 'u' { out.push_str(&alloc::format!("{}", iso)); } else { const W: [&str; 7] = ["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"]; out.push_str(W[wd as usize]); } }
                _ => {}
            }
            continue;
        }
        out.push(c); i += 1;
    }
    let sr = vm.alloc_string(&out); Ok(Val::Ref(sr))
}
fn native_localdate_at_start_of_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    localdt_make(vm, y, mo, d, 0, 0, 0)
}
fn native_localdate_at_start_of_day_zone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let z = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let zid = if z != 0 { vm.invoke_virtual(z, "getId()Ljava/lang/String;", &[]).ok().and_then(|v| if let Val::Ref(r) = v { vm.str_of(r).map(String::from) } else { None }).unwrap_or_else(|| String::from("UTC")) } else { String::from("UTC") };
    let off = parse_zone_offset_ms(&zid);
    let ms = days_from_civil(y, mo, d) * 86_400_000 - off;
    zoneddt_make(vm, ms, &zid)
}
fn native_localdate_at_time(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    localdt_make(vm, y, mo, d, args.get(1).map(|v| v.as_int()).unwrap_or(0), args.get(2).map(|v| v.as_int()).unwrap_or(0), args.get(3).map(|v| v.as_int()).unwrap_or(0))
}
fn native_localdate_at_time_lt(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let lt = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let h = match vm.get_instance_field(lt, "hour") { Ok(Val::Int(v)) => v, _ => 0 };
    let mi = match vm.get_instance_field(lt, "minute") { Ok(Val::Int(v)) => v, _ => 0 };
    let s = match vm.get_instance_field(lt, "second") { Ok(Val::Int(v)) => v, _ => 0 };
    localdt_make(vm, y, mo, d, h, mi, s)
}
fn native_localdate_minus_weeks(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let (y2, m2, d2) = normalize_ymd(y, mo, d - (args.get(1).map(|v| v.as_long()).unwrap_or(0) * 7) as i32);
    localdate_make(vm, y2, m2, d2)
}
fn native_localdate_minus_years(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let (y2, m2, d2) = normalize_ymd(y - args.get(1).map(|v| v.as_long()).unwrap_or(0) as i32, mo, d);
    localdate_make(vm, y2, m2, d2)
}
fn native_localdate_plus_years(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let (y2, m2, d2) = normalize_ymd(y + args.get(1).map(|v| v.as_long()).unwrap_or(0) as i32, mo, d);
    localdate_make(vm, y2, m2, d2)
}
fn native_localdate_day_of_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    let jan1 = days_from_civil(y, 1, 1);
    let cur = days_from_civil(y, mo, d);
    Ok(Val::Int((cur - jan1 + 1) as i32))
}
fn native_localdate_to_epoch_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, d) = localdate_fields(vm, args[0].as_ref());
    Ok(Val::Long(days_from_civil(y, mo, d)))
}
fn native_localdate_is_leap_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, _, _) = localdate_fields(vm, args[0].as_ref());
    Ok(Val::Int(if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 1 } else { 0 }))
}
fn native_localdate_length_of_month(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, mo, _) = localdate_fields(vm, args[0].as_ref());
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let n = match mo { 1|3|5|7|8|10|12 => 31, 4|6|9|11 => 30, 2 => if leap { 29 } else { 28 }, _ => 30 };
    Ok(Val::Int(n))
}
fn native_localdate_of_epoch_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let days = args.get(0).map(|v| v.as_long()).unwrap_or(0);
    let ms = days * 86_400_000;
    let (y, mo, d, _, _, _, _) = civil_from_ms(ms);
    localdate_make(vm, y, mo, d)
}
fn native_localdate_plus_days(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let days = localdate_days(vm, args[0].as_ref()) + args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let (y, m, d) = civil_from_days(days);
    localdate_make(vm, y, m, d)
}
fn native_localdate_minus_days(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let days = localdate_days(vm, args[0].as_ref()) - args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let (y, m, d) = civil_from_days(days);
    localdate_make(vm, y, m, d)
}
fn native_localdate_plus_weeks(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let days = localdate_days(vm, args[0].as_ref()) + args.get(1).map(|v| v.as_long()).unwrap_or(0) * 7;
    let (y, m, d) = civil_from_days(days);
    localdate_make(vm, y, m, d)
}
fn native_localdate_plus_months(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, m, d) = localdate_ymd(vm, args[0].as_ref());
    let mm = (m as i64) + args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let y2 = y as i64 + (mm - 1).div_euclid(12);
    let m2 = (mm - 1).rem_euclid(12) + 1;
    let (ny, nm, nd) = normalize_ymd(y2 as i32, m2 as i32, d);
    localdate_make(vm, ny, nm, nd)
}
fn native_localdate_minus_months(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, m, d) = localdate_ymd(vm, args[0].as_ref());
    let mm = (m as i64) - args.get(1).map(|v| v.as_long()).unwrap_or(0);
    let y2 = y as i64 + (mm - 1).div_euclid(12);
    let m2 = (mm - 1).rem_euclid(12) + 1;
    let (ny, nm, nd) = normalize_ymd(y2 as i32, m2 as i32, d);
    localdate_make(vm, ny, nm, nd)
}
fn native_localdate_with_day(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, m, _) = localdate_ymd(vm, args[0].as_ref());
    localdate_make(vm, y, m, args.get(1).map(|v| v.as_int()).unwrap_or(1))
}
fn native_localdate_with_year(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (_, m, d) = localdate_ymd(vm, args[0].as_ref());
    localdate_make(vm, args.get(1).map(|v| v.as_int()).unwrap_or(1970), m, d)
}
fn native_localdate_with_month(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, _, d) = localdate_ymd(vm, args[0].as_ref());
    localdate_make(vm, y, args.get(1).map(|v| v.as_int()).unwrap_or(1), d)
}
fn native_localdate_with_adjuster(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args.get(0).copied().unwrap_or(Val::Ref(0));
    let adj = args.get(1).copied().unwrap_or(Val::Ref(0)).as_ref();
    if adj != 0 {
        if let Ok(r) = vm.invoke_virtual(adj, "adjustInto(Ljava/time/temporal/Temporal;)Ljava/time/temporal/Temporal;", &[recv]) {
            let rr = r.as_ref();
            if rr != 0 {
                if let Ok(cls) = vm.class_of(rr) {
                    if cls == "Ljava/time/LocalDate;" { return Ok(r); }
                }
            }
        }
    }
    Ok(recv)
}
fn native_localdate_compare(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = localdate_days(vm, args[0].as_ref());
    let b = localdate_days(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}
fn native_localdate_compare_obj(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_localdate_compare(vm, args) }
fn native_localdate_is_after(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = localdate_days(vm, args[0].as_ref());
    let b = localdate_days(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a > b { 1 } else { 0 }))
}
fn native_localdate_is_before(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = localdate_days(vm, args[0].as_ref());
    let b = localdate_days(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a < b { 1 } else { 0 }))
}
fn native_localdate_is_equal(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = localdate_days(vm, args[0].as_ref());
    let b = localdate_days(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn native_localdate_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if b == 0 { return Ok(Val::Int(0)); }
    let cls = vm.class_of(b).map(String::from).unwrap_or_default();
    if cls != "Ljava/time/LocalDate;" { return Ok(Val::Int(0)); }
    Ok(Val::Int(if localdate_days(vm, args[0].as_ref()) == localdate_days(vm, b) { 1 } else { 0 }))
}
fn native_localdate_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, m, d) = localdate_ymd(vm, args[0].as_ref());
    Ok(Val::Int(y.wrapping_mul(31).wrapping_add(m).wrapping_mul(31).wrapping_add(d)))
}
fn native_localdate_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let (y, m, d) = localdate_ymd(vm, args[0].as_ref());
    let s = alloc::format!("{:04}-{:02}-{:02}", y, m, d);
    let r = vm.alloc_string(&s); Ok(Val::Ref(r))
}
fn native_dayofweek_display_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let v = match vm.get_instance_field(args[0].as_ref(), "value") { Ok(Val::Int(v)) => v, _ => 1 };
    const NAMES: [&str; 7] = ["Monday","Tuesday","Wednesday","Thursday","Friday","Saturday","Sunday"];
    let s = NAMES[((v - 1).rem_euclid(7)) as usize];
    let r = vm.alloc_string(s); Ok(Val::Ref(r))
}

fn native_throwable_init_noop_void(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_breakiterator_make(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    vm.ensure_hierarchy("Ljava/text/BreakIterator;")?;
    let o = vm.alloc_obj("Ljava/text/BreakIterator;")?;
    let s = vm.alloc_string("");
    vm.set_instance_field(o, "text", Val::Ref(s))?;
    vm.set_instance_field(o, "pos", Val::Int(0))?;
    Ok(Val::Ref(o))
}
fn bi_text_len(vm: &Vm, r: u32) -> i32 {
    match vm.get_instance_field(r, "text") { Ok(Val::Ref(t)) if t != 0 => vm.str_of(t).map(|s| s.chars().count() as i32).unwrap_or(0), _ => 0 }
}
fn native_breakiterator_set_text(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let t = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sr = if vm.str_of(t.as_ref()).is_some() { t } else { Val::Ref(vm.alloc_string("")) };
    vm.set_instance_field(r, "text", sr)?;
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_breakiterator_current(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "pos") { Ok(Val::Int(v)) => Ok(Val::Int(v)), _ => Ok(Val::Int(0)) }
}
fn native_breakiterator_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    vm.set_instance_field(r, "pos", Val::Int(0))?;
    Ok(Val::Int(0))
}
fn native_breakiterator_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let len = bi_text_len(vm, r);
    vm.set_instance_field(r, "pos", Val::Int(len))?;
    Ok(Val::Int(len))
}
// BreakIterator.DONE: next()/previous()/following()/preceding() return -1 when
// there is no boundary left.  (Returning len+1 here made callers that loop
// `while ((p = it.next()) != DONE)` spin forever.)
fn native_breakiterator_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let len = bi_text_len(vm, r);
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    if pos >= len {
        return Ok(Val::Int(-1));
    }
    let np = pos + 1;
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    Ok(Val::Int(np))
}
fn native_breakiterator_next_n(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let n = args.get(1).map(|v| v.as_int()).unwrap_or(1);
    let len = bi_text_len(vm, r);
    let mut pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    if n > 0 {
        for _ in 0..n {
            if pos >= len {
                return Ok(Val::Int(-1));
            }
            pos += 1;
        }
    } else if n < 0 {
        for _ in 0..(-n) {
            if pos <= 0 {
                return Ok(Val::Int(-1));
            }
            pos -= 1;
        }
    }
    vm.set_instance_field(r, "pos", Val::Int(pos))?;
    Ok(Val::Int(pos))
}
fn native_breakiterator_previous(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => 0 };
    if pos <= 0 {
        return Ok(Val::Int(-1));
    }
    let np = pos - 1;
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    Ok(Val::Int(np))
}
fn native_breakiterator_is_boundary(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let off = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let len = bi_text_len(vm, r);
    Ok(Val::Int(if off == 0 || off == len { 1 } else { 0 }))
}
fn native_breakiterator_following(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let off = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    let len = bi_text_len(vm, r);
    if off >= len {
        return Ok(Val::Int(-1));
    }
    let np = if off < 0 { 0 } else { off + 1 };
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    Ok(Val::Int(np))
}
fn native_breakiterator_preceding(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let off = args.get(1).map(|v| v.as_int()).unwrap_or(0);
    if off <= 0 {
        return Ok(Val::Int(-1));
    }
    let np = off - 1;
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    Ok(Val::Int(np))
}
fn native_breakiterator_clone(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let o = vm.alloc_obj("Ljava/text/BreakIterator;")?;
    let t = vm.get_instance_field(r, "text").unwrap_or(Val::Ref(0));
    let pos = vm.get_instance_field(r, "pos").unwrap_or(Val::Int(0));
    vm.set_instance_field(o, "text", t)?;
    vm.set_instance_field(o, "pos", pos)?;
    Ok(Val::Ref(o))
}

fn ct_units(text: &str) -> Vec<char> { text.chars().collect() }
fn native_scip_set(vm: &mut Vm, args: &[Val], begin: i32, end: i32, pos: i32) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let t = args.get(1).copied().unwrap_or(Val::Ref(0));
    let sr = if vm.str_of(t.as_ref()).is_some() { t } else { Val::Ref(vm.alloc_string("")) };
    vm.set_instance_field(r, "text", sr)?;
    vm.set_instance_field(r, "begin", Val::Int(begin))?;
    vm.set_instance_field(r, "end", Val::Int(end))?;
    vm.set_instance_field(r, "pos", Val::Int(pos))?;
    Ok(Val::Int(0))
}
fn native_scip_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let t = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = vm.str_of(t).map(|s| s.chars().count() as i32).unwrap_or(0);
    native_scip_set(vm, args, 0, len, 0)
}
fn native_scip_init_idx(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let t = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let len = vm.str_of(t).map(|s| s.chars().count() as i32).unwrap_or(0);
    let idx = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    native_scip_set(vm, args, 0, len, idx)
}
fn native_scip_init_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let begin = args.get(2).map(|v| v.as_int()).unwrap_or(0);
    let end = args.get(3).map(|v| v.as_int()).unwrap_or(0);
    let _ = args.get(1);
    native_scip_set(vm, args, begin, end, begin)
}
fn cti_info(vm: &Vm, r: u32) -> (Vec<char>, i32, i32, i32) {
    let text = match vm.get_instance_field(r, "text") { Ok(Val::Ref(t)) if t != 0 => vm.str_of(t).map(String::from).unwrap_or_default(), _ => String::new() };
    let chars = ct_units(&text);
    let len = chars.len() as i32;
    let begin = match vm.get_instance_field(r, "begin") { Ok(Val::Int(v)) => v, _ => 0 };
    let end = match vm.get_instance_field(r, "end") { Ok(Val::Int(v)) => v, _ => len };
    let pos = match vm.get_instance_field(r, "pos") { Ok(Val::Int(v)) => v, _ => begin };
    (chars, begin, end, pos)
}
fn native_cti_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, _) = cti_info(vm, r);
    vm.set_instance_field(r, "pos", Val::Int(begin))?;
    let ch = chars.get(begin.max(0) as usize).copied().unwrap_or('\u{ffff}');
    Ok(Val::Int(ch as i32))
}
fn native_cti_last(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, _) = cti_info(vm, r);
    let np = (end - 1).max(begin - 1);
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    let ch = if np >= begin { chars.get(np as usize).copied().unwrap_or('\u{ffff}') } else { '\u{ffff}' };
    Ok(Val::Int(ch as i32))
}
fn native_cti_current(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, pos) = cti_info(vm, r);
    let ch = if pos >= begin && pos < end { chars.get(pos as usize).copied().unwrap_or('\u{ffff}') } else { '\u{ffff}' };
    Ok(Val::Int(ch as i32))
}
fn native_cti_next(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, pos) = cti_info(vm, r);
    let np = pos + 1;
    if np >= end { vm.set_instance_field(r, "pos", Val::Int(end))?; return Ok(Val::Int('\u{ffff}' as i32)); }
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    let ch = chars.get(np as usize).copied().unwrap_or('\u{ffff}');
    Ok(Val::Int(ch as i32))
}
fn native_cti_previous(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, pos) = cti_info(vm, r);
    let np = pos - 1;
    if np < begin { vm.set_instance_field(r, "pos", Val::Int(begin))?; return Ok(Val::Int('\u{ffff}' as i32)); }
    vm.set_instance_field(r, "pos", Val::Int(np))?;
    let ch = chars.get(np as usize).copied().unwrap_or('\u{ffff}');
    Ok(Val::Int(ch as i32))
}
fn native_cti_begin(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let (_, b, _, _) = cti_info(vm, args[0].as_ref()); Ok(Val::Int(b)) }
fn native_cti_end(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let (_, _, e, _) = cti_info(vm, args[0].as_ref()); Ok(Val::Int(e)) }
fn native_cti_index(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let (_, _, _, p) = cti_info(vm, args[0].as_ref()); Ok(Val::Int(p)) }
fn native_cti_set_index(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (chars, begin, end, _) = cti_info(vm, r);
    let mut idx = args.get(1).map(|v| v.as_int()).unwrap_or(begin);
    if idx < begin { idx = begin; } else if idx > end { idx = end; }
    if idx == end { vm.set_instance_field(r, "pos", Val::Int(end))?; return Ok(Val::Int('\u{ffff}' as i32)); }
    vm.set_instance_field(r, "pos", Val::Int(idx))?;
    let ch = chars.get(idx as usize).copied().unwrap_or('\u{ffff}');
    Ok(Val::Int(ch as i32))
}

// ---- java.io.ObjectStreamField ----
fn osf_set(vm: &mut Vm, r: u32, name: Val, typ: Val, type_str: Val) {
    let _ = vm.set_instance_field(r, "name", name);
    let _ = vm.set_instance_field(r, "type", typ);
    let _ = vm.set_instance_field(r, "typeString", type_str);
}
fn native_osf_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let name = args.get(1).copied().unwrap_or(Val::Ref(0));
    let typ = args.get(2).copied().unwrap_or(Val::Ref(0));
    let mut ts = String::new();
    if let Some(d) = vm.class_obj_desc(typ.as_ref()) { ts = d; }
    let tstr = vm.alloc_string(&ts);
    osf_set(vm, r, name, typ, Val::Ref(tstr));
    Ok(Val::Int(0))
}
fn native_osf_init4(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_osf_init(vm, args) }
fn native_osf_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let name = args.get(1).copied().unwrap_or(Val::Ref(0));
    let tstr = args.get(2).copied().unwrap_or(Val::Ref(0));
    osf_set(vm, r, name, Val::Ref(0), tstr);
    Ok(Val::Int(0))
}
fn native_osf_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "name") { Ok(Val::Ref(r)) if r != 0 => Val::Ref(r), _ => Val::Ref(vm.alloc_string("")) })
}
fn native_osf_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    Ok(match vm.get_instance_field(args[0].as_ref(), "type") { Ok(v @ Val::Ref(r)) if r != 0 => v, _ => Val::Ref(0) })
}
fn native_osf_compare(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = match vm.get_instance_field(args[0].as_ref(), "name") { Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(), _ => String::new() };
    let b = match vm.get_instance_field(args.get(1).map(|v| v.as_ref()).unwrap_or(0), "name") { Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(), _ => String::new() };
    Ok(Val::Int(if a < b { -1 } else if a > b { 1 } else { 0 }))
}

pub fn native_map_first_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, _vals, size) = map_arrays(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "")); }
    if let ObjData::Array(ref a) = vm.obj(keys)?.data { return Ok(a[0]); }
    Ok(Val::Ref(0))
}
pub fn native_map_last_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let (keys, _vals, size) = map_arrays(vm, r);
    if size <= 0 { return Err(vm.make_exception("Ljava/util/NoSuchElementException;", "")); }
    if let ObjData::Array(ref a) = vm.obj(keys)?.data { return Ok(a[(size - 1) as usize]); }
    Ok(Val::Ref(0))
}

fn native_nf_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let t = s.trim().replace(',', "");
    if let Ok(v) = t.parse::<i64>() {
        let o = vm.alloc_obj("Ljava/lang/Long;")?;
        vm.set_instance_field(o, "value", Val::Long(v))?;
        return Ok(Val::Ref(o));
    }
    let d = t.parse::<f64>().unwrap_or(0.0);
    let o = vm.alloc_obj("Ljava/lang/Double;")?;
    vm.set_instance_field(o, "value", Val::Double(d))?;
    Ok(Val::Ref(o))
}

fn native_new_enumset(vm: &mut Vm, elems: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/EnumSet;")?;
    native_set_init(vm, &[Val::Ref(o)])?;
    for e in elems {
        if e.as_ref() != 0 { let _ = vm.invoke_virtual(o, "add(Ljava/lang/Object;)Z", &[*e]); }
    }
    Ok(Val::Ref(o))
}
fn native_enumset_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    native_new_enumset(vm, args)
}
fn native_enumset_of_varargs(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut elems: Vec<Val> = Vec::new();
    if let Some(first) = args.get(0) { if first.as_ref() != 0 { elems.push(*first); } }
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if arr != 0 {
        if let Ok(ObjData::Array(ref v)) = vm.obj(arr).map(|o| &o.data) {
            for e in v { if e.as_ref() != 0 { elems.push(*e); } }
        }
    }
    native_new_enumset(vm, &elems)
}
fn native_enumset_copy_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let src = args.get(0).copied().unwrap_or(Val::Ref(0));
    if src.as_ref() == 0 { return native_new_enumset(vm, &[]); }
    let it = vm.invoke_virtual(src.as_ref(), "iterator()Ljava/util/Iterator;", &[])?;
    let mut elems: Vec<Val> = Vec::new();
    if let Val::Ref(itp) = it {
        if itp != 0 {
            for _ in 0..4096 {
                let has = vm.invoke_virtual(itp, "hasNext()Z", &[]).map(|v| v.as_int() != 0).unwrap_or(false);
                if !has { break; }
                let v = vm.invoke_virtual(itp, "next()Ljava/lang/Object;", &[])?;
                elems.push(v);
            }
        }
    }
    native_new_enumset(vm, &elems)
}

fn native_decimal_fs_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    for (f, v) in [("zeroDigit", '0' as i32), ("decimalSeparator", '.' as i32), ("groupingSeparator", ',' as i32), ("minusSign", '-' as i32), ("perMill", 0x2030), ("percent", '%' as i32), ("monetarySeparator", '.' as i32), ("patternSeparator", ';' as i32)] {
        vm.set_instance_field(r, f, Val::Int(v))?;
    }
    for (f, v) in [("nan", "NaN"), ("infinity", "inf"), ("currencySymbol", "$"), ("intlCurrencySymbol", "USD"), ("exponentSeparator", "E")] {
        let sr = vm.alloc_string(v); vm.set_instance_field(r, f, Val::Ref(sr))?;
    }
    Ok(Val::Int(0))
}

fn dfs_char_getter(field: &'static str) -> crate::vm::NativeFn {
    match field {
        "zeroDigit" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "zeroDigit").map(|v| v.as_int()).unwrap_or(48))),
        "decimalSeparator" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "decimalSeparator").map(|v| v.as_int()).unwrap_or(46))),
        "groupingSeparator" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "groupingSeparator").map(|v| v.as_int()).unwrap_or(44))),
        "minusSign" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "minusSign").map(|v| v.as_int()).unwrap_or(45))),
        "perMill" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "perMill").map(|v| v.as_int()).unwrap_or(0x2030))),
        "percent" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "percent").map(|v| v.as_int()).unwrap_or(37))),
        "monetarySeparator" => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "monetarySeparator").map(|v| v.as_int()).unwrap_or(46))),
        _ => |vm, a| Ok(Val::Int(vm.get_instance_field(a[0].as_ref(), "patternSeparator").map(|v| v.as_int()).unwrap_or(59))),
    }
}
fn dfs_char_setter(field: &'static str) -> crate::vm::NativeFn {
    match field {
        "zeroDigit" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "zeroDigit", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(48)))?; Ok(Val::Int(0)) },
        "decimalSeparator" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "decimalSeparator", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(46)))?; Ok(Val::Int(0)) },
        "groupingSeparator" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "groupingSeparator", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(44)))?; Ok(Val::Int(0)) },
        "minusSign" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "minusSign", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(45)))?; Ok(Val::Int(0)) },
        "perMill" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "perMill", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0x2030)))?; Ok(Val::Int(0)) },
        "percent" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "percent", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(37)))?; Ok(Val::Int(0)) },
        "monetarySeparator" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "monetarySeparator", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(46)))?; Ok(Val::Int(0)) },
        _ => |vm, a| { vm.set_instance_field(a[0].as_ref(), "patternSeparator", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(59)))?; Ok(Val::Int(0)) },
    }
}
fn dfs_str_setter(field: &'static str) -> crate::vm::NativeFn {
    match field {
        "nan" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "nan", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) },
        "infinity" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "infinity", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) },
        "currencySymbol" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "currencySymbol", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) },
        "intlCurrencySymbol" => |vm, a| { vm.set_instance_field(a[0].as_ref(), "intlCurrencySymbol", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) },
        _ => |vm, a| { vm.set_instance_field(a[0].as_ref(), "exponentSeparator", a.get(1).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) },
    }
}
fn dfs_str_getter(field: &'static str) -> crate::vm::NativeFn {
    match field {
        "nan" => |vm, a| match vm.get_instance_field(a[0].as_ref(), "nan") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("NaN"))) },
        "infinity" => |vm, a| match vm.get_instance_field(a[0].as_ref(), "infinity") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("inf"))) },
        "currencySymbol" => |vm, a| match vm.get_instance_field(a[0].as_ref(), "currencySymbol") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("$"))) },
        "intlCurrencySymbol" => |vm, a| match vm.get_instance_field(a[0].as_ref(), "intlCurrencySymbol") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("USD"))) },
        _ => |vm, a| match vm.get_instance_field(a[0].as_ref(), "exponentSeparator") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("E"))) },
    }
}

fn native_fr_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let fis = vm.alloc_obj("Ljava/io/FileInputStream;")?;
    let arg = args.get(1).copied().unwrap_or(Val::Ref(0));
    // pass through to the FileInputStream constructor matching the arg kind
    let is_str = vm.str_of(arg.as_ref()).is_some();
    if is_str {
        vm.invoke_virtual(fis, "<init>(Ljava/lang/String;)V", &[arg])?;
    } else {
        vm.invoke_virtual(fis, "<init>(Ljava/io/File;)V", &[arg])?;
    }
    vm.set_instance_field(r, "in", Val::Ref(fis))?;
    let empty = vm.alloc_string("");
    vm.set_instance_field(r, "pending", Val::Ref(empty))?;
    vm.set_instance_field(r, "ppos", Val::Int(0))?;
    vm.set_instance_field(r, "pushback", Val::Int(-1))?;
    Ok(Val::Int(0))
}
fn native_fw_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let fos = vm.alloc_obj("Ljava/io/FileOutputStream;")?;
    let arg = args.get(1).copied().unwrap_or(Val::Ref(0));
    let is_str = vm.str_of(arg.as_ref()).is_some();
    if is_str {
        vm.invoke_virtual(fos, "<init>(Ljava/lang/String;)V", &[arg])?;
    } else {
        vm.invoke_virtual(fos, "<init>(Ljava/io/File;)V", &[arg])?;
    }
    vm.set_instance_field(r, "out", Val::Ref(fos))?;
    Ok(Val::Int(0))
}

fn native_bw_write(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let out = match vm.get_instance_field(r, "out") { Ok(Val::Ref(o)) if o != 0 => o, _ => return Ok(Val::Int(0)) };
    let empty = vm.alloc_string("");
    // Forward a single char write to the wrapped writer when possible.
    if let Some(Val::Int(c)) = args.get(1) {
        let mut s = String::new(); if let Some(ch) = char::from_u32(*c as u32) { s.push(ch); }
        let sr = vm.alloc_string(&s);
        let _ = vm.invoke_virtual(out, "write(Ljava/lang/String;)V", &[Val::Ref(sr)]);
        return Ok(Val::Int(0));
    }
    let _ = vm.invoke_virtual(out, "write(Ljava/lang/String;)V", &[Val::Ref(empty)]);
    Ok(Val::Int(0))
}

fn mf_format(vm: &mut Vm, pat: &str, args: &[Val]) -> Result<String, VmError> {
    let chars: Vec<char> = pat.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut auto = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            if i + 1 < chars.len() && chars[i+1] == '\'' { out.push('\''); i += 2; continue; }
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '\'' { out.push(chars[j]); j += 1; }
            i = if j < chars.len() { j + 1 } else { j };
            continue;
        }
        if c == '{' {
            // scan to matching }
            let mut j = i + 1;
            let mut depth = 1;
            while j < chars.len() && depth > 0 { if chars[j] == '{' { depth += 1; } else if chars[j] == '}' { depth -= 1; if depth == 0 { break; } } j += 1; }
            let inner: String = chars[i+1..j].iter().collect();
            let mut parts = inner.splitn(3, ',');
            let idx_s = parts.next().unwrap_or("").trim();
            let kind = parts.next().unwrap_or("").trim();
            let _style = parts.next().unwrap_or("");
            let idx: usize = idx_s.parse().unwrap_or_else(|_| { let v = auto; auto += 1; v });
            let v = args.get(idx).copied().unwrap_or(Val::Ref(0));
            let sval = if v.as_ref() == 0 { String::from("null") }
                else if let Some(st) = vm.str_of(v.as_ref()) { String::from(st) }
                else {
                    let cls = vm.class_of(v.as_ref()).map(String::from).unwrap_or_default();
                    if cls.starts_with("Ljava/lang/Integer;") || cls.starts_with("Ljava/lang/Long;") || cls.starts_with("Ljava/lang/Short;") || cls.starts_with("Ljava/lang/Byte;") || cls.starts_with("Ljava/lang/Double;") || cls.starts_with("Ljava/lang/Float;") {
                        match vm.get_instance_field(v.as_ref(), "value") {
                            Ok(Val::Int(n)) => alloc::format!("{}", n),
                            Ok(Val::Long(n)) => alloc::format!("{}", n),
                            Ok(Val::Double(n)) => alloc::format!("{}", n),
                            Ok(Val::Float(n)) => alloc::format!("{}", n),
                            _ => String::from("0"),
                        }
                    } else if cls.starts_with("Ljava/lang/Boolean;") {
                        match vm.get_instance_field(v.as_ref(), "value") { Ok(Val::Int(n)) => String::from(if n != 0 { "true" } else { "false" }), _ => String::from("false") }
                    } else if let Ok(t) = vm.invoke_virtual(v.as_ref(), "toString()Ljava/lang/String;", &[]) {
                        vm.str_of(t.as_ref()).map(String::from).unwrap_or_default()
                    } else { alloc::format!("{}", v.as_int()) }
                };
            if kind == "number" && !sval.is_empty() {
                if let Ok(n) = sval.parse::<f64>() { out.push_str(&alloc::format!("{:.0}", n)); } else { out.push_str(&sval); }
            } else { out.push_str(&sval); }
            i = if j < chars.len() { j + 1 } else { j };
            continue;
        }
        out.push(c); i += 1;
    }
    Ok(out)
}
fn mf_pat(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "pattern") { Ok(Val::Ref(p)) if p != 0 => vm.str_of(p).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn native_message_format_one(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = mf_pat(vm, args[0].as_ref());
    let out = mf_format(vm, &pat, &[args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_message_format_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = mf_pat(vm, args[0].as_ref());
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = if arr != 0 { match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    let out = mf_format(vm, &pat, &vals)?;
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_message_format_static(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    let arr = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let vals: Vec<Val> = if arr != 0 { match vm.obj(arr)?.data { ObjData::Array(ref a) => a.clone(), _ => Vec::new() } } else { Vec::new() };
    let out = mf_format(vm, &pat, &vals)?;
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_message_format_fp(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pat = mf_pat(vm, args[0].as_ref());
    let out = mf_format(vm, &pat, &[args.get(1).copied().unwrap_or(Val::Ref(0))])?;
    let sb = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if sb != 0 {
        let sr = vm.alloc_string(&out);
        let _ = vm.invoke_virtual(sb, "append(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Val::Ref(sr)]);
        return Ok(Val::Ref(sb));
    }
    let r = vm.alloc_string(&out); Ok(Val::Ref(r))
}
fn native_message_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/Object;", 1, Val::Ref(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[0] = args.get(1).copied().unwrap_or(Val::Ref(0)); }
    Ok(Val::Ref(arr))
}
fn native_message_parse_pos(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let pos = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    if pos != 0 {
        let s = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let _ = vm.set_instance_field(pos, "index", Val::Int(s.chars().count() as i32));
    }
    native_message_parse(vm, args)
}

pub fn native_objects_equals_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_objects_equals(vm, args) }
pub fn native_objects_hash_pub(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_objects_hash(vm, args) }
