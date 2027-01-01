"""One ephemeral HTTPS endpoint with ETags, a revoked token and a stale writer."""
import http.server
import os
import ssl
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

sys.path.insert(0, str(Path("scripts").resolve()))
from sync import Remote


class Endpoint(http.server.BaseHTTPRequestHandler):
    data = None

    def do_GET(self):
        if self.headers.get("Authorization") != "Bearer active":
            self.send_error(403)
        elif self.data is None:
            self.send_error(404)
        else:
            self.send_response(200)
            self.send_header("ETag", '"v1"')
            self.end_headers()
            self.wfile.write(self.data)

    def do_PUT(self):
        if self.headers.get("Authorization") != "Bearer active":
            self.send_error(403)
        elif self.data is not None and self.headers.get("If-Match") != '"v1"':
            self.send_error(412)
        else:
            Endpoint.data = self.rfile.read(int(self.headers["Content-Length"]))
            self.send_response(201)
            self.end_headers()


with tempfile.TemporaryDirectory() as tmp:
    cert, key = tmp + "/cert.pem", tmp + "/key.pem"
    subprocess.run(["openssl","req","-x509","-newkey","rsa:2048","-nodes","-days","1",
                    "-addext","basicConstraints=critical,CA:FALSE","-subj","/CN=localhost","-addext","subjectAltName=DNS:localhost",
                    "-keyout",key,"-out",cert],check=True,stderr=subprocess.PIPE)
    os.environ["SSL_CERT_FILE"] = cert
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(cert, key)
    with http.server.HTTPServer(("127.0.0.1",0),Endpoint) as server:
        server.socket = ctx.wrap_socket(server.socket,server_side=True)
        threading.Thread(target=server.serve_forever,daemon=True).start()
        url = f"https://localhost:{server.server_port}/bundle"
        client = Remote(url, "active")
        assert client.request("GET") == (None,None)
        client.request("PUT",b"fixture",{"If-None-Match":"*"})
        assert client.request("GET") == ('"v1"',b"fixture")
        for test in (lambda: Remote(url,"revoked").request("GET"),
                     lambda: client.request("PUT",b"stale",{"If-Match":'"old"'})):
            try:
                test()
                raise AssertionError("Unauthorized or stale request accepted")
            except RuntimeError:
                pass
        assert client.request("GET")[1] == b"fixture"
        Endpoint.data = None
        subprocess.run(["cargo", "test", "--locked", "--release", "--lib", "encrypted_https_exchange"],
                       check=True, env={**os.environ, "FIELD_TEST_LOOPBACK_URL": url,
                                       "FIELD_TEST_LOOPBACK_CERT": cert})
        assert Endpoint.data and all(s.encode() not in Endpoint.data for s in ("پانی","ماء"))
        server.shutdown()
