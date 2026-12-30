#!/usr/bin/env bash
# A6 EGL/GLES software-layer gate: a .so importing real EGL/GLES symbols loads with zero
# unresolved imports and drives eglGetDisplay/Initialize/ChooseConfig/CreateContext/MakeCurrent +
# glGetString/glClearColor/glClear/glCreateShader/glCreateProgram through andrebionic's gles_impl.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a6_gles"; mkdir -p "$OUT"
cc -O1 -shared -fPIC -Wl,--allow-shlib-undefined -o "$OUT/libgles_probe.so" "$HERE/egl_probe.c"
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
"$BIN" "$OUT/libgles_probe.so" > "$OUT/out.txt" 2>&1 || true
grep -a 'ANDRELF_LOADED\|GLES_PROBE\|GLES_DRAW_PROBE\|GLES_TEX_PROBE\|GLES_DEPTH_PROBE\|GLES_SHADER_PROBE\|GLES_FUNC_PROBE\|GLES_ARRAY_PROBE' "$OUT/out.txt" | cut -c1-160
if grep -aq 'GLES_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_DRAW_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_TEX_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_DEPTH_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_SHADER_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_FUNC_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_ARRAY_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_BILINEAR_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_MATMUL_PROBE=0' "$OUT/out.txt" && grep -aq 'GLES_SAMPLER_ARRAY_PROBE=0' "$OUT/out.txt" && grep -aq 'unresolved=\[\]' "$OUT/out.txt"; then echo "A6_GLES_PASS"; else echo "A6_GLES_FAIL"; exit 1; fi
