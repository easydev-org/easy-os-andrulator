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

python3 tools/abi/android_contract.py >/dev/null 2>&1 || true
if [ "${1:-}" = "--regen" ]; then
  shift
  python3 tools/abi/gap_scan.py baseline "${@:-/tmp/realapps}"/*.apk
  exit $?
fi

python3 tools/abi/gap_scan.py check --baseline tests/abi/symbol_baseline.json.gz "$@"
