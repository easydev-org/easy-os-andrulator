#!/usr/bin/env bash
# Build the Phase 15 auto-stub sample APK.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/root/work/android/sysroot/system/system/framework/framework-res.apk}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex"

OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true

KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
# Compile-time-only AOSP stub declarations (not part of the runtime framework)
# so the app DEX references APIs the VM must auto-stub.
"$KOTLINC" $KFLAGS -cp "$ROOT/tests/phase0/out/fw.jar" "$HERE/sdkstubs.kt" -d "$OUT/sdkstubs.jar" 2>&1 | grep -v '^warning:' || true
if ! "$KOTLINC" $KFLAGS -cp "$ROOT/tests/phase0/out/fw.jar:$OUT/sdkstubs.jar" "$HERE/P15.kt" -d "$OUT/app.jar" 2>&1 | grep -v '^warning:'; then :; fi
[ -f "$OUT/app.jar" ] || { echo "kotlinc failed"; exit 1; }
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/dex" $(find "$OUT/cls" -name '*.class') >/dev/null 2>&1

"$AAPT2" compile "$ROOT/tests/phase1/res/values/strings.xml" -o "$OUT/compiled.flata" >/dev/null 2>&1
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$ROOT/tests/phase1/AndroidManifest.xml" \
  --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34 >/dev/null 2>&1
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk"
