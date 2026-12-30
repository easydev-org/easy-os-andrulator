# Develop.md — easy-os-andrulator 开发说明

> 本文件写给本仓库/分支的开发者，说明项目目标、仓库结构、当前进度、门禁工具链、基线与后续工作。

## 1. 仓库与分支

- 上游仓库：`https://github.com/easydev-org/easy-os-andrulator`
- 当前开发分支：`main`（原 `recovery/p0-p6` 已于 2026-12-29 fast-forward 合入 `main` 并删除；`origin/main` 现为 `103d04c`）
- 本地工作副本（本环境）：`/tmp/localrepo`（工作树，含未提交改动时以 `git status` 为准）
- 构建产物目录（gitignore）：`target/`、`tests/phase0/out/`、`tests/phase2/out/`、`tests/*/out/` 等

### 仓库定位

OpenAndroid / easy-os-andrulator：**clean-room Android 用户态兼容层**。

- 自研 Rust DEX VM（`crates/andrulator`）+ Rust `java.*` 实现 + 自研 Kotlin `android.*` 框架（`tests/phase0/framework`）
- 不依赖 AOSP runtime 二进制（无 libart / bionic / system_server / linuxserver）
- 仅 Rust + Kotlin 源码（无 Java 源码、无新增 C/C++）；AOSP `android.jar`/模拟器仅作为只读 oracle / 编译期 ABI 契约
- 目标：在自有 VM 上运行标准 APK（含 Compose / androidx），并逐步对齐真实 Android 行为

## 2. 构建与运行

### 2.1 工具链（本环境）

- Rust：`cargo build --release --offline`（`cargo 1.93`）
- Kotlin：`/opt/android-tools/kotlinc20/bin/kotlinc`
- Android build-tools：`/opt/android-tools/build-tools/{d8,aapt2,dexdump}`
- Java：`/usr/lib/jvm/java-17-openjdk-amd64`（构建 DEX 需 `JAVA_HOME` 指向 17）
- android.jar：`/root/sandbox-ws/android-sdk/platforms/android-35/android.jar`
- 模拟器 SDK：`/root/sandbox-ws/android-sdk`（emulator + `system-images;android-35;aosp_atd;x86_64`，AVD `android35`）
- 无 KVM（`/dev/kvm` 打开 EPERM），模拟器需 `ANDROID_I_WANT_MY_TCG=yes` + `-accel off`（TCG 很慢）

### 2.2 构建

```bash
cd /tmp/localrepo
JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64 \
PATH=/usr/lib/jvm/java-17-openjdk-amd64/bin:$PATH \
bash tests/phase0/build_dex.sh      # 期望输出 error: 0 个；生成 tests/phase0/out/{boot,app,overlay}.dex

cargo build --release --offline     # 生成 target/release/{apkrun,hosttest}
```

说明：`build_dex.sh` 会调用 `tools/abi/gen_overlay.py` 生成全量 SDK 声明补全 `overlay.dex`（约 3.0MB）。
`overlay.dex` 只提供 SDK 契约声明/占位体，不替代真实行为实现。

### 2.3 运行 APK（无头）

```bash
timeout 90 env \
  ANDR_EXTRA_DEX=/tmp/localrepo/tests/phase2/out/stdlib.dex \
  ANDR_DATA_DIR=/tmp/ad_demo ANDR_NO_NET=1 ANDR_DISPLAY=360x640 \
  ANDR_MAX_FRAMES=20 ANDR_TEXT_LOG=1 ANDR_STEP_LIMIT=15000000 \
  target/release/apkrun tests/phase0/out/boot.dex <apk>
```

常用环境变量：

| 变量 | 作用 |
|---|---|
| `ANDR_EXTRA_DEX` | 额外 DEX（stdlib.dex；overlay 通常自动加载） |
| `ANDR_DATA_DIR` | 持久化数据目录（SharedPreferences / SQLite 等） |
| `ANDR_NO_NET=1` | 禁网 |
| `ANDR_DISPLAY=360x640` | 逻辑屏幕尺寸 |
| `ANDR_MAX_FRAMES=N` | `ActivityThread.doFrame` 最大帧数 |
| `ANDR_STEP_LIMIT=N` | 解释器步数预算 |
| `ANDR_TEXT_LOG=1` | 输出 `TEXT` / `SNAP_TEXT` 等文本 |
| `ANDR_BACKS="frame;..."` | 注入返回键（`scenario_scan` 使用） |
| `ANDR_TAPS="frame:x,y;..."` | 注入点击 |
| `ANDR_TEXTS="frame:id:text;..."` | 向输入框注入文本（并触发 IME action） |
| `ANDR_WEBTAP="frame:label;..."` | 在 WebView 中按文本点击 |
| `ANDR_STUB_DUMP` | 输出 stub/shallow 调用信息（供 gap/behavior 工具解析） |
| `ANDR_TRACE=1` / `ANDR_TRACE_MATCH="A|B"` | 方法调用 trace |
| `ANDR_PROFILE=1` | 性能/热点 profile |

### 2.4 运行 ABI 客户端（SDK 编译 → d8 → 自研 VM 实跑）

```bash
bash tools/abi/run_clients.sh                 # 全部客户端
bash tools/abi/run_clients.sh widgets_state   # 单个客户端
```

客户端位于 `tests/abi/clients/*.kt`，由真实 `android.jar` 编译，期望输出在 `tests/abi/clients/expected/*.txt`。
新增客户端需同时提交 `.kt` 与 `expected/<name>.txt`（golden）。

## 3. 目录结构（关键路径）

```
crates/
  andrulator/            # no_std Rust DEX VM + java.* + android.* 原生实现（Rust）
    src/vm.rs            # 解释器、类加载、overlay 合并、shallow 检测、trace
    src/java.rs          # java.lang 等原生注册
    src/javautil.rs      # 集合/IO/时间/格式化/正则等
    src/net.rs / jar.rs / zip.rs / png.rs / fileio.rs / linuxfs.rs / xmltext.rs ...
  apkrun/                # APK 无头 runner（host 进程，提供文件/网络/DB/fb host）
  hosttest/              # --static CLASS 运行 ABI 客户端
tests/
  phase0/framework/      # 自研 Kotlin android.* 框架（手写文件 + gen/gen_*.kt 生成声明）
  phase0/build_dex.sh    # 构建 boot.dex / app.dex / overlay.dex
  phase2/out/stdlib.dex  # Kotlin stdlib DEX（third_party，vendored）
  phase*/                # 各阶段 host/easyos 测试
  abi/                   # ABI 门禁基线与客户端（见下）
  abi/clients/           # 21 个 ABI 客户端 + expected golden
  abi/oracle/            # 真机模拟器 oracle 基线（7 APK：json + png）
  abi/scenarios.json     # 16 APK 场景定义（launch/back/click/type/restart）
tools/abi/               # ABI/行为/场景/性能/oracle 工具链
docs/                    # PLAN / FINDINGS / ANDROID_ABI_ALIGNMENT_PLAN 等
```

## 4. 门禁工具链（P0–P6）

统一入口：

```bash
bash tools/abi/check_symbols.sh              # surface 100% + 21 ABI clients
bash tools/abi/check_symbols.sh --all        # surface + coverage + behavior + perf + scenario
bash tools/abi/check_symbols.sh --behavior /tmp/corpus10
bash tools/abi/check_symbols.sh --scenario <apk>...
bash tools/abi/check_symbols.sh --regen      # 重写 symbol/surface 基线
```

各工具说明：

| 工具 | 作用 | 基线/产物 |
|---|---|---|
| `tools/abi/android_jar.py` | 解析 `android.jar`（纯 Python class 文件解析，含常量） | — |
| `tools/abi/android_surface.py` | 生成全量 SDK surface 契约（类/方法/字段） | `tests/abi/android_surface.json.gz`（4464 类 / 39720 方法 / 27095 字段） |
| `tools/abi/gen_overlay.py` | 按契约生成缺失声明 overlay DEX | `tests/phase0/out/overlay.dex` |
| `tools/abi/gap_scan.py` | 静态/运行期缺口扫描、surface/shape/constants 门禁、DEX body 解析（shallow 判定） | `tests/abi/symbol_baseline.json.gz` |
| `tools/abi/behavior_report.py` | 14-APK 语料 shallow/stub 调用统计 + 框架实现覆盖率（按包） | `tests/abi/behavior_baseline.json.gz` |
| `tools/abi/coverage_trend.py` | 框架实现覆盖率趋势（real vs shallow，含 overlay）门禁 | `tests/abi/coverage_baseline.json` |
| `tools/abi/scenario_scan.py` | 场景快照（SNAP/SNAP_TEXT/fb_hash/prefs）baseline/check | `tests/abi/scenario_baseline.json.gz` |
| `tools/abi/perf_baseline.py` | 14-APK 启动墙钟/像素/fb_hash 基线 | `tests/abi/perf_baseline.json` |
| `tools/abi/android_oracle.py` | Android 15 模拟器真机 oracle（UI dump/文本/activity/截图 sha）+ compare | `tests/abi/oracle/` |
| `tools/abi/run_clients.sh` | ABI 客户端编译/d8/VM 运行/输出比对 | `tests/abi/clients/expected/` |
| `tools/abi/arch_audit.py` | 架构审计（Rust/Kotlin 边界，禁止新增 C/C++/Java 源） | — |

## 4.5 现代 Android 兼容计划（A0–A12）

完整计划与 P0/P1 优先级见 `docs/MODERN_ANDROID_COMPAT_PLAN.md`（体例对齐 `easy-os-windulator/docs/MODERN_PLAN.md`）和总路线 `docs/ANDROID_COMPAT_SYSTEM_PLAN.md`。
一句话：**A0 ELF64 loader/真实地址空间 → A1 bionic C ABI → A2 JNI + 真实 pthread/ART 兼容运行时 → A3 AccountManager 落盘/进程服务** 是当前的 P0；
（2026-12-30：A0/A1/A2/A3+A9 已通过专用探针 `tests/modern_android/{elf,bionic,jni,storage}`，总入口 `bash tests/modern_android/run_all.sh` 已接入 `check_symbols.sh --all`。）
之后是 A9 持久化、A4 UI 深度、A8 网络、A5 PackageManager/Intent、A6 图形、A7 文本、A10 媒体、A11 Flutter/RN、A12 签名/split APK。
旧 `docs/PLAN.md` Phase 3 “pure-DEX” 结论与 `docs/DECISIONS.md` D4 已作废。

## 5. 当前进度（截至最近提交）

### 5.1 已通过门禁（截至 2026-12-29）

| 门禁 | 结果 |
|---|---|
| `build_dex.sh` | `error:` 0 个，`rc=0` |
| SDK surface | 4464/4464 类、39720/39720 方法、27095/27095 字段 **100%**；shape 0；constants ok=16787 bad=0 missing=0 clinit=96 |
| ABI 客户端 | **45/45 PASS**（含 vm_semantics：Throwable cause / 数组受者 / Math float 标量 / Intrinsics.areEqual） |
| Nextcloud 登录页 | 真实 `TransitionDrawable` + `<transition>` 解析、`LinearLayout` weight/UNSPECIFIED 测量、`SSLSocketFactory` InetAddress 重载；FirstRun 按钮入屏可点击 → `AuthenticatorActivity` 登录页 UI（`et_host_url_input`）出现 |
| Nextcloud mock 登录 | `tools/mock/mock_nextcloud.py`（HTTP/1.1 keep-alive；PROPFIND multistatus 含 Documents/welcome.txt/photo.png；HEAD 鉴权区分 200/401）提供 status.php / dav / login flow v2 / ocs；`tools/mock/run_mock_login.sh`（`check_symbols.sh --all` 的 `--mock-login`）实测登录 + 文件列表渲染：`MOCK_LOGIN apps_last_frame_top=FileDisplayActivity fb_hash=d755a06580df6d4c ui_texts=5 file_texts=2 api_requests=8 propfinds=3` → `MOCK_LOGIN_PASS`（SNAP_TEXT 含 welcome.txt/photo.png/3 files/All files 等）；离线 `type_login` 场景仍为 rc=0 基线 |
| 框架实现覆盖率（P2） | real=**11548** / shallow=**288** → **97.57%**；**`android/*` 非 hook shallow = 0**（剩余 288 均为 hooks：生命周期/回调扩展点） |
| 行为覆盖（14-APK 语料） | shallow=67（含 hooks）/ **stub=0**（NewPipe 的 268 次 Room3 bundled SQLite stub 调用已由真实 `libsqlite3` prepared-statement 绑定消除） |
| 场景门禁（14 APK，含 com.bnyro.clock） | launch/back/click/type/restart 全 PASS（时钟文本归一化） |
| 性能基线（14 APK） | `PERF_GATE_PASS`（wall 1.1s–9.6s，lit=230400） |
| 真机 oracle | Android 15 AOSP ATD x86_64（TCG），7 APK 基线入库 `tests/abi/oracle/` |
| oracle compare（P1） | K-9 5/5、KeePass 4/4、AntennaPod 8/8、VLC 4/4、Wikipedia 3/3；Files/NewPipe 为 accepted-system-ui-diff（见 §6） |

> 注：最近一次 `behavior_report.py baseline/check` 在后台运行中，若数值与上表有 1–2 项差异以 `tests/abi/*_baseline.*` 为准。

### 5.2 本轮（P0–P6）已完成工作摘要

- **P0 真机 oracle 基础设施**：SDK 安装 emulator + `system-images;android-35;aosp_atd;x86_64`，创建 AVD `android35`；TCG 无头启动（`ANDROID_I_WANT_MY_TCG=yes`、`-gpu swiftshader_indirect -accel off`）；`android_oracle.py` 完成 UI dump/文本/activity/截图 sha 采集与 compare；处理运行时权限弹窗、等待目标包 resumed、`am force-stop` 后 `monkey` 启动。
- **P1 双跑/一致性门禁**：`scenario_scan.py` 结构化快照（top/stack/life/texts/prefs/finishing/restart_ok/fb_hash/rc）；`check` 归一化 volatile prefs 与实时时钟 HH:MM；16 APK 场景 baseline；`check_symbols.sh --all` 聚合所有门禁。
- **P2 覆盖率与 shallow 清零推进**：
  - `behavior_report.py` 增加 `framework_coverage()`（按包统计 boot.dex 中 android.* 的 real/shallow，overlay_shallow 单列）。
  - `coverage_trend.py` 新增覆盖率趋势门禁并接入 `--all`。
  - VM `is_shallow_body` 记录 return-default 空壳调用（`ANDR_STUB_DUMP` kind=shallow），`gap_scan.parse_dex_method_bodies` 同步规则。
  - `ContextWrapper.moveDatabaseFrom/moveSharedPreferencesFrom` 真实拷贝，语料 stub 清零。
  - 大量框架方法由占位改为真实状态/行为（详见 §5.3）。
- **P3 渲染/文本/输入**：`startActivityForResult` 同 App 目标立即启动（修复 Wikipedia `InitialOnboardingActivity` 流程）；`ViewGroup.dispatchFreezeSelfOnly/ThawSelfOnly` 修复递归；`scenario_scan` 文本归一化。
- **P4 系统集成/多 App**：现有 phase9/14 多 App 与 Service 测试保留；场景门禁覆盖 14 APK 的 launch/back/click/type/restart。
- **P5 性能基线**：`perf_baseline.py` 扩到 14 APK（9→14），接入 `--all`。
- **P6 深度 API 广度**：按包提升实现覆盖率（见下表）。

### 5.3 框架实现覆盖率（按包，最新一次 `coverage_trend.py report`）

| 包 | 覆盖率 | 备注 |
|---|---|---|
| android/view | ≈90.1% | AccessibilityNodeInfo/Record/Event、AccessibilityManager、CollectionItemInfo、AccessibilityWindowInfo、WindowInsets(+Builder)、WindowInsetsAnimationController、View/ViewGroup/Window/VelocityTracker/InputConnection/InputMethodManager/ViewStructure |
| android/widget | ≈91.1% | TextView/ImageView/ListView/AbsListView/AdapterView/ExpandableListView/AutoCompleteTextView/BaseExpandableListAdapter/Toolbar/Switch/TableLayout/Scroller/OverScroller/PopupWindow/RemoteViews/EdgeEffect |
| android/hardware | ≈92.1% | Camera/Parameters、Sensor/SensorManager、HardwareBuffer、FingerprintManager |
| android/graphics | ≈90.2% | — |
| android/content | ≈87.0% | Context（callbacks/sendBroadcast/checkPermission/getSystemServiceName/obbDir）、PackageManager/PackageInstaller/ShortcutManager/LauncherApps、ContentProvider 等（进行中） |
| android/app | ≈88.9% | Activity/Dialog/Fragment/FragmentManager/AlarmManager/AppOpsManager/Service/NotificationManager/ActivityManager/NotificationChannel/AlertDialog |
| android/location | ≈89.4% | Location/GnssStatus/GpsSatellite/GpsStatus/LocationManager |
| android/media | ≈82.9% | MediaPlayer/SoundPool/MediaMetadata/Rating/AudioManager/Image/ImageReader |
| android/webkit | ≈76.7% | MimeTypeMap/CookieManager/WebSettings/WebResourceResponse/WebBackForwardList/WebIconDatabase/GeolocationPermissions/ServiceWorker |
| android/database | ≈88.9% | — |
| android/text | ≈86.8% | — |
| android/util | ≈76.8% | — |
| android/os | ≈82.3% | — |

> 精确数字以 `python3 tools/abi/coverage_trend.py report --top 40` 为准。

## 6. 已知差异 / 未完成项

1. **oracle compare 的 accepted-system-ui-diff**：`Files`（`me.zhanghai.android.files`）真机卡在 MANAGE_EXTERNAL_STORAGE 系统权限页，`NewPipe` 真机卡在 "Keep Android Open" 应用验证提示；我们的 VM 无对应系统 UI，compare 将这类“仅系统提示文本差异”记为 accepted。要彻底对齐需：
   - 在 VM 中模拟系统权限/应用验证提示页（或让 app 在无权限时展示相同提示）；
   - 为 Files/NewPipe 建立可执行的权限/联网场景（`ANDR_TAPS`/`ANDR_TEXTS` + 本地 mock HTTP 服务）并在 oracle 端预授权（`pm grant` / `appops set`）后重采基线，使 matched 非 0。
2. **P2 非 hook shallow 已清零**：`android/*` 下非 hook shallow = 0（framework shallow=288，均为文档化 hooks：View/Activity/Fragment 生命周期回调、WebViewClient/WebChromeClient 回调、Animation/Transition 回调、MediaSession.Callback、GNSS 回调等，由 `behavior_report.py` 的 hooks 白名单统一判定）。后续增量只需防止新增非 hook shallow。
   - 最新一轮（2026-12-29）逐批清零：android/net、util、transition、media、webkit、service、hardware、icu、location、appwidget、accounts、provider、telephony+nfc 及 final sweep（AccessibilityServiceInfo/BackEvent/ColorSpace.Model/PreferenceManager/PermissionControllerManager）；详见 `docs/FINDINGS.md` 末节。
   - 同时修复 `com.bnyro.clock`（Clock You）启动崩溃：`NotificationManager.createNotificationChannel` 保存真实 `NotificationChannel` 对象（此前 `toString` 导致 `ClassCastException`），该 APK 已纳入 scenarios/perf 基线（launch/back rc=0，`fb_hash=06deb364f6e1e8e5`）。
3. **oracle 端**：模拟器当前未运行（TCG 慢）；重跑 `android_oracle.py baseline/compare` 前需先启动模拟器。
4. **corpus APK**：本 Zone 使用 `$HOME/corpus10`（14 个 APK，`ANDR_CORPUS=$HOME/corpus10`）；`/tmp/corpus2..9` 与 `/tmp/realapps` 已丢失。
5. **com.bnyro.clock 首屏**：崩溃已修复、ComposeView 已 attach 并调度 Recomposer，但首帧树仍为空（`texts=0`，纯色 `fb_hash=06deb364f6e1e8e5`），后续帧未产出 Compose 节点，是下一个可继续排查的真实 APK 缺口。
6. **androidx.sqlite bundled driver 已接入**：`crates/andrulator/src/fileio.rs` 注册 `androidx/sqlite/driver/bundled/*` 的 21 个 native，`crates/apkrun/src/hostfs.rs` 用 `libsqlite3` 实现 prepared-statement；NewPipe 真实建库 14 表 / `user_version=9`（见 `docs/FINDINGS.md` 末节）。
7. **VM/JDK 语义修复（Nextcloud 重启崩溃）**：`ensure_hierarchy`/`ensure_class` 接受数组描述符；`athrow null` 抛可捕获的 NPE；`Throwable(Throwable)`/`Exception(String,Throwable)` 保存 `cause`；`java.lang.Math` 新增 float/double 标量 native（`scalb`/`ulp(F)`/`getExponent(F)`/`nextAfter(FF)`/`nextUp(F)`/`nextDown(F)`/`fma`/`rint(F)`）；`Object.toString` 为 JDK 形式；`JobInfo.Builder` 与 `PowerManager.WakeLock` 真实状态。Nextcloud `restart` 场景从 rc=1 修复为 rc=0（5/5 通过）。

## 7. 工作区状态与提交注意

- 工作副本（历史记录）：`/tmp/localrepo`，当时分支 `recovery/p0-p6`；现已合入 `main`。
- 运行 `git status --short` 确认是否有未提交文件；当前包含：
  - `tests/phase0/framework/`（Activity/Dialog/Fragment/FragmentManager/AlarmManager/AppOpsManager/Service/NotificationManager/ActivityManager/NotificationChannel/AlertDialog/Context/BroadcastReceiver 等真实状态实现）
  - `tools/abi/behavior_report.py`（`onRequestPermissionsResult` 归为 hook）
  - 基线：`tests/abi/behavior_baseline.json.gz`、`tests/abi/coverage_baseline.json`
- 推送前建议：

```bash
cd /tmp/localrepo
rm -f core.*
git add -A
git -c user.name=easyos -c user.email=easyos@localhost commit -q -m "..."
TOKEN=$(gh auth token)
git remote set-url origin "https://x-access-token:${TOKEN}@github.com/easydev-org/easy-os-andrulator.git"
git push origin HEAD:refs/heads/main
```

- 不要提交 `core.*`（崩溃 core dump）、`target/`、`tests/phase0/out/`、`tests/phase2/out/`。
- 敏感 token 不要写入仓库/文档；`gh auth token` 仅用于临时 remote URL。

## 8. 下一步建议（按优先级）

1. **收尾 android/content**：完成 ClipData/ClipDescription/ClipboardManager、Intent 数组 extra/Parcelable、ContentProvider、ServiceConnection、PackageInstaller SessionParams、ShortcutManager/Info、LauncherApps、PackageManager 剩余方法的真实状态实现；重跑 build + clients + coverage + behavior。
2. **oracle 双跑闭环**：为 Files/NewPipe 增加权限/联网场景（模拟器 `pm grant`/`appops set` + 本地 mock server + 我们 VM 的 `ANDR_TAPS`/`ANDR_TEXTS`），刷新 `tests/abi/oracle/` 基线并让 `ORACLE_COMPARE_PASS` 不依赖 accepted-system-ui-diff。
3. **继续 P2 shallow 清零**：优先 `android/view`（非 hook 部分）、`android/content`、`android/os`、`android/graphics`；每批补 `tests/abi/clients/*.kt` 断言并刷新 `coverage_baseline.json` / `behavior_baseline.json.gz`。
4. **P6 长尾**：`android/webkit`（WebView/WebViewClient/WebChromeClient 回调与页面状态）、`android/media`（MediaSession/MediaController 剩余）、`android/util`（约 59 shallow）、`android/os`。
5. **回归与文档**：每轮执行 `bash tools/abi/check_symbols.sh --all`；更新 `docs/ANDROID_ABI_ALIGNMENT_PLAN.md`（S10/S11/S12…）与 `docs/FINDINGS.md`。
6. **环境提醒**：`/tmp` 在容器重置后会丢失；重要改动及时 commit + push；corpus APK 需重新下载（`/tmp/dl_fdroid.py` 可按包名从 F-Droid 拉取）。

## 9. 常用排障

- **DEX 构建报 Java 版本错误**：确保 `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64` 且 `PATH` 前置其 `bin`。
- **`overlay.dex` 缺失**：先运行 `python3 tools/abi/android_surface.py` 再 `build_dex.sh`。
- **客户端编译失败**：看 `/tmp/abi_clients/<name>/kt.log`；`unresolved reference` 说明签名/可见性需按 android.jar 调整。
- **VM 运行报 `vm error`**：`ANDR_TRACE=1 ANDR_TRACE_MATCH="Class|method"` 定位；`ANDR_STUB_DUMP` 看 stub/shallow。
- **场景/性能基线因版本变化漂移**：确认行为差异合理后，用对应工具 `baseline` 刷新并单独提交基线。
- **模拟器**：启动命令见 §2.1；`adb shell getprop sys.boot_completed` 为 `1` 后再跑 oracle；`adb emu kill` 释放。
