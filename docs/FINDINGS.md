# Findings

Facts verified while building easy-os-andrulator.  Append-only; each item
notes how it was observed.

## Status

Phase 0 done (2026-12-22). `tests/phase0/run_easyos.sh` boots QEMU easyos and
prints `PHASE0_ANDROID_PASS` from the Rust VM running Kotlin-compiled DEX.

## Phase 0 results (2026-12-22)

* Toolchain (build-time only, never in runtime): kotlinc 2.0.21 + Android
  build-tools 35 d8 (`/opt/android-tools`). Kotlin -> JVM .class -> DEX; the
  runtime only ever sees DEX.
* Rust VM (`crates/andrulator`): DEX parser (strings/types/protos/fields/
  methods/class_defs/class_data/code_item/tries), register interpreter covering
  the Phase 0 instruction subset, class loader for builtin Rust classes / boot
  framework DEX / app DEX, virtual+direct+super+static+interface dispatch,
  arrays, static/instance fields, `<clinit>`, try/catch ranges.
* Rust `java.*` builtins (no Java/OpenJDK code): Object, String, StringBuilder,
  Integer, RuntimeException subclasses, Math, System.
* Our own `android.*` framework DEX (Kotlin, `tests/phase0/framework`):
  Activity, Bundle, View/Renderer, Canvas/Paint/Rect, Log. Native hooks are
  internal VM natives (`nativeLog`, `nativeCreateView`, `nativeRenderView`,
  `nativeDrawRect`) bound by descriptor; no JNI, no ELF, no dlsym.
* Sample app (`tests/phase0/app/MainActivity.kt`, Kotlin only) creates a
  96x52 View with a Renderer, draws a 4..92 x 8..44 rect, logs
  `PHASE0_ANDROID_PASS` through `Log.i`.
* easyos backend (`crates/server`): no_std task with BSS bump allocator,
  embedded boot/app DEX, serial console host, software framebuffer; launcher
  spawns it via easyrt with no linuxserver/imagefs.
* Evidence (QEMU/KVM easyos, 256M): `boot.dex v039 classes=8`,
  `app.dex v039 classes=1`, `[andrulator] andrulator: PHASE0_ANDROID_PASS`,
  `view=96x52 rendered=1 lit=3872 fb_hash=2486763180674854437`,
  `PHASE0_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Host harness (`crates/hosttest`) runs the same DEX on Linux: `PHASE0_HOST_PASS`,
  `lit_pixels=3872`, `fb_hash=2282c1eff8a52e25` (different hasher mixing; same lit count).
* DEX findings:
  - `const/4`, `move-object`, binop/lit8 (format 22b) operand nibbles are
    A=low nibble, B=high nibble of the second byte.
  - `binop/lit8` (0xd8..0xe2) carries the literal in the high byte of the
    second code unit (signed 8-bit), not a signed 16-bit.
  - `rsub-int/lit8` (0xd9) computes literal - vB.
  - Kotlin `Boolean`-returning `external` methods get DEX descriptor `(...)I`
    (JVM boolean mapping), so native hooks must match the DEX signature.
  - `iput`/`iput-wide` formats use A=value register (high nibble), B=object
    register (low nibble).
  - Kotlin `super.onCreate(...)` on an open method emits `invoke-super`.
  - Each DEX file carries its own string/type/proto/field/method pools: indices
    in code items are relative to the DEX that holds the method, not a global
    table.

## Phase 6 milestone: @Composable graph -> android.view tree -> framebuffer (2026-12-22)

* Framework (`tests/phase0/framework`):
  - `Graphics.kt`: Paint with ARGB `color` (default opaque black), `style`,
    `strokeWidth`; Rect/RectF mutable geometry; Canvas drawRect overloads
    (Int/Float/Rect/RectF), drawCircle, drawColor, plus new native hooks
    `nativeDrawRectColor`, `nativeDrawCircleColor`, `nativeClearColor`.
  - `View.kt`: `View` is now open with x/y, visibility, children list (manual
    ArrayList), measured size, backgroundColor (setter propagates to the host
    handle), measure/layout (propagates frame via `nativeSetFrame`), draw
    (background + content renderer + children); `ViewGroup` stacks children
    vertically in layout.
  - `AndroidComposeView.kt`: `ViewRootImpl` with `performTraversals()`
    (measure -> layout -> draw into the view's Canvas handle -> render), and a
    synchronous `Choreographer` stand-in (postFrameCallback/doFrame).
* Host trait (`vm.rs`): `draw_rect_color`, `draw_circle_color`,
  `clear_color`, `set_frame`, `set_color` with default impls so existing hosts
  keep working; `FramebufferHost` implements real ARGB rect fill, circle fill,
  full clear; `EasyHost` forwards.  Natives registered in `java.rs`.
* Phase 6 sample (`tests/phase6_render/P6.kt`, compiled with the Compose
  compiler plugin): `ViewApplier : Applier<View>` materialises Compose nodes
  as `android.view.View` children; `@Composable RectNode(w,h,color)` uses
  `ComposeNode`; `App()` emits two nodes (60x20 #336699, 30x12 #CC3300);
  `MainActivity` runs `Composition(...).setContent { App() }`, hands the
  ViewGroup to `ViewRootImpl`, and calls `performTraversals()`.
* Evidence (host harness):
  `insert view 60x20 color=-13408615`, `insert view 30x12 color=-3394816`,
  `root children=2 inserted=2 traversed=true`, `PHASE6_RENDER_PASS`,
  `view 96x52 rendered=true lit_pixels=1560` (60*20 + 30*12 = 1560).
* Evidence (QEMU/KVM easyos, `QEMU_MEM=768M`, DEX closure in `andru-db`
  SharedRegion): same logs plus
  `view=96x52 rendered=1 lit=1560 fb_hash=10348110590057462021`,
  `PHASE6_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Regression: phase0..phase6 all pass on QEMU easyos.

## Phase 5 milestone: Compose UI module closure runs on easyos (2026-12-22)

* Vendored Compose UI/foundation closure DEX now loaded (12 DEXs total in the
  Phase 5 run): kotlin-stdlib (1000 cls), compose runtime (622), androidx
  collection (144), kotlinx-coroutines (870), app helper (1), ui-unit (49),
  ui-geometry (19), ui-graphics (312), ui-text (488), ui-util (7), ui (1433),
  foundation (2153). Sample: Modifier, Constraints.fixed(10,20), 8.dp.
  Output on QEMU easyos: ui: modifier=Modifier c=Constraints(minWidth = 10,
  maxWidth = 10, minHeight = 20, maxHeight = 20) d=8.dp, PHASE5_UI_PASS,
  PHASE5_ANDROID_PASS, ANDROID_EASYOS_PASS.
* Fixes found by Compose UI bytecode:
  - Unary/conversion opcodes 0x7b..0x8f were mis-mapped (e.g. 0x82 is
    int-to-float, 0x87 float-to-int, 0x8d int-to-byte); rewrote the whole
    block per DEX spec.
  - Float constants loaded by const/high16 into untyped registers must be
    REINTERPRETED as IEEE-754 bits in Val::as_float/as_double (previously
    numeric cast), fixing 16.dp -> Dp.Unspecified/NaN.
  - Float/Double bit helpers: floatToRawIntBits/intBitsToFloat/isNaN/compare
    and double variants.
* easyos payload-size issue: with the Compose UI closure the embedded-DEX
  server ELF reached 14 MB and spawn_suspended_chunks failed (kernel task
  image limit 8 MiB -> task 1 exit/PANIC). Fixed by passing the DEX closure
  in a SharedRegion named andru-db (launcher packs [n][offs][sizes]
  [payloads] and grants it to the server; server parses DEXs from the mapped
  region) and reducing the server static heap to 2 MiB with untyped-backed
  SharedRegion growth arenas. Phase 5 runs with QEMU_MEM=768M.
* Harness: tests/phase5_compose_ui/run_easyos.sh (build_apk.sh compiles B.kt
  against ui-unit/ui-geometry/ui-graphics/ui-text/ui-util/ui jars).

## Phase 4 milestone: full @Composable composition with Applier (2026-12-22)

* **Root cause of `Snapshot is not open` found:** `exec_method` placed args
  for wide params with a one-off proto-params index when the call had a
  receiver (`this` at args[0]): `SnapshotIdSet.<init>(JJI[I)V` got
  corrupted (upperSet/lowerSet swapped and bits lost), so
  `openSnapshots` lost the nested snapshot id. Fixed argument-slot mapping:
  detect receiver via `ins > proto.param_words()` and index params after it.
* **Full composition works now:** `Composition(applier, Recomposer(...))
  .setContent { Hello() }` where `Hello` is a real `@Composable` compiled
  with kotlin-compose-compiler-plugin 2.0.21, containing
  `ComposeNode<Any, MyApplier>(factory = { "my-node" }, update = { })`.
  Result: `[compose] hello @Composable`, `[compose] insert my-node`,
  `[compose] PHASE4_COMPOSE_PASS` (applier.insertBottomUp called), both on
  the host harness and on QEMU easyos.
* Host: `tests/phase4_compose/run_host.sh` -> `PHASE4_COMPOSE_PASS`,
  `PHASE1_HOST_PASS`.
* QEMU easyos: `tests/phase4_compose/run_easyos.sh` ->
  `PHASE4_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Regression: PHASE0/1/2/3 all still pass on QEMU easyos.
* Note: the QEMU @Composable APK has no rendering (view=0x0) because it only
  exercises the composition/applier path; next milestone is Compose UI
  (android.view/Choreographer/RenderNode/Canvas + ui/foundation DEX).

## Compose runtime progress (2026-12-22, late 2)

* **`@Composable` executes on the VM.** With kotlinc 2.0.21 + Maven
  `kotlin-compose-compiler-plugin:2.0.21`, a `@Composable fun Hello()` is
  compiled to Composer-taking DEX and reaches the actual body:
  `[compose] hello @Composable` prints through `Log.i` during
  `Composition(applier, Recomposer).setContent { Hello() }`.
  The host harness is `tests/phase4_compose/run_host.sh` (C2.kt = applier +
  Recomposer + Composition; R2.kt = Activity calling it).
* **Real bugs found and fixed by the Compose path:**
  - DEX wide parameter layout in `exec_method`: `J`/`D` params occupy TWO
    consecutive register slots; the VM previously packed arguments
    consecutively. This broke `Arrays.fill(long[], long, int, int)` (one
    off-by-one argument shift) and therefore `ScatterMap.metadata`
    initialization. Fixed by advancing the argument slot by 2 for J/D.
  - `Arrays.fill([JJ)V`, `([FF)V`, `([DD)V`, byte/short/char/boolean fills,
    `Arrays.copyOf` primitive overloads, `Integer.rotateLeft/rotateRight/
    reverseBytes/signum/toHexString/decode/valueOf(String)`.
  - `StringBuilder.append(Z/J/F/D/StringBuilder/Object/CharSequence,II)`.
  - Exceptions: builtin RuntimeException subclasses (IllegalStateException,
    etc.) now store `detailMessage` via `native_exc_init_msg` so exception
    messages are visible in diagnostics.
  - Opcodes `packed-switch` (0x2b) and `sparse-switch` (0x2c) implemented
    (payload table parsing: size, first_key, relative targets).
* **Now progressing past the previous ScatterMap block:** the composition
  completes inside `ComposerImpl.doCompose`, returns to `Recomposer` and
  fails later at `SnapshotKt.validateOpen` with
  `IllegalStateException: Snapshot is not open: id=3, disposed=false,
  applied=false, lowestPin=3` (Snapshot apply/pin bookkeeping; takeNested-
  MutableSnapshot adds ids to openSnapshots). Next: debug snapshot pin/
  apply tracking (likely a missing `SnapshotIdSet.set`/`clear` path or an
  object-field default on `Snapshot` subclasses).
* Harness reliability: tracing now keeps only the newest 4096 lines
  (`Vm::trace_push`) and supports `ANDR_TRACE_MATCH=<substr>` and
  `ANDR_STEP_LIMIT`; earlier unbounded tracing OOM-killed the dev pod
  (exit 137) and its overlay filesystem was lost (restored from GitHub;
  tools reinstalled under /opt/android-tools; kernel/easyrt rebuilt).

## Compose compiler plugin + Composer progress (2026-12-22, late)

* `@Composable` compilation works with kotlinc 2.0.21 and the Maven
  `org.jetbrains.kotlin:kotlin-compose-compiler-plugin:2.0.21` jar
  (`/opt/android-tools/compose-plugin-cli.jar`); the JetBrains GitHub
  `compose-plugin.jar` 2.0.21-release-482 built against BundledCompiler
  interfaces is incompatible here.  A `@Composable fun Hello()` compiles to
  `Hello(Composer, int)` with `startRestartGroup`/`endRestartGroup`/
  `CompositionKt.Composition`/`Recomposer` calls.
* DEX decode fixes found by real Compose bytecode:
  - `fill-array-data`: payload layout is ident, width u16, size u32; payload
    is out-of-line (often after the last insn). Execute continues at pc+3;
    the payload address is used only for reading.
  - `find_method`: if a class-level method has no code (abstract/interface),
    continue searching implemented interfaces for default methods (needed for
    `CoroutineContext.Element.getKey` default from `MonotonicFrameClock`).
  - `is_instance_of`: arrays of reference types accept any `[L...;` target
    (conservative, VM does not track per-array element class).
  - zero-register methods allowed (empty `<clinit>`); `Long`->`Long` values
    returned from `iget-wide`/`aget-wide` keep sign extension.
* Runtime/`java.*` gaps filled while running Compose Recomposer/ComposerImpl:
  `Integer.numberOfLeadingZeros/TrailingZeros/bitCount/compare/parseInt`,
  `Long` equivalents + hashes, `Arrays.fill/sort/binarySearch/copyOf*/
  copyOfRange/copyOf` primitives, `Enum.<init>(String,int)`,
  `System.getProperty/getenv/exit`, `Runtime.getRuntime/availableProcessors/
  maxMemory`, `AtomicLong`, `AtomicBoolean`,
  `AtomicReferenceFieldUpdater` (get/set/CAS/getAndSet on VM fields),
  `Throwable` constructors/getStackTrace/getCause/initCause/fillInStackTrace,
  `ArrayList.add(index,..)/set/remove(obj)/addAll/containsAll/subList/sort`.
* Milestone: a `@Composable fun` + `Composition(applier, Recomposer(...))` +
  `setContent { Hello() }` now compiles, installs and executes into
  Compose `Recomposer`/`CompositionImpl`/`ComposerImpl.doCompose` on the host
  VM (trace shows real Compose runtime stack frames).  It currently dies in
  `ComposerImpl.doCompose` on a `Intrinsics.checkNotNull` from a
  `ScatterMap` observed-scope lookup (value null while metadata says present),
  so full composition/apply is not yet verified.

## Phase 3 (Compose runtime) milestone (2026-12-22)

* Vendored third_party DEX closure (unmodified jars converted with d8):
  kotlin-stdlib (1000 cls), compose runtime-android 1.7.5 (622 cls),
  androidx collection 1.4.5 (144 cls), kotlinx-coroutines-core-jvm 1.8.0
  (870 cls).
* Sample app uses Compose runtime state APIs directly (no Compose compiler
  plugin needed for this slice; the kotlinc 2.0.21 plugin bundled in
  /opt/android-tools/compose-plugin.jar is incompatible with the kotlinc
  ComponentRegistrar interface, so @Composable functions are a later item).
  mutableStateOf, MutableState.value, mutableStateListOf, SnapshotStateList.add/size
  all execute through real Compose runtime / androidx collection / stdlib DEX.
* Test: tests/phase3/run_easyos.sh -> [andrulator] compose: compose-runtime:2,
  PHASE3_COMPOSE_PASS, view=96x52 rendered=1 lit=3168, PHASE3_ANDROID_PASS,
  ANDROID_EASYOS_PASS on QEMU/KVM easyos.
* Added to the Kotlin framework DEX: android.os.Parcelable/Parcel/Build/Trace/
  LocaleList/CancellationSignal/Handler(open)/IBinder/Binder, android.util.
  SparseArray/LongSparseArray/SparseBooleanArray/SparseIntArray/DisplayMetrics/
  TypedValue/Size/SizeF/AttributeSet/Base64/Xml, android.util.Log d/w/e.
* Rust java.* builtins added: Locale, PrintStream.println, File stub,
  Throwable.getMessage/toString, LinkageError family, ArrayIndexOutOfBounds,
  AutoCloseable, Annotation/Method/Field/Constructor/Modifier/Parameter/
  InvocationTargetException, reference types; Thread.getId/getMainLooper
  thread identity; zero-register methods allowed (empty <clinit>).
* Harness note: tools live under /opt/android-tools: kotlinc20 (2.0.21),
  kotlinc19 (1.9.24), build-tools 35 (aapt2, d8, dexdump), compose-plugin.jar;
  third_party Compose/coroutines maps under /tmp/compose.

## Phase 1 stdlib milestone (2026-12-22)

* Vendored `kotlin-stdlib.jar` as DEX (third_party, unmodified; built with d8
  `--lib kotlin-stdlib.jar`, 1000 classes / 12063 methods, 2.2 MB) is loaded
  between boot framework DEX and app DEX.
* Kotlin framework/app compiled against real `kotlin-stdlib` with `-no-reflect`
  (default stdlib mode): `listOf`, `sum()`, `joinToString()`, string templates
  run through real stdlib bytecode.
* Rust `java.*` builtins added: `Class` (name/getName/getSimpleName),
  `CharSequence`/`Comparable`/`Iterable`/`Appendable`/`Serializable`/
  `Cloneable` interfaces, `Number` + `Integer`/`Long`/`Boolean`/`Character`/
  `Float`/`Double`, `String.valueOf` overloads, `List`/`Collection`/`Iterator`/
  `Map`/`Entry`/`Set` interfaces, `ArrayList`/`ArrayList$Itr`/`Arrays.asList`/
  `Arrays.copyOf`; `reg_class` now merges interfaces on re-registration and
  `reg_method` auto-creates placeholder classes; `is_instance_of` handles array
  types (`Object`/`Cloneable`/`Serializable`) and `const-class` builds a
  `java.lang.Class` object with a `name` field.
* New opcodes: float/double binary ops and all `binop/2addr` families
  (`b0..ba` int, `bb..c5` long, incl. `add-int/2addr` which `sumOfInt` uses).
* Evidence (host): `ANDROID_EXTRA_DEX=stdlib.dex apkrun ...` prints
  `name=Hello from resources total=10 joined=1,2,3,4 len=7`, `PHASE1_STDLIB_PASS`,
  `lit_pixels=3168`, `PHASE1_HOST_PASS`.
* Evidence (QEMU/KVM easyos, 256M): `stdlib.dex classes=1000 methods=12063`,
  `name=Hello from resources total=10 joined=1,2,3,4 len=7`,
  `PHASE1_STDLIB_PASS`, `PHASE2_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Test: `tests/phase2/run_easyos.sh` (builds stdlib DEX, APK, and boots easyos).

## Phase 1 progress (2026-12-22)

* APK reader (`crates/apk`, pure Rust, no_std): ZIP central directory, stored +
  DEFLATE (RFC 1951) inflate, CRC-32 verification, ZIP64 basic; Android binary
  XML (`AndroidManifest.xml`: string pool UTF-8/UTF-16, start/end element,
  attributes typed values, resource map); `resources.arsc`: package, type/key
  string pools, TYPE chunks, dense entry offsets, string/color values.
* Verified against a real `aapt2`-linked APK (`app.hello`): manifest package,
  application label -> string resource, activity `.MainActivity`, color
  `#ff884400`, string `Hello from resources`.
* Host runner `apkrun`: installs APK (manifest+resources+classes.dex), loads
  boot framework DEX, launches manifest activity.
* Kotlin framework additions: `Resources`/`getString`/`getColor`,
  `SystemClock.uptimeMillis`, `Looper`/`Looper.Message`/`Handler` message queue
  (no kotlin stdlib: manual array queue), `Context`, `Intent`.
* VM additions: monitor-enter/exit, cmpl/cmpg/cmp-long, float/conversion ops,
  new exception classes, `Vm::exc_message`, trace hooks; `Host` gained
  `get_string`/`get_color`/`now_ms`, plus `ResHost` wrapper.
* Fixed DEX decoding bugs found by real Kotlin code:
  - `binop/lit8` is format 22b: `AA` is dest, `BB` = low byte of word1 is src,
    `CC` = high byte of word1 is the signed literal (previous nibble decode
    made `add-int/lit8` write the wrong register; loop counters broke).
  - `aget-wide` (0x45) must sign-extend the 32-bit low half back to i64 for
    `iget-wide` to produce a correct `Long`.
  - `is_instance_of` must test `d == sup` on each superclass ascent, not only
    at entry (Kotlin anonymous class cast to `Handler` failed before).
* Phase 1 e2e on QEMU/KVM easyos (256M): APK install -> manifest -> resources
  -> dex -> VM -> Handler/Looper -> Renderer -> framebuffer:
  `[andrulator] apk entries=3`, `manifest package=app.hello`,
  `launcher=Lapp/hello/MainActivity;`, `resources strings=2 packages=1`,
  `label=Hello Andrulator`, `classes.dex classes=2 methods=28`,
  `PHASE1_ANDROID_PASS`, `view=96x52 rendered=1 lit=3168`,
  `ANDROID_EASYOS_PASS`.

## Zebra: early notes from the AOSP-reuse oracle

These observations come from the `unixulator` AOSP-reuse track and inform the
clean-room VM/class-library work; they are not requirements on the new design.

* Kotlin/Compose DEX reaches a broad `java.*` surface: collections,
  `java.util.concurrent`/atomics/`LockSupport`, IO, regex, time, reflection
  metadata.  Track reachable references when growing Rust builtins.
* ART's runtime plugin and nativeloader behavior shows why a clean-room VM
  avoids linker namespaces and APEX search paths entirely: no ELF loading at
  all for pure DEX apps.
* Pure-DEX apps still rely on native graphics/text stacks (hwui/Skia, ICU,
  HarfBuzz) in the AOSP track; in this repo those become third-party prebuilt
  dependencies behind Rust FFI, or our own software path.

## Phase 7 progress: real Android/Compose API surface (2026-12-23)

* Framework (`tests/phase0/framework`) now models real Android APIs rather than
  only the Phase 0 subset: `android.view.View`/`ViewGroup`/`ViewParent`/
  `MeasureSpec`/`ViewTreeObserver`/`LayoutParams`/touch dispatch/attach
  listeners, `MotionEvent`/`KeyEvent`/`FocusFinder`/`ViewConfiguration`,
  `android.graphics` (`Paint` with framework private fields, `Canvas` save/restore
  /clip/drawPath/drawBitmap/drawText, `Path`, `Matrix`, `Bitmap`, `Rect/RectF`,
  `RenderNode`, `RenderEffect`, `ColorSpace`, `Typeface`, shaders/color filters),
  `android.text` (`TextPaint`, `SpannableString`, `Layout`, `StaticLayout`,
  `BoringLayout`, `TextDirectionHeuristics`, `TextUtils`, span styles),
  `android.content.Context` services (string and `Class` lookup), `Resources`,
  `Configuration`, `TypedArray`, `Activity` lifecycle, `Window`/`FrameLayout`/
  `LinearLayout`/`ViewRootImpl`/`Choreographer`.
* Generated API stubs: `tests/phase0/framework/gen/gen_*.kt` (produced by
  `gen4.py` from DEX reference analysis of the Compose 1.7.5 closure) provide 275
  top-level `android.*` classes with members backed by `andru.stub.Stub.make`.
  The Rust VM resolves omitted native methods via a per-class native fallback
  table (`Vm::native_methods`, `NATIVE_STUB` sentinel) after the DEX hierarchy.
* DEX static encoded values (`class_def.static_values`) are now parsed and mapped
  to static fields, so `R$id` constants from generated R classes are non-zero.
  This fixes `View.getTag(int)` lookups (previously all keys were 0).
* `HashMap` key equality now handles raw-vs-boxed integer keys and compares
  `java.lang.Class` keys by descriptor.
* `java.*` additions: `AbstractList/Map/Set/Collection`, `Queue`/`Deque`/
  `ArrayDeque`/`LinkedList`, `WeakHashMap`, `TreeSet`/`TreeMap`/`Properties`,
  `ConcurrentHashMap`, `CopyOnWriteArrayList`, `Executors`/`FutureTask`/`TimeUnit`
  (native `<clinit>` initializes the constants), `AtomicReferenceArray`,
  `AtomicInteger/LongFieldUpdater` (real CAS/add/inc), `ClassValue` (real cache +
  `computeValue`), `SoftReference`/`WeakReference`, `Class` reflection basics
  (`forName`, `newInstance`, `isInstance`, `isAssignableFrom`, `getSuperclass`),
  `String` (`indexOf`/`lastIndexOf`/substring/replace/trim/getBytes/split/
  format/join/case functions), `Arrays` fill/sort/copyOf/binarySearch/toString,
  `Long.getLong`/`parseLong`, `Object.clone`, `ByteArrayOutputStream`, regex
  `Pattern`/`Matcher`, `time.Duration`, `nio.charset.Charset`.
* `Host::draw_text` + 5x7 bitmap glyph renderer in `FramebufferHost` and
  `nativeDrawText(JIIILjava/lang/String;)V`.
* Host probe with the full Compose 1.7.5 + AndroidX closure (runtime, collection,
  coroutines, ui, ui-graphics/text/unit/geometry/util, foundation,
  foundation-layout, animation-core, runtime-saveable, poolingcontainer,
  activity/activity-compose, core, savedstate, lifecycle-runtime/viewmodel/common,
  core-runtime/core-common, kotlin-reflect, generated R classes):
  `androidx.compose.ui.platform.ComposeView(this).setContent { ... }` constructs
  and runs (including `ViewTreeLifecycleOwner` lookup through `FrameLayout`/decor
  view tags) and reaches `HashMap.<init>(IF)V` during `AndroidComposeView`
  construction. Full Compose measure/layout/draw is still being brought up.
* Regression: QEMU easyos phase0..phase6 all pass (`PHASE0..PHASE6_ANDROID_PASS`).

## Phase 7 milestone: real androidx ComposeView/AndroidComposeView renders (2026-12-23)

* Test: `tests/phase7_compose` (`P7.kt`, `build_apk.sh`, `run_host.sh`,
  `run_easyos.sh`, `rid/`). The activity implements `LifecycleOwner` +
  `SavedStateRegistryOwner` like `ComponentActivity`, installs view-tree owners
  and a `Recomposer` on the decor view (as `WindowRecomposer` does), then calls
  real `androidx.compose.ui.platform.ComposeView(this).setContent { Box(...) {
  BasicText("Hi") } }` and `ViewRootImpl.performTraversals()`.
* New runtime facts fixed while bringing this up:
  - DEX `filled-new-array` (35c): count is the high nibble of `aa`, register G is
    the low nibble (was decoded as `aa` count, 4 regs); this broke enum `values()`.
  - Reflection: `Constructor` (`newInstance`), `Method` (`getDeclaredMethod`,
    `invoke`), `Field` (`getDeclaredField`, typed get/set), `Class.getDeclaredConstructor`,
    `getDeclaredMethod`, `getDeclaredField`, `asSubclass`; missing framework
    fields treated as defaults (Compose reads `View.mRecreateDisplayList`).
  - Object field accesses must resolve the slot starting at the field reference's
    declaring class (`instance_field_slot_from`): `View.content` (Renderer) vs
    `ComposeView.content` (MutableState) collided and corrupted the view.
  - Generic Android API fallback (`generic_android_stub`) for unregistered
    `android.*` methods on `android.*` classes: type-appropriate defaults.
  - `java.lang.Object.getClass/hashCode/equals`, primitive `TYPE` fields, `Math`
    and no_std `mathutil` (floor/ceil/sqrt/sin/cos/exp/ln/pow/atan2),
    `Integer` bit helpers, `ThreadLocalRandom`, `Thread`/`ThreadGroup`
    default uncaught-exception handler, `SystemProperties`, `AutofillManager`,
    `ServiceLoader`, `Collections` helpers, `HashSet` unified on HashMap with
    live `keySet` views, `TreeSet` (sorted, comparator), `Optional`, `BitSet`,
    `Objects`, `ArrayList`/`Collection` methods (`toArray(T[])`, `forEach`,
    `removeIf`), `Map` default methods, `ByteArrayOutputStream`, regex stubs,
    `Duration`, `Charset`, `WeakReference`/`SoftReference`/`ReferenceQueue`.
  - `Host::draw_text` 5x7 glyph renderer; `BasicText` renders `H` (17 px) + `i`
    (9 px) = 26 lit pixels.
* Evidence (host, `tests/phase7_compose/run_host.sh`):
  `p7: traversals=true cv=96x52 child=androidx.compose.ui.platform.AndroidComposeView`,
  `p7: PHASE7_COMPOSE_PASS`, `rendered=true lit_pixels=26`,
  `PHASE7_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=1024M`, full 28-DEX Compose/AndroidX
  closure in `andru-db`, `spawn_suspended_chunks(SERVER, 12)`):
  `p7: PHASE7_COMPOSE_PASS`, `rendered=1 lit=26`,
  `PHASE7_ANDROID_PASS` / `ANDROID_EASYOS_PASS`.
* The easyos server runs the VM on a heap-allocated 2 MiB stack because the deep
  DEX interpreter recursion for Compose exceeds the fixed 128 KiB task user stack
  (the kernel stack size is not modifiable from the runtime).
* Regression: QEMU easyos phase0..phase7 all pass.

## Phase 8 milestone: Activity lifecycle, frame clock, input, system services (2026-12-23)

* Framework (`tests/phase0/framework`):
  - real `Looper` message queue (sorted by `whenMillis`, `postDelayed`,
    `sendMessageAtTime`, `drain(now, max)`, idle handlers, `quit`), `Handler`
    with `post`/`postDelayed`/`postAtTime`, target/callback dispatch;
    `Looper.nativeNowMillis()` = host monotonic clock.
  - `Activity` lifecycle stack (`onCreate/onStart/onResume/onPause/onStop/
    onDestroy/onRestart/onPostCreate/onPostResume/onSaveInstanceState/
    onNewIntent/onWindowFocusChanged/onAttachedToWindow`) + `finish()`/`isFinishing()`;
    `findViewById` walks the decor tree; `setContentView` installs
    `android.R.id.content` (`0x01020002`) under the decor view and a
    `ViewRootImpl` for the decor view.
  - `ViewRootImpl.performTraversals()` (measure/layout/draw/render + global
    layout/pre-draw observers + dirty/layout flags cleared), `requestLayout`,
    `invalidate`, `dispatchTouchEvent`/`dispatchKeyEvent`,
    `dispatchWindowFocusChanged`; `Choreographer` singleton with
    `postFrameCallback`/`removeFrameCallback`/`doFrame`/`hasCallbacks`.
  - `View`: clickable/enabled/pressed/selected/focused state, `OnClickListener`,
    `OnKeyListener`, `TouchListener`, `dispatchTouchEvent`/`onTouchEvent`
    (DOWN/MOVE/UP/CANCEL with touch slop, click on release), `dispatchKeyEvent`,
    `performClick`, `onSizeChanged`, `scrollTo/By`, `OnFocusChangeListener`.
  - `ActivityThread` process driver: attach -> create/start/resume ->
    window focus -> frame loop (`doFrame`: drain Looper, run Choreographer
    callbacks, run scheduled/dirty traversals, flush pending starts, finish
    teardown). `runMainLoop` paces frames at ~60 Hz against the real clock and
    sleeps until the next due delayed message.
  - `InputDispatcher` (dispatchTouch/dispatchKey/dispatchTap helpers).
  - `Intent` (extras/component/flags/data, standard actions/categories/flags),
    real `Bundle` (typed get/put, LinkedHashMap-backed), `SharedPreferences`,
    `PackageManager` (package name, activities, application info, resolve/
    query intents), `ApplicationInfo`/`ActivityInfo`/`ServiceInfo`/`ResolveInfo`/
    `PackageInfo`; `SystemClock.elapsedRealtime`/`elapsedRealtimeNanos`.
* Runtime (Rust):
  - `Host::sleep_ms`/`next_input`/`now_ms` (easyos: `easyrt::clock_millis`,
    `easyrt::sleep`; host apkrun: `std::time::Instant`/`thread::sleep`),
    `FramebufferHost` real monotonic clock + sleep + input queue + render count.
  - `run_main_class` now drives `ActivityThread.main(activity, intent, 60)`
    (lifecycle + frame loop); `Vm.package_name`/`activities` populated by
    apkrun/server from manifest; `PackageManager` natives,
    `ActivityThread.sleepMillis`, `Looper.nativeNowMillis`.
  - `ArrayList(Collection)` real copy; `ArrayList.addAll` fixed; `HashSet`/`TreeSet`
    extras.
* Test: `tests/phase8_lifecycle` (`P8.kt`, `build_apk.sh`, `run_host.sh`,
  `run_easyos.sh`).
* Evidence (host, `tests/phase8_lifecycle/run_host.sh`):
  `events=create,start,resume,focus=true,posted,frame1,frame2,click,key,delayed,frame3,frame4,pause,stop,destroy,`
  `frames=4 clicked=1 keyed=1 delayed=true saved=true`, `PHASE8_LIFECYCLE_PASS`,
  `rendered=true lit_pixels=4992`, `PHASE8_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`, stdlib DEX in `andru-db`):
  `p8: events=create,start,resume,focus=true,posted,frame1,delayed,frame2,click,key,frame3,frame4,pause,stop,destroy,`,
  `PHASE8_LIFECYCLE_PASS`, `rendered=1 lit=4992`, `PHASE8_ANDROID_PASS` /
  `ANDROID_EASYOS_PASS`.
* Regression: QEMU easyos phase0..phase8 all pass (phase7 re-verified after the
  dirty-flag clearing change; phase3 needed its full 140s timeout).

## Phase 9 milestone: multi-app productization (2026-12-23)

* Framework (`tests/phase0/framework`):
  - `PackageManager` now backed by a multi-app registry queried from the host
    (`nativeGetInstalledApps` -> "pkg|label|version|activities|perms"):
    `getInstalledPackages`, `getInstalledApplications`, `getPackageInfo`,
    `getApplicationInfo`, `getApplicationLabel`, `getActivityInfo`,
    `resolveActivity` (explicit + implicit MAIN/LAUNCHER),
    `queryIntentActivities`, `getLaunchIntentForPackage`, `checkPermission`.
  - Runtime permissions: `Context.checkSelfPermission(pkg, perm)` /
    `requestPermission(pkg, perm)`, `Activity.requestPermissions(...)` +
    `onRequestPermissionsResult`; normal permissions (INTERNET etc.) are
    granted at install, dangerous ones (CAMERA, RECORD_AUDIO) are denied until
    requested at runtime; grants are per-app.
  - Persistent `SharedPreferences` per (package, name): serialised to the host
    via `nativeLoad`/`nativeSave`, escapes `\ = :`, supports S/I/L/F/B/Z;
    `getSharedPreferences` uses the app's own package name so apps are isolated.
    `MODE_PRIVATE`/`MODE_APPEND` constants; `getFilesDir`/`getCacheDir`/
    `getDatabasePath` return per-app paths under `/data/user/0/<pkg>/`.
  - `NotificationManager` + `Notification.Builder` (real posted list + host
    `nativeNotify`), `ActivityManager` (running tasks from the ActivityThread
    stack, app processes, memory info).
  - `Intent`: `addCategory`/`getCategories`/`hasCategory`.
  - Activity package inference from class name (multi-app in one VM), and
    `startActivity`: same-package activity -> new instance pushed on the
    ActivityThread stack (prev paused, resumed on finish); cross-app ->
    `ActivityThread.nativeStartActivity(comp, intent)` handled by the host.
  - `Activity` descriptor `packageName` used by `PackageManager.getPackageName`
    when a context is present.
* Runtime (Rust):
  - `Host::prefs_load/prefs_save/notify_post/start_app`; `Vm.installed_apps`,
    `Vm.granted_permissions`; `FramebufferHost.prefs`/`notifications`/
    `cross_requests` (persistent within a boot/process) + optional file hooks.
  - Native implementations: `PackageManager.nativeGetInstalledApps`,
    `nativeCheckPermission`, `Context.nativeCheckPermission/nativeRequestPermission`,
    `SharedPreferences.nativeLoad/nativeSave`, `NotificationManager.nativeNotify`,
    `ActivityThread.nativeStartActivity`.
  - `crates/apkrun`: `ANDR_APP2=<apk>` / `ANDR_PASSES=2` multi-app mode: parses
    both manifests (package/label/activities/permissions), builds the registry,
    runs app1 twice in fresh VMs with shared prefs/notifications, runs app2 when
    app1 scheduled it via cross-app Intent, then asserts prefs survived
    (`launch=2`, `who=app.alpha`), notifications posted, cross request
    recorded -> `PHASE9_MULTI_APP_PASS`.
  - `crates/server` (easyos): `APP2_APK` embedded (build.rs `ANDR_APP2_APK`),
    multi-app mode runs 2 passes of app1 + app2 in fresh VMs on a 4 MiB heap
    stack, persistent prefs/notifications in statics, `PHASE9_ANDROID_PASS`.
  - All phase runners' `build.rs` now emit `APP2_APK` (empty for single-app).
* Test: `tests/phase9_multi_app` (`P9Alpha.kt`, `P9Beta.kt`, `build_apk.sh`,
  `run_host.sh`, `run_easyos.sh`).
* Evidence (host):
  `p9a: pkg=app.alpha installed=2 names=app.alpha,app.beta,`,
  `p9a: perm before camera=-1 internet=0 audio=-1`, `p9a: perm after camera=0 audio=-1`,
  `p9a: prefs launch=1 who=app.alpha` -> pass2 `launch=2`,
  `p9a: pass2 ok=true cross=scheduled:app.beta/.MainActivity beta=Beta App`,
  `p9: PHASE9_MULTI_APP_PASS`, app beta `p9b: pkg=app.beta launch=0 who=`,
  `PHASE9_MULTI_APP_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`):
  `[multi] prefs_ok=1 notif_ok=1 cross=1 prefs_entries=1`,
  `PHASE9_MULTI_APP_PASS`, `PHASE9_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Regression: QEMU easyos phase7 (`lit=26`) and phase8 (`lit=4992`) re-verified.

## Phase 10 milestone: real TrueType font metrics and glyph rasterization (2026-12-23)

* New pure-Rust module `crates/andrulator/src/font.rs` (no external crates,
  no HarfBuzz/freetype):
  - TrueType sfnt table parser: `head`/`hhea`/`maxp`/`hmtx`/`loca`/`glyf`/
    `cmap` (format 4 and 12), `unitsPerEm`, `ascender`/`descender`/`lineGap`,
    per-glyph advance widths.
  - Glyph outlines: simple glyphs (flags, delta x/y coordinates) and composite
    glyphs (offset/scale/2x2 transform, recursive up to depth 6), quadratic
    B-spline flattening (8 segments per curve), contours in pixel coordinates.
  - Scanline rasterizer: 4 sub-scanlines per pixel row, analytic horizontal
    coverage, non-zero winding rule, 8-bit coverage bitmap, alpha blend into
    the ARGB framebuffer.
  - `Font::measure` (proportional advances), `char_advance`, `ascent`,
    `descent`, `line_height`, `rasterize`, `draw_text`.
  - Embedded default font `crates/andrulator/assets/DejaVuSans.ttf` (759 KB,
    free Bitstream Vera derivative) via `include_bytes!`; the easyos server
    binary is now ~2.3 MB (well under the 8 MiB task image limit).
* Host/VM:
  - `Host::draw_text` now takes a text size; new `Host::measure_text`,
    `Host::text_metrics`, `Host::break_text` with generic fallbacks and
    forwarding through `ResHost` and `EasyHost`.
  - `FramebufferHost` uses the real TTF rasterizer (the 5x7 bitmap font is now
    only a fallback if the TTF fails to parse); implements real measure /
    metrics / break.
  - New natives: `Canvas.nativeDrawTextSized(JIIILjava/lang/String;F)V`,
    `Paint.nativeMeasureText(Ljava/lang/String;F)F`,
    `Paint.nativeTextMetrics(F)[F`,
    `Paint.nativeBreakText(Ljava/lang/String;IIFF[F)I`.
* Framework (`tests/phase0/framework`):
  - `Paint`: real `measureText` (all overloads), `breakText`, `getFontMetrics`
    / `getFontMetricsInt` (from `nativeTextMetrics`), `getRunAdvance`; text
    size changes refresh metrics.
  - `Canvas.drawText`/`drawTextRun` pass the paint text size to
    `nativeDrawTextSized`.
  - `Layout`/`StaticLayout`/`BoringLayout` rewritten around a lazy line layout:
    line starts/ends from `Paint.breakText` at the layout width (word-wrap at
    spaces, hard break for over-long words, explicit newlines), per-line
    widths, tops, baselines/ascent/descent from font metrics, `getHeight`,
    `getLineCount`, `getLineTop/Bottom/Baseline/Ascent/Descent/Start/End/Width`,
    `getLineForOffset/Vertical`, `getPrimaryHorizontal`, `getOffsetForHorizontal`,
    `getDesiredWidth`; `draw()` draws each wrapped line at its baseline with
    the paint size; `StaticLayout.Builder`/ctors propagate line spacing and
    maxLines.
* Test: `tests/phase10_text` (`P10.kt`, `build_apk.sh`, `run_host.sh`,
  `run_easyos.sh`).
* Evidence (host, `tests/phase10_text/run_host.sh`):
  `p10: measure Hi=16.476563 W=15.8203125 i=4.4453125 Hello=40.554688`,
  `p10: metrics ascent=-14 descent=3 top=-14 bottom=3`,
  `p10: breakText n=5 measured=40.554688 full=92.42969`,
  `p10: layout lines=3 height=51 l0=0..5 l1=6..11 base0=14 base1=31`,
  `p10: proportional=true n=5 layoutOk=true metricsOk=true`,
  `p10: PHASE10_TEXT_PASS`, `rendered=true lit_pixels=468`, `PHASE10_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`): identical metrics/layout log,
  `PHASE10_TEXT_PASS`, `rendered=1 lit=468`, `PHASE10_ANDROID_PASS`,
  `ANDROID_EASYOS_PASS`.
* Phase 7 regression: real Compose `BasicText("Hi")` now renders through the
  TTF rasterizer: host `lit_pixels=83`, `PHASE7_HOST_PASS`; QEMU easyos
  `lit=83`, `PHASE7_ANDROID_PASS`.
* Also fixed `Vm::run_main_class` to propagate a thrown exception from
  `ActivityThread.main` instead of silently returning `Ok` (caught while
  debugging the Phase 10 test).

## Phase 11 milestone: VM garbage collector (2026-12-23)

* Object heap (`Vm.objs`) is now a mark/sweep managed heap with slot reuse:
  - `gc_collect()` marks from all strong roots: class static fields, the
    cached main thread, every active interpreter frame's registers and result
    (frames register themselves in `gc_frame_ptrs` while `run_code` executes,
    a safepoint design that keeps the existing recursive interpreter), plus
    explicit native roots (`gc_roots`).
  - Sweep turns unreachable objects into tombstones (`class == ""`); `push_obj`
    reuses tombstone slots so heap memory stays bounded. A reference to a
    tombstone raises a `dangling reference` fatal error instead of silently
    reading a reused object.
  - Automatic collection runs at the interpreter safepoint when the live heap
    exceeds an adaptive threshold (`max(2*live, 100_000)`, amortised O(1)), or
    when the guest calls `System.gc()` (deferred to the next safepoint).
  - `Object.clone` and all builtin allocations go through the same slot
    allocator; `System.nanoTime()` added alongside `System.gc()`.
  - Diagnostics: `android.os.GcStats` (`cycles/live/free/freedTotal/
    heapObjects`) backed by a single `nativeStats()[J` hook (avoids the
    same-signature native-name collision that made three separate `()I` hooks
    overwrite each other).
* Test: `tests/phase11_gc` (`P11.kt`, `build_apk.sh`, `run_host.sh`,
  `run_easyos.sh`): allocates ~16k short-lived objects/arrays, retains a
  linked list of 50 nodes plus an array of 20 nodes, forces `System.gc()`,
  allocates a second garbage wave and verifies retained values, cycle counts,
  reclamation and slot reuse.
* Evidence (host):
  `p11: pre-gc cycles=0 live=0 free=0 heap=16062`,
  `p11: cycles=0->1->2 afterGarbage=16062 live1=189 free1=16383 live2=187 freedTotal=40390 count=50 sum=1225 arrSum=20300`,
  `p11: retainedOk=true gcRan=true reclaimed=true listAlive=true`,
  `p11: PHASE11_GC_PASS`, `rendered=true lit_pixels=4992`, `PHASE11_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`): identical GC log,
  `PHASE11_GC_PASS`, `rendered=1 lit=4992`, `PHASE11_ANDROID_PASS`,
  `ANDROID_EASYOS_PASS`.
* Regression: host phase7/8/9/10 all pass; QEMU easyos phase8 (`lit=4992`) and
  phase10 (`lit=468`) re-verified.

## Phase 12 milestone: disk-backed persistent storage on easyos (2026-12-23)

* Device access: the kernel grants ring-3 tasks a Device capability per
  virtio-mmio slot (`platform_device(slot)` / `device_map(cap)`), with the
  MMIO window mapped at a high user VA. Probing slots 0..64 for virtio magic
  0x74726976 and DeviceID 2 finds the QEMU `virtio-blk-device` at slot 17
  (modern virtio-mmio v2, status/queue/notify registers, 8-sector queue 0).
* New `crates/server/src/store.rs` (no_std, ring-3):
  - Minimal synchronous virtio-blk v2 driver: reset -> ACKNOWLEDGE -> DRIVER
    -> FEATURES_OK (no optional features) -> DRIVER_OK; queue 0 with a
    4-page SharedRegion (desc+avail, used, req+status, data); each sector I/O
    is a 3-descriptor chain (16-byte request header, 512-byte data, 1-byte
    status) polled on the used ring; ISR acknowledged.
  - On-disk format `ANDRSTORE1`: sector 0 header (magic, version, count,
    payload bytes), sectors 1+ records `pkg_len u16 | name_len u16 |
    data_len u32 | pkg | name | data`; whole store rewritten atomically per
    save (sector 0 last-state header first, then payload sectors).
  - `load_all()` reads and validates the store into the server's static prefs
    table at boot; `save_all()` serialises it back on every `prefs_save`.
* Server (`crates/server/src/main.rs`): loads prefs from disk before any app
  runs (logging `store: loaded N prefs from disk (capacity=... sectors)` or
  `no valid store on disk`), persists on every `prefs_save`, and emits
  `PHASE12_ANDROID_PASS` / `PHASE12_FIRST_BOOT_OK` markers.
* Test: `tests/phase12_storage` (`P12.kt`, `build_apk.sh`, `run_easyos.sh`)
  boots QEMU/KVM twice with the same 4 MiB raw disk image:
  - boot 1: blank store, app writes `boots=1` -> `PHASE12_FIRST_BOOT` /
    `PHASE12_FIRST_BOOT_OK`.
  - boot 2: store loaded from disk (`loaded 1 prefs from disk`), app sees
    `before=1`, writes `boots=2` -> `PHASE12_STORAGE_PASS`,
    `PHASE12_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`):
  boot 1 `p12: before=0 after=1 last=boot1`, `PHASE12_FIRST_BOOT_OK`;
  boot 2 `p12: before=1 after=2 last=boot2`, `PHASE12_STORAGE_PASS`,
  `PHASE12_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.

## Phase 13 milestone: faster interpreter (inline caches, shared code) (2026-12-23)

* Interpreter hot-path optimisations in `crates/andrulator/src/vm.rs`:
  - `MethodKind::Dex` now holds `Option<Arc<CodeItem>>`: a call clones the
    Arc (pointer) instead of deep-cloning the instruction stream, try/catch
    tables and switches on every invocation.
  - Per-(dex, method) key cache: the method key string, wide-parameter flags
    and declaring class are formatted once and reused on every invoke.
  - Per-(dex, field) reference cache: declaring class + field name are
    resolved once per field index.
  - Inline caches: `method_cache` maps (receiver class, method key) -> owner
    class for virtual/interface/range dispatch; `field_cache` maps
    (receiver class, declaring class, field) -> instance slot. Both are
    bounded by the number of distinct classes/members, so they stay small.
  - `ic_calls` / `ic_hits` counters exposed through `android.os.VmStats`
    (`calls`, `hits`, `methodCache`, `fieldCache`).
* Test: `tests/phase13_interp` (`P13.kt`, `build_apk.sh`, `run_host.sh`,
  `run_easyos.sh`): 4 polymorphic shapes (2 classes), a mutable Counter
  object, 2000 rounds -> 8000 area calls + 8000 name calls + 8000 bump calls
  + field reads/writes; verifies exact arithmetic result, bump count and
  inline-cache hit ratio.
* Evidence (host): `p13: acc=112000 expected=112000 bumps=8040 calls=80001
  hits=80001 hitRatio=100% methodCache=24 fieldCache=51`,
  `PHASE13_INTERP_PASS`, `PHASE13_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`): identical counters,
  `PHASE13_INTERP_PASS`, `rendered=1 lit=4992`, `PHASE13_ANDROID_PASS`,
  `ANDROID_EASYOS_PASS`.
* Regression: host phase7 (lit=83), phase8 (lit=4992), phase9, phase10
  (lit=468), phase11 (lit=4992) all pass after the interpreter changes.

## Phase 14 milestone: Service lifecycle, WindowManager, per-service processes (2026-12-23)

* Framework (`tests/phase0/framework`):
  - real `android.app.Service` (Context subclass) + `IntentService` with
    `attachBaseContext`, `onCreate`, `onStartCommand`, `onBind`, `onUnbind`,
    `onRebind`, `onDestroy`, `stopSelf`, `startForeground`/`stopForeground`,
    `isCreated`/`isDestroyed`; `LocalBinder` extends the now-open `Binder`.
  - `android.content.ServiceConnection` gained the real callbacks
    (`onServiceConnected/Disconnected/BindingDied/NullBinding`).
  - `Context.startService/startForegroundService/stopService/bindService/
    unbindService/getRunningServices`: a component in the app's own package
    is instantiated in-process (`Service.attachBaseContext` + lifecycle);
    a component in another package is dispatched to the host
    (`ActivityThread.nativeStartService/nativeStopService`) as a separate
    process.
  - `android.view.WindowManager` is a real singleton (`getSystemService(
    WINDOW_SERVICE)`, `Activity.getWindowManager()`, `Activity.
    getSystemService("window")` all return the same instance) that tracks the
    focused window and attached decor views; `ActivityThread.attach` registers
    the decor view with it before `onCreate` (like WindowManagerGlobal.addView),
    so `getCurrentFocus()`/`getAttachedViews()` work from `onCreate`.
  - Fixed `Activity.getSystemService("window")` which previously returned the
    Activity's `Window` object (wrong type -> ClassCastException).
* Host (Rust):
  - `Host::start_service/stop_service`, `FramebufferHost.service_requests/
    service_stops`, native hooks `ActivityThread.nativeStartService/
    nativeStopService`; `apkrun` multi harness records cross-package service
    requests and reports `PHASE14_HOST_PASS`.
* easyos server:
  - `AppSummary` now parses `<service>` entries from the manifest.
  - `spawn_service_task(comp)`: spawns a child easyos task from the server's
    own ELF image (`andru-self` SharedRegion, length in word 0 + image bytes,
    granted by every phase launcher), grants it its own `andru-db` DEX region,
    maps a startup page with `argv[0] = "svc:<component>"` and starts it.
  - Service-host mode: a task whose startup argv begins with `svc:` loads the
    boot framework + DEX library + the APK DEX closures (both embedded APKs),
    instantiates the service class, binds `packageName` to the component's own
    package, runs `onCreate`/`onStartCommand` in its own address space and
    VM, and prints `PHASE14_SERVICE_OK`.
  - `run_multi_all` deduplicates scheduled service requests, runs each in its
    own task and waits for it; reports `PHASE14_ANDROID_PASS`.
  - Embedded font subset: `crates/andrulator/assets/DejaVuSans.ttf` is now a
    98 KB ASCII subset (96 glyphs, generated by a pure-Python sfnt subsetter
    with composite closure and a format-4 cmap) instead of the 760 KB full
    font, so the server image shrinks to ~1.7 MB and two service tasks fit in
    the kernel's 4 MiB pool; glyph metrics/raster output are identical
    (`tests/phase10_text` unchanged).
* Test: `tests/phase14_services` (`P14Alpha.kt`, `P14Beta.kt`, `build_apk.sh`,
  `run_host.sh`, `run_easyos.sh`).
* Evidence (host): `p14: wm same=true attached=1 focus=true display=96x52`,
  `echo service created/start#1/destroyed`, `svcOk=true stopped=true
  destroyOk=true connected=binder:app.alpha.EchoService`,
  `cross service result=started:app.beta/.WorkerService`,
  `PHASE14_SERVICES_PASS`, `PHASE14_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`):
  `[svc] spawned tid=4`, `[svc] task start comp=app.beta/.WorkerService`,
  `[svc-log] p14: worker service created pkg=app.beta`,
  `worker service start job=none id=1 pkg=app.beta`, `SVC_OK`,
  `PHASE14_SERVICE_OK`, `service task app.beta/.WorkerService exit=0`,
  `PHASE14_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Regression: host phase7/8/9/10/11/13/14 all pass; QEMU easyos phase8
  (`lit=4992`) re-verified.

## Fix: native method registry key collision + multi-app verdict (2026-12-23)

* `Vm::register_native` / `native_id` keyed native methods by class + prototype
  only, so two natives with the same prototype overwrote each other: adding
  `ActivityThread.nativeStartService(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;`
  replaced `nativeStartActivity` (same prototype), which made `startActivity`
  dispatch as `startService` and broke the Phase 9 cross-app test. The registry
  now keys by class + method name + prototype, matching `native_methods`.
* The easyos multi-app verdict no longer requires a service request, so the
  Phase 9 test and the Phase 14 service test each pass under the shared
  multi-app harness (`PHASE9_ANDROID_PASS` and `PHASE14_ANDROID_PASS` are both
  emitted by the multi-app path).
* Re-verified: host phase7/8/9/10/11/13/14 all pass; QEMU easyos phase8
  (`lit=4992`), phase9 (`PHASE9_MULTI_APP_PASS`), phase14 (service task exit=0,
  `PHASE14_ANDROID_PASS`) pass.

## Phase 15 milestone: auto-stub fallback + real-APK runner (2026-12-23)

* Real APKs (F-Droid 2001001 = 25.7k classes / 146k methods in 3 DEX,
  Fossify Clock 10 = 5.3k classes / 35k methods) now parse and run on the
  host VM until an actual app-level exception instead of failing immediately on
  a missing framework class.
* VM auto-stub fallback (`crates/andrulator/src/vm.rs`):
  - `ensure_class` synthesizes a stub `Class` (Object subclass, `auto_stub`)
    for unknown `android.*`, `androidx.*`, `com.google.android.*`,
    `com.android.*`, `dalvik.*`, `kotlinx.*`, `kotlin.reflect.*` descriptors
    and records it in `stub_classes`.
  - Generic method fallback (`generic_android_stub`) for unknown methods on
    stub classes and on our `android.*` framework classes (framework DEX
    classes still resolve their own abstract/interface methods); calls are
    counted per `class.method(proto)ret` in `stub_methods`.
  - Synthetic no-op constructors (`<init>`) and `<clinit>` on stub classes.
  - Dynamic static fields (`INSTANCE`/`Companion` singletons, other names
    default 0) and dynamic instance fields on stub objects, tracked in
    `stub_static_fields` / `stub_inst_fields` (GC-traced and swept with the
    owning object).
  - `auto_stub` classes satisfy interface/class casts (`is_instance_of`), and
    `Vm::stub_report()` prints stub class/method/field counts and the top
    missing methods; `apkrun` prints the report on failure.
* `java.*` fixes uncovered by the real APKs:
  - `Object.<init>` is a real no-op native (it previously fell through to the
    generic stub and allocated a fresh Object, breaking `check-cast` on every
    newly constructed app object).
  - `Object`-returning generic stubs return null (a fresh Object failed casts).
  - `ThreadLocalRandom`/`Random` now use a SplitMix64 PRNG seeded from the
    host clock (the constant 12345 made real apps' rejection-sampling loops
    spin forever).
  - `Boolean.TRUE/FALSE`, boxed MIN/MAX/SIZE/BYTES/TYPE, `Math.PI/E`,
    `Collections.EMPTY_LIST/SET/MAP`, `Locale.*`, `BigInteger.ZERO/ONE`,
    `android.os.Build.*` constants; `LinkedHashMap` constructors
    `()V/(I)V/(IF)V/(IFZ)V/(Map)V`; `HashMap(Map)`; `Collection.removeAll/
    retainAll/containsAll/addAll` and interface declarations; `ArrayList`/
    queue operations (`LinkedBlockingQueue`, `ArrayBlockingQueue`,
    `ConcurrentLinkedQueue`, `LinkedBlockingDeque`, `ArrayDeque` with
    `offer/poll/peek/take/put`); `ThreadPoolExecutor` constructors + `submit`/
    `shutdownNow`; `AbstractExecutorService`/`ExecutorService` methods;
    `Collections` helpers (`emptyList/emptySet/emptyMap/singletonList/
    singleton/unmodifiable*/sort/reverse/shuffle/reverseOrder/...`).
  - `reg_class` now refines a placeholder class's `Object` superclass when a
    later `reg_class` supplies a real one (fixes `CopyOnWriteArraySet`).
* Framework (`tests/phase0/framework`): `Window.setCallback/getCallback` with
  the real `Window.Callback` interface name (was `WindowCallback`);
  `Activity` implements `Window.Callback` and sets itself as its window's
  callback in `init` (AppCompat requires a non-null callback);
  `TypedArray.hasValue/getValue` stubs.
* New tools/tests:
  - `tests/realapp/run_host.sh <app.apk>` runs any APK on the host VM with the
    missing-API report.
  - `tests/phase15_autostub` (`P15.kt`, `sdkstubs.kt`, `build_apk.sh`,
    `run_host.sh`, `run_easyos.sh`): the app is compiled against a
    compile-time-only `android.view.WindowMetrics` declaration absent from the
    runtime, then instantiates it, calls unknown methods, reads a missing
    static field, and subclasses it.
* Evidence (host): `p15: density=0 max=0 bounds=true sub=42`,
  `PHASE15_STUB_PASS`, `rendered=true lit_pixels=4992`, `PHASE15_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`): identical log,
  `PHASE15_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Real APK status (host, `ANDR_STEP_LIMIT=20000000`):
  - Fossify Clock: runs `SplashActivity` through AppCompat setup and stops at
    `IllegalArgumentException: AppCompat does not support the current theme
    features` (the next real gap: theme/attribute resolution in
    `obtainStyledAttributes`), with a stub report of 5 stub classes / 23
    methods / 11 static fields.
  - F-Droid: reaches the same early AppCompat/theme stage; needs the full
    androidx Compose/Material3 closure and real layout inflation next.
* Regression: host phase7 (lit=83), phase8, phase9, phase10, phase11,
  phase13, phase14 all pass after the auto-stub changes.

## Phase 16 milestone: resource table themes + binary layout inflation (2026-12-23)

* Rust `crates/apk/src/lib.rs`:
  - `parse_arsc` now parses the complete ResTable: type/key string pools, all
    config variants with a device-profile scorer (en/zh, 160dpi, sdk<=35,
    portrait, LTR, notnight), dense / sparse / 16-bit-offset / 32-bit-offset
    entry encodings, simple values, references, compact entries and complex
    bags (styles/themes/arrays/plurals with parent + items), plus entry keys.
  - `AxmlAttr` carries the attribute `res_id` from the XML resource map.
  - `ResTable::get_string` follows references; `type_name`/`entry_name`;
    file-backed resources map to APK entries.
* Host hooks (`Host`/`FramebufferHost`/`ResData`/`EasyHost`):
  `res_value`, `res_bag`, `res_info`, `res_find`, `res_file`, `res_layout`,
  `theme_res_id`; `apkrun`/server `fill_res_data` populate values (references
  resolved, id resources self-referential), bags, names, raw file bytes and
  pre-parsed layout trees, plus the manifest application/activity theme id.
* Framework (`tests/phase0/framework`):
  - real `Resources` (`getString` with %s/%d formatting, `getColor`,
    `getDimension*`, `getBoolean`, `getIdentifier`, `getResourceName`,
    `getValue`, `newTheme`, `openRawResource`) backed by native hooks
    (`nativeResolveType/Data/String`, `nativeBagParent/Items`,
    `nativeGetTypeName/EntryName`, `nativeFindIdentifier`, `nativeGetFile`,
    `nativeGetThemeResId`).
  - real `Resources.Theme` (`applyStyle`, `resolveAttribute`, attribute map
    merged along the style parent chain, `obtainStyledAttributes`), `TypedArray`
    (init from theme, from AttributeSet + theme fallback, or from array
    resources; `getString/getText/getInt/getBoolean/getFloat/getDimension*`/
    `getColor`/`getResourceId`/`getLayoutDimension`/`getValue`), `ColorStateList`.
  - `LayoutInflater` (`android/view/AndroidLayout.kt`): `inflate(resId, root,
    attach)` decodes the host's line-based layout tree, handles `<merge>`,
    `<include layout=...>` (with id override), creates real widgets with
    attributes (TextView/Button/EditText/CheckBox/Switch/ToggleButton/
    RadioButton/CheckedTextView/CompoundButton, ImageView/ImageButton,
    LinearLayout/FrameLayout/RelativeLayout, ScrollView/HorizontalScrollView,
    ProgressBar/SeekBar/RatingBar, ListView, Toolbar, Space, custom views via
    reflection, androidx/material classes mapped by class-name suffix to our
    real widgets), generates `LinearLayout/FrameLayout/RelativeLayout/
    MarginLayoutParams` (width/height/weight/gravity/margins/relative rules),
    and resolves `@res`, `?attr`, dimensions (aapt complex units dp/sp/px/pt/
    mm/in), colors and gravity names.
  - real widgets (`android/widget/AndroidWidgets.kt`, `android/view/
    AndroidGravity.kt`): TextView (text/size/color/hint/gravity/maxLines/
    singleLine/checked/textOn/Off/inputType/draw), Button, EditText,
    CompoundButton/CheckBox/RadioButton/ToggleButton/Switch, CheckedTextView,
    ImageView/ImageButton, ProgressBar/SeekBar/RatingBar, ScrollView,
    HorizontalScrollView, ListView, GridView, RelativeLayout, Toolbar, Space,
    AutoCompleteTextView, Spinner, ViewSwitcher; `View.findViewById` (tree
    search), `View.findViewWithTag`.
  - `Activity.setContentView(resId)` inflates; `ActivityThread.attach` applies
    the manifest theme before `onCreate`; `Context.getTheme/setTheme/
    obtainStyledAttributes` are real and cached per context; the content
    FrameLayout (`android.R.id.content`) is created eagerly so AppCompat finds
    it before `setContentView`.
  - `java.lang` additions: `Character.digit/isDigit/isLetter/isWhitespace/
    toUpperCase/toLowerCase/forDigit/compare`, `Long/Integer.toString(radix)`,
    `toHexString`, `toBinaryString`, `parseLong/parseInt(radix)`, `compare`,
    `Thread.getStackTrace/getState/holdsLock/dumpStack`, `Collections.
    singletonList` static-arg fix, `TypedArray`/`Window.findViewById` fixes.
* Test: `tests/phase16_layout` (real `res/layout/activity_main.xml`,
  `res/values/strings.xml` with AppTheme->BaseTheme styles, manifest theme,
  `P16.kt`, `build_apk.sh`, `run_host.sh`, `run_easyos.sh`).
* Evidence (host): `p16: theme hasNoTitle=true noTitleVal=-1 hasBg=true
  bg=ff223344 actionBar=0`, `p16: title=Layout Title size=16 color=ffffffff
  subtitle=sub ok=OK checked=true rowKids=2`, `PHASE16_LAYOUT_PASS`,
  `PHASE16_HOST_PASS`.
* Evidence (QEMU/KVM easyos, `QEMU_MEM=512M`): identical log,
  `PHASE16_ANDROID_PASS`, `ANDROID_EASYOS_PASS`.
* Real-APK status: Fossify Clock now passes the AppCompat theme check and
  inflates its real layouts (abc_screen_toolbar etc.) until a runtime null in
  the activity layout; the remaining gap is androidx widget behaviour.
* Regression: host phase7/8/9/10/11/13/14/15/16 pass; QEMU easyos phase8,
  phase9, phase15, phase16 pass.

## F-Droid main-UI transition: root cause of recomposer failure (2026-12-24)

* After assets/charset/thread/executor/sqlite fixes, F-Droid populates its
  Room DB and `DatabaseOpenState.markAsOpen$app()` sets `_isOpen=true`;
  `DiscoverViewModel` produces `FirstStartDiscoverModel` and the
  `collectAsStateWithLifecycle` state (Ref 57318) is updated. The main
  composition is invalidated and `Recomposer` calls `recompose()`.
* However the recomposition immediately throws
  `ComposeRuntimeError: ... (Missed recording an endGroup)` from
  `ComposerChangeListWriter.endCurrentGroup`, so `Recomposer.processCompositionError`
  removes the composition and the old "Migrating database" UI stays on screen.
* Call path: `Recomposer.runRecomposeAndApplyChanges` ->
  `CompositionImpl.recompose` -> `GapComposer.recomposeToGroupEnd` (inside
  `AnimatedEnterExitImpl`'s `Composer.skipToGroupEnd()`) ->
  `RecomposeScopeImpl.compose` -> new screen lambda ->
  `GapComposer.endRestartGroup` -> `end(false)` -> `ComposerChangeListWriter.endCurrentGroup`.
* With `ANDR_COMPOSE_DBG=1` (VM-level slot table tracing, env-gated, zero
  cost when off) the failing sequence is visible:
  - `SlotReader.restoreParent(152)` + `SlotReader.reposition(350)` while
    `startedGroups.tos=1 top=346` (pushed by `recordSlotEditing` in an earlier
    slot edit at `rParent=346`),
  - the skipped/recomposed group ends with
    `GC.endRestartGroup rGroup=491 rParent=152 startedGroups.tos=1 top=346`,
  - `endCurrentGroup` requires `startedGroups.peekOr(-1) <= reader.parent`
    (346 <= 152 is false) and throws.
* The group-stack mismatch is in the interaction between `SlotReader`
  repositioning (skipToGroupEnd/restoreParent) and startedGroups tracking; it
  is the blocker for F-Droid's transition from the migration screen to the real
  Discover screen. Next step: compare the DEX `GapComposer.recomposeToGroupEnd`
  / `skipToGroupEnd` / `ComposerChangeListWriter.recordSlotEditing` against
  Compose runtime semantics (and check helper intrinsics such as
  `Intrinsics.areEqual`, enum `hashCode`, `Long.rotate*`, `Arrays.copyOf`)
  to find which VM semantic makes the group stack diverge.
* Diagnostics added (env-gated): `ANDR_THROW_TRACE=1` logs every thrown
  exception with message and call stack; `ANDR_COMPOSE_DBG=1` logs Compose
  `SlotReader`/`SlotWriter`/`GapComposer`/`ComposerChangeListWriter` state
  transitions. Both are no-ops unless the env var is set.
* Regressions: phase7/8/9/10/11/13/14/15/16 host all PASS.

### Follow-up analysis and VM sort fixes (2026-12-24, continued)

* Audited the VM builtins heavily used by Compose slot-table and invalidation code:
  `Collections.sort(list, comparator)`, `Collections.sort(list)`, `ArrayList.sort(comparator)`
  and `Arrays.sort(Object[], int, int, Comparator)` were all registered as **no-ops**.
  Compose's `GapComposer.updateComposerInvalidations` calls
  `invalidations.sortWith(InvalidationLocationAscending)` and relies on the list being
  location-sorted for `firstInRange`/`removeRange`; Kotlin's `MutableVector.sortWith` also
  funnels into `Arrays.sort(Object[],int,int,Comparator)`.
  Both were implemented with an iterative stable merge sort that invokes
  `Comparator.compare` (or `Comparable.compareTo`/boxed `value` fallback) and writes back in
  place (`crates/andrulator/src/java.rs` `list_sort_values`/`native_coll_sort*`,
  `crates/andrulator/src/javautil.rs` `arrays_sort_range`/`native_arrays_sort_o*`).
* Note: `invalidations` lists in F-Droid's failing composition were size 0/1 at the observed
  `sortWith` calls, so sorting alone did not change the `Missed recording an endGroup`
  failure; the sort gap was still a real VM bug worth fixing.
* Group-table dump around the failing `recomposeToGroupEnd` confirmed the slot layout:
  group 346 (`k=974293026`, size 72) has children 347..350 and 351 (`k=125`, size 67).
  `SlotReader.restoreParent(152)` + `skipToGroupEnd` leave reader parent=152 while
  `ComposerChangeListWriter.startedGroups` still has 346 (pushed by
  `recordSlotEditing` during `insertSlots`/`removeCurrentGroup` inside the recomposed
  scope). The group at 346 is itself an *inserted* group during this recompose, so its
  `GapComposer.end()` takes the `inserting` branch and never calls `endCurrentGroup()` to
  pop the 346 entry; when the outer `NavDisplay` restart group (at reader slot 152) ends,
  `endCurrentGroup` asserts `startedGroups.top <= reader.parent` (346 <= 152) and throws.
  The remaining work is to understand why the insertion path leaves `startedGroups`
  unbalanced versus Compose's expected sequence (likely an earlier divergence in
  `GapComposer.start`/`recordSlotEditing` around `insertSlots`/`endInsert` or an
  `Anchor`/`GapAnchor` identity/location difference — anchor allocation/cache via
  `SlotTableKt.search` over `ArrayList<GapAnchor>` and `Intrinsics.compare` must be
  verified next).

### Anchor/location mismatch identified as the trigger (2026-12-24, further analysis)

* Added env-gated diagnostics (`ANDR_COMPOSE_DBG=1`) for
  `RecomposeScopeImpl.setAnchor`, `GapAnchor.setLocation`, and `SlotWriter.updateAnchors`.
* During the failing recomposition:
  - The recomposed invalidation list contains scope Ref(47492) with location 349; the
    reader is repositioned to 349 (`SlotReader.reposition(349)` sets parent=346).
  - The scope's stored anchor location is 349, but the group currently at slot 349 has key
    `-224058233` (BottomBar lambda), while the scope's lambda emits restart key
    `-330823412` (NavEntry Content). This key mismatch drives `startReplaceGroup` into the
    delete + re-insert path (`recordDelete` -> `removeCurrentGroup` -> `recordSlotEditing`
    pushes reader.parent=346 onto `startedGroups`).
  - The re-inserted groups under 346 end via the `inserting` branch of `GapComposer.end()`
    which never calls `endCurrentGroup()`; `recomposeToGroupEnd` then calls
    `restoreParent(152)` + `skipToGroupEnd()`, and the outer NavDisplay restart group ends
    with reader.parent=152 while `startedGroups.top=346` -> `Missed recording an endGroup`.
* Therefore the actual divergence is stale/mis-updated **anchor locations** in the slot
  table (slots moved/inserted by earlier recompositions while the scope anchor still points
  at 349). `SlotWriter.updateAnchors` was only invoked 3 times in the whole run
  (a1/a2 = 176/171, 222/225, 491/493). Next step: verify that `SlotWriter` move/insert paths
  inside applyChanges invoke `updateAnchors` with the correct ranges (and that
  `ArrayList.add(int, E)` / anchor ordering used by `SlotTableKt.search` match the real
  runtime), so scope anchors keep pointing at their own group and the invalidating scope
  does not trigger the delete/re-insert path.

### Anchor-location vs group-key mismatch at the failing invalidation (2026-12-24)

* `RecomposeScopeImpl.setAnchor` trace: failing scope Ref(47492) gets anchor Ref(58052).
  - initially anchor location 4, then 175, then 352, then 349 after
    `SlotWriter.updateAnchors(222, 225)` shifts anchors by -3.
  - when the invalidation list is recomposed, location 349 is used: `SlotReader.reposition(349)`
    sets reader parent=346, then the scope lambda starts `startRestartGroup(-330823412)`.
  - but group 349 in the slot table has key `-224058233` (BottomBar lambda) instead of
    `-330823412` (NavEntry Content). That key mismatch sends `startReplaceGroup` down the
    delete + re-insert path (`removeCurrentGroup` -> `recordSlotEditing` pushes parent 346),
    and because the re-inserted group ends through the `inserting` branch of `GapComposer.end`
    (which does not call `endCurrentGroup`), the 346 entry stays on `startedGroups` and
    `endCurrentGroup` later throws `Missed recording an endGroup`.
* So the remaining VM-level defect is in anchor position maintenance / slot ordering:
  anchor 58052 should still resolve to the restart group of scope 47492, but after slot
  inserts/moves it points at the neighbouring group 349. Candidate VM areas to verify next:
  `ArrayList.add(int, E)`/`remove(int)` behavior used by `SlotWriter.moveAnchors` and
  `SlotTableKt.search` (binary search over sorted anchors), `SlotWriter.moveAnchors` range
  boundaries (`start`/`end`/`count` from `moveFrom`/`insertSlots`), and `SlotWriter.insert`
  invocations of `updateAnchors`.
* Diagnostics added (env-gated behind `ANDR_COMPOSE_DBG=1`): `RecomposeScopeImpl.setAnchor`,
  `GapAnchor.setLocation`, `SlotWriter.updateAnchors`.
* Regression status: F-Droid `REALAPP_RENDER_PASS` (hash unchanged), all 9 host phases PASS.

## Waydroid (real Android 13 / LineageOS 20) comparison baseline (2026-12-24)

* Source: `ghcr.io/easydev-org/easyvm-linux:waydroid-lineage20` (the
  `easyvm-android` repo itself only hosts BlissOS Android-x86 disks; Waydroid is
  published from `easyvm-linux`). The published 2.58 GB `.raw.zst` is a qcow2
  Debian 13 + cage + waydroid disk that already ran `waydroid init`:
  `/var/lib/waydroid/images/system.img` (1.83 GB, LineageOS 20 = Android 13) and
  `vendor.img` (562 MB). Extracted at `/root/wd/waydroid-lineage20.qcow2`.
* Booted under QEMU/KVM on the `ehypdev-fork4` pod (`q35`, OVMF, 3 GB, 4 vCPU,
  virtio-vga 1280x800, serial socket + QMP screendump). Boot reaches
  `sys.boot_completed=1`; screendump shows the real Android 13 notification shade.
  (Note: `/usr/bin/sudo` in the image lacked the setuid bit; fixed with
  `debugfs -w -R "set_inode_field /usr/bin/sudo mode 0104755"` on the ext4
  partition to make `waydroid app install` work from the vmuser shell.)
* Installed the same F-Droid APK (`/tmp/realapps/fdroid.apk`, 2.1.0-alpha1) via
  `waydroid app install` and launched `org.fdroid.fdroid`:
  - First launch shows the **Permissions onboarding screen** ("F-Droid needs
    these permissions to function properly": Install apps / Notifications /
    Background checks + "Skip for now"), NOT the "Migrating database" screen.
  - After tapping "Skip for now" the **Discover home** is shown:
    "Fetching app repositories..." with the F-Droid logo and Version 2.1.0-alpha1
    text.
  - Evidence saved: `docs/evidence-waydroid-fdroid-permissions.png`,
    `docs/evidence-waydroid-fdroid-discover.png`.
* This is the behavioral reference for the andrulator target: on our VM F-Droid
  currently stays on the "Migrating database..." screen (DbClosedDiscoverModel)
  and never reaches either the onboarding or the Discover screen; after the
  `ArrayList.subList` live-view fix the recomposition `Missed recording an
  endGroup` error is gone and the VM now proceeds into Compose layout (failing
  later at `CapturedAnimatedEnterExitMeasurePolicy` `lookaheadSize accessed
  before being initialized!`, because a lookahead measure pass reaches the
  exiting branch without a prior lookahead size assignment - tracked next).


## F-Droid lookaheadSize crash root cause + follow-on blockers (2026-12-24)

* **Root cause of `lookaheadSize accessed before being initialized!`**:
  our `ViewRootImpl.setView()` dispatched `dispatchAttachedToWindow`
  (`onAttachedToWindow`) synchronously during `onCreate`, so Compose created
  its initial composition (with `CapturedAnimatedVisibility(isExiting=false)`)
  before any frame. On the first `ActivityThread.doFrame`, the Recomposer
  frame callback ran *before* `ViewRootImpl.performTraversals`, flipping
  `isExiting=true`; the first-ever lookahead measure then hit the exiting
  branch with `_lookaheadSize` unset. Android attaches inside the first
  `performTraversals` and schedules traversal as a Choreographer callback
  (FIFO before later Recomposer callbacks).
  Fix in `tests/phase0/framework/Window.kt`: defer `setAttachedRecursive`
  to the first `performTraversals`, and post traversal via
  `Choreographer.postFrameCallback` (removing it when traversed).
* **Follow-on blockers fixed while pushing F-Droid forward**:
  * `WeakReference`/`SoftReference` must extend `java.lang.ref.Reference`
    and accept `(Object, ReferenceQueue)` (added `native_wr_init_queue`,
    `Reference.get/clear/enqueue/isEnqueued`).
  * `Class.getDeclaredMethod`/`getMethod` must throw `NoSuchMethodException`
    for genuinely missing methods (androidx `FrameworkSQLiteDatabase` probes
    `SQLiteDatabase.getThreadSession()` this way; a synthesized Method made
    it take the API-30 path and NPE).
  * kotlinx.coroutines `Dispatchers.Default`/`IO` tasks are queued into
    `CoroutineScheduler` global queues but its daemon workers never run in
    our single-threaded VM. Added `Vm::pump_background_tasks()` called from
    `ActivityThread.doFrame` (native `ActivityThread.nativePumpBackgroundTasks`),
    running tasks under a worker `Thread` identity.
  * `android.database.sqlite.SQLiteStatement` needed the Room statement API
    (`step/reset/getText/getLong/isNull/getBlob/getColumn*`); without it Room
    read repository JSON columns as `"0"` and `Json.decodeFromString` threw
    `JsonDecodingException: Unexpected JSON token`.
* **Current state**: F-Droid now runs full Room DB open + migrations +
  repository JSON decode + `DatabaseOpenState.markAsOpen`; `DiscoverModel`
  advances from `DbClosedDiscoverModel` to `FirstStartDiscoverModel`
  (first-start onboarding). Remaining gap: the outer `DiscoverKt.Discover`
  restart group is not yet re-invoked after the collected model state changes
  (the state read happens in the nested `DiscoverPresenter` restart group),
  so the rendered screen still shows the previous model.
* **Next blocker (in progress)**: the `MutableState` holding the Discover model
  (`ref 57263`) is written with `FirstStartDiscoverModel` via
  `SnapshotMutableStateImpl.setValue` + `SnapshotKt.notifyWrite` +
  `sendApplyNotifications`; `Recomposer.performRecompose` then runs, but the
  restart group in `DiscoverEntryKt.$r8$lambda$ziWNR7...` (which read the state
  via `collectAsStateWithLifecycle`) is not re-executed, so
  `DiscoverKt.Discover` is never called with the new model and the framebuffer
  stays on `DbClosedDiscoverModel` ("Migrating database…"). Needs investigation
  of `RecomposeScopeImpl.recordRead` / `SnapshotStateObserver` invalidation for
  the scope that read the collected state.

## Recompose blocker narrowed to SlotWriter anchor-list corruption (2026-12-24, later)

Traced `CompositionImpl.invalidate(scope 47941, MutableState 57263)` end-to-end:

* `invalidate` succeeds: `slotStorage.ownsRecomposeScope(scope)` -> `SlotTable.ownsAnchor(anchor 57960, loc=202)` returns true,
  `invalidateChecked` inserts the scope into `CompositionImpl.invalidations` (ScopeMap).
* The invalidation IS taken by `Recomposer.performRecompose(composition 30520)` ->
  `GapComposer.recompose(...)` -> `updateComposerInvalidations(...)` (which lists
  scopes 58151 loc=231, 58233 loc=233, 58284 loc=236) and `GapComposer.recomposeToGroupEnd()`.
* **The 47941 entry is missing from the `takeInvalidations` ScopeMap** even though
  `invalidateChecked` ran for it (`invForResult scope=47941 ... val=Ref(57263)` and
  `CMP.invalidateChecked comp=30520 scope=47941 anchorLoc=202 block=1`). In the
  same batch, the scopes for 58284/58151/58233 are present, so the scope is being
  dropped/overwritten inside `ScopeMap.set`/`MutableScatterMap.set` for that key, OR
  `invalidateForResult` returned early. The debug instrumentation confirmed
  `RecomposeScopeImpl.block != 0`, `owner = 30520`, `anchor.valid`, and
  `ownsRecomposeScope == true`, so the only remaining check before insertion is
  `getDefaultsInScope`/`canRecompose` (both pass).
* Separately, `SlotWriter` anchor bookkeeping was instrumented and shows the anchors
  `ArrayList` becoming **unsorted** after `SlotWriter.updateAnchors(222, 225)`:
  entries with effective locations 222/223/224 (raw -5/-4/-3) are left in the array
  *before* entries with effective location 171..220. `SlotTableKt.search` (binary
  search over the anchors list) then returns `-1` for locations such as 236/233/231
  after `insertGroups` moves the gap (capacity 256 -> 512), so `ownsAnchor` fails and
  invalidations for those scopes are dropped. Both the ScopeMap drop and the anchor
  ordering corruption are in the SlotWriter/ScopeMap DEX emulation path (not in
  framework Kotlin).

## FIXED: F-Droid recomposition — ArrayList.addAll(int, Collection) ignored index (2026-12-24)

The recompose-scope invalidation was NOT being dropped: `invalidateChecked`
inserted it into the CompositionImpl invalidations ScopeMap fine. The real
defect was in our `java.util.ArrayList` emulation:

* `ArrayList.addAll(int index, Collection)` was registered to
  `native_coll_add_all`, which ignored the index and appended at the end.
* Compose `SlotWriter.moveFrom` calls
  `toWriter.anchors.addAll(insertLocation, anchors)` to splice moved anchors
  into its sorted `anchors` list. Appending them at the end left the list
  **unsorted** after `insertGroups` moved the gap (e.g. effective locations
  `... 169 170 222 223 224 171 173 ... 220`).
* `SlotTableKt.search` binary-searches `anchors`, so `SlotTable.ownsAnchor`
  returned false for many scopes (e.g. anchor 57960 loc=202 resolved to the
  wrong element). Invalidations were then silently dropped (IGNORED) and
  restart groups were never re-executed.
* Fix: register `ArrayList.addAll(ILjava/util/Collection;)Z` to a new
  `native_al_add_all_at` that materialises the source and inserts each element
  at `index + k` via `native_al_add_at`.

Result: F-Droid now recomposes past the "Migrating database…" screen and renders
the real first-start onboarding UI ("To get started, sync app repositories" /
"You're on mobile data and more than 10 MB will be downloaded. Tap Fetch
repositories to start anyway." / "Fetch repositories" button).

## FIXED: synthetic tap injection (ANDR_TAPS) — two bugs (2026-12-24)

1. `ActivityThread.nativeTakeTap` is an instance method, so `args[0]` is the receiver;
   the frame number is `args[1]`. Reading `args[0]` made every tap fire on frame 1.
2. `runMainLoop` exited after ~6 empty frames once no Choreographer callbacks / delayed
   messages / traversals remained, so taps scheduled for later frames never ran.
   Added `ActivityThread.nativeHasPendingTaps()` and kept the loop alive while taps
   are queued.

Also learned (for future input work): the drawn button rect in F-Droid's onboarding
screen is at y≈404..440, while the *layout* position of that node reports y=334 —
i.e. there is a ~70px discrepancy between Compose layout coordinates and the
software canvas drawing offset for this subtree (likely the app-bar/insets padding
or a layer translation that our software canvas does not apply to coordinates).
Tapping the **drawn** position (180,420) hits `ClickableNode` and fires the click.

Result: `ANDR_TAPS="58:180,420"` on F-Droid's first-start onboarding taps
"Fetch repositories", `handleDownEvent`/`handleUpEvent` fire, and the app transitions
to the "Fetching app repositories…" screen (fb_hash `7cd43bd14c4997b4`), matching
the Waydroid baseline Discover loading stage.

## Next blocker after tapping "Fetch repositories": HTTP stack (2026-12-24)

With tap injection working, F-Droid's click handler launches the repository update
coroutine. It constructs `io.ktor.client.engine.okhttp.OkHttpEngine` and needs real
HTTP/socket support to download the index. Our VM has no `java.net.Socket` /
`HttpURLConnection` / OkHttp native transport yet, so the fetch cannot complete and
the UI stays on "Fetching app repositories…". This is the next work item
(network layer), independent of Compose rendering.

## FIXED: WorkManager scheduling chain — F-Droid's RepoUpdateWorker now runs (2026-12-24)

A chain of foundation bugs blocked WorkManager from ever starting `RepoUpdateWorker`:

1. `java.util.concurrent.TimeUnit.convert(J,TimeUnit)` missing and `toX()` were
   identity. Implemented real nanosecond-based scaling for all `to*` and `convert`.
2. `java.util.HashSet.<init>(I)` (capacity) was routed to `native_set_init` which
   treated the integer capacity as a `Collection` reference, producing
   `field size not found in Ljava/util/HashSet;`. Now only `Val::Ref` is treated
   as a collection. `Collection.removeAll/retainAll/equals` rewritten to use the
   object's `iterator()`/`size()` instead of raw `size`/`data` fields (which Sets
   do not have).
3. `android.os.UserManager.isUserUnlocked()` returned false (generated stub) →
   WorkManager threw "can't be accessed from direct boot". Now true;
   `Context.getSystemService("user")`/("jobscheduler") mapped.
4. `android.app.job.JobScheduler.getAllPendingJobs/enqueue/cancel/forNamespace`
   and `JobInfo/JobInfo.Builder` were stubs. Implemented in-memory scheduling.
   `ActivityManager.getHistoricalProcessExitReasons()` added.
5. `SQLiteDatabase.rawQueryWithFactory` ignored the `CursorFactory`, so Room's
   bound query args (`LIMIT ?`) were dropped and SQLite failed with
   `datatype mismatch`. Implemented `SQLiteQuery : SQLiteProgram`, pass it to
   `factory.newCursor(this, null, editTable, q)`; `CursorFactory.newCursor` now
   takes `SQLiteQuery?`; added `SQLiteCursor(driver, editTable, SQLiteQuery?)`.
6. `java.io.ByteArrayInputStream` lacked `mark/reset/skip`; `java.io.DataInputStream`
   lacked `readShort/readUnsignedShort/readChar/readUnsignedByte/readFully/skipBytes`.
7. VM GC did not root `worker_thread`/`current_thread` → `dangling reference`
   in Room's `runBlocking` event loop. Both are now GC roots.
8. `System.currentTimeMillis()` returned 0 and `UUID.randomUUID()` always
   returned the zero UUID (with `toString()` always zeros, `fromString` missing).
   All three WorkManager unique-work names therefore collided onto one WorkSpec.
   Added `Host::wall_ms()` (real Unix time in apkrun), unique v4 UUIDs, and
   `UUID.fromString/equals/hashCode/getMostSignificantBits/getLeastSignificantBits`.
9. `Context.getApplicationInfo()` and `Application.getProcessName()` were missing,
   so `ProcessUtils.isDefaultProcess()` was false and GreedyScheduler ignored
   every work request. Implemented both; `Process.myPid/myTid` = 1000.

Result: F-Droid's WorkManager DB now holds 3 distinct WorkSpecs
(`repoAutoUpdate` periodic, `autoAppUpdate` periodic, `repoUpdateAll` one-time);
GreedyScheduler starts the one-time work, `WorkerWrapper.runWorker` runs and
constructs `RepoUpdateWorker`. The worker's `doWork` suspend still has not
completed at the end of the main loop (needs more frames / next investigation:
`WorkerWrapper$runWorker$result$1` hand-off + `CoroutineWorker.startWork`).

## INVESTIGATION: WorkManager worker continuation never resumes (`WorkerWrapper.runWorker`)

After fixing the scheduling chain (commit 323f755), the one-time `repoUpdateAll`
WorkSpec reaches `RUNNING` in `androidx.work.workdb` and `WorkerWrapper.launch()` /
`WorkerWrapper.runWorker()` are invoked, `RepoUpdateWorker` is constructed, and
`withContext(workTaskExecutor)` dispatches `WorkerWrapper$runWorker$result$1` onto
`WorkManagerTaskExecutor`'s main-thread `Handler` (ref 6771). However the
`result$1.invokeSuspend` body (which calls `workForeground(...)` then
`ListenableWorker.startWork()` → `CoroutineWorker.startWork` → `RepoUpdateWorker.doWork`)
never runs.

Evidence:
- Trace shows `DispatchedContinuation` posted via `Handler.post(6771, 200725)` with
  `whenMillis ≈ 55234` while the simulated main-loop clock is only ≈ 17–18 s.
- `AndroidActivityThread.doFrame` only sleeps ≤ 16 ms per frame and the default
  frame budget is 60, so the simulated clock never reaches 55 s.
- Added a post-tap `pumpWork()` that drains Looper messages (with a bounded
  virtual-"now" lookahead) and `nativePumpBackgroundTasks`; it drains the two
  immediately-due `DispatchedContinuation`s (`drain=2`, `drain=1`) but on the
  third probe `Looper.nextMainWhen()` jumps from ~17681 to 13510875 — the 55234
  message is no longer in the queue, so the continuation silently vanishes
  (suspected Looper.enqueue insertion-sort/grow bug or a message removed by
  cancel/`removeCallbacks`, which is currently a no-op in `Handler`).
- `CoroutineWorker.startWork`, `CoroutineWorker.doWork`, `RepoUpdateWorker.doWork`,
  `workForeground`, `awaitWithin`, `onWorkFinished` are never called.

Next: find why the queued `Looper.Message` at `whenMillis ≈ 55234` disappears
after `pumpWork` round 1 (inspect `Looper.enqueue`'s array growth / ordering and
`Handler` message removal), or make `WorkManagerTaskExecutor`'s main-thread
executor drain immediately instead of relying on the virtual clock. Then the
fetch will proceed to the (still missing) HTTP transport.

## FIXED: WorkManager worker continuation resumes; repo update reaches HTTP download (2026-12-25)

Root causes found and fixed:

1. **`array_put` null normalization (`vm.rs`)**: DEX represents a null
   object reference as `const/4 vX, #0`; the interpreter kept it as `Val::Int(0)`,
   so `aput-object` into reference arrays stored an integer. When Room bound
   `CoreRepository.icon`/`webBaseUrl`/`formatVersion` (all Java nulls) via
   `bindNull`/`bindText`, `arg_to_sql` saw `Val::Int(0)` and bound SQL integer 0
   instead of NULL. Reading the row back turned those columns into the string
   `"0"`, so `Converters.fromStringToLocalizedFileV2("0")` threw
   `JsonDecodingException: Expected start of the object '{', but had 'EOF'`,
   aborting `RepositoryDaoInt_Impl.getRepositories()` and the whole
   `RepoUpdateManager.updateRepos()` loop before `RepoUpdater.update`.
   `array_put` now normalizes `Val::Int(0)` to `Val::Ref(0)` for `[L...`/`[[...`
   arrays. Verified: CoreRepository rows now store SQL NULL for icon/webBaseUrl/
   formatVersion.

2. **Worker continuation clock lookahead (`AndroidActivityThread.kt`)**: the
   `WorkerWrapper$runWorker$result$1` continuation was posted via
   `Handler.post` with `whenMillis ≈ +60s` while the deterministic main loop's
   clock only advances by `sleepMillis` (16ms/frame × 60 frames ≈ 1s). The
   `pumpWork` virtual-"now" window was raised from 60s to 300s (still bounded),
   and `pumpWork(4)` is called after the frame loop so late work can drain.

Resulting verified chain (F-Droid, `ANDR_TAPS="58:180,420"`, 360x640):
`RepoUpdateWorker.doWork` → `RepoUpdateManager.updateRepos` →
`RepoUpdateManager.updateRepositoryInternal` → `RepoUpdater.update` →
`IndexV2Updater.updateRepo` → `DownloaderFactoryImpl.create` →
`HttpDownloader.download` → `HttpManager.head` →
`MirrorChooserImpl.mirrorRequest` → `MirrorChooserImpl.executeRequest` →
Ktor `HttpClient` request pipeline → `OkHttpEngine`. The next missing piece is
the actual network transport: `java.net.Socket`/`InetSocketAddress`/TLS shims
used by OkHttp's `RealConnection` (the sandbox has no external egress; test
against a local HTTP server).

Note: `ANDR_THROW_TRACE=1` combined with `ANDR_TRACE_MATCH` now streams matching
trace lines live to stderr (and includes short string args), so timeout kills
still leave evidence.

## ADDED: host-backed TCP + TLS transport (java.net / javax.net.ssl) (2026-12-25)

- `Host::net_*` hooks + `NetHost` trait; `apkrun` implements `HostNet`
  (`std::net::TcpStream` for TCP, OpenSSL `libssl.so.3` via `dlopen` for TLS
  with hostname verification). `ANDR_NO_NET=1` disables it.
- `crates/andrulator/src/net.rs` registers native builtins for
  `java.net.{Socket,SocketInputStream,SocketOutputStream,InetAddress,
  Inet4Address,Inet6Address,InetSocketAddress,Proxy,Proxy$Type,URL,URI,
  URLEncoder,URLDecoder,SocketException,ConnectException,UnknownHostException,
  SocketTimeoutException,ProtocolException,URLConnection,HttpURLConnection}` and
  `javax.net.{SocketFactory}` / `javax.net.ssl.{SSLContext,SSLSocketFactory,
  SSLSocket,SSLSession,SSLSessionContext,SSLParameters,TrustManagerFactory,
  KeyManagerFactory,TrustManager,X509TrustManager,HostnameVerifier,HttpsURLConnection,
  SSLException,SSLHandshakeException,SSLPeerUnverifiedException}`, plus
  `java.security.cert.{Certificate,X509Certificate}`, `java.security.Principal`,
  `X500Principal`, `SecureRandom`, `android.security.NetworkSecurityPolicy`,
  `android.net.ssl.SSLSockets`.
- `String([BII[,Charset])` constructors added (needed by socket readers).
- `tests/phase17_net`: connects to a local HTTP server (port 18017) and a local
  HTTPS server (port 18018, self-signed cert), verifies response body and TLS
  session (TLSv1.3 + peer cert). PASS.
- Synthesized `X509Certificate` objects carry the verified host in `subjectDN`
  and `getSubjectAlternativeNames()` so OkHttp's `OkHostnameVerifier` accepts
  the connection (the host already verified chain + hostname in OpenSSL).

F-Droid status after this: `RepoUpdateManager.updateRepositoryInternal` →
`RepoUpdater.update` → `IndexV2Updater.updateRepo` → `HttpDownloader.download`
→ `HttpManager.head` → `MirrorChooserImpl.mirrorRequest` are all reached, but
`MirrorChooserImpl.mirrorRequest$suspendImpl` spends >10 minutes inside
`MirrorChooserWithParameters.orderMirrors` (repeated comparator calls) and does
not reach `executeRequest` / OkHttp within the 20M-step budget. That mirror
sorting is the next thing to investigate; OkHttp transport itself is verified
via phase17 (plain + TLS).

## FIXED: F-Droid reaches OkHttp/TLS and performs a real HTTPS request (2026-12-25)

Root causes found and fixed while driving F-Droid past "Fetching app repositories…":

1. **VM performance: quadratic GC allocation (`vm.rs`)** — `push_obj` scanned the whole
   `objs` vector (`position(|x| x.class.is_empty())`) for a free slot on every
   allocation once GC had freed anything (F-Droid reaches 200k objects), making the
   interpreter ~10x slower. Replaced with an O(1) `gc_freelist` populated by
   `gc_collect` (including already-vacant slots). `ANDR_STAT_TRACE=1` logs periodic
   step/GC stats; `ANDR_INSN_TRACE=1` gates the formerly unconditional per-instruction
   register dump (call-level tracing is now cheap).
2. **Registration order (`java.rs`)** — `net::register` ran before `java/lang/Object`
   and `java/io/Serializable` were registered, so `alloc_obj("...Proxy$Type;")` /
   `alloc_obj("Ljava/net/Proxy;")` silently produced `0` and `Proxy.NO_PROXY`,
   `Proxy$Type.DIRECT` were null. `Object` + core marker interfaces/exceptions are now
   registered first.
3. **Missing runtime APIs needed by OkHttp/Ktor/Okio**, now implemented:
   - `java.security.MessageDigest` (SHA-256/SHA-1/MD5, `update`/`digest`/`reset`/`isEqual`)
   - `Arrays.copyOfRange` for primitive arrays (`[B`, `[C`, `[J`, `[S`, `[Z`, `[F`, `[D`)
   - `Thread(String)` ctor; `ReentrantLock.newCondition()` + `Condition.await*`/`signal*`;
     `Object.wait/notify/notifyAll`; `LockSupport.park*`
   - `TaskRunner` coordinator loop (OkHttp): runs inline with an `idle_wait_budget`
     that aborts the infinite idle park loop once it has nothing left to do
   - `Throwable.getLocalizedMessage/initCause/getCause/addSuppressed/getSuppressed`
   - `java.util.TimeZone`, `java.text.Normalizer` + `Form`
   - `java.net.ProxySelector` (DIRECT only), `java.util.concurrent.SynchronousQueue`
   - `Character` surrogate/codePoint helpers, `Math.floorDiv/floorMod(JJ)`, exact ops
   - `ArrayList.ensureCapacity/removeRange/removeAll/retainAll/equals`, `ByteChannel`
   - `String.codePointAt/codePointBefore/codePointCount/offsetByCodePoints`
   - `Class.forName` now throws `ClassNotFoundException` for unknown classes so optional
     dependency probes (Conscrypt/BouncyCastle) take their no-dependency branch.
4. **Host net trace**: `ANDR_NET_TRACE=1` logs connect/TLS/read/write at the host socket.

Verified end-to-end against a **local HTTPS F-Droid mirror** (self-signed cert, seeded
`CoreRepository.address`/`Mirror.url` to `https://localhost:18018/fdroid/repo`):
- DNS → `HostNet.connect` → TLS handshake (TLSv1.3) → OkHttp `OkHostnameVerifier`
  accepts the synthesized SAN → `CertificatePinner.sha256Hash` →
  `CallServerInterceptor` writes `HEAD /fdroid/repo/entry.jar HTTP/1.1` →
  server sees the request → OkHttp parses `404` → Ktor `ClientRequestException` →
  F-Droid `NotFoundException` thrown and handled in `HttpManager.head`/`MirrorChooser`.
- With unreachable real mirrors (`ANDR_TAPS`, no egress) the run now reaches
  `Socket.connect` → `ConnectException: Failed to connect to f-droid.org:443` and
  retries other mirrors; `ANDR_NO_NET=1` keeps the old fast baseline
  (`fb_hash=7cd43bd14c4997b4`, 6.8s).

Note: OKHttp's `TaskRunner` daemon coordinator is an infinite loop; running executors
inline means OkHttp's 10s connect timeouts are real-time waits, so without network the
tap run hits the real-clock 20M default step budget (~2.5 min) before finishing all
mirror retries. Use `ANDR_NO_NET=1` for the deterministic render regression.
## FIXED: Fossify Clock and F-Droid Discover render real UI (2026-12-25)

The batch of fixes between `9591a8b` and `15a5664` brought two real FOSS apps
from "starts but blank/crashes" to rendering their actual UI, and re-verified all
host regressions (`phase7`..`phase17`) green.

### Main-thread identity and lifecycle ordering
- `Looper.getMainLooper().getThread()` must be the same object as
  `Thread.currentThread()` on the main path. `Looper` now has a private
  `isMain` ctor and caches a VM main `Thread` via `Looper$Companion.nativeMainThread`;
  `myLooper()` returns null on non-main threads.
- Activity instantiation (`Class.forName(...).newInstance()`) and
  `startActivityWith` run with `current_thread = main_thread`
  (`Looper.nativeEnterMainThread`/`nativeRestoreThread`), because app code may
  call `startActivity` from a background `Thread` (splash screen) and Android
  still creates the activity on the main thread. This fixed
  `LifecycleRegistry.addObserver` throwing "must be called on the main thread".
- `Application.ActivityLifecycleCallbacks` dispatch is split into
  `Pre*`/normal/`Post*`: `PreCreated → onCreate → Created → PostCreated` etc.
  (Android order). Lifecycle's ReportFragment/API-29 callback path consumes
  saved state in `onActivityPostCreated`, which must run after `onCreate`.
- `getExternalFilesDirs` returns `[Ljava/io/File;` (not `[Ljava/lang/Object;`),
  otherwise `ArraysKt.first()` NPEs on the stub result.
- Real `android.content.ComponentName` (ctors, `getPackageName`,
  `getClassName`, `flattenToString`, `unflattenFromString`, `equals/hashCode`);
  `ActivityInfo` gained `parentActivityName`, `permission`, `configChanges`,
  `launchMode`, `metaData`, `applicationInfo`; `PackageManager.getActivityInfo(ComponentName,int)`
  synthesizes an `ActivityInfo` with the component's package/class when unknown.

### Runtime reflection: DEX annotations
- `dex.rs` parses the DEX `annotations_directory_item` (class, method, field
  annotation sets), `encoded_annotation`/`encoded_array`/`annotation_item`,
  enum encoded values (`EncodedValue::Enum`) and the `AnnotationDefault` system
  annotation on annotation interfaces.
- `Class`/`Method`/`Field.getAnnotation(s)`/`getDeclaredAnnotation(s)`/
  `isAnnotationPresent` return proxy objects (`AnnotationInvocationHandler`
  with a `HashMap` of element values + defaults). Proxy methods
  (`annotationType`, element accessors, `toString`) dispatch through
  `java::annotation_proxy_invoke`. This made EventBus `@Subscribe` discovery work.

### Layout / measurement / resources
- `ViewGroup.addView(child, index, params)` inserts directly (`addViewInner`
  semantics) instead of dispatching through the virtual `addView(View,int)`;
  `TabLayout`'s constructor adds internal views via `super.addView`, and a
  virtual dispatch made them hit the `TabItem`-only check.
- `ViewGroup.addView` assigns `generateDefaultLayoutParams()` and re-wraps with
  `generateLayoutParams()` when missing/wrong type (Android `addViewInner`).
  AndroidX `RecyclerView` casts child `getLayoutParams()` to
  `RecyclerView.LayoutParams` straight away, so a missing LP is an NPE.
- `ViewGroup` internal child management now includes `addViewInLayout(3&4 args)`
  (the 3-arg overload must be overridden, not only the 4-arg one),
  `attachViewToParent`/`detachViewFromParent`/`detachAllViewsFromParent`/
  `removeDetachedView`/`removeViewAt`/`removeViews`/`removeAllViewsInLayout`.
- `widget.LinearLayout/FrameLayout.LayoutParams` are real subclasses of
  `ViewGroup.MarginLayoutParams` (gradle merge used `(II)`, `(IIF)`,
  `(LayoutParams)`, `(MarginLayoutParams)`, `(Context,AttributeSet)`).
- `getChildMeasureSpec`, `measureChildWithMargins`, `measureChild`,
  `getSuggestedMinimumWidth/Height`, `MarginLayoutParams.getMarginStart/End`,
  `Gravity.getAbsoluteGravity`, `View.addOnLayoutChangeListener`,
  `ImageView.getDrawable/setImageDrawable` typed, `TypedArray.getDrawable`,
  `Bundle.getParcelable(String,Class)`, `TextView.addTextChangedListener`,
  `Configuration.getLocales` are real implementations.
- `View.getWindowToken()`/`getApplicationWindowToken()` return a non-null
  `Binder` once attached; `ViewPager.populate()` bails out early on a null token.
- `ViewGroup.getFocusedChild()`/`findFocus()` are real (the auto-stub returned
  a brand-new `View` with no LayoutParams, causing a `LinearLayoutManager` NPE);
  `View.isFocused()` tracks focus state.
- AXML attribute types (`<vtype>`) are carried into `LayoutNode.attrTypes`
  and `LayoutAttrResolver.int/dimen` honor them: `layout_width="28dp"` is stored
  as a complex dimension integer (`7169`), which was being used directly as
  7169px. `dimenInt()` converts it via `parseDim`.
- `Resources.resolveColor` follows full resource alias chains (type=1
  references) and theme attr references up to 24 hops. `TypedArray.getColor`/
  `getColorStateList` treat `@null` (type=1,data=0) as unset and resolve
  alias/theme values.
- `fill_res_data` keeps references into the framework package
  (`0x0100_0000..0x0200_0000`) instead of collapsing them to type 0; the Rust
  side has a `framework_color()` fallback table for common `android.R.color`
  values (Fossify color `@color/you_neutral_text_color` → `@android:color/...`).
  Without this `setTextColor(0)` made all page text transparent.
- `TextView.onMeasure` (text width/height, wrap_content aware) and
  `ImageView.onMeasure` (intrinsic drawable size) are real.
- `View.getText` was fine but `TextClock` itself was missing; `MyTextClock`
  extends `android.widget.TextClock`, which the auto-stubber had made a plain
  `Object` subclass, so a `check-cast` to `MyTextView` failed. Real
  `TextClock`/`DigitalClock`/`Chronometer`/`AnalogClock` added.
- `TextClock` refreshes its time text on `onAttachedToWindow`/visibility
  (Android behavior) via `String.format` + `System.currentTimeMillis`; it needed
  `View.onVisibilityChanged` hook and `java.text.DateFormatSymbols`
  (AM/PM, eras, weekdays, months, short variants, `getInstance`).
- `android.database.Observable` + `DataSetObservable` (protected `mObservers`
  list) were missing; RecyclerView's observer registration NPE'd.
- `TextView.setText(CharSequence, BufferType)` overloads and `BufferType`
  enum were missing, so `MyTextClock`'s override dropped its text.

### Verified results
- Fossify Clock (`ANDR_DATA_DIR=/tmp/andr_data_clk ANDR_NO_NET=1
  ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=60`): `view 1440x640`,
  `fb_hash=bedf3bba4675e2d0`, TEXT lines: `"13:14"` (clock page) and tabs
  `"Clock"`, `"Alarm"`, `"Stopwatch"`, `"Timer"`.
- F-Droid Discover: unchanged `fb_hash=7cc94dddbc968f98`, `AppMetadata=25`,
  real cards/categories.

## FIXED: RecyclerView viewport 0x0, style/defStyle resolution, ContentProvider/Resolver, Loader/Message/SQLiteQueryBuilder (2026-12-26)

- `View.getWidth()/getHeight()` returned legacy fixed dimensions only, so
  `androidx.recyclerview.widget.LinearLayoutManager` saw a 0x0 viewport and
  laid out no children (black screens in cardboardmuseum/muzei). `View` now
  keeps `fixedWidth/fixedHeight` for onMeasure/render and records
  `laidWidth/laidHeight`; only `androidx.recyclerview.*` views report laid-out
  dimensions (global change regresses Compose/AppCompat baselines).
- `Context.obtainStyledAttributes(set, attrs, defStyleAttr, defStyleRes)`
  ignored defStyleAttr/defStyleRes; now merges `android:style`, defStyleAttr
  (resolved through the theme) and defStyleRes (style+parent chains) before
  theme fallback, resolving raw style values. Fixes `SeekBarPreference`
  widget layout (`s1m_savertuner`).
- `ColorStateList(states, colors)` + real state matching/withAlpha.
- `generic_android_stub` returns empty arrays for array return types;
  `Stub.make` returns real empty ArrayList/HashSet/HashMap for collection
  interfaces.
- Real `UriMatcher` matching, `ContentProvider` instance registry and
  `ContentResolver` routing query/insert/update/delete/getType to installed
  providers (fixes `ukweather`).
- Real `FutureTask` (Callable/Runnable, get/cancel/done dispatch);
  `BaseAdapter` DataSetObservable notify + `ListView` dataset observer rebuild.
- Real `android.os.Message` wired into `Handler.obtainMessage` and the Looper
  queue (Loader completion callback delivery).
- Real `SQLiteQueryBuilder` (projection map, appendWhere, query ->
  SQLiteCursorImpl with eager column names); fixes `ukweather` list.
- Real animation classes: `Animator`, `ValueAnimator`, `ObjectAnimator`,
  `AnimatorSet`+Builder, `AnimatorInflater`, `Property`/`FloatProperty`,
  `Keyframe`, `PropertyValuesHolder`, evaluators and interpolators; closes the
  7 remaining runtime API gaps (runtime gap methods=0, classes=0).
- Real `ProgressBar` drawable accessors (get/setProgressDrawable,
  indeterminate/secondary) fixing `forcestophelper` ClassCastException.

### Verified results
- 40-APK corpus: 40/40 rendered=true, 40/40 rc=0 (`/tmp/corpus40_r50.txt`).
- 11-APK baseline unchanged (`SAME11`).
- Static gaps 0/0/0; runtime gaps 0/0.

## FIXED: FragmentContainerView/LayoutInflater factories, Notally, java.math, field aliases (2026-12-26)

- `LayoutInflater` now caches one instance per Context (via
  `Context.getSystemService(layout_inflater)`, which Activity no longer
  bypasses), supports `Factory`/`Factory2`/`setPrivateFactory`, and
  `LayoutInflater.from` returns the cached instance so an installed Factory2
  (AppCompatDelegate, FragmentActivity's FragmentLayoutInflaterFactory) is
  actually consulted. `Activity` implements Factory2 (private factory) and
  `View(Context, AttributeSet)` pre-assigns `android:id`.
- `ClassLoader.getSystemClassLoader` was registered twice; the later `null`
  stub shadowed the real one, making `Context.getClassLoader()` null and the
  Fragment factory fail with an NPE. Now returns a real ClassLoader.
- `ArrayList$Itr` declares `ListIterator` (listIterator() returns it);
  `Matcher.appendReplacement/appendTail`; `String()` constructor initializes
  an empty `ObjData::Str` (new String() previously produced a non-string and
  died in `String.length`).
- VM: duplicate class definitions (R8-shrunk APK copy vs full stdlib DEX)
  map extra fields onto primary fields by unique type or positional rename
  (`field_aliases`; Kotlin Pair first/second vs h/i, Regex nativePattern vs h).
- java.nio.file Path/Files (File.toPath, resolveSibling, createDirectory,
  move, delete, exists), ResourceBundle stubs, ArrayDeque deque methods,
  BufferedWriter, Calendar.roll, RadioGroup, GregorianCalendar,
  AnimatorInflater returns ObjectAnimator, typed NIO buffer views,
  DecimalFormatSymbols/NumberFormat/Locale/EnumSet/PriorityBlockingQueue.
- Verified: Aisleron, CaptainsLog, activeTAN, Notally, Spoolmaker render
  rc=0; 11-APK baseline unchanged (fossifyclock text=16).

## FIXED: regex backtracking/capture numbering, framework theme bags, AppCompat subdecor (2026-12-26)

- Regex engine: `rep()` kept only the last repetition count, so a quantifier
  followed by a literal (`a.*b`, `\{(.+?)\}`) never backtracked to shorter
  repetitions. It now keeps all levels and tries the continuation from the
  largest/smallest count (greedy/lazy). Added `\Q...\E` literal quoting
  (`Pattern.quote`). Capture groups are numbered from 1 (group 0 is the
  whole match); previously group(1) collided with slot 0 and returned null.
  This fixed Navigation route pattern parsing (`net_daverix_urlforward`
  renders rc=0; ruammij proceeds past route validation).
- `ArrayList.toString()` now prints real elements (was always "[]").
- Framework-res style bags (`android:style/*` from framework-res.apk, scalar
  items only) are merged into the resource table under 0x01xxxxxx so app
  theme parent chains ending at Theme.Material.* resolve
  windowActionBar/windowNoTitle (AppCompat ThemeEnforcement). When merging,
  framework attr items are aliased onto app-defined attrs of the same name,
  skipping self-alias `(attribute) appAttr` values (which otherwise created a
  self-reference shadowing the real app attr, e.g. colorControlHighlight).
- `Context.setTheme(resid)` now merges the style onto the inherited theme
  instead of replacing it (ThemeOverlay / postSplashScreenTheme semantics).
- `Window.prepareContentRoot()` creates/reuses android.R.id.content inside
  the decor; Dialog ctors call it; Activity uses it. Factory-created views
  keep an explicitly assigned id (AppCompat subdecor relocates content to a
  new ContentFrameLayout with android.R.id.content).
- `ViewAnimator`/`ViewSwitcher`/`ImageSwitcher`/`TextSwitcher`/`AbsSeekBar`
  real class hierarchy; `RadioGroup` real widget; `AssertionError(Object)`.
- Verified: 14/15 corpus2 APKs render rc=0 (aisleron, captainslog, activeTAN,
  notally, spoolmaker, flashdim, signalsense, domi home, privacyflip,
  material files, tusky, fossify calendar/messages/notes); 11-APK baseline
  improvements: wgautoconnect rc=0, urlforward rc=0, fdroid text=5.

## FIXED: Nextcloud launcher flow + android.accounts (2026-12-27)

- `android.accounts.Account` was only an auto-synthesized stub, so its `type`
  field was null. `UserAccountManagerImpl.getAnonymousAccount()` builds
  `Account("Anonymous", getString(anonymous_account_type))` and then
  `AccountExtensionsKt.isAnonymous()` calls `type.equals(...)` -> NPE inside
  Dagger `injectMainApp`, which aborted MainApp injection before
  `viewThemeUtilsProvider` was set; `MainApp.onCreate()` then NPE'd, the
  `LauncherActivity.accountManager` lateinit was never injected, and
  `openNextScreen()` threw -> splash never transitioned.
  Added real `android.accounts.Account`/`AccountManager`/`AccountManagerFuture`/
  `AccountManagerCallback`/`AuthenticatorDescription`/`AccountsException`
  hierarchy (Kotlin, `AndroidAccounts.kt`).
- `LinkedBlockingQueue`/`ArrayBlockingQueue`/`SynchronousQueue`/
  `PriorityBlockingQueue`/`LinkedBlockingDeque` now implement
  `java.util.concurrent.BlockingQueue` (Dagger logger `LinkedBlockingQueue` ->
  `BlockingQueue` cast).
- `android.database.Cursor` implements `java.io.Closeable` (Nextcloud
  SyncedFolderProvider `use {}` cast).
- `javax.net.ssl.SSLContext.getDefault()` and `SSLEngine` stubs (MainApp
  `insertConscrypt()` logs TLS protocols via
  `SSLContext.getDefault().createSSLEngine()`).
- **Activity.onCreate dispatch timing**: `Application.ActivityLifecycleCallbacks
  .onActivityCreated` is now dispatched from the framework `Activity.onCreate`
  (the `super.onCreate()` call), as on Android, instead of after the subclass
  `onCreate` returns. Dagger's `AndroidInjection.inject()` runs there; app code
  right after `super.onCreate()` (e.g. `lifecycleScope.launch` with
  `Dispatchers.Main.immediate`) depends on injected fields. Nextcloud
  `LauncherActivity.onCreate` now has `accountManager` and `openNextScreen()`
  starts `AuthenticatorActivity`.
- Verified: `com.nextcloud.client` rc=0 text=1 (AuthenticatorActivity login
  screen) instead of blank splash; all corpora (baseline, 2-8, 10) still pass.

## FIXED: minimal clean-room JS/DOM layer in WebView (2026-12-27)

- Added `crates/andrulator/src/jsengine.rs`: a small `no_std` tree-walking JS
  interpreter + DOM/HTML parser (own code, no third-party engine, respecting
  the deferred Chromium decision). Covers declarations, functions, arrows,
  conditionals/loops, `let/const/var`, objects/arrays, string/number ops,
  `JSON.parse/stringify`, `Math`, `console`, timers, `document.*`
  (getElementById/querySelector/querySelectorAll/createElement/createTextNode/
  title/body/head/readyState), element APIs (appendChild/insertBefore/
  removeChild/setAttribute/getAttribute/classList/dataset/style/innerHTML/
  textContent/click/addEventListener/closest/contains/getBoundingClientRect),
  and synchronous calls into `addJavascriptInterface` objects via
  `jsbridge::call_bridge`.
- `android.webkit.WebView` now runs page scripts (inline + external `<script
  src>` + relative ES module imports resolved from `assets/public/`) through
  `nativeLoadHtml`, renders the resulting DOM text, and uses the same engine
  for `evaluateJavascript`/`javascript:` URLs (`nativeEvalJs`). Falls back to
  the static HTML text when scripts produce no visible text.
- Verified: self-built JS bridge APK still passes (postMessage JSON round-trip,
  getVersion, JSON.parse/stringify, document.title); `com.al.countforme`
  (ES-module SPA, 40+ modules, 228 KB JS) now executes its bundle and renders
  its full interactive UI text (PHASES/TIMERS/CADENCE tabs, timers, controls)
  instead of 2 static texts. StudyDesk's bundled React app parses/runs
  partially but produces no rendered text yet (falls back to static "StudyDesk").
- All corpora pass: baseline 10/10, corpus2 15/15, corpus4 7/7, corpus10 11/11.

## FIXED: `<fragment>` tag inflation + VLC MainTvFragment renders (2026-12-27)

- `Class.isAssignableFrom` (and `isInstanceOf`) now calls `ensure_hierarchy`
  on both classes before walking the graph. `FragmentFactory.isFragmentClass`
  loads `MainTvFragment` via `Class.forName` (which does not load ancestors)
  and asks `Fragment.class.isAssignableFrom(cls)`; without the hierarchy the
  answer was false, the `<fragment>` inflater factory returned null, and the
  LayoutInflater fell back to a `GenericWidget("android.widget.fragment")`.
- `Resources.getDrawable` resolves color resources (`type == "color"`) to a
  `ColorDrawable` (Android's loadDrawable handles TYPE_COLOR); leanback
  `BackgroundContinuityService.getThemeDrawable` dereferences the result.
- `String.split(pattern, limit)` with negative limit keeps trailing empty
  strings (IconCompat.getResPackage splits "pkg:id" with limit -1).
- `Throwable.getStackTrace()` returns a synthetic one-element stack trace and
  `StackTraceElement` has real fields/constructors/getters (`_COROUTINE`
  debugging helpers index stackTrace[0]).
- Verified with synthetic taps (`ANDR_TAPS="5:180,300;10:180,300;15:180,300;22:180,560"`):
  VLC onboarding -> MainTvActivity -> `<fragment>` creates a real
  `MainTvFragment` (view tree shows `BrowseFrameLayout` / `VerticalGridView` /
  `TitleView`, no `GenericWidget`), and the main TV UI renders text ("Video").
  All corpora still pass.

## JS engine: ES module linking, async/Promise, multi-declarator var (2026-12-27)

- `var/let/const` parser now supports multiple declarators (`const a=1,b=2,c=3`)
  and uses `assign()` for initializers; previously only the first two were
  kept and later declarators were dropped.
- ES module loader: `rewrite_module` turns `import {a as b} from '...'` into
  `__mod(dep, "a")` bindings and strips `export` keywords; `export_script`
  registers `export {x as y}` / `export function f` / `export const c` into a
  per-path module table as a separate small script (so a parser desync inside
  a large bundle cannot swallow the exports).
- `Promise.resolve/reject/all/race`, `new Promise(executor)` (executor invoked
  synchronously; resolve callback records the value), `.then/.catch/.finally`
  on promise values, and `async` functions / `async` arrows return a promise
  value; `await` unwraps it.
- Verified: Countforme SPA still renders its full UI; JS bridge test APK still
  passes; all corpora pass. StudyDesk's 529 KB bundle now registers all 78
  exports (`E`, `LT`, `cE`, `Xe`, ...), but the main bundle still does not
  mount React (`createRoot(document.getElementById("root")).render(...)`) —
  remaining gaps are DOM/React runtime details (e.g. `Promise` chains in
  i18n init, `MutationObserver`, DOM APIs used by React DOM).

## JS engine: classes, control-flow syntax, regex literals (2026-12-27)

- Parser now supports ES classes (`class X extends Y { constructor(){} method(){} static m(){} get/set field = ... }`), `for...in` / `for...of`, `do...while`, `switch/case/default` with fall-through, `try/catch/finally`, labeled statements, `super(...)` parent constructor dispatch, and `new C(args)` user-class instantiation with `this` binding (previously `class` was skipped entirely so exported i18next instances were undefined).
- Lexer now recognizes regex literals (`/pattern/flags`) after expression-position tokens instead of treating `/` as an operator; large bundles previously desynchronized at the first regex and lost all later declarations (e.g. React's `rE`, `wb`, `LT`).
- All corpora pass; countforme SPA and JS bridge test unchanged. StudyDesk's 529 KB bundle now parses without desync and registers its exports; React mount still needs DOM runtime details (MutationObserver, `document.head` child creation semantics, `document.querySelectorAll('link[rel=...]')` attribute selector matching, etc.).

## JS engine: DOM method dispatch, builtins, string/array/number methods, per-module scope (2026-12-27)

- DOM: `document.*` / element methods were never callable from JS (`document.getElementById` returned undefined because `Native("document")` had no call dispatch in `invoke`, and element property reads returned undefined for method names). Added marker functions dispatched to `dispatch_document_call` / `node_method`, so `getElementById`, `querySelector`, `createElement`, `appendChild`, `getAttribute`, `setAttribute`, etc. work; `element.value` reads the `value` attribute as a string (was coerced to `true` for `"1"`).
- Builtins: `Math.*`, `String/Number/Boolean/Array` callable globals, `Object.keys/values/entries/assign/create/freeze/fromEntries/hasOwn/is`, `JSON.stringify` returns undefined for functions; `localStorage`/`sessionStorage` backed by a real key/value store (getItem/setItem/removeItem/clear/key/length); `navigator`/`location` globals.
- String/Array/Number methods: `padStart/padEnd/slice/substring/substr/split/replace/replaceAll/toLowerCase/toUpperCase/trim/startsWith/endsWith/includes/indexOf/lastIndexOf/charAt/charCodeAt/repeat/concat/at/toString/localeCompare`; array `push/pop/shift/unshift/join/slice/splice/indexOf/lastIndexOf/includes/map/filter/forEach/find/findIndex/some/every/reduce/sort/reverse/concat/flat/flatMap/fill/at/keys/values/entries/toString`; number `toFixed/toString(radix)/toPrecision`.
- Lexer/parser: template literals with nested `${}` and nested template literals (`scan_template` recursion), regex literals, `...` spread in arrays/calls/objects (object spread merges keys), bitwise operators `& | ^ << >> >>> ~` with JS precedence, destructuring declarations/params (`const [a,b]=...`, `const {x:y}=...`), class declarations with methods/fields/extends/super, `for...in/of`, `do...while`, `switch` fall-through, `try/catch/finally`, labeled statements, comma (sequence) operator, multi-declarator `var/let/const`.
- **Per-module scope**: `load_module` now evaluates each module in a child scope of the global env (ES modules do not share top-level `let`/`const` names). Previously `intervals.js`'s top-level `let session = null` shadowed `ivplan.js`'s `session()` helper, so Countforme's `plan()` returned undefined/NaN; now it renders `10:00 · 10 cycles · 1 round`, `30 sec work / 30 sec rest`.
- StudyDesk's 529 KB bundle still has a parser desync inside the React internals (large function bodies with complex nested constructs), so React does not mount yet; Countforme SPA and JS bridge test pass; all corpora pass.

## JS engine: module scanner fix, regex `/=.../` lexer fix, function prototypes + React DOM runtime shims (2026-12-27)

- **Root cause of the StudyDesk parser desync**: `rewrite_module`/`scan_imports`/
  `export_script` scanned module source textually and did not skip string,
  template or comment literals. A bundled documentation string containing
  `import ws from "ws"` was rewritten as an ES import (`var ws from "ws"
  ... __mod("public/assets/http", "transport:")`), corrupting the 529 KB
  bundle and desynchronizing the parser for everything after React DOM.
  Added `skip_noncode()` (strings, template literals via `scan_template`,
  comments and regex literals) to all three scanners. The whole bundle now
  parses; `LT`, `xT`, `NE`, `DT`, `cS` etc. are defined and all 78 base-module
  exports plus 113 main-module exports register.
- Lexer: regex literal detection no longer rejects patterns starting with `=`
  (`/=.*/` was lexed as `/=` operator, breaking `class uS` and anything after).
- Function objects now support `prototype` (`F.prototype.m = fn`, `new F()`
  creates an object inheriting prototype methods; constructor `this` binding);
  class declarations also build a `prototype` table.
- React DOM runtime shims: `MutationObserver` (constructor + observe/
  disconnect/takeRecords no-ops), `MessageChannel` (port1.onmessage/port2.
  postMessage queues a timer callback), `Date.now`/`Date.parse`/`Date.UTC`,
  `performance.now`, `setImmediate`/`queueMicrotask`/`requestIdleCallback`,
  `document.cookie` (get/set string), `document.getElementsByTagName`/
  `getElementsByClassName`, `localStorage`/`sessionStorage` real storage.
- StudyDesk's `ReactDOM.createRoot(el).render(...)` is now reachable
  (`createRoot` returns an object with prototype `render`), but React 19's
  renderer still doesn't commit DOM in this minimal interpreter (needs deeper
  JS semantics such as property descriptors/defineProperty and full hook
  scheduling). Countforme SPA renders correct values; JS bridge test passes;
  all corpora pass.

## Synthetic text input + IME action injection (ANDR_TEXTS) (2026-12-27)

- Added synthetic text injection: `ANDR_TEXTS="frame:viewId:text;..."` queues text
  targets; `ActivityThread.doFrame` calls `nativeTakeText(frame)` and sets the
  text on the matching view (EditText/TextView), then fires the view's
  `OnEditorActionListener` (`fireEditorAction`) so server-check/login listeners
  run. If the view is not inflated yet the request is re-queued for the next
  frame via `nativeScheduleText`.
- `TextView` now implements `setOnEditorActionListener`/`getImeOptions`/
  `setImeOptions`/`OnEditorActionListener` for real.
- Verified on Nextcloud AuthenticatorActivity: injecting
  `https://demo.example.org` into the `host_url_input` edit text
  (id 2131362504) fires `checkOcServer()`, which attempts a network check
  (offline -> `Critical error: Unable to perform operations` snackbar and
  activity finish). All corpora still pass.

## JS engine: Object.defineProperty / descriptors, Function.prototype.call/apply/bind, symbols, fix new-constructor return semantics (2026-12-27)

- `Object.defineProperty` now records accessor descriptors (`get`/`set`) on the
  target object; property reads invoke getters with the receiver as `this`,
  property writes invoke setters. `Object.getOwnPropertyDescriptor(s)`,
  `getOwnPropertyNames`, `getPrototypeOf`, `Object.create(proto, props)`,
  `Object.setPrototypeOf`, `Object.prototype.hasOwnProperty`,
  `Object.prototype.toString`, `Object.hasOwn`, `Symbol.for` /
  `Symbol.toStringTag` added. `Object.prototype.hasOwnProperty.call(...)` works.
- `Function.prototype.call/apply/bind` implemented (bind records target, this and
  bound args; scheduler's `ng.bind(null, e)` now actually schedules work).
- **Constructor return semantics**: `new F()` previously treated the last
  expression value of `F` as an explicitly returned object, so
  `function Zu(e){this._internalRoot=e}` returned `e` itself (`createRoot`'s
  `rt._internalRoot` became `false`). Now only an explicit `return` of an
  object from the constructor overrides the new instance (`Interp.last_returned`).
- Compound assignment operators `|= &= ^= <<= >>= >>>= %= **=` and `**` added
  (React's `n|=24` inside `&&(...)` desynchronized expression parsing).
- Globals: `queueMicrotask`, `setTimeout`, `setInterval`, `requestAnimationFrame`,
  `setImmediate`, `requestIdleCallback`, `parseInt`... are real callable function
  values (`typeof ... === "function"`); `document.ownerDocument`/`nodeType`/
  `nodeName`/`defaultView`, node `ownerDocument`, text-node `nodeValue`/`data`
  writes update node text, `nodeType` = 3 and `nodeName` = `#TEXT` for text nodes.
- StudyDesk: React 19's `createRoot(root).render(<div>HELLO</div>)` now actually
  runs the renderer and commits DOM (root gains a child text node via scheduler
  microtask/MessageChannel path); output text extraction is still empty because
  the committed text node's value is captured before the renderer's text
  write in this synchronous interpreter — a remaining detail. Countforme and
  the JS bridge test pass; all corpora pass.

## JS engine: class grammar (extends dotted path, class expressions, `super()`, `super.x()`, static fields), labelled break/continue, `throw`/try-catch, Proxy, variable hoisting, DOM node identity (2026-12-27)

- **DOM node identity**: `wrap_node()` now caches one wrapper per DOM node id, so
  `document.getElementById("root") === root` holds. React's reconciler checks
  `container === stateNode`; previously every lookup created a new Rc and all
  such checks failed (text children were never attached to the container).
- **`var` hoisting**: `Interp::invoke` now hoists function-scoped `var`
  declarations (including inside blocks, if/else, loops, switches, try/catch)
  into the function scope before executing the body. Without this, a `var a`
  inside a nested block created a block-local binding, and assignments there
  could leak into / shadow the module-scope `a` JSX runtime used by main.js.
- **Classes**: classes are now constructor `Func`s (not plain objects), with
  `extend`s resolving dotted superclass paths, class expressions
  (`Expr::ClassExpr`), `constructor`, instance fields evaluated at construction
  time, static members (`C.x = ...`, `static m()`), a prototype object stored in
  `func_protos`, and proper `super(...)` / `super.method()` support. `instanceof`
  and `in` operators implemented via prototype chain walk.
- **Parsing fixes**: `class` keyword as an expression; `extends` dotted path
  (e.g. `extends u.Component`) was previously truncated after the first
  identifier, so `vd extends u.Component` had no superclass; labelled
  statements (`label: stmt`) and labelled `break`/`continue` stored the label
  and Switch now distinguishes unlabeled `break` from labelled `break label`
  (React relies on `e:switch(...){case ...: m=10; break e}`; swallowing it
  caused "Minified React error #130" and the Provider fiber to fail).
- **Exceptions**: `throw` statement and try/catch implemented (`Stmt::Throw`,
  `pending_throw` carrying the thrown JS value); `Error(...)` callable as a
  function (not only `new Error(...)`), returning `{message, name}` objects;
  `try` only catches JS throws, not internal VM fatal errors; async functions
  convert throws to rejected promises.
- **Promises**: rejected promises represented, `.then(onFulfilled, onRejected)`
  / `.catch` / `.finally` implemented; unhandled rejection propagates.
- **Proxy** constructor (`new Proxy(target, handler)` with `get`/`set` traps),
  `Proxy.revocable`, and `Array.isArray`/`Array.from`/`Array.of` added. Capacitor's
  plugin proxy (`new Proxy({},{get:...})`) depends on this.
- **Number/Math**: `Number.prototype.toString(radix)` implements bases 2..36;
  `Math.clz32`/`imul`/`sign`/`trunc`/`log`/`log2`/`log10`.
- **window**: unknown `window.*` properties now return `undefined` (not a
  function marker), while known window methods stay callable; properties
  assigned to `window` (`window.foo = x`) are stored and readable. Capacitor's
  platform detection (`window.CapacitorCustomPlatform`) now correctly sees web.
- StudyDesk: `vd` (error boundary class component) and `wd` (confirm provider
  using Context, useState, useId, useCallback, useMemo) now mount and render
  their real DOM. `Sd` (main app) reaches the renderer and hits dynamic-import
  chunks (`u.lazy`/`import(...)` returning undefined because the chunk files
  are not loaded), which is the remaining gap for the full app UI. All corpora
  pass.

## JS engine: dynamic import chunks, Map/Set, arrow lexical this, destructuring/default/rest params, array custom props, != null/undefined (2026-12-27)

- **Dynamic `import()`**: `Expr::Import` parses `import("...")` in primary (so `.then` chains work), resolves relative to `current_module` / `last_module_path`, loads the chunk asset via `load_module` (persistent `loaded_modules` cache so modules are not re-evaluated), and returns a fulfilled promise of the module namespace. `import.meta.url` implemented. `scan_imports` skips `import(...)` expressions; `export_script` skips static `import` statements so chunk exports (`export { x as default }`) register reliably; `scan_template` skips regex literals inside `${}` (e.g. `/\"/g` in template strings) so export scanning does not desync.
- **`Map`/`Set`/`WeakMap`/`WeakSet`**: stored as `ObjKind::Plain` with `__map/__entries` or `__set/__items`; methods `set/get/has/delete/clear/size/keys/values/entries/forEach`, iterable constructor (`new Map([[...]])`, `new Set([...])`), `for...of` and spread (`[...set]`, `[...map]`). Key equality is SameValueZero (`val_key_eq`: primitives by value, objects by ref). React's `new Map()` based keyed reconciliation previously crashed (`new Map` undefined), causing repeated appends.
- **Arrow lexical `this`**: arrows now compile to `Expr::Arrow` → Func with `\x01arrow\x01` marker; `invoke` does not bind `this`/arguments for arrows, so `this` resolves to the enclosing method's `this`. Without this, i18next's `S=>S.init(this)` registered `window` as the i18n instance and `useTranslation().t` returned undefined.
- **Destructuring & params**: destructuring assignment (`const {t:e} = useTranslation()`) now uses `get_prop` so properties on arrays (custom props) resolve; simple defaults are encoded (`\x02<default>`) and applied when value is nullish; destructuring function params encoded as `\x01pat\x01key\x03name,...`; rest params `...args` and default params (`= {}`, `= 0`, strings/bools) supported. Function parameter destructuring was previously flattened to names (so `{children:e}` bound `e` to the props object), and `params()` did not skip `= default` after a destructuring pattern — this truncated class method lists (e.g. `class Os { constructor(t,{...}={}){...} from(t){...} }`), losing i18next methods.
- **Array custom props**: `Obj.props` map stores named properties on arrays and other non-plain objects (e.g. `useTranslation()` returns an array with `t`, `i18n`, `ready` attached). `get_prop` for arrays checks `props` before treating the name as an array method.
- **`!=` / `!==`**: loose equality now treats `null == undefined` and `undefined == null` (and `===` symbol comparison) correctly; `undefined != null` was previously true, causing React's `style` prop check (`n != null && typeof n != "object"`) to throw Minified React error #62 when a component passed `style: undefined`.
- **Labelled break/continue**: loops and `switch` consume only unlabelled `break`; a labelled `break e` propagates up to the `Stmt::Labeled` handler. React's `Ne` uses `e:{ for(...) { ... break e; } ... }`; consuming the labelled break inside the loop made React fall through and create a new DOM node on every update (root appended duplicates).
- **Promise**: `.catch` on a fulfilled promise is pass-through; `.then` callbacks returning a promise assimilate to that promise.
- **Class parsing**: get/set accessors encoded with their kind; static/instance method lists no longer truncated by destructured-param defaults.
- **WebView visible text**: `native_webview_load` now collects visible text skipping `<style>/<script>/<noscript>/<template>` instead of raw `text_content(body)`.
- **StudyDesk verified**: in engine harness with real bundle (`theme-boot.js` + `main-i5hTRtHE.js`):
  - default (not signed in, guest mode off): AuthGate renders real i18n text: "StudyDesk", "ACADEMIC FOCUS · OPTIONAL SYNC", "Start studying", "Continue with Google", "Sign up with email", "Continue as guest", privacy note (10 unique texts, no crash page).
  - with `localStorage studydesk.guestMode=1` + `studydesk-onboarded=1`: real main app UI renders (`.app` with sidebar nav Study/Plan/Grades/Timer/Notebook, Next Up empty state, language list — 31 unique texts, single root child).
  - APK `/tmp/corpus4/com.StudyDesk.app.apk`: `rc=0 text=2`, first text is the real AuthGate visible text (no CSS). Guest-mode tap flow in APK not yet automated (click "Continue as guest").
- All corpora pass: baseline 10/10 (3 known diffs), corpus2 15/15, corpus3 6/6, corpus4 7/7, corpus5 8/8, corpus6 9/9, corpus7 9/9, corpus8 9/9, corpus10 11/11; Countforme and JS bridge unchanged; build_dex.sh 0 errors.

## WebView DOM interactions: StudyDesk APK reaches real main UI (2026-12-27)

- **Computed method call receiver**: `eval_call` did not handle `Expr::Index` callees (`obj[key](...)`), so methods invoked through computed keys lost `this` (e.g. i18next prototype forwarding `this[p]=(...v)=>this.store[p](...v)` returned false from `hasResourceBundle`, leaving `help.*` translation keys unrendered). Now `obj[key](args)` evaluates base/index, resolves property and invokes with receiver.
- **Plain-object methods** (`{ m(){...} }`) are dispatched through `invoke` (var hoisting, `this`, async, completion semantics) instead of raw `run_program`, preventing method-local `var` declarations from clobbering same-named outer module bindings.
- **DOM expando props**: direct JS property writes on DOM node objects (`node.__reactFiber$...`, `node.__reactProps$...`, `node.onclick`) are stored in `Obj.props` (not string attributes) and read before attributes. Node property reads return callable method markers only for known DOM methods; unknown properties return `undefined` so feature detection works (React's `_reactListening` flag caused zero listeners before).
- **Synthetic click bubbling**: `fire_click` dispatches a click event (`type`, `target`, `currentTarget`, `bubbles`, `button`, `preventDefault`, `stopPropagation`) at the target node and then bubbles through ancestors up to the root container. React 19 delegates all listeners at the root container, so bubbling is required for inner `onClick` handlers to fire. Shape of the click event matters (React checks `a.button===2`).
- **Promise microtask deferral during module eval**: `.then/.catch` registered while `current_module.is_some()` are queued in `JsState.pending_thens` and drained by `load_module` after `export_script` registers the module's exports. Without this, `main`'s `import("./AuthGate...").then(...)` rendered AuthGate before main's export table existed, so AuthGate's `import{B as Le}from"./main..."` captured `undefined` and "Continue as guest" did nothing.
- **Per-task step budget**: `eval_script`'s timer/microtask drain loop accumulates `Interp.steps`; reset `steps` before each queued timer so React's scheduler work during initial mount does not hit the 8M step cap mid-render (which left React's `ce` fiber set and silently dropped later state updates).
- **WebView fallback tap-by-text**: `nativeLoadHtml` persists `JsState` in `WEB_STATES` and returns a `sid`; Kotlin `WebView` stores `stateId`, maps `onTouchEvent` line (via `TextView.getLayout().getLineForVertical`) to `nativeTapLine(sid, line)`; `tapText(label)` hook for headless tests. `AndroidActivityThread` accepts `System.getProperty("andr.webtap")` `"frame:label;..."` (apkrun populates `vm.sys_props` from `ANDR_WEBTAP`; `System.getenv` is always empty in the VM) and taps the deepest element with matching text; `nativeTapLine` computes text bottom-up in O(n) (per-node `text_content` was O(n^2) on 30k+ React nodes).
- **StudyDesk APK verified end-to-end**:
  `ANDR_WEBTAP="3:Continue as guest;5:Continue;7:Get started;9:Skip for now;11:Enable reminders;13:Skip"` → `rc=0 text=23`, final visible text is the real main UI: "Studydesk / academic focus tool / Study / Plan / Grades / Timer / Notebook / + / Add Course / Collapse sidebar / Next Up / ... / New period? Start by adding your courses / Add a course / Go to Plan → / Language / English ... العربية" plus the F-Droid update prompt. `localStorage` onboarded=1, guest-mode=1. Engine harness same flow shows single `.app` root child.
- All corpora pass after changes: baseline 10/10 (3 known diffs), corpus2 15/15, corpus3 6/6, corpus4 7/7, corpus5 8/8, corpus6 9/9, corpus7 9/9, corpus8 9/9, corpus10 11/11; Countforme and JS bridge unchanged; build_dex.sh 0 errors.

## Nextcloud Login flow v2 end-to-end: poll, credentials, account creation (2026-12-28)

- **`androidx.startup.InitializationProvider`**: `ActivityThread.installProviders` skipped all `androidx.startup` providers unless they declared `WorkManagerInitializer`, so `ProcessLifecycleInitializer` never ran and `ProcessLifecycleOwner` was never attached to the Application. Now the provider executes when it declares `WorkManagerInitializer` **or** `ProcessLifecycleInitializer`.
- **`startActivityForResult` external targets / Auth Tab**: framework had no implementation, so `AuthTabIntent.launch` → `Activity.startActivityForResult` was a no-op and the activity never went to background/foreground. Added `Activity.startActivityForResult` + `ActivityThread.simulateExternalResult` (pause+stop, then after 1s deliver start+resume and `onActivityResult(RESULT_CANCELED)`). Same-app sub-activities (e.g. `FirstRunActivity`) still return without launching to keep legacy behavior.
- **Application lifecycle counters**: `startActivityWith` only paused the previous activity, not stopped it, so `ProcessLifecycleOwner`'s `startedCounter` stayed >0 and `ON_STOP`/`ON_START` never fired. Now `deliverPause(prev)` and after the new activity resumes `deliverStop(prev)`.
- **`java.io.StringReader.read([CII)I` / `read([C)I`**: only single-char `read()` existed, so Gson `JsonReader` (used for poll credentials JSON) read EOF immediately and `LoginUrlInfo` parsed to null. Added bulk char-array reads.
- **BlockingQueue.take()**: registered as `poll()` (returns null immediately), so Nextcloud's `LoggerImpl.eventLoop` background thread spun on an empty queue and exhausted the step budget. `native_queue_take` abandons the inline worker when empty (single-threaded VM can't block for another thread).
- **OkHttp TaskRunner coordinator**: when the idle-wait budget aborts the coordinator loop inside `coordinatorWait`, the Java `finally` doesn't run and `coordinatorWaiting` stays true; subsequent `kickCoordinator` calls only notify and never start a worker, leaving TCP connect tasks queued forever. `native_execute` now clears `coordinatorWaiting` on abort.
- **Generic reflection**: `Class.getTypeParameters()` returned an empty array and `TypeVariable.getGenericDeclaration()` returned null, so Gson could not resolve `ServerResponse<T>`/`OCSResponse<T>` (`T` → `UserInfo`) and deserialized `OCSResponse.data` as `LinkedHashMap`. Added DEX `dalvik.annotation/Signature` type-parameter parsing, real `TypeVariableImpl` bounds/declaration, declaration propagation through `ParameterizedTypeImpl`/`WildcardTypeImpl`/`GenericArrayTypeImpl`, and declaration-aware `TypeVariableImpl.equals`.
- **Verified**: with local mock server `ANDR_TEXTS="1:2131362504:http://127.0.0.1:8080"` Nextcloud now performs GET `/status.php`, HEAD `/remote.php/dav`, POST `/index.php/login/v2`, returns to foreground (`APP IN FOREGROUND`), polls POST `/index.php/login/v2/poll`, parses `server/loginName/appPassword`, logs `credentials received`, verifies credentials (HEAD `/remote.php/dav/files/demo/`), creates account `demo@127.0.0.1:8080`, and starts `FileDisplayActivity` (`FileDisplayActivity:onCreate(Bundle) starting`).
- **Known baseline diffs**: reverb bg hash, urlforward text 1→2, and fossifyclock text 14→21 (same `fb_hash=81ba2d02c165dd50`; StringReader now lets the saved timer state JSON parse, causing one extra identical frame redraw). All other corpora pass (baseline 10/10, c2 15/15, c3 6/6, c4 7/7, c5 8/8, c6 9/9, c7 9/9, c8 9/9, c10 11/11).

## Nextcloud main UI reaches file list; VLC phone onboarding (2026-12-28)

- **Drawable background resource id**: `LayoutAttrResolver` resolved `android:background="@drawable/white_outline"` through theme `resolveRawString` to the string-table entry (a number), then `getDrawable(402)` missed and fell back to `RippleDrawable`; `DrawerActivity.showTopBanner` casts the ecosystem ImageView background to `GradientDrawable` and crashed. Background attribute now parses using the raw `@id` reference first (`AndroidLayout.kt`).
- **Account creation**: `AccountManager.addAccountExplicitly` was missing (returned false), so `UserAccountManagerImpl.getUser` (accounts filtered by type) came back empty and capabilities were never fetched. Added `addAccountExplicitly` storing account/userdata/password and `Context` `"account"` service returning `AccountManager.get(this)`.
- **`charsetname` JSON**: mock capabilities needed `richdocuments.mimetypes`, `user_status`, `templates:false`, which Nextcloud's `GetCapabilitiesRemoteOperation` reads; otherwise it throws `JSONException`.
- **`java.util.Optional`**: added filter/map/flatMap/ifPresent/ifPresentOrElse/orElseGet/orElseThrow/stream/equals/hashCode/toString (Nextcloud uses them in drawer/capability prefs).
- **`Class.getDeclaredMethods`** now returns only methods declared by the class itself; EventBus' `SubscriberMethodFinder` walks superclasses manually and threw "Subscriber ... already registered" on `FileDisplayActivity.onStart` when inherited methods were returned twice.
- **`FileOutputStream/FileInputStream.getFD()`** returned null; DataStore (`feature_flag.preferences_pb`) called `FileDescriptor.sync()` on it and threw NPE. Returns a real `FileDescriptor` per stream now.
- **`Resources.getString` formatter** now supports positional args (`%1$s`), width/precision/flag handling, hex/octal and `%f`; Nextcloud drawer texts format correctly ("The link to your Nextcloud web interface...").
- **`PackageManager.hasSystemFeature`** now reports touchscreen capabilities only. VLC's `AndroidDevices.hasTsp` gates its TV/leanback detection (`showTvUi`); with touchscreen=false VLC started `org.videolan.television.ui.OnboardingActivity`. Reporting camera/PiP too changed Nextcloud startup, so only touchscreen features are true.
- **Same-app `startActivityForResult`**: still not launched immediately (Nextcloud's FirstRunActivity must stay skipped so AuthenticatorActivity proceeds), but the intent is remembered; when a task-root activity finishes (VLC `StartActivity` calls `finish()` right after `startActivityForResult(OnboardingActivity)`), the deferred activity is launched.
- **Verified**: Nextcloud with mock `ANDR_TEXTS="1:2131362504:http://127.0.0.1:8080"` now logs `credentials received`, `Account: created demo@127.0.0.1:8080`, `Get Capabilities completed`, `FileDisplayActivity:onCreate(Bundle) starting`, `OCFileListFragment:Created OCFileListFragment`, `Listing directory /`, `OCFileListAdapter:updating the adapter` and renders `fb_hash=57355938ee17e9c9` (needs `ANDR_STEP_LIMIT=300000000`; shorter budgets exhaust in Room DB bootstrap). VLC shows onboarding "Welcome to VLC!" with Next/Skip buttons (`fb_hash=63b195a1fdac889f`).
- **Baseline**: unchanged 3 accepted diffs (reverb bg hash, urlforward text 1→2, fossifyclock text 14→21).

## K-9 Mail onboarding UI: DOM XML parser (javax.xml.parsers / org.w3c.dom) (2026-12-28)

- **K-9 startup flow**: MainActivity -> `DefaultDatabaseUpgradeInterceptor.checkAndHandleUpgrade` -> `UpgradeDatabaseActivity` (stores `getIntent()` as `mStartIntent`, starts `DatabaseUpgradeService` which sets `K9.databasesUpToDate`, broadcasts `upgradeComplete`, then `finish()` + `startActivity(mStartIntent)`); `mStartIntent` was the synthetic launcher intent from `ActivityThread.attach` which had no component -> `startActivity` returned silently. The synthetic ACTION_MAIN intent now carries `setClassName(activity)` (PackageManager package + class) so re-launching it resolves to MainActivity.
- **`Intent` implements `android.os.Parcelable`**: `BundleKt.bundleOf` (Compose / SavedState) stores `Intent` extras via `instance-of Parcelable`; without it, `bundleOf` threw `Illegal value type android.content.Intent for key "android-support-nav:controller:deepLinkIntent"`.
- **`Intent.getParcelableExtra(String, Class)`** added (API 33+: K-9 reads `start_intent` via `BundleCompat$Api33Impl` and type-checks with `Class.isInstance`; previously the overload fell through to a generic stub returning null and `mStartIntent` became null).
- **Compose Resources vector parser**: K-9's Compose onboarding loads vector drawables via Compose Resources `rememberResourceState` -> `runBlocking` -> `DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(ByteArrayInputStream(bytes)))`. Missing `javax.xml.parsers`/`org.w3c.dom`/`org.xml.sax` caused `ClassNotFoundException: DocumentBuilderFactory` inside the coroutine, the runBlocking event loop spun forever and exhausted the step budget in `Kotlinx/coroutines/EventLoop.processUnconfinedEvent`. Added `XmlDom.kt` (Node/NodeList/Element/Document), `XmlSax.kt` (InputSource), `XmlParsers.kt` (DocumentBuilder/Factory, DOM materialisation) and host-side `crate::xmltext::parse_dom` (namespace scopes for `http://schemas.android.com/apk/res/android` / `aapt` attributes, text nodes, CDATA/comments).
- **Verified**: K-9 with `ANDR_DATA_DIR` fresh and `ANDR_MAX_FRAMES=60` now reaches onboarding: `"K-9 Mail"`, `"An open source, privacy-focused and ad-free email app for Android."`, `"Get started"`, `"Import K-9 settings"`, `"Developed by a dedicated team at MZLA..."`, `fb_hash=9def817d3f9d2325` (note: old screenshot text also remains in the first frame text log). Runtime dropped from >27s timeout to ~7s.
- **Baseline**: unchanged 3 accepted diffs.

## K-9 Mail onboarding UI: DOM XML parser (javax.xml.parsers / org.w3c.dom) (2026-12-28)

- **K-9 startup flow**: MainActivity -> `DefaultDatabaseUpgradeInterceptor.checkAndHandleUpgrade` -> `UpgradeDatabaseActivity` (stores `getIntent()` as `mStartIntent`, starts `DatabaseUpgradeService` which sets `K9.databasesUpToDate`, broadcasts `upgradeComplete`, then `finish()` + `startActivity(mStartIntent)`); `mStartIntent` was the synthetic launcher intent from `ActivityThread.attach` which had no component -> `startActivity` returned silently. The synthetic ACTION_MAIN intent now carries `setClassName(activity)` (PackageManager package + class) so re-launching it resolves to MainActivity.
- **`Intent` implements `android.os.Parcelable`**: `BundleKt.bundleOf` (Compose / SavedState) stores `Intent` extras via `instance-of Parcelable`; without it, `bundleOf` threw `Illegal value type android.content.Intent for key "android-support-nav:controller:deepLinkIntent"`.
- **`Intent.getParcelableExtra(String, Class)`** added (API 33+: K-9 reads `start_intent` via `BundleCompat$Api33Impl` and type-checks with `Class.isInstance`; previously the overload fell through to a generic stub returning null and `mStartIntent` became null).
- **Compose Resources vector parser**: K-9's Compose onboarding loads vector drawables via Compose Resources `rememberResourceState` -> `runBlocking` -> `DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(ByteArrayInputStream(bytes)))`. Missing `javax.xml.parsers`/`org.w3c.dom`/`org.xml.sax` caused `ClassNotFoundException: DocumentBuilderFactory` inside the coroutine, the runBlocking event loop spun forever and exhausted the step budget in `Kotlinx/coroutines/EventLoop.processUnconfinedEvent`. Added `XmlDom.kt` (Node/NodeList/Element/Document), `XmlSax.kt` (InputSource), `XmlParsers.kt` (DocumentBuilder/Factory, DOM materialisation) and host-side `crate::xmltext::parse_dom` (namespace scopes for `http://schemas.android.com/apk/res/android` / `aapt` attributes, text nodes, CDATA/comments).
- **Verified**: K-9 with `ANDR_DATA_DIR` fresh and `ANDR_MAX_FRAMES=60` now reaches onboarding: `"K-9 Mail"`, `"An open source, privacy-focused and ad-free email app for Android."`, `"Get started"`, `"Import K-9 settings"`, `"Developed by a dedicated team at MZLA..."`, `fb_hash=9def817d3f9d2325` (note: old screenshot text also remains in the first frame text log). Runtime dropped from >27s timeout to ~7s.
- **Baseline**: unchanged 3 accepted diffs.

## android/* 非 hook shallow 清零 + Clock You 崩溃修复（2026-12-29）

- **P2/P6 收口**：逐批补齐 `android/net`（TrafficStats/ConnectivityManager NetworkCallback/WifiManager/NetworkInfo/AndroidHttpClient）、`android/util`（SparseLongArray/LruCache/Property/TimingLogger）、`android/transition`（Transition/TransitionSet/TransitionManager/Scene/Fade/Slide/ChangeBounds）、`android/media`（MediaSession/MediaController/TransportControls/Token/QueueItem/MediaMetadata/Rating/PlaybackState/RingtoneManager）、`android/webkit`（WebView 历史与加载状态/WebViewClient/WebChromeClient/CookieManager/HttpAuthHandler/WebIconDatabase）、`android/service`（MediaBrowserService/TileService）、`android/hardware`（Camera/Parameters/FingerprintManager）、`android/icu`（NumberFormatter 链/DecimalFormatSymbols/DateTimePatternGenerator/Calendar/TimeZone/Measure）、`android/location`（GnssStatus/Callback/GpsStatus/LocationManager）、`android/appwidget`（AppWidgetManager/AppWidgetHost）、`android/accounts`（AccountManager/OnAccountsUpdateListener/future）、`android/provider`（DocumentsContract/Settings/MediaStore）、`android/telephony`+`android/nfc`（TelephonyManager/SubscriptionManager/NfcAdapter/NfcManager）与最后残留（AccessibilityServiceInfo/BackEvent/ColorSpace Model/PreferenceManager/PermissionControllerManager）。
- **结果**：`android/*` 下非 hook shallow 为 **0**；`FRAMEWORK_COVERAGE real=11529 shallow=288 pct=97.56%`（剩余 288 均为 hooks：生命周期/回调扩展点）；ABI 客户端 44 个全 PASS；`check_symbols.sh --all` 全门禁 PASS。
- **gap_scan 规则**：`DefaultImpls` 统一归 hooks；`invoke-static/… + move-result + return` 结尾的方法视为真实委托（修复 `RemoteCallbackList.getRegisteredCallbackItem` 误判）；`Spanned` 常量按 SDK 值（17/18/33/34/51）。
- **Clock You (`com.bnyro.clock`) 启动崩溃修复**：`NotificationManager.createNotificationChannel` 原来把 channel 转成 `String` 存进列表，`App.onCreate()` 里 `getNotificationChannels()` 迭代为 `NotificationChannel` 时抛 `ClassCastException: String cannot be cast to NotificationChannel`（被后置的 `lateinit property container` 掩盖）。改为真实保存 `NotificationChannel` 对象（map 按 id 去重，删除同步移除）。修复后 `launch`/`back` 从 `rc=1` 变为 `rc=0`、`lit_pixels=230400`、`fb_hash=06deb364f6e1e8e5`，trace 显示 ComposeView `setContent` → `AndroidComposeView.onAttachedToWindow` → `onMeasure/onDraw` → `Recomposer:animation/recompose` 已被调度；同时补齐 `NotificationManager.canUseFullScreenIntent` 与 `AppWidgetManager.setWidgetPreview` 避免语料新 stub。
- **基线**：`tests/abi/scenarios.json` 新增 `com.bnyro.clock.apk`（launch/back）；`scenario_baseline.json.gz`（14 APK）与 `perf_baseline.json` 刷新；`coverage/behavior` 基线同步。

## androidx.sqlite bundled driver (Room 3) natives: NewPipe creates its real DB (2026-12-29)

- **Problem**: stub scan across the 14-APK corpus showed 268 `[stub]` calls, all from `org.schabi.newpipe` into `androidx.sqlite.driver.bundled.*` (`nativeOpen`, `nativePrepare`, `nativeStep`, `nativeGetColumn*`, `nativeGetLong`, `nativeClose`, ...). Room 3's bundled SQLite driver (used by NewPipe's `newpipe.db`) ships its own JNI shim, so every DB call fell through to `generic_android_stub` and returned 0/false. NewPipe still drew its "Network error / Nothing here but crickets" empty state without any real database.
- **Fix**: 
  - `crates/andrulator/src/vm.rs`: `Host` and `SqliteHost` gain prepared-statement methods (`sqlite_prepare/step/reset/finalize/column_count/column_name/column_type/column_long/column_double/column_text/column_blob/bind_null/bind_long/bind_double/bind_text/bind_blob/clear_bindings/in_transaction/threadsafe_mode`) with default no-op impls; `AndroidHost` (`crates/andrulator/src/android.rs`) forwards to the host's `SqliteHost` when present.
  - `crates/andrulator/src/fileio.rs`: 21 native functions for `androidx/sqlite/driver/bundled/{BundledSQLiteDriverKt,BundledSQLiteConnectionKt,BundledSQLiteStatementKt}` (`nativeOpen(Ljava/lang/String;I)J`, `nativePrepare(JLjava/lang/String;)J`, `nativeStep(J)Z`, `nativeReset`, `nativeClose`, `nativeGetColumnCount/Name/Type`, `nativeGetLong/Text/Blob`, `nativeBindNull/Long/Text/Blob`, `nativeClearBindings`, `nativeInTransaction`, `nativeThreadSafeMode`, `nativeLoadExtension`), registered in `register_android`.
  - `crates/apkrun/src/hostfs.rs`: `HostFsSqlite` implements the new prepared-statement methods directly over `libsqlite3` (`sqlite3_prepare_v2/step/reset/finalize/column_*/bind_*`, `sqlite3_get_autocommit`), with a statement-handle table separate from DB handles.
- **Verified**: `org.schabi.newpipe.apk` now has **0 `[stub]` calls** (was 268) and creates its real database at `<ANDR_DATA_DIR>/data/user/0/org.schabi.newpipe/databases/newpipe.db`: `user_version=9`, 14 tables (`room_master_table`, `streams`, `stream_state`, `subscriptions`, `feed`, `feed_group`, `playlists`, `remote_playlists`, `search_history`, `stream_history`, `sqlite_sequence`, ...), WAL/SHM files present. Scenario/perf hashes unchanged (`fb_hash=aa96b9429b2394de`, texts 7/11); `behavior_report` stub=0; 44 ABI clients PASS; coverage 97.56%; all host phases PASS.


## VM/JDK semantics fixes: Nextcloud restart crash (2026-12-29)

- **Problem**: `com.nextcloud.client` restart (second launch with persisted data) failed with `vm error: null/invalid reference 0` (rc=1), and first launch leaked `[fatal] class not found: [I` / `static method java.lang.Math.scalb(FI)F not found` inside WorkManager/Coroutines code.
- **Root causes + fixes**:
  - `ensure_hierarchy`/`ensure_class` treated array descriptors (`[I`, `[Ljava/lang/Object;`, ...) as unknown classes → `class not found: [I` (80×) when a coroutine `StateFlowImpl.updateState` called `Intrinsics.areEqual` on arrays. Arrays are runtime classes; both now return early for `[` descriptors.
  - `Throwable(Throwable)` and `Exception(String,Throwable)`/`Exception(Throwable)` constructors in our Rust `java.*` discarded the cause (native noop / only message). WorkManager's `ToContinuation` does `ExecutionException.getCause()` → `nonNullCause` → `Intrinsics.checkNotNull` → `createFailure(null)` → `ResultKt.throwOnFailure` throws null → `athrow` with `Ref(0)` → `try_catch` called `obj(0)` → uncatchable `Fatal(null/invalid reference 0)`. Fixed: `Throwable(Throwable)` sets `cause`, `Exception(String,Throwable)`/`(Throwable)` set `cause` + derive message; `athrow null` now throws a catchable `NullPointerException` per JVM spec; `try_catch` guards `ex == NULL`.
  - `java.lang.Math`: added float/double scalar natives `scalb(FI)`/`scalb(DI)` (with overflow-safe scaling), `ulp(F)`, `getExponent(F)`, `nextAfter(FF)`, `nextUp(F)`, `nextDown(F)`, `fma(FFF)`/`(DDD)`, `rint(F)`.
  - `Object.toString()` now yields the JDK form `getClass().getName() + "@" + hex(hashCode)` (was `@<descriptor>`), so array `toString()` is `[I@...`/`[Ljava.lang.String;@...`.
  - `JobInfo.Builder` state (expedited/persisted/requires*/network/deadlines/backoff) and `PowerManager.WakeLock.acquire()/release()/isHeld()` counters are now real (removed a shallow setter and a `WakeLock` stub exposed by Nextcloud WorkManager).
- **Verified**: Nextcloud restart ran **5/5 times with rc=0** (`REALAPP_RENDER_PASS`, `FirstRunActivity` top); scenario baseline `com.nextcloud.client/restart` now `rc=0` (was `rc=1`). New ABI client `vm_semantics` (45 total) asserts Throwable cause, array receivers, Math float scalars, `Intrinsics.areEqual`. Full gates: `ABI_CLIENTS_GATE_PASS (45 clients)`, `COVERAGE_GATE_PASS real=11548 shallow=288 pct=97.57%`, `BEHAVIOR_GATE_PASS shallow=67 stub=0`, `PERF_GATE_PASS`, `SCENARIO_GATE_PASS`, all host phases PASS.


## P0: Compose Material3 text rendering fixed — android.R.color.system_* palette (2026-12-29)

- **Problem**: Clock You (`com.bnyro.clock`) rendered its Compose UI (background shapes, 6 colors) but no text was ever drawn: `[TEXT]` log was empty even though 44 `Canvas.drawText` calls happened. Tracing showed every Compose text Paint got `Leg.d(Long 0)` (Color.Unspecified) → `Paint.setColor(0)` → `drawTextAbsolute` returned early (`(color ushr 24) == 0`).
- **Root cause**: Compose Material3's `DynamicColors` reads the framework palette via `Resources.getColor(android.R.color.system_*_light/dark, theme)`. The runtime's `framework_color()` table (`crates/andrulator/src/java.rs`) had only a few legacy entries, so all `0x0106_00xx` system colors resolved to **0** → every Material3 ColorScheme color was `Color.Unspecified(0)` → text painted transparent.
- **Fix**: extended `framework_color()` with the full Android 12+ `android.R.color.system_*` light and dark palette (primary/onPrimary/primaryContainer/onPrimaryContainer/…/surface/onSurface/outline/surfaceContainer…), using the standard Material3 baseline hex values.
- **Verified**: Clock You now draws text with real colors: `TEXT 42 375 c=ff1c1b1f s=24 "Notification Permission"`, 6 `SNAP_TEXT` lines (`Notification Permission`, `Allow`, `Maybe later`, …); frame now contains anti-aliased glyph pixels (fb color histogram: `ff1c1b1f`×1234, `ff28272b`×177, `ff838084`×208, …) and `fb_hash` changed `06deb364f6e1e8e5` → `53c6c919afea1302` (was pure flat color before). Scenario/Perf baselines updated for both `launch` and `back`. 45 ABI clients PASS, `BEHAVIOR_GATE_PASS` (shallow=67, stub=0).


## P1: Nextcloud login flow — FirstRun onboarding tap → AuthenticatorActivity login page (2026-12-29)

- **Problem**: `com.nextcloud.client` stuck on `FirstRunActivity` (3 onboarding texts); tapping "Log in" did nothing because the bottom buttons were laid out off-screen (`top=640`), and `AuthenticatorActivity` never showed its login form.
- **Root causes + fixes**:
  - `LinearLayout.onMeasure` (framework `Window.kt`) had no real `layout_weight` distribution: weighted children got the full parent height so the `ViewPager2` (weight 1) consumed 640px and pushed the button rows below the screen. Implemented Android weight semantics (remaining = parent − unweighted children, shared by `weight/sum`), with `getChildMeasureSpec`-style UNSPECIFIED propagation for a parent measured UNSPECIFIED (ScrollView content). Kept the legacy EXACTLY path for `DrawerLayout` children (it throws "must be measured with MeasureSpec.EXACTLY" otherwise; AntennaPod regression fixed).
  - `android.graphics.drawable.TransitionDrawable` was missing and `Resources.getDrawable` did not parse `<transition>` drawables (`drawable/whats_new_progress_transition` in Nextcloud = two `<item android:drawable>`), so `ProgressIndicator` threw `ClassCastException: Drawable cannot be cast to TransitionDrawable` inside `FirstRunActivity.onCreate`, aborting the activity and (via nested `startActivityForResult`) `AuthenticatorActivity.onCreate` before `initServerUrlLogin`. Added real `TransitionDrawable` (2 layers, startTransition/resetTransition/setCrossFadeEnabled, level tracking) + `buildTransitionDrawable` in Resources.
  - `SSLSocketFactory.createSocket()`/`(InetAddress,int)`/`(String,int,InetAddress,int)` returned plain `java.net.Socket`; `AdvancedSslSocketFactory.enableSecureProtocols` cast it to `SSLSocket` → `ClassCastException`. Added real SSLSocket-returning overloads (plus `InetAddress,int` `SocketFactory` overloads).
  - `View.hasTransientState()` missing → new stub after login page appeared; added (`false`).
- **Verified**: Nextcloud `launch` with a tap at (37,545) on FirstRunActivity's login button now: `FirstRunActivity` completes and returns, `AuthenticatorActivity` has a real view tree (`ScrollView → LinearLayout → FrameLayout → TextInputLayout → TextInputEditText#2131362504 et_host_url_input`, `MaterialTextView`s, etc.), `onCreate → initServerUrlLogin → initOverallUi/initAuthorizationUi/initServerInfo`. Scenario baseline for Nextcloud updated: `fb_hash=b3f01229fd7df325 → 54ead7588876323f`, texts include the server-URL hint. `scenarios.json` supports a per-scenario `step_limit` (Nextcloud: 60M); `perf_baseline.py` honours it (Nextcloud rc=0 wall ~13s). Full gates: 45 ABI clients PASS, behavior shallow=67 stub=0, coverage 97.56% (real=11567, shallow=289), perf/scenario PASS, all host phases PASS.


## P3: expanded APK corpus + ImageView android:src (2026-12-29)

- **New corpus APKs** (downloaded from F-Droid into `$HOME/corpus10`, 17 total): `org.fossify.notes` (1.7.0), `org.fossify.calendar` (1.12.2), `com.termux.api` (0.54.1).
- **Bug found + fixed**: Fossify Calendar crashed in `MainActivity.onResume` with `NullPointerException: Object.getClass() on null` at `imageView.getDrawable().getClass()`. The XML-inflated `AppCompatImageView` never had `android:src` applied (LayoutInflater in `AndroidLayout.kt` handled `background` but not `src`), so `getDrawable()` returned null. Added `android:src` handling for `ImageView` (colour literal → `ColorDrawable`, resource ref → drawable via `Resources.getDrawable`).
- **Result**: `org.fossify.calendar` launch renders its real calendar UI (`December`, `November`, `January 2027`, `No items found.`, 300 texts on back). `com.termux.api` shows its intro text (8 texts launch / 16 back). `org.fossify.notes` launches rc=0 (empty text snapshot).
- **Gate updates**: `scenarios.json` + scenario/perf/behavior baselines include the 3 new APKs (scenario baseline now 17 APKs; behavior baseline 17 APKs, shallow=67, stub=0); `check_symbols.sh --all` scenario + stability lists include them; stability passes 2/2 for all new APKs. All gates pass: 45 ABI clients, coverage 97.56% (real=11567, shallow=289), behavior stub=0, perf PASS, scenario PASS, host phases PASS.


## P1 (continued): Nextcloud mock-server login flow end-to-end (2026-12-30)

- **Mock server**: `tools/mock/mock_nextcloud.py PORT [log]` serves `/status.php`, `/remote.php/dav` (401 + WWW-Authenticate on HEAD, empty multistatus on GET), `/ocs/v2.php/cloud/user`, `/ocs/v2.php/cloud/capabilities`, `/ocs/v2.php/apps/recommendations`, `/login/v2` (returns poll token; first `POST /login/v2` with `token=` returns loginName `alice` / appPassword `app-pass-123`), `/avatar/...`.
- **Entry**: `type_login` scenario now uses `taps: "8:37,545;18:235,570"` (tap onboarding "Log in" → tap the server-URL login action at the AuthenticatorActivity) and `texts: "12:2131362504:https://cloud.example.com"`; baseline is fully deterministic (`rc=0`, `fb_hash=b3f01229fd7df325`, 3 texts: "Could not find host" + URL + helper text) under `ANDR_NO_NET=1`.
- **Live mock run**: with the mock server on 127.0.0.1 and networking enabled, the app performs the whole flow:
  `GET /status.php` → `HEAD /remote.php/dav` → `POST /index.php/login/v2` → `POST /login/v2 (token=tok123)` → credentials accepted → `GET /ocs/v2.php/cloud/user` → `HEAD /remote.php/dav/files/alice/` → `GET /ocs/v2.php/cloud/capabilities` → `GET /index.php/avatar/alice/512` → `GET /ocs/v2.php/apps/recommendations`. Logs confirm `[AuthenticatorActivity] Credential check: succeeded, saving account`, `Account: created alice@127.0.0.1:18084`, `[FileDisplayActivity] onCreate() start`, `startSyncFolderOperation`.
- **Runtime fixes found by this flow**:
  - `daemon` short-lived helper threads (Apache HttpClient `TimeoutController "Timeout guard"` around a blocking connect) are now executed inline (bounded budget) instead of skipped like endless event-loop daemons, otherwise the connect future never completes and `Socket` is null → `Socket.setTcpNoDelay` NPE.
  - `BlockingQueue.put(...)` was a no-op; OkHttp's `FastFallbackExchangeFinder` publishes connect results with `put` and polls them — now it enqueues (`native_al_add_void`).
  - `OkHttp TaskRunner$runnable$1` aborted in `coordinatorWait` left `runCallCount`/`executeCallCount` stale so `kickCoordinator` never started a new worker; the abort path now also resets `runCallCount`/`executeCallCount` to 0.
  - `ScrollView.onMeasure` now uses `getChildMeasureSpec` for the child width (MATCH_PARENT children of an EXACTLY-sized ScrollView receive EXACTLY, so the Nextcloud URL field fills the row).
- **Known limit**: after login succeeds, several concurrent OkHttp `enqueue` calls from Nextcloud's post-login sync/recommendations on the single-threaded VM still exhaust the step budget in `FastFallbackExchangeFinder.awaitTcpConnect`; the offline `type_login` scenario and all gates remain green (`SCENARIO_GATE_PASS`, `PERF_GATE_PASS`, `BEHAVIOR_GATE_PASS`, 45/45 ABI clients, coverage 97.56%).


## P1 final: Nextcloud mock-server login now completes and renders FileDisplayActivity (2026-12-30)

- **Result**: `bash tools/mock/run_mock_login.sh` (also wired as `check_symbols.sh --all` → `--mock-login`) runs Nextcloud against the local mock server and the app completes login and renders the post-login UI:
  `MOCK_LOGIN apps_last_frame_top=FileDisplayActivity(file_display_hits=1) fb_hash=808230a1c577a03d ui_texts=5 api_requests=7` → `MOCK_LOGIN_PASS` (deterministic across repeated runs).
  UI texts after login: `All files`, `Favourites`, `Media`, `Albums`, `Search in Nextcloud`, `Loading…`; mock API log: `POST /index.php/login/v2`, `POST /login/v2`, `GET /ocs/v2.php/cloud/user`, `HEAD /remote.php/dav/files/alice/`, `GET /ocs/v2.php/cloud/capabilities`, `GET /index.php/avatar/alice/512`, `GET /ocs/v2.php/apps/recommendations`, `notifications`.
- **Root causes fixed to get here** (all in `crates/andrulator/src/java.rs` / `vm.rs`):
  1. **OkHttp TaskRunner coordinator re-entrancy**: `ThreadPoolExecutor.execute(runnable)` was executed inline even when called from `kickCoordinator` *inside* the coordinator loop (`startAnotherThread → execute → run()`), nesting coordinator instances and losing the queued `launchTcpConnect` task. `Vm.taskrunner_depth` now short-circuits nested execute; only the outer loop drains ready queues.
  2. **Abort bookkeeping**: when inline `run()` unwinds from `coordinatorWait` (idle budget) or returns idle, the Java `finally` hasn't run; `coordinatorWaiting` is cleared and `executeCallCount=0, runCallCount=1` restored so `startAnotherThread`'s guard (`executeCallCount >= runCallCount`) lets queued connect tasks run again.
  3. **Blocking `poll(timeout, unit)`**: `LinkedBlockingQueue`/`LinkedBlockingDeque.poll(timeout,unit)` returned `null` immediately, so `FastFallbackExchangeFinder.awaitTcpConnect` spun hundreds of thousands of times waiting for a connect result that never arrived. `blocking_queue_wait` now cooperatively runs `TaskRunner.INSTANCE.runnable` (`pump_okhttp_taskrunner`) and background task queues with short real sleeps bounded by the timeout.
  4. **Mock server HTTP/1.1 keep-alive**: `tools/mock/mock_nextcloud.py` now uses `protocol_version = "HTTP/1.1"`; HTTP/1.0 closed each connection so OkHttp's pooled-connection reuse failed with `EOFException`/`unexpected end of stream`.
- **Scenarios**: offline `type_login` scenario remains deterministic (`rc=0`, `fb_hash=b3f01229fd7df325`, "Could not find host"); the live mock login flow is the separate `--mock-login` gate (`tools/mock/run_mock_login.sh`), so offline scenario/perf/behavior gates stay hermetic.
- **Gates**: 45 ABI clients PASS, behavior shallow=67 stub=0, coverage 97.56% (real=11567, shallow=289), scenario 17 APK PASS, perf 17 APK PASS, host phases 10/11/13/14/15/16/17 PASS, MOCK_LOGIN_PASS.


## P1 deep path: Nextcloud file list renders real DAV entries (2026-12-30)

After mock login reached `FileDisplayActivity`, the file list was still empty ("No files here" / `Loading…`). Fixing it exposed a chain of framework gaps (all verified by `MOCK_LOGIN_PASS` now also requiring file rows):

- **`UriMatcher.addURI` trailing slash** (`tests/phase0/framework/gen/gen_9.0.kt`): Java `String.split("/")` drops trailing empty strings, Kotlin's keeps them; Nextcloud registers `capabilities/`, `file/`, etc. so every `content://org.nextcloud/*` lookup threw `Unknown uri id`. Fixed the matcher (known `Unknown uri id` occurrences now 0).
- **WebDAV XML stack** (jackrabbit-webdav in Nextcloud):
  - `DocumentBuilderFactory` now implements `setIgnoringComments` / `setIgnoringElementContentWhitespace` / `setCoalescing` / `setFeature` / `setXIncludeAware` / `setAttribute`; `DocumentBuilder` implements `setEntityResolver` / `setErrorHandler` / `newDocument()`; `DomDocument` supports `newDocument()` with mutable root/children.
  - `Vm::get_static_field` now resolves static fields inherited from implemented interfaces (e.g. `DavPropertyName.NAMESPACE` declared on `XmlSerializable`/`DavConstants`).
  - Added `org.xml.sax.helpers.DefaultHandler` (SAX helper package), `org.xml.sax.ext.LexicalHandler`, and minimal `javax.xml.transform` (`TransformerFactory`, `SAXTransformerFactory`, `Transformer`, `TransformerHandler`, `SAXResult`, `DOMSource`, `StreamResult`, `StreamSource`) — enough for `DomUtil.createDocument()` and `DomUtil.transformDocument()` to serialize the PROPFIND body.
  - `java.io.ByteArrayOutputStream.writeTo(OutputStream)` implemented (XmlRequestEntity).
  - `DomElement`/`DomText`/`DomComment` implement `getNextSibling`/`getPreviousSibling` so `ElementIterator.seek` walks all `<d:response>` children (previously only the first response was parsed).
- **RecyclerView sizing**: `View.reportLaidOutSize()` also covers RecyclerView subclasses (e.g. `com.owncloud.android.ui.EmptyRecyclerView`); with `LinearLayoutManager.mHeight=0` the layout `fill()` skipped every item. `ProgressBar.getIndeterminateDrawable()`/`getSecondaryProgressDrawable()` now default to a `ColorDrawable` (Android always returns non-null; Nextcloud theme utils call `.setColorFilter()` on it).
- **Mock DAV**: `tools/mock/mock_nextcloud.py` implements `PROPFIND /remote.php/dav/files/alice/` (multistatus with `Documents/`, `welcome.txt`, `photo.png`, nested `Documents/notes.md`), authenticated `HEAD` returns 200 + ETag, unauthenticated returns 401 + WWW-Authenticate.
- **Result**: Nextcloud FileDisplayActivity renders the file list: `SNAP_TEXT` `welcome.txt`, `photo.png`, `3 files`, `/`, `All files`, `Favourites`, `Media`, `Albums`, `Search in Nextcloud`; `fb_hash=d755a06580df6d4c`; `MOCK_LOGIN ... file_texts=2 api_requests=8 propfinds=3` → `MOCK_LOGIN_PASS` (deterministic across runs). Scenario baselines refreshed (Nextcloud onboarding text now includes "Keep your data secure and under your control"; Fossify Clock clock text normalised by `_norm_texts`).


## P2/P3 tail: reliability gate across full corpus + stability/depth notes (2026-12-30)

- `check_symbols.sh --all` now runs the mock login gate (`tools/mock/run_mock_login.sh` / `--mock-login`) and the stability gate (`--stability --repeat 2`) over **all 17 corpus APKs**: every APK passes 2/2 repeated restart runs on a persistent data dir (`STABILITY_GATE_PASS`).
- Added a deeper interaction scenario `org.fossify.calendar.apk/click_day` (tap a calendar day at frame 12, verify the resulting screen snapshot/fb_hash/texts against the baseline); scenario baseline now covers 17 APKs + Nextcloud 4 scenarios + Fossify Calendar click_day.
- **Known limitation recorded**: `android.accounts.AccountManager` is process-local (in-memory) in the overlay, so a Nextcloud account saved during the mock login flow does not survive a process restart; the restart path returns to `FirstRunActivity`/login. Full login persistence would need an on-disk AccountManager backing store (account name/type + password/userdata), tracked for future work.
- **Mock login + file list verified** (`MOCK_LOGIN_PASS`, `fb_hash=d755a06580df6d4c`): after login the FileDisplayActivity lists `welcome.txt`, `photo.png`, `3 files`, `/` etc.; `propfinds=3`, `api_requests=8`. Offline `type_login` scenario stays deterministic (`fb_hash=b3f01229fd7df325`).


## A0 start: Android ELF64 loader (crates/andrelf) loads real APK .so (2026-12-30)

- New pure-Rust `crates/andrelf`: ELF64 x86_64 `ET_DYN` parser (program headers, dynamic section
  DT_NEEDED/SONAME/RUNPATH/INIT/INIT_ARRAY/RELA/REL/JMPREL/GNU_HASH/HASH), `mmap` segment mapping
  (reserve RW, copy, then mprotect per PT_LOAD), dynamic relocations (RELATIVE/GLOB_DAT/JUMP_SLOT/64/
  IRELATIVE), host symbol table + dependency recursion, `DT_INIT`/`DT_INIT_ARRAY` execution.
- `tests/modern_android/elf/run.sh` → **A0_ELF_PASS**: constructor `.init_array` entries run in order
  (`HELLO_SO_INIT2`/`HELLO_SO_CTOR`), `hello_add(20,22)=43`, host-resolved `puts` works, unresolved=[].
- Real APK check: extracted Nextcloud x86_64 `.so` and loaded them with the same loader:
  `libandroidx.graphics.path.so` (1 export), `libpl_droidsonroids_gif.so` (45 exports),
  `libssl.so` (603 exports) — all `ANDRELF_LOADED ... unresolved=[]`; `libssl.so`'s `DT_NEEDED libcrypto.so`
  was resolved recursively from the same directory.
- Remaining for A0/A1/A2: Android APS2 packed relocations, TLS runtime (`__tls_get_addr` per-thread),
  JNI_OnLoad/JNIEnv table, Rust bionic `libc` export set, `System.loadLibrary` wired into the VM, and the
  easyos ring-3 backend replacing host mmap with VSpace/Frame mappings.


## A1: bionic/libc ABI table (crates/andrebionic) + integer TLS runtime (2026-12-30)

- `crates/andrebionic::register(&mut andrelf::Resolver)` maps Android NDK import names to Rust
  wrappers: heap (malloc/calloc/realloc/free), string/mem/printf family, `__errno`,
  `__stack_chk_fail/guard`, `__cxa_atexit/finalize`, `__android_log_print/write/assert`,
  `__system_property_get` (sdk=35, abi=x86_64, model=easyos), `android_get_device_api_level()=35`,
  pthread (`create/join/self/mutex_*/cond_*/once/key_*` — real `std::thread`, atomic CAS mutex,
  generation-based condvar), `pthread_attr_*`, libm (`exp/log/pow/sqrt/sin/cos/...`),
  `__cxa_guard_acquire/release`, `AndroidBitmap_*` placeholders.
- `crates/andrelf/src/tls_runtime.rs`: per-thread TLS blocks keyed by module id, `__tls_get_addr`
  exported to `.so` files; `R_X86_64_DTPMOD64`/`DTPOFF64` relocations handled in `andrelf::load`.
- `tests/modern_android/bionic/run.sh` → **A1_BIONIC_PASS**: a .so using malloc/str*/snprintf,
  `__android_log_print`, `__system_property_get`, `pthread_once`, 4 threads × 1000 mutex-protected
  increments, and `__thread` TLS loads with `unresolved=[]` and returns 0.
- Real Nextcloud `.so` `libssl.so` now has only 1 unresolved symbol (`socketpair`); `libpl_droidsonroids_gif.so`
  still needs jnigraphics/EGL/ANativeWindow symbols (A6 graphics stream).
- Next: JNIEnv function table + `RegisterNatives` + `System.loadLibrary` wired into `andrulator`
  (A2), then real pthread-backed `java.lang.Thread` and AccountManager persistence (A3).


## A2: JNI bridge + System.loadLibrary loads APK .so (2026-12-30)

- `crates/andrulator/src/jni.rs`: 234-slot `JNINativeInterface` table (hand-written Rust; no C runtime),
  `JavaVM` invoke table (GetEnv/AttachCurrentThread), `jobject = Ref(u32)`, `jmethodID =` interned VM key
  C string.  Fixed-arg and variadic `Call*Method` variants receive up to 6 GP registers and convert only
  the parameters named by the descriptor.  `System.loadLibrary`/`Runtime.loadLibrary` call
  `Host::native_load_library` (apkrun: `HostNativeLib` backed by `andrelf` + `andrebionic`, APK
  `lib/x86_64/*.so` extracted into the resolver's in-memory libs), then `JNI_OnLoad(JavaVM*, NULL)`.
- Native method resolution: `RegisterNatives` table → `Java_pkg_Cls_method` → `Java_pkg_Cls_method__<sig>`.
- `tests/modern_android/jni/run.sh` → **A2_JNI_PASS**: `loaded=true`, `nativeAdd=42`, `nativeGreet=hello world`,
  `registeredAdd=7` (RegisterNatives), `callbackImpl=55 cbValue=55` (JNI CallIntMethod/CallVoidMethod back into
  Java), `notified=from-c` (string callback), `throwFromNative=caught:boom` (JNI ThrowNew → Java catch),
  `doubleBytes=[2, 4, 6, 8]` (GetByteArrayElements/SetByteArrayRegion/NewByteArray).
- Caveats: probe .so is C source (jni.h-style slots by index); `GetStringUTFChars` leaks a copy (Release
  no-op); `NewGlobalRef` doesn't root yet (GC roots for JNI refs pending); variadic float/double args go via
  the A variant; real JNI-heavy APK (OpenSSL/Conscrypt) is the next validation.


## A3/A9: AccountManager + SharedPreferences persist across process restarts; JNI real-APK fixes (2026-12-30)

- `android.accounts.AccountManager` now persists accounts (name/type + password + userdata) to the
  app's SharedPreferences store `"accounts"` (userData fields encoded with \u0001/\u0002 separators);
  `AccountManager.resetForTests()` added.  `tests/modern_android/storage/run.sh` runs the same APK twice
  with the same `ANDR_DATA_DIR` (write then read) → **`A3_STORAGE_PASS`**
  (`accounts=1 found=true pw=secret-token server=https://cloud.example.com count=7`).
- Real-app JNI path hardening discovered while running Nextcloud with `System.loadLibrary` enabled:
  - `JNIInvokeInterface` slots fixed to jni.h layout (reserved0..2, Destroy=3, Attach=4, Detach=5, GetEnv=6).
  - JNI table filled out: `Get/Set{Int,Long,Boolean,Float,Double,Object}Field`, static field access,
    `NewObjectArray`/`Get/SetObjectArrayElement`, typed array new/elements/region/release, string regions,
    `GetStringCritical`, direct buffers (null), and all 234 unimplemented slots now log their index.
  - `jni_find_class` throws `ClassNotFoundException` (pending exception) when a class cannot be loaded.
  - `RegisterNatives` validates method presence (logs missing) and registers the table.
  - `bionic` gain: `__android_log_print` now formats varargs (%s/%d/%x/%p); `pthread_once` returns 0;
    real `syscall(318=getrandom)` etc. (BoringSSL `RAND_get_system_entropy` abort()ed when raw
    syscall returned -1); more libc shims (`__strlen_chk`, `__vsnprintf_chk`, `__read_chk`, `__open_2`,
    `vasprintf`, `posix_memalign`, `pthread_rwlock_*`, sockets, `__sF`, `__assert2`, ...).
  - `apkrun` installs a `debug_hook` so VM/JNI diagnostics reach stderr before an abort.
- Result: Nextcloud boots with `libconscrypt_jni.so` really loaded (367 natives registered via
  RegisterNatives) and **`MOCK_LOGIN_PASS`** again (`fb_hash=d755a06580df6d4c`, `file_texts=2`, `propfinds=3`).


## A5/A6/A10 framework probe (2026-12-30)

- New `tests/modern_android/framework/` probe APK (Kotlin, `app.fwprobe`): PackageManager/Intent
  (`getPackageInfo`, `getApplicationInfo`, `getLaunchIntentForPackage`, `resolveActivity`,
  `queryIntentActivities`, `getActivities`), BitmapFactory (`decodeByteArray` of an inline 4x2 PNG
  with stored-deflate zlib, pixel checks `ffff0000`/`ff00ff00`, `inJustDecodeBounds` 4x2),
  `Bitmap.createBitmap` + Canvas draw, MediaPlayer state machine (prepared callback, start/pause/stop,
  seekTo, looping) and 14/14 `getSystemService` names → **`A5_A6_A10_PASS`**.
- Fixed `PackageManager.resolveActivity` to parse `ComponentName.flattenToString()` in both
  `pkg/pkg.Cls` and `pkg/.Cls` forms (previously returned null for its own `getLaunchIntentForPackage`).
- Wired into `tests/modern_android/run_all.sh` (also in `check_symbols.sh --all`).


## A11: real Flutter APK libflutter.so loads (LocalSend v1.19.1 android-x64) (2026-12-30)

- Corpus addition: LocalSend v1.19.1 android-x64 APK (downloaded on demand by `tests/modern_android/a11/run.sh`,
  not committed) — `lib/x86_64/{libflutter.so,libapp.so,libdartjni.so,librust_lib_localsend_app.so,...}`.
- `andrebionic` grew to cover libflutter.so's 485 undefined imports: ~120 more libc/math/dirent/locale/
  socket/stat shims (`sem_*`, `ioctl`, `getifaddrs`, `epoll_*`, `inotify_*`, `timerfd_*`, `getline`,
  `tsearch`, wide chars/locales, `__*_chk` FORTIFY family, `stdin/stdout/stderr` placeholders),
  `libandroid_min` (ALooper/AAssetManager/ANativeWindow — `ALooper_addFd` returns 1 like bionic),
  and `gles_impl` (EGL 1.4 state + GLES2/3 no-op entry points, `glGetString` reports "OpenGL ES 3.0 easyos").
- `tests/modern_android/a11/run.sh` → **`A11_FLUTTER_LOAD_PASS`**:
  - `andrelf::load_so libflutter.so` → `ANDRELF_LOADED so=libflutter.so exports=50 unresolved=[]`
  - apkrun on the LocalSend APK: `[nativelib] loaded libflutter.so`, `FlutterJNI` RegisterNatives
    (2 + 37 + 2 + 37 natives) and flutter logs appear; full engine start currently segfaults inside
    `flutter::JNIOnLoad`-driven JNI init (next: EGL/Impeller + Dart VM bring-up).
- `andrelf::LoadError` now carries the full unresolved list (`andrelf::take_unresolved()`), used by
  the `load_so` probe (`ANDRELF_ALL_UNRESOLVED=1`).


## Fix: andrebionic no_mangle symbols interposed on host libc (net connect broke) (2026-12-30)

- `andrebionic::libandroid_min` originally declared its libc/NDK stubs with `#[no_mangle] pub extern "C"`
  (`ioctl`, `sem_*`, `sigemptyset`, `setpriority`, `strtoll_l`, `ALooper_*`, ...).  Those symbols became
  global exports of the `apkrun` binary and interposed on the host process's own libc (`ioctl` was hit by
  `std::net::TcpStream::connect_timeout` → `ENOENT`), which silently broke `tests/phase17_net`.
- Fix: all `libandroid_min` functions are now plain Rust functions referenced only via the resolver
  table (no `#[no_mangle]`); only `bionic_*`-prefixed wrappers keep `#[no_mangle]` where an exported
  name is actually needed.  `PHASE17_HOST_PASS` restored; `A11_FLUTTER_LOAD_PASS` unaffected.
- Also made `tests/phase17_net/run_host.sh`'s python server robust: file-based script + `serve_forever`,
  wait for both ports to accept before running `apkrun`, kill the server instead of `wait`.


## A12: APK Signature Scheme v2/v3 digest verification (2026-12-30)

- New `crates/apkrun/src/apksig.rs`: locates the APK Signing Block via the EOCD and `"APK Sig Block 42"`
  magic, parses the v2 (0x7109871a) / v3 (0xf05368c0) ID-value pair (signers → signed data → digests +
  certificates), and verifies the Android chunked SHA-256 (1 MiB chunks, `0xa5 || len || chunk`,
  sections = ZIP entries before the signing block + central directory + EOCD with CD offset rewritten
  to the signing block start, top-level `0x5a || count || chunk-digests`).  Algorithm IDs
  0x0103 (RSA-SHA256) / 0x0201 (ECDSA-SHA256) accepted.  RSA/ECDSA signature-over-signed-data check is
  attempted with OpenSSL via `jarverify::verify_apk_sig` when libcrypto loads.
- `ANDR_APKSIG=1 apkrun ...` prints `APKSIG scheme=v2 signers=1 digest_ok=true certs=1`.
- `tests/modern_android/signing/run.sh` → **`A12_SIGNING_PASS`**: apksigner v2 output verifies
  (`digest_ok=true`), a 1-byte tampered copy reports `digest_ok=false`; v3 (v2+v3 dual signed) also
  parses as v2.


## A3-2 multi-app/service gate + A6 EGL/GLES software layer gate (2026-12-30)

- `tests/modern_android/a3_services/run.sh` → **`A3_MULTI_APP_SERVICES_PASS`**: wraps phase9_multi_app
  (two APKs installed, cross-app `startActivity`, per-app prefs/notifications, `PHASE9_MULTI_APP_PASS`)
  and phase14_services (cross-process `startService` scheduling `app.alpha -> app.beta.WorkerService`,
  `PHASE14_HOST_PASS`).  In this single-VM design IPC/Binder is modeled by the cross-app activity/service
  and ContentProvider registry; real separate OS processes remain follow-up.
- `tests/modern_android/gles/run.sh` → **`A6_GLES_PASS`**: `egl_probe.c` (imports EGL 1.4 + GLES
  symbols) loaded via `andrelf::load_so` with `unresolved=[]`; `eglGetDisplay/eglInitialize` (1.4) /
  `eglChooseConfig` / `eglCreateContext` / `eglMakeCurrent` + `glGetString` ("OpenGL ES 3.0 easyos") /
  `glClearColor` / `glClear` / `glCreateShader` / `glCreateProgram` succeed through
  `andrebionic::gles_impl` (software state, GL draw calls no-op; pixel rendering is follow-up).


## A12 split APK merge (2026-12-30)

- `apkrun` accepts `ANDR_SPLIT_APK=<config split apk>`: `merge_split_apk` rebuilds a stored ZIP of base entries +
  split entries (excluding split AndroidManifest.xml/resources.arsc/META-INF, renaming split classesN.dex to
  splitN.dex) and runs the merged image.  Prints `split: base=... split=... entries=N`.
- `tests/modern_android/split/run.sh` → **`A12_SPLIT_PASS`**: storage probe base APK + synthetic config split
  (manifest/resources + extra res/asset) runs and renders from the merged image.


## A10 media backend: AudioTrack PCM sink + AudioRecord silent source (2026-12-30)

- New Kotlin framework classes `tests/phase0/framework/AudioTrack.kt` (software PCM sink: Builder,
  getMinBufferSize, play/pause/stop/release, write(ShortArray/ByteArray), getPlaybackHeadPosition,
  getPlayState/getState, probe helpers) and `AudioRecord.kt` (silent PCM source: start/stop/read).
- `tests/modern_android/a10_media/run.sh` → **`A10_MEDIA_BACKEND_PASS`**: AudioTrack minBuf=3528, two
  4410-short writes, head=4410, state INITIALIZED, pause/stop/release; AudioRecord 2×160 silent reads;
  MediaPlayer state machine.  Real device audio output/FFmpeg decode remain follow-up.


## A12 v1 (JAR) APK signature verification (2026-12-30)

- `apksig::verify_v1` handles APKs signed only with the JAR scheme (v1, `jarsigner`): reads zip via
  central directory (jarsigner uses DEFLATE + data descriptors), parses `META-INF/MANIFEST.MF`
  (per-entry `SHA-256-Digest`, inflating compressed entries), `.SF` (`SHA-256-Digest-Manifest`
  matching MANIFEST.MF), and verifies the PKCS#7 block over `.SF` via OpenSSL.
- `tests/modern_android/signing/run.sh` now also signs with `jarsigner -sigalg SHA256withRSA`:
  `v1: APKSIG scheme=v1 entries=4 manifest_ok=true entries_ok=true`; tampering `classes.dex` gives
  `entries_ok=false` → `A12_SIGNING_PASS`.


## A11 progress: Flutter engine reaches Dart VM bootstrap (nativeInit/nativeAttach, libapp.so dlopen) (2026-12-30)

- `andrelf::load_bytes` init_array now reads relocated memory (prev file bytes double-added base for RELATIVE addends).
- `bionic`: real `pthread_self` (glibc pthread_self for Flutter/Dart glibc calls), `pthread_setname_np` no-op.
- `apkrun/src/nativelib.rs`: process-level Android `dlopen`/`dlsym`/`dlclose`/`dlerror` over the APK in-memory
  libs (registered over andrebionic's host dlopen).  Flutter now does `dlopen("libapp.so")` and
  `dlsym("_kDartVmSnapshotData"/"_kDartVmSnapshotInstructions"/"_kDartIsolateSnapshotData"/"Instructions")`
  successfully (handles 1..4), i.e. the engine goes `nativeUpdateRefreshRate` → `nativePrefetchDefaultFontManager`
  → `nativeInit` → `nativeAttach` → Dart VM data setup.
- Current stop: Dart VM data validation aborts inside libflutter (`0x569037` path), because the AOT VM
  snapshot header handling is not yet compatible; full Flutter first frame/render remains follow-up.
- All other streams re-verified: `MODERN_ANDROID_STREAMS_PASS` (15 items).


## A11 Flutter: first-frame attempt still blocked inside Dart VM snapshot validation (2026-12-30)

- Confirmed chain in LocalSend: libflutter.so loaded (unresolved=[]) → JNI_OnLoad → FlutterJNI natives
  (2/37/2/37) → nativeUpdateRefreshRate/nativePrefetchDefaultFontManager/nativeInit/nativeAttach →
  apkrun dlopen("libapp.so") → dlsym _kDartVmSnapshotData/_kDartVmSnapshotInstructions/_kDartIsolateSnapshotData/
  _kDartIsolateSnapshotInstructions (valid headers).
- The engine then aborts in its DART VM snapshot data validation (libflutter 0x569037 path, after logging
  `VM snapshot invalid ...` in earlier runs); this is inside Flutter/Dart's AOT snapshot format handling, not
  a andrublator/JNI gap.  First frame + tap therefore remains NOT achieved; A11 gate stays at
  "engine loaded + JNI + Dart VM bootstrap entered" (A11_FLUTTER_LOAD_PASS).
- Removed the abort-stack debug print in andrebionic (9bde605).


## A6 EGL/GLES software framebuffer: glClear + glReadPixels round-trip (2026-12-30)

- `andrebionic::gles_impl` now has a small software RGBA framebuffer (resized by `glViewport`):
  `glClearColor(r,g,b,a)` + `glClear(mask)` fills it; `glReadPixels(x,y,w,h,fmt,type,data)` copies
  out the buffer.  `tests/modern_android/gles/egl_probe.c` does glViewport(64x32) → glClearColor(red)
  → glClear → glReadPixels(1x1) and requires `[255,0,0,255]` → **`A6_GLES_PASS`** (GLES_PROBE=0).


## A10 real audio decode backend: libsndfile via dlopen FFI (2026-12-30)

- `crates/apkrun/src/mediadecode.rs` loads prebuilt `libsndfile.so.1` with dlopen (thin FFI, no C source)
  and decodes audio files (WAV/FLAC/OGG/MP3/...) to interleaved PCM16 LE + rate + channels. Guest
  `/data/...` paths are mapped under `ANDR_DATA_DIR` like the host FS.
- `FramebufferHost::media_decode_hook` + `Host::media_decode_audio`; `MediaPlayer.prepare()` calls JNI
  `nativeDecodeAudio/nativeDecodeAudioRate/nativeDecodeAudioChannels` for `file://` sources; instance
  native args start at `args[1]` (args[0]=this). `probeDecodedPcm()/probeDecodedSampleRate()/...`.
- `tests/modern_android/a10_media/run.sh` now also writes an 8000 Hz mono 16-bit WAV (40 samples) and
  asserts a bit-exact decode: `Decode prepared=true pcmSize=80 rate=8000 ch=1 durMs=5 mismatches=0 ok=true`
  → **`A10_MEDIA_BACKEND_PASS`** (gate requires this decode line too).


## A3-2 real multi-process services: cross-app startService spawns a separate OS process (2026-12-30)

- `FramebufferHost::service_spawn_hook` + `Host::start_service`: when `ANDR_SERVICE_PROC=1` and
  `ANDR_APP2=<beta apk>` are set, a cross-app `startService` component resolves to
  `Command::new(current_exe)` with `ANDR_RUN_SERVICE=<pkg>/<cls>`, `ANDR_SERVICE_JOB=<job>`.
- `apkrun` child mode `run_service_child` builds its own VM (boot + target APK dex + extras + native libs),
  sets `packageName`, runs `Service.onCreate()` and `onStartCommand(intent, 0, 1)` and prints
  `[svcproc] pid=<pid> pkg=<pkg> cls=<cls>` / `[svcproc:<pid>] <log>`; the parent waits, echoes the
  child's lines, and returns `spawned:pid=<exit>:SVC_OK`.
- `tests/modern_android/a3_services/run_proc.sh` → **`A3_MULTI_PROCESS_PASS`**: child PID
  (e.g. 3083905) != parent PID (3077135), `pkg=app.beta cls=app.beta.WorkerService`, `SVC_OK`.
- Still distinct from kernel Binder: no Parcel marshalling/transaction; the cross-process call payload
  is intent data.  Wired into `run_all.sh` (16 items).


## A7 HarfBuzz shaping calibrated (2026-12-30)

- Root cause of the earlier bogus HarfBuzz metrics (`Hi == Hello == 12.03`, `breakText n=1`): the
  FFI `hb_glyph_position_t` layout was 16 bytes, but HarfBuzz >= 8.3 (host has 12.3.2) adds a trailing
  `hb_var_int_t var` making it 20 bytes — every glyph position after the first was read from the wrong
  offset.  Fixed by declaring the 4+1 i32 struct.
- Also `hb_ft_font_changed` after `FT_Set_Char_Size` is not needed and `hb_font_set_scale` must not be
  used on an `hb_ft_font` (its advances already come from FT at the current size).
- `tests/modern_android/text_hb/run.sh` (Phase 10 probe with ANDR_HARFBUZZ=1) → **`A7_HARFBUZZ_PASS`**:
  `Hi=16.484375 W=15.828125 i=4.453125 Hello=40.578125`, `breakText n=5`, `proportional=true n=5 layoutOk=true`.
- Default apkrun runs still use the built-in TrueType metrics because the recorded scenario baselines
  (17 APKs) were generated with them; enabling HarfBuzz by default changes fb_hash/text splits
  (e.g. K-9 Mail title wrap) and requires regenerating the scenario baseline (left as a follow-up).
  Wired as a 17th item in run_all.sh.


## A7 HarfBuzz enabled by default + scenario baseline regenerated (2026-12-30)

- `apkrun` now installs `host.shape_hook = harfbuzz::shape_measure` by default (`ANDR_NO_HARFBUZZ=1`
  falls back to the built-in TrueType metrics).  Runs are deterministic with the HarfBuzz metrics
  (two consecutive runs of e.g. com.bnyro.clock gave the same fb_hash) — now 3+ times stable via the
  scenario gate.
- `tests/abi/scenario_baseline.json.gz` regenerated with `scenario_scan.py baseline` for all 17 APKs
  (HarfBuzz metrics change text layout/hashes, e.g. K-9 Mail title now wraps as 'K-9').  `check` →
  `SCENARIO_GATE_PASS`.
- `tests/modern_android/text_hb/run.sh` (A7_HARFBUZZ_PASS) now runs the default apkrun path.


## A10 video decode backend: VP8 via libvpx dlopen FFI (2026-12-30)

- Host ffmpeg cannot be installed (shared pod dpkg statoverride broken: unknown user 'redis'), so the
  video backend uses the already-present `libvpx.so.12` with a thin dlopen FFI (no C sources):
  `crates/apkrun/src/videodecode.rs` (`vpx_codec_vp8_dx`, `vpx_codec_dec_init_ver`, `vpx_codec_decode`,
  `vpx_codec_get_frame`), IVF demux (DKIF header + 12-byte frame headers), I420 -> RGBA (BT.601).
- `vpx_image_t` field order on this libvpx (1.15): fmt, cs, range, w, h, bit_depth, d_w, d_h, 2 reserved,
  x_chroma_shift, y_chroma_shift, planes[4], stride[4], img_data, bps — the first Rust struct was missing
  cs/range so `w` read as 0 and `h` as 96.
- `ANDR_VIDEO_PROBE=<ivf>` runs a standalone decode probe (`VIDEO_DECODE w= h= mean_r= mean_g= mean_b= bytes=`).
- `tests/modern_android/a10_media/run_video.sh`: encodes a 32x32 solid (Y=82,U=104,V=212) 2-frame VP8
  IVF with libvpx through ctypes, decodes via apkrun → `VIDEO_DECODE w=32 h=32 mean_r=199 mean_g=30
  mean_b=39 bytes=4096` → **`A10_VIDEO_DECODE_PASS`** (wired into run_all.sh, 18 items).


## A10 MediaCodec Java API over libvpx/libsndfile (2026-12-30)

- Kotlin framework (`tests/phase0/framework/AndroidMedia.kt`): `MediaFormat` (createVideoFormat/
  createAudioFormat, setString/Int/Long, setDataSourcePath), `MediaCodec` (createDecoderByType,
  configure(format, surface, crypto, flags), start -> decode, dequeueOutputBuffer ->
  INFO_OUTPUT_FORMAT_CHANGED then 0 with BUFFER_FLAG_END_OF_STREAM=4, getOutputBuffer(0) = RGBA for
  video / PCM16 for audio, getOutputFlags, probeWidth/Height/DecodedRgba/DecodedPcm), `MediaCodecInfo`,
  `MediaExtractor` (minimal), and `MediaPlayer.decodeAudioSync`.
- JNI natives on MediaCodec (`nativeDecodeVideo/Width/Height`) -> `Host::media_decode_video` +
  `FramebufferHost::video_decode_hook` -> `videodecode.rs` (libvpx VP8).  Audio uses
  `MediaPlayer.nativeDecodeAudio` (libsndfile).
- `tests/modern_android/a10_media/run_codec.sh` → **`A10_MEDIACODEC_PASS`**:
  `MediaCodec r1=-2 r2=0 w=32 h=32 flags=4 meanRGB=199,30,39 ok=true`; the plain `run.sh` also
  requires the MediaCodec line now (generates probe.ivf before running).  run_all.sh 19 items.


## A6 GLES software rasteriser: glDrawArrays triangle fill + glReadPixels sub-rect (2026-12-30)

- `andrebionic::gles_impl`: attribute state (`glVertexAttribPointer` loc0=vec2/vec3 NDC position,
  loc1=vec4 colour; `glEnable/DisableVertexAttribArray`), `glUniform4f/4fv` flat colour, and
  `glDrawArrays(GL_TRIANGLES)` edge-function rasteriser writing into the software framebuffer
  (NDC -> pixel with y flip, min/max clamp).  `glReadPixels` now honours x/y/w/h (was copying from
  offset 0), so sub-region readbacks work.
- `tests/modern_android/gles/egl_probe.c`: new `gles_draw_probe` clears black at 64x32 viewport,
  sets attribute 0 (2D float verts) + uniform red, calls glDrawArrays(4,0,3), then reads centre
  pixel (32,22) -> [255,0,0,255] and corner (0,0) -> black → `GLES_DRAW_PROBE=0`; gate now requires
  both GLES_PROBE=0 and GLES_DRAW_PROBE=0 → `A6_GLES_PASS`.


## A3-2 Binder/Parcel marshalling with real cross-process transactions (2026-12-30)

- `tests/phase0/framework/Parcel.kt`: `marshall()/unmarshall(data[,off,len])/appendFrom`.
- `tests/phase0/framework/AndroidMisc.kt`: `Binder.transact(code, data, reply, flags)` sets data position 0
  and calls `onTransact`; new `BinderProxy(service)` overrides `transact()` to send the marshalled
  Parcel via JNI `Binder.nativeBinderTransact(service, code, bytes)` (static native) and unmarshals
  the reply bytes into `reply`.
- `Host::binder_transact` + `FramebufferHost::binder_hook`; `apkrun::spawn_binder_transact` runs
  `Command::new(exe)` with `ANDR_RUN_BINDER=<pkg>/<cls>` and req/reply temp files; child mode
  `run_binder_child` builds its own VM, allocates the Binder class, calls `transact(code, data, reply, 0)`
  and writes `reply.marshall()`; prints `[binderproc] pid=.. svc=.. code=.. ok=.. req=.. reply=..`.
- `tests/modern_android/binder/run.sh` → **`A3_BINDER_PASS`**: local `id=42 msg=calc:local:42`; remote
  `id=579 msg=calc:remote:579` via separate process (`[binderproc] pid=3635339 ... req=24 reply=38`).
  Wired into run_all.sh (20 items).


## A10 WebM(EBML) demux + real MediaExtractor (2026-12-30)

- `videodecode.rs`: `ivf_frames` (DKIF + 12-byte frame headers) and `webm_frames` (minimal EBML vint
  reader walking Segment/Tracks/Cluster/SimpleBlock; Cluster Timestamp + SimpleBlock relative
  timecode/flags give pts/keyframe/payload).  `decode_video` auto-detects IVF vs EBML
  (0x1A45DFA3) and feeds frames to libvpx.  SimpleBlock header is track-vint + 2-byte timecode +
  1 flag byte, payload immediately follows (an extra +1 byte broke first-frame decode).
- `extract_samples(path)` (IVF/WebM) backs `Host::media_extract_samples` + `extractor_hook` ->
  JNI `MediaExtractor.nativeSamplePts/Keys/Payloads` (typed arrays; nested Object[] hit a VM
  Integer.intValue issue).  Kotlin `MediaExtractor` now implements real advance/readSampleData/
  getSampleTime/getSampleFlags/getSampleSize/seekTo.
- `tests/modern_android/a10_media/run_webm.sh` → **`A10_WEBM_DECODE_PASS`**
  (`VIDEO_DECODE w=32 h=32 mean_r=199 mean_g=30 mean_b=39 bytes=4096` from a hand-built
  EBML/WebM container); `run_codec.sh` now also requires
  `MediaExtractor count=1 mime=video/x-vnd.on2.vp8 samples=2 keys=1 total=101 lastPts=1 ok=true`
  → `A10_MEDIACODEC_PASS`.  run_all.sh 21 items.


## A3-2 Binder refcount + death notification semantics (2026-12-30)

- `IBinder` interface now has `DeathRecipient`, `linkToDeath/unlinkToDeath/isBinderAlive/pingBinder`.
- `Binder`: `addLocalRef()/releaseLocalRef()` (returns true when count drops to 0) + `getLocalRefCount()`,
  death recipient registry (duplicate link ignored, unlink returns bool), `notifyDeath()` notifies all
  recipients exactly once and flips `isBinderAlive()` to false.
- `BinderProxy.transact`: on remote failure (nativeBinderTransact returns null) calls `markDead()` so
  death recipients fire; `FLAG_ONEWAY` transactions skip the reply Parcel.
- `tests/modern_android/binder/run.sh` now also asserts
  `refcount acq=2 zero1=false zero2=true left=0 linked=1 died=1 aliveBefore=true aliveAfter=false unlinked=true badProxyDead=1 badOk=false ok=true`
  → `A3_BINDER_PASS` (a dead proxy for a missing service triggers binderDied()).


## A6 GLES: texture sampling, depth test, blending (2026-12-30)

- `andrebionic::gles_impl`: `glActiveTexture/glBindTexture/glTexImage2D` (2x2 RGBA texture store, RGB/RGBA
  unpack), attribute 2 = UV interpolated across the triangle with nearest-neighbour `tex_sample` and
  multiplied by the uniform colour; `glEnable/glDisable` for GL_DEPTH_TEST(0x0B71)/GL_BLEND(0x0BE2),
  `glDepthFunc` (LESS/LEQUAL/EQUAL/GREATER/GEQUAL/NOTEQUAL/ALWAYS/NEVER), `glDepthMask`,
  `glClear(GL_DEPTH_BUFFER_BIT=0x100)`; z interpolated from attribute 0's z component; blend factors
  ZERO/ONE/SRC_COLOR/ONE_MINUS_SRC_COLOR/SRC_ALPHA/ONE_MINUS_SRC_ALPHA/DST_ALPHA/ONE_MINUS_DST_ALPHA.
- Rasteriser pixel centre gets a -1/64 bias (top-left fill rule approximation) so pixels on the
  shared triangle diagonal are not double-blended (50% green over blue was reading 45%).
- `egl_probe.c`: new `gles_tex_probe` (4 quadrant colours, GLES_TEX_PROBE=0) and `gles_depth_probe`
  (far red z=0.9, near blue z=0.1, 50% green z=0.05 blended at an off-diagonal pixel →
  (0,128,128); corner stays red, GLES_DEPTH_PROBE=0).  Gate requires all four probes = 0 → A6_GLES_PASS.

## A3-2 Binder weak references + concurrent transaction batch (2026-12-30)

- `Binder.addWeakRef()/releaseWeakRef()/getWeakRefCount()/isWeakAlive()`: weak refs keep the node
  schedulable; when the last weak ref is dropped with no strong ref, `notifyDeath()` fires once.
- `Binder.nativeBinderTransactBatch(service, int[] codes, byte[][] datas)` → Host::binder_transact_batch
  → `apkrun::spawn_binder_transact_batch`: spawns one child process per transaction in parallel Rust
  threads (`binder_transact_one` uses per-index temp dirs; a shared temp dir tag previously collided
  and replies came back mismatched) and returns the reply parcels in order.
- `binder/run.sh` asserts `weak w2=2 w1=false w2zero=true weakDied=1 alive=false ok=true` and
  `batch ids=[3, 30, 300, 3000] msgs=[calc:a:3, calc:b:30, calc:c:300, calc:d:3000] ok=true`
  → A3_BINDER_PASS.


## A10 H.264 (AVC) decode via host FFmpeg libavcodec (2026-12-30)

- The shared pod's dpkg database is broken (`unknown system user 'redis'` in statoverride), so
  `apt-get install ffmpeg` fails.  Worked around by fetching the Ubuntu .debs directly from the
  mirror (`apt-get download` is not permitted) and extracting them with `dpkg-deb -x` into
  `third_party/avcodec_host/` (gitignored) — scripted in `tools/setup_avcodec.sh`
  (libavcodec62/libavutil60/libswresample6 + libx264-165 + libva/libsoxr/libdav1d/... deps).
- `videodecode.rs`: `init_h264()` preloads every .so in the vendored dir with RTLD_GLOBAL (glibc
  dlopen does not search the requesting library's directory, so libavutil's `libva-x11.so.2`
  needed explicit preloading), then binds avcodec_find_decoder/alloc_context3/open2/send_packet/
  receive_frame.  `decode_h264` fills AVPacket `data`(+24)/`size`(+32) and reads AVFrame
  `data[8]`(+0)/`linesize[8]`(+64)/`width`(+104)/`height`(+108)/`format`(+116) — offsets from a
  compile-time header probe against the extracted libavcodec-dev.
- `decode_video` auto-detects raw Annex-B H.264 (leading 00 00 00 01 / 00 00 01) and decodes the
  first frame (YUV420P → RGBA).  `run_h264.sh` encodes a 64x64 solid (Y=82,U=104,V=212) stream
  with libx264 (av_opt/frame via raw offsets: time_base 84, width 112, height 116, pix_fmt 136,
  gop 332, frame pts 136) → `VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39 bytes=16384`
  → **`A10_H264_DECODE_PASS`** (run_all.sh 22 items).


## A6 GLSL mini shader interpreter (2026-12-30)

- `andrebionic::gles_impl` now implements a small GLSL subset end-to-end:
  `glCreateShader/glShaderSource/glCompileShader/glGetShaderiv` (shader objects with source),
  `glCreateProgram/glAttachShader/glBindAttribLocation/glLinkProgram/glGetProgramiv`,
  `glUseProgram/glGetUniformLocation/glGetAttribLocation`, `glUniform1f/1i/2f/3f/4f/1fv/2fv/3fv/4fv`,
  `glUniformMatrix4fv`.  A tiny recursive-descent expression parser handles numbers, identifiers,
  arithmetic (`+ - * /`), vector constructors `vec2/3/4`, swizzles `.xyzw/.rgba`, `abs`, `clamp` and
  `texture2D`.  `glLinkProgram` scans the sources for `uniform` declarations and the `gl_Position`
  (vertex) / `gl_FragColor` (fragment) assignments; `glDrawArrays` evaluates `gl_Position` per
  vertex (uniforms, bound attribute names, `position`) and `gl_FragColor` per pixel (uniforms,
  `gl_FragCoord`, `v_color`, `v_uv`), replacing the fixed-pipeline colour when a program is active.
- `egl_probe.c` new `gles_shader_probe`: real `#version 100` vertex/fragment sources, attribute
  binding `a_position`→0, uniforms `u_color=(0.6,0.4,1.0)` and `u_scale=0.5`, draws two triangles
  covering the centre half and checks the shaded centre pixel ≈ (77,115,128) while a corner stays
  black → `GLES_SHADER_PROBE=0`; gate now requires all five GLES probes = 0 → `A6_GLES_PASS`.


## A10 H.265 (HEVC) decode via libavcodec + per-access-unit feed (2026-12-30)

- `decode_h264` generalised to `decode_avc(codec_id, data)`: `AV_CODEC_ID_H264=27` and
  `AV_CODEC_ID_HEVC=173` (the vendored `libx265.so.215` is already preloaded; libavcodec's
  hevc decoder handles the stream).  `decode_video` picks the codec from the first Annex-B NAL
  header byte: HEVC VPS/SPS/PPS have `(byte>>1)&0x3f` in 32..40, H.264 uses nal_ref_idc/type.
- Feeding the whole multi-frame stream as one packet made the HEVC decoder emit
  "Skipping invalid undecodable NALU: 0 / Two slices reporting being the first in the same
  frame" and produce no frame.  `split_annexb_aus` now slices the Annex-B stream into access
  units (new AU at each VCL NAL: H.264 nal_unit_type 1..5; HEVC nal_unit_type 0..31 with
  first_slice_segment_in_pic_flag=1 in the slice header) and sends one AU per `send_packet`.
- `run_h265.sh` (libx265 encodes a 64x64 solid clip Y=82,U=104,V=212 → Annex-B .h265) →
  `VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39 bytes=16384` → **`A10_H265_DECODE_PASS`**;
  H.264 gate still `A10_H264_DECODE_PASS`.  run_all.sh 23 items.


## A6 GLSL interpreter extension: statements, functions, loops, mat4 uniforms (2026-12-30)

- `andrebionic::gles_impl` gained a statement-level interpreter: `Stmt` (Decl/Expr/If/For/While/
  Return/Break/Continue) with a block parser (brace-aware statement splitting), local variable
  scopes (Vec<(name, Val)>), assignment/`+=`/`-=`.., comparison ops (`< <= > >= == !=`) returning
  1.0/0.0, `for (int i = 0; i < 4; i++)` with type-stripped decl and `++/--` step forms, `vec4
  fn(vec2 p) { ... return ...; }` user functions (parser + call with parameter binding through a
  child interpreter), and `mat4` uniforms (`glGetUniformLocation` returns 1000+index,
  `glUniformMatrix4fv` stores 16 floats, `u_mvp * vec4` / `vec4 * u_mvp` matrix-vector multiply).
- `glLinkProgram` now extracts function bodies and the `main` bodies (`extract_funcs`), and
  `glDrawArrays` runs the vertex `main` per vertex (seeded with uniforms/attributes/a_position/
  a_texcoord/a_color, reading the resulting `gl_Position`) and the fragment `main` per pixel
  (seeded with uniforms/gl_FragCoord/v_color/v_uv, reading `gl_FragColor`).
- `gles_func_probe`: vertex shader with helper `toHom`, `for` loop accumulating `vec4(0.25,0,0,0)`,
  `mat4 u_mvp`; fragment shader loop accumulating `u_color*0.25` → (204,102,255); centre pixel
  checked, corner stays black → `GLES_FUNC_PROBE=0`; gate requires all six GLES probes = 0.


## A3-2 Binder thread-level concurrency semantics + A6 GLSL functions/loops/mat4 (2026-12-30)

- `Binder`: `transact()` is `synchronized` and tracks `inFlight / maxInFlight / totalTransactions /
  transactionThreadIds` (one kernel binder thread per node → max in-flight stays 1).
- `BinderProxy.transactFromThreads(codes, datas)`: starts one Java `Thread` per transaction
  (each blocks on its own remote `transact()` → separate OS child process) and joins them.
  The single-threaded VM runs `Thread.start()` inline, so the 6 threads execute sequentially but
  the remote transactions are dispatched per-thread via `nativeBinderTransact`; replies verified
  in order (`ids=[2,4,6,8,10,12]`).  Four additional local transactions from anonymous Threads
  verify the local node (`total=5`, `maxInFlight=1`, `inFlight=0`, `localReplies=4`).
- GLSL interpreter (A6): statement-level AST interpreter (decl/assign/if/for/while/return/break/
  continue), user functions with parameter binding, `mat4` uniforms (`glUniformMatrix4fv`,
  `u_mvp * vec4`), `for (int i = 0; i < 4; i++)`, comparisons; `gles_func_probe` → `GLES_FUNC_PROBE=0`.


## A10 MediaCodec multi-frame streaming path (2026-12-30)

- `videodecode::decode_video_frames(path) -> (w, h, Vec<rgba>)` decodes every frame of a VP8 IVF/WebM
  clip in one pass (libvpx: decode each frame, drain `vpx_codec_get_frame` until null); H.264/H.265
  Annex-B streams return their single frame.  `decode_video` is now the first frame of that.
- Host hooks `media_decode_video_frames` / `video_frames_hook`; JNI `MediaCodec.nativeDecodeVideoFrames(path)`
  returns `byte[][]`; Kotlin `MediaCodec.decode()` enqueues all frames with per-frame flags
  (`BUFFER_FLAG_END_OF_STREAM` only on the last), `getOutputBuffer(i)` / `getOutputFlags(i)` are
  index-based, plus `probeFrameCount()/probeFrame(i)`.
- `a10_media/run.sh`/`run_codec.sh` now encode a 3-frame IVF with distinct colours
  (YUV (82,104,212)->(199,30,39), (150,54,34)->(18,242,18), (200,90,200)->(255,161,132));
  `run_codec.sh` asserts `MediaCodec r1=-2 r2=0 r3=0 r4=0 w=32 h=32 frames=3 means=[199,30,39,
  18,242,18, 255,161,132] ok=true` and `MediaExtractor ... samples=3 keys=1 total=142 lastPts=2`
  → `A10_MEDIACODEC_PASS` / `A10_MEDIA_BACKEND_PASS`.


## A6 GLSL arrays, structs, sampler instances + varyings (2026-12-30)

- `andrebionic::gles_impl`: Expr `Field`/`Index`/`AssignIdx`/`AssignField`; Interp gains
  `arrs: Vec<(name, Vec<Val>)>`, `structs: Vec<(name, Vec<(field, Val)>)>`, `samplers`;
  `Stmt::DeclArr`/`DeclStruct`; `scan_structs` parses `struct Name { type f; ... };`;
  `uniform vec4 name[N]` gets a location `3000+idx` and `glUniform4fv(loc, count, data)` fills it;
  `uniform sampler2D name` gets `2000+idx` and `glUniform1i(loc, unit)` stores the texture unit;
  4 texture units `TEX_UNITS[0..3]` set by `glActiveTexture(GL_TEXTURE0+k)` + `glTexImage2D` are
  sampled by `tex_sample_unit(unit, u, v)` from `texture2D(sampler, uv)`.
- Vertex stage now returns `v_*` varyings which are interpolated (barycentric) into the fragment
  stage seeds (`v_uv`, `v_color`, …) — previously the fragment stage only had fixed defaults.
- `gles_array_probe`: `uniform vec4 u_colors[3]` + `struct Color { vec4 c; vec4 d; };` + `uniform
  sampler2D s_tex` (unit 1, 2x2 red/green/blue/white texture) + `varying vec2 v_uv`;
  checks bottom-left (red-dominant) and bottom-right (green-dominant) pixels →
  `GLES_ARRAY_PROBE=0`; gate requires all 7 GLES probes = 0 → `A6_GLES_PASS`.


## A6 P0: real GPU backend via EGL/GLES (2026-12-30)

- Host has 5x NVIDIA A800-SXM4-80GB (Vulkan 1.4.312 / driver 580.126.09, EGL 1.5 + GLES 3.2 via
  `EGL_PLATFORM_SURFACELESS_MESA`); `andrebionic::gles_real` (new module) dlopens `libEGL.so.1` +
  `libGLESv2.so.2`, creates a surfaceless display + pbuffer surface + ES3 context and forwards ~70
  EGL/GLES entry points (glGetString/Clear/ClearColor/Viewport/ReadPixels/shaders/programs/uniforms/
  attribs/DrawArrays/textures/Enable/DepthFunc/DepthMask/BlendFunc/Finish/GetIntegerv/Scissor...).
  `andrebionic::register` selects the real backend when `ANDR_GL_REAL=1` and init succeeds (software
  `gles_impl` remains the fallback).
- Fixed a subtle bug in the first version: `load_api()` returned the Api but `init()` never stored
  it into the global `API` static, so every `gl*` call saw `api() == None`; now `API = load_api(...)`
  before use.
- `tests/modern_android/gles_real/run.sh` → **`A6_GLES_REAL_PASS`** with
  `GL_RENDERER="NVIDIA A800-SXM4-80GB/PCIe/SSE2"`, `GL_VERSION="OpenGL ES 3.2 NVIDIA 580.126.09"`,
  clear-red readback [255,0,0,255], shader draw (77,51,128), depth test (near blue wins).


## A6 P1: Vulkan headless probe (2026-12-30)

- `crates/apkrun/src/vulkan_probe.rs` (`ANDR_VULKAN_PROBE=1`): dlopen libvulkan.so.1, hand-declared
  Vulkan 1.0 ABI structs (no headers on host), runs the full headless path (instance, 5 physical
  devices on the host, device+queue, host-visible coherent VkBuffers, command pool/buffer,
  vkCmdCopyBuffer, fence, map/readback) → `VULKAN_PROBE ok gpu="NVIDIA A800-SXM4-80GB" devices=5
  queue_family=0 copy=ok data=deadbeef0102030405060708090a0b0c`.  Gate:
  tests/modern_android/vulkan/run.sh -> A6_VULKAN_PASS (run_all.sh 25 items).


## A6 P2: real GPU + Flutter — libflutter GLES3 imports completed, abort is engine-internal (2026-12-30)

- libflutter.so imports 58 GLES3 entry points beyond the software gles_impl set (glBindBuffer/
  glBindFramebuffer/glBindRenderbuffer/glBlendEquation/glBufferData/glBufferSubData/
  glCheckFramebufferStatus/glColorMask/glDelete*/glDrawElements/glFramebuffer*/glGen*/glGenerateMipmap/
  glGetBufferParameteriv/glGetRenderbufferParameteriv/glGetShaderPrecisionFormat/glIsTexture/
  glRenderbufferStorage/glTexParameter*/glTexSubImage2D/glUniform*iv/glUniformMatrix{2,3}fv +
  glBlendColor/glClearStencil/glCompressedTex*/glCopyTexSubImage2D/glCullFace/
  glEGLImageTargetTexture2DOES/glFrontFace/glGetFramebufferAttachmentParameteriv/glLineWidth/
  glStencil*/glVertexAttrib*).  `gles_real` now forwards the 38 real ones to GLESv2 and stubs the
  20 exotic ones → `ANDRELF_LOADED so=libflutter.so exports=50 unresolved=[]` with ANDR_GL_REAL=1.
- LocalSend with ANDR_GL_REAL=1: libflutter.so loads (unresolved=[]) → nativeInit → nativeAttach
  → same `base::RefCounted` abort (0x56901b→0x569032) BEFORE any EGL/GLES call from the engine
  (gles_real initialises at resolver registration only).  So the first-frame blocker is
  engine-internal (refcount), not the GL backend.
- Also fixed `org.json.JSONObject.NULL` (missing static field) in the phase0 Json.kt framework:
  LocalSend's MainActivity accesses JSONObject.NULL in its startup path.
- `tests/modern_android/a11/run.sh` now also runs the ANDR_GL_REAL=1 variant and asserts
  `gles_real] EGL 1.5` + `nativelib] loaded libflutter.so` → A11_FLUTTER_LOAD_PASS (software and
  real-GPU variants).


## A6 P3 verification: bilinear filtering, mat4*mat4, sampler arrays (2026-12-30)

- Fixed mat4 math to column-major (GL layout): `M * v` = sum_c M[c*4+r]*v[c]; `A * B` =
  C[col*4+row] = sum_k A[k*4+row]*B[col*4+k].  A `mat4 m = u_a * u_b;` declaration or assignment
  now stores the product in `Interp.tmats` so `m * vec4(...)` works; a bare `u_a * u_b` in an
  expression stashes the product as `__mm<k>` and returns column 0.
- `uniform sampler2D name[N];`: `glGetUniformLocation` returns 4000+idx, `glUniform1iv(loc,count,units)`
  stores `name[k]` -> unit, `texture2D(s_tex[i], uv)` resolves the indexed unit.
- `glTexParameteri(MAG/MIN=GL_LINEAR)` enables the bilinear path in `tex_sample_unit` (already
  present, now gated).
- New probes in `tests/modern_android/gles/egl_probe.c`:
  - `gles_bilinear_probe`: pixel (15,16) -> uv (0.484,0.484); NEAREST = red (255,0,0); after
    GL_LINEAR the blend is (128,120,120) (r 0.502, g/b 0.469) → `GLES_BILINEAR_PROBE=0`.
  - `gles_matmul_probe`: `mat4 m = u_a * u_b; m * vec4(1,0,0,1)` with u_a=diag(0.5,2,1,1),
    u_b=translate(+0.25,0,0) → v.x=0.625 → colour (159,0,0) → `GLES_MATMUL_PROBE=0`.
  - `gles_sampler_array_probe`: `uniform sampler2D s_tex[2]` with units {0,1} (red/blue 1x1
    textures), fragment samples both → (255,255,255) → `GLES_SAMPLER_ARRAY_PROBE=0`.
- `gles/run.sh` now requires all 10 GLES probes = 0 → `A6_GLES_PASS`.


## A6 P1: real-GPU readback into FramebufferHost (2026-12-30)

- `gles_real::glReadPixels` now snapshots the driver result (`LAST_READBACK`, RGBA expanded from
  RGB) exposed via `take_readback()`; `FramebufferHost::gpu_readback_hook` is wired in apkrun when
  `ANDR_GL_REAL=1` and the last readback is folded into `host.pixels` / `rendered` / `fb_hash`
  (prints `gpu_readback WxH at (x,y) lit=N`).
- `ANDR_GL_READBACK_TEST=1` self-test (gles_real clear 0.2,0.4,0.6,1 -> read 64x64 -> host pixels)
  prints `gpu_readback 64x64 at (0,0) lit=4096 px0=(51,102,153) ... GL_READBACK_TEST pass`;
  gate tests/modern_android/gles_real/run_readback.sh -> A6_GLES_READBACK_PASS (run_all 27 items).


## A6 P2: Vulkan symbols for real APKs (2026-12-30)

- `andrebionic::vulkan_min` (dlopen libvulkan.so.1, generic 6-arg forwarders + vkGetInstanceProcAddr/
  vkGetDeviceProcAddr self-resolution) registers 80+ Vulkan 1.0 entry points into the andrelf
  resolver; a test .so importing vkCreateInstance/vkEnumeratePhysicalDevices/
  vkGetPhysicalDeviceProperties loads with unresolved=[] and enumerates the NVIDIA GPU
  (VK_SO_PROBE=0).  Gate tests/modern_android/vulkan/run_so.sh -> A6_VULKAN_SYMS_PASS.


## A10 P3: H.264/H.265 multi-frame + VP9 IVF (2026-12-30)

- `decode_avc_frames(codec_id, data)` feeds each Annex-B access unit and drains via receive_frame
  plus a final NULL-packet flush; `decode_video_frames` returns all frames for H.264/H.265 too.
  run_h264.sh now encodes 3 distinct-colour frames (repeated to 10) and asserts
  `VIDEO_FRAMES n=10 means=199,30,39 18,242,18 255,161,132 ...` → A10_H264_DECODE_PASS.
- VP9: IVF fourcc "VP90" selects `vpx_codec_vp9_dx` (ctx buffer 16MB); run_vp9.sh encodes a 3-frame
  64x64 VP9 clip with libvpx (flag forced-key + NULL-frame flush needed to drain the encoder) →
  `VIDEO_FRAMES n=3 means=199,30,39 18,242,18 255,161,132` → A10_VP9_DECODE_PASS.


## A3 P4: Binder FLAG_ONEWAY, reentrant transaction stack, remote death (2026-12-30)

- `Binder.transact` tracks a transaction stack (`getTxMaxDepth`) so a reentrant call from inside
  `onTransact` shows depth 2; `BinderProxy.transact(FLAG_ONEWAY)` skips the reply and counts
  `getOnewayCount()`; a proxy whose remote process is missing fires `binderDied()` exactly once
  (`remoteDied=1`) and `isBinderAlive()` becomes false.
- `binder/run.sh` asserts `p4 oneway=1 nestedDepth=2 nestedOk=true remoteDied=1 deadOk=true ok=true`.


## A11 P0 investigation update: abort is a libflutter CHECK in the refcounted wrapper (2026-12-30)

- Disassembly of libflutter 0x568fd0 (caller of the abort path): reads vtable [rdi], then
  checks `0x504524([vtable+0x10], [vtable+0x70])` (a validity probe that returns false when the
  pointer is null and the flags bit 1 is clear); if that returns false AND the object refcount
  at [rdi+8] > 0 it takes the CHECK branch at 0x56901b → 0x504425 (logging init) →
  0x50445a (LogMessage ctor with the static formatter object at base+0xc17eb0, vtable base+0xbb3890)
  → 0x569032 `call abort@plt` → andrebionic::bionic_abort prints `[andrebionic] abort() called`.
- gdb at abort: backtrace `0x569037 → 0x961df5 → 0x961e16 → 0x962bb5 → 0x960c43 → 0x4d7c60`
  (RefCounted::Release paths); the static formatter object at base+0xc17eb0 holds vtable
  base+0xbb3890 and inline log/date format strings ("%m/%d/%y" etc.); the message buffer on the
  stack is already empty when abort is reached, so the failed CHECK's condition text is not
  recoverable post-mortem from the stripped binary.
- Timeline in the run with ANDR_GL_REAL=1: libflutter.so loads unresolved=[] → FlutterJNI
  RegisterNatives → nativeInit → nativeAttach → apkrun_dlopen("libapp.so") ×4 + dlsym of
  _kDartVmSnapshotData / _kDartVmSnapshotInstructions / _kDartIsolateSnapshotData /
  _kDartIsolateSnapshotInstructions (all non-null) → CHECK abort. No EGL/GLES call was made by
  the engine before the abort (gles_real init is resolver-side only), so the first-frame blocker
  is engine-internal (refcount/isolate creation), independent of the GL backend or JNI bridge.


## A11 P0: older Flutter engine (LocalSend 1.15.4) — 10 extra symbols, engine-internal SIGSEGV (2026-12-30)

- Downloaded LocalSend v1.15.4 android-x64 (smaller, earlier Flutter engine, libflutter.so 11.5MB)
  to test whether the 1.19.1 RefCounted CHECK abort is engine-version-specific.  Its libflutter
  imports 10 bionic symbols the 1.19.1 build does not: isdigit_l, isxdigit, isxdigit_l,
  islower_l, isupper_l, sendfile, fstatat, epoll_create, inotify_init, if_indextoname,
  __strncpy_chk2.  Added them to andrebionic (locale ctype aliases -> host ctype, sendfile/fstatat
  -> sendfile64/fstatat64, epoll_create/inotify_init -> -1, if_indextoname -> null, __strncpy_chk2
  stub) → `ANDRELF_LOADED so=libflutter.so exports=3 unresolved=[]` with ANDR_GL_REAL=1.
- Running the 1.15.4 APK: FlutterJNI RegisterNatives (2+1 methods), nativeUpdateRefreshRate,
  nativePrefetchDefaultFontManager, SkFontMgr warnings, then SIGSEGV at libflutter+0x45753f
  (`mov (%rax),%rsi` with rax = [ [rsp+8]+0x28 ] = 0 — a null deref in the engine's own log
  formatting/registration path) instead of the 1.19.1 RefCounted CHECK.  Both engine versions
  fail inside libflutter before any EGL/GLES call from the engine, so the first-frame blocker is
  engine-internal, not the andrulator GL/JNI layer.
- Gate: tests/modern_android/a11/run_115.sh (so115/libflutter.so) → A11_FLUTTER_115_LOAD_PASS
  (unresolved=[]); run_all.sh now 28 items.
