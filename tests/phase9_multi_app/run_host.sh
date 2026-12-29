#!/usr/bin/env bash
# Phase 9 host test: two installed apps (app.alpha + app.beta), PackageManager
# registry, runtime permission request, persistent SharedPreferences across VM
# restarts, notification posting, cross-app startActivity scheduling.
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
# phase0..phase8 used tests/phase2/out/stdlib.dex extra; phase9 uses stdlib too
ANDR_APP2="$HERE/out/beta/app-unsigned.apk" ANDR_PASSES=2 ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex" \
  timeout "${RUN_TIMEOUT:-90}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/alpha/app-unsigned.apk" "$@"
