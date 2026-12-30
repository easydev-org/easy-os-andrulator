#!/usr/bin/env bash
# Modern Android compatibility plan (A0-A12) gate summary: runs every stream probe that exists
# and reports PASS/FAIL per stream.  Streams without a probe yet are reported PENDING.
set -u
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
cd "$ROOT"
( cd tests/phase0 && bash build_dex.sh >/dev/null 2>&1 ) || true
fail=0
run() { # name script
  local name="$1" script="$2" out
  out="$(timeout 600 bash "$script" 2>&1 | grep -E '[A-Z][0-9]+(_[A-Z0-9]+)*_PASS|PHASE[0-9]+_HOST_PASS' | tail -1)"
  if [ -n "$out" ]; then echo "A-stream $name  $out"; else echo "A-stream $name  FAIL"; fail=1; fi
}
run "A0 ELF64 loader"        "$HERE/elf/run.sh"
run "A1 bionic ABI"          "$HERE/bionic/run.sh"
run "A2 JNI + loadLibrary"   "$HERE/jni/run.sh"
run "A3/A9 storage persist"  "$HERE/storage/run.sh"
run "A4 UI/lifecycle"        "tests/phase16_layout/run_host.sh"
run "A4 layout-inflate"      "tests/phase15_autostub/run_host.sh"
run "A7 text (TrueType)"     "tests/phase10_text/run_host.sh"
run "A5/A6/A10 framework"    "$HERE/framework/run.sh"
run "A8 net/TLS"             "tests/phase17_net/run_host.sh"
run "A11 Flutter/RN load"    "$HERE/a11/run.sh"
run "A11 Flutter 1.15 engine" "$HERE/a11/run_115.sh"
run "A12 APK v2 signature"   "$HERE/signing/run.sh"
run "A6 EGL/GLES layer"      "$HERE/gles/run.sh"
run "A6 real GPU (EGL/GLES)" "$HERE/gles_real/run.sh"
run "A6 real GPU readback"  "$HERE/gles_real/run_readback.sh"
run "A6 Vulkan backend"      "$HERE/vulkan/run.sh"
run "A6 Vulkan APK symbols"  "$HERE/vulkan/run_so.sh"
run "A3 multi-app/services"  "$HERE/a3_services/run.sh"
run "A3 real multi-process"  "$HERE/a3_services/run_proc.sh"
run "A3 Binder/Parcel IPC"   "$HERE/binder/run.sh"
run "A12 split APK"          "$HERE/split/run.sh"
run "A10 audio/video sink"   "$HERE/a10_media/run.sh"
run "A10 video decode (VP8)" "$HERE/a10_media/run_video.sh"
run "A10 MediaCodec API"     "$HERE/a10_media/run_codec.sh"
run "A10 WebM (EBML/VP8)"   "$HERE/a10_media/run_webm.sh"
run "A10 H.264 (AVC)"       "$HERE/a10_media/run_h264.sh"
run "A10 H.265 (HEVC)"      "$HERE/a10_media/run_h265.sh"
run "A10 VP9 (IVF)"         "$HERE/a10_media/run_vp9.sh"
echo "--- follow-ups (not separate streams): Flutter first frame (engine-internal RefCounted abort), AV1/MP4 decode, Binder true OS threads"
if [ "$fail" -eq 0 ]; then echo "MODERN_ANDROID_STREAMS_PASS"; else echo "MODERN_ANDROID_STREAMS_FAIL"; exit 1; fi
