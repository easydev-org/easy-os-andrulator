#!/usr/bin/env bash
# A3-2 real multi-process gate: cross-app startService spawns a separate OS process
# (apkrun child with ANDR_RUN_SERVICE=<pkg/cls>) that hosts the target Service with its own
# PID/VM/data dir; the parent receives `spawned:pid=..:SVC_OK` and echoes the child's logs.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
( cd "$ROOT/tests/phase0" && bash build_dex.sh >/dev/null 2>&1 ) || true
( cd "$ROOT/tests/phase14_services" && bash build_apk.sh >/dev/null 2>&1 ) || true
ALPHA="$ROOT/tests/phase14_services/out/alpha/app-unsigned.apk"
BETA="$ROOT/tests/phase14_services/out/beta/app-unsigned.apk"
DATA="${TMPDIR:-/tmp}/a3_svcproc_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a3_svcproc.log"
PARENT_PID=$$
ANDR_SERVICE_PROC=1 ANDR_APP2="$BETA" ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=8 \
  ANDR_DATA_DIR="$DATA" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 150 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ALPHA" > "$LOG" 2>&1 || true
grep -a 'svcproc' "$LOG" | head -6 | cut -c1-160
CHILD_PID="$(grep -a '^\[svcproc\] pid=' "$LOG" | head -1 | sed 's/^\[svcproc\] pid=\([0-9]*\).*/\1/')"
echo "parent_pid=$PARENT_PID child_service_pid=${CHILD_PID:-none}"
ok=1
# 1. a separate OS process hosted app.beta.WorkerService and reported SVC_OK
grep -aq '^\[svcproc\] pid=[0-9]* pkg=app.beta cls=app.beta.WorkerService' "$LOG" || ok=0
grep -aq '\[svcproc:[0-9]*\] .*SVC_OK' "$LOG" || ok=0
# 2. the parent received the spawned status from the child process
grep -aq 'cross service result=spawned:pid=0:SVC_OK' "$LOG" || ok=0
# 3. child PID differs from the parent shell PID that launched apkrun (real process separation)
[ -n "${CHILD_PID:-}" ] && [ "$CHILD_PID" != "$PARENT_PID" ] || ok=0
# 4. same-process lifecycle in the parent still works
grep -aq 'PHASE14_SERVICES_PASS' "$LOG" || ok=0
if [ "$ok" -eq 1 ]; then echo "A3_MULTI_PROCESS_PASS"; else echo "A3_MULTI_PROCESS_FAIL"; tail -20 "$LOG"; exit 1; fi
