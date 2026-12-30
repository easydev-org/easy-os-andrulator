#!/usr/bin/env bash
# A6 P0 real-GPU gate: loads a .so that imports EGL/GLES entry points and runs it through
# andrebionic::gles_real (dlopen libEGL.so.1 + libGLESv2.so.2; EGL_PLATFORM_SURFACELESS_MESA
# headless display + pbuffer + OpenGL ES 3.x context on the host GPU).  Verifies:
#   * eglInitialize / glGetString report a real GLES 3.x renderer
#   * glClearColor(red)+glClear+glReadPixels round-trip = [255,0,0,255]
#   * real GLSL shader (attribute + u_color uniform) draws (77,51,128)
#   * depth test (far red z=0.9, near blue z=0.1) keeps the near blue at the centre
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a6_gles_real"; mkdir -p "$OUT"
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
cc -O1 -shared -fPIC -Wl,--allow-shlib-undefined -o "$OUT/libreal_probe.so" "$HERE/real_probe.c"
LOG="$OUT/out.txt"
ANDR_GL_REAL=1 ANDR_GL_TRACE=1 "$BIN" "$OUT/libreal_probe.so" > "$LOG" 2>&1 || true
grep -a 'gles_real\] EGL\|GLES_REAL_PROBE\|ANDRELF_LOADED' "$LOG" | cut -c1-200
if grep -aq 'GL_RENDERER=' "$LOG" && grep -aq 'GLES_REAL_PROBE=0' "$LOG" && grep -aq 'unresolved=\[\]' "$LOG"; then
  echo "A6_GLES_REAL_PASS"
else
  echo "A6_GLES_REAL_FAIL"; tail -10 "$LOG"; exit 1
fi
