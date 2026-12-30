#!/usr/bin/env bash
# A12 APK signing gate: real v2-signed APK (apksigner with a debug key) parses as scheme=v2,
# signers=1, SHA-256 chunked digest matches (digest_ok=true); a 1-byte tampered copy fails
# digest_ok=false.  Exercises crates/apkrun/src/apksig.rs through apkrun's ANDR_APKSIG hook.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
OUT="${TMPDIR:-/tmp}/a12_signing"; rm -rf "$OUT"; mkdir -p "$OUT"
# Build a tiny unsigned APK from the JNI probe project (already has a build script).
( cd "$ROOT/tests/modern_android/jni" && bash build_apk.sh >/dev/null 2>&1 ) || true
UNSIGNED="$ROOT/tests/modern_android/jni/out/app-unsigned.apk"
[ -f "$UNSIGNED" ] || { echo "A12_SIGNING_FAIL (no unsigned apk)"; exit 1; }
# Debug keystore (generated once, not committed).
KS="$OUT/debug.keystore"
keytool -genkeypair -keystore "$KS" -alias test -keyalg RSA -keysize 2048 -validity 3650 \
  -storepass android -keypass android -dname "CN=Test" >/dev/null 2>&1
APKSIGNER="${APKSIGNER:-$ANDROID_TOOLS/build-tools/apksigner}"
"$APKSIGNER" sign --ks "$KS" --ks-pass pass:android --key-pass pass:android \
  --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled false \
  --min-sdk-version 24 --out "$OUT/signed_v2.apk" "$UNSIGNED" >/dev/null 2>&1
"$APKSIGNER" sign --ks "$KS" --ks-pass pass:android --key-pass pass:android \
  --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled true \
  --min-sdk-version 28 --out "$OUT/signed_v3.apk" "$UNSIGNED" >/dev/null 2>&1 || true
python3 - "$OUT/signed_v2.apk" "$OUT/tampered.apk" <<'PY'
import sys
d=bytearray(open(sys.argv[1],'rb').read())
i=d.find(b'PK\x03\x04'); nl=int.from_bytes(d[i+26:i+28],'little'); el=int.from_bytes(d[i+28:i+30],'little')
d[i+30+nl+el+5] ^= 0xff
open(sys.argv[2],'wb').write(d)
PY
APKRUN="$ROOT/target/release/apkrun"
run() { ANDR_APKSIG=1 timeout 60 "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$1" 2>&1 | grep -a '^APKSIG' | head -1; }
R2="$(run "$OUT/signed_v2.apk")"; echo "v2: $R2"
RT="$(run "$OUT/tampered.apk")"; echo "tampered: $RT"
ok=1
echo "$R2" | grep -q 'APKSIG scheme=v2 signers=1 digest_ok=true certs=1' || ok=0
echo "$RT" | grep -q 'digest_ok=false' || ok=0
if [ -f "$OUT/signed_v3.apk" ]; then R3="$(run "$OUT/signed_v3.apk")"; echo "v3: $R3"; fi
if [ "$ok" -eq 1 ]; then echo "A12_SIGNING_PASS"; else echo "A12_SIGNING_FAIL"; exit 1; fi
