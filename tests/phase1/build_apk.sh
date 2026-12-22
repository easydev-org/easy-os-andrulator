#!/usr/bin/env bash
# Build the Phase 1 test APK: aapt2 link (manifest+resources) + kotlinc + d8.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/root/work/android/sysroot/system/system/framework/framework-res.apk}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex"

# boot framework DEX (reuse phase0 framework sources)
bash "$HERE/../phase0/build_dex.sh" >/dev/null

"$AAPT2" compile "$HERE/res/values/strings.xml" -o "$OUT/compiled.flata"
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$HERE/AndroidManifest.xml" \
    --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34

KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
STDLIB_JAR="${KOTLIN_STDLIB:-$(dirname "$(dirname "$KOTLINC")")/lib/kotlin-stdlib.jar}"
"$KOTLINC" $KFLAGS -cp "$HERE/../phase0/out/fw.jar:$STDLIB_JAR" "$OUT/gen/app/hello/R.java" "$HERE/app/MainActivity.kt" -d "$OUT/app.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB_JAR" --output "$OUT/dex" $(find "$OUT/cls" -name "*.class") >/dev/null 2>&1

# Combine resources+manifest APK with classes.dex (store, aligned enough for our reader).
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk"
