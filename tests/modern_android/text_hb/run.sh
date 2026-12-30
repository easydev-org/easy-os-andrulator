#!/usr/bin/env bash
# A7 HarfBuzz shaping gate: runs the Phase 10 text probe with the default apkrun (real HarfBuzz +
# FreeType hb_ft_font shaping is now ON by default; ANDR_NO_HARFBUZZ=1 selects the built-in path)
# and requires the same pass criteria as the built-in TrueType path
# (proportional advances: W > i, Hello == sum of glyphs, breakText n=5, layout/metrics OK).
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
[ -x "$ROOT/target/release/apkrun" ] || { echo "A7_HARFBUZZ_FAIL (no apkrun)"; exit 1; }
[ -f "$ROOT/tests/phase10_text/out/app-unsigned.apk" ] || ( cd "$ROOT/tests/phase10_text" && bash build_apk.sh >/dev/null 2>&1 )
DATA="${TMPDIR:-/tmp}/a7_hb_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a7_hb.log"
ANDR_NO_NET=1 ANDR_DISPLAY=240x320 ANDR_MAX_FRAMES=10 \
  ANDR_DATA_DIR="$DATA" ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase10_text/out/app-unsigned.apk" > "$LOG" 2>&1 || true
grep -a 'p10:' "$LOG" | sed 's/^log p10://' | head -5 | cut -c1-200
ok=1
grep -aq 'PHASE10_TEXT_PASS' "$LOG" || ok=0
# HarfBuzz-specific metrics (proportional: Hello=40.578, Hi=16.484, i=4.453)
grep -aq 'p10:measure Hi=16.484375 W=15.828125 i=4.453125 Hello=40.578125' "$LOG" || ok=0
grep -aq 'p10:breakText n=5' "$LOG" || ok=0
if [ "$ok" -eq 1 ]; then echo "A7_HARFBUZZ_PASS"; else echo "A7_HARFBUZZ_FAIL"; tail -10 "$LOG"; exit 1; fi
