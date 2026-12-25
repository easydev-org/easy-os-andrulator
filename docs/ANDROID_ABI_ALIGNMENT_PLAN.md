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

## S5 — Rust 主体化（削掉 Kotlin boot DEX 中间层，对齐 darwulator 分层）

详见 [docs/RUST_FIRST_ARCH.md](RUST_FIRST_ARCH.md)。要点：

* darwulator 并非「用 Rust 重写 Foundation」：CoreFoundation / loader / dyld /
  libsystem / objc runtime / darwinserver 用 Rust（不暴露语言 ABI 的系统层），
  Foundation / SwiftUI / AppKit 必须是 Swift（要与 Apple Swift ABI 的 vtable/
  `@frozen`/符号兼容），且 vendor 了上游纯 Swift 的 swift-foundation（129k 行）。
* andrulator 已对齐的是 Rust 系统层（VM + `java.*` 359 类 + host + easyos 后端，
  ~23k 行）；未对齐的是 `android.*` 仍写在 Kotlin（8.8k 行手写 + 3.4k 生成 stub，
  501 类，boot.dex），并跨 53 个 `external fun` 打电话回 Rust。
* Android DEX 只按「类名 + 方法签名」查找，没有 Swift 那样的语言级 ABI 约束，
  所以 Android 可以做得比 darwulator 更彻底：**把 `android.*` 也并入 Rust 内置
  类**（签名由 `android_contract.json.gz` 自动生成，行为按模块手写迁移），
  最终产品 = 单个 Rust 二进制 + 第三方 pure-DEX（stdlib/kotlinx/androidx/Compose）
  + 预编译 C/C++ 薄 FFI（SQLite/HarfBuzz/ICU/FreeType/png/jpeg/webp/Skia）。
* 步骤：S5.0 边界审计（`tools/abi/arch_audit.py` 已可运行：Rust 30 个 android 类 /
  90 处注册，Kotlin 249 手写 + 252 生成类型，53 个 external 桥）→ S5.1
  `gen_android_rs.py` 生成 Rust 类注册表 → S5.2 按模块把 Kotlin 行为迁移成 Rust
  native（android.os/util/content → view → graphics/text → widget → app →
  resources；每步跑 `gap_scan.py check` + 真实 APK `fb_hash`/TEXT 回归）→
  S5.3 默认不再加载 boot.dex（保留 `ANDR_USE_BOOT_DEX=1` 对照）→ S5.4 easyos
  镜像只含一个 Rust 二进制 → S5.5 生成器门禁 + 禁止 Kotlin 回流。
