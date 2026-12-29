#!/usr/bin/env bash
# ABI client gate (Android analogue of darwulator's tests/abi/apple_clients +
# apple_symbol_gate.py): compile small SDK clients against the real
# android.jar, dex them with d8, run them on our VM (hosttest --static) and
# compare the printed lines with tests/abi/clients/expected/<name>.txt.
#
#   bash tools/abi/run_clients.sh [name ...]
#
# A client is tests/abi/clients/<name>.kt with a top-level `fun main()`.
# Expected output is tests/abi/clients/expected/<name>.txt (stdout lines,
# "log stdout:" prefix stripped). Missing expected file => the client is run
# for crash/exception gating only (ABI_CLIENT_PASS required).
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT"

TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
ANDROID_JAR="${ANDROID_JAR:-/root/sandbox-ws/android-sdk/platforms/android-35/android.jar}"
JAVA_HOME="${ANDROID_JAVA_HOME:-/usr/lib/jvm/java-17-openjdk-amd64}"
HOSTTEST="$ROOT/target/release/hosttest"
BOOT="$ROOT/tests/phase0/out/boot.dex"
OVERLAY="$ROOT/tests/phase0/out/overlay.dex"
STDLIB="$ROOT/tests/phase2/out/stdlib.dex"

if [ ! -f "$ANDROID_JAR" ]; then
  echo "ABI_CLIENTS_SKIP (android.jar not found: $ANDROID_JAR)"
  exit 0
fi
if [ ! -x "$HOSTTEST" ] || [ ! -f "$BOOT" ] || [ ! -f "$OVERLAY" ]; then
  echo "ABI_CLIENTS_SKIP (hosttest/boot.dex/overlay.dex missing; build first)"
  exit 0
fi

CLIENT_DIR="$ROOT/tests/abi/clients"
EXPECT_DIR="$CLIENT_DIR/expected"
WORK="${ANDR_ABI_CLIENT_WORK:-${TMPDIR:-/tmp}/abi_clients}"

names=()
if [ "$#" -gt 0 ]; then names=("$@"); else
  for f in "$CLIENT_DIR"/*.kt; do
    [ -f "$f" ] && names+=("$(basename "$f" .kt)")
  done
fi

pass=0; fail=0
for name in "${names[@]}"; do
  src="$CLIENT_DIR/$name.kt"
  if [ ! -f "$src" ]; then echo "ABI_CLIENT_MISSING $name"; fail=$((fail+1)); continue; fi
  out="$WORK/$name"
  rm -rf "$out"; mkdir -p "$out/cls" "$out/dex"
  if ! JAVA_HOME="$JAVA_HOME" PATH="$JAVA_HOME/bin:$PATH" "$KOTLINC" -no-reflect \
      -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions \
      "$src" -cp "$ANDROID_JAR" -d "$out/app.jar" >"$out/kt.log" 2>&1; then
    echo "ABI_CLIENT_COMPILE_FAIL $name (see $out/kt.log)"; fail=$((fail+1)); continue
  fi
  ( cd "$out/cls" && unzip -q ../app.jar )
  if ! "$D8" --min-api 34 --lib "$ANDROID_JAR" --output "$out/dex" \
      $(find "$out/cls" -name '*.class') >"$out/d8.log" 2>&1; then
    echo "ABI_CLIENT_DEX_FAIL $name (see $out/d8.log)"; fail=$((fail+1)); continue
  fi
  # Kotlin top-level main file -> <CapitalizedName>Kt
  cls="$(printf '%s' "${name:0:1}" | tr '[:lower:]' '[:upper:]')${name:1}Kt"
  if ! timeout 120 "$HOSTTEST" --static "$cls" "$out/dex/classes.dex" "$BOOT" "$OVERLAY" "$STDLIB" \
      >"$out/run.out" 2>"$out/run.err"; then
    echo "ABI_CLIENT_RUN_FAIL $name: $(tail -1 "$out/run.err" | cut -c1-160)"; fail=$((fail+1)); continue
  fi
  if ! grep -q "ABI_CLIENT_PASS $cls" "$out/run.out"; then
    echo "ABI_CLIENT_NO_PASS $name"; fail=$((fail+1)); continue
  fi
  grep '^log stdout:' "$out/run.out" | sed 's/^log stdout://' >"$out/stdout.txt" || true
  exp="$EXPECT_DIR/$name.txt"
  if [ -f "$exp" ]; then
    if ! diff -u "$exp" "$out/stdout.txt" >"$out/diff.txt"; then
      echo "ABI_CLIENT_OUTPUT_MISMATCH $name:"
      sed -n '1,20p' "$out/diff.txt"
      fail=$((fail+1)); continue
    fi
  fi
  echo "ABI_CLIENT_PASS $name"
  pass=$((pass+1))
done

if [ "$fail" -ne 0 ]; then
  echo "ABI_CLIENTS_GATE_FAIL pass=$pass fail=$fail"
  exit 1
fi
echo "ABI_CLIENTS_GATE_PASS ($pass clients)"
