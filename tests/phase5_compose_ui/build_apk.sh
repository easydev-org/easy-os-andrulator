#!/usr/bin/env bash
# Build the Phase 5 Compose UI-module sample APK (ui-unit + ui-geometry +
# the full Compose UI/foundation closure available in THIRD_PARTY).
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
rm -rf "$OUT"; mkdir -p "$OUT/bc" "$OUT/bdex" "$OUT/gen"

KOTLINC="$KOTLINC" OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase1/build_apk.sh" >/dev/null 2>&1 || true

CP="$ROOT/tests/phase0/out/fw.jar"
for a in ui-unit ui-geometry ui-graphics ui-text ui-util ui; do CP="$CP:$THIRD/${a}-android-1.7.5/classes.jar"; done
"$KOTLINC" -no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions -cp "$CP" "$HERE/B.kt" -d "$OUT/b.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/bc" && unzip -q -o ../b.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/bdex" $(find "$OUT/bc" -name "*.class") >/dev/null 2>&1

"$AAPT2" compile "$ROOT/tests/phase1/res/values/strings.xml" -o "$OUT/compiled.flata" >/dev/null 2>&1
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$ROOT/tests/phase1/AndroidManifest.xml" \
  --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34 >/dev/null 2>&1
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/bdex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk"
