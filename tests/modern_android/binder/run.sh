#!/usr/bin/env bash
# A3-2 Binder/Parcel marshalling gate:
#  - local Binder.transact with a marshalled Parcel round-trip (writeInt/writeString -> onTransact
#    writes reply -> readInt/readString);
#  - remote transaction through BinderProxy: the client marshals a Parcel, the host bridge spawns a
#    separate apkrun OS process (ANDR_RUN_BINDER=app.binderprobe/.RemoteCalc) that unmarshalls the
#    request, runs Binder.onTransact() in its own VM/PID and returns marshalled reply bytes.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
bash "$HERE/build_apk.sh" >/dev/null
DATA="${TMPDIR:-/tmp}/a3_binder_data"; rm -rf "$DATA"; mkdir -p "$DATA"
LOG="${TMPDIR:-/tmp}/a3_binder.log"
ANDR_BINDER_PROC=1 ANDR_APK_app_binderprobe="$HERE/out/app-unsigned.apk" ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=8 \
  ANDR_DATA_DIR="$DATA" ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" > "$LOG" 2>&1 || true
grep -a 'binder:' "$LOG" | sed 's/^log binder://' | cut -c1-200
grep -a '^\[binderproc\]' "$LOG" | head -2 | cut -c1-160
ok=1
grep -aq 'local ok=true id=42 msg=calc:local:42' "$LOG" || ok=0
grep -aq 'remote ok=true id=579 msg=calc:remote:579' "$LOG" || ok=0
grep -aq 'A3_BINDER_PASS' "$LOG" || ok=0
# refcount + death notification semantics
grep -aq 'refcount acq=2 zero1=false zero2=true left=0 linked=1 died=1 aliveBefore=true aliveAfter=false unlinked=true badProxyDead=1 badOk=false ok=true' "$LOG" || ok=0
# weak references: weak refs keep the node schedulable; last weak ref with no strong ref dies
grep -aq 'weak w2=2 w1=false w2zero=true weakDied=1 alive=false ok=true' "$LOG" || ok=0
# concurrent transactions: 4 parallel child processes, replies in order
grep -aq 'batch ids=\[3, 30, 300, 3000\] msgs=\[calc:a:3, calc:b:30, calc:c:300, calc:d:3000\] ok=true' "$LOG" || ok=0
# thread-level concurrency: 6 client threads + local serialization counters
grep -aq 'threads ids=\[2, 4, 6, 8, 10, 12\] maxInFlight=1 total=5 inFlight=0 localReplies=4 ' "$LOG" || ok=0
grep -aq 'tOk=true serialOk=true' "$LOG" || ok=0
# P4 semantics: oneway, reentrant depth, remote death notification
grep -aq 'p4 oneway=1 nestedDepth=2 nestedOk=true remoteDied=1 deadOk=true ok=true' "$LOG" || ok=0
grep -aqE '^\[binderproc\] pid=[0-9]+ svc=app.binderprobe.RemoteCalc code=7 ok=true' "$LOG" || ok=0
if [ "$ok" -eq 1 ]; then echo "A3_BINDER_PASS"; else echo "A3_BINDER_FAIL"; tail -20 "$LOG"; exit 1; fi
