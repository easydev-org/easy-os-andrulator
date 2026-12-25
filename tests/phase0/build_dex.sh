#!/usr/bin/env bash
# Build the Phase 0 Kotlin framework + sample app into DEX files.
# Toolchain only (kotlinc + Android build-tools d8); no Java sources.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
KOTLINC="${KOTLINC:-$TOOLS/kotlinc20/bin/kotlinc}"
D8="${D8:-$TOOLS/build-tools/d8}"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${OUT:-$HERE/out}"
rm -rf "$OUT"; mkdir -p "$OUT/fwc" "$OUT/appc" "$OUT/boot" "$OUT/app"

KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"
STDLIB_JAR="${KOTLIN_STDLIB:-$(dirname "$(dirname "$KOTLINC")")/lib/kotlin-stdlib.jar}"

"$KOTLINC" $KFLAGS $(find "$HERE/framework" -name "*.kt" | sort) -d "$OUT/fw.jar" 2>&1 | grep -v "^warning:" || true
"$KOTLINC" $KFLAGS -cp "$OUT/fw.jar" "$HERE/app"/*.kt -d "$OUT/app.jar" 2>&1 | grep -v "^warning:" || true

( cd "$OUT/fwc" && unzip -q -o ../fw.jar )
( cd "$OUT/appc" && unzip -q -o ../app.jar )
"$D8" --min-api 34 --lib "$STDLIB_JAR" --output "$OUT/boot" $(find "$OUT/fwc" -name "*.class") >/dev/null 2>&1
"$D8" --min-api 34 --lib "$STDLIB_JAR" --output "$OUT/app" $(find "$OUT/appc" -name "*.class") >/dev/null 2>&1
cp "$OUT/boot/classes.dex" "$OUT/boot.dex"
cp "$OUT/app/classes.dex" "$OUT/app.dex"
# S1: generated Android ABI overlay DEX (tools/abi/gen_overlay.py) — the
# declared SDK surface missing from the hand-written framework DEX.
if [ "${ANDR_SKIP_OVERLAY:-0}" != "1" ] && [ -f "$ROOT/tools/abi/gen_overlay.py" ]; then
  ( cd "$ROOT" && python3 tools/abi/gen_overlay.py >/dev/null 2>&1 ) || true
fi
ls -l "$OUT/boot.dex" "$OUT/app.dex" "$OUT/overlay.dex" 2>/dev/null || ls -l "$OUT/boot.dex" "$OUT/app.dex"
