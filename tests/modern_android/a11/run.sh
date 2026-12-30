#!/usr/bin/env bash
# A11 Flutter/RN probe: loads a real Flutter app's x86_64 libflutter.so (LocalSend v1.19.1
# android-x64, downloaded on demand if missing) with andrelf + andrebionic, and verifies that the
# engine's 485 imports resolve (EGL/GLES/libandroid/libc++/bionic) and apkrun's
# System.loadLibrary loads it and runs FlutterJNI RegisterNatives.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
APK="$HERE/localsend-x64.apk"
if [ ! -f "$APK" ]; then
  mkdir -p "$HERE"
  if [ -n "${https_proxy:-}" ] && timeout 300 curl -sL -o "$APK" "https://github.com/localsend/localsend/releases/download/v1.19.1/LocalSend-1.19.1-android-x64.apk"; then :; else echo "A11_FLUTTER_FAIL (no APK and download failed)"; exit 1; fi
fi
SO="$HERE/so/lib/x86_64/libflutter.so"
if [ ! -f "$SO" ]; then mkdir -p "$HERE/so"; unzip -o -q "$APK" "lib/x86_64/*" -d "$HERE/so"; fi
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
LOG="${TMPDIR:-/tmp}/a11_flutter_loader.log"
"$BIN" "$SO" > "$LOG" 2>&1 || true
grep -a 'ANDRELF_LOADED' "$LOG" | cut -c1-140
ok=1
grep -aq 'so=libflutter.so' "$LOG" || ok=0
grep -aq 'unresolved=\[\]' "$LOG" || ok=0
# apkrun path: System.loadLibrary("flutter") loads the APK's libflutter.so; FlutterJNI natives
# register via JNI RegisterNatives (then engine nativeInit still needs real Dart VM/GL bring-up).
ALOG="${TMPDIR:-/tmp}/a11_flutter_apkrun.log"
rm -rf "${TMPDIR:-/tmp}/a11_ls_data"; mkdir -p "${TMPDIR:-/tmp}/a11_ls_data"
timeout 180 env ANDR_NATIVE_TRACE=1 ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=8 ANDR_STEP_LIMIT=20000000 \
  ANDR_DATA_DIR="${TMPDIR:-/tmp}/a11_ls_data" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$APK" > "$ALOG" 2>&1 || true
grep -a 'nativelib] loaded libflutter.so' "$ALOG" | head -1 | cut -c1-140
grep -aq 'nativelib] loaded libflutter.so' "$ALOG" || ok=0
grep -aq 'RegisterNatives desc=.Lio/flutter/embedding/engine/FlutterJNI;.' "$ALOG" || ok=0
grep -aq 'ALOG p6 flutter' "$ALOG" || ok=0
# Real-GPU variant: ANDR_GL_REAL=1 (andrebionic::gles_real on the NVIDIA A800) so libflutter's 58
# extra GLES3 entry points resolve; the engine still aborts inside nativeAttach's RefCounted path
# (engine-level, independent of GL), but the load now reports unresolved=[] with the real GPU layer.
RLOG="${TMPDIR:-/tmp}/a11_flutter_realgl.log"
rm -rf "${TMPDIR:-/tmp}/a11_ls_realgl_data"; mkdir -p "${TMPDIR:-/tmp}/a11_ls_realgl_data"
timeout 180 env ANDR_GL_REAL=1 ANDR_GL_TRACE=1 ANDR_NATIVE_TRACE=1 ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=8 ANDR_STEP_LIMIT=20000000 \
  ANDR_DATA_DIR="${TMPDIR:-/tmp}/a11_ls_realgl_data" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$APK" > "$RLOG" 2>&1 || true
grep -a 'gles_real\] EGL' "$RLOG" | head -1 | cut -c1-160
grep -aq 'gles_real\] EGL 1.5' "$RLOG" || ok=0
grep -aq 'nativelib\] loaded libflutter.so' "$RLOG" || ok=0
if [ "$ok" -eq 1 ]; then echo "A11_FLUTTER_LOAD_PASS (libflutter.so loaded, JNI_OnLoad/FlutterJNI natives reached; real EGL/GLES backend active; full Dart VM/GL render is follow-up)"; else echo "A11_FLUTTER_LOAD_FAIL"; tail -10 "$LOG"; tail -10 "$ALOG"; tail -10 "$RLOG"; exit 1; fi
