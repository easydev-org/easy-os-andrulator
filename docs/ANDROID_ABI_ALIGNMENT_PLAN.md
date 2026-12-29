# Android ABI 符号对齐计划（借鉴 darwulator P25+ 的 L2 路线）

> 参照 `easy-os-darwulator/docs/PLAN.md` 的 **P25+「真正的 Apple ABI 对齐（L2）」**
> 与 `docs/ABI_NOTES.md`、`docs/DEVELOPER_GUIDE.md` 的工具体系。darwulator 用
> Apple SDK 的 `.swiftinterface` / `apple_surface.json.gz` 做契约，用
> `swift-symbolgraph-extract` 导出"我们自己声明了什么"，再自动 diff、门禁、生成。
> 这里把这套方法搬到 Android：契约源是 SDK 的 `data/api-versions.xml` +
> `android.jar`（API 35），"我们的声明"是 `tests/phase0/out/boot.dex`，
> "客户端"是真实 APK 的 DEX 引用与运行期 stub 调用。

## 0. 现状基线（2026-12-25，已实测，可复现）

工具：`tools/abi/android_contract.py`（契约）、`tools/abi/gap_scan.py`（静态/运行期
缺口 + baseline + 门禁），数据在 `tests/abi/android_contract.json.gz`、
`tests/abi/symbol_baseline.json.gz`。

| 指标 | 数值 |
|---|---|
| Android SDK 35 公共 API 契约 | **6480 类 / 48666 方法 / 31098 字段** |
| 我们的 boot 框架 DEX（`tests/phase0/out/boot.dex`，手写 + `gen_*.kt`） | 773 类 / 6801 方法 / 1518 字段 |
| 基线 11 个真实 FOSS APK 引用的框架符号 | 14662 类 / 87515 方法 / 44438 字段 |
| 其中 `android/*` 类引用 | 872（861 在 SDK 契约内，11 是非 SDK 的 `android.support.*`/`EchConfig` 等） |
| 静态缺口：APK 引用但 boot 未定义的 `android/*` | **358 类 / 2724 方法 / 213 字段** |
| 运行期缺口（实际走到 `generic_android_stub` 的） | **160 个方法键 / 35 个类** |
| 覆盖 FLAG：真实 APK 里 `invoke-*`/字段访问落到 boot 外的比例 | 见 §2 表 |

可复现命令：

```bash
# 1. 重新生成契约（SDK api-versions.xml -> tests/abi/android_contract.json.gz）
python3 tools/abi/android_contract.py
# 2. 静态缺口报告（按引用 apk 数排名）
python3 tools/abi/gap_scan.py report /tmp/realapps/*.apk
# 3. 运行期缺口 dump（apkrun 侧新增 ANDR_STUB_DUMP）
ANDR_STUB_DUMP=/tmp/gap.ndjson ANDR_EXTRA_DEX=... target/release/apkrun boot.dex app.apk
python3 tools/abi/gap_scan.py gaps /tmp/gap.ndjson
# 4. 回归门禁：相对 baseline 不允许出现新的缺口键
python3 tools/abi/gap_scan.py check --dump /tmp/gap.ndjson
# 5. 重建 baseline（11 个真实 APK）
python3 tools/abi/gap_scan.py baseline /tmp/realapps/*.apk
```

darwulator 的 L2 指标（"Apple-SDK 客户端 undefined symbol 解析率 14/15、37/42、
10/10"）对应到 Android 上就是下面两条**可量化**指标，所有后续工作按它们打分：

1. **静态解析率**：`Σ(apk 引用的 android/* 符号 − boot 缺失) / Σ(apk 引用的 android/* 符号)`；
2. **运行期缺口数**：`gap_scan.py check` 统计的 new/fixed 键数量（目前 160/35，
   目标逐批降到 0，只允许减少不允许增加）。

---

## 1. darwulator 的做法（摘录要点，用于对照）

| 机制 | darwulator 文件 | 作用 |
|---|---|---|
| SDK 契约解析 | `tests/abi/apple_facade.py` → `apple_facade.json`、`tests/oracle/apple_surface.json.gz`（34,188 符号） | 把 Apple SDK 变成机器可读契约 |
| 我们的符号图 | `tests/abi/gen_symbolgraphs.sh`（`swift-symbolgraph-extract` 每个模块） | 导出"我们声明了什么" |
| 双向 diff + 漂移基线 | `tests/oracle/conformance.py` + `conformance_baseline.json` | coverage / drifts（规范化后比签名签名），漂移只能减少 |
| 符号面回归门禁 | `tests/abi/check_abi.py` + `baseline.json` | 删除/修改已声明符号 = fail；防 Swift 类 vtable/字段布局破坏 |
| Apple-ABI 客户端真实门禁 | `tests/abi/apple_symbol_gate.py` + `tests/abi/apple_clients/*.swift` | 编译 Apple-SDK 客户端，用 `llvm-nm -u` 收集 undefined，检查我们 dylib 是否导出 |
| 符号泄漏门禁 | `tests/oracle/symleak.py` | 导出只能是 Apple 符号或 `_dw*` 私有桥 |
| 布局黄金校验 | `tests/abi/apple_layout_gate.py`（真 macOS 14 VM） | `@frozen` MemoryLayout 对齐 |
| 批量补齐 | `swift/SwiftUI/SwiftUIMembers*P27.swift` 等（生成脚本 p273_*） | 按缺口自动生成几百个成员声明（扩展块，保持 vtable 稳定） |

**关键经验**：
- 契约/符号图/客户端都是自动比对，人只处理"缺口清单里排前面的实义项"。
- 已有类**只加 `extension`**（不往类体加存储属性/非 final 方法），旧二进制不破。
- 新 API 用**批量生成**补，然后加真实行为测试（不是只有声明）。
- 符号面基线（`baseline.json`）防止新增符号改动已存在的签名。

---

## 2. Android 侧的现状对应（差距与机会）

与 darwulator 相比，andrulator 现状的**根本差异**：

1. **没有"契约"**：没有 Android SDK 公共 API 清单；缺口靠跑 APK 时看
   `vm error: ... not found` 一个个补。→ 现在 `android_contract.json.gz` 补上了。
2. **没有"符号图"**：我们声明了什么 = `boot.dex`；现在 `gap_scan.py` 用纯 Python
   DEX 解析（type/proto/field/method tables + class_defs）自动提取。
3. **没有"真实客户端"门禁**：虽然每次跑 APK 都会出 `ANDR_STUB_REPORT`，但它是
   30 行截断的打印，无法回归比对；现在加了机器可读 `ANDR_STUB_DUMP`（NDJSON）
   和 `symbol_baseline.json.gz`；`gap_scan.py check` 在出现新缺口键时失败。
4. **`generic_android_stub` 的"运行时兜底"要收紧**：它现在对未知接口/抽象返回
   null、对具体类造空对象（`Stub.make`），导致类型擦除后 `check-cast` 报
   `ClassCastException`（实例：`LE1/b → Ly1/e`）。darwulator 的哲学是**声明先补齐、
   行为再实现**，而不是运行时瞎造。→ 把契约缺口清零是根治。

---

## 3. 详细计划（里程碑与执行顺序）

命名沿用 `docs/MODERN_ANDROID_PLAN.md` 的 M 系列，新增 S 系列（symbol alignment）。

### S0 — 工具体系与基线（已完成，2026-12-25）

- [x] `tools/abi/android_contract.py`：从 `/opt/android-tools/platform.zip` 的
      `android-35/data/api-versions.xml` 生成 `tests/abi/android_contract.json.gz`
      （6480 类 / 48666 方法 / 31098 字段，含 since/deprecated/removed、extends、implements）。
- [x] `tools/abi/gap_scan.py`：
  - 纯 Python DEX 解析（types/protos/fields/methods/class_defs）扫描 APK 框架引用；
  - `report`：静态缺口按"引用该符号的 APK 数"排名 + 运行期缺口（带 SDK 契约标注）；
  - `baseline`：写 `tests/abi/symbol_baseline.json.gz`（静态摘要 + 运行期 160 方法/35 类 键集）；
  - `check`：**门禁** —— 相对 baseline 出现新的运行期缺口键 = FAIL；boot 定义数变少 = FAIL；
  - `gaps`：汇总 NDJSON dump。
- [x] Rust 侧 `Vm::stub_dump_json()` + `apkrun` 的 `ANDR_STUB_DUMP=<path>` 输出 NDJSON
      （class / method / staticField，带调用计数）。
- [x] 基线：11 个真实 FOSS APK（F-Droid/Fossify Clock + 9 个 Compose/Views 应用）。

**验收**：`gap_scan.py check --dump` → `ANDROID_SYMBOL_GATE_PASS`（已通过：21/160
方法、5/35 类，无新增）。

### S1 — 把静态缺口清零（P0：与 darwulator「SwiftUI 覆盖率 100%」对应）

依据 §0 排名，按"被多少 APK 引用"从高到低。目标：**358 类 / 2724 方法 / 213 字段 → 0**，静态解析率 100%（`android/*` 且在 SDK 契约内的）。

1. **S1.0 补齐签名与 DEX 解析的准确性**（半天）：
   - `gap_scan.py` 对 Java 继承链做解析（`ViewGroup` 继承 `View` 的方法不再报
     "missing" —— 已有 `contract_has_method`，需在 `summarize_static` 里对
     boot 的方法也沿 `extends` 链查）；让缺口数真实反映缺失。
2. **S1.1 高频"被 10+ APK 引用"的 25 个类**（1–2 天）：
   `Settings$Global`、`InputEvent`、`AssetFileDescriptor`、`LineHeightSpan`、
   `Typeface$CustomFallbackBuilder`、`KeyEvent$Callback`、`BaseBundle`、
   `PackageManager$NameNotFoundException`、`PackageInfoFlags`、
   `ViewTreeObserver$OnDrawListener`、`UpdateAppearance`、`ActionMode$Callback`、
   `TtsSpan$Builder`、`LeadingMarginSpan$Standard`、`ErrnoException`、
   `OnBackAnimationCallback`、`View$OnUnhandledKeyEventListener`、
   `Resources$NotFoundException`、`ActivityNotFoundException`、`RemoteException`、
   `Notification$BubbleMetadata`、`TextWatcher`、`KeyListener`、`SpanWatcher`、`Toast`。
   - 这些大多是**接口/标记接口/异常类**，按 SDK 签名补 Kotlin 声明（`interface` /
     `open class E : Exception`），不是空壳对象。
3. **S1.2 最高频缺失方法（10–11 APK 引用）**（2–3 天）：
   `View.setClipToOutline/getClipToOutline/getDrawingTime/getDisplay/
   setScreenReaderFocusable/setForceDarkAllowed/offsetTopAndBottom/offsetLeftAndRight/
   setStateDescription/getStateDescription/setBackground/setAccessibilityDelegate/
   removeCallbacks/cancelPendingInputEvents/getParentForAccessibility/
   getContentDescription/getAttributeSourceResourceMap`，
   `Outline.setEmpty/setConvexPath/canClip`，`SparseIntArray.append`，
   `Canvas.isOpaque`，`ViewGroup.addView(View,LayoutParams)/dispatchKeyEvent/
   setClipChildren/shouldDelayChildPressedState`，
   `Context.getFilesDir/getCodeCacheDir`，`Configuration.setTo`，
   `WindowInsets$Type.systemOverlays`，`Window.getInsetsController/
   setNavigationBarContrastEnforced/setStatusBarContrastEnforced/getAttributes`，
   `Paint.setXfermode/setPathEffect/setLocalMatrix`，`Rect.setEmpty`，
   `Activity.onPanelClosed/onPreparePanel/onMenuItemSelected/onTrimMemory/
   onMultiWindowModeChanged/onPictureInPictureModeChanged/getLastNonConfigurationInstance/
   getDisplay`，`ValueAnimator.getDurationScale/areAnimatorsEnabled`，
   `Bundle.putSerializable/putParcelableArray/getIntegerArrayList`，
   `Environment.isExternalStorageManager` 等。
   - 每个方法要有**正确返回类型与合理行为**（不是一律默认值）：多数是字段/状态
     getter/setter（`clipToOutline`/`drawingTime`/`screenReaderFocusable`/
     `forceDarkAllowed` 等），少数是接口回调。
4. **S1.3 字段**（1 天）：`ApplicationInfo.sourceDir/flags`、`PackageInfo.lastUpdateTime/
   signatures`、`Configuration.locale/fontScale`、`WindowManager$LayoutParams.token/width/
   height/x/y`、`Intent.CREATOR`、`TextUtils.CHAR_SEQUENCE_CREATOR`、
   `TextPaint.baselineShift`、`Notification.*` 可变字段、`MarginLayoutParams.width/height`
   （继承自 `ViewGroup.LayoutParams`，需 DEX 解析继承字段）。
   - DEX 静态编码值（`class_def.static_values`）已支持，R 常量可用。
5. **S1.4 自动生成器 `tools/abi/gen_missing.py`**（1 天）：
   输入 `gap_scan.py` 的 missing 清单 + `android_contract.json.gz` 的
   `extends`/`implements`/方法签名，输出 `tests/phase0/framework/gen/gen_abi_*.kt`
   （每 60 类一个文件），规则仿 `p7/gen4.py`：
   - 接口 → `interface`；异常 → `open class X : Y`；枚举 → `enum class`；
   - 方法按签名给默认返回（`Unit`/`0`/`false`/`""`/`null`/`Stub.make`），
     但把"已知需真实行为"的类列进 `tools/abi/real_behaviors.txt` 手工覆盖；
   - 只补 `boot` 没有的签名，**不改已有签名**（防止破坏基线）。
   - 生成后重新跑 `gap_scan.py baseline`，静态缺口应接近 0。
6. **S1.5 新增框架 API 的 ABI 冻结门禁**：
   - 扩展 `gap_scan.py check --static`：boot.dex 丢失任何已存在的类/方法/字段签名 → FAIL
     （对应 darwulator `check_abi.py` / `baseline.json`）；
   - 加 `tests/abi/check_symbols.sh` 一键运行契约 + baseline 门禁。

**验收**：`gap_scan.py report` 静态 missing（SDK 契约内）= 0 类 / 0 方法 / 0 字段；
`check` PASS；11 个真实 APK 仍渲染（fb_hash/文本不回归）。

### S2 — 运行期缺口清零（P0 行为对齐）

现在 160 个运行期缺口方法（其中约 90% 是 SDK 合法 API，少数是 `kotlinx.coroutines`
内部/反射 `ReflectionFactoryImpl` 等非 SDK 项）：

1. **S2.1 逐项补真实行为**（2–3 周，按 `runtime_gaps` 排名）：
   - 第 1 批（调用 262+96+74+67+59+49 次，6 个方法）：
     `View.getClipToOutline/setClipToOutline`（字段 + `setClipToOutline` 触发
     `Outline`）、`View.getDrawingTime`（返回 `Choreographer` 帧时间）、
     `Outline.setEmpty`（清空 `rect`/`radius`/`alpha`/`convexPath`）、
     `View.setScreenReaderFocusable`、`SparseIntArray.append`。
   - 第 2 批（20–50 次）：`DrawableWrapper.*`（真实代理 drawable）、
     `ViewGroup.isInEditMode`、`View.isScreenReaderFocusable`、`LinearLayout.
     setBaselineAligned`、`ViewGroup.cancelPendingInputEvents`、
     `WindowInsets$Type.systemOverlays`、`Paint.setXfermode`、
     `Rect.setEmpty`、`Settings$Global.getUriFor/getFloat`、`ContentResolver.
     registerContentObserver`、`Configuration.setTo`、`ViewTreeObserver.
     addOnDrawListener`、`ValueAnimator.areAnimatorsEnabled/getDurationScale` 等。
   - 第 3 批（<10 次）：剩下的 `saveAttributeDataForStyleable`、`getContentCaptureSession`、
     `setViewTranslationCallback`、`WindowInsetsController` 等。
2. **S2.2 非 SDK 缺口**：`Lkotlinx/coroutines/DefaultExecutor.dequeue`、
   `ReflectionFactoryImpl` 等，确认 Word 是 APK 自身类被误判为 framework
   （`is_stub_api_class` 的 `Lkotlin/` 前缀）→ 修正 `is_stub_api_class` 不应把
   `Lkotlin/`、`Lkotlinx/` 当 android 框架类；或者确认由 `extra dex` 提供。
3. **S2.3 把"缺口条目变成行为测试"**：每补一批，在 `tests/phase0` 或新建
   `tests/abi/` 里加一处 host 回归；并在 `tests/realapp` 的 corpus 跑一遍确认
   `gap_scan.py check` 里"fixed"计数增长、`fb_hash` 不回归。
4. **S2.4 收紧 `generic_android_stub`**（对应 darwulator 的"不造假对象"）：
   - 左移：缺口应在 S1 之前暴露（静态扫描 stage），而不是运行期；
   - `Stub.make` 只允许在**构造合法对象**时使用；未知接口/抽象类方法
     `check-cast` 失败应成为 **静态缺口告警**（生成器里补上）。

**验收**：`python3 tools/abi/gap_scan.py check --corpus /tmp/realapps` → 运行期
new=0、baseline 覆盖 160 个键全部变成 fixed 后重新生成 baseline（方法 0/类 0）；
11 个 APK 渲染不回归；F-Droid/Fossify Clock 基线不变。

### S3 — 客户端/契约一致性深层对齐（对应 darwulator P28 全量 L3）

1. **S3.1 布局/静态常量黄金校验**（对应 `apple_layout_gate.py`）：
   - 用 Waydroid/Android 13 真机（已有 oracle 流程）跑静态字段/常量 probe：
     `Build.VERSION.SDK_INT`、`Intent.*`、`View.*`、`Gravity.*`、`R$id` 等数值；
   - 记录 `tests/abi/android_layouts.json` 并做 gate；已有真机截图 oracle
     （`docs/evidence-waydroid-*.png`）继续作为渲染金标准。
2. **S3.2 真实客户端门禁**（对应 `apple_symbol_gate.py`）：
   - 把 corpus 中 APK 的 DEX 引用作为"客户端"（已有 `gap_scan.py scan`）；
   - 加 `--contract` 变体：每个 APK 引用的 SDK 合法符号必须能在 boot.dex 解析
     （静态 100%）+ 运行期缺口 = 0；这是 Android 版的"undefined symbol 解析率"。
3. **S3.3 `@frozen` 对应物**（对应 Apple 布局门禁）：
   - Android 侧是 Bundle/Parcel/Parquet 的协议布局与 `R` 常量表；
   - 重点校验 `Parcel` 读写顺序、`Binder` 事务、`SharedPreferences` 文件格式。
4. **S3.4 符号泄漏/命名单一**：boot.dex 里私有 helper 不要与 SDK 同名（避免
   同名不同签名混淆）；`check_abi` 报告"boot 里同名但签名不匹配"的类。

### S4 — 语料扩容与持续门禁

- 把 `/tmp/corpus` 里 40 个无 `.so` 的现代 FOSS APK（含 Compose/Views）全部加入
  `tests/realapp` corpus，`symbol_baseline` 覆盖全部（不只 11 个）。
- 每次新增框架 API 后：`android_contract.py`（契约变）+ `gap_scan.py baseline`
  （重新绝对 baseline）+ `gap_scan.py check`（回归门禁）+ 真实 APK 哈希回归。

---

## 4. 与 darwulator 的差异（为什么不能照搬）

| 方面 | darwulator | andrulator |
|---|---|---|
| 二进制形态 | Mach-O + Swift 动态库，符号层面直接绑定 | DEX 解释器，方法在**类加载/调用**时按类名+签名解析 |
| 契约单位 | `.swiftinterface` 的 Swift 声明（类型系统 + 泛型） | `api-versions.xml` 只有**名字与 since**，没有类型签名；签名需从 `android.jar`（`javap`/DEX）补 |
| 对齐方式 | 符号级绑定（`objc_msgSend`、undefined symbol、vtable 布局） | 方法级解析（`invoke-*` + 类层次查找）+ 运行时语义行为（View/Looper/Canvas 等） |
| 门禁可行度 | 可编译 Apple SDK 客户端、可比对 vtable/布局 | 可用 DEX 静态引用 + 真实 APK 运行期缺口 + 渲染哈希；无法编译"客户端"代码（没有 Android 编译期契约校验的必要） |
| 现有实现基础 | Swift 源直接重新编译 | Kotlin 手写框架 + 生成 stub（`gen_*.kt`）+ Rust `java.*` 库 |

**关键差异**：Android 没有 Swift 的 vtable 二进制定 ABI 问题（DEX 是名字+签名查找），
所以 darwulator 最重的"vtable 稳定 / `@frozen` 布局"在 Android 变成：
- 签名精确（同方法名不同参数列表不能合并错）；
- 框架类必须是**正确的最终类型**（interface/abstract/concrete）—— 否则
  `instance-of`/`check-cast` 失败（已见 `ClassCastException`）；
- 返回类型必须正确，否则调用方 `check-cast` 失败（如 `getSharedPreferences`）。

---

## 5. 执行顺序与验收（可直接照此排期）

| 顺序 | 任务 | 交付物 | 验收 |
|---|---|---|---|
| 1 | S1.0 继承链解析 + `check --static` | `gap_scan.py` 更新 | 静态 missing 数准确 |
| 2 | S1.1 25 个高频类 | `gen_abi_*.kt` / 手写 Kotlin | 这 25 类静态 missing=0 |
| 3 | S1.2 高频方法 | 同上 | 25 类方法 missing 降 >50% |
| 4 | S1.3 字段 | 同上 | 字段 missing=0 |
| 5 | S1.4 `gen_missing.py` 自动生成器 | `tools/abi/gen_missing.py` | 一键补齐新 missing |
| 6 | S1.5 静态门禁 + `check_symbols.sh` | `tests/abi/check_symbols.sh` | CI 一键通过 |
| 7 | S2.1 运行期缺口 3 批 | Kotlin/Rust 实义实现 | `gap_scan.py check` new=0，fixed 递增 |
| 8 | S2.4 收紧 stub | `generic_android_stub`/`Stub.make` | 不再产生空壳接口实例 |
| 9 | S3.1–S3.2 黄金/客户端门禁 | `tests/abi/android_layouts.json` | Waydroid oracle 校验 |
| 10 | S4 语料扩容 40 APK | `tests/realapp/corpus` | 全量 baseline + 回归 |

**近期该做的第一步**：S1.0（让静态缺口按继承链计算准确）→ S1.1（25 个高频类）→
S1.4（写 `gen_missing.py` 把 358 类一次补齐）→ S1.5（静态门禁）。完成 S1 后
`gap_scan.py report` 会直接把静态缺口压到 0，随后 S2 按运行期排名逐个补真实行为。

---

## S5 — 语言边界守卫（Rust 系统层 + Kotlin 框架层，对齐 darwulator 双语言分层）

详见 [docs/RUST_FIRST_ARCH.md](RUST_FIRST_ARCH.md)。**修正**：不把 `android.*` 框架
行为迁成 Rust——darwulator 中 SwiftUI/AppKit/Foundation 也是 Swift 自己实现的
（仅 CoreFoundation/loader/dyld/libsystem/objc/CoreFoundation/darwinserver 用
Rust）。andrulator 已对齐：Rust 负责 VM/java.*/资源/宿主/easyos 后端，Kotlin
负责 `android.*` 框架行为（自产 boot.dex）。S5 的工作是：

* S5.0 边界审计（完成）：`tools/abi/arch_audit.py` — Rust 30 个 android 类/90 处
  注册；Kotlin 249 手写 + 252 生成类型；53 个 `external fun` 窄桥。
* S5.1 边界门禁：系统/运行时/宿主/后端改动必须在 Rust；`android.*` 行为留在
  Kotlin；`external fun` 只做窄桥；不引入 AOSP 二进制、新 C/C++、Java 源。
* S5.2 新系统能力一律 Rust；`android.*` 纯系统薄层（Build/Log/DisplayInfo 等，
  现 31 个）可逐步收进 Rust native；**View/TextView/measure/layout/资源等框架行为
  不迁**。
* S5.3 easyos 发行版形态：一个 Rust `andrulator` 二进制 + 预编译自产 Kotlin
  `boot.dex` + 显示/输入/fs 服务；镜像不含 kotlinc/d8。

---

## S6 — ABI 兼容完成状态（2026-12-28）

| 指标 | 结果 |
|---|---|
| SDK android.jar surface（4464 类 / 39720 方法 / 27095 字段） | **100% / 100% / 100%**，missing=0 |
| shape gate（interface/enum/abstract/super/iface） | **全 0 偏差** |
| constant gate（继承/常量/NaN/char/clinit 拆分） | **ok=16787 bad=0 missing=0** |
| 11-APK 静态缺口（缺失类/方法/字段） | **0 / 0 / 0** |
| 11-APK 运行期缺口（generic_android_stub 调用） | **0 方法 / 0 类** |
| corpus10 运行期缺口（android.* 框架符号） | **0 方法 / 0 类**（`gap_scan.py check --corpus /tmp/corpus10` → PASS） |
| corpus2/3（21 APK）、corpus4–9（57 APK）运行期缺口 | **0 方法 / 0 类**（全部 rc=0，除 corpus6 Termux 的 HiddenApiBypass 反射初始化失败） |
| 全语料静态缺口（11+10+21+57 = 99 APK，SDK 契约符号） | **0 类 / 0 方法 / 0 字段** |
| ABI 客户端门禁（android.jar 编译 → d8 → VM 实跑） | **19/19 通过**（含 4443 类/14014 常量的 surface_probe） |
| 11-APK 渲染基线 | 仅剩 3 项已接受差异（reverb/fossifyclock/urlforward） |
| corpus10 | 全部 rc=0（k9/anki/keepass/nextcloud/termux.tasker/antennapod/domi/files/newpipe/vlc/wikipedia） |
| corpus2/3/4–9 | 全部 rc=0（含 OsmAnd、VLC、Launcher、WebView/MediaPlayer 等更广真实 APK） |

工具链：
- `tools/abi/android_surface.py` → `tests/abi/android_surface.json.gz`
- `tools/abi/gen_overlay.py` → 全量 SDK 声明 overlay DEX
- `tools/abi/gap_scan.py surface` → surface/shape/constant 门禁
- `tools/abi/run_clients.sh` → 19 个行为客户端（constants/shape/reflection/inherit/
  collections/runtime_api/framework/core_api/data_structures/graphics/database/
  views/resources_app/io_zip_xml/net_crypto/surface_probe/ui/input_text/media）
- `tools/abi/check_symbols.sh [--corpus DIR]` → surface + clients + runtime gap 门禁
- `tools/abi/arch_audit.py` → Rust/Kotlin 边界审计（android.* 行为仍在 Kotlin，窄桥 external fun）

关键修复（本阶段）：
- `TimeUnit.convert` 参数顺序（修复 Room 连接池超时循环 → NewPipe）；
- `generic_android_stub` 允许被 SDK shape 标为 abstract 但带真实无参构造的手写框架类（`Uri.fromFile`）；
- ARSC compact entry key 位于 offset 0（u16）；framework-res 加载进 hosttest；
- 真实 `GZIPOutputStream`/`ZipOutputStream`/`ZipInputStream`、PNG 编码、DOM 标准接口、
  `Base64`、`DecimalFormat`/`MessageFormat`、`Uri.Builder` 编码、`Color`/`Rect`/`ContentUris`/
  `TextUtils`/`Html`、`Arrays`/`Collections`/`TreeMap`/`ArrayMap`/`LruCache`/`SparseArray`、
  `SQLiteDatabase.update/delete/executeInsert`、`Drawable` 状态与 `StateListDrawable` 等；
- 保持 APK 渲染哈希冻结：`Canvas(Bitmap)` 光栅化与 `ColorDrawable.draw` 维持 legacy 语义。


---

## S7 — 行为覆盖与场景门禁（2026-12-28）

ABI surface 完成后，补充“行为可见性”和“交互场景回归”两层门禁：

| 工具 | 作用 | 现状 |
|---|---|---|
| VM `shallow` tracking (`is_shallow_body`) | 记录调用到 android.* 仅 return-default 占位方法（overlay/空实现）的次数，写入 `ANDR_STUB_DUMP` (`kind:"shallow"`) | corpus10 有 327 个浅方法 / 207 个在 11-APK 语料 |
| `tools/abi/behavior_report.py` | 按 APK/方法输出 shallow/stub 覆盖率；支持 baseline/check 门禁 | `tests/abi/behavior_baseline.json.gz`（corpus10） |
| `ANDR_BACKS` + `ActivityThread` 生命周期日志 + `logSnapshot` | 合成返回键、记录 Activity 栈/生命周期序列/当前帧文本/SharedPreferences 快照 | 每次 run 输出 `SNAP end ...` 与 `SNAP_TEXT ...` |
| `tools/abi/scenario_scan.py` | 启动/返回/点击等场景的结构化快照 baseline/check | `tests/abi/scenarios.json` + `scenario_baseline.json.gz`，12 APK × launch/back(/click) 全部 PASS |
| ABI 客户端 | 新增 `concurrency`（20 客户端）：atomics/latch/semaphore/executor/FutureTask/ThreadLocal/并发集合 | 20/20 PASS |

本轮行为修复：
- `CountDownLatch` 真实计数与 `await` 协作 pump；`Semaphore` permits；`CyclicBarrier`、`AtomicReference`、`Atomic*Array`；`ExecutorService.shutdown/isShutdown/isTerminated` 状态
- `org.xml.sax`（ContentHandler/DefaultHandler/Attributes/XMLReader/Locator/SAXParseException）——修复 Wikipedia Activity onDestroy
- `Activity.finish` 不调用 `onSaveInstanceState`（Android 语义）——修复 Anki BACK 崩溃
- `Activity.onSaveInstanceState` 保存/恢复 View 层级状态；`android.view.AbsSavedState` + `View.onSaveInstanceState` 返回 `EMPTY_STATE`——修复 MaterialButton/CoordinatorLayout 状态保存
- `View` 变换/状态属性真实化：scale/rotation/pivot/cameraDistance、layoutDirection、importantForAccessibility、tooltipText、drawableState 计算、`saveHierarchyState/restoreHierarchyState`
- `Log.isLoggable` INFO 默认、`AccessibilityManager.isEnabled` 状态、TextView transformationMethod/textAppearance 保存、`Drawable.Callback` 方法


---

## S8 — 统一门禁与性能基准（2026-12-28）

- `check_symbols.sh --all`：surface + 20 ABI clients + behavior report + 9-APK 性能基线 + 16-APK 场景门禁
- `tools/abi/behavior_report.py`：corpus10 shallow 191（data 142 / hooks 49）/ stub 0；`shallow` 判定已排除非零常量返回与 `return this`
- `tools/abi/perf_baseline.py` + `tests/abi/perf_baseline.json`：9 代表 APK 冷启动墙钟基线
- `tools/abi/scenario_scan.py` + `tests/abi/scenario_baseline.json.gz`：16 APK × launch/back(/click/type/restart)，prefs 中的时间戳/UUID 归一化
- 本轮修复：`Drawable.invalidateSelf` 回调、`SharedPreferences` listener/StringSet 持久化、`TextWatcher` 派发、`Activity.finish` 不保存状态、`Activity.onSaveInstanceState` 保存 View 层级、`AbsSavedState`/`View.onSaveInstanceState`、`org.xml.sax`、`CountDownLatch`/`Semaphore`/`CyclicBarrier`/`AtomicReference`/`Atomic*Array`/`ExecutorService` shutdown 状态、`SSLContext.getSupportedSSLParameters`、`TextWatcher`、`Log.isLoggable`、`AccessibilityManager.isEnabled`、`View` 变换/状态属性、`NotificationChannel`/`Notification.Builder` 状态


---

## S9 — 环境重置恢复与 P0–P6 进展（2026-12-28）

环境重置后 `/tmp/localrepo` 丢失，从 opencode 会话历史重放全部补丁恢复仓库（commit `41c5370`），并恢复/重建门禁基线：

| 门禁 | 结果 |
|---|---|
| SDK android.jar surface | 4464 类 / 39720 方法 / 27095 字段 **100%**；shape 0；constants ok=16787 bad=0 missing=0 |
| ABI 客户端（android.jar 编译 → d8 → VM 实跑） | **20/20 通过**（含 surface_probe 4443 类/14014 常量） |
| 框架实现覆盖率（P2） | real=7999 shallow=2175 **78.62%**，overlay_shallow=32300（`coverage_trend.py` 门禁） |
| 行为覆盖（14-APK 语料） | shallow=199（含 hooks）**stub=0**；`behavior_report.py check` PASS |
| 场景门禁（14 APK，launch/back/click/type/restart） | `scenario_scan.py check` PASS（时钟文本归一化） |
| 性能基线（14 APK） | `perf_baseline.py check` PASS（wall 1.1s–9.5s，lit=230400） |
| 真机 oracle（Android 15 AOSP ATD x86_64 模拟器 TCG） | 7 APK 基线（activity/texts/descs/截图 sha）已入库 `tests/abi/oracle/` |
| oracle compare（P1 双跑） | K-9 5/5、KeePass 4/4、AntennaPod 8/8、VLC 4/4 activity OK；Files/NewPipe 为系统权限/联网提示差异；Wikipedia 真机进入 onboarding 而我们是主界面（待对齐） |

新工具：`tools/abi/coverage_trend.py`（覆盖率趋势门禁，已接入 `check_symbols.sh --all`）、`tools/abi/android_oracle.py`（真机 UI/截图 oracle + compare）。


---

## S10 — P3/P6：oracle 对齐与长尾包覆盖（2026-12-29）

- **Wikipedia 首启对齐**：`startActivityForResult` 对同 App 目标立即启动（Android 语义），MainActivity 通过 `registerForActivityResult` 启动 `InitialOnboardingActivity`；真机 oracle compare 现为 activity=OK、texts 3/3。
- **oracle compare**：K-9 5/5、KeePass 4/4、AntennaPod 8/8、VLC 4/4、Wikipedia 3/3；Files/NewPipe 仅剩系统权限/应用验证提示差异（accepted-system-ui-diff）。`ORACLE_COMPARE_PASS`。
- **ViewGroup.dispatchFreezeSelfOnly/ThawSelfOnly** 修复递归（用 `super` 调用 self-only 保存/恢复）。
- **P6 长尾包覆盖**：
  - `android/media` 64.6% → **82.9%**（MediaPlayer/SoundPool/MediaMetadata/Rating/AudioManager/Image/ImageReader 真实状态）
  - `android/webkit` 54.8% → **59.6%**（MimeTypeMap 扩展名表、CookieManager 按 host 存取、WebBackForwardList 历史）
  - `android/hardware` 47.8% → **92.1%**（Camera.Parameters/Camera 状态、Sensor/SensorManager、HardwareBuffer、FingerprintManager/CryptoObject）
  - `android/location` 28.6% → **89.4%**（Location 全部字段/flag、GnssStatus/GpsSatellite/GpsStatus、LocationManager provider/回调/最后位置）
  - 总体框架实现覆盖率 78.62% → **80.83%**（real=8293 shallow=1967）
- **门禁**：surface 100%（constants ok=16787）、20/20 ABI clients、behavior shallow=190 stub=0、coverage PASS、perf 14-APK PASS、scenario 14-APK PASS、oracle compare PASS。


---

## S11 — P2/P6：View/Widget 深度与行为客户端断言（2026-12-29）

- **android/view 72.5% → 88.3%**：AccessibilityNodeInfo/Record/Event 全状态、View 状态属性（accessibility/scroll/drawing/layer/focus/insets 等）、ViewGroup 状态（layout transition/transition group/focus/child 管理等）、Window 状态（flags/softInputMode/background/title 等）、VelocityTracker 速度计算、InputConnection 编辑缓冲、InputMethodManager 状态、ViewStructure 属性。
- **android/widget 72.0% → 91.1%**：TextView 19 项属性、ImageView 颜色滤镜/tint/矩阵/level、ListView/AbsListView/AdapterView/ExpandableListView 选择与展开状态、AutoCompleteTextView、BaseExpandableListAdapter、Toolbar、Switch、TableLayout、Scroller/OverScroller、PopupWindow、RemoteViews、EdgeEffect。
- **新增 ABI 行为客户端** `tests/abi/clients/widgets_state.kt`（21st client）：覆盖上述 View/Widget/Window/WebKit/Media/Camera/Location/Accessibility 状态断言，输出 golden `expected/widgets_state.txt`。
- **总体框架实现覆盖率 80.83% → 85.85%**（real=8861 shallow=1460）；behavior shallow 190 → **152**，stub=0。
- **门禁**：surface 100%、**21/21 ABI clients**、COVERAGE_GATE_PASS、BEHAVIOR_GATE_PASS、PERF_GATE_PASS、SCENARIO_GATE_PASS。


## S12 — P2/P6 收尾：accessibility/insets 与客户端断言（2026-12-29）

- **android/view 88.3% → 90.1%**：AccessibilityManager 监听/事件/超时、AccessibilityNodeInfo.CollectionItemInfo 全字段与 Builder、AccessibilityWindowInfo 状态、WindowInsets 稳定边/可见性/Builder、WindowInsetsAnimationController 状态。
- **新增客户端断言**：`widgets_state` 增加 WindowInsets/CollectionItemInfo/AccessibilityManager/AccessibilityWindowInfo 输出（golden 更新）。
- **总体框架实现覆盖率 85.85% → 86.26%**（real=8921 shallow=1421）；behavior shallow 152 → **151**，stub=0。
- **门禁**：surface 100%、21/21 ABI clients、COVERAGE_GATE_PASS、BEHAVIOR_GATE_PASS、PERF_GATE_PASS、SCENARIO_GATE_PASS。
