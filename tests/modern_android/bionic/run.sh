#!/usr/bin/env bash
# A1 bionic ABI gate: a .so importing malloc/str*/snprintf/__android_log_print/
# __system_property_get/pthread_* (real threads) loads with zero unresolved symbols and runs.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a1_bionic"; mkdir -p "$OUT"
CC="${CC:-cc}"
"$CC" -O1 -shared -fPIC -pthread -o "$OUT/libbionic_probe.so" "$HERE/bionic_probe.c"
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
LOG="$OUT/run.log"
"$BIN" "$OUT/libbionic_probe.so" > "$LOG" 2>&1 || { echo "A1_BIONIC_FAIL (load failed)"; cat "$LOG"; exit 1; }
cat "$LOG"
ok=1
grep -q 'unresolved=\[\]' "$LOG" || { echo "unresolved symbols"; ok=0; }
grep -q 'BIONIC_PROBE=0' "$LOG" || { echo "bionic probe returned failure"; ok=0; }
grep -q 'log_print_ok' "$LOG" || { echo "__android_log_print did not log"; ok=0; }
if [ "$ok" -eq 1 ]; then echo "A1_BIONIC_PASS"; else echo "A1_BIONIC_FAIL"; exit 1; fi
