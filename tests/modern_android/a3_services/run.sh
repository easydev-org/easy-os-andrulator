#!/usr/bin/env bash
# A3-2 gate: multi-app / multi-process service semantics (Binder-equivalent surface).
#   * phase9_multi_app: two APKs, per-app registry, cross-app startActivity, per-app prefs/notifs
#   * phase14_services: cross-process startService scheduling (app.alpha -> app.beta WorkerService)
# In this single-VM design, IPC/Binder is modeled by the cross-app startActivity/startService and
# ContentProvider authority registry rather than kernel Binder; separate OS processes are follow-up.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ok=1
P9="$(timeout 300 bash "$ROOT/tests/phase9_multi_app/run_host.sh" 2>&1 | grep -a 'PHASE9_MULTI_APP_PASS' | tail -1 || true)"
P14="$(timeout 300 bash "$ROOT/tests/phase14_services/run_host.sh" 2>&1 | grep -a 'PHASE14_HOST_PASS' | tail -1 || true)"
echo "A3 multi-app: ${P9:-FAIL}"
echo "A3 services : ${P14:-FAIL}"
[ -n "$P9" ] || ok=0
[ -n "$P14" ] || ok=0
if [ "$ok" -eq 1 ]; then echo "A3_MULTI_APP_SERVICES_PASS"; else echo "A3_MULTI_APP_SERVICES_FAIL"; exit 1; fi
