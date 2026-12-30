#!/usr/bin/env bash
# A3/A9 storage gate: AccountManager accounts + password + userdata + SharedPreferences survive
# a full process restart (same ANDR_DATA_DIR, two apkrun invocations).
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
bash "$HERE/build_apk.sh" >/dev/null
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }
DATA="${TMPDIR:-/tmp}/a3_storage_data"; rm -rf "$DATA"; mkdir -p "$DATA"
run_once() {
  ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=25 ANDR_STEP_LIMIT=20000000 \
    ANDR_DATA_DIR="$DATA" \
    ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
    timeout 120 "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" 2>&1
}
run_once | grep -a 'storage' | sed 's/^log storage://' || true
run_once | grep -a 'storage' | sed 's/^log storage://' || true
LOG="${TMPDIR:-/tmp}/a3_storage_run2.log"
run_once > "$LOG" 2>&1
grep -aq 'A3_STORAGE_PASS' "$LOG" && echo "A3_STORAGE_PASS" || { echo "A3_STORAGE_FAIL"; tail -20 "$LOG"; exit 1; }
