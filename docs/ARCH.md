# Architecture

## Layers

```
         +-------------------------------------------+
         | APK (DEX + manifest + resources + assets) |
         +-------------------------------------------+
                              |
  +---------------------------v-----------------------+
  | VM (Rust)                                         |
  |  dex parser -> class loader -> interpreter/JIT    |
  |  objects, GC, exceptions, monitors, threads       |
  |  builtins: java.* (Rust)                          |
  +---------------------------v-----------------------+
                              |
  +---------------------------v-----------------------+
  | Android framework (our own DEX, Kotlin)           |
  |  android.app / content / os / view / graphics ... |
  +---------------------------v-----------------------+
                              |
  +---------------------------v-----------------------+
  | andrulator services (Rust, in-process or separate)|
  |  PackageManager, ActivityManager, WindowManager,  |
  |  input dispatch, resources, storage               |
  +---------------------------v-----------------------+
                              |
  +---------------------------v-----------------------+
  | easyos backend (easyrt): endpoints, frames,       |
  |  imagefs VFS, display framebuffer, input, timers  |
  +---------------------------------------------------+
```

There is no guest native code and no Linux process: a guest app runs as DEX
methods executed by our VM inside the andrulator server task.  Threads are VM
threads mapped onto easyos tasks or a cooperative scheduler; synchronization is
implemented inside the VM (`monitor`, `Thread`, `java.util.concurrent`).

## VM model

* All references are VM-managed handles/pointers in the Rust heap or
  frame-backed arenas; there is no mmap-per-page guest address space.
* Classes are resolved from: (1) builtin Rust classes (`java.*`), (2) our
  boot framework DEX (`android.*`), (3) the app's `classes*.dex`.
* Methods are either DEX bytecode, framework DEX bytecode, or Rust native
  hooks registered by descriptor/signature.  The native hook interface is
  internal to the VM (no JNI, no ELF, no `dlsym`).
* Phase 0 interpreter covers the integer/object subset needed by a vertical
  slice; later work adds a fast interpreter/JIT, precise/concurrent GC, full
  exception tables and reflection/annotations.

## `java.*` builtins in Rust

Builtin classes expose normal DEX-visible names, fields and method signatures
(`java/lang/Object.<init>()V`, `java/lang/String.length()I`, ...), so vendored
Kotlin/Compose DEX links against them unchanged.  Each builtin method is a
Rust function operating on the VM object model.  Coverage is driven by the
actual reachable references from Kotlin stdlib and Compose, growing from a
small Phase 0 set to collections/concurrency/IO/reflection in Phase 1-2.

## Native hooks between Kotlin framework and Rust

Kotlin framework code declares native methods with a fixed internal naming
scheme; the VM resolves them to Rust functions registered at startup rather
than JNI symbol lookup.  Examples: `Canvas.nativeDrawRect`,
`Window.nativePresent(buffer)`, `SystemClock.nativeUptimeMillis`.

## easyos backend

Phase 0 embeds the test APK/DEX directly in the launcher, runs the VM in the
andrulator task, writes a marker to the serial console and to a small software
framebuffer; no linuxserver or imagefs is required for the first marker.  Later
phases read APKs through imagefs, use a display/input service, and split
services across easyos endpoints while keeping the VM single-process or
multi-process as needed.
