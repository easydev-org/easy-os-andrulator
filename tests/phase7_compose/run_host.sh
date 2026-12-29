#!/usr/bin/env bash
# Phase 7 host test: run the real androidx ComposeView/AndroidComposeView APK on
# the host VM (crates/apkrun) with the vendored Compose 1.7.5 + AndroidX DEX
# closure. Prints PHASE7_HOST_PASS on success.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
THIRD="${THIRD_PARTY:-/tmp/compose}"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"

KOTLINC="$ANDROID_TOOLS/kotlinc20/bin/kotlinc" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$HERE/build_apk.sh" >/dev/null

( cd "$ROOT" && cargo build --release --offline 2>&1 | grep -E '^error' -A6 | head -20 || true )
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }

DEXS=""
add() { [ -f "$1" ] && DEXS="${DEXS:+$DEXS:}$1"; }
add "$ROOT/tests/phase2/out/stdlib.dex"
add "$THIRD/rt/classes.dex"
add "$THIRD/col/colledex/classes.dex"
add "$THIRD/co/dex/classes.dex"
for x in uunit ugeom ugfx utext uutil ui fnd; do add "$THIRD/$x/classes.dex"; done
for x in fl ac save pool act core saved lr lvm lc cr; do add "$THIRD/extra/$x/dex/classes.dex"; done
add "$THIRD/extra/ccxdex/classes.dex"
add "$THIRD/extra/lrcdex/classes.dex"
add "$THIRD/extra/kreflect/dex/classes.dex"
add "$THIRD/extra/emoji2dex/classes.dex"
add "$HERE/out/riddex/classes.dex"
add "$HERE/out/dex/classes.dex"

ANDR_STEP_LIMIT="${ANDR_STEP_LIMIT:-30000000}" ANDR_EXTRA_DEX="$DEXS" \
  timeout "${RUN_TIMEOUT:-180}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk"
