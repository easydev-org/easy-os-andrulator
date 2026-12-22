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
