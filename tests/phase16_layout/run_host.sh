#!/usr/bin/env bash
# Phase 16 host test: resources.arsc themes/attributes + binary AXML layout
# inflation with real widgets.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"

bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$HERE/build_apk.sh" >/dev/null
( cd "$ROOT" && cargo build --release --offline 2>&1 | grep -E '^error' -A6 | head -20 || true )
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }

ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex" \
  timeout "${RUN_TIMEOUT:-90}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" \
  | tee ${TMPDIR:-/tmp}/p16_host.log
grep -q "PHASE16_LAYOUT_PASS" ${TMPDIR:-/tmp}/p16_host.log && grep -q "PHASE16_HOST_PASS" ${TMPDIR:-/tmp}/p16_host.log \
  && echo "PHASE16_HOST_PASS" || { echo "PHASE16_HOST_FAIL"; exit 1; }
