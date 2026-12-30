# easy-os-andrulator

Clean-room Android user-space implementation for easyos zones.

`andrulator` runs standard Android APKs/DEX on easyos without reusing AOSP
runtime binaries, without a Linux ABI server, and without any Java source of
our own. The runtime is written in Rust; Android framework API surfaces may be
written in Kotlin and compiled to DEX that runs on our own DEX VM.

This is a separate track from the AOSP-reuse bring-up in
`easydev-org/unixulator` (`andrulator` branch).  That project remains the
"real ART + framework on ring-3 linuxserver" compatibility oracle and the
short-term path to running standard APKs.  `easy-os-andrulator` explores a
self-contained Android implementation in the spirit of `easy-os-darwulator`.

## Scope

* Target: Android 15 (API 35) x86_64 apps, APK/DEX format and framework API
  surface; primary guest classes are Kotlin/Java DEX apps (including Jetpack
  Compose).
* Host: easyos (microkernel + easyrt).  There is no `linuxserver`, linker64,
  bionic, libart, boot.art or `/dev/binder` in this design.
* Native APK `.so` code (and Flutter's `libflutter.so`) is **not** part of the
  initial phases; see `docs/PLAN.md` Phase 3 for the open decision.
* No base-linux development backend: development and verification happen on
  QEMU-booted easyos, same as the AOSP-reuse track.

## Own-code language rules

* Rust for the DEX VM, class library (`java.*`), graphics/services glue and
  the easyos backend.
* Kotlin for `android.*` framework API surfaces (compiled to DEX by `kotlinc`
  and loaded into the VM as our own boot framework), or Rust where a builtin
  is more natural.
* No new C or C++ sources of our own.
* No Java sources of our own; in particular `java.*` is implemented in Rust,
  not ported from OpenJDK/libcore.

## Third-party policy (see `docs/DECISIONS.md`)

Allowed:

* Upstream toolchain: `kotlinc`, Android build tools (`aapt2`, `d8`/`r8`) used
  only at build/test time, never shipped in the runtime.
* Pure-language libraries vendored unmodified: Kotlin stdlib, kotlinx.*,
  androidx/Compose DEX.
* Third-party C/C++ infrastructure as prebuilt dependencies behind a thin Rust
  FFI: Skia, HarfBuzz, ICU, Vulkan/Mesa, etc.

Not reused (read-only reference / behavior oracle only):

* AOSP platform binaries and SDK: linker64, bionic, libart, framework.jar,
  boot.art, hwui, system_server, SurfaceFlinger, emulator system images.
* OpenJDK/libcore class-library implementations.
* PureDarwin-style reference implementations are read-only references.

## Layout (planned)

```
crates/dex        DEX file parser / verifier
crates/vm         DEX interpreter, class loader, objects, GC, exceptions, monitors
crates/java       java.* builtins implemented in Rust
crates/android    android.* native hooks and easyos-facing services
kotlin/           android.* framework API layer (Kotlin -> DEX, our boot framework)
crates/gfx        Canvas / software rasterizer / text bridge
crates/services   PackageManager, ActivityManager, WindowManager, input
crates/rt         andrulator server + launcher (easyos backend)
tests/phase0      Kotlin DEX sample, imagefs payload, QEMU easyos harness
docs/             PLAN, DECISIONS, ARCH, FINDINGS
```

## Status

Phase 0-2 done, Phase 3 Compose-runtime slice done (2026-12-22): the Rust DEX
VM installs APKs (manifest + resources.arsc + classes.dex), runs our Kotlin
`android.*` framework, vendored kotlin-stdlib DEX and Compose runtime state
APIs, and a real @Composable composition with applier callbacks on QEMU-booted
easyos and prints PHASE1/PHASE2/PHASE3/PHASE4/PHASE5/PHASE6_ANDROID_PASS.
Phase 6 also renders a @Composable-built android.view tree through
ViewRootImpl into the framebuffer. See docs/PLAN.md and docs/FINDINGS.md; run
tests/phase{0,1,2,3}/run_easyos.sh, tests/phase4_compose/run_easyos.sh,
tests/phase5_compose_ui/run_easyos.sh and tests/phase6_render/run_easyos.sh.

### Phase 7 progress

The boot framework now also provides real `android.view`/`android.graphics`/
`android.text`/`android.content` APIs plus generated `android.*` API stubs, DEX
static-value support and native fallback stubs; host probes construct a real
`androidx.compose.ui.platform.ComposeView` from the vendored Compose 1.7.5 DEX
closure. See `docs/FINDINGS.md`.

### Phase 7: real Compose UI rendering

`tests/phase7_compose` runs a real `androidx.compose.ui.platform.ComposeView`
with a `@Composable` `Box`/`BasicText` graph through `AndroidComposeView`
measure/layout/draw into the framebuffer on host and QEMU/KVM easyos
(`PHASE7_HOST_PASS` / `PHASE7_ANDROID_PASS`, 26 lit pixels). The full vendored
Compose 1.7.5 + AndroidX DEX closure (28 DEX files, ~18 MiB) travels in the
`andru-db` SharedRegion on easyos.

### Phase 8: Activity lifecycle, frame clock, input, system services

`tests/phase8_lifecycle` drives the activity through `ActivityThread`
(create -> start -> resume -> window focus -> frame loop -> pause -> stop ->
destroy), exercises real `Choreographer` frame callbacks, delayed `Looper`
messages on the host clock, touch taps (click listener) and key events,
`PackageManager`, `Bundle`, `Intent` extras and `SharedPreferences` on host and
QEMU/KVM easyos (`PHASE8_HOST_PASS` / `PHASE8_ANDROID_PASS`, lit=4992).

### Phase 9: multi-app productization

`tests/phase9_multi_app` installs two APKs (`app.alpha`, `app.beta`) and runs
them in fresh VMs: PackageManager registry, per-app runtime permissions
(check/request), persistent per-app SharedPreferences across app restarts,
notifications, ActivityManager task list, and cross-app `startActivity`
(`PHASE9_MULTI_APP_PASS` on host and QEMU/KVM easyos, `PHASE9_ANDROID_PASS`).

### Phase 10: real font metrics and glyph rendering

Pure-Rust TrueType parser and scanline anti-aliased rasterizer with an embedded
DejaVuSans font (`crates/andrulator/src/font.rs`), wired into `Paint`
measure/break/metrics, `Layout`/`StaticLayout` line wrapping and
`Canvas.drawText` with text size. `tests/phase10_text` passes on host and
QEMU/KVM easyos (`PHASE10_TEXT_PASS`, lit=468); Compose `BasicText("Hi")` in
Phase 7 now renders real glyphs (lit=83).

### Phase 11: VM garbage collector

Mark/sweep GC with safepoint frame roots, tombstone slot reuse, adaptive
threshold and `System.gc()`; `android.os.GcStats` exposes cycle/live/free
counters. `tests/phase11_gc` passes on host and QEMU/KVM easyos
(`PHASE11_GC_PASS`, lit=4992).

### Phase 12: disk-backed persistent storage

A ring-3 virtio-blk v2 driver (`crates/server/src/store.rs`) and the
`ANDRSTORE1` on-disk format persist SharedPreferences across easyos reboots.
`tests/phase12_storage` boots QEMU/KVM twice with the same disk image and
verifies the store is reloaded (`PHASE12_STORAGE_PASS`, lit=4992).

### Phase 13: faster interpreter

Arc-shared method code, cached method keys and field references, and
virtual-dispatch/instance-field inline caches with `android.os.VmStats`
counters. `tests/phase13_interp` verifies correctness and a 100% inline-cache
hit ratio on host and QEMU/KVM easyos (`PHASE13_INTERP_PASS`, lit=4992).

### Phase 14: Service lifecycle, WindowManager, per-service processes

Real `android.app.Service`/`IntentService` lifecycle + binding, `ServiceConnection`,
`startService`/`bindService`/`stopService` (same-package in-process, cross-package
dispatched to the host), and a shared `WindowManager` tracking focused windows
and attached decor views. On easyos a cross-package service runs in its own
easyos task with its own address space and VM (spawned from the server ELF in
the `andru-self` region, argv `svc:<component>`). `tests/phase14_services`
passes on host and QEMU/KVM easyos (`PHASE14_HOST_PASS`,
`PHASE14_ANDROID_PASS`, service task exit=0).

### Phase 15: auto-stub fallback and real-APK runner

Unknown `android.*`/`androidx.*` classes are auto-synthesized with generic
method/constructor/static/instance-field fallbacks and a missing-API report;
`java.*` gaps found by running real APKs were filled. `tests/realapp/run_host.sh`
runs any APK on the host VM; `tests/phase15_autostub` passes on host and
QEMU/KVM easyos (`PHASE15_STUB_PASS`, `PHASE15_ANDROID_PASS`). F-Droid and
Fossify Clock now run to the AppCompat theme check.

### Phase 16: resource table themes and layout inflation

Full `resources.arsc` parsing (configs, references, style/theme bags, file
entries), real `Theme`/`TypedArray` attribute resolution, binary AXML
`LayoutInflater` with `<merge>`/`<include>` and real widgets (TextView, Button,
EditText, CheckBox, ImageView, LinearLayout, FrameLayout, RelativeLayout,
ScrollView, ListView, Toolbar). `tests/phase16_layout` inflates a real layout
resource and resolves manifest theme attributes on host and QEMU/KVM easyos
(`PHASE16_LAYOUT_PASS`, `PHASE16_ANDROID_PASS`).

### Modern Android streams (A0–A12 gates)

`tests/modern_android/run_all.sh` runs 28 stream gates on the host: real GPU
EGL/GLES (`ANDR_GL_REAL=1`, `andrebionic::gles_real`, NVIDIA A800 headless
surfaceless EGL + GLES 3.2), Vulkan (headless probe + APK symbol table via
`andrebionic::vulkan_min`), the GLES software rasteriser with a 10-probe GLSL
subset interpreter (arrays, structs, sampler arrays, bilinear filtering,
mat4 math), real-GPU readback into `FramebufferHost`, A10 codecs (VP8 IVF/WebM,
VP9 IVF, H.264, H.265 via host libavcodec, multi-frame MediaCodec, real
MediaExtractor, libsndfile audio), A3 Binder/Parcel (local + cross-process
transactions, refcount/weak refs/death notification, oneway, reentrant depth,
thread-level and batch concurrency), and A11 Flutter engine loading
(`libflutter.so` unresolved=[] with the real GPU backend; first frame is
blocked by an engine-internal RefCounted abort, see `docs/FINDINGS.md`).

Developer notes: `DEVELOP.md`.
