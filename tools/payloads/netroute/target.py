#!/usr/bin/env python3
"""Accepts netroute's connections and prints one line for each: target.py [address] [port]."""

import socket
import subprocess
import sys
import time

address = sys.argv[1] if len(sys.argv) > 1 else subprocess.check_output(["hostname", "-I"], text=True).split()[0]
port = int(sys.argv[2]) if len(sys.argv) > 2 else 18099

with socket.create_server((address, port)) as server:
    print(f"listening on {address}:{port}", flush=True)
    while True:
        connection, peer = server.accept()
        connection.close()
        print(f"{time.strftime('%T')} a connection from {peer[0]}", flush=True)
