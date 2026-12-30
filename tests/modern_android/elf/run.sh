#!/usr/bin/env bash
# A0 ELF64 loader gate: a real shared object (.so) is mmap'd into the process, its constructors
# and .init_array run, exports resolve, and a call into host-resolved libc (puts) works.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a0_elf"; mkdir -p "$OUT"
CC="${CC:-cc}"
"$CC" -O1 -shared -fPIC -o "$OUT/libhello.so" "$HERE/hello.c"
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
LOG="$OUT/run.log"
"$BIN" "$OUT/libhello.so" > "$LOG" 2>&1 || { echo "A0_ELF_FAIL (load failed)"; cat "$LOG"; exit 1; }
cat "$LOG"
ok=1
grep -q 'HELLO_SO_CTOR' "$LOG" || { echo "ctor missing"; ok=0; }
grep -q 'HELLO_SO_INIT2' "$LOG" || { echo "init_array missing"; ok=0; }
grep -q 'HELLO_SO_GREET' "$LOG" || { echo "host puts call missing"; ok=0; }
grep -q 'ANDRELF_CALL hello_add(20,22)=43' "$LOG" || { echo "hello_add result wrong (expect 20+22+1)"; ok=0; }
grep -q 'ANDRELF_CALL hello_greet=hello from android so' "$LOG" || { echo "hello_greet wrong"; ok=0; }
grep -q 'unresolved=\[\]' "$LOG" || { echo "unresolved symbols present"; ok=0; }
if [ "$ok" -eq 1 ]; then echo "A0_ELF_PASS"; else echo "A0_ELF_FAIL"; exit 1; fi

# Real-APK shared object smoke: if a corpus APK with x86_64 .so is available, extract a couple of
# real Android shared objects and load them (deps that are not Android system libs resolved from the
# same lib/x86_64 dir).
CORPUS="${ANDR_CORPUS:-/home/easy-os-andrulator/corpus10}"
APK="$CORPUS/com.nextcloud.client.apk"
if [ -f "$APK" ] && command -v unzip >/dev/null 2>&1; then
  RDIR="${TMPDIR:-/tmp}/a0_elf_real"; rm -rf "$RDIR"; mkdir -p "$RDIR"
  unzip -o -q "$APK" "lib/x86_64/libandroidx.graphics.path.so" "lib/x86_64/libpl_droidsonroids_gif.so" -d "$RDIR" 2>/dev/null || true
  rok=1
  for so in libandroidx.graphics.path.so libpl_droidsonroids_gif.so; do
    if [ -f "$RDIR/lib/x86_64/$so" ]; then
      "$BIN" "$RDIR/lib/x86_64/$so" > "$RDIR/$so.log" 2>&1 || rok=0
      grep -q 'ANDRELF_LOADED' "$RDIR/$so.log" || rok=0
    fi
  done
  if [ "$rok" -eq 1 ]; then echo "A0_REAL_SO_PASS"; else echo "A0_REAL_SO_FAIL"; exit 1; fi
fi
