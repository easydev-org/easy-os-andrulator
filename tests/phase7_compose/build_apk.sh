#!/usr/bin/env bash
# Build the Phase 7 APK: real androidx.compose.ui ComposeView + AndroidComposeView
# with a @Composable graph compiled by the Compose compiler plugin.
#
# Requires THIRD_PARTY (default /tmp/compose) with the vendored Compose 1.7.5 /
# AndroidX DEX closures (see docs/FINDINGS.md "Phase 7").
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
THIRD="${THIRD_PARTY:-/tmp/compose}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/root/work/android/sysroot/system/system/framework/framework-res.apk}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex" "$OUT/ridc" "$OUT/riddex"

KOTLINC="$KOTLINC" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase1/build_apk.sh" >/dev/null 2>&1 || true

# --- R classes for vendored AndroidX (generated from DEX reference analysis;
# sources committed under tests/phase7_compose/rid).
"$KOTLINC" -no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions \
  $(find "$HERE/rid" -name '*.kt' | sort) -d "$OUT/rid.jar" 2>&1 | grep -v '^warning:' || true
( cd "$OUT/ridc" && unzip -q -o ../rid.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/riddex" $(find "$OUT/ridc" -name '*.class') >/dev/null 2>&1

# --- Compose compiler plugin classpath (JVM jars for kotlinc)
CP="$ROOT/tests/phase0/out/fw.jar:$OUT/rid.jar"
for a in runtime-android-1.7.5 ui-android-1.7.5 ui-unit-android-1.7.5 ui-geometry-android-1.7.5 \
         ui-graphics-android-1.7.5 ui-text-android-1.7.5 ui-util-android-1.7.5 \
         foundation-android-1.7.5; do CP="$CP:$THIRD/$a/classes.jar"; done
for x in foundation-layout-android-1.7.5 activity-1.9.3 activity-compose-1.9.3 \
         lifecycle-runtime-android-2.8.6 lifecycle-viewmodel-android-2.8.6 \
         core-1.13.1 savedstate-1.2.1; do
  [ -f "$THIRD/extra/$x/classes.jar" ] && CP="$CP:$THIRD/extra/$x/classes.jar"
done
[ -f "$THIRD/extra/lifecycle-common-jvm-2.8.6.jar" ] && CP="$CP:$THIRD/extra/lifecycle-common-jvm-2.8.6.jar"

KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
"$KOTLINC" $KFLAGS -Xplugin="$TOOLS/compose-plugin-cli.jar" -cp "$CP" "$HERE/P7.kt" -d "$OUT/app.jar" 2>&1 | grep -v '^warning:' || true
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/dex" $(find "$OUT/cls" -name '*.class') >/dev/null 2>&1

# --- manifest + resources (reuse phase1)
"$AAPT2" compile "$ROOT/tests/phase1/res/values/strings.xml" -o "$OUT/compiled.flata" >/dev/null 2>&1
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$ROOT/tests/phase1/AndroidManifest.xml" \
  --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34 >/dev/null 2>&1
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk"
