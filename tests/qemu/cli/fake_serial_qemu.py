#!/usr/bin/env python3
"""Owned QMP/serial fixture for EOF, stderr pressure and snapshot boundaries."""

import json
import os
import signal
import socket
import sys
import threading
import time
from pathlib import Path

args = sys.argv[1:]
qmp = args[args.index("-qmp") + 1].split("unix:", 1)[1].split(",", 1)[0]
chardev = args[args.index("-chardev") + 1]
serial = chardev.split("path=", 1)[1].split(",", 1)[0]
# QEMU's own log of the line; it goes on when the connection is gone.
copy_path = os.devnull
if os.environ.get("VIBEOS_FAKE_SERIAL_COPY") == "1":
    copy_path = chardev.split("logfile=", 1)[1].split(",", 1)[0]
copy = os.open(copy_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
events = Path(os.environ["VIBEOS_FAKE_SERIAL_EVENTS"])
# Exercise the real native file descriptor selected before the child starts.
sys.stderr.write(os.environ.get("VIBEOS_FAKE_SERIAL_STDERR", ""))
sys.stderr.write("x" * int(os.environ.get("VIBEOS_FAKE_SERIAL_STDERR_BYTES", "0")))
sys.stderr.flush()
server = socket.socket(socket.AF_UNIX)
server.bind(qmp)
server.listen()
ser = socket.socket(socket.AF_UNIX)
ser.connect(serial)
serial_lock = threading.Lock()
running = threading.Event()
running.set()
chat_started = threading.Event()
chat_stopped = threading.Event()


def send(text):
    with serial_lock:
        if ser.fileno() >= 0:
            ser.sendall(text.encode("latin1"))
        os.write(copy, text.encode("latin1"))


send(os.environ.get("VIBEOS_FAKE_SERIAL_INITIAL", "before READY\n"))
stop_line = os.environ.get("VIBEOS_FAKE_SERIAL_ON_STOP", "")
load_line = os.environ.get("VIBEOS_FAKE_SERIAL_ON_LOAD", "RESTORED\n")


def chat():
    duration = float(os.environ.get("VIBEOS_FAKE_SERIAL_CHATTY_SECONDS", "0"))
    chat_started.wait()
    end = time.monotonic() + duration
    until_stop = os.environ.get("VIBEOS_FAKE_SERIAL_CHATTY_UNTIL_STOP") == "1"
    while not chat_stopped.is_set() and (until_stop or time.monotonic() < end):
        if running.is_set():
            send("payload still running\n")
        time.sleep(0.005)


threading.Thread(target=chat, daemon=True).start()


def monitor():
    global stop_line
    conn, _ = server.accept()
    stream = conn.makefile("rwb", buffering=0)
    stream.write(b'{"QMP":{}}\n')
    for line in stream:
        request = json.loads(line)
        op = request["execute"]
        if op == "human-monitor-command":
            op = request["arguments"]["command-line"]
        with events.open("a") as f:
            f.write(op + "\n")
        result = "" if request["execute"] == "human-monitor-command" else {}
        if op == "fixture-start-chat":
            send("payload still running\n")
            chat_started.set()
        elif op == "fixture-stop-chat":
            chat_stopped.set()
        elif op == "stop":
            running.clear()
            if stop_line:
                send(stop_line)
                stop_line = ""
        elif op == "cont":
            running.set()
        elif op == "loadvm vibeos-tb-flush":
            running.clear()
            result = "Error: Snapshot 'vibeos-tb-flush' does not exist in one or more devices"
        elif op == "info jit":
            result = "TB count            0"
        elif op.startswith("loadvm"):
            if running.is_set():
                result = "Error: fixture load on running guest"
            else:
                send(load_line)
        elif op == "fixture-close-serial":
            with serial_lock:
                last = os.environ.get("VIBEOS_FAKE_SERIAL_LAST", "").encode("latin1")
                ser.sendall(last)
                os.write(copy, last)
                ser.close()
        elif op == "query-chardev":
            name = "disconnected:unix:ser0" if ser.fileno() < 0 else "unix:ser0"
            result = [{"label": "ser0", "filename": name, "frontend-open": True}]
        elif op == "query-status":
            result = {
                "status": "running" if running.is_set() else "paused",
                "running": running.is_set(),
            }
        stream.write((json.dumps({"return": result}) + "\n").encode())
        if op == "fixture-exit":
            time.sleep(0.02)
            os._exit(int(os.environ.get("VIBEOS_FAKE_SERIAL_EXIT_CODE", "1")))


threading.Thread(target=monitor, daemon=True).start()
signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
while True:
    time.sleep(0.05)
