# easy-os-andrulator 现代 Android 应用开发框架兼容计划（审核稿 v2，Linux-first）

目标调整（按 2026-12-24 审核意见）：**先以 Linux x86_64 宿主机为主运行平台**，用我们重写的工具链/运行时（Rust DEX VM + Rust `java.*` + 自写 Kotlin `android.*` 框架 + 我们自己的系统服务/资源解析）兼容运行标准 APK；**当前阶段不考虑把第三方 C++ 引擎移植到 easyos**（如完整 Chromium/WebView 引擎、Flutter engine 的 easyos 移植、RN/Hermes 的 easyos 移植）。easyos 只保留 `Host` 后端接口，后续作为同一运行时的一个后端接入（不使用 linuxserver、不跑完整 Linux guest、不引入 AOSP 运行时二进制/OpenJDK）。

> 说明：Electron 本身不是 Android 框架；Android 上的混合应用形态是 WebView + Capacitor/Cordova，本计划按 WebView 路径覆盖，且 WebView 引擎列为暂缓/决策项。

---

## 0. 平台与边界（v2 关键变化）

| 项目 | 决定 |
|---|---|
| 首要目标平台 | **Linux x86_64 宿主机上的 `apkrun`**（我们的进程内 VM 运行 APK） |
| 验证方式 | 在 Linux 上跑真实 APK（Compose/Views 优先）+ 我们的 host 回归；QEMU/easyos 回归保留但不阻塞当前开发 |
| easyos | 保留 `Host`/`FsHost`/`SqliteHost` 抽象和现有后端；**不做第三方 C++ 引擎的 easyos 移植**；后续只做我们自写代码（Rust/Kotlin）的 easyos 后端适配 |
| 不引入 | AOSP 平台二进制（linker64、bionic、libart、framework.jar、boot.art、hwui、system_server、SurfaceFlinger、模拟器镜像）只作行为 oracle；不复制/链接 OpenJDK/libcore；不跑完整 Linux guest/linuxserver |
| 第三方 C++ | Linux 宿主机上可按 D3 通过薄 Rust FFI 复用**现成的 Linux 预编译库**（SQLite、HarfBuzz、ICU、FreeType、libpng/jpeg/webp、zlib、Skia 等），不自己写 C/C++，不把它们移植到 easyos |
| 原生 `.so`（Flutter/RN） | 不移植第三方引擎；如后续支持，走“加载 APK 自带 Android 原生 `.so` + 我们的 ELF/JNI/bionic 兼容层”，先在 Linux 宿主验证；P2 |
| WebView/Chromium | **暂不立项**；不移植完整 Chromium。`android.webkit` 先保持 stub/最小降级，待纯 DEX 现代应用打实后再评审 |

## 0.1 现状测量（2026-12-24）

| 项目 | 当前值 |
|---|---|
| Rust 代码 | ~17.1k 行：`andrulator` 14.0k（`java.rs` 5443、`javautil.rs` 3029、`vm.rs` 2475、`fileio.rs` 1327、`font.rs` 655、`dex.rs` 547、`android.rs` 382）、`apk` 825、`apkrun` 926、`server` 1369 |
| Kotlin 框架 | ~10.6k 行：手写框架 7.6k 行（240 类）+ 自动生成 stub 2.9k 行（249 类），覆盖 69 个 `android.*` 包 |
| Rust 侧注册 | `java.*`/`android.*` 类描述符 341 个（`java.*` 268、`android.*` 73）；native 方法注册约 1,475 条（`java.rs` 887、`javautil.rs` 595、`fileio.rs` 147） |
| DEX VM | 解释器 + 内联缓存（虚调用/字段）、mark/sweep GC + safepoint、异常/栈追踪、线程/`Thread.run()`、`LockSupport`/原子类、协程调度原语、反射基础、`<clinit>`/`<init>` |
| 资源/APK | 二进制 Manifest、`resources.arsc`（config/引用/style bag/file 项）、二进制 AXML inflate（merge/include + 常用控件）、主题解析、APK 安装与多应用注册 |
| 图形/文本 | 自有软件 Canvas（矩阵/裁剪/路径/文本/混合/记录式 RenderNode/图层扁平化）、纯 Rust TrueType 光栅化（内嵌 DejaVuSans，尚未接 HarfBuzz/ICU shaping） |
| 系统服务 | ActivityThread/生命周期、Looper/Choreographer 帧泵、触摸/按键、PackageManager、Intent/Bundle、跨应用 startActivity/Service、运行时权限、文件/SQLite 真实宿主后端（Linux apkrun 已通过 Host trait 接入）、SharedPreferences 持久化 |
| 已验证真实应用 | Compose 1.7.5 + AndroidX DEX closure（26 个 DEX，~18 MiB）完成组合/布局/绘制；F-Droid、Fossify Clock 均 `REALAPP_RENDER_PASS`；F-Droid 已真实创建 SQLite 库（`user_version=14`，20 表/3 视图），当前卡在迁移后 UI 状态切换（已暂停调试） |

一句话：**纯 DEX 应用运行时骨架已通，Compose 能组合能画；Linux 宿主上的短板依次是真实应用 API 语义、文本/图形保真、系统服务/资源完整性；Flutter/RN 需要原生 `.so` 兼容层；WebView/Chromium 暂缓。**

---

## 1. Rust 自写部分（运行时、Linux 宿主、系统服务）

| 模块 | 内容 | 现状 |
|---|---|---|
| **DEX 解析/验证 + VM** | DEX/ODEX 解析、常用字节码（`invoke-polymorphic`/`invoke-custom` 直通近似）、异常表与栈展开、multi-dex、动态代理、注解/签名元数据、ClassLoader 链 | 解释器已相当完整；缺 JIT/预编译、完整反射/注解、调试断点 |
| **GC 与内存** | safepoint、终结器/`Reference` 队列、内存上限、`System.gc()`、GC 统计 | mark/sweep 已通；需补弱/软/幻引用、引用处理 |
| **`java.*` 类库（Rust 实现）** | `java.lang` 全量、集合/Stream、`java.io`/`java.nio`（Charset/Path/Files/Channel）、`java.net`（Socket/URL/HTTP/URI/InetAddress，Linux 宿主走真实 socket/TLS）、`java.util.concurrent`（Executor/CompletableFuture/并发集合/锁/原子/线程池）、`java.util.zip/jar`、`java.text`/`java.time`、`java.security`/`javax.crypto`、`java.util.regex`、`javax.xml`、`java.sql` 最小集、`java.lang.invoke` 子集 | 已实现 268 类（真实 APK 引用驱动）；最大缺口：`java.net` 真网络/TLS、Charset/FileChannel 语义、Stream、`java.time` 全量、加密/证书、`java.lang.invoke`、`java.lang.ref` |
| **Linux 宿主层（`apkrun`/`std` host）** | 通过 `Host`/`FsHost`/`SqliteHost` 接入：真实文件系统（数据目录映射）、SQLite（现有 `libsqlite3` dlopen）、时钟/休眠、socket/DNS/TLS/HTTP、线程/定时器、命令行与调试开关（`ANDR_*`）、窗口/帧缓冲输出（SDL/GTK 或我们自己的显示服务，后续）；**不使用 AOSP、不跑完整 Linux guest** | 文件/SQLite/时钟/线程/调试开关已有；网络/TLS、真实窗口显示、剪贴板/输入前端待补 |
| **ELF / NDK 原生兼容层（新增，P2，Linux 优先）** | 加载 APK 自带 x86_64 Android `.so`：ELF64 loader、重定位/符号/TLS、`dlopen/dlsym/dladdr`、`System.loadLibrary`、JNI 全套（函数表/引用表/RegisterNatives/异常）、bionic libc 兼容符号（`__android_log_*`、`__system_property_get`、`__cxa_*`、pthread 等）、`liblog`/`EGL`/`GLES`/`Vulkan`/`AAssetManager`/`ANativeWindow`/`AMediaCodec`/OpenSL/AAudio 的兼容接口、`libc++_shared` 装载 | **未实现**。先只做 Linux 宿主实现（可用宿主内核/库能力）；不移植第三方引擎到 easyos |
| **图形栈（Rust + 预编译库）** | 保留自有软件 Canvas 作为基础/最小路径；Linux 宿主上接入预编译 **Skia**（薄 Rust FFI）或扩展自有光栅器；Vulkan/Mesa lavapipe（按需）；`RenderNode` 录制回放、图层、模糊/滤镜、阴影、渐变、裁剪、`BitmapFactory`/`ImageDecoder`（libpng/libjpeg-turbo/libwebp/gif） | 软件路径已可用于 Compose 渲染；缺 Skia 级保真、VectorDrawable/AnimatedVectorDrawable、Shader/AGSL、HardwareBuffer、SurfaceTexture/TextureView |
| **文本与字体** | HarfBuzz shaping、ICU BiDi/断行（Linux 预编译库）、字体 fallback 与开源系统字体（DejaVu/Noto 等，不用专有资产）、`.ttf/.otf/.ttc`、可变字体、emoji（开源替代）、`StaticLayout`/`DynamicLayout`/`Spannable` 完整排版、IME 组合文本/候选、字体度量缓存 | 现有纯 Rust TrueType + DejaVuSans 能画字但 shaping 仅简单 cmap/advance；需接 HarfBuzz+ICU 并对齐 `Paint`/`StaticLayout` 行为 |
| **窗口/合成器与输入** | Linux 宿主窗口（多窗口/焦点/旋转/密度/多分辨率；当前 180×320 写死需配置化）、软键盘、状态栏/导航栏 inset、`Choreographer` 帧时钟、触摸/键盘/IME、剪贴板、拖放、截图、无障碍树（基础） | 单窗口 180×320 帧缓冲 + 触摸/按键可用；多窗口/多分辨率/IME/软键盘/剪贴板/截图待做 |
| **系统服务（宿主进程内）** | PackageManager（APK 安装、签名校验 v1/v2/v3、split APK/ABI 选择、权限声明）、ActivityManager（任务栈、多应用/多进程、回收）、WindowManager、NotificationManager、InputMethodManager、Connectivity/Network（Linux 宿主 socket/DNS/TLS）、存储（应用数据目录、scoped storage 近似、MediaStore 索引）、SharedPreferences/SQLite 宿主、JobScheduler/WorkManager 调度、AlarmManager、BroadcastReceiver、ContentProvider、Location/Camera2/音频/蓝牙（后期） | 包管理/任务栈/权限/通知/文件/SQLite 已有雏形；缺跨应用 Binder/AIDL 事务语义、真实网络、JobScheduler、ContentProvider 跨进程、签名校验、split APK |
| **安全/权限** | 运行时权限模型与对话框（可自动授予/记录）、应用沙箱目录、`FileProvider`、签名/权限查询、`KeyStore`/`KeyChain`（文件加密存储）、TLS 信任库、宽松模式 | 已有按应用权限检查/请求；KeyStore/TLS 信任/沙箱校验待补 |
| **资源解析（Rust）** | AXML/`resources.arsc`（基础已有）；待补 APK v2/v3 签名校验、split/bundle、assets/原生库按 ABI 提取、密度/语言/夜间变体、`VectorDrawable`/`AnimatedVectorDrawable`/`shape`/`selector`/`layer-list`/9-patch/`colorStateList`、动画资源、`FontFamily`、`overlayable` | manifest/arsc/AXML 可用；资源类型与签名校验缺口较多 |

Rust 层可保留极少量汇编/C 薄层（JNI 入口、libc 符号导出、异常展开、Skia/HarfBuzz FFI），但主体用 Rust，不新增自写 C/C++。

---

## 2. Kotlin 自写框架层（`android.*` / 部分 `androidx.*` 语义）

这是决定兼容度的最大头（与 darwulator 的 AppKit/SwiftUI 同级）。目前 7.6k 行手写 + 2.9k 行自动 stub 远未覆盖现代应用实际调用面。

| 框架 | 必须自己实现/对齐的内容 | 当前 |
|---|---|---|
| **`android.app` / `android.content` / `android.os` 核心** | `Activity`/`Application`/`Service`/`IntentService`、`Context`/`ContextWrapper`、`Intent`/`Bundle`/`Parcel`、`Looper`/`Handler`/`MessageQueue`/`Message`/`HandlerThread`、`SharedPreferences`、`ContentResolver`/`ContentValues`/`ContentProvider`、`BroadcastReceiver` 注册/发送/有序广播、`ActivityResult`/`registerForActivityResult`、`PendingIntent`、`NotificationManager`/`NotificationChannel`/`NotificationCompat`、`AlarmManager`、`JobScheduler`/`JobService`、`DownloadManager`、`Configuration`/`UiModeManager`、`PowerManager`/`WakeLock`、`Vibrator`、`PackageManager` 全套、`ClipboardManager`、`ConnectivityManager`/`NetworkCapabilities`、`Uri`/`ContentUris`/`FileProvider`、`Environment`/`StatFs`、`Build`/`SystemClock` | 生命周期/Looper/Intent/Bundle/SharedPreferences/PM/通知/权限已有；Parcel 跨进程、Broadcast 完整语义、JobScheduler、DownloadManager、Connectivity、ActivityResult、FileProvider 待补 |
| **`android.view` / `android.widget`（Views）** | `View` 完整 measure/layout/draw/事件/焦点/滚动/状态保存、`ViewGroup` 全套、Frame/Linear/Relative/ConstraintLayout、ScrollView/ListView/GridView/RecyclerView/ViewPager2/NestedScrollView/SwipeRefreshLayout/DrawerLayout/CoordinatorLayout/AppBarLayout/Toolbar/BottomNav/TabLayout/FAB、TextView（Spannable/滚动/自动链接）、EditText（IME/光标/选择/撤销）、Button/CheckBox/Radio/Switch/SeekBar/ProgressBar/ImageView/WebView、PopupWindow/Dialog/AlertDialog/BottomSheet/Menu/ContextMenu/Tooltip、ViewAnimation/ObjectAnimator/Transition/ItemAnimator、WindowInsets、ViewStub/include/merge、DecorView/ActionBar/状态栏/导航栏、ViewCompat/EdgeToEdge、自定义 View 语义、ViewTreeObserver | 基础 View/Linear/Frame/Relative/ScrollView/ListView/Toolbar/TextView/Button/EditText/CheckBox/ImageView、Touch/Key、inflate 已有；完整滚动/动画/Insets/RecyclerView 配合/对话框/菜单/软键盘待补 |
| **`android.graphics` / `android.text` / Drawable** | Canvas/Paint/Path/Matrix/Shader（Linear/Radial/Sweep/Image/Compose Shader）/ColorFilter/BlendMode/MaskFilter/Typeface/ImageShader/Picture、Layer/StateList/Shape/NinePatch/Vector/AnimatedVector/Ripple/Animation Drawable、BitmapFactory/BitmapRegionDecoder/ImageDecoder/压缩/缩放、TextPaint、StaticLayout/DynamicLayout/BoringLayout、Spannable/Spanned/全部 span、TextWatcher/InputFilter/MovementMethod、Html 基础、EmojiCompat、ColorSpace/RenderNode | 软件 Canvas/RenderNode/文本度量/部分 drawable 已在；缺 shader/滤镜/矢量图/九宫格/图片解码/动画/完整 Span 排版 |
| **Jetpack Compose（重点）** | ① Compose 及相关 androidx 库是纯 Kotlin DEX，按第三方 vendor（runtime/ui/ui-graphics/ui-text/ui-unit/foundation/material3/animation/navigation/lifecycle/viewmodel/activity-compose/paging 等）；Compose compiler plugin 仅编译期用。② 我们负责：`AndroidComposeView` 依赖的 `android.view`/`android.graphics`/`android.text`/Choreographer/输入/IME/无障碍/WindowInsets/SavedState/Lifecycle/ViewModel、Canvas/Paint/Shader/Text 精确语义、GraphicsLayer/RenderNode 录制合成、帧时钟、Recomposer 主调度器、快照依赖的并发/原子/线程、路径/光栅/模糊、Compose 资源、coroutines DEX、`android.graphics.fonts`/`Trace`/`Log` 等 actual 原生 | 已跑通 Compose 1.7.5 组合→LayoutNode→绘制与 F-Droid 组合绘制；缺 Material3/导航/动画/分页/下拉刷新完整交互、文本 shaping/字体回退、LazyColumn 滚动回收、GraphicsLayer 动画/模糊、Dialog/Popup、IME、语义/无障碍、真实 vsync |
| **androidx 常用纯语言库** | AppCompat/Core/Fragment/Activity/Lifecycle/ViewModel/SavedState/Room runtime/Paging/WorkManager runtime/RecyclerView/ConstraintLayout/CoordinatorLayout/Material/Navigation/DataStore/Hilt/Dagger/Serialization/Gson/Moshi/OkHttp/Retrofit/Coil/Glide/Media3/CameraX | 原则：纯 Kotlin/Java 库直接 vendor DEX，不重写；它们落到 `android.*`/`java.*` 的语义由我们负责。Room + SQLite 已跑真实 F-Droid 建库 |
| **`android.media` / `android.net` / 其它平台 API** | MediaPlayer/Recorder/Codec/Extractor/AudioTrack/AudioRecord/SoundPool/MediaSession、Connectivity/Wifi、Bluetooth/Telephony/Nfc/Location/Usb/Print/Accounts、Camera2 | 大部分 auto-stub；媒体/相机/蓝牙列第二/三优先后期，Linux 宿主后端优先（ALSA/Pulse、V4L2、BlueZ 按需） |
| **`android.webkit`** | WebView/WebViewClient/WebChromeClient/WebSettings/JavascriptInterface/evaluateJavascript/AssetLoader/CookieManager/JS 桥 | 当前空 stub；**当前阶段不移植完整 Chromium**，保持 stub/最小降级，后续再评审 |
| **`android.opengl` / `android.vulkan` / `android.renderscript`** | GLSurfaceView、EGL/GLES 兼容层、Vulkan 原生接口、RenderScript 降级 | 未实现；Flutter/游戏/相机滤镜需要，按需在 Linux 宿主补 |

---

## 3. 现代框架兼容路径（Linux-first）

| 框架 | APK 里实际跑的东西 | 我们已有 | 必须补的 | 优先级 |
|---|---|---|---|---|
| **Jetpack Compose** | 全 Kotlin/DEX（Compose+M3+lifecycle/viewmodel/navigation/room/paging…），通常无 `.so` | DEX VM、Compose 1.7.5 closure、软件渲染、Choreographer、生命周期、StateFlow/协程、资源、Room/SQLite | 真实 API 语义（列表/动画/文本 shaping/IME/Dialog/Insets/无障碍）、androidx 配套库行为、图片解码/网络、性能 | **P0** |
| **Views / AppCompat / Material** | Kotlin/Java DEX + AppCompat/Material/RecyclerView/ConstraintLayout 等纯 DEX | View 基础、inflate、主题、生命周期、资源 | 完整控件/动画/对话框/菜单/RecyclerView/滚动/软键盘/Insets/状态保存、Fragment 事务、VectorDrawable/shape/selector | **P0** |
| **Flutter** | `classes.dex`（embedding+插件）+ `libflutter.so`（C++ engine + Dart VM/AOT）+ 插件 `.so` + `flutter_assets` | DEX 层插件可在 VM 跑 | **不移植 Flutter engine**；Linux 宿主上加载 APK 自带 Android `.so` 需 ELF/JNI/bionic 兼容层：engine `libflutter.so` + `libapp.so` + 插件、`FlutterJNI` native 符号、`ANativeWindow`+EGL/Vulkan/Skia、TextInputChannel、MethodChannel→Java 走 VM、`System.loadLibrary`、assets 读取 | **P2**（先建原生 ABI 层） |
| **React Native** | `classes.dex`（RN Java/Kotlin + JS bundle + 原生模块）+ `libhermes.so`/`libjsc.so` + `libreactnativejni.so`/Fabric/Yoga `.so` | RN Java/Kotlin 层与 JS bundle 可直接跑 | 同上原生兼容层：加载 APK 自带 `.so`、JNI/JS bridge 调用链、Hermes/JSC、Yoga/Fabric、SoLoader；不移植引擎 | **P2** |
| **WebView / Capacitor / Cordova** | 应用壳 DEX + 系统 WebView 引擎 | 应用壳 DEX 可跑 | **暂不立项**：不移植完整 Chromium；`android.webkit` 先 stub/最小降级。以后若要做，再单独评审“在 Linux 宿主复用系统级 Web 引擎或裁剪移植”的路线 | **P3/暂缓** |
| **Electron** | Android 无 Electron；桌面 Electron 不属本计划 | — | Android 上等同 WebView/Capacitor；桌面 Electron 属 darwulator/easyos 桌面范畴 | 不在范围 |

关键结论：**P0 全是纯 DEX 路径（Compose/Views），靠补齐 `android.*`/`java.*`/图形/文本/服务/资源在 Linux 宿主上打出真实应用；Flutter/RN 不移植 C++ 引擎，而是加载 APK 自带 `.so` + 自写 ABI/JNI 兼容层；WebView/Chromium 暂缓。**

---

## 4. 可复用开源（不自写、不移植到 easyos）

- **构建/工具链（仅构建/测试期）**：`kotlinc` 2.0.21 + Compose compiler plugin、`aapt2`、`d8`/`r8`、`apksigner`/`bundletool`（测试 split APK）、`adb`（真机/模拟器 oracle）。
- **纯语言 DEX（vendor）**：kotlin-stdlib、kotlinx-coroutines/flow/serialization/immutable、androidx（Compose runtime/ui/foundation/material3/animation/navigation/lifecycle/viewmodel/savedstate/activity/fragment/recyclerview/constraintlayout/coordinatorlayout/appcompat/material/room runtime/paging/workmanager/core/datastore）、OkHttp/Retrofit/Gson/Moshi/Coil/Glide。
- **Linux 宿主预编译 C/C++ 基础设施（薄 Rust FFI，允许）**：SQLite、HarfBuzz、ICU、FreeType、zlib/libpng/libjpeg-turbo/libwebp/giflib、OpenSSL 或 BoringSSL/nghttp2/libcurl、FFmpeg/libvpx/opus/vorbis/flac、Vulkan/Mesa lavapipe（按需）、Skia（按需）、libunwind/libc++（按需）、Media3 native。
- **不引入**：AOSP 平台二进制（linker64、bionic、libart、framework.jar、boot.art、hwui、system_server、SurfaceFlinger、AOSP 模拟器镜像）只做 oracle；不复制/链接 OpenJDK/libcore。
- **当前不做**：把 Chromium/Flutter engine/Hermes/JSC/RN C++ 桥等第三方 C++ 引擎移植成 easyos 原生组件；WebView 引擎暂不立项。
- **不可复用专有资产**：GMS/Play 服务、Google 专有字体/emoji（用开源 Noto/DejaVu 替代）、官方主题/图标素材（开源 Material Icons 或自建）——会出现“兼容但非像素一致”。

---

## 5. 可明确排除或降级

- **暂缓/不立项**：完整 Chromium/WebView 引擎（`android.webkit` stub/最小降级）、easyos 上的第三方 C++ 引擎移植、32 位 ABI（只做 x86_64）。
- **Google Play 服务/GMS**：Play Billing、Play Integrity/SafetyNet、FCM 推送、Google Sign-In、Google Maps、ML Kit 云端、Crashlytics 云端、Play Store 客户端、Play App Signing 校验。
- **云服务/DRM/硬件绑定**：Widevine、硬件密钥证明、厂商推送/系统 SDK、联网授权、依赖云端账号的应用逻辑。
- **旧/遗留**：ART 特定行为细节、Dalvik 旧格式、RenderScript（降级）、旧 `android.support.*`（只做必要兼容）、非标准 ABI。
- **边界/按需 stub 或后期**：Camera2/MediaCodec/蓝牙/打印/多屏、完整无障碍/TalkBack、系统级权限/自定义 Launcher、AppWidget（后期可做基础宿主）。

---

## 6. 工作量排序（Linux-first）

1. **P0（纯 DEX 现代应用：Compose + Views/AppCompat/Material）**
   - Linux 宿主显示/输入前端（可配置分辨率、窗口、软键盘/IME）；
   - 文本 shaping（HarfBuzz+ICU）、图片编解码、VectorDrawable/shape/selector；
   - 完整 View/RecyclerView/Animation/Dialog/Popup/WindowInsets/软键盘、Fragment/ViewModel/SavedState/Room/Navigation/Paging；
   - ActivityResult/Broadcast/ContentProvider/JobScheduler/Connectivity/DownloadManager/FileProvider；
   - 真实 HTTPS 网络（`java.net`/TLS/OkHttp）、存储与 SQLite 稳定、性能（baseline JIT 或更强解释器）；
   - 验收：10–20 个无 `.so` 的真实开源 APK（F-Droid、Fossify 系列、新闻/RSS/笔记/天气等）建立“启动→主界面正确→核心交互→网络/数据库持久化”corpus 回归。
2. **P2（原生 `.so` 兼容层 + Flutter / React Native，Linux 宿主优先）**
   - ELF64 loader / JNI 全套 / bionic 兼容符号 / `System.loadLibrary` / pthread/TLS / EGL+ANativeWindow / AAssetManager；
   - 先用自写 NDK 测试 `.so` 验收，再加载 APK 自带 `libflutter.so`/`libhermes.so` 跑 Flutter/RN hello 与真实应用；
   - 不移植引擎；同步按需补 Linux 宿主音频/媒体/图形后端。
3. **P3/暂缓（WebView/混合应用、系统深度集成、easyos 后端适配）**
   - WebView 引擎路线另行评审；AppWidget、通知渠道扩展、WorkManager 系统调度、下载/分享、无障碍、打印、蓝牙/相机/位置等按需；
   - 把我们自写的 Rust/Kotlin 代码重新适配到 easyos `Host` 后端（不做第三方 C++ 移植）。
4. **持续项**：真实 app 符号/行为清单驱动；每个新 API 配回归 + 真实 APK smoke；性能内存。

体量判断：**`java.*` Rust 类库 + Kotlin `android.*` 框架 + 图形/文本语义 + 系统服务 + 资源** 是持续大头（对应 darwulator 的 AppKit+SwiftUI）；**原生 ELF/JNI/bionic 兼容层** 是第二大的“必须但一次性”工程（类似 Mach-O/dyld/ObjC runtime），只服务 APK 自带 `.so`，不做引擎移植；WebView/Chromium 明确暂缓。

---

## 7. 阶段里程碑与验收口径（Linux-first）

| 里程碑 | 内容 | 可测验收 |
|---|---|---|
| M0（当前→收尾） | F-Droid 迁移完成进入主界面；清理 debug；现有 host/easyos 回归 + F-Droid/Fossify 渲染 | F-Droid 不再停在迁移页；`user_version=14` 且 `DatabaseOpenState` 触发 UI；回归全绿 |
| M1（Linux 宿主基础） | 可配置分辨率/窗口、HarfBuzz+ICU shaping、图片解码、VectorDrawable/shape/selector、RecyclerView/Fragment/Animation/Dialog/Insets/软键盘最小集 | Linux 上 5 个无 `.so` 真实 APK 主界面 + 滚动/点击/返回 + 截图对比通过 |
| M2（Compose 真实链路） | Material3/Navigation/Paging/Coil/Room + 文本/动画/Lazy/IME；真实 HTTPS 网络 | F-Droid 可刷新索引并展示应用列表；Compose corpus（3–5 个）通过 |
| M3（网络/存储/系统服务） | OkHttp/TLS、Broadcast/ContentProvider/JobScheduler/DownloadManager/FileProvider、APK 签名校验/split APK | 联网/下载/分享/后台任务 smoke 通过；split APK 安装启动 |
| M4（原生 ABI 层，Linux 宿主） | ELF64 loader + JNI + bionic 兼容符号 + `System.loadLibrary` + EGL/ANativeWindow/AAsset | 自写 NDK 测试 `.so`（JNI 字段/方法/线程/异常）通过；`dlopen` 插件通过 |
| M5（Flutter / RN，Linux 宿主） | 加载 APK 自带 `libflutter.so`/RN `.so` 并打通 JNI/JS 桥（不移植引擎） | Flutter hello + 1 个真实 Flutter 应用渲染与交互；RN hello（Hermes 或 JSC）+ 1 个真实 RN 应用 |
| M6（暂缓项评审） | WebView 引擎路线、easyos 后端适配、系统深度集成 | 单独评审结论；不默认立项 |

---

## 8. 已确认的决策（2026-12-24 审核通过）

以下 5 点均已确认：
1. **Linux-first 目标确认**：P0 验收环境就是 Linux 宿主上的 `apkrun`（真实文件/SQLite/网络/显示），easyos 仅保留接口、不阻塞当前开发。
2. **图形/文本用 Linux 预编译库**：Linux 宿主上允许用系统/预编译的 HarfBuzz、ICU、FreeType、Skia、libpng/jpeg/webp 等通过薄 Rust FFI 接入（不自写 C/C++、不移植到 easyos）。
3. **Flutter/RN 原生 `.so`**：按“加载 APK 自带 Android `.so` + 我们自写 ELF/JNI/bionic 兼容层（仅 Linux 宿主）”走，不移植第三方引擎，放 P2。
4. **WebView**：当前阶段明确保持 stub/最小降级、不移植 Chromium。
5. **应用语料**：先以 F-Droid/Fossify + 10–20 个无 `.so` 的 FOSS 应用打实 P0（Compose/Views），随后再做 Flutter/RN。

---

## 9. 原始待确认问题（已全部确认，保留存档）

1. **Linux-first 目标确认**：P0 的验收环境就是 Linux 宿主上的 `apkrun`（真实文件/SQLite/网络/显示），easyos 仅保留接口、不阻塞当前开发，是否如此？
2. **图形/文本用 Linux 预编译库**：Linux 宿主上是否允许用系统/预编译的 HarfBuzz、ICU、FreeType、Skia、libpng/jpeg/webp 等通过薄 Rust FFI 接入（不自写 C/C++、不移植到 easyos）？还是希望先用我们自己的软件光栅器/字体继续顶？
3. **Flutter/RN 的原生 `.so`**：按“加载 APK 自带 Android `.so` + 我们自写 ELF/JNI/bionic 兼容层（仅 Linux 宿主）”走，不移植第三方引擎，是否同意？时间上放在 P2（P0 纯 DEX 打实之后）？
4. **WebView**：当前阶段明确保持 stub/最小降级、不移植 Chromium，是否确认？
5. **应用语料**：先以 F-Droid/Fossify + 10–20 个无 `.so` 的 FOSS 应用打实 P0（Compose/Views），随后再做 Flutter/RN，是否同意？


---

## 8. ABI 符号对齐计划（借鉴 darwulator P25+）

详见 [docs/ANDROID_ABI_ALIGNMENT_PLAN.md](ANDROID_ABI_ALIGNMENT_PLAN.md)：
以 Android SDK 35 的 `data/api-versions.xml` 为契约（6480 类 / 48666 方法 / 31098 字段），
用 `tools/abi/gap_scan.py` 对真实 APK 做静态引用扫描 + 运行期缺口 dump（`ANDR_STUB_DUMP`），
并以 `tests/abi/symbol_baseline.json.gz` 做回归门禁（`bash tools/abi/check_symbols.sh`）。
当前基线：11 个真实 FOSS APK，静态缺口 358 类 / 2724 方法 / 213 字段，运行期缺口 160 方法 / 35 类。
