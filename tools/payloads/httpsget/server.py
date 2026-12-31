#!/usr/bin/env python3
"""The host side of httpsget: HTTP on 18080 and HTTPS on 18443, on loopback only.

The guest reaches it as 10.0.2.2. The certificate is made for this run in a temporary directory.
GET /<n> answers n bytes; byte i is (i * 31 + (i >> 8)) & 0xff, as httpsget.c checks. POST takes the
same bytes and answers "good" or "bad!".
"""

import http.server
import pathlib
import ssl
import subprocess
import sys
import tempfile
import threading
import time


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def setup(self) -> None:
        # A request the guest sent and this log lacks was lost on the host (20261227-024708-Hc45bY).
        print(f"connection from {self.client_address}", flush=True)
        super().setup()

    def do_POST(self) -> None:
        size = int(self.headers.get("Content-Length", 0))
        body = self.rfile.read(size)
        block = bytes((i * 31 + (i >> 8)) & 0xFF for i in range(0x10000))
        good = body == (block * (size // len(block) + 1))[:size]
        self.send_response(200)
        self.send_header("Content-Length", "4")
        self.end_headers()
        self.wfile.write(b"good" if good else b"bad!")
        print(f"upload of {len(body)}: {'good' if good else 'BAD'}", flush=True)

    def do_GET(self) -> None:
        # /close/SIZE has no length: the end of the connection is the end of the file.
        until_close = self.path.startswith("/close/")
        size = int(self.path.removeprefix("/close").strip("/") or 0)
        block = bytes((i * 31 + (i >> 8)) & 0xFF for i in range(0x10000))
        self.send_response(200)
        if until_close:
            self.send_header("Connection", "close")  # also ends the connection here
        else:
            self.send_header("Content-Length", str(size))
        self.end_headers()
        start, sent = time.monotonic(), 0
        try:
            while sent < size:
                part = block[: min(len(block), size - sent)]
                self.wfile.write(part)
                sent += len(part)
        finally:
            kind = "https" if isinstance(self.connection, ssl.SSLSocket) else "http"
            print(
                f"{kind} {self.path}: sent {sent} of {size} in {time.monotonic() - start:.1f}s",
                flush=True,
            )


def main() -> None:
    plain = http.server.ThreadingHTTPServer(("127.0.0.1", 18080), Handler)
    threading.Thread(target=plain.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as d:
        key, cert = pathlib.Path(d, "key.pem"), pathlib.Path(d, "cert.pem")
        subprocess.run(
            [
                "openssl",
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-days",
                "2",
                "-subj",
                "/CN=10.0.2.2",
                "-addext",
                "subjectAltName=IP:10.0.2.2",
                "-keyout",
                str(key),
                "-out",
                str(cert),
            ],
            check=True,
            capture_output=True,
        )
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(cert, key)
    tls = http.server.ThreadingHTTPServer(("127.0.0.1", 18443), Handler)
    tls.socket = ctx.wrap_socket(tls.socket, server_side=True, do_handshake_on_connect=False)
    print("serving", flush=True)
    tls.serve_forever()


if __name__ == "__main__":
    sys.exit(main())
