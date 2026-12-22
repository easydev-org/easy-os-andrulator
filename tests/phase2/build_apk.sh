#!/usr/bin/env bash
# Build the Phase 2 (kotlin-stdlib) test APK.  Vendors kotlin-stdlib.jar's DEX
# as third_party and compiles the sample app against it with kotlinc + d8.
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
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex" "$OUT/std"

OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null

# 1. kotlin-stdlib DEX (vendored third_party, unmodified)
if [ ! -f "$OUT/stdlib.dex" ]; then
  "$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/std" "$STDLIB" >/dev/null 2>&1
  cp "$OUT/std/classes.dex" "$OUT/stdlib.dex"
fi

# 2. resources + manifest
"$AAPT2" compile "$HERE/res/values/strings.xml" -o "$OUT/compiled.flata"
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$HERE/AndroidManifest.xml" \
    --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34

# 3. Kotlin app (uses stdlib + our android framework)
KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
"$KOTLINC" $KFLAGS -cp "$ROOT/tests/phase0/out/fw.jar:$STDLIB" "$OUT/gen/app/hello/R.java" "$HERE/app/MainActivity.kt" -d "$OUT/app.jar" 2>&1 | grep -v "^warning:" || true
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/dex" $(find "$OUT/cls" -name "*.class") >/dev/null 2>&1

cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
ls -l "$OUT/app-unsigned.apk" "$OUT/stdlib.dex"
