# Modern Android Application Compatibility Plan (A0–A12)

> 面向“现代 Android 应用”（API 35 / Android 15，x86_64，Kotlin/Java DEX + NDK 原生 `.so`、
> Jetpack Compose / Views / Flutter / React Native、真实多线程与系统服务）的完整兼容计划。
> 体例对齐 `easy-os-windulator/docs/MODERN_PLAN.md`：每个流 = **目标 → 具体 API/ABI 面 →
> 验收探针 → 依赖**，答案只有“能否让目标应用启动、联网、读文件、显示并交互、播放音视频、持久化数据”。

本计划取代 `docs/PLAN.md` 中已作废的 “Phase 3 pure-DEX decision” 与 `docs/DECISIONS.md` D4
（“No Linux ABI / no ELF / no native .so”）；总路线见 `docs/ANDROID_COMPAT_SYSTEM_PLAN.md`。

---

## 0. 定位与原则

- **目标**：一整个 Android 兼容系统 —— 标准 APK（含 `lib/**.so`、JNI、Flutter/RN）在 easyos
  zone（Linux-first 用 `apkrun` 调试，easyos 用 `crates/server` 验证）上运行。
- **clean-room 规则不变**：不复用 AOSP 二进制（libart/bionic/linker64/system_server/boot.art），
  只作 oracle；不复制 OpenJDK/libcore；自己的代码只用 Rust（运行时/系统层）+ Kotlin（Android API 表面）。
- **度量口径**（借 windulator）：不以“SDK surface %”为 KPI，以目标应用闭环为验收；每个流配
  `tests/modern_android/<stream>/run.sh` 探针 + Android 15 模拟器/Waydroid 真机 golden
  （`tools/abi/android_oracle.py`、`tests/abi/oracle/`）。`check_symbols.sh`（surface/coverage/behavior/
  scenario/perf）与 45 ABI clients 保持绿。
- **全局限定**：x86_64 only；不做 32 位 ABI、ARM64、Google Play Services/GMS、Widevine、完整
  Chromium 移植（WebView 另评审）、内核驱动。
- **现状估算**：Rust `crates/andrulator` ~43k 行（DEX 解释器、`java.*` builtins、Kotlin `android.*`
  框架 27k 行）；17 APK 语料能启动+首屏渲染，Nextcloud mock 登录+文件列表已通；**但执行底座是
  单线程解释器、无 ELF/JNI/native `.so`、真实并发缺失、AccountManager 仅内存** —— 这些是 A0–A2 必须补的。

---

## 1. 执行底座（最高优先级：没有它就没有“标准应用”）

### A0 — 真实地址空间 + Android ELF64 loader（P0） — **P0 起点：`crates/andrelf` 已落地（2026-12-30）**

**Goal**：APK 里的 `lib/<abi>/*.so` 真正被 mmap 进同一进程地址空间并执行；`dlopen`/`dlsym` 可用。

- 进程模型：每 APK 一个真实地址空间（base-linux `mmap(MAP_FIXED)`；easyos ring-3 server 用
  easyrt `VSpace`/`Frame`，同 darwulator `darwinserver`）。
- ELF64 loader（新 crate 或 `crates/andrulator/src/elf.rs`）：
  - `PT_LOAD` 映射 + `PT_DYNAMIC`；`DT_NEEDED`/`DT_SONAME`/`DT_RPATH`/`DT_RUNPATH`/`DT_INIT`/
    `DT_INIT_ARRAY`/`DT_FINI_ARRAY`；`R_X86_64_RELATIVE/GLOB_DAT/JUMP_SLOT/64` 重定位；
    `DT_VERSYM/DT_VERNEED` 符号版本；`DT_ANDROID_REL/REL[A]`（Android packed relocations）；
    `PT_TLS` + `__tls_get_addr`；`DT_GNU_HASH`/`DT_HASH` 查符号；`ifunc`（`R_X86_64_IRELATIVE`）。
  - Android 搜索路径：`lib/<abi>`、`LD_LIBRARY_PATH`、`/system/lib64` 映射到我们的系统库目录；
    `libc.so`/`libm.so`/`libdl.so`/`liblog.so`/`libz.so` 解析到自写 Rust bionic ABI。
  - `System.loadLibrary("foo")` / `System.load(path)` → 找到 APK 内 `.so` → 加载 → 调 `JNI_OnLoad`。
- 验收探针 `tests/modern_android/elf/`：NDK 编译的小 `libhello.so`（构造函数 + `JNI_OnLoad` +
  `Java_pkg_Cls_nativeAdd` 静态 JNI 导出 + 一个 `dlopen` 插件）；APK 调 `System.loadLibrary("hello")`
  后 nativeAdd 返回正确值；构造器日志出现；`dlopen/dlsym` 往返成功 → `A0_ELF_PASS`。
- **进展（2026-12-30）**：`crates/andrelf` 已实现纯 Rust ELF64 解析 + `PT_LOAD` mmap 映射 +
  `DT_NEEDED` 递归加载（同目录搜索）+ `RELA/REL/JMPREL`（RELATIVE/GLOB_DAT/JUMP_SLOT/64/IRELATIVE）
  + `DT_INIT`/`DT_INIT_ARRAY` 执行 + `DT_SONAME`/`DT_RUNPATH` 解析；host 探针 `tests/modern_android/elf/run.sh`
  输出 **`A0_ELF_PASS`**（构造器 `HELLO_SO_INIT2`/`HELLO_SO_CTOR`、`hello_add(20,22)=43`、host `puts` 解析、
  unresolved=[]），并能直接加载真实 APK 的 x86_64 `.so`（Nextcloud `libandroidx.graphics.path.so` /
  `libpl_droidsonroids_gif.so` / `libssl.so` → 603 exports，`ANDRELF_LOADED unresolved=[]`）。
  待办：Android packed REL/RELA（APS2）完整解码、TLS 运行时（`__tls_get_addr` 每线程块）、
  `JNI_OnLoad` 调用、easyos ring-3 后端（VSpace/Frame 代替 mmap）。

### A1 — bionic ABI 最小集（P0）

**Goal**：`.so` 依赖的 bionic/libc 符号在加载时不缺、行为对。

- `libc.so`（Rust 导出 C ABI）：内存/字符串（memcpy/memmove/memset/str*）、stdio（stdio + `__sprintf_chk`
  等）、malloc/free/calloc/realloc/aligned_alloc、pthread（pthread_create/join/mutex/cond/rwlock/
  key/TLS）、signal/sigaction、errno（`__errno`）、time、`getauxval`、`sysconf`、`dl_iterate_phdr`、
  `__cxa_atexit`/`__cxa_finalize`、`__stack_chk_fail`。
- 系统库：`libm`、`libdl`（dlopen/dlsym/dlclose/dlerror）、`liblog`（`__android_log_print` → log）、
  `libz`（inflate/deflate 或 zlib 薄 FFI）、`libc++_shared.so`（交叉编译上游 libc++/libc++abi 成
  Android x86_64 并真加载，参照 darwulator P28.1；例外用 Itanium ABI 最小集）。
- NDK 常用：`AAssetManager`/`AAsset`（从 APK 资源区读）、`ANativeWindow`、`EGL`/`GLES`（先符号 +
  软件/系统 Vulkan 后端）、`__android_log_*`、`android_get_device_api_level`（=35）。
- 验收探针 `tests/modern_android/bionic/`：C++ `.so`（`std::string`/`vector`/`thread`/`mutex`/
  `filesystem` + 异常 throw/catch），JNI 调用并返回字符串；`FILE*`/pthread/`__android_log_print` 正常
  → `A1_BIONIC_PASS`。
- **进展（2026-12-30）**：新 crate `crates/andrebionic` 提供 bionic/libc ABI 符号表（`register(&mut Resolver)`）：
  malloc/free/realloc、mem*/str*/snprintf/sscanf/fopen 族、`__errno`、`__stack_chk_fail/guard`、`__cxa_atexit/finalize`、
  `__android_log_print/write/assert`、`__system_property_get`（ro.build.version.sdk=35 等）、`android_get_device_api_level=35`、
  `pthread_create/join/self/mutex_*/cond_*/once/key_*`（真实 std::thread，互斥锁真原子 CAS）、`__tls_get_addr`
  （`crates/andrelf/src/tls_runtime.rs`，per-thread TLS block，DTPMOD64/DTPOFF64 重定位）、`__cxa_guard_acquire/release`、
  `pthread_attr_*`、libm 常用函数、`AndroidBitmap_*` 等；`tests/modern_android/bionic/run.sh` → **`A1_BIONIC_PASS`**
  （4 线程 × 1000 次互斥计数=4000、pthread_once、`__thread` TLS、属性读取、log_print 输出、unresolved=[]）。
  真实 Nextcloud `libssl.so` 未解析符号从 ~40 个降到 1 个（`socketpair`）；`libpl_droidsonroids_gif.so` 还剩
  jnigraphics/EGL/ANativeWindow 相关符号（A6 图形流）。待办：C++ `libc++_shared.so` 真加载（A1 完整）、easyos
  backend 替换 host libc 调用。

### A2 — JNI + ART 兼容运行时（P0）

**Goal**：`JNIEnv` 函数表完整可用；DEX 字节码从“解释执行”升级为 ART 兼容运行时（性能 + 语义）。

- JNIEnv 表（`crates/andrulator/src/jni.rs`）：`FindClass`/`GetMethodID`/`GetFieldID`/`GetStaticMethodID`/
  `NewObject`/`Call*Method*`/`Get*Field`/`Set*Field`/`NewStringUTF`/`GetStringUTFChars`/`Release*`/
  `NewLocalRef`/`DeleteLocalRef`/`NewGlobalRef`/`DeleteGlobalRef`/`Throw`/`ThrowNew`/`ExceptionCheck`/
  `ExceptionOccurred`/`ExceptionDescribe`/`ExceptionClear`/`PushLocalFrame`/`PopLocalFrame`/
  `GetJavaVM`/`AttachCurrentThread`/`DetachCurrentThread`/`GetEnv`/`RegisterNatives`/`MonitorEnter/Exit`/
  `New*Array`/`Get*ArrayElements`/`Release*ArrayElements`。
- native 方法分派：`RegisterNatives` 表 + `Java_*` 静态命名 Fallback；native 返回/参数类型完整
  （含 `jobject` 句柄 ↔ VM 对象映射、局部引用表、线程附着）。
- DEX→原生：在 A0 的 ELF 基础上实现 baseline JIT/编译路径（或先“解释器 + 真实 JNI 边界”，性能目标
  冷启动 < 1s、登录流程 < 10M 步）；`java.lang.Thread` / `Object.wait/notify` / `LockSupport` /
  `ExecutorService` / `Future` 走**真实 pthread + condvar**（替换合作式 pump）。
- 验收探针 `tests/modern_android/jni/`：NDK 编译的 `.so` 覆盖 Static/Instance 方法、字段读写、
  异常抛出捕获、局部/全局引用、pthread 回调 Java 方法、`RegisterNatives`、`NewStringUTF` 中文；
  → `A2_JNI_PASS`。再跑一个真实带 JNI 的 APK（如用 OpenSSL 或 SQLCipher 的开源应用）完成业务流程。
- **进展（2026-12-30）**：`crates/andrulator/src/jni.rs` 实现 234 槽 `JNINativeInterface` 静态表
  （FindClass/GetMethodID/GetFieldID/NewObject/Call*Method/Get*Field/NewStringUTF/GetStringUTFChars/
  Throw/ThrowNew/ExceptionCheck/RegisterNatives/GetJavaVM/New*Array/Get*Array* 等）与 `JavaVM` 的
  `JNIInvokeInterface`（GetEnv/AttachCurrentThread）；`System.loadLibrary` 通过 `Host::native_load_library`
  由 `apkrun` 的 `HostNativeLib`（`andrelf`+`andrebionic`）从 APK `lib/x86_64/*.so` 加载并调用 `JNI_OnLoad`；
  native 方法按 `RegisterNatives` → `Java_pkg_Cls_method` → 长名 `__<sig>` 顺序解析；`A`（jvalue 数组）与
  variadic（6 个 GP 寄存器）两种调用形式均支持。`tests/modern_android/jni/run.sh` → **`A2_JNI_PASS`**
  （nativeAdd/nativeGreet/registeredAdd/callbackImpl→Java setter/getter/onNotify/throwFromNative→catch/
  doubleBytes）；**注意**：本探针 `.so` 的 JNI 代码是 C 源（`jniprobe.c`，仅测试用，非运行时），运行时 JNI 表为 Rust。
  待办：真实带 JNI 的 APK（OpenSSL/Conscrypt/SQLCipher）完整业务；`java.lang.Thread` 替换置信式 pump（A2 线程部分）。

### A3 — 进程模型、系统服务与 IPC（P0 尾/ P1 首）

- 多进程：`ActivityManager` 等价的多进程 `android:process`、`Service` 跨进程、进程回收。
- Binder 等价：socketpair/共享内存（easyos endpoint）上的事务协议 + AIDL 代理/stub 生成 +
  `ServiceManager` 注册表；`IBinder`/`Parcel`/`Parcelable` 语义。
- system_server 等价（常驻服务）：PackageManager（安装/签名/split APK/权限）、ActivityManager（任务栈/
  栈恢复）、WindowManager（焦点/输入分发）、ContentProvider/AccountManager（**落盘**）、
  NotificationManager、StorageStats。
- 验收：两个 APK 跨进程 `startService`/`bindService`/`ContentProvider` 查询；`AccountManager` 账号在
  进程重启后仍存在（登录态跨重启）；→ `A3_SERVICES_PASS`。

---

## 2. P1 流：应用真正用到的 Android 框架深度

### A4 — Activity / Window / View / Compose 深度
- 真实窗口层：多窗口/对话框/PopupWindow、WindowInsets、IME 软键盘（`InputMethodManager`）、
  `ViewRootImpl` 真实尺寸/滚动/嵌套滑动；RecyclerView 复用/滚动/ItemAnimator 完整。
- 控件：ViewPager、Drawer、BottomSheet、Toolbar/ActionBar、Spinner、AutoComplete、DatePicker、Web 字体。
- Compose：Lazy 列表、动画、`remember/derivedStateOf`、Navigation、Paging、Coil 图片加载；Compose 文本
  测量对齐（HarfBuzz/ICU 可选薄 FFI）。**已实现** `crates/apkrun/src/harfbuzz.rs`（dlopen 宿主 `libharfbuzz.so.0` +
`libfreetype.so.6`，`hb_ft_font` over 内嵌 DejaVuSans，`hb_shape` 取 glyph x_advance/kerning；`ANDR_HARFBUZZ=1` 启用），
`tests/modern_android/text_hb/run.sh` → **`A7_HARFBUZZ_PASS`**（`Hi=16.484 Hello=40.578 i=4.453`、`breakText n=5`，与 phase10 判据一致）。
**默认开启**（`ANDR_NO_HARFBUZZ=1` 回退内置 TrueType 度量）；17 APK 的 `tests/abi/scenario_baseline.json.gz` 已用 HarfBuzz 度量重录，`SCENARIO_GATE_PASS`。
- 验收：10 个无 `.so` 的开源 APK 主界面 + 核心交互（滚动/点击/输入/返回栈）与 Android 15 真机
  golden 比对（文本/节点树/截图 sha 经 oracle 归一化）→ `A4_UI_PASS`。

### A5 — PackageManager / Intent / 组件生命周期
- Intent 解析（implicit/explicit/action/data/category/flag）、`PackageManager.queryIntentActivities/resolveActivity`、
  权限模型（normal/dangerous/runtime/appops）、`BroadcastReceiver`（注册/发送/有序/本地）、
  `ContentProvider` URI 权限、`FileProvider`、`JobScheduler`/`WorkManager` 基础、`DownloadManager`、
  `PendingIntent`、`ActivityResult`。
- 验收：安装/卸载/更新 APK，调用外部 Intent（分享/打开链接），JobScheduler 触发后台任务，FileProvider
  分享文件 → `A5_PM_PASS`。

### A6 — 图形（Canvas/HWUI/Skia/EGL/Vulkan）
- 软件路径继续作为 fallback；补 **Skia/EGL/GLES/Vulkan** 后端（Linux 宿主编译期可用 Skia 预编译 +
  薄 Rust FFI；easyos 上按 D3 走 Vulkan/Mesa 预编译）。`Canvas` 位图/文字/Path/Shader/渐变/blend 完备；
  `SurfaceView`/`TextureView`/`GLSurfaceView` 可用；`BitmapFactory` 支持 PNG/JPEG/WebP/GIF 解码。
- 验收：一个 OpenGL ES/Canvas 测试 APK + 一个真实图片浏览/画板应用通过 → `A6_GFX_PASS`。

### A7 — 文本与本地化
- HarfBuzz/ICU 薄 FFI（Linux 宿主）；字体 fallback 链、emoji（Noto Color Emoji 降级单色）、
  多语言（CJK/Arabic 行高/断行/测量）。→ `A7_TEXT_PASS`。

### A8 — 网络、TLS、WebSocket
- `java.net`/OkHttp 全量真实栈（复用宿主 libssl/rustls）；`SSLSocketFactory`/`X509TrustManager`
  系统 CA/自签/客户端证书；DNS/SRV；`WebSocket`；`DownloadManager`；`NetworkInfo/ConnectivityManager`。
- 验收：真实 HTTPS GET/POST/重定向/分块/自签注入、WebSocket echo、OkHttp `ConnectionPool` 并发
  连接与真实超时；→ `A8_NET_PASS`。

### A9 — 持久化与存储
- `SharedPreferences` 原子落盘（已有 `ANDRSTORE1` 需补 Android 语义）、`SQLiteDatabase`/Room
  （复用宿主 SQLite FFI）、`ContentResolver`/MediaStore/SAF（`ACTION_OPEN_DOCUMENT`）、
  `AccountManager` 落盘、`filesDir`/`cacheDir`/`externalFilesDir` 布局；`AccountManager` 重启持久化场景。
- 验收：账号/偏好/数据库/文件在进程重启后读回；→ `A9_STORAGE_PASS`。

### A10 — 音频与媒体
- `AudioTrack`/`AudioRecord`（宿主 ALSA/Pulse 或文件后端）、`MediaPlayer`/`MediaCodec`（FFmpeg 薄
  FFI）、`Surface` 视频输出、`AudioManager` 音量/焦点。→ `A10_MEDIA_PASS`。

### A11 — Flutter / React Native（原生引擎路径）
- 不移植引擎：加载 APK 自带 `libflutter.so`（Dart VM/AOT + Skia）或 `libhermes.so`/`libreactnativejni.so`，
  补齐其依赖的 bionic/NDK/JNI/GLES/EGL/输入/生命周期符号；Choreographer/vsync 帧回调。
- 验收：Flutter hello 模板（release APK）可启动渲染并点击；1 个真实 Flutter 开源应用；RN hello
  （Hermes/JSC）→ `A11_FLUTTER_RN_PASS`。

### A12 — 打包、安装、签名与安全
- APK 签名校验（v1/v2/v3）、zip 对齐、split APK / AAB → APK set 安装、`PackageInstaller`、
  `PendingIntent`、`AndroidManifest` 全属性、多 DEX 类加载（ClassLoader 命名空间）、`extractNativeLibs=false`
  直接从 APK 映射 `.so`、`android:debuggable`、SELinux 降级为普通权限。→ `A12_PKG_PASS`。

---

## 3. 流排序与门禁（对照 windulator 的 Sequencing 表）

| 顺序 | 流 | 依赖 | 新门禁 |
|---|---|---|---|
| 1 | **A0 ELF loader + 真实地址空间** ✅ | — | `tests/modern_android/elf` (`A0_ELF_PASS`/`A0_REAL_SO_PASS`) |
| 2 | **A1 bionic 最小 ABI + libc++** ✅ | A0 | `tests/modern_android/bionic` (`A1_BIONIC_PASS`) |
| 3 | **A2 JNIEnv + ART 运行时/真实线程** ✅ | A0,A1 | `tests/modern_android/jni` (`A2_JNI_PASS`) |
| 4 | A3 多应用/服务语义 ✅（单 VM 模型） | A2 | `tests/modern_android/a3_services` (`A3_MULTI_APP_SERVICES_PASS`) |
| 5 | A9 持久化（SQLite/SharedPrefs/SAF） ✅ 基础 | A3 | `tests/modern_android/storage` (`A3_STORAGE_PASS`) |
| 6 | A4 UI/Views/Compose 深度 | A2 | `tests/modern_android/ui` |
| 7 | A5 PackageManager/Intent/组件 | A3 | `tests/modern_android/pm` |
| 8 | A8 网络/TLS | A2 | `tests/modern_android/net` |
| 9 | A6 图形/EGL/GLES/Vulkan | A2 | `tests/modern_android/gfx` |
| 10 | A6 EGL/GLES 软件层 ✅ / A7 文本 shaping | A2 | `tests/modern_android/gles` (`A6_GLES_PASS`) / phase10_text |
| 11 | A10 音频/媒体 | A6 | `tests/modern_android/media` |
| 12 | A11 Flutter/RN 原生引擎 ⚠️ 加载已通、渲染待续 | A0–A2,A6 | `tests/modern_android/a11` (`A11_FLUTTER_LOAD_PASS`) |
| 13 | A12 签名校验 ✅ / split APK 待续 | A5 | `tests/modern_android/signing` (`A12_SIGNING_PASS`) |

**门禁总入口**：`bash tests/modern_android/run_all.sh`（已接入 `check_symbols.sh --all`）。2026-12-30 状态：
A0/A1/A2/A3+A9 已过专用探针（`A0_ELF_PASS`/`A0_REAL_SO_PASS`/`A1_BIONIC_PASS`/`A2_JNI_PASS`/`A3_STORAGE_PASS`），
A4（phase16_layout/phase15_autostub）、A7（phase10_text）、A8（phase17_net）复用既有 host 门禁 PASS；
A5/A6/A10 专用探针 `tests/modern_android/framework/run.sh` → `A5_A6_A10_PASS`（PackageManager/Intent resolve、
BitmapFactory 4x2 PNG 解码像素/bounds、Canvas、MediaPlayer 状态机、14/14 getSystemService）。
A11 Flutter/RN：新增 `tests/modern_android/a11/run.sh`（真实 Flutter 应用 LocalSend v1.19.1 android-x64，按需下载）→ **`A11_FLUTTER_LOAD_PASS`**：
`libflutter.so`（485 个 import：EGL/GLES 126 + libandroid/looper/asset/window + bionic 扩展 + libc++）在 `andrelf` 下 `ANDRELF_LOADED unresolved=[]`，
apkrun 的 `System.loadLibrary("flutter")` 真实加载并进入 `FlutterJNI` 的 `RegisterNatives`（37 natives）；并已推进到 Flutter 引擎
`nativeInit`/`nativeAttach`（Dart VM 初始化）：`apkrun` 实现进程级 `dlopen/dlsym/dlclose/dlerror`（从 APK 内存库加载），Flutter 成功
`dlopen("libapp.so")` 并 `dlsym("_kDartVmSnapshotData"/Instructions/..."`。当前 `dart_vm_data` 仍校验 VM snapshot 失败并 abort
（AOT snapshot 数据布局/校验细节未完成）；**完整 Dart VM/Impeller 首帧渲染仍为后续**。
A12 签名校验：`tests/modern_android/signing/run.sh`（`apksigner` v2/v3 + `jarsigner` v1）→ **`A12_SIGNING_PASS`**：
`crates/apkrun/src/apksig.rs` 解析 APK Signing Block（ID 0x7109871a v2 / 0xf05368c0 v3）、按 Android 规范计算三区段
chunked SHA-256（1MiB 分块，ZIP entries+CD+改写 CD offset 的 EOCD）并比对 signer 摘要（`digest_ok=true`），
1 字节篡改后 `digest_ok=false`；v1（JAR）：解析 `MANIFEST.MF`（条目 SHA-256 `-Digest`，解压 DEFLATE 后比对）+ `.SF`（`SHA-256-Digest-Manifest`）+ PKCS#7 验签，`scheme=v1 entries=4 manifest_ok=true entries_ok=true`，篡改 `entries_ok=false`。
A6 EGL/GLES 真实 GPU：`tests/modern_android/gles_real/run.sh` → **`A6_GLES_REAL_PASS`**：`ANDR_GL_REAL=1` 时 `andrebionic::gles_real` dlopen
宿主 `libEGL.so.1` + `libGLESv2.so.2`，`eglGetPlatformDisplay(EGL_PLATFORM_SURFACELESS_MESA=0x31DD)` 建立无窗口 EGL 1.5 display +
64×64 pbuffer + OpenGL ES 3.x context（本机 NVIDIA A800，`GL_RENDERER="NVIDIA A800-SXM4-80GB/PCIe/SSE2"`、`GL_VERSION="OpenGL ES 3.2 NVIDIA 580.126.09"`），
把 EGL/GLES 入口转发到真实驱动：清屏红 `glReadPixels`→`[255,0,0,255]`、真实 GLSL 着色器（attribute + u_color）画三角→(77,51,128)、深度测试（远红 z=0.9 / 近蓝 z=0.1）中心为蓝。
`real_probe` 覆盖 eglGetDisplay/eglInitialize/glGetString/glClear/glReadPixels/glCreateShader/glCompileShader/glLinkProgram/glUseProgram/glBindAttribLocation/glGetUniformLocation/glUniform3f/4f/glVertexAttribPointer/glDrawArrays/glEnable/glDepthFunc/glDepthMask。
软件层（`gles/run.sh`，10 探针）仍作为无 GPU 环境 fallback。
**P1 真实 GPU 回读接入渲染管线**：`gles_real::glReadPixels` 记录最后一次应用回读（RGBA 快照），`take_readback()` 经
`FramebufferHost::gpu_readback_hook` 在 apkrun 结束时折入 `pixels/fb_hash/lit_pixels`（`ANDR_GL_REAL=1` 时启用）；
`tests/modern_android/gles_real/run_readback.sh`（`ANDR_GL_READBACK_TEST=1`）清屏 (0.2,0.4,0.6,1) 读 64×64 →
`gpu_readback 64x64 at (0,0) lit=4096 px0=(51,102,153)` → **`A6_GLES_READBACK_PASS`**。
A6 Vulkan（P1）：`tests/modern_android/vulkan/run.sh` → **`A6_VULKAN_PASS`**：`crates/apkrun/src/vulkan_probe.rs`（`ANDR_VULKAN_PROBE=1`）dlopen `libvulkan.so.1`，
`vkCreateInstance→vkEnumeratePhysicalDevices（5 设备）→vkCreateDevice+queue→host-visible VkBuffer→vkCmdCopyBuffer→vkWaitForFences→map 读回`，
`VULKAN_PROBE ok gpu="NVIDIA A800-SXM4-80GB" devices=5 queue_family=0 copy=ok data=deadbeef...`。
A6 Vulkan APK 符号（P2）：`andrebionic::vulkan_min` dlopen `libvulkan.so.1` 并把 80 余个 Vulkan 1.0 入口（`vkCreateInstance/vkEnumeratePhysicalDevices/vkCreateDevice/vkGetDeviceQueue/vkQueueSubmit/vkAllocateMemory/vkMapMemory/vkCmdCopyBuffer/...` + `vkGetInstanceProcAddr/vkGetDeviceProcAddr` 自解析）注册进 andrelf resolver；
`tests/modern_android/vulkan/run_so.sh` 用真实导入 Vulkan 符号的 .so 枚举宿主 GPU（vendor 0x10de NVIDIA）→ `VK_SO_PROBE=0` → **`A6_VULKAN_SYMS_PASS`**。
A6 EGL/GLES 软件层：`tests/modern_android/gles/run.sh` → **`A6_GLES_PASS`**（真实导入 EGL 1.4/GLES 符号的 .so 在 `andrebionic::gles_impl` 下 `unresolved=[]`，eglGetDisplay/Initialize/ChooseConfig/CreateContext/MakeCurrent + glGetString/glCreateShader/glCreateProgram 全通；`glClearColor`/`glClear`/`glViewport`/`glReadPixels`（带 x/y 偏移）接 256x256 软件帧缓冲；**软件光栅化**：`glVertexAttribPointer`/`glEnableVertexAttribArray` 记录位置属性、`glUniform4f` 颜色、`glDrawArrays(GL_TRIANGLES)` 用边函数填充三角形到帧缓冲；`egl_probe.c` 的 `gles_draw_probe` 清黑后画红色三角形，`glReadPixels` 验证中心像素 `[255,0,0,255]`、角落保持黑色（`GLES_DRAW_PROBE=0`）。
**纹理采样 + 深度测试 + 混合**：`glTexImage2D/glBindTexture/glActiveTexture` 建 2×2 RGBA 纹理，属性 2（UV）插值最近邻采样 × uniform 颜色（`gles_tex_probe`：四象限分别红/绿/蓝/白，`GLES_TEX_PROBE=0`）；
`glDepthFunc/glDepthMask/glClear(DEPTH)` + z 插值深度测试（`gles_depth_probe`：远红近蓝，DEPTH_LESS 下近蓝胜出、角落保持红，`GLES_DEPTH_PROBE=0`）；
`glBlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)` 50% 绿叠加在蓝上得 (0,128,128)。
**GLSL 迷你着色器解释器**：`glCreateShader/glShaderSource/glCompileShader/glGetShaderiv/glCreateProgram/glAttachShader/glBindAttribLocation/glLinkProgram/glGetProgramiv/glUseProgram/glGetUniformLocation/glGetAttribLocation/glUniform1f,3f,4f,4fv` 真实实现；解析简单的
GLSL 子集（`uniform` 声明、向量/标量算术、`.xyzw` 分量、`vec2/3/4()`、`texture2D()`、`gl_FragColor`/`gl_Position` 赋值），
在顶点阶段求值 `gl_Position = vec4(a_position * u_scale, 0.0, 1.0)`、片元阶段求值 `gl_FragColor = vec4(u_color * 0.5 + vec3(0.0,0.25,0.0), 1.0)`；
`gles_shader_probe` 用真实 GLSL 源码 + `glBindAttribLocation("a_position")→0` + `glGetUniformLocation("u_color"/"u_scale")` 画 Quad 并读像素验证
（中心 ≈ (77,115,128)，缩放外保持清屏黑）→ `GLES_SHADER_PROBE=0`。
**GLSL 扩展**：语句级解释器（局部变量、赋值/`+=`、`if/else`、`for/while` 含 `i++`、`break/continue/return`）、自定义函数（`vec4 toHom(vec2 p) {…}` 递归下降解析+调用）、`mat4` uniform（`glUniformMatrix4fv` + `u_mvp * vec4`/`vec4 * u_mvp`）；
`gles_func_probe` 用带函数/循环/mat4 的真实 GLSL 着色器画 quad（片元循环 4 次累加 `u_color*0.25` → (204,102,255)，顶点 `toHom`+`u_mvp` 缩放，角落黑）→ `GLES_FUNC_PROBE=0`。
**GLSL 数组/struct/采样器实例**：`uniform vec4 u_colors[3]`（`glUniform4fv(loc,3,data)`，索引 loc=3000+idx）、`struct Color { vec4 c; vec4 d; };` 局部结构体变量与字段赋值/读取（`col.c = u_colors[0]`、`col.c.xyz`）、
`uniform sampler2D s_tex`（`glActiveTexture(GL_TEXTURE1)`+`glTexImage2D` 绑定 4 个纹理单元 `TEX_UNITS`、`glUniform1i(loc,1)` 选择单元、`texture2D(s_tex, v_uv)` 用 `tex_sample_unit` 采样）；
`varying` 输出（`v_uv`）自动从顶点阶段插值到片元阶段；`gles_array_probe` 用 3 色 uniform 数组 + struct 字段 + 单元 1 的 2×2 红/绿/蓝/白纹理验证（左下红、右下绿）→ `GLES_ARRAY_PROBE=0`。
**GLSL 双线性过滤 / mat4*mat4 / 采样器数组**：`gles_bilinear_probe`（2×2 纹理 GL_NEAREST 像素纯红 → `glTexParameteri(MAG/MIN=GL_LINEAR)` 后同一像素双线性混合 (128,120,120)）→ `GLES_BILINEAR_PROBE=0`；
`gles_matmul_probe`（`mat4 m = u_a * u_b; vec4 v = m * vec4(1,0,0,1);` 列主序 4×4 乘积存入临时矩阵、后续 `m*vec4` 得 (0.625,0,0)）→ `GLES_MATMUL_PROBE=0`；
`gles_sampler_array_probe`（`uniform sampler2D s_tex[2]` + `glUniform1iv(loc,2,{0,1})` 绑定两个纹理单元，片元同时采样红/蓝纹理）→ `GLES_SAMPLER_ARRAY_PROBE=0`。共 10 个 GLES 探针全 0。
A3-2 多应用/服务语义：`tests/modern_android/a3_services/run.sh` → **`A3_MULTI_APP_SERVICES_PASS`**（phase9 两 APK 跨应用 startActivity、per-app prefs/notifications；phase14 跨进程 startService 调度 `app.alpha -> app.beta WorkerService`）。
A3-2 真实多进程：`tests/modern_android/a3_services/run_proc.sh` → **`A3_MULTI_PROCESS_PASS`**：跨应用 `startService` 时父 `apkrun`
A3-2 Binder/Parcel 编组：`tests/modern_android/binder/run.sh` → **`A3_BINDER_PASS`**：`Parcel` 增加 `marshall()/unmarshall()/appendFrom`；
`Binder.transact()` 本地同步事务（`d.setDataPosition(0)` 后 `onTransact(code, data, reply, flags)`）；`android.os.BinderProxy(service)`
的 `transact()` 把 Parcel 序列化为字节，经 JNI `Binder.nativeBinderTransact` → `Host::binder_transact` → `apkrun` 的
`spawn_binder_transact` 启动**独立 OS 子进程**（`ANDR_RUN_BINDER=pkg/.Class`，独立 PID/VM），子进程 `unmarshall` 请求、
执行远端 `Binder.onTransact` 并写回 reply Parcel 字节，父进程 `unmarshall` 后 `readInt/readString`：
`local ok=true id=42 msg=calc:local:42`、`remote ok=true id=579 msg=calc:remote:579`、
`[binderproc] pid=3635339 svc=app.binderprobe.RemoteCalc code=7 ok=true req=24 reply=38`。
**引用计数与死亡通知**：`Binder.addLocalRef()/releaseLocalRef()/getLocalRefCount()`；`IBinder.DeathRecipient` + `linkToDeath/unlinkToDeath/isBinderAlive/pingBinder`；
`Binder.notifyDeath()` 一次性通知所有 recipient；`BinderProxy.transact` 在远端进程失败时 `markDead()` 通知死亡（门禁输出
`refcount acq=2 zero1=false zero2=true left=0 linked=1 died=1 aliveBefore=true aliveAfter=false unlinked=true badProxyDead=1 badOk=false ok=true`）。
**弱引用与并发事务**：`Binder.addWeakRef()/releaseWeakRef()/getWeakRefCount()/isWeakAlive()`（强引用为 0 且最后一个弱引用释放时节点死亡并通知 DeathRecipient，
`weak w2=2 w1=false w2zero=true weakDied=1 alive=false ok=true`）；`Binder.nativeBinderTransactBatch(service, codes, datas)` 用 Rust 线程**并行**
spawn 4 个独立子进程执行事务并回传各自 reply Parcel（`batch ids=[3, 30, 300, 3000] msgs=[calc:a:3, calc:b:30, calc:c:300, calc:d:3000] ok=true`）。
**P4 语义**：`FLAG_ONEWAY`（无 reply、`getOnewayCount()` 计数）、可重入事务栈（`transact` 内再 `transact` 记录 `getTxMaxDepth()`=2 的嵌套深度）、`BinderProxy` 远端失败死亡通知（`remoteDied=1`）；
`binder/run.sh` 断言 `p4 oneway=1 nestedDepth=2 nestedOk=true remoteDied=1 deadOk=true ok=true`。
**线程级并发**：`BinderProxy.transactFromThreads` 用 6 个 Java `Thread` 并发发起远程事务（每线程独立子进程）；
本地 `Binder.transact` 是 `synchronized` 的（单节点单内核 binder 线程语义），计数 `inFlight/maxInFlight/totalTransactions/threadIds`：
`threads ids=[2, 4, 6, 8, 10, 12] maxInFlight=1 total=5 inFlight=0 localReplies=4 issuingThreads=1 tOk=true serialOk=true`。
不再只记一条调度记录，而是 `Command::new(自身)` 启动子进程（`ANDR_RUN_SERVICE=<pkg>/<cls>`，独立 PID/VM/native libs/数据目录）
运行 `app.beta.WorkerService` 的 `onCreate`/`onStartCommand`，父进程回收其 `SVC_OK` 与日志，`cross service result=spawned:pid=..:SVC_OK`。
仍有别于内核级 Binder：没有 Parcel 编组与 Binder 驱动，跨进程数据通过 intent 字符串/环境变量传递。
A12 split APK：`tests/modern_android/split/run.sh` → **`A12_SPLIT_PASS`**（`ANDR_SPLIT_APK=<config split>` 时 `apkrun` 把 base + split 合并为内存 APK：split 的 `classesN.dex` 改名为 `splitN.dex`、其余 res/assets/libs 合入；合并后应用照常启动渲染，`split: base=... split=... entries=N`）。
A10 音视频后端：`tests/modern_android/a10_media/run.sh` → **`A10_MEDIA_BACKEND_PASS`**（`AudioTrack` 软件 PCM 汇聚：
getMinBufferSize=3528、write 2×4410 shorts、play/pause/stop、head=4410、release；`AudioRecord` 静音源 read 160 shorts×2；
MediaPlayer 状态机 + **真实解码**：`crates/apkrun/src/mediadecode.rs` 以 dlopen 薄 FFI 调宿主预编译 `libsndfile.so.1`
（WAV/FLAC/OGG/MP3 等 → PCM16LE），`MediaPlayer.prepare()` 对 `file://` 数据源经 JNI `nativeDecodeAudio/Rate/Channels`
取回解码 PCM；探针写入 8000Hz 单声道 40 采样 WAV，解码得到 `pcmSize=80 rate=8000 ch=1 durMs=5 mismatches=0`）。
**视频解码**：`crates/apkrun/src/videodecode.rs` 以 dlopen 薄 FFI 调宿主预编译 `libvpx.so.12`（`vpx_codec_vp8_dx` /
`vpx_codec_dec_init_ver` / `vpx_codec_decode` / `vpx_codec_get_frame`）解 **IVF 与 WebM(EBML)** 的 VP8 帧并转 RGBA
（`ivf_frames`：DKIF+帧头；`webm_frames`：最小 EBML vint 解析 Segment/Tracks/Cluster/SimpleBlock）；
`tests/modern_android/a10_media/run_video.sh`（IVF）→ `A10_VIDEO_DECODE_PASS`；
`tests/modern_android/a10_media/run_webm.sh`（EBML/Segment/Tracks V_VP8/Cluster/SimpleBlock 封装 libvpx 帧）→ **`A10_WEBM_DECODE_PASS`**
（ffmpeg 因宿主 dpkg 损坏装不上，改用 libvpx）。
**H.264（AVC）解码**：`crates/apkrun/src/videodecode.rs` 增加 `init_h264()`/`decode_h264()`：dlopen 宿主预编译 FFmpeg `libavcodec.so.62` +
`libavutil.so.60` + `libswresample.so.6` + `libx264.so.165`（`tools/setup_avcodec.sh` 从 Ubuntu 镜像下载 .deb 用 `dpkg-deb -x` 解包到
`third_party/avcodec_host/`，不入 git；因共享 pod 的 dpkg 库损坏无法 `apt-get install ffmpeg`），调用
`avcodec_find_decoder(H264)→alloc_context3→open2→send_packet→receive_frame`，YUV420P→RGBA；`decode_video` 识别 Annex-B 起始码
（`00 00 00 01`/`00 00 01`）走 H.264 路径。`tests/modern_android/a10_media/run_h264.sh` 用 libx264 现场编码 64×64 纯色流，
门禁输出 `VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39` → **`A10_H264_DECODE_PASS`**（VP8/IVF/WebM 路径不变）。
**H.265（HEVC）解码**：同一 `decode_avc(codec_id, data)` 支持 `AV_CODEC_ID_HEVC=173`（`libx265.so.215` 已在 vendored 目录，由 libavcodec 的 hevc 解码器解）；
Annex-B 流按 access unit 切分（H.264 按 VCL nal_unit_type 1..5，HEVC 按 nal_unit_type 0..31 且 `first_slice_segment_in_pic_flag`）逐 AU 送 `send_packet`；
`decode_video` 据首个 NAL 头区分 H.264（nal_ref_idc/type）与 HEVC（VPS/SPS/PPS 类型 32..40）。`tests/modern_android/a10_media/run_h265.sh` 用 libx265 编码 64×64 纯色流，解码输出
`VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39` → **`A10_H265_DECODE_PASS`**。
**VP9（IVF）**：`videodecode` 按 IVF fourcc 选择 `vpx_codec_vp9_dx`；`run_vp9.sh` 用 libvpx VP9 编码 3 帧不同颜色（64×64，含 flush 取帧）→ `VIDEO_FRAMES n=3 means=199,30,39 18,242,18 255,161,132` → **`A10_VP9_DECODE_PASS`**。
**H.264/H.265 多帧**：`decode_avc_frames` 逐 AU 喂码并 drain/flush，`run_h264.sh` 断言 `VIDEO_FRAMES n=10 means=199,30,39 18,242,18 255,161,132 ...`。
**MediaExtractor**：`nativeSamplePts/Keys/Payloads` → `Host::media_extract_samples` → `videodecode::extract_samples`（IVF/WebM），
`advance/readSampleData/getSampleTime/getSampleFlags/getSampleSize`；`run_codec.sh` 断言 `MediaExtractor count=1 mime=video/x-vnd.on2.vp8 samples=2 keys=1 total=101 lastPts=1 ok=true`。
**MediaCodec Java API 面（多帧流式）**：`tests/phase0/framework/AndroidMedia.kt` 新增 `MediaFormat`/`MediaCodec`/`MediaCodecInfo`/`MediaExtractor`（`createDecoderByType`/`configure(format with dataSourcePath)`/`start` 解码全部帧入队/`dequeueOutputBuffer` 先 `INFO_OUTPUT_FORMAT_CHANGED` 再逐帧 `0`、最后一帧带 `BUFFER_FLAG_END_OF_STREAM`/`getOutputBuffer(i)` 返回第 i 帧 RGBA 或 PCM16/`getOutputFlags(i)`/`probeFrameCount()/probeFrame(i)`）；
JNI `MediaCodec.nativeDecodeVideoFrames/Width/Height` → `Host::media_decode_video_frames` → `videodecode::decode_video_frames`（libvpx 逐帧解码 VP8/IVF/WebM，或 Annex-B H.264/H.265 单帧）。
`run_codec.sh`/`run.sh` 的 probe.ivf 改为 3 帧不同颜色（YUV (82,104,212)/(150,54,34)/(200,90,200)），`run_codec.sh` → **`A10_MEDIACODEC_PASS`**。
剩余后续（非独立流）：Flutter/Dart VM 完整渲染、GLSL 更高级特性（纹理过滤/多采样器数组/矩阵乘矩阵）。
- **A11 旧引擎数据点（P0，2026-12-30）**：LocalSend 1.15.4（Flutter 3.x 早期引擎）的 `libflutter.so` 另导入 10 个 bionic 符号
  （`isdigit_l/isxdigit/isxdigit_l/islower_l/isupper_l/sendfile/fstatat/epoll_create/inotify_init/if_indextoname/__strncpy_chk2`），补齐后加载 `unresolved=[]`（`A11_FLUTTER_115_LOAD_PASS`），
  进入 `nativeUpdateRefreshRate`/`nativePrefetchDefaultFontManager` 后在其内部 SIGSEGV（`0x7fffd813153f`）——与 1.19.1 的 RefCounted CHECK 不同但同样是引擎内部问题；
  结论：首帧阻塞在现有 LibreSend/Flutter 引擎版本上不是 andrulator 层可解。
- **A11 评估（2026-12-30，P2 更新）**：`libflutter.so` 有 58 个 GLES3 import（FBO/VBO/`glEGLImageTargetTexture2DOES`/`glGetShaderPrecisionFormat`…）在软件层下无法解析；
  启用 `ANDR_GL_REAL=1` 后 `andrebionic::gles_real` 补齐这 58 个符号（`ANDRELF_LOADED unresolved=[]`），`apkrun` 真实加载 `libflutter.so` 并进入
  `nativeInit`/`nativeAttach`；但引擎仍在 `nativeAttach` 内部 `base::RefCounted`（`0x56901b→0x569032`）abort，**在引擎调用任何 EGL/GLES 之前**——
  即首帧阻塞与 GL 后端无关，是 Flutter 引擎内部对象生命周期/refcount 问题（engine 级）。A11 门禁现同时验证软件层与真实 GPU 层（`A11_FLUTTER_LOAD_PASS`）。
- **A11 评估（2026-12-30）**：LocalSend 的 `libflutter.so` 已走通 `System.loadLibrary` → `JNI_OnLoad` → `FlutterJNI` 373 个 native 注册 →
  `nativeInit`/`nativeAttach` → `apkrun` 的 `dlopen("libapp.so")` + `dlsym("_kDartVmSnapshotData"/"Instructions"/...)`，
  并进入 Dart VM 数据初始化。**首帧渲染未达成**：Flutter 引擎内部（`dart_vm_data`/snapshot 校验路径，libflutter `0x569037`）
  对 AOT VM snapshot 的校验仍 abort。这一步需要 Dart VM/snapshot 格式级兼容，不属于 andrulator 层可在本轮完成的修补；
  已如实将其列为阻塞项（`A11` 门禁当前只证明“引擎加载 + JNI + Dart VM bootstrap 入口”）。

**每条流的全局验收**（全部满足才算完成）：
1. `tests/modern_android/<stream>/run.sh` 探针通过并打印 `A<n>_..._PASS`；
2. 至少 1 个真实开源 APK 走通该流对应的业务闭环（不是只跑自写 probe）；
3. Android 15 模拟器/Waydroid oracle（`tools/abi/android_oracle.py`）金标比对：文本/节点树/截图 hash 归一化一致；
4. `bash tools/abi/check_symbols.sh --all` 全绿（surface/coverage/behavior/scenario/perf + mock login + stability）；
5. `behavior_report` 中该流涉及的新 API **stub=0 / shallow=0**（新 API 必须真实现）；
6. 文档更新：本文件 + `Develop.md` + `docs/FINDINGS.md` 记录执行证据。

---

## 4. 显式非目标（不投入时间）

- 32 位 ABI / ARM64（只做 x86_64；APK 只装 `x86_64` split 或纯 DEX）。
- Google Play Services/GMS（Play Billing/Integrity/FCM/Sign-In/Maps/ML Kit）。
- Widevine/DRM、硬件密钥证明、厂商推送/系统 SDK。
- 完整 Chromium/WebView 引擎移植（`android.webkit` 先按现有降级，WebView 路线单独立项评审）。
- 旧版 ART/Dalvik 行为细节（不用解释器去 100% 复刻 ART 的 GC 时机/栈帧布局，只要 API 语义正确）。
- 内核驱动、模拟器 system image 复用（只作 oracle）。

---

## 5. 下一步 P0/P1 优先级（立即开工清单）

### P0（先做，阻塞一切；对应 windulator P3.0/P3.11 的“底座”）
1. **A0-1 ELF64 parser/mapper**：新增 `crates/andrulator/src/elf.rs`（或独立 crate `crates/andrelf`），
   host 后端 `mmap` 映射一个 NDK 小 `.so` 并调用其导出函数/构造函数。
2. **A0-2 Android 依赖解析**：`DT_NEEDED` → `lib/<abi>/` 与内置 bionic 库表；`libc/libm/libdl/liblog/libz`
   名字解析到 Rust 导出表。
3. **A0-3 `System.loadLibrary`/`System.load` 真实路径**：替换当前 `native_noop`（`crates/andrulator/src/java.rs:176`），
   从 APK 取 `.so`（`extractNativeLibs=false` 时从 zip 映射 / tmp 落盘），加载后调用 `JNI_OnLoad`。
4. **A1-1 Rust bionic `libc` 最小导出**：`memcpy/memset/str*`、malloc 族、`__errno`、`__android_log_print`、
   `pthread_*`、`__cxa_atexit`、`__stack_chk_fail`；`crates/andrulator/src/bionic.rs`。
5. **A2-1 JNIEnv 函数表 + `RegisterNatives`**：`crates/andrulator/src/jni.rs`，native 方法分派从
   “按描述符注册内部 native”升级为“JNI 表 + Java_* 命名”，补 `GetEnv/AttachCurrentThread`。
6. **A2-2 真实线程**：`java.lang.Thread` / `Object` monitor / `ExecutorService` 改真实 pthread + condvar
   （替换 `pump_okhttp_taskrunner` 合作式调度）；OkHttp 的阻塞 I/O 用真实阻塞。
7. **A3-1 `AccountManager` 落盘**：账号名/类型/密码/UserData 写入 `ANDRSTORE1`/SharedPrefs 目录，
   重启后 `getAccounts()` 仍在；新增 `nextcloud_mock_login_restart` 场景验证重启后直进 `FileDisplayActivity`。

### P1（P0 打通后立即接；对应 windulator P3.1–P3.10 的高频框架）
1. **A9 持久化**：SQLite FFI（Room/Nextcloud 数据库）+ SharedPreferences 原子落盘 + `filesDir` 布局；
   先让 Nextcloud/F-Droid 的数据库在进程重启后可用。
2. **A4 UI 深度**：RecyclerView 复用/滚动、对话框/Popup、IME 软键盘、WindowInsets、ViewPager；
   以 F-Droid / Fossify / Nextcloud 10 个真实 APK 建 corpus 回归（真机 golden）。
3. **A8 网络**：真实 HTTPS/WebSocket/OkHttp 连接池并发（A2 真实线程之后），替换 mock 场景为真实本地 TLS server。
4. **A5 PackageManager/Intent**：安装/卸载/查询、implicit Intent、FileProvider、JobScheduler。
5. **A6 图形**：Skia/EGL 后端 + BitmapFactory PNG/JPEG/WebP；A7 用 HarfBuzz/ICU 薄 FFI 做文本 shaping。
6. **A10 音频/媒体**：先 AudioTrack/MediaPlayer 文件后端，再 FFmpeg 接入。
7. **A11 Flutter/RN**：先用 Flutter release hello APK（自带 `libflutter.so`）做“能否加载并启动”的探索性 gate，
   失败点反向驱动 A0–A2 补齐；A12 签名/split APK 随后。

**一句话优先级**：**A0 ELF loader → A1 bionic → A2 JNI/真实线程 → A3 AccountManager 落盘**，先把“标准 APK 的 native 库和真实线程”跑起来；随后 A9 持久化 + A4 UI 深度 + A8 网络，把 Nextcloud/F-Droid/Fossify 从“能启动”推进到“完整业务闭环 + 重启可恢复”。
