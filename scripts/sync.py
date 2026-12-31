"""Opt-in HTTPS exchange of encrypted snapshots with conditional writes."""
import argparse
import ctypes
import getpass
import http.client
import json
import re
import ssl
from pathlib import Path
from urllib.parse import urlsplit

LIMIT = 16 * 1024 * 1024


class Remote:
    def __init__(self, url, token):
        self.url = urlsplit(url)
        u = self.url
        if u.scheme != "https" or not u.hostname or u.username or u.query or u.fragment or not u.path:
            raise ValueError("Use an HTTPS object URL without embedded credentials or parameters")
        self.token = token

    def request(self, method, data=None, condition=None):
        conn = http.client.HTTPSConnection(self.url.hostname, self.url.port, timeout=30,
                                           context=ssl.create_default_context())
        headers = {"Authorization": "Bearer " + self.token, "Cache-Control": "no-store"}
        if condition:
            headers.update(condition)
        try:
            conn.request(method, self.url.path, body=data, headers=headers)
            res = conn.getresponse()
            if method == "GET" and res.status == 404:
                return None, None
            if method == "PUT" and res.status in (200, 201, 204):
                return None, None
            if res.status == 412:
                raise RuntimeError("Concurrent update. Rerun to merge before publishing.")
            if method != "GET" or res.status != 200:
                raise RuntimeError(f"Server returned {res.status}")
            tag = res.getheader("ETag", "")
            if not re.fullmatch(r'"[!#-~]+"', tag):
                raise ValueError("A strong ETag is required")
            payload = res.read(LIMIT + 1)
            if len(payload) > LIMIT:
                raise ValueError("Remote bundle exceeds 16 MiB")
            return tag, payload
        finally:
            conn.close()


def engine(path, root, password, secret):
    lib = ctypes.CDLL(str(path.resolve()))
    lib.field_call.argtypes = [ctypes.c_char_p]
    lib.field_call.restype = ctypes.c_void_p
    lib.field_free.argtypes = [ctypes.c_void_p]
    lib.field_free.restype = None

    def invoke(op, **options):
        request = {"root": str(root), "op": op, "pass": password, "secret": secret, **options}
        raw = lib.field_call(json.dumps(request).encode())
        try:
            reply = json.loads(ctypes.string_at(raw))
            if "error" in reply:
                raise ValueError(reply["error"])
            return reply["data"]
        finally:
            lib.field_free(raw)
    return invoke


def exchange(root, local, remote):
    path = root / "handoff.bundle"
    if path.exists():
        raise FileExistsError("Move the existing handoff.bundle before sync")
    tag, payload = remote.request("GET")
    count = 0
    if payload is not None:
        with path.open("xb") as f:
            f.write(payload)
        try:
            count = local("import")
        finally:
            path.unlink()
    local("export")
    try:
        if path.stat().st_size > LIMIT:
            raise ValueError("Local bundle exceeds 16 MiB")
        remote.request("PUT", path.read_bytes(), {"If-Match": tag} if tag else {"If-None-Match": "*"})
    finally:
        path.unlink()
    return count


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    args = parser.parse_args()
    directory = Path.cwd()
    if not (directory / "field.sqlite").is_file():
        parser.error("Run from a notebook directory")
    if input("Exchange ALL notes with this endpoint? Type SHARE: ") != "SHARE":
        raise SystemExit("Cancelled")
    server = Remote(args.url, getpass.getpass("Device token: "))
    vault = engine(Path(__file__).resolve().parents[1] / "libdisargency.so", directory,
                   getpass.getpass("Notebook passphrase: "), getpass.getpass("Transfer passphrase: "))
    added = exchange(directory, vault, server)
    print(f"Server accepted snapshot. Imported {added} new notes. Peer delivery unconfirmed.")
