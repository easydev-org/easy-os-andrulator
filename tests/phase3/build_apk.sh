#!/usr/bin/env bash
# Build the Phase 3 (Compose runtime) test APK.
# Vendors kotlin-stdlib, compose runtime/collection/coroutines DEX unmodified
# as third_party; the sample app uses Compose state APIs (mutableStateOf,
# mutableStateListOf, SnapshotStateList) without the Compose compiler plugin.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/root/work/android/sysroot/system/system/framework/framework-res.apk}"
THIRD_PARTY="${THIRD_PARTY:-/tmp/compose}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex"

KOTLINC="$KOTLINC" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null
# Phase 3 needs the framework compiled with stdlib (JvmStatic etc.)
"$KOTLINC" -no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions \
    "$ROOT/tests/phase0/framework"/*.kt -d "$OUT/fw.jar" 2>&1 | grep -v "^warning:" || true

"$AAPT2" compile "$HERE/res/values/strings.xml" -o "$OUT/compiled.flata"
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$HERE/AndroidManifest.xml" \
    --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34

KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
"$KOTLINC" $KFLAGS -cp "$OUT/fw.jar:$STDLIB:$THIRD_PARTY/runtime-android-1.7.5/classes.jar" \
    "$OUT/gen/app/hello/R.java" "$HERE/app/MainActivity.kt" -d "$OUT/app.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/dex" $(find "$OUT/cls" -name "*.class") >/dev/null 2>&1

cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
# reusable framework DEX for the easyos server (compiled with stdlib)
rm -rf "$OUT/fwc" "$OUT/boot"; mkdir -p "$OUT/fwc" "$OUT/boot"
( cd "$OUT/fwc" && unzip -q -o ../fw.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/boot" $(find "$OUT/fwc" -name "*.class") >/dev/null 2>&1
cp "$OUT/boot/classes.dex" "$OUT/boot.dex"
ls -l "$OUT/app-unsigned.apk" "$OUT/boot.dex"
