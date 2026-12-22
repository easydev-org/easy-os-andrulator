#!/usr/bin/env bash
# Build the Phase 4 (@Composable) test APK: a real composable compiled with the
# Kotlin Compose compiler plugin, plus our android framework and resources.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
THIRD="${THIRD_PARTY:-/tmp/compose}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
COMPOSE_PLUGIN="${COMPOSE_PLUGIN:-$TOOLS/compose-plugin-cli.jar}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/root/work/android/sysroot/system/system/framework/framework-res.apk}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/c" "$OUT/cdex" "$OUT/r" "$OUT/rdex" "$OUT/gen"

KOTLINC="$KOTLINC" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase1/build_apk.sh" >/dev/null 2>&1 || true

"$KOTLINC" -no-reflect -Xplugin="$COMPOSE_PLUGIN" \
  -cp "$THIRD/runtime-android-1.7.5/classes.jar:$ROOT/tests/phase0/out/fw.jar" \
  "$HERE/C3.kt" -d "$OUT/c.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/c" && unzip -q -o ../c.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/cdex" $(find "$OUT/c" -name "*.class") >/dev/null 2>&1

"$AAPT2" compile "$ROOT/tests/phase1/res/values/strings.xml" -o "$OUT/compiled.flata" >/dev/null 2>&1
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$ROOT/tests/phase1/AndroidManifest.xml" \
  --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34 >/dev/null 2>&1

"$KOTLINC" -no-reflect \
  -cp "$ROOT/tests/phase0/out/fw.jar:$OUT/c.jar:$THIRD/runtime-android-1.7.5/classes.jar" \
  "$OUT/gen/app/hello/R.java" "$HERE/R3.kt" -d "$OUT/r.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/r" && unzip -q -o ../r.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/rdex" $(find "$OUT/r" -name "*.class") >/dev/null 2>&1
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/rdex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk" "$OUT/cdex/classes.dex"
