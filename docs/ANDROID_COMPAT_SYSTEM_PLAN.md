# Android 兼容系统路线（纠正版，2026-12-30）

> 本文修正 `docs/PLAN.md` 里 “Phase 3 native `.so` / Flutter decision gate（DECIDED：pure-DEX）” 与
> `docs/DECISIONS.md` D4 的结论。目标不是 “在自研 VM 上跑纯 DEX 应用”，而是**一整个 Android
> 兼容系统**：能运行真实标准 APK —— 含 native `.so`（NDK/JNI/Flutter/Compose 原生库）、真实多线程、
> 系统服务（ActivityManager/PackageManager/WindowManager/Binder）、持久化账号与数据。

## 0. 为什么必须转向（darwulator/windulator 的实证）

`easy-os-darwulator` 能跑真正的 Swift、C/C++、Go、Rust 二进制，做法不是解释它们的字节码，而是：

1. **loader 把 Mach-O 段用 host `mmap(MAP_FIXED)` 映射到真实地址空间**（`crates/loader`、`crates/dyld`；
   base-linux 用 host mmap，easyos ring-3 `darwinserver` 用 easyrt Frame/VSpace 映射），
   fixup 后 **`std::mem::transmute(entry)` 直接调用 x86_64 入口**（`crates/rt/src/main.rs:118`）。
2. **ABI 是用宿主语言重写系统库**，不是重写语言运行时：
   - Rust 导出 Darwin libc 符号（libsystem，`#[no_mangle] extern "C"`），ObjC runtime、CoreFoundation 同为 Rust；
   - Foundation/AppKit/SwiftUI 等 Darwin 框架层用 Swift（官方 swiftc 编译成真实的 `lib*.dylib`，由 loader 加载）；
   - 因此 Swift 的官方 `libswiftCore.dylib` 是**原样加载运行**的，C++ 的 `libc++.1.dylib`/`libc++abi.dylib`
     也被交叉编译后用 loader 原样加载（`tests/cxx/`、P28.1）；Go/Rust 的静态二进制只依赖 libSystem/POSIX ABI
     和 TLS（`%gs:0x30`），直接跑起来（`tests/corpus_real/bin/` 30 个真实 CLI：zellij/rg/fzf/yazi…）。
3. **唯一 host 边界是 `crates/hostsys`**（trait `HostSys`）：base-linux 是 Linux syscall；easyos 上是 ring-3
   `darwinserver`（VSpace/Frame、FsSession、TCB、fault endpoint 派发 syscall）。上层全部是 Darwin ABI 逻辑。
4. **同一套 loader/runtime 两个后端**：base-linux 做开发/门禁，easyos QEMU 做生产验证。

对照 andrulator：现在是 **Rust 解释执行 DEX 的虚拟机**，单线程、没有 ELF 加载器、没有真实地址空间、
没有 bionic/libc ABI、没有 JNI、`AccountManager` 仅内存、OkHttp 线程靠合作式 pump —— 这正是“跑不了真正
标准应用”的根源；这些不是定位，是**缺陷**，需要按 darwulator/windulator 的路子重做执行底座。

## 1. 目标架构

```
APK (DEX + .so + manifest + resources + assets)
  ├── DEX ────────── ART 兼容运行时：DEX → x86_64 原生代码（baseline JIT 起步，可换编译器后端）
  │                   + Android Java/native 线程模型（真实 pthread/TCB + Java Thread 映射）
  ├── ELF .so ────── Android ELF loader（linker64 语义：DT_NEEDED/DT_RPATH/DT_RUNPATH、符号版本、
  │                   ifunc、TLS、重定位、dlopen/dlsym）→ 映射进真实进程地址空间
  ├── bionic ABI ─── libc/libm/libdl/liblog/libz/libc++_shared 等（Rust 导出 C ABI，或受限复用
  │                   不可得时自行实现 NO AOSP 二进制）
  ├── JNI ────────── JNIEnv 函数表 → 我们的 runtime（对象/字段/方法/异常/线程附着/局部引用）
  └── 系统服务 ───── system_server 等价物：PackageManager / ActivityManager / WindowManager /
                      Binder IPC（AIDL 语义）/ ContentProvider / Notification / Storage
```

- **框架层语言划分**：与 darwulator 对齐 —— 系统层/运行时/ABI 用 Rust；Android API 表面用 Kotlin（现有
  `tests/phase0/framework` 可保留并作为兼容框架层）；C ABI 符号由 Rust `extern "C"` 导出。
- **保留 clean-room 规则**：不复用 AOSP 二进制（libart/bionic/linker64/system_server/boot.art）——但
  “不复用 AOSP 二进制” 的代价是**必须自己实现 Android ELF loader + bionic ABI + ART**，不能再回避。

## 2. 分阶段路线

### Phase A —— 执行底座：真实地址空间 + native ELF（最高优先级）
1. 进程模型：每个 APK 一个真实进程/地址空间（base-linux 用 host mmap；easyos 用 ring-3 server 的
   VSpace/Frame）。DEX 与 .so 同处一个地址空间，对象指针是真实指针或显式 handle。
2. ELF loader：`crates/loader` 新增 Android ELF64（PT_LOAD 映射、DT_NEEDED/DT_SONAME/DT_RUNPATH、
   `__attribute__((constructor))`、`DT_INIT_ARRAY`、TLS、relocation、`dlopen`/`dlsym`/`dlclose`）。
3. bionic 最小 ABI：libc（内存/字符串/stdio/malloc/pthread/signal/errno）、libm、libdl、liblog、libz、
   `libc++_shared`（交叉编译上游 libc++ 成 Android x86_64 或实现 Itanium ABI 最小集）。
4. 验收：一个纯 C `libfoo.so`（NDK 编译，含 JNI_OnLoad + 构造器 + 线程）被 APK 加载并调用；APK 语音/网络类
   原生库（如 Nextcloud 的 libsqlcipher/libcrypto 之外的最小 native probe）能 `dlopen` 成功。

### Phase B —— JNI + ART 兼容运行时
1. JNIEnv 函数表（NewStringUTF/GetFieldID/GetMethodID/Call*/NewObject/Throw/ExceptionCheck/
   AttachCurrentThread/局部+全局引用）。
2. 把 DEX 解释器变成 ART 兼容运行时：
   - 短期：解释器 + **真实 C ABI 边界**（native 方法注册表升级为 JNI 表驱动，支持 `RegisterNatives`）；
   - 中期：DEX → x86_64 baseline JIT（或 vendor 一个干净 JIT 引擎），性能目标：冷启动 < 1s、登录流程
     步数预算不再是问题；
   - Java 线程 = 真实 pthread，`Thread.sleep`/`Object.wait`/`Lock`/`Future` 走真实 OS 同步原语。
3. 验收：带 JNI 的应用（例如使用 OpenSSL/JNI callback 的 APK）**完整业务流程**跑通；`java.lang.Thread`
   多线程并发执行（生产/消费、OkHttp 并发连接）真实并行。

### Phase C —— Android 系统服务与进程间通信
1. Binder 等价物：进程间 IPC（easyos endpoint/shared memory 或 base-linux socketpair+共享内存）+
   AIDL 代理/stub 生成；`ServiceManager` 式注册表。
2. 系统服务进程（system_server 等价）：PackageManager（安装/权限/签名/Intent 解析/活动栈）、
   ActivityManager（任务栈/生命周期/多进程）、WindowManager（窗口/输入焦点/合成）、
   Notification/ContentProvider/AccountManager（**落盘持久化**）、Storage/Access Framework。
3. WebView：真正的 WebView 引擎是巨大工程（Chromium 级）；先接系统 WebView API 的桥（或受限 GC 子集），
   不能再用玩具 JS 引擎冒充 WebView 完整能力。

### Phase D —— 设备与图形/媒体
1. 图形：Vulkan/EGL/GLES 子集（或 Skia 预编译依赖 + Rust FFI，符合 D3 第三方规则）；HWUI 等价硬件加速。
2. 音频（AudioTrack/OpenSL ES/AAudio）、相机、传感器、位置、蓝牙、NFC：按目标应用优先级补齐。
3. 编解码/DRM：MediaCodec 后端（FFmpeg/软件或 Vulkan Video）。

### Phase E —— 产品化与兼容验证
1. 真实 APK 语料扩到 100+，按“能启动 → 能联网 → 能读写文件 → 能显示图片 → 能播放音视频 → 能持久化”验收。
2. ABI/行为门禁对齐 darwulator：真实 AOSP SDK（android.jar/NDK）做编译期契约，Waydroid/Android 模拟器做
   oracle（已有 `tools/abi/android_oracle.py`），金标准为真机行为不是自造快照。
3. 性能预算：启动墙钟、帧时间（16ms）、内存；解释器步数预算退出历史舞台。

## 3. 对现有资产的处置

- **保留**：`crates/andrulator` 的 DEX 解析/类模型/解释器可演进为 ART 兼容运行时的前端；`tests/phase0/framework`
  的 Kotlin `android.*` 可演进为兼容框架层；`tools/abi` 的 surface/coverage/scenario 门禁继续用于回归；
  17 个 APK 语料与 mock server/Nextcloud 场景继续作为回归基线。
- **废弃/重做**：`D4 No Linux ABI` 与 `Phase 3 pure-DEX decision`；单线程合作式调度（等点 pump）应改为
  真实线程；`AccountManager` 内存实现必须落盘；OkHttp 靠 sleep/pump 的路径被真实阻塞 I/O 取代。
- **不要做**：继续在解释器步数里堆“能渲染首屏”的假象；用 mock 登录+空壳 FileDisplayActivity 作为终点。

## 4. 第一周可执行清单（按此开工）
1. 写 `crates/loader`（Android ELF64 解析 + 映射）并在 `apkrun` 中做一个“加载 libhello.so 并调用 `JNI_OnLoad`”的 host 测试。
2. 在 `crates/andrulator` 加 JNIEnv 表 + `RegisterNatives` + `System.loadLibrary` 真正加载 ELF。
3. 把 DEX 线程（`java.lang.Thread`/`Object` monitor/`Executor`）改成真实 pthread。
4. 把 `AccountManager` 与 SharedPreferences/SQLite 统一走落盘存储；加“重启后仍登录”场景。
5. 选一个含真实 native 库的中型 APK（如 VLC 的 libvlc / KeePass 的 libkeepass）作为 Phase A/B 的验收目标。
