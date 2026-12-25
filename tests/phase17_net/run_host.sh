#!/usr/bin/env bash
# Phase 17 host test: java.net.Socket host-backed TCP against a local HTTP server.
set -eu
export PATH="$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
bash "$HERE/build_apk.sh" >/dev/null
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }
# Local test HTTP server on an ephemeral port.
PORT=18017
python3 - "$PORT" >/tmp/p17_server.log 2>&1 <<'PY' &
import sys, http.server, socketserver
port = int(sys.argv[1])
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"PHASE17_SERVER_OK\n"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *a): pass
socketserver.TCPServer.allow_reuse_address = True
with socketserver.TCPServer(("127.0.0.1", port), H) as srv:
    srv.handle_request()
PY
SRV=$!
sleep 1
ANDR_NET_HOST=127.0.0.1 ANDR_NET_PORT=$PORT ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex" \
  timeout "${RUN_TIMEOUT:-60}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" \
  | tee /tmp/p17_host.log
wait $SRV 2>/dev/null || true
grep -q "PHASE17_NET_PASS" /tmp/p17_host.log && echo "PHASE17_HOST_PASS" || { echo "PHASE17_HOST_FAIL"; exit 1; }
