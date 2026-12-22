#!/usr/bin/env bash
# Compile a `@Composable` sample with the Kotlin Compose compiler plugin and
# run it on the host VM harness (Composition + Recomposer + real Compose
# runtime DEX).  Proves the composable compiler-plugin bytecode path executes
# on andrulator (the composition body runs; snapshot validation still fails).
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
THIRD="${THIRD_PARTY:-/tmp/compose}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
COMPOSE_PLUGIN="${COMPOSE_PLUGIN:-$TOOLS/compose-plugin-cli.jar}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/c" "$OUT/cdex" "$OUT/r" "$OUT/rdex"

# build framework DEX + phase1 APK baseline
KOTLINC="$KOTLINC" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase1/build_apk.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase2/build_apk.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase3/build_apk.sh" >/dev/null 2>&1 || true

# composable sample
"$KOTLINC" -no-reflect -Xplugin="$COMPOSE_PLUGIN" \
  -cp "$THIRD/runtime-android-1.7.5/classes.jar:$ROOT/tests/phase0/out/fw.jar" \
  "$HERE/C3.kt" -d "$OUT/c.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/c" && unzip -q -o ../c.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/cdex" $(find "$OUT/c" -name "*.class") >/dev/null 2>&1

"$KOTLINC" -no-reflect \
  -cp "$ROOT/tests/phase0/out/fw.jar:$OUT/c.jar:$THIRD/runtime-android-1.7.5/classes.jar" \
  "$HERE/R3.kt" -d "$OUT/r.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/r" && unzip -q -o ../r.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/rdex" $(find "$OUT/r" -name "*.class") >/dev/null 2>&1
cp "$ROOT/tests/phase1/out/app-unsigned.apk" "$OUT/app.apk"
( cd "$OUT/rdex" && zip -q -0 "$OUT/app.apk" classes.dex )

ANDR_STEP_LIMIT="${ANDR_STEP_LIMIT:-50000000}" \
ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$THIRD/rt/classes.dex:$THIRD/col/colledex/classes.dex:$THIRD/co/dex/classes.dex:$OUT/cdex/classes.dex" \
  "$ROOT/target/release/apkrun" "$ROOT/tests/phase3/out/boot.dex" "$OUT/app.apk" 2>&1 | tail -8
