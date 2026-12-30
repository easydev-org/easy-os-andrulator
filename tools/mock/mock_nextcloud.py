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
        auth = self.headers.get('Authorization', '')
        log(f"HEAD {self.path} auth={'yes' if auth else 'no'}")
        if p.startswith('/remote.php') or p.startswith('/index.php') or p.startswith('/ocs/'):
            if not auth:
                # Unauthenticated probe: ask for credentials.
                self.send_response(401)
                self.send_header('WWW-Authenticate', 'Basic realm="Nextcloud"')
                self.send_header('Content-Length', '0')
                self.end_headers()
            else:
                # Authenticated existence / eTag check: the resource exists.
                self.send_response(200)
                self.send_header('ETag', '"root-etag"')
                self.send_header('OC-ETag', '"root-etag"')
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
    def do_PROPFIND(self):
        n = int(self.headers.get('Content-Length', 0) or 0)
        depth = self.headers.get('Depth', '1')
        if n: self.rfile.read(n)
        p = urllib.parse.urlparse(self.path).path
        log(f"PROPFIND {self.path} depth={depth}")
        if not p.startswith('/remote.php/dav'):
            self._send(404, json.dumps({"error": "not found", "path": p}))
            return
        root = '/remote.php/dav/files/alice/'
        if not p.startswith(root):
            self._send(404, '<?xml version="1.0"?><d:error xmlns:d="DAV:"/>', 'application/xml')
            return
        rel = p[len(root):].rstrip('/')
        tree = {
            '': [
                {'name': '', 'dir': True, 'size': 0, 'etag': 'root-etag'},
                {'name': 'Documents', 'dir': True, 'size': 0, 'etag': 'dir1-etag'},
                {'name': 'welcome.txt', 'dir': False, 'size': 12, 'etag': 'file1-etag'},
                {'name': 'photo.png', 'dir': False, 'size': 1024, 'etag': 'file2-etag'},
            ],
            'Documents': [
                {'name': '', 'dir': True, 'size': 0, 'etag': 'dir1-etag'},
                {'name': 'notes.md', 'dir': False, 'size': 64, 'etag': 'notes-etag'},
            ],
        }
        if rel not in tree:
            self._send(404, '<?xml version="1.0"?><d:error xmlns:d="DAV:"/>', 'application/xml')
            return
        entries = tree[rel]
        if depth == '0':
            entries = [e for e in entries if e['name'] == '']
        def esc(t): return t.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
        def item_xml(e):
            prefix = root + (rel + '/' if rel else '')
            if e['name']:
                prefix += e['name']
            if e['dir'] and not prefix.endswith('/'):
                prefix += '/'
            if e['dir']:
                rtype = '<d:resourcetype><d:collection/></d:resourcetype>'
                ctype = ''
                size = ''
            else:
                rtype = '<d:resourcetype/>'
                ctype = '<d:getcontenttype>text/plain</d:getcontenttype>'
                size = f"<d:getcontentlength>{e['size']}</d:getcontentlength>"
            return ('<d:response><d:href>' + esc(prefix) + '</d:href><d:propstat><d:prop>'
                    '<d:getlastmodified>Mon, 29 Dec 2026 10:00:00 GMT</d:getlastmodified>'
                    + size + ctype +
                    '<d:getetag>"' + e['etag'] + '"</d:getetag>' + rtype +
                    '<oc:permissions xmlns:oc="http://owncloud.org/ns">RGDNVW</oc:permissions>'
                    '<oc:id xmlns:oc="http://owncloud.org/ns">0000000000000001</oc:id>'
                    '<oc:fileid xmlns:oc="http://owncloud.org/ns">1</oc:fileid>'
                    '<oc:size xmlns:oc="http://owncloud.org/ns">' + str(e['size']) + '</oc:size>'
                    '</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>')
        body = ('<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">'
                + ''.join(item_xml(e) for e in entries) + '</d:multistatus>')
        self._send(207, body, 'application/xml; charset=utf-8')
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
