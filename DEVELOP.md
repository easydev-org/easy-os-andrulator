# easy-os-andrulator — developer guide

## Build

    . /home/easy-os-andrulator/tmp/env.sh   # PATH/JAVA_HOME/ANDR_CORPUS/...
    cargo build --release --offline
    cargo build --release -p andrelf --example load_so --offline
    (cd tests/phase0 && bash build_dex.sh)  # boot.dex / overlay.dex framework DEX

## Host gates

    bash tests/modern_android/run_all.sh                  # 27 stream gates
    python3 tools/abi/scenario_scan.py check "$ANDR_CORPUS"/*.apk
    python3 tools/abi/behavior_report.py check "$ANDR_CORPUS"
    python3 tools/abi/coverage_trend.py check

## Stream gates (tests/modern_android)

| dir | what it gates |
|---|---|
| gles | software rasteriser + GLSL mini interpreter, 10 probes (`A6_GLES_PASS`) |
| gles_real | real NVIDIA EGL 1.5/GLES 3.2 headless backend (`A6_GLES_REAL_PASS`) + glReadPixels readback into FramebufferHost (`A6_GLES_READBACK_PASS`); enabled with `ANDR_GL_REAL=1` |
| vulkan | headless Vulkan probe via `apkrun` (`ANDR_VULKAN_PROBE=1`, `A6_VULKAN_PASS`) + APK-importable Vulkan symbols (`andrebionic::vulkan_min`, `A6_VULKAN_SYMS_PASS`) |
| a10_media | VP8 IVF/WebM, VP9, H.264, H.265 (host libavcodec in `third_party/avcodec_host`, fetched by `tools/setup_avcodec.sh`), MediaCodec (multi-frame), MediaExtractor, audio |
| binder | Binder/Parcel local + child-process transactions, refcount/weak/death, oneway, reentrant depth, concurrency (`A3_BINDER_PASS`) |
| a11 | libflutter.so load + FlutterJNI RegisterNatives + nativeInit/nativeAttach (software and `ANDR_GL_REAL=1` variants) |
| jni, bionic, elf, split, storage, signing, framework, a3_services, text_hb | supporting ABI/system gates |

## Key modules

- `crates/andrebionic/src/lib.rs` — bionic/pthread/libc stubs + `gles_impl` software GLES rasteriser
  and GLSL interpreter (`glCreateShader`/`glLinkProgram`/`glDrawArrays`, Expr/Stmt AST, arrays,
  structs, sampler arrays, mat4 uniforms, bilinear filtering).
- `crates/andrebionic/src/gles_real.rs` — real EGL/GLES via dlopen; `ANDR_GL_REAL=1` selects it in
  `register_gles`; `take_readback()` feeds `FramebufferHost::gpu_readback_hook`.
- `crates/andrebionic/src/vulkan_min.rs` — dlopen libvulkan.so.1 forwarders + `vkGetInstanceProcAddr`.
- `crates/apkrun/src/videodecode.rs` — libvpx (VP8/VP9), libavcodec (H.264/H.265), IVF/WebM demux,
  multi-frame `decode_video_frames`, `extract_samples`.
- `crates/apkrun/src/vulkan_probe.rs`, `crates/apkrun/src/nativelib.rs` — Vulkan probe, APK `.so`
  loader with `dlopen`/`dlsym` bridge for Flutter snapshots.
- `tests/phase0/framework/` — Kotlin framework (AndroidMisc.kt Binder/Parcel, AndroidMedia.kt
  MediaCodec/MediaExtractor, Parcel.kt, Json.kt ...). Edit then rebuild `boot.dex`.

## Env switches

`ANDR_GL_REAL=1` real GPU EGL/GLES; `ANDR_GL_TRACE=1` EGL init logging; `ANDR_VULKAN_PROBE=1`;
`ANDR_DL_TRACE=1`/`ANDR_NATIVE_TRACE=1` APK native lib load; `ANDR_VIDEO_PROBE=<file>` decode probe;
`ANDR_MEDIA_TRACE=1` codec trace; `ANDR_BINDER_PROC=1` remote binder child process;
`ANDR_GL_READBACK_TEST=1` GPU readback self-test; `ANDR_DISPLAY=WxH` framebuffer size.

## Gotchas

- `scenario_scan.py`/`coverage_trend.py` need `tests/phase0/out/boot.dex` (run `tests/phase0/build_dex.sh`).
- After editing Kotlin framework files, rebuild phase0 dex **and** each gate's APK (`build_apk.sh`).
- Host `apt-get install ffmpeg` is broken (dpkg statoverride on shared pod); `tools/setup_avcodec.sh`
  fetches Ubuntu .debs into gitignored `third_party/avcodec_host`.
- `andrebionic::init()` must store the loaded `Api` into the global before use (first gles_real bug).
- Software rasteriser uses column-major GL mat4 and `v = 1 - y/h` uv; bilinear probes assume this.
- A11 Flutter first frame is blocked by an engine-internal `base::RefCounted` abort (0x56901b ->
  0x569032) before any EGL call; see docs/FINDINGS.md.
