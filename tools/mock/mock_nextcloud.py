#!/usr/bin/env python3
"""Mock Nextcloud server for login-flow verification (status.php + login flow v2
+ dav/ocs). Logs every request."""
import http.server, json, socketserver, sys, time, urllib.parse, os

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 18080
LOG = sys.argv[2] if len(sys.argv) > 2 else '/home/easy-os-andrulator/tmp/mock_nc.log'
BASE = f"http://127.0.0.1:{PORT}"
state = {'poll': 0}

def log(msg):
    line = f"{time.strftime('%H:%M:%S')} {msg}"
    print(line, flush=True)
    with open(LOG, 'a') as f:
        f.write(line + '\n')

class H(http.server.BaseHTTPRequestHandler):
    # HTTP/1.1 keep-alive: OkHttp pools connections; an HTTP/1.0 server closes
    # them after every response and the client's next reuse fails with EOF.
    protocol_version = "HTTP/1.1"
    def log_message(self, fmt, *a):
        pass
    def _send(self, code, body='', ctype='application/json'):
        data = body.encode() if isinstance(body, str) else body
        self.send_response(code)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(len(data)))
        self.send_header('Server', 'Nextcloud-Mock')
        self.end_headers()
        if self.command != 'HEAD':
            self.wfile.write(data)
    def do_HEAD(self):
        p = urllib.parse.urlparse(self.path).path
        log(f"HEAD {self.path}")
        if p.startswith('/remote.php') or p.startswith('/index.php') or p.startswith('/ocs/'):
            self.send_response(401)
            self.send_header('WWW-Authenticate', 'Basic realm="Nextcloud"')
            self.send_header('Content-Length', '0')
            self.end_headers()
        elif p.endswith('/status.php'):
            self._send(200, '')
        else:
            self.send_response(404); self.send_header('Content-Length', '0'); self.end_headers()
    def do_GET(self):
        p = urllib.parse.urlparse(self.path).path
        log(f"GET {self.path}")
        if p.endswith('/status.php'):
            self._send(200, json.dumps({
                "installed": True, "maintenance": False, "needsDbUpgrade": False,
                "version": "29.0.0.1", "versionstring": "29.0.0", "edition": "Mock",
                "productname": "Nextcloud", "extendedSupport": False}))
        elif '/ocs/' in p and ('cloud/user' in p or 'cloud/user' in self.path):
            self._send(200, json.dumps({"ocs": {"meta": {"status": "ok", "statuscode": 200, "message": "OK"},
                                                 "data": {"id": "alice", "display-name": "alice",
                                                          "email": "alice@example.com", "quota": {"free": 1073741824, "used": 0, "total": 1073741824, "quota": 1073741824}}}}))
        elif '/ocs/' in p and 'capabilities' in p:
            self._send(200, json.dumps({
                "ocs": {"meta": {"status": "ok", "statuscode": 200, "message": "OK"},
                        "data": {"capabilities": {"core": {"pollinterval": 60, "webdav-root": "remote.php/webdav"}}}}}))
        elif '/avatar/' in p:
            self._send(404, '')
        elif '/apps/recommendations' in p:
            self._send(200, json.dumps({"ocs": {"meta": {"status": "ok", "statuscode": 200, "message": "OK"}, "data": []}}))
        elif '/remote.php/dav' in p or '/remote.php/webdav' in p:
            self._send(200, '<?xml version="1.0"?><d:multistatus xmlns:d="DAV:"></d:multistatus>', 'application/xml')
        elif p == '/login/v2/flow':
            self._send(200, '<html><body>NC mock login</body></html>', 'text/html')
        else:
            self._send(404, json.dumps({"error": "not found", "path": p}))
    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0) or 0)
        body = self.rfile.read(n).decode('utf-8', 'replace') if n else ''
        p = urllib.parse.urlparse(self.path).path
        log(f"POST {self.path} body={body[:120]}")
        if p.endswith('/login/v2') and body.startswith('token='):
            state['poll'] += 1
            log(f"login/v2 poll #{state['poll']}")
            if state['poll'] < 1:
                self._send(404, json.dumps({"error": "polling"}))
            else:
                self._send(200, json.dumps({"server": BASE, "loginName": "alice",
                                            "appPassword": "app-pass-123"}))
        elif p.endswith('/login/v2'):
            state['poll'] = 0
            self._send(200, json.dumps({"poll": {"token": "tok123", "endpoint": BASE + "/login/v2"},
                                        "login": BASE + "/login/v2/flow", "server": BASE}))
        elif '/ocs/' in p and ('cloud/user' in p or 'cloud/user' in self.path):
            self._send(200, json.dumps({"ocs": {"meta": {"status": "ok", "statuscode": 200, "message": "OK"},
                                                 "data": {"id": "alice", "display-name": "alice",
                                                          "email": "alice@example.com", "quota": {"free": 1073741824, "used": 0, "total": 1073741824, "quota": 1073741824}}}}))
        elif '/ocs/' in p and 'capabilities' in p:
            self._send(200, json.dumps({
                "ocs": {"meta": {"status": "ok", "statuscode": 200, "message": "OK"},
                        "data": {"capabilities": {"core": {"pollinterval": 60, "webdav-root": "remote.php/webdav"}}}}}))
        else:
            self._send(404, json.dumps({"error": "not found", "path": p}))

class S(socketserver.ThreadingTCPServer):
    allow_reuse_address = True

if __name__ == '__main__':
    try: os.remove(LOG)
    except FileNotFoundError: pass
    with S(('127.0.0.1', PORT), H) as srv:
        log(f"mock nextcloud listening on {BASE}")
        srv.serve_forever()
