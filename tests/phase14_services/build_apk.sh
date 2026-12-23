#!/usr/bin/env bash
# Build the Phase 14 service/WindowManager APKs: app.alpha (launcher) and app.beta (second app).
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
rm -rf "$OUT"; mkdir -p "$OUT"

OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
KFLAGS="-no-reflect -Xno-param-assertions -Xno-call-assertions -Xno-receiver-assertions"

build_app() {
  local name="$1" pkg="$2" src="$3" label="$4"
  local o="$OUT/$name"
  mkdir -p "$o/gen" "$o/cls" "$o/dex"
  cat > "$o/AndroidManifest.xml" <<MEOF
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="$pkg" android:versionCode="1" android:versionName="1.0">
  <uses-permission android:name="android.permission.CAMERA"/>
  <application android:label="$label">
    <service android:name=".EchoService" android:exported="false"/>
    <service android:name=".WorkerService" android:exported="false"/>
    <activity android:name=".MainActivity" android:exported="true">
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
MEOF
  if ! "$KOTLINC" $KFLAGS -cp "$ROOT/tests/phase0/out/fw.jar" "$src" -d "$o/app.jar" 2>&1 | grep -v '^warning:'; then :; fi
  [ -f "$o/app.jar" ] || { echo "kotlinc failed for $name"; exit 1; }
  ( cd "$o/cls" && unzip -q -o ../app.jar )
  "$D8" --min-api 34 --lib "$STDLIB" --output "$o/dex" $(find "$o/cls" -name '*.class') >/dev/null 2>&1
  "$AAPT2" link -o "$o/res.apk" -I "$FRAMEWORK_RES" --manifest "$o/AndroidManifest.xml" \
    --min-sdk-version 34 >/dev/null 2>&1
  cp "$o/res.apk" "$o/app-unsigned.apk"
  ( cd "$o/dex" && zip -q -0 ../app-unsigned.apk classes.dex )
}
build_app alpha app.alpha "$HERE/P14Alpha.kt" "Alpha App"
build_app beta app.beta "$HERE/P14Beta.kt" "Beta App"
ls -l "$OUT/alpha/app-unsigned.apk" "$OUT/beta/app-unsigned.apk"
