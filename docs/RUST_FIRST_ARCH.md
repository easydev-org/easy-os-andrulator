# Rust 主体化与中间层削减（对齐 darwulator 的分层原则）

> 回答一个问题：darwulator 的计划里把 CoreFoundation/运行时/libsystem 用 Rust
> 写、把 Foundation 等写成 Swift（并 vendor swift-foundation），andrulator 有没有
> 对齐？我们的最终目的是在 easyos 上做一个 **Android 兼容发行版**，能削掉 AOSP
> 几百万行中间层，最终主体用 Rust 重构。

## 0. 先校正一个事实：darwulator 并没有“用 Rust 重写 Foundation”

看 `easy-os-darwulator/docs/PLAN.md` / `FINDINGS.md` / `DEVELOPER_GUIDE.md`
（`dev/phase0`，2026-12-25 拉取）：

| darwulator 层 | 语言 | 真实行数 | 为什么是这个语言 |
|---|---|---|---|
| `crates/loader` / `dyld` | Rust | 1,246 | Mach-O/动态链接是系统层，无 ABI 语言约束 |
| `crates/libsystem` | Rust | 6,512 | Darwin libc ABI = C ABI，Rust `export` 即可 |
| `crates/objc` | Rust | 3,478 | objc4 C ABI 运行时（msgSend/类元数据/ARC） |
| `crates/corefoundation` | **Rust** | 2,593 | CoreFoundation 是纯 C API；`CFString/CFArray/CFDictionary/CFURL/CFPropertyList/CFRunLoop/CFNotificationCenter` 全部 Rust 实现，导出 C ABI |
| `crates/darwinserver` | Rust | 802 | easyos 后端（seL4 VMM/FsSession/syscall 派发） |
| `swift/Foundation` | **Swift** | 27,125 | **必须**是 `@objc` 类 + 与 Apple `Foundation.swiftmodule` 的 Swift ABI 对齐（vtable/`@frozen`/`@inlinable`/mangled symbols）；`swift-foundation`（FoundationEssentials，129k 行纯 Swift，Apache-2.0）作为 third_party vendor |
| `swift/SwiftUI` + `AppKit` + `Combine` + `CoreGraphics` + `Metal` + ... | Swift | 58,503 | Apple 闭源框架的 ABI 是 **Swift ABI**（`$s7SwiftUI...` 符号、`@frozen` MemoryLayout、protocol witness table），只能用 `swiftc -enable-library-evolution` 编译 Swift 才能被 Apple-SDK 编译的客户端链接 |

结论：darwulator 的原则不是“全用 Rust”，而是——

> **不暴露语言 ABI 的系统层（loader/dyld/libc/objc runtime/CoreFoundation/
> window server/easyos 后端）全部 Rust；只有“必须与 Apple 的 Swift/ObjC ABI
> 二进制兼容”的 API 门面层（Foundation NS*、SwiftUI/AppKit/...）才用 Swift，
> 并复用上游 pure-Swift 的 swift-foundation。**

它复用/不重写：Swift 工具链与 stdlib、libc++/libunwind/libdispatch、ICU/
FreeType/HarfBuzz/OpenSSL/SQLite、swift-foundation 值类型；只自研 ABI 门面与
Apple 闭源语义。

## 1. Android 侧的对齐情况（现状盘点）

我们的分层（`docs/ARCH.md`、`docs/DECISIONS.md`）：

```
APK (DEX + manifest + resources + assets)
      │
┌─────▼──────────────────────────────────────────────┐
│ Rust: VM / dex / GC / 解释器 / 异常 / 线程           │  ~27k 行 Rust
│   java.* 内置类（359 个 descriptor，Rust 实现）      │
│   android.* 零星内置（31 个：Build/SystemProperties/ │
│     Log/DisplayInfo/GcStats/VmStats/...）            │
├─────┬──────────────────────────────────────────────┤
│ Kotlin: 自写 android.* 框架 boot.dex（501 类）        │  ~12.2k 行 Kotlin
│   手写 247 类 8.8k 行 + gen_*.kt 252 类 3.4k 行      │
│   69 个 external fun 跨到 Rust native hook           │
├─────┬──────────────────────────────────────────────┤
│ Rust: 宿主服务/资源/host（apkrun/server/apk + Host）  │  ~7k 行 Rust
│   Host/FsHost/SqliteHost/NetHost/ResData/布局/资源    │
├─────┬──────────────────────────────────────────────┤
│ easyos (easyrt) 后端                                 │  (server crate)
└─────────────────────────────────────────────────────┘
```

**对齐了吗？部分对齐，关键差异在“语言边界”的判定：**

1. **已对齐**：
   - 系统层全 Rust：DEX 解析、VM、GC、`java.*` 359 类、资源解析、SQLite/文件/
     网络 host、`android.util.Log`/`Build` 等原生部分、easyos 后端（`server` crate）。
   - 不引入 AOSP 二进制（无 libart / bionic / linker64 / system_server /
     SurfaceFlinger / framework.jar / boot.art），无 Linux guest、无 linuxserver，
     这一层的“AOSP 几百万行”已经不存在了。
   - 第三方复用边界（D3）与 darwulator 一致：pure-language DEX（kotlin-stdlib、
     kotlinx、androidx/Compose）vendor；C/C++ 基础设施走预编译薄 FFI（SQLite、
     HarfBuzz/ICU/FreeType、libpng/jpeg/webp）。
2. **没对齐/需要决策**：`android.*` 框架层 **501 个类写在 Kotlin 里，编译成我们
   自己的 `boot.dex`**（`tests/phase0/out/boot.dex`，8.8k 行手写 + 3.4k 行生成
   stub），而其中又有 31 个 `android.*` 类/百来个 native 方法写在 Rust 里。
   这是和 darwulator “语言按 ABI 需要划分” 不同的地方：
   - **Android 的 DEX ABI 是“类名 + 方法签名（descriptor）”查找，不是 Swift
     那种语言专属 ABI**。所以 `android.*` 没有“必须用 Kotlin 写”的硬约束：
     它完全可以像 `java.*` 一样由 Rust 内置类提供（VM 注册 descriptor 即可）。
   - 保留 Kotlin 框架的理由只是**实现便利**：Kotlin 源码比 Rust 手工注册
     `(class, name, proto, fn)` 表更容易写 1000+ 个签名、有类型检查、`abstract`/
     `interface`/继承体系天然成立、生成器（`gen_*.kt`）简单。
   - 代价是：多一层构建链（kotlinc + d8）、多一份 boot DEX、Kotlin↔Rust 边界
     69 个 `external fun`、以及“框架类名/签名两处真相”（Kotlin 声明 + Rust
     native 表）——这正是要“削掉中间层”的候选。

## 2. “削掉 AOSP 几百万行”具体削掉了什么

`docs/ARCH.md`/`DECISIONS.md` 已明确不包含：ART（~1M+ 行 C++：解释器/JIT/AOT/
GC/类加载/调试）、bionic + linker64（libc/libm/libdl/动态链接器）、
`framework.jar`/`boot.art`（AOSP Java framework 数百万行）、`system_server`
（AMS/PMS/WMS/...）、`SurfaceFlinger`/hwui、HAL/厂商服务、Binder 内核驱动、
Linux guest + linuxserver、OpenJDK/libcore。

我们剩下的只有 3 个自有组件：
1. **Rust 运行时**（VM + java.* + host services + easyos 后端）——对应 darwulator
   的 loader/dyld/libsystem/objc/CoreFoundation/darwinserver；
2. **Android API 层**（`android.*`）——对应 darwulator 的 Foundation/AppKit/
   SwiftUI/...；
3. **第三方 pure-DEX 库**（kotlin-stdlib/kotlinx/androidx/Compose vendor）——
   对应 darwulator vendor 的 swift-foundation 与 Swift stdlib。

## 3. 目标架构：Rust 主体化（S5 里程碑）

### 3.1 目标形态

```
APK (classes*.dex + manifest + resources + assets)
   │
┌──▼─────────────────────────────────────────────────────────┐
│ andrulator（Rust，单个 easyos 服务；无 boot DEX、无 Kotlin）  │
│  • dex 解析 / VM / 解释器 / GC / 线程                      │
│  • java.* + android.* 全部由 Rust 内置类注册               │
│    （签名表由 SDK 契约自动生成，行为函数手写/逐步补齐）       │
│  • 资源/AXML/arsc、图形、文本、字体、SQLite、网络、系统服务  │
│  • Host trait：Linux apkrun 后端 / easyos easyrt 后端      │
└──┬─────────────────────────────────────────────────────────┘
   │ 预编译 C/C++ 薄 FFI：SQLite / HarfBuzz / ICU / FreeType / png/jpeg/webp / Skia
   │ 第三方 pure-DEX：kotlin-stdlib / kotlinx / androidx / Compose（运行时加载，不改）
   ▼
easyos（easyrt）
```

“Rust 主体” = **产品二进制里只有 1 个 Rust 可执行文件 + 可选的第三方 C 库 +
APK 自带 DEX**；没有 `boot.dex`、没有 kotlinc/d8 运行时依赖、没有 Kotlin 源码
层、没有 JVM/AOSP 组件。

### 3.2 为什么可行（Android 与 Apple 的根本差异）

| | darwulator（Darwin/Swift） | andrulator（Android/DEX） |
|---|---|---|
| 应用调用系统 API 的绑定方式 | Swift mangled symbol / `objc_msgSend` 按 selector 查类，**ABI 是语言级别的** | 虚拟机解释 DEX 的 `invoke-*`，**按 `类名.方法名(参数描述符)返回` 查**，ABI 只是名字+签名 |
| 系统框架是否必须用某种语言写 | 必须：需被 `swiftc -enable-library-evolution` 编出 Apple 兼容的 vtable/`@frozen`/符号 | **不必须**：只要我们 VM 的类表里有合法的 `Landroid/...` 类和签名，调用就能解析 |
| 结论 | Foundation/SwiftUI/AppKit 只能 Swift；CF/libsystem/objc/loader 用 Rust | 运行时 + 全部 `android.*` 可以统一 Rust；Kotlin 只是可选的实现语言 |

因此对齐 darwulator 的“Rust 主体”目标，**Android 可以比 darwulator 做得更彻底**：
连 API 层也可以全 Rust（不需要 Swift 那种 `@objc` 门面）。

### 3.3 分阶段执行（S5）

| 步骤 | 内容 | 产出/验收 |
|---|---|---|
| **S5.0 边界审计** | 生成“Rust 已实现 android 类 vs Kotlin 实现 android 类 vs 调用归属”清单；用 `android_contract.json.gz` 标注每个类的实现位置；`external fun` 69 个列成表 | `tools/abi/arch_audit.py` 报告：哪些类在 Rust、哪些在 Kotlin、哪些在 stub |
| **S5.1 Rust 签名表生成器** | 从 `android_contract.json.gz`（以及 android.jar 的完整签名）生成 Rust 类注册表：class/extends/implements/field/method descriptor + 默认 native（等价 `gen_*.kt` 的 Rust 版）；写进 `crates/andrulator/src/android_gen/`（按包分文件，避免单文件爆炸） | `gen_android_rs.py` → `crates/.../android_gen/*.rs`，能被 VM 直接注册；boot.dex 不再必需 |
| **S5.2 行为迁移（按模块）** | 先迁 `android.os.*`/`android.util.*`/`android.content.*` 的纯逻辑（Context/SharedPreferences/Bundle/Intent），再迁 `view.*`（View/ViewGroup/measure/layout/touch）、`graphics.*`/`text.*`、`widget.*`、`app.*`（Activity 生命周期）、`resources.*`。每迁一个模块：把 Kotlin 实现翻译成 Rust（VM native 注册），删掉对应 Kotlin 文件，跑真实 APK 回归 | 每模块迁完：`gap_scan.py check` 无新缺口；F-Droid/Fossify Clock/Compose 5 应用 `fb_hash`/TEXT 不回归 |
| **S5.3 移除 boot DEX 层** | `apkrun`/`server` 默认不再加载 `boot.dex`（保留开关 `ANDR_USE_BOOT_DEX=1` 做对照）；`build_dex.sh` 只用于测试用 Kotlin 样例 APK（不再生产框架） | 启动只读 `boot.dex` 不存在也能跑全部 host 回归与真实 APK |
| **S5.4 easyos 发行版形态** | 一个 `andrulator` 二进制 + 显示/输入/fs 服务；`server` crate 去掉 Kotlin DEX 产物，只依赖 `andrulator`+`apk`+`easyrt`；镜像里无 kotlinc/d8/boot.dex | easyos QEMU 上 `phase0`/`phase1`/真实 APK 全跑通；产物体积/组件清单 |
| **S5.5 文档与门禁** | 新增 `android_gen` 生成器门禁（契约变→重生成）、`arch_audit` 报告（禁止 Kotlin 回流 / 禁止新增 boot DEX 依赖） | S5 完成定义：仓库无 `tests/phase0/framework/*.kt`（或仅测试用）、`cargo build` 即产品 |

### 3.4 哪些**不**迁到 Rust（与 darwulator 的 vendor 原则一致）

- **第三方 pure-DEX 库**：kotlin-stdlib / kotlinx.* / androidx / Compose / Room /
  OkHttp ... 保持原样 DEX vendor，由我们的 VM + Rust `java.*`/`android.*` 支撑
  （对应 darwulator vendor swift-foundation / Swift stdlib）。
- **预编译 C/C++ 基础设施**：SQLite、HarfBuzz、ICU、FreeType、libpng/jpeg/webp、
  Skia（按需）、Vulkan/Mesa —— 薄 Rust FFI，不重写（D3）。
- **应用自带 `.so`**：P2 的 ELF/JNI/bionic 兼容层，仅当要支持 Flutter/RN/游戏时
  才做；P3/暂缓（WebView）。

### 3.5 风险与取舍

- **Rust 签名表可读性**：手写 1000+ 方法注册在 Rust 里很啰嗦 → 必须由
  `gen_android_rs.py` 从契约生成，手写只保留行为函数（与现在 `gen_*.kt` 同理）。
- **改签名的成本**：Rust 生成表是“单一真相”，改签名只需改生成输入 + 重生成，
  且 `gap_scan.py` 的静态门禁（`boot_surface` 等价物 → 改为 Rust 类表快照）
  能防回归。
- **迁移期双轨**：S5.2 期间 Kotlin 与 Rust 实现共存，需用 `ANDROID_IMPL=rust|kotlin`
  切换并逐模块对比 `fb_hash`/TEXT/日志，迁移完才删旧文件。
- **行为风险**：Kotlin 框架里 12k 行的 View/TextView/measure/layout/资源逻辑翻译
  到 Rust 是大工程（约 60–80 个模块），需要按真实 APK 驱动逐步迁移，不可一次
  重写；建议先做 S5.0/S5.1/S5.3（基础设施），行为迁移按模块排期。

## 4. 一句话结论

- darwulator 的“用 Rust 重写”的是 **CoreFoundation + loader/dyld/objc/libsystem
  + 窗口服务 + easyos 后端**（不暴露语言 ABI 的系统层）；**Foundation/SwiftUI 等
  必须保持 Swift**，因为它要与 Apple 的 Swift ABI 二进制兼容，且它 vendor 了
  上游纯 Swift 的 swift-foundation。
- andrulator 现有的 Rust 系统层（VM + `java.*` + host + easyos 后端，~27k 行）
  已经对齐；**未对齐的是 `android.*` 框架层仍用 Kotlin 写并编成 boot DEX（12k 行 /
  501 类）**。
- 由于 Android DEX 只按“类名+签名”查找、没有 Swift 级 ABI 约束，**Android 可以
  做得比 darwulator 更彻底：把 `android.*` 也并入 Rust 内置类（签名由 SDK 契约
  生成、行为手写迁移），最终产品 = 单个 Rust 二进制 + 第三方 pure-DEX + 薄 C FFI**
  —— 这就是 `docs/ANDROID_ABI_ALIGNMENT_PLAN.md` 的 **S5（Rust 主体化）** 里程碑。
