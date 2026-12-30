#!/usr/bin/env bash
# Build the A2 JNI probe APK: Kotlin MainActivity + C libjniprobe.so packed as lib/x86_64/.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
AAPT2="${AAPT2:-$TOOLS/build-tools/aapt2}"
STDLIB="${KOTLIN_STDLIB:-$TOOLS/kotlinc20/lib/kotlin-stdlib.jar}"
FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
OUT="$HERE/out"
rm -rf "$OUT"; mkdir -p "$OUT/gen" "$OUT/cls" "$OUT/dex" "$OUT/flat" "$OUT/lib/x86_64"
if [ ! -f "$ROOT/tests/phase0/out/boot.dex" ] || [ ! -f "$ROOT/tests/phase0/out/overlay.dex" ]; then OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true; fi
"$AAPT2" compile "$ROOT/tests/phase1/res/values/strings.xml" -o "$OUT/compiled.flata" >/dev/null 2>&1
"$AAPT2" link -o "$OUT/res.apk" -I "$FRAMEWORK_RES" --manifest "$HERE/AndroidManifest.xml" \
    --java "$OUT/gen" "$OUT/compiled.flata" --min-sdk-version 34 >/dev/null 2>&1
KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
if ! "$KOTLINC" $KFLAGS -cp "$ROOT/tests/phase0/out/fw.jar:$STDLIB" "$OUT/gen/app/hello/R.java" "$HERE/P_jni.kt" -d "$OUT/app.jar" 2>&1 | grep -v '^warning:'; then :; fi
[ -f "$OUT/app.jar" ] || { echo "kotlinc failed"; exit 1; }
( cd "$OUT/cls" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB" --output "$OUT/dex" $(find "$OUT/cls" -name '*.class') >/dev/null 2>&1
cc -O1 -shared -fPIC -o "$OUT/lib/x86_64/libjniprobe.so" "$HERE/jniprobe.c"
cp "$OUT/res.apk" "$OUT/app-unsigned.apk"
( cd "$OUT/dex" && zip -q -0 "$OUT/app-unsigned.apk" classes.dex )
( cd "$OUT" && zip -q -0 "$OUT/app-unsigned.apk" lib/x86_64/libjniprobe.so )
ls -l "$OUT/app-unsigned.apk"
