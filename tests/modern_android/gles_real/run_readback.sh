#!/usr/bin/env bash
# A6 P1 gate: real-GPU glReadPixels readback folded into the host FramebufferHost
# (andrebionic::gles_real::take_readback -> FramebufferHost::gpu_readback_hook -> pixels/fb_hash).
# Clears the real EGL pbuffer to (0.2,0.4,0.6,1) on the NVIDIA GPU, reads 64x64 RGBA, verifies
# every pixel is lit, px0 = (51,102,153) and fb_hash is non-zero.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
LOG="${TMPDIR:-/tmp}/a6_gles_readback.log"
ANDR_GL_READBACK_TEST=1 timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a 'gpu_readback\|GL_READBACK_TEST' "$LOG" | head -2 | cut -c1-200
if grep -aq 'gpu_readback 64x64 at (0,0) lit=4096 px0=(51,102,153)' "$LOG" && grep -aq 'GL_READBACK_TEST pass' "$LOG"; then echo "A6_GLES_READBACK_PASS"; else echo "A6_GLES_READBACK_FAIL"; tail -6 "$LOG"; exit 1; fi
