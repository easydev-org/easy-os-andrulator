#!/usr/bin/env bash
# Android ABI symbol/conformance gate (Android analogue of darwulator's
# tests/abi/run.sh + tests/oracle/conformance.py).
#
#   bash tools/abi/check_symbols.sh              # static ABI surface gate (needs boot.dex)
#   bash tools/abi/check_symbols.sh --dump FILE   # + runtime gap gate against baseline
#   bash tools/abi/check_symbols.sh --corpus DIR  # + run every APK in DIR and gate runtime gaps
#   bash tools/abi/check_symbols.sh --regen       # rewrite tests/abi/symbol_baseline.json.gz
#
# Files:
#   tools/abi/android_contract.py -> tests/abi/android_contract.json.gz
#   tools/abi/gap_scan.py         -> tests/abi/symbol_baseline.json.gz
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT"

MODE=static
ARGS=()
for a in "$@"; do
  case "$a" in
    --dump|--corpus) MODE=runtime ;;
  esac
done

python3 tools/abi/android_surface.py >/dev/null 2>&1 || true
python3 tools/abi/android_contract.py >/dev/null 2>&1 || true
if [ "${1:-}" = "--behavior" ]; then
  shift
  DIR="${1:-/tmp/corpus10}"
  python3 tools/abi/behavior_report.py check "$DIR"
  exit $?
fi
if [ "${1:-}" = "--scenario" ]; then
  shift
  if [ $# -eq 0 ]; then set -- /tmp/corpus10/*.apk; fi
  python3 tools/abi/scenario_scan.py check "$@"
  exit $?
fi
if [ "${1:-}" = "--all" ]; then
  shift
  bash tools/abi/check_symbols.sh
  bash tools/abi/check_symbols.sh --behavior /tmp/corpus10
  python3 tools/abi/perf_baseline.py check /tmp/corpus10/com.fsck.k9.apk /tmp/corpus10/com.ichi2.anki.apk /tmp/corpus10/org.wikipedia.apk /tmp/corpus10/org.schabi.newpipe.apk /tmp/corpus2/com.keylesspalace.tusky.apk /tmp/corpus10/com.kunzisoft.keepass.libre.apk /tmp/corpus10/de.danoeh.antennapod.apk /tmp/corpus10/me.zhanghai.android.files.apk /tmp/corpus10/org.videolan.vlc.apk
  bash tools/abi/check_symbols.sh --scenario /tmp/corpus10/com.fsck.k9.apk /tmp/corpus10/com.ichi2.anki.apk /tmp/corpus10/org.wikipedia.apk /tmp/corpus10/org.schabi.newpipe.apk /tmp/corpus2/com.keylesspalace.tusky.apk /tmp/corpus10/com.kunzisoft.keepass.libre.apk /tmp/corpus10/de.danoeh.antennapod.apk /tmp/corpus10/me.zhanghai.android.files.apk /tmp/corpus10/org.videolan.vlc.apk /tmp/corpus10/com.termux.tasker.apk /tmp/corpus10/io.github.domi04151309.home.apk
  exit $?
fi
if [ "${1:-}" = "--regen" ]; then
  shift
  python3 tools/abi/gap_scan.py baseline "${@:-/tmp/realapps}"/*.apk
  python3 tools/abi/gap_scan.py surface --write-baseline
  exit $?
fi

# 1) full SDK surface gate (android.jar contract vs boot+overlay; monotonic drift)
python3 tools/abi/gap_scan.py surface --baseline tests/abi/symbol_baseline.json.gz
# 1b) ABI client gate (SDK-compiled clients run on our VM; expected output)
if [ -x tools/abi/run_clients.sh ] && [ -x target/release/hosttest ] && [ -f tests/phase0/out/overlay.dex ]; then
  bash tools/abi/run_clients.sh
fi
# 2) APK corpus static/runtime gap gate (when dumps/corpus are supplied)
if [ "$MODE" = runtime ]; then
  python3 tools/abi/gap_scan.py check --baseline tests/abi/symbol_baseline.json.gz "$@"
else
  echo "SYMBOL_CHECK_SKIP (no --dump and no --corpus; surface gate passed)"
fi
