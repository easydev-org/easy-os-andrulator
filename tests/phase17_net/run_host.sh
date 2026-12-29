#!/usr/bin/env bash
# Phase 17 host test: java.net.Socket + javax.net.ssl.SSLSocket against local servers.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"
bash "$HERE/build_apk.sh" >/dev/null
APKRUN="$ROOT/target/release/apkrun"
[ -x "$APKRUN" ] || { echo "apkrun build failed"; exit 1; }
PORT=18017
TLSPORT=18018
CERTDIR=${TMPDIR:-/tmp}/p17_cert
mkdir -p "$CERTDIR"
if [ ! -f "$CERTDIR/cert.pem" ]; then
  openssl req -x509 -newkey rsa:2048 -nodes -keyout "$CERTDIR/key.pem" -out "$CERTDIR/cert.pem" \
    -days 2 -subj "/CN=localhost" >/dev/null 2>&1
fi
python3 - "$PORT" "$TLSPORT" "$CERTDIR" >${TMPDIR:-/tmp}/p17_server.log 2>&1 <<'PY' &
import sys, http.server, socketserver, ssl, threading
port, tlsport, certdir = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"PHASE17_SERVER_OK\n"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *a): pass
def serve(p, tls):
    socketserver.TCPServer.allow_reuse_address = True
    with socketserver.TCPServer(("127.0.0.1", p), H) as srv:
        if tls:
            ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            ctx.load_cert_chain(certdir + "/cert.pem", certdir + "/key.pem")
            srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
        srv.handle_request()
threads = [threading.Thread(target=serve, args=(port, False)), threading.Thread(target=serve, args=(tlsport, True))]
for t in threads: t.start()
for t in threads: t.join()
PY
SRV=$!
sleep 1
ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex" \
  timeout "${RUN_TIMEOUT:-60}" "$APKRUN" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" \
  | tee ${TMPDIR:-/tmp}/p17_host.log
wait $SRV 2>/dev/null || true
grep -q "PHASE17_NET_PASS" ${TMPDIR:-/tmp}/p17_host.log && echo "PHASE17_HOST_PASS" || { echo "PHASE17_HOST_FAIL"; exit 1; }
