#!/usr/bin/env bash
# A2 JNI gate: System.loadLibrary loads an APK lib/x86_64/*.so; static Java_* natives and
# RegisterNatives natives run; JNI callbacks into Java, exceptions, byte arrays, strings.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
bash "$HERE/build_apk.sh" >/dev/null
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }
DATA="${TMPDIR:-/tmp}/a2_jni_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a2_jni.log"
ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=25 ANDR_STEP_LIMIT=20000000 \
  ANDR_DATA_DIR="$DATA" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" > "$LOG" 2>&1 || true
grep -a 'jniprobe' "$LOG" | sed 's/^log jniprobe://'
ok=1
for want in 'loaded=true' 'nativeAdd=42' 'nativeGreet=hello world' 'registeredAdd=7' \
            'callbackImpl=55 cbValue=55' 'notified=from-c' 'throwFromNative=caught:boom' \
            'doubleBytes=\[2, 4, 6, 8\]' 'A2_JNI_PASS'; do
  grep -aq "$want" "$LOG" || { echo "MISSING: $want"; ok=0; }
done
if [ "$ok" -eq 1 ]; then echo "A2_JNI_PASS"; else echo "A2_JNI_FAIL"; exit 1; fi
