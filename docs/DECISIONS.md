# Decision record

## D1. Clean-room Android, separate from AOSP-reuse track

`easy-os-andrulator` does not reuse AOSP runtime binaries.  The existing
`unixulator` + ring-3 `linuxserver` work stays as the AOSP-on-easyos track and
as the behavioral oracle for standard APK compatibility.

Rationale: a new Android implementation (like `easy-os-darwulator` for Darwin)
should own its VM, class libraries, framework and service semantics.  AOSP
binaries may be studied for ABI/API behavior, docs and tests, but are not
executed as part of the product.

## D2. Own-code languages: Rust + Kotlin only

* Rust: DEX parser, VM/interpreter, GC, `java.*` builtins, graphics/services
  glue, easyos backend.
* Kotlin: `android.*` API layer, compiled to DEX and loaded as our own boot
  framework.
* No new C/C++ and no Java sources in this repository.
* `java.*` must not be copied or linked from OpenJDK/libcore; it is written in
  Rust as VM builtin classes (DEX-visible descriptors, fields and method
  signatures, native bodies inside the VM).

## D3. Third-party reuse boundary

Allowed and encouraged:

1. Toolchain: `kotlinc`, `aapt2`, `d8`/`r8` (Android build-tools) and similar
   tools used to build and test guest apps.  These are build-time tools, not
   runtime components.
2. Pure-language libraries vendored unmodified under `third_party/`:
   Kotlin stdlib, kotlinx.*, androidx / Jetpack Compose DEX.  Their license and
   version are recorded; we avoid modifying them.
3. Third-party C/C++ infrastructure as prebuilt dependencies via a Rust FFI:
   Skia, HarfBuzz, ICU, Vulkan/Mesa, etc.  They are not our source, must not
   require us to author C/C++, and sit behind stable Rust wrappers.

Not reused:

4. AOSP platform binaries/artifacts: `linker64`, bionic, `libart.so`,
   `framework.jar`, `boot.art`, hwui, `system_server`, SurfaceFlinger, Android
   SDK system images and binaries.  AOSP source, documentation and CTS
   behavior are read-only references.
5. OpenJDK/libcore Java implementations.  `java.*` is Rust builtins.
6. Other clean-room systems (e.g. PureDarwin) are read-only references.

## D4. No Linux ABI in the new track

`easy-os-andrulator` does not use `linuxserver` and does not emulate Linux
syscalls.  DEX bytecode is interpreted/compiled by our Rust VM in-process, so
there is no ELF loader, no bionic TLS/linker namespace, no boot image and no
Binder driver.  Android IPC semantics (Binder/AIDL transactions) and device
services are reimplemented natively on easyos endpoints/shared memory.

Consequence: APK native `.so` libraries are not supported in Phases 0-2.
Flutter/Dart APKs always contain `libflutter.so`; they fall under the Phase 3
decision (a narrow ELF/NDK compatibility layer or porting engines to our
platform interface).

## D4-correction (2026-12-30): D4 reversed — native code is required

`docs/DECISIONS.md` D4 (“No Linux ABI / no ELF loader / no native `.so`”) is
reversed. Running standard Android apps requires a real Android ELF loader,
JNI, bionic ABI and native `.so`/Flutter support; the clean-room rule applies
to *not reusing AOSP binaries*, not to excluding native code. See
`docs/ANDROID_COMPAT_SYSTEM_PLAN.md` for the replacement architecture.

## D5. Verification on easyos only

All integration verification runs on QEMU-booted easyos via KVM, using the
existing kernel/easyrt harness style.  No base-linux backend is introduced.
Kernel defects are filed upstream (`easydev-org/easy-os-kernel`), not patched
locally.

## D6. `android.*` API layer in Kotlin; framework is our own DEX

`android.*` framework classes are authored in Kotlin, compiled to DEX at build
time and packaged as our boot framework.  Native operations (Canvas drawing,
window buffers, input, files, clocks, threading) cross into Rust via explicit
VM native hooks.  `java.*` remains Rust builtins so that both our framework
DEX and vendored Kotlin/Compose DEX resolve against the same class library.
