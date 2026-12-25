#!/usr/bin/env bash
# Regenerate the S1 Android ABI overlay DEX (tools/abi/gen_overlay.py).
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT"
python3 tools/abi/gen_overlay.py "$@"
