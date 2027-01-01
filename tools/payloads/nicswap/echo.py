"""The echo server for nicswap's part about open connections: 127.0.0.1:18999, which a guest under QEMU's
user-mode network reaches as 10.0.2.2:18999. Runs until it is stopped."""

import socketserver


class Echo(socketserver.BaseRequestHandler):
    def handle(self) -> None:
        try:
            while data := self.request.recv(4096):
                self.request.sendall(data)
        except OSError:
            pass


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


if __name__ == "__main__":
    Server(("127.0.0.1", 18999), Echo).serve_forever()
