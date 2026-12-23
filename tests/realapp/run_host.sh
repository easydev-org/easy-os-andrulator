#!/usr/bin/env bash
# Phase 15: run an arbitrary real Android APK on the host VM with the
# auto-stub fallback for missing Android/AndroidX APIs and print the
# missing-API report.
#
# usage: tests/realapp/run_host.sh <app.apk> [extra args...]
#   env: ANDR_EXTRA_DEX   colon-separated extra DEX files (e.g. kotlin-stdlib)
#        ANDR_STEP_LIMIT  interpreter step limit (default 20000000)
#        RUN_TIMEOUT      wall-clock timeout in seconds (default 120)
set -eu
export PATH="$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
APK="${1:?usage: run_host.sh <app.apk>}"
shift || true
[ -f "$APK" ] || { echo "APK not found: $APK"; exit 2; }

bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
( cd "$ROOT" && cargo build --release --offline 2>&1 | grep -E '^error' -A6 | head -20 || true )
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }

EXTRA="${ANDR_EXTRA_DEX:-$ROOT/tests/phase2/out/stdlib.dex}"
ANDR_STEP_LIMIT="${ANDR_STEP_LIMIT:-20000000}" ANDR_EXTRA_DEX="$EXTRA" \
  timeout "${RUN_TIMEOUT:-120}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$APK" "$@"
