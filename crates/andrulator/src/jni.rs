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
pub const JNI_SETSTATICINTFIELD: usize = 159;
pub const JNI_SETSTATICLONGFIELD: usize = 160;
pub const JNI_GETSTATICINTFIELD: usize = 150;
pub const JNI_GETSTATICLONGFIELD: usize = 151;
pub const JNI_GETSTATICFLOATFIELD: usize = 152;
pub const JNI_GETSTATICDOUBLEFIELD: usize = 153;
pub const JNI_GETSTATICBOOLEANFIELD: usize = 146;
pub const JNI_GETSTATICBYTEFIELD: usize = 148;
pub const JNI_GETSTATICCHARFIELD: usize = 147;
pub const JNI_GETSTATICSHORTFIELD: usize = 149;
pub const JNI_SETSTATICFLOATFIELD: usize = 155;
pub const JNI_SETSTATICDOUBLEFIELD: usize = 156;
pub const JNI_SETSTATICBOOLEANFIELD: usize = 157;
pub const JNI_SETSTATICBYTEFIELD: usize = 158;
pub const JNI_SETSTATICCHARFIELD: usize = 161;
pub const JNI_SETSTATICSHORTFIELD: usize = 162;
pub const JNI_SETFLOATFIELD: usize = 106;
pub const JNI_SETDOUBLEFIELD: usize = 112;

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
/// Install the process-wide VM pointer so that JNI calls originating from native threads (e.g.
/// Flutter's platform task runner calling CallStaticVoidMethod(asyncWaitForVsync)) can reach the
/// VM through `with_vm`.  `call_jni` saves/restores the previous value, so an installed pointer
/// stays in effect across native calls.  Returns the previous pointer.
pub fn install_vm<'h>(vm: &mut Vm<'h>) -> usize {
    let p = vm as *mut Vm<'h> as usize;
    unsafe { let prev = VM_PTR; VM_PTR = p; prev }
}
pub fn uninstall_vm(prev: usize) { unsafe { VM_PTR = prev; } }
/// Roots held by native JNI reference handles (NewLocalRef / NewGlobalRef).
pub fn gc_jni_roots(out: &mut Vec<Ref>) {
    unsafe {
        if let Some(l) = LOCAL_REFS.as_ref() { for r in l.iter() { if *r != 0 { out.push(*r); } } }
        if let Some(l) = REMOTE_REFS.as_ref() { for r in l.iter() { if *r != 0 { out.push(*r); } } }
    }
}
fn with_vm<R>(f: impl FnOnce(&mut Vm<'static>) -> R) -> Option<R> {
    let p = unsafe { VM_PTR };
    if p == 0 { return None; }
    vm_gate_enter();
    let r = f(unsafe { &mut *(p as *mut Vm<'static>) });
    vm_gate_leave();
    Some(r)
}

/// Re-entrant process-wide gate serialising access to the VM arena.  The VM is single-threaded,
/// but Flutter's platform/raster/IO task runners are real OS threads that call back into the VM
/// through JNI (`with_vm`).  The main thread holds the gate while executing Java bytecode and
/// releases it around every native call (JNI or host native) so those threads can make progress.
/// NOTE: the gate must be released at *every* VM->native boundary, otherwise Dart's safepoint
/// (which waits for mutator threads that may be blocked on this gate) deadlocks.
extern "C" { fn pthread_self() -> usize; fn sched_yield(); fn usleep(usec: u32) -> i32; }
static GATE_OWNER: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static GATE_DEPTH: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
fn gate_tid() -> usize { unsafe { let t = pthread_self(); if t == 0 { 1 } else { t } } }
pub fn vm_gate_enter() {
    use core::sync::atomic::Ordering;
    let me = gate_tid();
    loop {
        if GATE_OWNER.compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed).is_ok() { GATE_DEPTH.store(1, Ordering::Release); return; }
        if GATE_OWNER.load(Ordering::Relaxed) == me { GATE_DEPTH.fetch_add(1, Ordering::AcqRel); return; }
        unsafe { sched_yield(); usleep(50); }
    }
}
pub fn vm_gate_leave() {
    use core::sync::atomic::Ordering;
    let me = gate_tid();
    if GATE_OWNER.load(Ordering::Relaxed) != me { return; }
    let d = GATE_DEPTH.load(Ordering::Acquire);
    if d <= 1 { GATE_DEPTH.store(0, Ordering::Release); GATE_OWNER.store(0, Ordering::Release); }
    else { GATE_DEPTH.store(d - 1, Ordering::Release); }
}
/// Release the gate (all recursion levels) before entering native code.  Returns the depth to
/// restore with `vm_gate_resume`.
pub fn vm_gate_suspend() -> usize {
    use core::sync::atomic::Ordering;
    let me = gate_tid();
    if GATE_OWNER.load(Ordering::Relaxed) != me { return 0; }
    let d = GATE_DEPTH.load(Ordering::Acquire);
    GATE_DEPTH.store(0, Ordering::Release);
    GATE_OWNER.store(0, Ordering::Release);
    d
}
pub fn vm_gate_resume(saved: usize) {
    use core::sync::atomic::Ordering;
    if saved == 0 { return; }
    let me = gate_tid();
    loop {
        if GATE_OWNER.compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed).is_ok() { GATE_DEPTH.store(saved, Ordering::Release); return; }
        if GATE_OWNER.load(Ordering::Relaxed) == me { GATE_DEPTH.fetch_add(saved, Ordering::AcqRel); return; }
        unsafe { sched_yield(); usleep(50); }
    }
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

unsafe extern "C" fn jni_unimplemented() -> i32 { 0 }
/// Report a JNI table slot that has no implementation yet (debug log + return 0).
fn unimpl_report(slot: usize) { with_vm(|vm| vm.debug_log(&format!("[jni] UNIMPLEMENTED slot {} called", slot))); }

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

macro_rules! unimpl_stubs {
    ($($n:expr => $f:ident),* $(,)?) => {
        $(unsafe extern "C" fn $f() -> i32 { unimpl_report($n); 0 })*
    };
}
macro_rules! fill_unimpl {
    ($t:expr; $($n:expr => $f:ident),* $(,)?) => { $( $t[$n] = $f as usize; )* };
}

unimpl_stubs!(
    0 => unimpl_0,
    1 => unimpl_1,
    2 => unimpl_2,
    3 => unimpl_3,
    4 => unimpl_4,
    5 => unimpl_5,
    6 => unimpl_6,
    7 => unimpl_7,
    8 => unimpl_8,
    9 => unimpl_9,
    10 => unimpl_10,
    11 => unimpl_11,
    12 => unimpl_12,
    13 => unimpl_13,
    14 => unimpl_14,
    15 => unimpl_15,
    16 => unimpl_16,
    17 => unimpl_17,
    18 => unimpl_18,
    19 => unimpl_19,
    20 => unimpl_20,
    21 => unimpl_21,
    22 => unimpl_22,
    23 => unimpl_23,
    24 => unimpl_24,
    25 => unimpl_25,
    26 => unimpl_26,
    27 => unimpl_27,
    28 => unimpl_28,
    29 => unimpl_29,
    30 => unimpl_30,
    31 => unimpl_31,
    32 => unimpl_32,
    33 => unimpl_33,
    34 => unimpl_34,
    35 => unimpl_35,
    36 => unimpl_36,
    37 => unimpl_37,
    38 => unimpl_38,
    39 => unimpl_39,
    40 => unimpl_40,
    41 => unimpl_41,
    42 => unimpl_42,
    43 => unimpl_43,
    44 => unimpl_44,
    45 => unimpl_45,
    46 => unimpl_46,
    47 => unimpl_47,
    48 => unimpl_48,
    49 => unimpl_49,
    50 => unimpl_50,
    51 => unimpl_51,
    52 => unimpl_52,
    53 => unimpl_53,
    54 => unimpl_54,
    55 => unimpl_55,
    56 => unimpl_56,
    57 => unimpl_57,
    58 => unimpl_58,
    59 => unimpl_59,
    60 => unimpl_60,
    61 => unimpl_61,
    62 => unimpl_62,
    63 => unimpl_63,
    64 => unimpl_64,
    65 => unimpl_65,
    66 => unimpl_66,
    67 => unimpl_67,
    68 => unimpl_68,
    69 => unimpl_69,
    70 => unimpl_70,
    71 => unimpl_71,
    72 => unimpl_72,
    73 => unimpl_73,
    74 => unimpl_74,
    75 => unimpl_75,
    76 => unimpl_76,
    77 => unimpl_77,
    78 => unimpl_78,
    79 => unimpl_79,
    80 => unimpl_80,
    81 => unimpl_81,
    82 => unimpl_82,
    83 => unimpl_83,
    84 => unimpl_84,
    85 => unimpl_85,
    86 => unimpl_86,
    87 => unimpl_87,
    88 => unimpl_88,
    89 => unimpl_89,
    90 => unimpl_90,
    91 => unimpl_91,
    92 => unimpl_92,
    93 => unimpl_93,
    94 => unimpl_94,
    95 => unimpl_95,
    96 => unimpl_96,
    97 => unimpl_97,
    98 => unimpl_98,
    99 => unimpl_99,
    100 => unimpl_100,
    101 => unimpl_101,
    102 => unimpl_102,
    103 => unimpl_103,
    104 => unimpl_104,
    105 => unimpl_105,
    106 => unimpl_106,
    107 => unimpl_107,
    108 => unimpl_108,
    109 => unimpl_109,
    110 => unimpl_110,
    111 => unimpl_111,
    112 => unimpl_112,
    113 => unimpl_113,
    114 => unimpl_114,
    115 => unimpl_115,
    116 => unimpl_116,
    117 => unimpl_117,
    118 => unimpl_118,
    119 => unimpl_119,
    120 => unimpl_120,
    121 => unimpl_121,
    122 => unimpl_122,
    123 => unimpl_123,
    124 => unimpl_124,
    125 => unimpl_125,
    126 => unimpl_126,
    127 => unimpl_127,
    128 => unimpl_128,
    129 => unimpl_129,
    130 => unimpl_130,
    131 => unimpl_131,
    132 => unimpl_132,
    133 => unimpl_133,
    134 => unimpl_134,
    135 => unimpl_135,
    136 => unimpl_136,
    137 => unimpl_137,
    138 => unimpl_138,
    139 => unimpl_139,
    140 => unimpl_140,
    141 => unimpl_141,
    142 => unimpl_142,
    143 => unimpl_143,
    144 => unimpl_144,
    145 => unimpl_145,
    146 => unimpl_146,
    147 => unimpl_147,
    148 => unimpl_148,
    149 => unimpl_149,
    150 => unimpl_150,
    151 => unimpl_151,
    152 => unimpl_152,
    153 => unimpl_153,
    154 => unimpl_154,
    155 => unimpl_155,
    156 => unimpl_156,
    157 => unimpl_157,
    158 => unimpl_158,
    159 => unimpl_159,
    160 => unimpl_160,
    161 => unimpl_161,
    162 => unimpl_162,
    163 => unimpl_163,
    164 => unimpl_164,
    165 => unimpl_165,
    166 => unimpl_166,
    167 => unimpl_167,
    168 => unimpl_168,
    169 => unimpl_169,
    170 => unimpl_170,
    171 => unimpl_171,
    172 => unimpl_172,
    173 => unimpl_173,
    174 => unimpl_174,
    175 => unimpl_175,
    176 => unimpl_176,
    177 => unimpl_177,
    178 => unimpl_178,
    179 => unimpl_179,
    180 => unimpl_180,
    181 => unimpl_181,
    182 => unimpl_182,
    183 => unimpl_183,
    184 => unimpl_184,
    185 => unimpl_185,
    186 => unimpl_186,
    187 => unimpl_187,
    188 => unimpl_188,
    189 => unimpl_189,
    190 => unimpl_190,
    191 => unimpl_191,
    192 => unimpl_192,
    193 => unimpl_193,
    194 => unimpl_194,
    195 => unimpl_195,
    196 => unimpl_196,
    197 => unimpl_197,
    198 => unimpl_198,
    199 => unimpl_199,
    200 => unimpl_200,
    201 => unimpl_201,
    202 => unimpl_202,
    203 => unimpl_203,
    204 => unimpl_204,
    205 => unimpl_205,
    206 => unimpl_206,
    207 => unimpl_207,
    208 => unimpl_208,
    209 => unimpl_209,
    210 => unimpl_210,
    211 => unimpl_211,
    212 => unimpl_212,
    213 => unimpl_213,
    214 => unimpl_214,
    215 => unimpl_215,
    216 => unimpl_216,
    217 => unimpl_217,
    218 => unimpl_218,
    219 => unimpl_219,
    220 => unimpl_220,
    221 => unimpl_221,
    222 => unimpl_222,
    223 => unimpl_223,
    224 => unimpl_224,
    225 => unimpl_225,
    226 => unimpl_226,
    227 => unimpl_227,
    228 => unimpl_228,
    229 => unimpl_229,
    230 => unimpl_230,
    231 => unimpl_231,
    232 => unimpl_232,
    233 => unimpl_233
);
/// init the env tables once.  Returns (JNIEnv*, JavaVM*).
pub fn init_env() -> (*mut *const JniNativeInterface, *mut JavaVmHandle) {
    unsafe {
        if ENV_INITED { return (jni_env_cell(), VM_HANDLE_PTR); }
        ENV_INITED = true;
        let mut t = [0usize; 234];
fill_unimpl!(t;
    0 => unimpl_0,
    1 => unimpl_1,
    2 => unimpl_2,
    3 => unimpl_3,
    4 => unimpl_4,
    5 => unimpl_5,
    6 => unimpl_6,
    7 => unimpl_7,
    8 => unimpl_8,
    9 => unimpl_9,
    10 => unimpl_10,
    11 => unimpl_11,
    12 => unimpl_12,
    13 => unimpl_13,
    14 => unimpl_14,
    15 => unimpl_15,
    16 => unimpl_16,
    17 => unimpl_17,
    18 => unimpl_18,
    19 => unimpl_19,
    20 => unimpl_20,
    21 => unimpl_21,
    22 => unimpl_22,
    23 => unimpl_23,
    24 => unimpl_24,
    25 => unimpl_25,
    26 => unimpl_26,
    27 => unimpl_27,
    28 => unimpl_28,
    29 => unimpl_29,
    30 => unimpl_30,
    31 => unimpl_31,
    32 => unimpl_32,
    33 => unimpl_33,
    34 => unimpl_34,
    35 => unimpl_35,
    36 => unimpl_36,
    37 => unimpl_37,
    38 => unimpl_38,
    39 => unimpl_39,
    40 => unimpl_40,
    41 => unimpl_41,
    42 => unimpl_42,
    43 => unimpl_43,
    44 => unimpl_44,
    45 => unimpl_45,
    46 => unimpl_46,
    47 => unimpl_47,
    48 => unimpl_48,
    49 => unimpl_49,
    50 => unimpl_50,
    51 => unimpl_51,
    52 => unimpl_52,
    53 => unimpl_53,
    54 => unimpl_54,
    55 => unimpl_55,
    56 => unimpl_56,
    57 => unimpl_57,
    58 => unimpl_58,
    59 => unimpl_59,
    60 => unimpl_60,
    61 => unimpl_61,
    62 => unimpl_62,
    63 => unimpl_63,
    64 => unimpl_64,
    65 => unimpl_65,
    66 => unimpl_66,
    67 => unimpl_67,
    68 => unimpl_68,
    69 => unimpl_69,
    70 => unimpl_70,
    71 => unimpl_71,
    72 => unimpl_72,
    73 => unimpl_73,
    74 => unimpl_74,
    75 => unimpl_75,
    76 => unimpl_76,
    77 => unimpl_77,
    78 => unimpl_78,
    79 => unimpl_79,
    80 => unimpl_80,
    81 => unimpl_81,
    82 => unimpl_82,
    83 => unimpl_83,
    84 => unimpl_84,
    85 => unimpl_85,
    86 => unimpl_86,
    87 => unimpl_87,
    88 => unimpl_88,
    89 => unimpl_89,
    90 => unimpl_90,
    91 => unimpl_91,
    92 => unimpl_92,
    93 => unimpl_93,
    94 => unimpl_94,
    95 => unimpl_95,
    96 => unimpl_96,
    97 => unimpl_97,
    98 => unimpl_98,
    99 => unimpl_99,
    100 => unimpl_100,
    101 => unimpl_101,
    102 => unimpl_102,
    103 => unimpl_103,
    104 => unimpl_104,
    105 => unimpl_105,
    106 => unimpl_106,
    107 => unimpl_107,
    108 => unimpl_108,
    109 => unimpl_109,
    110 => unimpl_110,
    111 => unimpl_111,
    112 => unimpl_112,
    113 => unimpl_113,
    114 => unimpl_114,
    115 => unimpl_115,
    116 => unimpl_116,
    117 => unimpl_117,
    118 => unimpl_118,
    119 => unimpl_119,
    120 => unimpl_120,
    121 => unimpl_121,
    122 => unimpl_122,
    123 => unimpl_123,
    124 => unimpl_124,
    125 => unimpl_125,
    126 => unimpl_126,
    127 => unimpl_127,
    128 => unimpl_128,
    129 => unimpl_129,
    130 => unimpl_130,
    131 => unimpl_131,
    132 => unimpl_132,
    133 => unimpl_133,
    134 => unimpl_134,
    135 => unimpl_135,
    136 => unimpl_136,
    137 => unimpl_137,
    138 => unimpl_138,
    139 => unimpl_139,
    140 => unimpl_140,
    141 => unimpl_141,
    142 => unimpl_142,
    143 => unimpl_143,
    144 => unimpl_144,
    145 => unimpl_145,
    146 => unimpl_146,
    147 => unimpl_147,
    148 => unimpl_148,
    149 => unimpl_149,
    150 => unimpl_150,
    151 => unimpl_151,
    152 => unimpl_152,
    153 => unimpl_153,
    154 => unimpl_154,
    155 => unimpl_155,
    156 => unimpl_156,
    157 => unimpl_157,
    158 => unimpl_158,
    159 => unimpl_159,
    160 => unimpl_160,
    161 => unimpl_161,
    162 => unimpl_162,
    163 => unimpl_163,
    164 => unimpl_164,
    165 => unimpl_165,
    166 => unimpl_166,
    167 => unimpl_167,
    168 => unimpl_168,
    169 => unimpl_169,
    170 => unimpl_170,
    171 => unimpl_171,
    172 => unimpl_172,
    173 => unimpl_173,
    174 => unimpl_174,
    175 => unimpl_175,
    176 => unimpl_176,
    177 => unimpl_177,
    178 => unimpl_178,
    179 => unimpl_179,
    180 => unimpl_180,
    181 => unimpl_181,
    182 => unimpl_182,
    183 => unimpl_183,
    184 => unimpl_184,
    185 => unimpl_185,
    186 => unimpl_186,
    187 => unimpl_187,
    188 => unimpl_188,
    189 => unimpl_189,
    190 => unimpl_190,
    191 => unimpl_191,
    192 => unimpl_192,
    193 => unimpl_193,
    194 => unimpl_194,
    195 => unimpl_195,
    196 => unimpl_196,
    197 => unimpl_197,
    198 => unimpl_198,
    199 => unimpl_199,
    200 => unimpl_200,
    201 => unimpl_201,
    202 => unimpl_202,
    203 => unimpl_203,
    204 => unimpl_204,
    205 => unimpl_205,
    206 => unimpl_206,
    207 => unimpl_207,
    208 => unimpl_208,
    209 => unimpl_209,
    210 => unimpl_210,
    211 => unimpl_211,
    212 => unimpl_212,
    213 => unimpl_213,
    214 => unimpl_214,
    215 => unimpl_215,
    216 => unimpl_216,
    217 => unimpl_217,
    218 => unimpl_218,
    219 => unimpl_219,
    220 => unimpl_220,
    221 => unimpl_221,
    222 => unimpl_222,
    223 => unimpl_223,
    224 => unimpl_224,
    225 => unimpl_225,
    226 => unimpl_226,
    227 => unimpl_227,
    228 => unimpl_228,
    229 => unimpl_229,
    230 => unimpl_230,
    231 => unimpl_231,
    232 => unimpl_232,
    233 => unimpl_233
);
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
        set!(JNI_NEWOBJECT, andr_jni_new_object_bridge);
        set!(JNI_NEWOBJECTV, jni_new_object_v);
        set!(JNI_NEWOBJECTA, jni_new_object_a);
        set!(JNI_GETOBJECTCLASS, jni_get_object_class);
        set!(JNI_ISINSTANCEOF, jni_is_instance_of);
        set!(JNI_GETMETHODID, jni_get_method_id);
        set!(JNI_CALLVOIDMETHOD, jni_call_void_method);
        set!(JNI_CALLVOIDMETHODV, jni_call_void_method_v);
        // Call*MethodV variants (slots 35, 38, 41, 44, 47, 50, 53, 56, 59, 62 ...)
        set!(35, jni_call_object_method_v);
        set!(38, jni_call_boolean_method_v);
        set!(56, jni_call_float_method_v);
        set!(59, jni_call_double_method_v);
        set!(57, jni_call_float_method_a);
        set!(60, jni_call_double_method_a);
        set!(50, jni_call_int_method_v);
        set!(53, jni_call_long_method_v);
        set!(32, jni_is_instance_of);
        set!(33, jni_get_method_id);
        set!(JNI_CALLVOIDMETHODA, jni_call_void_method_a);
        set!(36, jni_call_object_method_a);
        set!(39, jni_call_boolean_method_a);
        set!(45, jni_call_float_method_a);
        set!(48, jni_call_double_method_a);
        set!(51, jni_call_int_method_a);
        set!(54, jni_call_long_method_a);
        set!(JNI_CALLINTMETHOD, jni_call_int_method);
        set!(JNI_CALLBOOLEANMETHOD, jni_call_boolean_method);
        set!(JNI_CALLLONGMETHOD, jni_call_long_method);
        set!(JNI_CALLOBJECTMETHOD, jni_call_object_method);
        set!(JNI_GETFIELDID, jni_get_field_id);
        set!(JNI_GETINTFIELD, jni_get_int_field);
        set!(JNI_SETINTFIELD, jni_set_int_field);
        set!(JNI_GETLONGFIELD, jni_get_long_field);
        set!(JNI_SETLONGFIELD, jni_set_long_field);
        set!(JNI_GETBOOLEANFIELD, jni_get_boolean_field);
        set!(97, jni_set_boolean_field);
        set!(JNI_GETFLOATFIELD, jni_get_float_field);
        set!(106, jni_set_float_field);
        set!(JNI_GETDOUBLEFIELD, jni_get_double_field);
        set!(112, jni_set_double_field);
        set!(JNI_GETOBJECTFIELD, jni_get_object_field);
        set!(JNI_SETOBJECTFIELD, jni_set_object_field);
        set!(JNI_GETSTATICOBJECTFIELD, jni_get_static_object_field);
        set!(JNI_SETSTATICOBJECTFIELD, jni_set_static_object_field);
        set!(JNI_GETSTATICINTFIELD, jni_get_static_int_field);
        set!(JNI_SETSTATICINTFIELD, jni_set_static_int_field);
        set!(JNI_GETSTATICLONGFIELD, jni_get_static_long_field);
        set!(JNI_SETSTATICLONGFIELD, jni_set_static_long_field);
        set!(JNI_GETSTATICFLOATFIELD, jni_get_static_float_field);
        set!(JNI_GETSTATICDOUBLEFIELD, jni_get_static_double_field);
        set!(JNI_GETSTATICBOOLEANFIELD, jni_get_static_boolean_field);
        set!(JNI_GETSTATICBYTEFIELD, jni_get_static_byte_field);
        set!(JNI_GETSTATICCHARFIELD, jni_get_static_char_field);
        set!(JNI_GETSTATICSHORTFIELD, jni_get_static_short_field);
        set!(JNI_SETSTATICFLOATFIELD, jni_set_static_float_field);
        set!(JNI_SETSTATICDOUBLEFIELD, jni_set_static_double_field);
        set!(JNI_SETSTATICBOOLEANFIELD, jni_set_static_boolean_field);
        set!(JNI_SETSTATICBYTEFIELD, jni_set_static_byte_field);
        set!(JNI_SETSTATICCHARFIELD, jni_set_static_char_field);
        set!(JNI_SETSTATICSHORTFIELD, jni_set_static_short_field);
        set!(JNI_GETSTATICMETHODID, jni_get_static_method_id);
        set!(JNI_CALLSTATICINTMETHOD, jni_call_static_int_method);
        set!(JNI_CALLSTATICVOIDMETHOD, jni_call_static_void_method);
        set!(JNI_CALLSTATICOBJECTMETHOD, jni_call_static_object_method);
        set!(115, jni_call_static_object_method_v);
        set!(116, jni_call_static_object_method_a);
        set!(118, jni_call_static_boolean_method_v);
        set!(119, jni_call_static_boolean_method_a);
        set!(130, jni_call_static_int_method_v);
        set!(131, jni_call_static_int_method_a);
        set!(133, jni_call_static_long_method_v);
        set!(134, jni_call_static_long_method_a);
        set!(136, jni_call_static_float_method_v);
        set!(137, jni_call_static_float_method_a);
        set!(139, jni_call_static_double_method_v);
        set!(140, jni_call_static_double_method_a);
        set!(142, jni_call_static_void_method_v);
        set!(143, jni_call_static_void_method_a);
        set!(JNI_GETSTATICFIELDID, jni_get_static_field_id);
        set!(JNI_NEWSTRINGUTF, jni_new_string_utf);
        set!(JNI_GETSTRINGUTFCHARS, jni_get_string_utf_chars);
        set!(JNI_RELEASESTRINGUTFCHARS, jni_release_string_utf_chars);
        set!(JNI_GETSTRINGUTFLENGTH, jni_get_string_utf_length);
        set!(JNI_NEWSTRING, jni_new_string);
        set!(JNI_GETSTRINGLENGTH, jni_get_string_length);
        set!(165, jni_get_string_chars);
        set!(166, jni_release_string_chars);
        set!(JNI_GETARRAYLENGTH, jni_get_array_length);
        set!(JNI_NEWBYTEARRAY, jni_new_byte_array);
        set!(JNI_NEWINTARRAY, jni_new_int_array);
        set!(JNI_GETBYTEARRAYELEMENTS, jni_get_byte_array_elements);
        set!(JNI_RELEASEBYTEARRAYELEMENTS, jni_release_byte_array_elements);
        set!(JNI_GETINTARRAYREGION, jni_get_int_array_region);
        set!(JNI_SETINTARRAYREGION, jni_set_int_array_region);
        set!(JNI_GETBYTEARRAYREGION, jni_get_byte_array_region);
        set!(JNI_SETBYTEARRAYREGION, jni_set_byte_array_region);
        set!(JNI_NEWOBJECTARRAY, jni_new_object_array);
        set!(JNI_GETOBJECTARRAYELEMENT, jni_get_object_array_element);
        set!(JNI_SETOBJECTARRAYELEMENT, jni_set_object_array_element);
        set!(175, jni_new_boolean_array);
        set!(177, jni_new_char_array);
        set!(178, jni_new_short_array);
        set!(180, jni_new_long_array);
        set!(181, jni_new_float_array);
        set!(182, jni_new_double_array);
        set!(183, jni_get_boolean_array_elements);
        set!(185, jni_get_char_array_elements);
        set!(186, jni_get_short_array_elements);
        set!(187, jni_get_int_array_elements);
        set!(188, jni_get_long_array_elements);
        set!(189, jni_get_float_array_elements);
        set!(190, jni_get_double_array_elements);
        set!(191, jni_release_boolean_array_elements);
        set!(193, jni_release_char_array_elements);
        set!(194, jni_release_short_array_elements);
        set!(195, jni_release_int_array_elements);
        set!(196, jni_release_long_array_elements);
        set!(197, jni_release_float_array_elements);
        set!(198, jni_release_double_array_elements);
        set!(199, jni_get_boolean_array_region);
        set!(201, jni_get_char_array_region);
        set!(202, jni_get_short_array_region);
        set!(203, jni_get_int_array_region);
        set!(204, jni_get_long_array_region);
        set!(205, jni_get_float_array_region);
        set!(206, jni_get_double_array_region);
        set!(207, jni_set_boolean_array_region);
        set!(208, jni_set_byte_array_region);
        set!(209, jni_set_char_array_region);
        set!(210, jni_set_short_array_region);
        set!(211, jni_set_int_array_region);
        set!(212, jni_set_long_array_region);
        set!(213, jni_set_float_array_region);
        set!(214, jni_set_double_array_region);
        set!(220, jni_get_string_region);
        set!(221, jni_get_string_utf_region);
        set!(222, jni_get_byte_array_elements_critical);
        set!(223, jni_release_byte_array_elements_critical);
        set!(224, jni_get_string_critical);
        set!(225, jni_release_string_critical);
        set!(229, jni_new_direct_byte_buffer);
        set!(230, jni_get_direct_buffer_address);
        set!(231, jni_get_direct_buffer_capacity);
        set!(226, jni_new_weak_global_ref);
        set!(227, jni_delete_weak_global_ref);
        set!(229, jni_new_direct_byte_buffer);
        set!(230, jni_get_direct_buffer_address);
        set!(231, jni_get_direct_buffer_capacity);
        set!(JNI_REGISTERNATIVES, jni_register_natives);
        set!(JNI_UNREGISTERNATIVES, jni_unregister_natives);
        set!(JNI_MONITORENTER, jni_monitor_enter);
        set!(JNI_MONITOREXIT, jni_monitor_exit);
        set!(JNI_GETJAVAVM, jni_get_java_vm);
        // JNIInvokeInterface_ (jni.h): reserved0..2, DestroyJavaVM(3), AttachCurrentThread(4),
        // DetachCurrentThread(5), GetEnv(6), AttachCurrentThreadAsDaemon(7).
        let v: [usize; 8] = [jni_unimpl_vm as usize, jni_unimpl_vm as usize, jni_unimpl_vm as usize,
            jni_destroy_java_vm as usize, jni_attach_current_thread as usize, jni_detach_current_thread as usize,
            jni_get_env as usize, jni_attach_current_thread as usize];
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

fn jni_trace(msg: &str) { with_vm(|vm| vm.debug_log(msg)); }
static mut LAST_CLASS_DESC: *const u8 = core::ptr::null();
unsafe extern "C" fn jni_find_class(_env: *mut *const JniNativeInterface, name: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    let desc = if n.starts_with('[') { n.clone() } else { format!("L{};", n.replace('.', "/")) };
    LAST_CLASS_DESC = intern_key(&desc) as *const u8;
    let r = with_vm(|vm| {
        vm.debug_log(&format!("[jni] FindClass {}", n));
        let loaded = vm.ensure_class(&desc).is_ok();
        if !loaded && !vm.classes.contains_key(&desc) {
            vm.debug_log(&format!("[jni] FindClass FAILED: {}", n));
            let ex = match vm.make_exception("Ljava/lang/ClassNotFoundException;", &n) { VmError::Throw(e) => e, _ => 0 };
            set_pending_exc(ex);
            return core::ptr::null_mut();
        }
        match vm.alloc_class_obj(&desc) {
            Ok(r) => { vm.debug_log(&format!("[jni] FindClass OK {} -> {:#x}", n, r)); to_obj(r) }
            Err(_) => { vm.debug_log(&format!("[jni] FindClass ALLOC FAIL {}", n)); core::ptr::null_mut() }
        }
    }).unwrap_or(core::ptr::null_mut());
    r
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
unsafe fn new_object_varargs(clazz: *mut u8, mid: *mut u8, gp: [u64; 3], fp: [u64; 4]) -> *mut u8 {
    let c = to_ref(clazz);
    let ctor = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let sig = jni_sig_of(&ctor);
    let params = crate::vm::parse_param_descs(params_of(&sig));
    let mut av: Vec<Val> = Vec::new();
    let (mut gi, mut fi) = (0usize, 0usize);
    for p in params.iter() {
        match p.as_str() {
            "F" => { let bits = if fi < fp.len() { fp[fi] } else { 0 }; fi += 1; av.push(Val::Float(f32::from_bits(bits as u32))); }
            "D" => { let bits = if fi < fp.len() { fp[fi] } else { 0 }; fi += 1; av.push(Val::Double(f64::from_bits(bits))); }
            "J" => { let v = if gi < gp.len() { gp[gi] } else { 0 }; gi += 1; av.push(Val::Long(v as i64)); }
            "Z" | "B" | "C" | "S" | "I" => { let v = if gi < gp.len() { gp[gi] } else { 0 }; gi += 1; av.push(Val::Int(v as i32)); }
            _ => { let v = if gi < gp.len() { gp[gi] } else { 0 }; gi += 1; av.push(Val::Ref(v as u32)); }
        }
    }
    with_vm(|vm| {
        let desc = vm.class_obj_desc(c).unwrap_or_default();
        if desc.is_empty() { return core::ptr::null_mut(); }
        let _ = vm.ensure_class(&desc);
        let obj = match vm.alloc_obj(&desc) { Ok(o) => o, Err(_) => return core::ptr::null_mut() };
        match vm.invoke_virtual(obj, &ctor, &av) {
            Ok(_) => to_obj(obj),
            Err(VmError::Throw(e)) => { set_pending_exc(e); core::ptr::null_mut() }
            Err(_) => core::ptr::null_mut(),
        }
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
/// JNI `NewObject` is a C variadic function: `jobject NewObject(JNIEnv*, jclass, jmethodID, ...)`.
/// After env (rdi), clazz (rsi) and mid (rdx), the constructor arguments arrive directly in
/// rcx/r8/r9 (GP) and xmm0..3 (FP) — NOT as a jvalue* array.  This asm function is installed
/// directly as the JNI table slot for NewObject.
#[repr(C)]
pub struct NewObjectArgs {
    pub gp: [u64; 3],
    pub fp: [u64; 4],
    pub clazz: usize,
    pub mid: usize,
}
core::arch::global_asm!(
    ".text",
    ".globl andr_jni_new_object_bridge",
    ".type andr_jni_new_object_bridge,@function",
    "andr_jni_new_object_bridge:",
    "push rbp",
    "mov rbp, rsp",
    "sub rsp, 80",
    // struct NewObjectArgs: gp[3]@0x00, fp[4]@0x18, clazz@0x38, mid@0x40
    "mov [rsp + 0x00], rcx",
    "mov [rsp + 0x08], r8",
    "mov [rsp + 0x10], r9",
    "movq [rsp + 0x18], xmm0",
    "movq [rsp + 0x20], xmm1",
    "movq [rsp + 0x28], xmm2",
    "movq [rsp + 0x30], xmm3",
    "mov [rsp + 0x38], rsi",
    "mov [rsp + 0x40], rdx",
    "mov rdi, rsp",
    "call andr_jni_new_object_dispatch",
    "leave",
    "ret",
);
extern "C" { fn andr_jni_new_object_bridge(); }
#[no_mangle]
extern "C" fn andr_jni_new_object_dispatch(a: *const NewObjectArgs) -> *mut u8 {
    let a = unsafe { &*a };
    unsafe { new_object_varargs(a.clazz as *mut u8, a.mid as *mut u8, a.gp, a.fp) }
}

/// `NewObject` table slot: the asm trampoline captures the variadic register args.
unsafe extern "C" fn jni_new_object(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8) -> *mut u8 {
    // Should not be reached (slot points to the asm bridge); fall back to no-arg construction.
    new_object_varargs(clazz, mid, [0; 3], [0; 4])
}

unsafe extern "C" fn jni_new_object_v(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, _args: *mut u8) -> *mut u8 {
    new_object_impl(clazz, mid, core::ptr::null())
}
unsafe extern "C" fn jni_new_object_a(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *const u64) -> *mut u8 {
    new_object_impl(clazz, mid, args)
}

unsafe extern "C" fn jni_get_object_class(_env: *mut *const JniNativeInterface, obj: *mut u8) -> *mut u8 {
    jni_trace("jni_get_object_class");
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
    jni_trace("jni_get_method_id");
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
    if key.starts_with("invokePlatformMessageResponseCallback(") || key.starts_with("invokePlatformMessageEmptyResponseCallback(") {
        let mut head: Vec<u8> = Vec::new();
        for a in av.iter() {
            match a {
                Val::Ref(r) if *r != 0 => {
                    if let Ok(Val::Ref(arr)) = vm.get_instance_field(*r, "hb") {
                        if let Ok(o) = vm.obj(arr) { if let crate::vm::ObjData::Array(v) = &o.data { head = v.iter().take(32).map(|x| (x.as_int() & 0xff) as u8).collect(); } }
                    }
                }
                Val::Int(v) => head.extend_from_slice(&v.to_le_bytes()),
                Val::Long(v) => head.extend_from_slice(&v.to_le_bytes()),
                _ => {}
            }
        }
        vm.debug_log(&format!("[jni] JAVA->DART reply {} bytes={:02x?}", key, &head[..head.len().min(32)]));
    }
    if key.starts_with("handlePlatformMessage(") || key.starts_with("handlePlatformMessageResponse(") {
        let mut ch = String::new();
        let mut head: Vec<u8> = Vec::new();
        for (i, a) in av.iter().enumerate() {
            match a {
                Val::Ref(r) if i == 0 && key.starts_with("handlePlatformMessage(") => { ch = vm.str_of(*r).map(String::from).unwrap_or_default(); }
                Val::Ref(r) if *r != 0 => {
                    if let Ok(Val::Ref(arr)) = vm.get_instance_field(*r, "hb") {
                        if let Ok(o) = vm.obj(arr) { if let crate::vm::ObjData::Array(v) = &o.data { head = v.iter().take(48).map(|x| (x.as_int() & 0xff) as u8).collect(); } }
                    }
                }
                Val::Int(v) => head.extend_from_slice(&v.to_le_bytes()),
                Val::Long(v) => head.extend_from_slice(&v.to_le_bytes()),
                _ => {}
            }
        }
        vm.debug_log(&format!("[jni] DART->JAVA {} ch={:?} bytes={:02x?}", key, ch, &head[..head.len().min(40)]));
    }
    let r = match vm.invoke_virtual(recv, key, &av) {
        Ok(v) => v,
        Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) }
        Err(err) => { vm.log_lines.push(format!("[jni] call {}.{} failed: {:?} recv={} cls={}", cls, key, err.msg(), recv, cls)); if key.starts_with("handlePlatformMessage(") { vm.debug_log(&format!("[jni] handlePlatformMessage FATAL {}: {}", cls, err.msg())); } Val::Int(0) }
    };
    if key.starts_with("handlePlatformMessage(") {
        let ex = peek_pending_exc();
        if ex != 0 {
            let es = vm.exc_message(ex);
            vm.debug_log(&format!("[jni] handlePlatformMessage raised {:?}", es));
        } else {
            vm.debug_log(&format!("[jni] handlePlatformMessage ok ret={:?}", r));
        }
    }
    r
}
unsafe fn call_variadic_static(vm: &mut Vm, desc: &str, key: &str, regs: &[u64; 6]) -> Val {
    let sig = jni_sig_of(key);
    let av = vals_from_regs(&sig, regs);
    vm.debug_log(&format!("[jni] call_variadic_static {}.{} regs0={:x}", desc, key, regs[0]));
    match vm.invoke_static(desc, key, &av) {
        Ok(v) => v,
        Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) }
        Err(err) => { vm.debug_log(&format!("[jni] call_variadic_static {}.{} ERR {:?}", desc, key, err.msg())); Val::Int(0) }
    }
}

macro_rules! variadic_call {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8,
                                    a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> $ret {
            let r = to_ref(obj);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let regs = [a1, a2, a3, a4, a5, a6];
            jni_trace(&format!("[jni] Call* {} regs0={:x}", key, a1));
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
                let _ = a1;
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

macro_rules! variadic_static_call_v {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *mut u8) -> $ret {
            let c = to_ref(clazz);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let regs = va_list_gp_regs(args);
            let v = with_vm(|vm| {
                let desc = vm.class_obj_desc(c).unwrap_or_default();
                let _ = (&desc, &key);
                call_variadic_static(vm, &desc, &key, &regs)
            }).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv; f(v)
        }
    };
}
variadic_static_call_v!(jni_call_static_int_method_v, i32, |v| v.as_int());
variadic_static_call_v!(jni_call_static_boolean_method_v, u8, |v| v.as_int() as u8);
variadic_static_call_v!(jni_call_static_long_method_v, i64, |v| v.as_long());
variadic_static_call_v!(jni_call_static_object_method_v, *mut u8, |v| to_obj(v.as_ref()));
variadic_static_call_v!(jni_call_static_void_method_v, (), |_| ());
unsafe extern "C" fn jni_call_static_float_method_v(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *mut u8) -> f32 {
    let c = to_ref(clazz);
    let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let regs = va_list_gp_regs(args);
    let v = with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); call_variadic_static(vm, &desc, &key, &regs) }).unwrap_or(Val::Int(0));
    match v { Val::Float(f) => f, Val::Double(d) => d as f32, _ => v.as_int() as f32 }
}
unsafe extern "C" fn jni_call_static_double_method_v(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *mut u8) -> f64 {
    let c = to_ref(clazz);
    let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let regs = va_list_gp_regs(args);
    let v = with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); call_variadic_static(vm, &desc, &key, &regs) }).unwrap_or(Val::Int(0));
    match v { Val::Float(f) => f as f64, Val::Double(d) => d, _ => v.as_int() as f64 }
}
macro_rules! jvalue_static_call {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, clazz: *mut u8, mid: *mut u8, args: *const u64) -> $ret {
            let c = to_ref(clazz);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let v = with_vm(|vm| {
                let desc = vm.class_obj_desc(c).unwrap_or_default();
                let sig = jni_sig_of(&key);
                let av = args_from_jvalues(vm, args, &sig);
                match vm.invoke_static(&desc, &key, &av) { Ok(v) => v, Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) } Err(_) => Val::Int(0) }
            }).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv; f(v)
        }
    };
}
jvalue_static_call!(jni_call_static_int_method_a, i32, |v| v.as_int());
jvalue_static_call!(jni_call_static_boolean_method_a, u8, |v| v.as_int() as u8);
jvalue_static_call!(jni_call_static_long_method_a, i64, |v| v.as_long());
jvalue_static_call!(jni_call_static_object_method_a, *mut u8, |v| to_obj(v.as_ref()));
jvalue_static_call!(jni_call_static_void_method_a, (), |_| ());
jvalue_static_call!(jni_call_static_float_method_a, f32, |v| match v { Val::Float(f) => f, _ => v.as_int() as f32 });
jvalue_static_call!(jni_call_static_double_method_a, f64, |v| match v { Val::Float(f) => f as f64, Val::Double(d) => d, _ => v.as_int() as f64 });

// `A` (jvalue array) variants: args pointer in the 4th GP register.
/// Decode a SysV x86_64 `va_list` into up to 6 GP register slots (as `u64`).
unsafe fn va_list_gp_regs(ap: *mut u8) -> [u64; 6] {
    let mut out = [0u64; 6];
    if ap.is_null() { return out; }
    let gp_offset = *(ap as *const u32) as usize;
    let overflow = *(ap as *const *const u8).add(1);
    let reg_save = *(ap as *const *const u8).add(2);
    let mut n = 0usize;
    let mut off = gp_offset;
    while off < 48 && n < 6 {
        if !reg_save.is_null() { out[n] = *(reg_save.add(off) as *const u64); }
        off += 8; n += 1;
    }
    let mut o = overflow;
    while n < 6 && !o.is_null() {
        out[n] = *(o as *const u64);
        o = o.add(8); n += 1;
    }
    out
}
macro_rules! variadic_call_v {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8, args: *mut u8) -> $ret {
            let r = to_ref(obj);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let regs = va_list_gp_regs(args);
            let v = with_vm(|vm| call_variadic_vm(vm, r, &key, &regs)).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv;
            f(v)
        }
    };
}
variadic_call_v!(jni_call_int_method_v, i32, |v| v.as_int());
variadic_call_v!(jni_call_boolean_method_v, u8, |v| v.as_int() as u8);
variadic_call_v!(jni_call_long_method_v, i64, |v| v.as_long());
variadic_call_v!(jni_call_object_method_v, *mut u8, |v| to_obj(v.as_ref()));
variadic_call_v!(jni_call_void_method_v, (), |_| ());
unsafe extern "C" fn jni_call_float_method_v(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8, args: *mut u8) -> f32 {
    let r = to_ref(obj);
    let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let regs = va_list_gp_regs(args);
    let v = with_vm(|vm| call_variadic_vm(vm, r, &key, &regs)).unwrap_or(Val::Int(0));
    match v { Val::Float(f) => f, Val::Double(d) => d as f32, _ => v.as_int() as f32 }
}
unsafe extern "C" fn jni_call_double_method_v(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8, args: *mut u8) -> f64 {
    let r = to_ref(obj);
    let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
    let regs = va_list_gp_regs(args);
    let v = with_vm(|vm| call_variadic_vm(vm, r, &key, &regs)).unwrap_or(Val::Int(0));
    match v { Val::Float(f) => f as f64, Val::Double(d) => d, _ => v.as_int() as f64 }
}
// A (jvalue array) variants for int/bool/long/object/float/double
macro_rules! jvalue_call {
    ($name:ident, $ret:ty, $conv:expr) => {
        unsafe extern "C" fn $name(_env: *mut *const JniNativeInterface, obj: *mut u8, mid: *mut u8, args: *const u64) -> $ret {
            let r = to_ref(obj);
            let key = CStr::from_ptr(mid as *const i8).to_string_lossy().into_owned();
            let v = with_vm(|vm| {
                let sig = jni_sig_of(&key);
                let av = args_from_jvalues(vm, args, &sig);
                match vm.invoke_virtual(r, &key, &av) {
                    Ok(v) => v,
                    Err(VmError::Throw(e)) => { set_pending_exc(e); Val::Int(0) }
                    Err(_) => Val::Int(0),
                }
            }).unwrap_or(Val::Int(0));
            let f: fn(Val) -> $ret = $conv; f(v)
        }
    };
}
jvalue_call!(jni_call_int_method_a, i32, |v| v.as_int());
jvalue_call!(jni_call_boolean_method_a, u8, |v| v.as_int() as u8);
jvalue_call!(jni_call_long_method_a, i64, |v| v.as_long());
jvalue_call!(jni_call_object_method_a, *mut u8, |v| to_obj(v.as_ref()));
jvalue_call!(jni_call_float_method_a, f32, |v| match v { Val::Float(f) => f, _ => v.as_int() as f32 });
jvalue_call!(jni_call_double_method_a, f64, |v| match v { Val::Float(f) => f as f64, Val::Double(d) => d, _ => v.as_int() as f64 });
jvalue_call!(jni_call_void_method_a2, (), |_| ());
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
    let sg = if _sig.is_null() { String::new() } else { CStr::from_ptr(_sig).to_string_lossy().into_owned() };
    let c = to_ref(clazz);
    let cdesc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    jni_trace(&format!("[jni] GetFieldID {}.{} {} -> intern", cdesc, n, sg));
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
    { let n = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned(); jni_trace(&format!("[jni] GetObjectField obj={:#x} {}", r, n)); }
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => to_obj(v.as_ref()), Err(_) => core::ptr::null_mut() }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_set_object_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: *mut u8) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Ref(to_ref(v))); });
}

unsafe extern "C" fn jni_get_long_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> i64 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => v.as_long(), Err(_) => 0 }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_long_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: i64) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Long(v)); });
}
unsafe extern "C" fn jni_get_boolean_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> u8 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => v.as_int() as u8, Err(_) => 0 }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_boolean_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: u8) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Int(if v != 0 { 1 } else { 0 })); });
}
unsafe extern "C" fn jni_get_float_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> f32 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => v.as_float(), Err(_) => 0.0 }).unwrap_or(0.0)
}
unsafe extern "C" fn jni_set_float_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: f32) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Float(v)); });
}
unsafe extern "C" fn jni_get_double_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8) -> f64 {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| match vm.get_instance_field(r, &name) { Ok(v) => v.as_double(), Err(_) => 0.0 }).unwrap_or(0.0)
}
unsafe extern "C" fn jni_set_double_field(_env: *mut *const JniNativeInterface, obj: *mut u8, fid: *mut u8, v: f64) {
    let r = to_ref(obj);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let _ = vm.set_instance_field(r, &name, Val::Double(v)); });
}
unsafe extern "C" fn jni_get_static_object_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> *mut u8 {
    let c = to_ref(clazz);
    { let n = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned(); jni_trace(&format!("[jni] GetStaticObjectField clazz={:#x} {}", c, n)); }
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| {
        let desc = vm.class_obj_desc(c).unwrap_or_default();
        match vm.get_static_field(&desc, &name) { Ok(v) => to_obj(v.as_ref()), Err(_) => core::ptr::null_mut() }
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_set_static_object_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: *mut u8) {
    let c = to_ref(clazz);
    { let n = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned(); jni_trace(&format!("[jni] SetStaticObjectField clazz={:#x} {} v={:#x}", c, n, v as usize)); }
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Ref(to_ref(v))); });
}
unsafe extern "C" fn jni_get_static_int_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> i32 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_int(), Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_int_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: i32) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Int(v)); });
}
unsafe extern "C" fn jni_get_static_long_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> i64 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_long(), Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_long_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: i64) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Long(v)); });
}
unsafe extern "C" fn jni_get_static_float_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> f32 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => match v { Val::Float(f) => f, Val::Double(d) => d as f32, Val::Int(i) => i as f32, Val::Long(l) => l as f32, _ => 0.0 }, Err(_) => 0.0 } }).unwrap_or(0.0)
}
unsafe extern "C" fn jni_set_static_float_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: f32) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Float(v)); });
}
unsafe extern "C" fn jni_get_static_double_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> f64 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => match v { Val::Double(d) => d, Val::Float(f) => f as f64, Val::Int(i) => i as f64, Val::Long(l) => l as f64, _ => 0.0 }, Err(_) => 0.0 } }).unwrap_or(0.0)
}
unsafe extern "C" fn jni_set_static_double_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: f64) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Double(v)); });
}
unsafe extern "C" fn jni_get_static_boolean_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> u8 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_int() as u8, Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_boolean_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: u8) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Int(v as i32)); });
}
unsafe extern "C" fn jni_get_static_byte_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> i8 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_int() as i8, Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_byte_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: i8) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Int(v as i32)); });
}
unsafe extern "C" fn jni_get_static_char_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> u16 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_int() as u16, Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_char_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: u16) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Int(v as i32)); });
}
unsafe extern "C" fn jni_get_static_short_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8) -> i16 {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); match vm.get_static_field(&desc, &name) { Ok(v) => v.as_int() as i16, Err(_) => 0 } }).unwrap_or(0)
}
unsafe extern "C" fn jni_set_static_short_field(_env: *mut *const JniNativeInterface, clazz: *mut u8, fid: *mut u8, v: i16) {
    let c = to_ref(clazz);
    let name = CStr::from_ptr(fid as *const i8).to_string_lossy().into_owned();
    with_vm(|vm| { let desc = vm.class_obj_desc(c).unwrap_or_default(); let _ = vm.set_static_field(&desc, &name, Val::Int(v as i32)); });
}

unsafe extern "C" fn jni_get_static_method_id(_env: *mut *const JniNativeInterface, clazz: *mut u8, name: *const i8, sig: *const i8) -> *mut u8 {
    jni_trace("jni_get_static_method_id");
    jni_get_method_id(_env, clazz, name, sig)
}
unsafe extern "C" fn jni_get_static_field_id(_env: *mut *const JniNativeInterface, _clazz: *mut u8, name: *const i8, _sig: *const i8) -> *mut u8 {
    let n = if name.is_null() { String::new() } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
    let c = to_ref(_clazz);
    let cdesc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    jni_trace(&format!("[jni] GetStaticFieldID {}.{}", cdesc, n));
    intern_key(&n) as *mut u8
}

unsafe extern "C" fn jni_new_string_utf(_env: *mut *const JniNativeInterface, s: *const i8) -> *mut u8 {
    let dbg_s = if s.is_null() { String::new() } else { CStr::from_ptr(s).to_string_lossy().into_owned() };
    jni_trace(&format!("jni_new_string_utf({:?})", dbg_s));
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
/// GetStringChars: leaked UTF-16 copy (Release is a no-op); *isCopy set when requested.
unsafe extern "C" fn jni_get_string_chars(_env: *mut *const JniNativeInterface, str_: *mut u8, is_copy: *mut u8) -> *const u16 {
    let r = to_ref(str_);
    let s: String = with_vm(|vm| vm.str_of(r).map(String::from).unwrap_or_default()).unwrap_or_default();
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    let mut boxed = v.into_boxed_slice();
    let p = boxed.as_mut_ptr();
    core::mem::forget(boxed);
    if !is_copy.is_null() { *is_copy = 1; }
    p
}
unsafe extern "C" fn jni_release_string_chars(_env: *mut *const JniNativeInterface, _str_: *mut u8, _chars: *const u16) { }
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
    let mut desc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    if desc.is_empty() {
        if !LAST_CLASS_DESC.is_null() { desc = CStr::from_ptr(LAST_CLASS_DESC as *const i8).to_string_lossy().into_owned(); }
    }
    jni_trace(&format!("[jni] RegisterNatives desc='{}' count={} methods_null={}", desc, count, methods.is_null()));
    if desc.is_empty() || methods.is_null() || count <= 0 { return -1; }
    let mut missing: Vec<String> = Vec::new();
    unsafe {
        let reg = REGISTERED.get_or_insert_with(BTreeMap::new);
        for i in 0..count as usize {
            let m = &*methods.add(i);
            let name = if m.name.is_null() { String::new() } else { CStr::from_ptr(m.name).to_string_lossy().into_owned() };
            let sig = if m.signature.is_null() { String::new() } else { CStr::from_ptr(m.signature).to_string_lossy().into_owned() };
            reg.insert((desc.clone(), name.clone(), sig.clone()), m.fn_ptr as usize);
            let exists = with_vm(|vm| {
                let key = format!("{}{}", name, sig);
                if vm.classes.get(&desc).map(|cl| cl.methods.contains_key(&key)).unwrap_or(false) { return true; }
                let mut cur = vm.superclass_of(&desc);
                while let Some(s) = cur {
                    if vm.classes.get(&s).map(|cl| cl.methods.contains_key(&key)).unwrap_or(false) { return true; }
                    cur = vm.superclass_of(&s);
                }
                false
            }).unwrap_or(false);
            if !exists { missing.push(format!("{}{}", name, sig)); }
        }
    }
    if !missing.is_empty() {
        jni_trace(&format!("[jni] RegisterNatives MISSING-in-Java count={} first={:?}", missing.len(), &missing[..missing.len().min(8)]));
    }
    0
}
unsafe extern "C" fn jni_unregister_natives(_env: *mut *const JniNativeInterface, clazz: *mut u8, _methods: *const JniNativeMethod, _count: i32) -> i32 {
    let c = to_ref(clazz);
    let desc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_default();
    unsafe { if let Some(reg) = REGISTERED.as_mut() { reg.retain(|(d, _, _), _| d != &desc); } }
    0
}

unsafe extern "C" fn jni_new_weak_global_ref(_env: *mut *const JniNativeInterface, obj: *mut u8) -> *mut u8 { obj }
unsafe extern "C" fn jni_delete_weak_global_ref(_env: *mut *const JniNativeInterface, _obj: *mut u8) { }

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
/// JNI name mangling escapes `_` as `_1` (and `/` as `_`) in the class part too
/// (e.g. package `dart_lang` -> `dart_1lang`).
fn short_jni_name(desc: &str, method: &str) -> String {
    let cls = desc.trim_start_matches('L').trim_end_matches(';').replace('_', "_1").replace('/', "_");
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
        if let Some(p) = vm.host.native_lookup_symbol(&short) {
            if desc.contains("JniPlugin") || desc.contains("JniFlutter") {
                vm.debug_log(&format!("[jni] resolve {} in {} -> {:#x}", short, desc, p));
            }
            return Some(p);
        }
        let long = long_jni_name(&desc, name, key);
        if let Some(p) = vm.host.native_lookup_symbol(&long) { return Some(p); }
        cur = vm.superclass_of(&desc);
    }
    None
}

/// Invoke a JNI native function for `owner.key` with VM args.  Returns Ok(None) when no native
/// symbol exists (caller falls back to stubs / error).
pub fn dispatch_native(vm: &mut Vm, owner: &str, key: &str, args: &[Val]) -> Result<Option<Val>, VmError> {
    let addr_opt = resolve_native_symbol(vm, owner, key);
    if owner.contains("JniPlugin") || owner.contains("JniFlutter") || key.contains("setClassLoader") {
        vm.debug_log(&format!("[jni] dispatch_native {}.{} -> {:?}", owner, key, addr_opt));
    }
    if let Some(a) = addr_opt {
        if owner.contains("JniPlugin") && key.contains("setClassLoader") {
            vm.debug_log(&format!("[jni] setClassLoader addr={:#x}", a));
        }
    }
    let Some(addr) = addr_opt else { return Ok(None); };
    let is_static = vm.classes.get(owner).and_then(|c| c.methods.get(key)).map(|m| m.access & 0x0008 != 0).unwrap_or(key.starts_with("Java_"));
    let v = if is_static { call_jni_static(vm, owner, key, addr, args)? } else { call_jni(vm, owner, key, addr, args)? };
    Ok(Some(v))
}

/// Call a raw JNI function pointer: `(JNIEnv*, jobject|jclass, ...)` using System V AMD64
/// argument registers (rdi=env, rsi=jclass/jthis, rdx..=up to 4 more integer/pointer args).
#[repr(C)]
pub struct JniCallCtx {
    pub func: usize,
    pub gp: [u64; 6],
    pub xmm: [u64; 8],
    pub stack: *const u64,
    pub nstack: usize,
    pub ret_rax: u64,
    pub ret_xmm: u64,
}

// SysV x86_64 call bridge: GP args in rdi..r9, FP args in xmm0..7, overflow args pushed on the
// stack (16-byte aligned), call *func, and capture both rax and xmm0.
core::arch::global_asm!(
    ".text",
    ".globl andr_jni_call_bridge",
    ".type andr_jni_call_bridge,@function",
    "andr_jni_call_bridge:",
    "push rbp",
    "mov rbp, rsp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov r12, rdi",              // ctx
    // struct layout: func@0x00, gp[6]@0x08, xmm[8]@0x38, stack@0x78, nstack@0x80, ret_rax@0x88, ret_xmm@0x90
    "movdqu xmm0, [r12 + 0x38]",
    "movdqu xmm1, [r12 + 0x40]",
    "movdqu xmm2, [r12 + 0x48]",
    "movdqu xmm3, [r12 + 0x50]",
    "movdqu xmm4, [r12 + 0x58]",
    "movdqu xmm5, [r12 + 0x60]",
    "movdqu xmm6, [r12 + 0x68]",
    "movdqu xmm7, [r12 + 0x70]",
    "mov r13, [r12 + 0x78]",     // stack ptr
    "mov r14, [r12 + 0x80]",     // nstack
    "test r14, r14",
    "jz 2f",
    "mov rax, r14",
    "shl rax, 3",
    "sub rsp, rax",
    "and rsp, -16",
    "mov rcx, r14",
    "1:",
    "sub rcx, 1",
    "mov rax, [r13 + rcx*8]",
    "mov [rsp + rcx*8], rax",
    "test rcx, rcx",
    "jnz 1b",
    "jmp 3f",
    "2:",
    "and rsp, -16",
    "3:",
    "mov rdi, [r12 + 0x08]",
    "mov rsi, [r12 + 0x10]",
    "mov rdx, [r12 + 0x18]",
    "mov rcx, [r12 + 0x20]",
    "mov r8,  [r12 + 0x28]",
    "mov r9,  [r12 + 0x30]",
    "mov rax, [r12 + 0x00]",
    "call rax",
    "mov [r12 + 0x88], rax",
    "movq [r12 + 0x90], xmm0",
    "lea rsp, [rbp - 40]",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    "ret",
);
extern "C" { fn andr_jni_call_bridge(ctx: *mut JniCallCtx); }

pub fn call_jni(vm: &mut Vm, owner: &str, key: &str, addr: usize, args: &[Val]) -> Result<Val, VmError> {
    let (env, _jvm) = init_env();
    let ret = crate::vm::key_ret(key);
    // Classify each Java argument as GP or FP from the JNI signature (after the name).
    // call_jni receives args = [receiver/jclass, jarg0, jarg1, ...]; the JNI C function's first
    // parameter (env) is always GP.
    let sig = jni_sig_of(key);
    let params = crate::vm::parse_param_descs(params_of(&sig));
    let mut gp: Vec<u64> = Vec::with_capacity(8);
    let mut fp: Vec<u64> = Vec::with_capacity(8);
    let mut stack: Vec<u64> = Vec::new();
    gp.push(env as usize as u64);
    for (i, v) in args.iter().enumerate() {
        // args[0] is the receiver (jclass/jobject) — it corresponds to C param 2 (after env).
        let pdesc = if i == 0 { "L" } else { params.get(i - 1).map(|s| s.as_str()).unwrap_or("?") };
        let (is_fp, bits) = match v {
            Val::Float(x) => (true, x.to_bits() as u64),
            Val::Double(x) => (true, x.to_bits()),
            Val::Int(x) => (pdesc == "F" || pdesc == "D", *x as i64 as u64),
            Val::Long(x) => (pdesc == "D", *x as u64),
            Val::Ref(r) => (false, *r as u64),
        };
        if is_fp {
            if fp.len() < 8 { fp.push(bits); } else { stack.push(bits); }
        } else if gp.len() < 6 {
            gp.push(bits);
        } else {
            stack.push(bits);
        }
    }
    let mut gp_arr = [0u64; 6];
    for (i, v) in gp.iter().enumerate() { if i < 6 { gp_arr[i] = *v; } }
    let mut xmm_arr = [0u64; 8];
    for (i, v) in fp.iter().enumerate() { if i < 8 { xmm_arr[i] = *v; } }
    let mut ctx = JniCallCtx { func: addr, gp: gp_arr, xmm: xmm_arr, stack: if stack.is_empty() { core::ptr::null() } else { stack.as_ptr() }, nstack: stack.len(), ret_rax: 0, ret_xmm: 0 };
    let _ = &env;
    let prev = set_vm_ptr(vm);
    set_pending_exc(0);
    with_vm(|vm| vm.debug_log(&format!("[jni] ENTER {}.{} addr={:#x} args={:?} gp={:x?} fp={:x?} stk={:x?}", owner, key, addr, args.len(), &gp_arr, &xmm_arr[..fp.len().min(8)], &stack)));
    let gate_depth = vm_gate_suspend();
    unsafe { andr_jni_call_bridge(&mut ctx as *mut JniCallCtx); }
    vm_gate_resume(gate_depth);
    let out = ctx.ret_rax;
    if key.contains("setClassLoader") {
        with_vm(|vm| vm.debug_log(&format!("[jni] call {} returned out={:#x}", key, out)));
    }
    restore_vm_ptr(prev);
    if let Some(exc) = take_pending_exc() { return Err(VmError::Throw(exc)); }
    Ok(match ret {
        "V" => Val::Int(0),
        "Z" | "B" | "C" | "S" | "I" => Val::Int(out as i32),
        "J" => Val::Long(out as i64),
        "F" => Val::Float(f32::from_bits(ctx.ret_xmm as u32)),
        "D" => Val::Double(f64::from_bits(ctx.ret_xmm)),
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
    let gate_depth = vm_gate_suspend();
    let v = f(jvm, core::ptr::null_mut());
    vm_gate_resume(gate_depth);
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

// ---------------------------------------------------------------------------
// Array / string-region JNI functions (slots 172-214, 220-225, 229-231)
// ---------------------------------------------------------------------------

unsafe extern "C" fn jni_new_object_array(_env: *mut *const JniNativeInterface, len: i32, clazz: *mut u8, init: *mut u8) -> *mut u8 {
    let n = len.max(0) as usize;
    let c = to_ref(clazz);
    let cdesc = with_vm(|vm| vm.class_obj_desc(c)).flatten().unwrap_or_else(|| String::from("Ljava/lang/Object;"));
    let arr_desc = format!("[{}", cdesc);
    let _ = init;
    with_vm(|vm| {
        match vm.alloc_array(&arr_desc, n, Val::Ref(0)) { Ok(r) => to_obj(r), Err(_) => core::ptr::null_mut() }
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_get_object_array_element(_env: *mut *const JniNativeInterface, arr: *mut u8, idx: i32) -> *mut u8 {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj(r) { if let ObjData::Array(a) = &o.data {
            if idx >= 0 && (idx as usize) < a.len() { return to_obj(a[idx as usize].as_ref()); }
        }}
        core::ptr::null_mut()
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_set_object_array_element(_env: *mut *const JniNativeInterface, arr: *mut u8, idx: i32, v: *mut u8) {
    let r = to_ref(arr);
    with_vm(|vm| {
        if let Ok(o) = vm.obj_mut(r) { if let ObjData::Array(a) = &mut o.data {
            if idx >= 0 && (idx as usize) < a.len() { a[idx as usize] = Val::Ref(to_ref(v)); }
        }}
    });
}

macro_rules! typed_array {
    ($new:ident, $getelems:ident, $release:ident, $getreg:ident, $setreg:ident, $t:ty, $val:expr, $toval:expr, $desc:expr) => {
        unsafe extern "C" fn $new(_env: *mut *const JniNativeInterface, len: i32) -> *mut u8 {
            with_vm(|vm| vm.alloc_array($desc, len.max(0) as usize, Val::Int(0)).map(to_obj).unwrap_or(core::ptr::null_mut())).unwrap_or(core::ptr::null_mut())
        }
        unsafe extern "C" fn $getelems(_env: *mut *const JniNativeInterface, arr: *mut u8, is_copy: *mut u8) -> *mut $t {
            let r = to_ref(arr);
            let vals: Vec<$t> = with_vm(|vm| match vm.obj(r) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| $toval(v)).collect(), _ => Vec::new() }, Err(_) => Vec::new() }).unwrap_or_default();
            let mut boxed = vals.into_boxed_slice();
            let p = boxed.as_mut_ptr();
            core::mem::forget(boxed);
            if !is_copy.is_null() { *is_copy = 1; }
            p
        }
        unsafe extern "C" fn $release(_env: *mut *const JniNativeInterface, _arr: *mut u8, _elems: *mut $t, _mode: i32) { }
        unsafe extern "C" fn $getreg(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *mut $t) {
            let r = to_ref(arr);
            with_vm(|vm| {
                if let Ok(o) = vm.obj(r) { if let ObjData::Array(a) = &o.data {
                    for i in 0..len.max(0) as usize {
                        let idx = start.max(0) as usize + i;
                        if idx < a.len() && !buf.is_null() { *buf.add(i) = $toval(&a[idx]); }
                    }
                }}
            });
        }
        unsafe extern "C" fn $setreg(_env: *mut *const JniNativeInterface, arr: *mut u8, start: i32, len: i32, buf: *const $t) {
            let r = to_ref(arr);
            with_vm(|vm| {
                if let Ok(o) = vm.obj_mut(r) { if let ObjData::Array(a) = &mut o.data {
                    for i in 0..len.max(0) as usize {
                        let idx = start.max(0) as usize + i;
                        if idx < a.len() && !buf.is_null() { a[idx] = ($val)(*buf.add(i)); }
                    }
                }}
            });
        }
    };
}
typed_array!(jni_new_boolean_array, jni_get_boolean_array_elements, jni_release_boolean_array_elements, jni_get_boolean_array_region, jni_set_boolean_array_region, u8, |v: u8| Val::Int(v as i32), |v: &Val| v.as_int() as u8, "[Z");
typed_array!(jni_new_char_array, jni_get_char_array_elements, jni_release_char_array_elements, jni_get_char_array_region, jni_set_char_array_region, u16, |v: u16| Val::Int(v as i32), |v: &Val| v.as_int() as u16, "[C");
typed_array!(jni_new_short_array, jni_get_short_array_elements, jni_release_short_array_elements, jni_get_short_array_region, jni_set_short_array_region, i16, |v: i16| Val::Int(v as i32), |v: &Val| v.as_int() as i16, "[S");
typed_array!(jni_new_long_array, jni_get_long_array_elements, jni_release_long_array_elements, jni_get_long_array_region, jni_set_long_array_region, i64, |v: i64| Val::Long(v), |v: &Val| v.as_long(), "[J");
typed_array!(jni_new_float_array, jni_get_float_array_elements, jni_release_float_array_elements, jni_get_float_array_region, jni_set_float_array_region, f32, |v: f32| Val::Float(v), |v: &Val| v.as_float(), "[F");
typed_array!(jni_new_double_array, jni_get_double_array_elements, jni_release_double_array_elements, jni_get_double_array_region, jni_set_double_array_region, f64, |v: f64| Val::Double(v), |v: &Val| v.as_double(), "[D");
unsafe extern "C" fn jni_get_int_array_elements(_env: *mut *const JniNativeInterface, arr: *mut u8, is_copy: *mut u8) -> *mut i32 {
    let r = to_ref(arr);
    let vals: Vec<i32> = with_vm(|vm| match vm.obj(r) { Ok(o) => match &o.data { ObjData::Array(a) => a.iter().map(|v| v.as_int()).collect(), _ => Vec::new() }, Err(_) => Vec::new() }).unwrap_or_default();
    let mut boxed = vals.into_boxed_slice();
    let p = boxed.as_mut_ptr();
    core::mem::forget(boxed);
    if !is_copy.is_null() { *is_copy = 1; }
    p
}
unsafe extern "C" fn jni_release_int_array_elements(_env: *mut *const JniNativeInterface, _arr: *mut u8, _elems: *mut i32, _mode: i32) { }

unsafe extern "C" fn jni_new_int_array_generic(_env: *mut *const JniNativeInterface, len: i32) -> *mut u8 { jni_new_int_array(_env, len) }
unsafe extern "C" fn jni_get_string_region(_env: *mut *const JniNativeInterface, str_: *mut u8, start: i32, len: i32, buf: *mut u16) {
    let r = to_ref(str_);
    let s: String = with_vm(|vm| vm.str_of(r).map(String::from).unwrap_or_default()).unwrap_or_default();
    let chars: Vec<u16> = s.encode_utf16().collect();
    for i in 0..len.max(0) as usize {
        let idx = start.max(0) as usize + i;
        if idx < chars.len() && !buf.is_null() { unsafe { *buf.add(i) = chars[idx]; } }
    }
}
unsafe extern "C" fn jni_get_string_utf_region(_env: *mut *const JniNativeInterface, str_: *mut u8, start: i32, len: i32, buf: *mut i8) {
    let r = to_ref(str_);
    let s: String = with_vm(|vm| vm.str_of(r).map(String::from).unwrap_or_default()).unwrap_or_default();
    let bytes = s.as_bytes();
    for i in 0..len.max(0) as usize {
        let idx = start.max(0) as usize + i;
        if idx < bytes.len() && !buf.is_null() { unsafe { *buf.add(i) = bytes[idx] as i8; } }
    }
}
unsafe extern "C" fn jni_get_byte_array_elements_critical(_env: *mut *const JniNativeInterface, arr: *mut u8, is_copy: *mut u8) -> *mut u8 {
    jni_get_byte_array_elements(_env, arr, is_copy)
}
unsafe extern "C" fn jni_release_byte_array_elements_critical(_env: *mut *const JniNativeInterface, _arr: *mut u8, _elems: *mut u8, _mode: i32) { }
unsafe extern "C" fn jni_get_string_critical(_env: *mut *const JniNativeInterface, s: *mut u8, is_copy: *mut u8) -> *const i8 {
    jni_get_string_utf_chars(_env, s, is_copy)
}
unsafe extern "C" fn jni_release_string_critical(_env: *mut *const JniNativeInterface, _s: *mut u8, _chars: *const i8) { }
unsafe extern "C" fn jni_new_direct_byte_buffer(_env: *mut *const JniNativeInterface, addr: *mut u8, cap: i64) -> *mut u8 {
    // A JNI direct buffer wraps a native address.  Java code (StandardMethodCodec etc.) reads the
    // buffer through `hb` byte array, so materialise the native bytes into `hb` at creation and
    // keep `addr` for native reads.
    let n = if cap > 0 { cap as usize } else { 0 };
    let r = with_vm(|vm| {
        let _ = vm.ensure_class("Ljava/nio/ByteBuffer;");
        let _ = vm.ensure_hierarchy("Ljava/nio/ByteBuffer;");
        crate::fileio::alloc_direct_buffer_from_native(vm, addr as usize as u64, n).ok()
    }).flatten();
    match r { Some(o) => to_obj(o), None => core::ptr::null_mut() }
}
static mut DIRECT_SCRATCH: Option<Vec<u8>> = None;
unsafe extern "C" fn jni_get_direct_buffer_address(_env: *mut *const JniNativeInterface, buf: *mut u8) -> *mut u8 {
    let r = to_ref(buf);
    if r == 0 { return core::ptr::null_mut(); }
    // A JNI direct buffer created by Java (ByteBuffer.allocateDirect) is VM-owned with an "hb"
    // byte array.  Materialise its contents into a stable native scratch buffer so native code
    // (e.g. Flutter's MallocMapping::Copy on platform messages) can read them.
    let hb = with_vm(|vm| match vm.get_instance_field(r, "hb") { Ok(Val::Ref(a)) if a != 0 => Some(a), _ => None }).flatten();
    if let Some(a) = hb {
        let data: Vec<u8> = with_vm(|vm| match vm.obj(a) {
            Ok(o) => match &o.data { crate::vm::ObjData::Array(arr) => arr.iter().map(|v| (v.as_int() & 0xff) as u8).collect(), _ => Vec::new() },
            Err(_) => Vec::new(),
        }).unwrap_or_default();
        let mut v = data;
        if v.is_empty() { v = alloc::vec![0u8; 16]; }
        let ptr = v.as_mut_ptr();
        let p = &raw mut DIRECT_SCRATCH;
        *p = Some(v);
        return ptr;
    }
    with_vm(|vm| {
        match vm.get_instance_field(r, "addr") {
            Ok(Val::Long(a)) => a as usize as *mut u8,
            Ok(Val::Int(a)) => a as usize as *mut u8,
            _ => core::ptr::null_mut(),
        }
    }).unwrap_or(core::ptr::null_mut())
}
unsafe extern "C" fn jni_get_direct_buffer_capacity(_env: *mut *const JniNativeInterface, buf: *mut u8) -> i64 {
    let r = to_ref(buf);
    if r == 0 { return -1; }
    with_vm(|vm| match vm.get_instance_field(r, "cap") { Ok(Val::Int(c)) => c as i64, _ => -1 }).unwrap_or(-1)
}
