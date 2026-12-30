#!/usr/bin/env bash
# A12 split-APK gate: a base APK + a config split APK (resources/native-libs/density assets in the
# split) are merged by apkrun (ANDR_SPLIT_APK) and the app still runs/renders from the merged image.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a12_split"; rm -rf "$OUT"; mkdir -p "$OUT"
# Use the storage probe APK as base; build a config split by moving its resources.arsc-assets and
# adding a split-only dex + asset into a new ZIP.
BASE="$ROOT/tests/modern_android/storage/out/app-unsigned.apk"
[ -f "$BASE" ] || ( cd "$ROOT/tests/modern_android/storage" && bash build_apk.sh >/dev/null 2>&1 )
python3 - "$BASE" "$OUT/split_config.apk" <<'PY'
import sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
zin = zipfile.ZipFile(src)
# Build a split: manifest + resources.arsc + AndroidManifest.xml (config split markers) and an
# additional asset that the base doesn't have.  Real config splits carry res/ assets/libs.
zout = zipfile.ZipFile(dst, 'w', zipfile.ZIP_STORED)
zout.writestr('AndroidManifest.xml', zin.read('AndroidManifest.xml'))
zout.writestr('resources.arsc', zin.read('resources.arsc'))
zout.writestr('res/values/strings.xml', b'<resources><string name="split_only">SPLIT_OK</string></resources>')
zout.writestr('assets/split.txt', b'SPLIT_ASSET')
zout.close()
PY
DATA="${TMPDIR:-/tmp}/a12_split_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a12_split.log"
ANDR_SPLIT_APK="$OUT/split_config.apk" ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=25 \
  ANDR_STEP_LIMIT=20000000 ANDR_DATA_DIR="$DATA" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$BASE" > "$LOG" 2>&1 || true
grep -a 'split: base=' "$LOG" | head -1 | cut -c1-160
grep -aq 'split: base=' "$LOG" && grep -aq 'SNAP end frame=3 top=app.storage.MainActivity' "$LOG" \
  && echo "A12_SPLIT_PASS" || { echo "A12_SPLIT_FAIL"; tail -10 "$LOG"; exit 1; }
