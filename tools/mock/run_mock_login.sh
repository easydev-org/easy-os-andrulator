#!/usr/bin/env bash
# End-to-end Nextcloud mock-server login verification.
#
#   bash tools/mock/run_mock_login.sh [PORT]
#
# Starts tools/mock/mock_nextcloud.py on 127.0.0.1:PORT, runs com.nextcloud.client
# with taps (onboarding "Log in", then the server-URL login action) and a URL
# text injection, then checks that the app reaches FileDisplayActivity with the
# Nextcloud file-list UI rendered. Requires $ANDR_CORPUS/com.nextcloud.client.apk.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT"
CORPUS="${ANDR_CORPUS:-$HOME/corpus10}"
PORT="${1:-18090}"
WORK="${TMPDIR:-$HOME/tmp}/mock_login_$$"
mkdir -p "$WORK"
python3 "$HERE/mock_nextcloud.py" "$PORT" "$WORK/mock.log" >"$WORK/mock.out" 2>&1 &
MOCK_PID=$!
trap 'kill "$MOCK_PID" 2>/dev/null || true; rm -rf "$WORK"' EXIT
for _ in $(seq 1 50); do
  if curl -s -o /dev/null "http://127.0.0.1:$PORT/status.php"; then break; fi
  sleep 0.1
done
timeout 120 env \
  ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=170 ANDR_STEP_LIMIT=150000000 \
  ANDR_TAPS="8:37,545;16:235,570" \
  ANDR_TEXTS="12:2131362504:http://127.0.0.1:$PORT" \
  ANDR_DATA_DIR="$WORK/data" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  ./target/release/apkrun tests/phase0/out/boot.dex "$CORPUS/com.nextcloud.client.apk" >"$WORK/run.log" 2>&1 || true
RC=$(grep -ac "SNAP end frame=170 top=com.owncloud.android.ui.activity.FileDisplayActivity" "$WORK/run.log" || true)
HASH=$(grep -a "fb_hash=" "$WORK/run.log" | tail -1 | sed 's/.*fb_hash=//')
TEXTS=$(grep -a '^SNAP_TEXT' "$WORK/run.log" | sort -u | grep -cE 'All files|Favourites|Media|Albums|Search in Nextcloud' || true)
FILES=$(grep -a '^SNAP_TEXT' "$WORK/run.log" | sort -u | grep -cE 'welcome\.txt|photo\.png|Documents' || true)
REQS=$(grep -cE 'GET /ocs/v2.php/cloud/user|POST /login/v2|GET /ocs/v2.php/cloud/capabilities|/avatar/|recommendations' "$WORK/mock.log" || true)
PROPFINDS=$(grep -c 'PROPFIND /remote.php/dav/files/alice/' "$WORK/mock.log" || true)
echo "MOCK_LOGIN apps_last_frame_top=FileDisplayActivity(file_display_hits=$RC) fb_hash=$HASH ui_texts=$TEXTS file_texts=$FILES api_requests=$REQS propfinds=$PROPFINDS"
if [ "$RC" -ge 1 ] && [ "$TEXTS" -ge 3 ] && [ "$FILES" -ge 2 ] && [ "$REQS" -ge 3 ] && [ "$PROPFINDS" -ge 1 ]; then
  echo "MOCK_LOGIN_PASS"
else
  echo "MOCK_LOGIN_FAIL"; tail -20 "$WORK/run.log"; tail -20 "$WORK/mock.log"; exit 1
fi
