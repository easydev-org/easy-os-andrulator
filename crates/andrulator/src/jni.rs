//! JNI (Java Native Interface) bridge: a static `JNINativeInterface` table whose entries
//! dispatch into the VM, plus native method dispatch for `System.loadLibrary`-ed `.so` files.
//!
//! Layout assumptions:
//!   * `jobject` = VM `Ref` (u32) widened to a pointer; `jclass` = the `java.lang.Class` object.
//!   * `jmethodID` / `jfieldID` = leaked static C string containing the VM method key
//!     (`name(params)ret`) or field name.
//!   * `JavaVM*` = a single static struct whose first word is the invoke-interface table pointer.
//!   * The VM is single-threaded: a global `*mut Vm` is installed while a `.so` native runs
//!     and restored afterwards (re-entrant: native -> Java -> native works).
//!
//! The table is hand-written in Rust (no C source, no jni.h dependency at runtime).

#![allow(non_snake_case)]
#![allow(static_mut_refs)]

use alloc::collections::BTreeMap;
use alloc::ffi::CString;
use core::ffi::CStr;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::vm::{ObjData, Ref, Val, Vm, VmError};

pub const JNI_GETVERSION: usize = 4; // GetVersion
pub const JNI_FINDCLASS: usize = 6; // FindClass
pub const JNI_GETSUPERCLASS: usize = 10; // GetSuperclass
pub const JNI_ISASSIGNABLEFROM: usize = 11; // IsAssignableFrom
pub const JNI_THROW: usize = 13; // Throw
pub const JNI_THROWNEW: usize = 14; // ThrowNew
pub const JNI_EXCEPTIONOCCURRED: usize = 15; // ExceptionOccurred
pub const JNI_EXCEPTIONDESCRIBE: usize = 16; // ExceptionDescribe
pub const JNI_EXCEPTIONCLEAR: usize = 17; // ExceptionClear
pub const JNI_PUSHLOCALFRAME: usize = 19; // PushLocalFrame
pub const JNI_POPLOCALFRAME: usize = 20; // PopLocalFrame
pub const JNI_NEWGLOBALREF: usize = 21; // NewGlobalRef
pub const JNI_DELETEGLOBALREF: usize = 22; // DeleteGlobalRef
pub const JNI_DELETELOCALREF: usize = 23; // DeleteLocalRef
pub const JNI_ISSAMEOBJECT: usize = 24; // IsSameObject
pub const JNI_NEWLOCALREF: usize = 25; // NewLocalRef
pub const JNI_ALLOCOBJECT: usize = 27; // AllocObject
pub const JNI_NEWOBJECT: usize = 28; // NewObject
pub const JNI_NEWOBJECTV: usize = 29; // NewObjectV
pub const JNI_NEWOBJECTA: usize = 30; // NewObjectA
pub const JNI_GETOBJECTCLASS: usize = 31; // GetObjectClass
pub const JNI_ISINSTANCEOF: usize = 32; // IsInstanceOf
pub const JNI_GETMETHODID: usize = 33; // GetMethodID
pub const JNI_CALLOBJECTMETHOD: usize = 34; // CallObjectMethod
pub const JNI_CALLOBJECTMETHODV: usize = 35; // CallObjectMethodV
pub const JNI_CALLOBJECTMETHODA: usize = 36; // CallObjectMethodA
pub const JNI_CALLBOOLEANMETHOD: usize = 37; // CallBooleanMethod
pub const JNI_CALLINTMETHOD: usize = 49; // CallIntMethod
pub const JNI_CALLLONGMETHOD: usize = 52; // CallLongMethod
pub const JNI_CALLFLOATMETHOD: usize = 55; // CallFloatMethod
pub const JNI_CALLDOUBLEMETHOD: usize = 58; // CallDoubleMethod
pub const JNI_CALLVOIDMETHOD: usize = 61; // CallVoidMethod
pub const JNI_CALLVOIDMETHODV: usize = 62; // CallVoidMethodV
pub const JNI_CALLVOIDMETHODA: usize = 63; // CallVoidMethodA
pub const JNI_GETFIELDID: usize = 94; // GetFieldID
pub const JNI_GETOBJECTFIELD: usize = 95; // GetObjectField
pub const JNI_GETBOOLEANFIELD: usize = 96; // GetBooleanField
pub const JNI_GETINTFIELD: usize = 100; // GetIntField
pub const JNI_GETLONGFIELD: usize = 101; // GetLongField
pub const JNI_GETFLOATFIELD: usize = 102; // GetFloatField
pub const JNI_GETDOUBLEFIELD: usize = 103; // GetDoubleField
pub const JNI_SETOBJECTFIELD: usize = 104; // SetObjectField
pub const JNI_SETINTFIELD: usize = 109; // SetIntField
pub const JNI_SETLONGFIELD: usize = 110; // SetLongField
pub const JNI_GETSTATICMETHODID: usize = 113; // GetStaticMethodID
pub const JNI_CALLSTATICOBJECTMETHOD: usize = 114; // CallStaticObjectMethod
pub const JNI_CALLSTATICINTMETHOD: usize = 129; // CallStaticIntMethod
pub const JNI_CALLSTATICVOIDMETHOD: usize = 141; // CallStaticVoidMethod
pub const JNI_GETSTATICFIELDID: usize = 144; // GetStaticFieldID
pub const JNI_GETSTATICOBJECTFIELD: usize = 145; // GetStaticObjectField
pub const JNI_SETSTATICOBJECTFIELD: usize = 154; // SetStaticObjectField
pub const JNI_NEWSTRING: usize = 163; // NewString
pub const JNI_GETSTRINGLENGTH: usize = 164; // GetStringLength
pub const JNI_NEWSTRINGUTF: usize = 167; // NewStringUTF
pub const JNI_GETSTRINGUTFLENGTH: usize = 168; // GetStringUTFLength
pub const JNI_GETSTRINGUTFCHARS: usize = 169; // GetStringUTFChars
pub const JNI_RELEASESTRINGUTFCHARS: usize = 170; // ReleaseStringUTFChars
pub const JNI_GETARRAYLENGTH: usize = 171; // GetArrayLength
pub const JNI_NEWOBJECTARRAY: usize = 172; // NewObjectArray
pub const JNI_GETOBJECTARRAYELEMENT: usize = 173; // GetObjectArrayElement
pub const JNI_SETOBJECTARRAYELEMENT: usize = 174; // SetObjectArrayElement
pub const JNI_NEWBYTEARRAY: usize = 176; // NewByteArray
pub const JNI_NEWINTARRAY: usize = 179; // NewIntArray
pub const JNI_GETBYTEARRAYELEMENTS: usize = 184; // GetByteArrayElements
pub const JNI_GETINTARRAYELEMENTS: usize = 187; // GetIntArrayElements
pub const JNI_RELEASEBYTEARRAYELEMENTS: usize = 192; // ReleaseByteArrayElements
pub const JNI_RELEASEINTARRAYELEMENTS: usize = 195; // ReleaseIntArrayElements
pub const JNI_GETBYTEARRAYREGION: usize = 200; // GetByteArrayRegion
pub const JNI_SETBYTEARRAYREGION: usize = 208; // SetByteArrayRegion
pub const JNI_GETINTARRAYREGION: usize = 203; // GetIntArrayRegion
pub const JNI_SETINTARRAYREGION: usize = 211; // SetIntArrayRegion
pub const JNI_REGISTERNATIVES: usize = 215; // RegisterNatives
pub const JNI_UNREGISTERNATIVES: usize = 216; // UnregisterNatives
pub const JNI_MONITORENTER: usize = 217; // MonitorEnter
pub const JNI_MONITOREXIT: usize = 218; // MonitorExit
pub const JNI_GETJAVAVM: usize = 219; // GetJavaVM
pub const JNI_EXCEPTIONCHECK: usize = 228; // ExceptionCheck
pub const JNI_NEWDIRECTBYTEBUFFER: usize = 229; // NewDirectByteBuffer
pub const JNI_GETDIRECTBUFFERADDRESS: usize = 230; // GetDirectBufferAddress
pub const JNI_GETDIRECTBUFFERCAPACITY: usize = 231; // GetDirectBufferCapacity
pub const JNI_GETOBJECTREFTYPE: usize = 232; // GetObjectRefType

/// Version reported by GetVersion (JNI 1.6).
pub const JNI_VERSION_1_6: i32 = 0x0001_0006;

/// Leaked key -> stable C string pointer (single-threaded VM: static mut map).
static mut INTERN_CACHE: Option<BTreeMap<String, *const u8>> = None;

fn intern_key(s: &str) -> *const u8 {
    unsafe {
        let cache = INTERN_CACHE.get_or_insert_with(BTreeMap::new);
        if let Some(&p) = cache.get(s) { return p; }
        let cs = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
        let p = cs.into_raw() as *const u8;
        cache.insert(String::from(s), p);
        p
    }
}

/// Pending exception thrown by a native call (0 = none).  When a native function returns
/// with a pending exception we turn it into the VM's `VmError::Throw`.
static mut PENDING_EXC: Ref = 0;
fn set_pending_exc(r: Ref) { unsafe { PENDING_EXC = if r == 0 { 0 } else { r }; } }
fn take_pending_exc() -> Option<Ref> { unsafe { let r = PENDING_EXC; PENDING_EXC = 0; if r == 0 { None } else { Some(r) } } }
fn peek_pending_exc() -> Ref { unsafe { PENDING_EXC } }

/// Registered native methods: (class desc, method name, signature) -> function address.
static mut REGISTERED: Option<BTreeMap<(String, String, String), usize>> = None;

/// A global VM pointer for the duration of a `.so` call (single-threaded VM).
static mut VM_PTR: usize = 0;
fn set_vm_ptr<'h>(vm: &mut Vm<'h>) -> usize {
    let p = vm as *mut Vm<'h> as usize;
    unsafe { let prev = VM_PTR; VM_PTR = p; prev }
}
fn restore_vm_ptr(prev: usize) { unsafe { VM_PTR = prev; } }
fn with_vm<R>(f: impl FnOnce(&mut Vm<'static>) -> R) -> Option<R> {
    let p = unsafe { VM_PTR };
    if p == 0 { return None; }
    Some(f(unsafe { &mut *(p as *mut Vm<'static>) }))
}

/// JNI signature for a VM method key `name(params)ret` -> `(params)ret` in JNI syntax
/// (the VM key already uses JNI type descriptors, so this is the part after the name).
fn jni_sig_of(key: &str) -> String {
    match key.find('(') { Some(i) => String::from(&key[i..]), None => String::from(key) }
}

// ---------------------------------------------------------------------------
// JNIEnv / JavaVM tables
// ---------------------------------------------------------------------------

type JniFn = unsafe extern "C" fn();

#[repr(C)]
pub struct JniNativeInterface {
    pub slots: [usize; 234],
}

#[repr(C)]
pub struct JniInvokeInterface {
    pub slots: [usize; 8],
}

#[repr(C)]
pub struct JavaVmHandle {
    pub functions: *const JniInvokeInterface,
    pub env: *const JniNativeInterface,
}

fn slot(n: usize) -> usize {
    // Placeholder for entries we do not implement yet: return 0 without crashing the caller.
    let _ = n;
    jni_unimplemented as usize
}

unsafe extern "C" fn jni_unimplemented() -> i32 { 0 }

// The VM object ABI: jobject -> jlong conversions.
#[inline] fn to_ref(obj: *mut u8) -> Ref { obj as usize as u32 }
#[inline] fn to_obj(r: Ref) -> *mut u8 { r as usize as *mut u8 }

static mut LOCAL_REFS: Option<Vec<Ref>> = None;
static mut REMOTE_REFS: Option<Vec<Ref>> = None;

// Untagged, heap-allocated tables leaked for the process lifetime (Option wrappers add a
// discriminant that would break the `JavaVM*` first-field ABI seen by JNI_OnLoad).
static mut ENV_PTR: *const JniNativeInterface = core::ptr::null();
static mut VM_FUNCS_PTR: *const JniInvokeInterface = core::ptr::null();
static mut VM_HANDLE_PTR: *mut JavaVmHandle = core::ptr::null_mut();

pub fn jni_env_cell() -> *mut *const JniNativeInterface { unsafe { &raw mut ENV_PTR } }
pub fn jni_env() -> *const JniNativeInterface { unsafe { ENV_PTR } }
pub fn java_vm() -> *mut JavaVmHandle { unsafe { VM_HANDLE_PTR } }

static mut ENV_INITED: bool = false;

/// init the env tables once.  Returns (JNIEnv*, JavaVM*).
pub fn init_env() -> (*mut *const JniNativeInterface, *mut JavaVmHandle) {
    unsafe {
        if ENV_INITED { return (jni_env_cell(), VM_HANDLE_PTR); }
        ENV_INITED = true;
        let mut t = [0usize; 234];
        for i in 0..234 { t[i] = slot(i); }
        macro_rules! set { ($idx:expr, $f:expr) => { t[$idx] = ($f as *const () as usize); } }
        set!(JNI_GETVERSION, jni_get_version);
        set!(JNI_FINDCLASS, jni_find_class);
        set!(JNI_GETSUPERCLASS, jni_get_superclass);
        set!(JNI_ISASSIGNABLEFROM, jni_is_assignable_from);
        set!(JNI_THROW, jni_throw);
        set!(JNI_THROWNEW, jni_throw_new);
        set!(JNI_EXCEPTIONOCCURRED, jni_exception_occurred);
        set!(JNI_EXCEPTIONDESCRIBE, jni_exception_describe);
        set!(JNI_EXCEPTIONCLEAR, jni_exception_clear);
        set!(JNI_EXCEPTIONCHECK, jni_exception_check);
        set!(JNI_PUSHLOCALFRAME, jni_push_local_frame);
        set!(JNI_POPLOCALFRAME, jni_pop_local_frame);
        set!(JNI_NEWGLOBALREF, jni_new_global_ref);
        set!(JNI_DELETEGLOBALREF, jni_delete_global_ref);
        set!(JNI_DELETELOCALREF, jni_delete_local_ref);
        set!(JNI_ISSAMEOBJECT, jni_is_same_object);
        set!(JNI_NEWLOCALREF, jni_new_local_ref);
        set!(JNI_ALLOCOBJECT, jni_alloc_object);
        set!(JNI_NEWOBJECT, jni_new_object);
        set!(JNI_NEWOBJECTV, jni_new_object_v);
        set!(JNI_NEWOBJECTA, jni_new_object_a);
        set!(JNI_GETOBJECTCLASS, jni_get_object_class);
        set!(JNI_ISINSTANCEOF, jni_is_instance_of);
        set!(JNI_GETMETHODID, jni_get_method_id);
        set!(JNI_CALLVOIDMETHOD, jni_call_void_method);
        set!(JNI_CALLVOIDMETHODV, jni_call_void_method_v);
        set!(JNI_CALLVOIDMETHODA, jni_call_void_method_a);
        set!(JNI_CALLINTMETHOD, jni_call_int_method);
        set!(JNI_CALLBOOLEANMETHOD, jni_call_boolean_method);
        set!(JNI_CALLLONGMETHOD, jni_call_long_method);
        set!(JNI_CALLOBJECTMETHOD, jni_call_object_method);
        set!(JNI_GETFIELDID, jni_get_field_id);
        set!(JNI_GETINTFIELD, jni_get_int_field);
        set!(JNI_SETINTFIELD, jni_set_int_field);
        set!(JNI_GETOBJECTFIELD, jni_get_object_field);
        set!(JNI_SETOBJECTFIELD, jni_set_object_field);
        set!(JNI_GETSTATICMETHODID, jni_get_static_method_id);
        set!(JNI_CALLSTATICINTMETHOD, jni_call_static_int_method);
        set!(JNI_CALLSTATICVOIDMETHOD, jni_call_static_void_method);
        set!(JNI_CALLSTATICOBJECTMETHOD, jni_call_static_object_method);
        set!(JNI_GETSTATICFIELDID, jni_get_static_field_id);
        set!(JNI_NEWSTRINGUTF, jni_new_string_utf);
        set!(JNI_GETSTRINGUTFCHARS, jni_get_string_utf_chars);
        set!(JNI_RELEASESTRINGUTFCHARS, jni_release_string_utf_chars);
        set!(JNI_GETSTRINGUTFLENGTH, jni_get_string_utf_length);
        set!(JNI_NEWSTRING, jni_new_string);
        set!(JNI_GETSTRINGLENGTH, jni_get_string_length);
        set!(JNI_GETARRAYLENGTH, jni_get_array_length);
        set!(JNI_NEWBYTEARRAY, jni_new_byte_array);
        set!(JNI_NEWINTARRAY, jni_new_int_array);
        set!(JNI_GETBYTEARRAYELEMENTS, jni_get_byte_array_elements);
        set!(JNI_RELEASEBYTEARRAYELEMENTS, jni_release_byte_array_elements);
        set!(JNI_GETINTARRAYREGION, jni_get_int_array_region);
        set!(JNI_SETINTARRAYREGION, jni_set_int_array_region);
        set!(JNI_GETBYTEARRAYREGION, jni_get_byte_array_region);
        set!(JNI_SETBYTEARRAYREGION, jni_set_byte_array_region);
        set!(JNI_REGISTERNATIVES, jni_register_natives);
        set!(JNI_UNREGISTERNATIVES, jni_unregister_natives);
        set!(JNI_MONITORENTER, jni_monitor_enter);
        set!(JNI_MONITOREXIT, jni_monitor_exit);
        set!(JNI_GETJAVAVM, jni_get_java_vm);
        // JNIInvokeInterface_: reserved0..3, DestroyJavaVM, AttachCurrentThread, DetachCurrentThread, GetEnv
        let v: [usize; 8] = [jni_unimpl_vm as usize, jni_unimpl_vm as usize, jni_unimpl_vm as usize, jni_unimpl_vm as usize,
            jni_destroy_java_vm as usize, jni_attach_current_thread as usize, jni_detach_current_thread as usize, jni_get_env as usize];
        let env_table: &'static JniNativeInterface = alloc::boxed::Box::leak(alloc::boxed::Box::new(JniNativeInterface { slots: t }));
        let vm_table: &'static JniInvokeInterface = alloc::boxed::Box::leak(alloc::boxed::Box::new(JniInvokeInterface { slots: v }));
        let handle: &'static mut JavaVmHandle = alloc::boxed::Box::leak(alloc::boxed::Box::new(JavaVmHandle {
            functions: vm_table as *const JniInvokeInterface,
            env: env_table as *const JniNativeInterface,
        }));
        ENV_PTR = env_table as *const JniNativeInterface;
        VM_FUNCS_PTR = vm_table as *const JniInvokeInterface;
        VM_HANDLE_PTR = handle as *mut JavaVmHandle;
    }
    unsafe { (jni_env_cell(), VM_HANDLE_PTR) }
}

unsafe extern "C" fn jni_unimpl_vm() -> i32 { -1 }
unsafe extern "C" fn jni_destroy_java_vm(_vm: *mut JavaVmHandle) -> i32 { 0 }
unsafe extern "C" fn jni_attach_current_thread(vm: *mut JavaVmHandle, penv: *mut *mut JniNativeInterface, _args: *mut u8) -> i32 {
    if !penv.is_null() { *penv = jni_env_cell() as *mut JniNativeInterface; }
    if !vm.is_null() { (*vm).env = jni_env(); }
    0
}
unsafe extern "C" fn jni_detach_current_thread(_vm: *mut JavaVmHandle) -> i32 { 0 }
unsafe extern "C" fn jni_get_env(vm: *mut JavaVmHandle, penv: *mut *mut JniNativeInterface, version: i32) -> i32 {
    if version < 0x0001_0001 { return -3; }
    if !penv.is_null() { *penv = jni_env_cell() as *mut JniNativeInterface; }
    if !vm.is_null() { (*vm).env = jni_env(); }
    0
}

// ---------------------------------------------------------------------------
// JNI functions
// ---------------------------------------------------------------------------

unsafe extern "C" fn jni_get_version(_env: *mut *const JniNativeInterface) -> i32 { JNI_VERSION_1_6 }

unsafe extern "C" fn jni_find_class(_env: *mut *const JniNativeInterface, name: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    let desc = if n.starts_with('[') { n.clone() } else { format!("L{};", n.replace('.', "/")) };
    with_vm(|vm| {
        let _ = vm.ensure_class(&desc);
        match vm.alloc_class_obj(&desc) { Ok(r) => to_obj(r), Err(_) => core::ptr::null_mut() }
    }).unwrap_or(core::ptr::null_mut())
}

unsafe extern "C" fn jni_get_superclass(_env: *mut *const JniNativeInterface, sub: *mut u8) -> *mut u8 {
    let r = to_ref(sub);
    with_vm(|vm| {
        if let Some(d) = vm.class_obj_desc(r) {
            if let Some(s) = vm.superclass_of(&d) {
                if let Ok(c) = vm.alloc_class_obj(&s) { return to_obj(c); }
            }
        }
        core::ptr::null_mut()
    }).unwrap_or(core::ptr::null_mut())
}

unsafe extern "C" fn jni_is_assignable_from(_env: *mut *const JniNativeInterface, sub: *mut u8, sup: *mut u8) -> u8 {
    let (a, b) = (to_ref(sub), to_ref(sup));
    with_vm(|vm| {
        match (vm.class_obj_desc(a), vm.class_obj_desc(b)) {
            (Some(s), Some(p)) => if vm.is_instance_of(&s, &p) { 1 } else { 0 },
            _ => 0,
        }
    }).unwrap_or(0)
}

unsafe extern "C" fn jni_throw(_env: *mut *const JniNativeInterface, obj: *mut u8) -> i32 {
    set_pending_exc(to_ref(obj));
    0
}
unsafe extern "C" fn jni_throw_new(_env: *mut *const JniNativeInterface, clazz: *mut u8, msg: *const i8) -> i32 {
    let m = if msg.is_null() { String::new() } else { CStr::from_ptr(msg).to_string_lossy().into_owned() };
    let desc = { let r = to_ref(clazz); with_vm(|vm| vm.class_obj_desc(r)).flatten() };
    let r = with_vm(|vm| match vm.make_exception(desc.as_deref().unwrap_or("Ljava/lang/RuntimeException;"), &m) {
        VmError::Throw(x) => Some(x), _ => None,
    }).flatten().unwrap_or(0);
    set_pending_exc(r);
    0
}
unsafe extern "C" fn jni_exception_occurred(_env: *mut *const JniNativeInterface) -> *mut u8 {
    to_obj(peek_pending_exc())
}
unsafe extern "C" fn jni_exception_describe(_env: *mut *const JniNativeInterface) { }
unsafe extern "C" fn jni_exception_clear(_env: *mut *const JniNativeInterface) { set_pending_exc(0); }
unsafe extern "C" fn jni_exception_check(_env: *mut *const JniNativeInterface) -> u8 {
    if peek_pending_exc() != 0 { 1 } else { 0 }
}

unsafe extern "C" fn jni_push_local_frame(_env: *mut *const JniNativeInterface, _capacity: i32) -> i32 { 0 }
unsafe extern "C" fn jni_pop_local_frame(_env: *mut *const JniNativeInterface, result: *mut u8) -> *mut u8 { result }

unsafe extern "C" fn jni_new_global_ref(_env: *mut *const JniNativeInterface, obj: *mut u8) -> *mut u8 {
    let r = to_ref(obj);
    if r != 0 { unsafe { REMOTE_REFS.get_or_insert_with(Vec::new).push(r); } }
    obj
}
unsafe extern "C" fn jni_delete_global_ref(_env: *mut *const JniNativeInterface, _obj: *mut u8) { }
unsafe extern "C" fn jni_delete_local_ref(_env: *mut *const JniNativeInterface, _obj: *mut u8) { }
unsafe extern "C" fn jni_new_local_ref(_env: *mut *const JniNativeInterface, obj: *mut u8) -> *mut u8 {
    let r = to_ref(obj);
    if r != 0 { unsafe { LOCAL_REFS.get_or_insert_with(Vec::new).push(r); } }
    obj
}
unsafe extern "C" fn jni_is_same_object(_env: *mut *const JniNativeInterface, a: *mut u8, b: *mut u8) -> u8 {
    if to_ref(a) == to_ref(b) { 1 } else { 0 }
}

unsafe extern "C" fn jni_alloc_object(_env: *mut *const JniNativeInterface, clazz: *mut u8) -> *mut u8 {
    let c = to_ref(clazz);
    with_vm(|vm| {
        let desc = vm.class_obj_desc(c).unwrap_or_default();
        if desc.is_empty() { return core::ptr::null_mut(); }
        let _ = vm.ensure_class(&desc);
        vm.alloc_obj(&desc).map(to_obj).unwrap_or(core::ptr::null_mut())
    }).unwrap_or(core::ptr::null_mut())
}
unsafe fn new_object_impl(clazz: *mut u8, mid: *mut u8, args: *const u64) -> *mut u8 {
    let c = to_ref(clazz);
    let ctor = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let sig = jni_sig_of(&ctor);
    with_vm(|vm| {
        let desc = vm.class_obj_desc(c).unwrap_or_default();
        if desc.is_empty() { return core::ptr::null_mut(); }
        let _ = vm.ensure_class(&desc);
        let obj = match vm.alloc_obj(&desc) { Ok(o) => o, Err(_) => return core::ptr::null_mut() };
        let av = args_from_jvalues(vm, args, &sig);
        let mut full = alloc::vec![Val::Ref(obj)];
        full.extend_from_slice(&av);
        match vm.invoke_virtual(obj, &ctor, &av) {
            Ok(_) => { let _ = full; to_obj(obj) }
            Err(VmError::Throw(e)) => { set_pending_exc(e); core::ptr::null_mut() }
            Err(_) => core::ptr::null_mut(),
        }
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_new_object(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *const u64) -> *mut u8 {
    new_object_impl(clazz, mid, args)
}
unsafe extern "C" fn jni_new_object_v(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, _args: *mut u8) -> *mut u8 {
    new_object_impl(clazz, mid, core::ptr::null())
}
unsafe extern "C" fn jni_new_object_a(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *const u64) -> *mut u8 {
    new_object_impl(clazz, mid, args)
}

unsafe extern "C" fn jni_get_object_class(_env: *mut *const JniNativeInterface, obj: *mut u8) -> *mut u8 {
    let r = to_ref(obj);
    with_vm(|vm| {
        let desc = vm.class_of(r).map(String::from).unwrap_or_default();
        if desc.is_empty() { return core::ptr::null_mut(); }
        vm.alloc_class_obj(&desc).map(to_obj).unwrap_or(core::ptr::null_mut())
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_is_instance_of(_env: *mut *const JniNativeInterface, obj: *mut u8, clazz: *mut u8) -> u8 {
    let (r, c) = (to_ref(obj), to_ref(clazz));
    with_vm(|vm| {
        let cls = vm.class_of(r).map(String::from).unwrap_or_default();
        let target = vm.class_obj_desc(c).unwrap_or_default();
        if !cls.is_empty() && !target.is_empty() && vm.is_instance_of(&cls, &target) { 1 } else { 0 }
    }).unwrap_or(0)
}

/// Resolve (desc, name, sig) to a VM key `name(sig)`.  Accepts the key with or without a
/// leading `(`, and tolerates erased/covariant return types by falling back to name-only.
fn vm_key_from_jni(vm: &mut Vm, desc: &str, name: &str, sig: &str) -> Option<String> {
    let sig = if sig.starts_with('(') { String::from(sig) } else { sig.to_string() };
    let _ = vm.ensure_hierarchy(desc);
    let mut get = String::from(name);
    get.push_str(&sig);
    if vm.classes.get(desc).map(|c| c.methods.contains_key(&get)).unwrap_or(false) { return Some(get); }
    // Try superclasses.
    let mut cur = vm.superclass_of(desc);
    while let Some(s) = cur {
        if vm.classes.get(&s).map(|c| c.methods.contains_key(&get)).unwrap_or(false) { return Some(get); }
        cur = vm.superclass_of(&s);
    }
    // Fallback: any method with the same name and parameter list (return type erased).
    if let Some(i) = sig.find(')') {
        let params = &sig[..=i];
        let prefix = format!("{}{}", name, params);
        for c in [Some(desc.to_string()), vm.superclass_of(desc)] .into_iter().flatten() {
            if let Some(cls) = vm.classes.get(&c) {
                for k in cls.methods.keys() {
                    if k.starts_with(&prefix) { return Some(k.clone()); }
                }
            }
        }
    }
    None
}

unsafe extern "C" fn jni_get_method_id(_env: *mut *const JniNativeInterface, clazz: *mut u8, name: *const i8, sig: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    let s = if sig.is_null() { String::new() } else { CStr::from_ptr(sig).to_string_lossy().into_owned() };
    let c = to_ref(clazz);
    with_vm(|vm| {
        let desc = vm.class_obj_desc(c).unwrap_or_default();
        if desc.is_empty() { return core::ptr::null_mut(); }
        match vm_key_from_jni(vm, &desc, &n, &s) {
            Some(k) => intern_key(&k) as *mut u8,
            None => intern_key(&format!("{}{}", n, s)) as *mut u8,
        }
    }).unwrap_or(core::ptr::null_mut())
}

fn params_of(sig: &str) -> &str {
    match (sig.find('('), sig.rfind(')')) {
        (Some(a), Some(b)) if b > a => &sig[a + 1..b],
        _ => sig,
    }
}
unsafe fn args_from_jvalues(vm: &Vm, args: *const u64, sig_after: &str) -> Vec<Val> {
    let params = crate::vm::parse_param_descs(params_of(sig_after));
    let mut out = Vec::new();
    if args.is_null() { return out; }
    for (i, p) in params.iter().enumerate() {
        let v = *args.add(i);
        out.push(match p.as_str() {
            "J" => Val::Long(v as i64),
            "F" => Val::Float(f32::from_bits(v as u32)),
            "D" => Val::Double(f64::from_bits(v)),
            "Z" | "B" | "C" | "S" | "I" => Val::Int(v as i32),
            _ => Val::Ref(v as u32),
        });
    }
    let _ = vm;
    out
}

/// Variadic JNI Call*Method entries: the C caller passes extra jvalue args in GP registers
/// (r8..r11, r9, stack).  We receive up to 6 u64 register values and convert only as many as
/// the Java parameter descriptor requires (ints/longs/refs; floats/doubles via V/A forms).
unsafe fn vals_from_regs(sig: &str, regs: &[u64; 6]) -> Vec<Val> {
    let params = crate::vm::parse_param_descs(params_of(sig));
    let mut out = Vec::new();
    for (i, p) in params.iter().enumerate() {
        let v = regs.get(i).copied().unwrap_or(0);
        out.push(match p.as_str() {
            "J" => Val::Long(v as i64),
            "F" => Val::Float(f32::from_bits(v as u32)),
            "D" => Val::Double(f64::from_bits(v)),
            "Z" | "B" | "C" | "S" | "I" => Val::Int(v as i32),
            _ => Val::Ref(v as u32),
        });
    }
    out
}

unsafe fn call_variadic_vm(vm: &mut Vm, recv: Ref, key: &str, regs: &[u64; 6]) -> Val {
    let sig = jni_sig_of(key);
    let av = vals_from_regs(&sig, regs);
    let cls = vm.class_of(recv).map(String::from).unwrap_or_default();
    match vm.invoke_virtual(recv, key, &av) {
        Ok(v) => v,
        Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) }
        Err(err) => { vm.log_lines.push(format!("[jni] call {}.{} failed: {:?} recv={} cls={}", cls, key, err.msg(), recv, cls)); Val::Int(0) }
    }
}
unsafe fn call_variadic_static(vm: &mut Vm, desc: &str, key: &str, regs: &[u64; 6]) -> Val {
    let sig = jni_sig_of(key);
    let av = vals_from_regs(&sig, regs);
    match vm.invoke_static(desc, key, &av) {
        Ok(v) => v,
        Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) }
        Err(_) => Val::Int(0),
    }
}

macro_rules! variadic_call {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8,
                                    a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> $ret {
            let r = to_ref(obj);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let regs = [a1, a2, a3, a4, a5, a6];
            let v = with_vm(|vm| call_variadic_vm(vm, r, &key, &regs)).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv;
            f(v)
        }
    };
}
variadic_call!(jni_call_int_method, i32, |v| v.as_int());
variadic_call!(jni_call_boolean_method, u8, |v| v.as_int() as u8);
variadic_call!(jni_call_long_method, i64, |v| v.as_long());
variadic_call!(jni_call_object_method, *mut u8, |v| to_obj(v.as_ref()));
variadic_call!(jni_call_void_method, (), |_| ());

macro_rules! variadic_static_call {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8,
                                    a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> $ret {
            let c = to_ref(clazz);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let regs = [a1, a2, a3, a4, a5, a6];
            let v = with_vm(|vm| {
                let desc = vm.class_obj_desc(c).unwrap_or_default();
                call_variadic_static(vm, &desc, &key, &regs)
            }).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv;
            f(v)
        }
    };
}
variadic_static_call!(jni_call_static_int_method, i32, |v| v.as_int());
variadic_static_call!(jni_call_static_object_method, *mut u8, |v| to_obj(v.as_ref()));
variadic_static_call!(jni_call_static_void_method, (), |_| ());

// `A` (jvalue array) variants: args pointer in the 4th GP register.
unsafe extern "C" fn jni_call_void_method_v(_env: *mut *const JniNativeInterface, _obj: *mut u8, _mid: *mut u8, _args: *mut u8) { }
unsafe extern "C" fn jni_call_void_method_a(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8, args: *const u64) {
    let r = to_ref(obj);
    let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let sig = jni_sig_of(&key);
    with_vm(|vm| {
        let av = args_from_jvalues(vm, args, &sig);
        if let Err(VmError::Throw(e)) = vm.invoke_virtual(r, &key, &av) { set_pending_exc(e); }
    });
}

unsafe extern "C" fn jni_get_field_id(_env: *mut *const JniNativeInterface, clazz: *mut u8, name: *const i8, _sig: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    intern_key(&n) as *mut u8
}
unsafe extern "C" fn jni_get_int_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> i32 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => v.as_int(), Err(_) => 0 }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_int_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: i32) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Int(v)); });
}
unsafe extern "C" fn jni_get_object_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> *mut u8 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => to_obj(v.as_ref()), Err(_) => core::ptr::null_mut() }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_set_object_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: *mut u8) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Ref(to_ref(v))); });
}

unsafe extern "C" fn jni_get_static_method_id(_env: *mut *const JniNativeInterface, clazz: *mut u8, name: *const i8, sig: *const i8) -> *mut u8 {
    jni_get_method_id(_env, clazz, name, sig)
}
unsafe extern "C" fn jni_get_static_field_id(_env: *mut *const JniNativeInterface, _clazz: *mut u8, name: *const i8, _sig: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    intern_key(&n) as *mut u8
}

unsafe extern "C" fn jni_new_string_utf(_env: *mut *const JniNativeInterface, s: *const i8) -> *mut u8 {
    let txt = if s.is_null() { String::new() } else { CStr::from_ptr(s).to_string_lossy().into_owned() };
    with_vm(|vm| to_obj(vm.alloc_string(&txt))).unwrap_or(core::ptr::null_mut())
}
/// Returns a leaked copy of the UTF-8 string (freed with ReleaseStringUTFChars as a no-op).
unsafe extern "C" fn jni_get_string_utf_chars(_env: *mut *const JniNativeInterface, str_: *mut u8, _is_copy: *mut u8) -> *const i8 {
    let r = to_ref(str_);
    let s: String = with_vm(|vm| if let Some(x) = vm.str_of(r) { String::from(x) } else { String::new() }).unwrap_or_default();
    match CString::new(s) { Ok(c) => { let p = c.into_raw(); if !_is_copy.is_null() { *_is_copy = 1; } p as *const i8 }, Err(_) => core::ptr::null() }
}
unsafe extern "C" fn jni_release_string_utf_chars(_env: *mut *const JniNativeInterface, _str_: *mut u8, _chars: *const i8) { }
unsafe extern "C" fn jni_get_string_utf_length(_env: *mut *const JniNativeInterface, str_: *mut u8) -> i32 {
    let r = to_ref(str_);
    with_vm(|vm| vm.str_of(r).map(|s| s.len() as i32).unwrap_or(0)).unwrap_or(0)
}
unsafe extern "C" fn jni_new_string(_env: *mut *const JniNativeInterface, ch: *const u16, len: i32) -> *mut u8 {
    let n = if len < 0 { 0 } else { len as usize };
    let mut s = String::new();
    if !ch.is_null() {
        for i in 0..n {
            let c = *ch.add(i);
            if let Some(c) = char::from_u32(c as u32) { s.push(c); }
        }
    }
    with_vm(|vm| to_obj(vm.alloc_string(&s))).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_get_string_length(_env: *mut *const JniNativeInterface, str_: *mut u8) -> i32 {
    let r = to_ref(str_);
    with_vm(|vm| vm.str_of(r).map(|s| s.chars().count() as i32).unwrap_or(0)).unwrap_or(0)
}

unsafe extern "C" fn jni_get_array_length(_env: *mut *const JniNativeInterface, arr: *mut u8) -> i32 {
    let r = to_ref(arr);
    with_vm(|vm| match vm.obj(r) { Ok(o) => match &o.data { ObjData::Array(a) => a.len() as i32, _ => 0 }, Err(_) => 0 }).unwrap_or(0)
}
unsafe extern "C" fn jni_new_byte_array(_env: *mut *const JniNativeInterface, len: i32) -> *mut u8 {
    with_vm(|vm| vm.alloc_array("[B", len.max(0) as usize, Val::Int(0)).map(to_obj).unwrap_or(core::ptr::null_mut())).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_new_int_array(_env: *mut *const JniNativeInterface, len: i32) -> *mut u8 {
    with_vm(|vm| vm.alloc_array("[I", len.max(0) as usize, Val::Int(0)).map(to_obj).unwrap_or(core::ptr::null_mut())).unwrap_or(core::ptr::null_mut())
}
/// Returns a leaked copy of the byte array; Release is a no-op.
unsafe extern "C" fn jni_get_byte_array_elements(_env: *mut *const JniNativeInterface, arr: *mut u8, is_copy: *mut u8) -> *mut u8 {
    let r = to_ref(arr);
    let bytes: Vec<u8> = with_vm(|vm| match vm.obj(r) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(), _ => Vec::new() }, Err(_) => Vec::new() }).unwrap_or_default();
    let mut boxed = bytes.into_boxed_slice();
    let p = boxed.as_mut_ptr();
    core::mem::forget(boxed);
    if !is_copy.is_null() { *is_copy = 1; }
    p
}
unsafe extern "C" fn jni_release_byte_array_elements(_env: *mut *const JniNativeInterface, _arr: *mut u8, _elems: *mut u8, _mode: i32) { }
unsafe extern "C" fn jni_get_int_array_region(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *mut i32) {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj(r) { if let ObjData::Array(a) = &o.data {
            for i in 0..len.max(0) as usize {
                let idx = start.max(0) as usize + i;
                if idx < a.len() && !buf.is_null() { *buf.add(i) = a[idx].as_int(); }
            }
        }}
    });
}
unsafe extern "C" fn jni_set_int_array_region(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *const i32) {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj_mut(r) { if let ObjData::Array(a) = &mut o.data {
            for i in 0..len.max(0) as usize {
                let idx = start.max(0) as usize + i;
                if idx < a.len() && !buf.is_null() { a[idx] = Val::Int(*buf.add(i)); }
            }
        }}
    });
}
unsafe extern "C" fn jni_get_byte_array_region(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *mut i8) {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj(r) { if let ObjData::Array(a) = &o.data {
            for i in 0..len.max(0) as usize {
                let idx = start.max(0) as usize + i;
                if idx < a.len() && !buf.is_null() { *buf.add(i) = a[idx].as_int() as i8; }
            }
        }}
    });
}
unsafe extern "C" fn jni_set_byte_array_region(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *const i8) {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj_mut(r) { if let ObjData::Array(a) = &mut o.data {
            for i in 0..len.max(0) as usize {
                let idx = start.max(0) as usize + i;
                if idx < a.len() && !buf.is_null() { a[idx] = Val::Int(*buf.add(i) as i32); }
            }
        }}
    });
}

#[repr(C)]
struct JniNativeMethod { name: *const i8, signature: *const i8, fn_ptr: *const u8 }

unsafe extern "C" fn jni_register_natives(_env: *mut *const JniNativeInterface, clazz: *mut u8, methods: *const JniNativeMethod, count: i32) -> i32 {
    let c = to_ref(clazz);
    let desc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    if desc.is_empty() || methods.is_null() || count <= 0 { return -1; }
    unsafe { let reg = REGISTERED.get_or_insert_with(BTreeMap::new); }
    for i in 0..count as usize {
        let m = &*methods.add(i);
        let name = if m.name.is_null() { String::new() } else { CStr::from_ptr(m.name).to_string_lossy().into_owned() };
        let sig = if m.signature.is_null() { String::new() } else { CStr::from_ptr(m.signature).to_string_lossy().into_owned() };
        unsafe { REGISTERED.as_mut().unwrap().insert((desc.clone(), name, sig), m.fn_ptr as usize); }
    }
    0
}
unsafe extern "C" fn jni_unregister_natives(_env: *mut *const JniNativeInterface, clazz: *mut u8, _methods: *const JniNativeMethod, _count: i32) -> i32 {
    let c = to_ref(clazz);
    let desc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    unsafe { if let Some(reg) = REGISTERED.as_mut() { reg.retain(|(d, _, _), _| d != &desc); } }
    0
}

unsafe extern "C" fn jni_monitor_enter(_env: *mut *const JniNativeInterface, _obj: *mut u8) -> i32 { 0 }
unsafe extern "C" fn jni_monitor_exit(_env: *mut *const JniNativeInterface, _obj: *mut u8) -> i32 { 0 }
unsafe extern "C" fn jni_get_java_vm(_env: *mut *const JniNativeInterface, vm_out: *mut *mut JavaVmHandle) -> i32 {
    if !vm_out.is_null() { *vm_out = java_vm(); }
    0
}

// ---------------------------------------------------------------------------
// Calling into a .so native
// ---------------------------------------------------------------------------

/// Convert a Java (VM) method descriptor signature into a JNI symbol suffix:
/// `Lpkg/Cls;` -> `Lpkg_Cls_`; `[I` -> `_3I`; `_` -> `_1`; `;` -> `_2`.
fn mangle(sig: &str) -> String {
    let mut out = String::new();
    for ch in sig.chars() {
        match ch {
            '/' => out.push('_'),
            '_' => out.push_str("_1"),
            ';' => out.push_str("_2"),
            '[' => out.push_str("_3"),
            c if c.is_ascii_alphanumeric() => out.push(c),
            _ => { out.push('_'); out.push_str(&format!("{:x}", ch as u32)); }
        }
    }
    out
}

/// Short JNI name (no argument signature): `Java_pkg_Cls_method`.
fn short_jni_name(desc: &str, method: &str) -> String {
    let cls = desc.trim_start_matches('L').trim_end_matches(';').replace('/', "_");
    format!("Java_{}_{}", cls, method.replace('_', "_1"))
}

/// Long JNI name (overloaded): `Java_pkg_Cls_method__sig`.
fn long_jni_name(desc: &str, method: &str, key: &str) -> String {
    let sig = jni_sig_of(key);
    format!("{}__{}", short_jni_name(desc, method), mangle(&sig))
}

/// Resolve a native symbol for (class, key) in the loaded .so images, using the Android
/// resolution order: RegisterNatives table -> short `Java_*` -> long `Java_*__<sig>`.
fn resolve_native_symbol(vm: &mut Vm, owner: &str, key: &str) -> Option<usize> {
    let name = key.split('(').next().unwrap_or(key);
    let sig = jni_sig_of(key);
    unsafe {
        if let Some(reg) = REGISTERED.as_ref() {
            if let Some(&p) = reg.get(&(String::from(owner), String::from(name), sig.clone())) { return Some(p); }
        }
    }
    // Static JNI naming: the Java method was declared in `owner` or an ancestor.
    let mut cur = Some(String::from(owner));
    while let Some(desc) = cur {
        let short = short_jni_name(&desc, name);
        if let Some(p) = vm.host.native_lookup_symbol(&short) { return Some(p); }
        let long = long_jni_name(&desc, name, key);
        if let Some(p) = vm.host.native_lookup_symbol(&long) { return Some(p); }
        cur = vm.superclass_of(&desc);
    }
    None
}

/// Invoke a JNI native function for `owner.key` with VM args.  Returns Ok(None) when no native
/// symbol exists (caller falls back to stubs / error).
pub fn dispatch_native(vm: &mut Vm, owner: &str, key: &str, args: &[Val]) -> Result<Option<Val>, VmError> {
    let Some(addr) = resolve_native_symbol(vm, owner, key) else { return Ok(None); };
    let is_static = vm.classes.get(owner).and_then(|c| c.methods.get(key)).map(|m| m.access & 0x0008 != 0).unwrap_or(key.starts_with("Java_"));
    let v = if is_static { call_jni_static(vm, owner, key, addr, args)? } else { call_jni(vm, owner, key, addr, args)? };
    Ok(Some(v))
}

/// Call a raw JNI function pointer: `(JNIEnv*, jobject|jclass, ...)` using System V AMD64
/// argument registers (rdi=env, rsi=jclass/jthis, rdx..=up to 4 more integer/pointer args).
pub fn call_jni(vm: &mut Vm, owner: &str, key: &str, addr: usize, args: &[Val]) -> Result<Val, VmError> {
    let (env, _jvm) = init_env();
    let ret = crate::vm::key_ret(key);
    let mut jvals: Vec<u64> = Vec::with_capacity(args.len());
    for v in args {
        jvals.push(match v {
            Val::Int(x) => *x as i64 as u64,
            Val::Long(x) => *x as u64,
            Val::Float(x) => x.to_bits() as u64,
            Val::Double(x) => x.to_bits(),
            Val::Ref(r) => *r as u64,
        });
    }
    if jvals.is_empty() { jvals.push(0); } // jclass = 0 (unused by most JNI_OnLoad-era natives)
    // `args[0]` is the receiver for virtual/static calls: instance -> jobject (this),
    // static -> the first declared-array argument remains args[1]...  Static calls pass the
    // jclass as the second argument on Android; callers that need it set it via `args[0]`.
    let mut regs = [0u64; 6];
    regs[0] = env as usize as u64;
    for i in 0..5 { if i < jvals.len() { regs[i + 1] = jvals[i]; } }
    let f: extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64 = unsafe { core::mem::transmute(addr) };
    let _ = &env;
    let prev = set_vm_ptr(vm);
    set_pending_exc(0);
    let out = f(regs[0], regs[1], regs[2], regs[3], regs[4], regs[5]);
    restore_vm_ptr(prev);
    if let Some(exc) = take_pending_exc() { return Err(VmError::Throw(exc)); }
    Ok(match ret {
        "V" => Val::Int(0),
        "Z" | "B" | "C" | "S" | "I" => Val::Int(out as i32),
        "J" => Val::Long(out as i64),
        "F" => Val::Float(f32::from_bits(out as u32)),
        "D" => Val::Double(f64::from_bits(out)),
        _ => Val::Ref(out as u32),
    })
}

/// Static native calls pass the declaring class (`jclass` object) as the second JNI argument.
pub fn call_jni_static(vm: &mut Vm, owner: &str, key: &str, addr: usize, args: &[Val]) -> Result<Val, VmError> {
    // args[0] IS the receiver slot used by VM static calls (usually unused); replace it with
    // the class object so C sees `(env, jclass)`.
    let cls = vm.alloc_class_obj(owner).unwrap_or(0);
    let mut full: Vec<Val> = Vec::with_capacity(args.len() + 1);
    full.push(Val::Ref(cls));
    full.extend_from_slice(args);
    call_jni(vm, owner, key, addr, &full)
}

/// Call `JNI_OnLoad(JavaVM*, void*)` on a freshly loaded library.  Returns the JNI version
/// reported by the library (or None when it has no JNI_OnLoad).
pub fn call_jni_on_load(vm: &mut Vm, addr: usize) -> Option<i32> {
    let (_env, jvm) = init_env();
    let f: extern "C" fn(*mut JavaVmHandle, *mut u8) -> i32 = unsafe { core::mem::transmute(addr) };
    let prev = set_vm_ptr(vm);
    let v = f(jvm, core::ptr::null_mut());
    restore_vm_ptr(prev);
    Some(v)
}

/// Load a native library by name for `System.loadLibrary`.  Tries `lib<name>.so`, the raw
/// name, and common lib prefixes; returns true when the library (or a cached copy) is loaded.
pub fn load_library(vm: &mut Vm, name: &str) -> bool {
    if vm.native_libs.iter().any(|l| l == name) { return true; }
    let candidates = [format!("lib{}.so", name), name.to_string(), format!("lib{}.so", name.trim_end_matches(".so"))];
    let mut loaded = false;
    for c in candidates.iter() {
        if vm.host.native_load_library(c) { loaded = true; break; }
    }
    if loaded {
        vm.native_libs.push(String::from(name));
        // Call JNI_OnLoad if the library defines it.
        if let Some(addr) = vm.host.native_lookup_symbol("JNI_OnLoad") {
            let v = call_jni_on_load(vm, addr);
            if let Some(ver) = v { vm.log_lines.push(format!("JNI_OnLoad({}) -> 0x{:x}", name, ver)); }
        }
    }
    loaded
}
