# Findings

Facts verified while building easy-os-andrulator.  Append-only; each item
notes how it was observed.

## Status

Phase 0 not started yet (planning only).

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
