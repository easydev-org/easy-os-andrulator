#!/usr/bin/env bash
# A5/A6/A10 framework probe: PackageManager/Intent, BitmapFactory PNG decode + Canvas, MediaPlayer.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
bash "$HERE/build_apk.sh" >/dev/null
DATA="${TMPDIR:-/tmp}/a5_fw_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a5_fw.log"
ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=25 ANDR_STEP_LIMIT=20000000 \
  ANDR_DATA_DIR="$DATA" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" > "$LOG" 2>&1 || true
grep -a 'fwprobe' "$LOG" | sed 's/^log fwprobe://' || true
if grep -aq 'A5_A6_A10_PASS' "$LOG"; then echo "A5_A6_A10_PASS"; else echo "A5_A6_A10_FAIL"; tail -20 "$LOG"; exit 1; fi
