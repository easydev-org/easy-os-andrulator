#!/usr/bin/env bash
# Android ABI symbol/conformance gate (Android analogue of darwulator's
# tests/abi/run.sh + tests/oracle/conformance.py).
#
#   bash tools/abi/check_symbols.sh              # static ABI surface gate (needs boot.dex)
#   bash tools/abi/check_symbols.sh --dump FILE   # + runtime gap gate against baseline
#   bash tools/abi/check_symbols.sh --corpus DIR  # + run every APK in DIR and gate runtime gaps
#   bash tools/abi/check_symbols.sh --stability APK... # repeated restart stability gate
#   bash tools/abi/check_symbols.sh --mock-login [PORT] # Nextcloud mock login E2E
#   bash tools/abi/check_symbols.sh --regen       # rewrite tests/abi/symbol_baseline.json.gz
#
# The 14-APK corpus directory defaults to /tmp/corpus10 and can be overridden
# with ANDR_CORPUS (e.g. ANDR_CORPUS=$HOME/corpus10).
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
CORPUS="${ANDR_CORPUS:-/tmp/corpus10}"
for a in "$@"; do
  case "$a" in
    --dump|--corpus) MODE=runtime ;;
  esac
done

python3 tools/abi/android_surface.py >/dev/null 2>&1 || true
python3 tools/abi/android_contract.py >/dev/null 2>&1 || true
if [ "${1:-}" = "--behavior" ]; then
  shift
  DIR="${1:-$CORPUS}"
  python3 tools/abi/behavior_report.py check "$DIR"
  exit $?
fi
if [ "${1:-}" = "--mock-login" ]; then
  shift
  ANDR_CORPUS="$CORPUS" bash tools/mock/run_mock_login.sh "${1:-18090}"
  exit $?
fi
if [ "${1:-}" = "--stability" ]; then
  shift
  if [ $# -eq 0 ]; then set -- "$CORPUS"/*.apk; fi
  python3 tools/abi/scenario_scan.py stability --repeat 2 "$@"
  exit $?
fi
if [ "${1:-}" = "--scenario" ]; then
  shift
  if [ $# -eq 0 ]; then set -- "$CORPUS"/*.apk; fi
  python3 tools/abi/scenario_scan.py check "$@"
  exit $?
fi
if [ "${1:-}" = "--all" ]; then
  shift
  bash tools/abi/check_symbols.sh
  python3 tools/abi/coverage_trend.py check
  bash tools/abi/check_symbols.sh --behavior "$CORPUS"
  if [ -f tests/abi/perf_baseline.json ]; then
    python3 tools/abi/perf_baseline.py check "$CORPUS"/*.apk
  fi
  bash tools/abi/check_symbols.sh --scenario "$CORPUS/com.fsck.k9.apk" "$CORPUS/com.ichi2.anki.apk" "$CORPUS/org.wikipedia.apk" "$CORPUS/org.schabi.newpipe.apk" "$CORPUS/com.kunzisoft.keepass.libre.apk" "$CORPUS/de.danoeh.antennapod.apk" "$CORPUS/me.zhanghai.android.files.apk" "$CORPUS/org.videolan.vlc.apk" "$CORPUS/com.termux.tasker.apk" "$CORPUS/io.github.domi04151309.home.apk" "$CORPUS/org.fdroid.fdroid.apk" "$CORPUS/org.fossify.clock.apk" "$CORPUS/org.fossify.notes.apk" "$CORPUS/org.fossify.calendar.apk" "$CORPUS/com.termux.api.apk"
  bash tools/abi/check_symbols.sh --mock-login 18095
  ANDR_CORPUS="$CORPUS" bash tools/mock/run_mock_login.sh 18096
  bash tests/modern_android/run_all.sh
  bash tools/abi/check_symbols.sh --stability "$CORPUS"/com.nextcloud.client.apk "$CORPUS"/de.danoeh.antennapod.apk "$CORPUS"/org.fossify.clock.apk "$CORPUS"/org.fossify.calendar.apk "$CORPUS"/org.fossify.notes.apk "$CORPUS"/com.termux.api.apk "$CORPUS"/com.fsck.k9.apk "$CORPUS"/org.schabi.newpipe.apk "$CORPUS"/com.termux.tasker.apk "$CORPUS"/io.github.domi04151309.home.apk "$CORPUS"/me.zhanghai.android.files.apk "$CORPUS"/org.videolan.vlc.apk "$CORPUS"/org.wikipedia.apk "$CORPUS"/org.fdroid.fdroid.apk "$CORPUS"/com.ichi2.anki.apk "$CORPUS"/com.kunzisoft.keepass.libre.apk "$CORPUS"/com.bnyro.clock.apk
  exit $?
fi
if [ "${1:-}" = "--regen" ]; then
  shift
  python3 tools/abi/gap_scan.py baseline "${@:-$CORPUS}"/*.apk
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
