# 语言分层与中间层削减（对齐 darwulator 的 Rust + 语言原生框架双语言原则）

> 回答一个问题：darwulator 的计划里把 CoreFoundation/运行时/libsystem 用 Rust
> 写、把 Foundation/SwiftUI 等写成 Swift（并 vendor swift-foundation），andrulator
> 有没有对齐？我们的最终目的是在 easyos 上做一个 **Android 兼容发行版**，能削掉
> AOSP 几百万行中间层。
>
> **关键修正（用户确认）**：不是要把 `android.*` 框架层（View/TextView/measure/
> layout/资源等）迁移成 Rust。正如 darwulator 中 SwiftUI 完全是 Swift 自己实现的，
> 我们的 `android.*` 框架层用 Kotlin 自己实现是**正确且长期保留**的分层——语言按
> “角色/是否需要框架语言表达力”划分，不是“全用 Rust”。

## 0. 先校正一个事实：darwulator 是 Rust + Swift 双语言

看 `easy-os-darwulator/docs/PLAN.md` / `FINDINGS.md` / `DEVELOPER_GUIDE.md`
（`dev/phase0`，2026-12-25 拉取）：

| darwulator 层 | 语言 | 真实行数 | 为什么是这个语言 |
|---|---|---|---|
| `crates/loader` / `dyld` | Rust | 1,246 | Mach-O/动态链接是系统层，无框架语言约束 |
| `crates/libsystem` | Rust | 6,512 | Darwin libc ABI = C ABI，Rust `export` 即可 |
| `crates/objc` | Rust | 3,478 | objc4 C ABI 运行时（msgSend/类元数据/ARC） |
| `crates/corefoundation` | **Rust** | 2,593 | CoreFoundation 是纯 C API；`CFString/CFArray/CFDictionary/CFURL/CFPropertyList/CFRunLoop/CFNotificationCenter` 全部 Rust 实现，导出 C ABI |
| `crates/darwinserver` | Rust | 802 | easyos 后端（seL4 VMM/FsSession/syscall 派发） |
| `swift/SwiftUI` + `AppKit` + `Combine` + `CoreGraphics` + `Metal` + ... | **Swift** | 58,503 | **SwiftUI/AppKit 完全是 Swift 自己实现的**：框架层需要 Swift 的类型系统/协议/泛型/属性包装器表达力，并与 Apple SDK 客户端对齐 |
| `swift/Foundation` | **Swift** | 27,125 | `@objc` 类 + 与 Apple `Foundation.swiftmodule` 对齐；vendor 上游 `swift-foundation`（FoundationEssentials，129k 行纯 Swift，Apache-2.0） |

结论：darwulator 的分层原则是——

> **系统/运行时层（loader/dyld/libc/objc runtime/CoreFoundation/窗口服务/easyos
> 后端）全部 Rust；框架 API 层（Foundation/SwiftUI/AppKit/...）用宿主应用语言
> 对应的框架语言（Swift）自己实现，不强行用 Rust 重写。**

“削掉 AOSP 几百万行”指的是去掉 AOSP 的**运行时与系统层**，不是把框架 API 层也
塞进 Rust。

## 1. Android 侧的对齐情况（现状盘点）

我们的分层（`docs/ARCH.md`、`docs/DECISIONS.md`）：

```
APK (DEX + manifest + resources + assets)
      │
┌─────▼──────────────────────────────────────────────┐
│ Rust: VM / dex / GC / 解释器 / 异常 / 线程           │  ~23k 行 Rust
│   java.* 内置类（359 个 descriptor，Rust 实现）      │
│   android.* 原生薄层（31 个：Build/SystemProperties/ │
│     Log/DisplayInfo/GcStats/VmStats/...）            │
├─────┬──────────────────────────────────────────────┤
│ Kotlin: 自写 android.* 框架 boot.dex（501 类）        │  ~12.2k 行 Kotlin
│   手写 247 类 8.8k 行 + gen_*.kt 252 类 3.4k 行      │
│   53 个 external fun 跨到 Rust native hook           │
├─────┬──────────────────────────────────────────────┤
│ Rust: 宿主服务/资源/host（apkrun/server/apk + Host）  │  ~7k 行 Rust
│   Host/FsHost/SqliteHost/NetHost/ResData/布局/资源    │
├─────┬──────────────────────────────────────────────┤
│ easyos (easyrt) 后端                                 │  (server crate)
└─────────────────────────────────────────────────────┘
```

**对齐了吗？已经对齐，且边界正好对应 darwulator：**

1. **系统/运行时层全 Rust（已对齐）**：
   - DEX 解析、VM、GC、解释器/异常/线程、`java.*` 359 类（Rust 实现，对应
     darwulator 的 libsystem/objc/CoreFoundation）、资源解析、SQLite/文件/网络
     host、`android.*` 原生薄层、easyos 后端（`server` crate，对应 darwinserver）。
   - 不引入 AOSP 运行时/系统二进制（无 libart / bionic / linker64 /
     system_server / SurfaceFlinger / framework.jar / boot.art），无 Linux guest、
     无 linuxserver——**AOSP 几百万行的运行时与系统层已经削掉了**。
   - 第三方复用边界（D3）与 darwulator 一致：pure-language DEX（kotlin-stdlib、
     kotlinx、androidx/Compose）vendor；C/C++ 基础设施走预编译薄 FFI（SQLite、
     HarfBuzz/ICU/FreeType/libpng/jpeg/webp）。
2. **框架 API 层用 Kotlin 自己实现（正确分层，不迁 Rust）**：
   - `android.*` 501 类写在 Kotlin（8.8k 行手写 + 3.4k 行生成 stub），编译成我们
     自己的 `boot.dex`。这**等价于 darwulator 的 SwiftUI/AppKit 用 Swift 自己
     实现**：框架层用能自然表达继承/接口/泛型/属性/闭包的语言写，而不是用 Rust
     手工注册成千上万个 `(class, name, proto, fn)`。
   - Kotlin 框架 ↔ Rust 系统层的 53 个 `external fun` 就是框架层调用系统层的
     窄接口（等价于 darwulator Swift 框架调 Rust CoreFoundation 的桥）。
   - 少量 `android.*` 纯系统薄层（`Log`/`Build`/`SystemProperties`/`DisplayInfo`）
     直接由 Rust native 实现，等价于 CoreFoundation 的 Rust 层。

**结论：andrulator 的语言边界与 darwulator 一致——Rust 负责运行时/系统/宿主/
后端，Kotlin 负责 `android.*` 框架 API 行为。不需要把 View/TextView/measure/
layout/资源迁成 Rust。**

## 2. “削掉 AOSP 几百万行”具体削掉了什么

`docs/ARCH.md`/`DECISIONS.md` 已明确不包含：ART（~1M+ 行 C++：解释器/JIT/AOT/
GC/类加载/调试）、bionic + linker64（libc/libm/libdl/动态链接器）、
`framework.jar`/`boot.art`（AOSP Java framework 数百万行）、`system_server`
（AMS/PMS/WMS/...）、`SurfaceFlinger`/hwui、HAL/厂商服务、Binder 内核驱动、
Linux guest + linuxserver、OpenJDK/libcore。

我们剩下的只有 3 个自有组件（与 darwulator 一一对应）：
1. **Rust 运行时与系统层**（VM + java.* + host services + easyos 后端）——
   对应 darwulator 的 loader/dyld/libsystem/objc/CoreFoundation/darwinserver；
2. **Kotlin Android 框架层**（`android.*`）——对应 darwulator 的
   Foundation/AppKit/SwiftUI（Swift 实现，不是 Rust）；
3. **第三方 pure-DEX 库**（kotlin-stdlib/kotlinx/androidx/Compose vendor）——
   对应 darwulator vendor 的 swift-foundation 与 Swift stdlib。

## 3. 目标形态与工作重点

```
APK (classes*.dex + manifest + resources + assets)
   │
┌──▼─────────────────────────────────────────────────────────┐
│ andrulator 运行时（Rust，单个 easyos 服务）                  │
│  • dex 解析 / VM / 解释器 / GC / 线程 / 异常                │
│  • java.* 内置类（Rust）                                    │
│  • 资源/AXML/arsc、图形、文本、字体、SQLite、网络             │
│  • Host trait：Linux apkrun 后端 / easyos easyrt 后端       │
├───────────────────────────────────────────────────────────┤
│ Android 框架（Kotlin → 自产 boot.dex，可随 SDK 契约补齐）     │
│  • android.* 行为实现（View/TextView/measure/layout/资源…）  │
│  • 签名缺口由生成器按 SDK 契约自动补                          │
│  • 窄 external fun 桥接 Rust 系统能力                        │
└──┬─────────────────────────────────────────────────────────┘
   │ 预编译 C/C++ 薄 FFI：SQLite / HarfBuzz / ICU / FreeType / png/jpeg/webp
   │ 第三方 pure-DEX：kotlin-stdlib / kotlinx / androidx / Compose（运行时加载）
   ▼
easyos（easyrt）
```

“Rust 主体” = 运行时/系统层是 1 个 Rust 可执行文件（Linux 上 `apkrun`，easyos
上 `andrulator` 服务）+ 可选第三方 C 库；框架行为在 Kotlin boot DEX（类同
darwulator 的 Swift dylib）。**没有 AOSP 运行时/系统组件**。

### 3.1 什么时候可以顺手用 Rust 写 `android.*`？

只有当某个 API 是**纯系统薄层**（无框架对象模型、直接映射宿主能力）时才放 Rust
（如 `Build`/`SystemProperties`/`Log`/`DisplayInfo`/`GcStats`，现在 31 个类）。
有状态、有继承体系、有 UI/布局/文本行为的类继续留在 Kotlin。

### 3.2 真正的兼容工作重点（不迁行为语言）

1. **S1 静态签名补齐**：按 `android_contract.json.gz` 把缺失的 `android.*` 类/
   方法/字段用 `gen_abi_*.kt` 自动补齐（358 类/2724 方法/213 字段 → 0）；
2. **S2 运行期缺口补真实行为**：160 个落到 `generic_android_stub` 的方法按真实
   语义实现（View/Outline/SparseIntArray/...），运行时缺口 → 0；
3. **S4 语料扩容 + 门禁**：更多无 `.so` 的 FOSS Compose/Views 应用纳入
   `symbol_baseline` 与 `fb_hash`/TEXT 回归；
4. **S5 精简为“边界守卫 + 系统层 Rust 化”**：不迁 Kotlin 框架行为；只保证新
   系统能力用 Rust 写、Kotlin 框架保持为唯一 API 层、无 AOSP 二进制回流。

### 3.3 S5 里程碑（修正版）

| 步骤 | 内容 | 产出/验收 |
|---|---|---|
| **S5.0 边界审计**（已完成） | `tools/abi/arch_audit.py`：Rust 30 个 android 类/90 注册 vs Kotlin 249 手写 + 252 生成类型，53 个 external 桥 | 报告可复现 |
| **S5.1 边界门禁** | 校验语言边界：系统/运行时/宿主/后端改动在 Rust；`android.*` 行为在 Kotlin；`external fun` 只做窄桥；不引入 AOSP 二进制/新 C/C++/Java 源 | `check_boundary` 进 `check_symbols.sh` |
| **S5.2 系统层 Rust 化（按需）** | 新系统能力一律 Rust；`android.*` 纯薄层逐步收进 Rust native（如 Build/Log/DisplayInfo）；**框架行为不迁** | 门禁通过 + 真实 APK 回归 |
| **S5.3 easyos 发行版形态** | 一个 Rust `andrulator` 二进制 + 自产 Kotlin `boot.dex` + 显示/输入/fs 服务；镜像无 kotlinc/d8（构建产物预编译） | easyos QEMU 回归 |

### 3.4 不迁移到 Rust 的部分（明确）

- **Kotlin `android.*` 框架行为**：View/ViewGroup/TextView/measure/layout/
  graphics/text/widget/Activity/Resources 等全部留在 Kotlin——与 darwulator 的
  SwiftUI/AppKit 用 Swift 对应。
- **第三方 pure-DEX 库**：kotlin-stdlib / kotlinx.* / androidx / Compose / Room /
  OkHttp ... 原样 DEX vendor（对应 swift-foundation）。
- **预编译 C/C++ 基础设施**：SQLite、HarfBuzz、ICU、FreeType、libpng/jpeg/webp、
  Skia（按需）——薄 Rust FFI，不重写（D3）。
- **应用自带 `.so`**：P2 的 ELF/JNI/bionic 兼容层，仅当支持 Flutter/RN/游戏时做。

## 4. 一句话结论

- darwulator 是 **Rust 系统层 + Swift 框架层（SwiftUI/AppKit/Foundation 全是
  Swift 自己实现，并 vendor swift-foundation）** 的双语言分层。
- andrulator 已经对齐：**Rust 负责 VM/java.*/资源/宿主/easyos 后端（~23k 行），
  Kotlin 负责 `android.*` 框架行为（~12k 行，自产 boot.dex）**，并通过窄
  `external fun` 桥调用 Rust 系统能力。
- AOSP 的运行时与系统层（ART/bionic/linker/framework.jar/system_server/
  SurfaceFlinger）已被 Rust 自研层替代——这就是“削掉几百万行中间层”。
- **不需要**把 View/TextView/measure/layout/资源迁成 Rust；当前核心目标是兼容性：
  S1 补齐静态签名缺口、S2 把运行期缺口补成真实行为、S4 扩语料做回归。
