#!/usr/bin/env bash
# Phase 14 host test: Service lifecycle/binding + cross-app service scheduling
# and the shared WindowManager (multi-app harness with P14Alpha/P14Beta).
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

ANDR_APP2="$HERE/out/beta/app-unsigned.apk" ANDR_PASSES=1 ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex" \
  timeout "${RUN_TIMEOUT:-90}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/alpha/app-unsigned.apk" "$@" \
  | tee ${TMPDIR:-/tmp}/p14_host.log
grep -q "PHASE14_HOST_PASS" ${TMPDIR:-/tmp}/p14_host.log && echo "PHASE14_HOST_PASS" || { echo "PHASE14_HOST_FAIL"; exit 1; }
