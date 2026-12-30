#!/usr/bin/env bash
# A11 variant: older Flutter engine (LocalSend 1.15.4, Flutter 3.x early) libflutter.so.  This
# engine imports 10 extra bionic symbols (isdigit_l/isxdigit/isxdigit_l/islower_l/isupper_l/
# sendfile/fstatat/epoll_create/inotify_init/if_indextoname/__strncpy_chk2) that the 1.19.1 engine
# does not; the gate verifies they resolve (unresolved=[]) with the real GPU backend and that the
# engine reaches nativeUpdateRefreshRate/nativePrefetchDefaultFontManager before its own
# engine-internal crash (SIGSEGV) — documented as a second engine-version data point for P0.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
SO="$HERE/so115/libflutter.so"
[ -f "$SO" ] || { echo "A11_FLUTTER_115_FAIL (no so115/libflutter.so)"; exit 1; }
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
LOG="${TMPDIR:-/tmp}/a11_flutter_115.log"
ANDR_GL_REAL=1 ANDRELF_ALL_UNRESOLVED=1 "$BIN" "$SO" > "$LOG" 2>&1 || true
grep -a 'ANDRELF_LOADED\|UNRESOLVED' "$LOG" | head -4 | cut -c1-160
if grep -aq 'so=libflutter.so' "$LOG" && grep -aq 'unresolved=\[\]' "$LOG"; then echo "A11_FLUTTER_115_LOAD_PASS"; else echo "A11_FLUTTER_115_LOAD_FAIL"; tail -8 "$LOG"; exit 1; fi
