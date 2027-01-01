"""Host side of diskerr: serves its disk over NBD, runs the smoke, refuses what the guest asks for.

python3 host.py ARCH [--keep-cache]: with it, nvme.sys leaves the drive's write cache on.
"""

import contextlib
import glob
import os
import re
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

SIZE = 48 << 20
MARK = b"DISKERR\0"  # at byte 4 of the last block: how the guest knows the disk
BLOCK = 4096
READ, WRITE, DISC, FLUSH = range(4)
KINDS = {"none": None, "read": READ, "write": WRITE, "flush": FLUSH}
FUA = 1  # in a request's flags
EIO = 5


class Disk:
    """An NBD disk in memory. Refuses `count` requests of one kind (-1: all); one log per case."""

    def __init__(self, address):
        self.data = bytearray(SIZE)
        self.data[SIZE - BLOCK + 4 : SIZE - BLOCK + 12] = MARK
        self.lock = threading.Lock()
        self.kind, self.count, self.case = None, 0, 0
        self.log = {0: []}
        self.server = socket.create_server((address, 0))
        self.port = self.server.getsockname()[1]
        threading.Thread(target=self.accept, daemon=True).start()

    def arm(self, case, kind, count):
        with self.lock:
            self.kind, self.count, self.case = kind, count, case
            self.log[case] = []
            self.data[SIZE - BLOCK : SIZE - BLOCK + 4] = struct.pack("<I", case)

    def accept(self):
        while True:
            connection, _ = self.server.accept()
            threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        stream = connection.makefile("rb")
        # Old-style handshake. Flags: they are given, there is flush, there is FUA.
        connection.sendall(
            b"NBDMAGIC" + struct.pack(">QQI", 0x00420281861253, SIZE, 13) + bytes(124)
        )
        try:
            while len(header := stream.read(28)) == 28:
                _, flags, kind, handle, offset, length = struct.unpack(">IHHQQI", header)
                payload = stream.read(length) if kind == WRITE else b""
                if kind == DISC:
                    return
                error, reply = self.request(kind, flags, offset, length, payload)
                connection.sendall(struct.pack(">IIQ", 0x67446698, error, handle) + reply)
        except ConnectionError:
            pass

    def request(self, kind, flags, offset, length, payload):
        with self.lock:
            # The block the guest watches is never refused.
            refused = (
                kind == self.kind and self.count != 0 and (kind == FLUSH or offset < SIZE - BLOCK)
            )
            if refused:
                self.count -= 1
            self.log[self.case].append((kind, bool(flags & FUA), offset, refused))
            if refused:
                return EIO, b""
            if kind == WRITE:
                self.data[offset : offset + length] = payload
            return 0, bytes(self.data[offset : offset + length]) if kind == READ else b""


def serial_text(since):
    """The newest serial log with lines of the test in it: its path and text."""
    logs = glob.glob("/mnt/c/temp/vibeos-qemu/*-a*/serial.copy")
    logs += glob.glob(
        os.path.join(tempfile.gettempdir(), "vibeos-cli", "*", "*", "serial.copy")
    )  # QEMU on Linux
    newest = []
    for path in logs:
        with contextlib.suppress(FileNotFoundError):  # another VM ended meanwhile
            newest.append((os.path.getmtime(path), path))
    for changed, path in sorted(newest, reverse=True)[:6]:
        if changed <= since:
            break
        # Gone meanwhile, or no memory for the read: there's another look soon.
        with contextlib.suppress(OSError), open(path, "rb") as log:
            text = log.read()
            if b"[DISKERR]" in text:
                return path, text.decode("latin1")
    return "", ""


def check(disk, keep_cache, text):
    """What the disk saw, by case number (main() in diskerr.c). Returns the number of failures."""
    failures = 0

    def expect(what, got, wanted):
        nonlocal failures
        failures += got != wanted
        print(
            "ok  " if got == wanted else "FAIL",
            what,
            "-",
            got,
            "" if got == wanted else f"expected {wanted}",
        )

    def seen(case, kind):
        return [
            entry
            for entry in disk.log.get(case, [])
            if entry[0] == kind and entry[2] in (case << 20, 0)
        ]

    for case, arrived in {1: True, 2: True, 3: False, 9: True, 10: True}.items():
        block = bytes(disk.data[case << 20 : (case << 20) + BLOCK])
        expect(f"case {case}: its block is on the disk", block == bytes([case]) * BLOCK, arrived)
    expect("case 2: writes seen, refused", [e[3] for e in seen(2, WRITE)], [True, False])
    expect("case 3: writes seen, refused", [e[3] for e in seen(3, WRITE)], [True] * 3)
    expect("case 4: reads seen, refused", [e[3] for e in seen(4, READ)], [True, False])
    expect("case 5: reads seen, refused", [e[3] for e in seen(5, READ)], [True] * 3)
    expect(
        "case 7: a flush was refused, a later one not",
        [e[3] for e in seen(7, FLUSH)][:2],
        [True, False],
    )
    expect("case 8: flushes refused", [e[3] for e in seen(8, FLUSH)][:3], [True] * 3)
    # Each request the drive makes of a command covers a part of the megabyte.
    megabyte = [e for e in disk.log.get(11, []) if e[0] == READ and 11 << 20 <= e[2] < 12 << 20]
    expect("case 11: the disk is read for a verify", bool(megabyte), True)
    if keep_cache:
        # As the driver tells it: QEMU's nvme (11.1) doesn't look at the command's bit.
        through = re.findall(r"tripwire: a write to the medium itself at block (\d+)\s", text)
        expect("case 9: write-through asks for the medium", str(9 << 11) in through, True)
        expect("case 10: a plain write doesn't", str(10 << 11) in through, False)
    return failures


def main():
    arch, keep_cache = sys.argv[1], "--keep-cache" in sys.argv
    address = subprocess.run(
        ["hostname", "-I"], capture_output=True, text=True, check=True
    ).stdout.split()[0]
    disk = Disk(address)
    server = f"file.server.type=inet,file.server.host={address},file.server.port={disk.port}"
    drive = f"driver=raw,file.driver=nbd,{server}"
    env = dict(os.environ, VIBEOS_PAYLOAD="")
    env["VIBEOS_QEMU_EXTRA_ARGS"] = (
        f"-drive {drive},if=none,id=diskerr -device nvme,serial=DISKERR,drive=diskerr,addr=0x11"
    )
    command = ["./vibeos-cli", "smoke", "--arch", arch, "--payload", "diskerr"]
    if keep_cache:
        command += ["--tripwire", "NVME_KEEP_CACHE=1"]
    started = time.time()
    smoke = subprocess.Popen(command, env=env)
    armed = set()
    last = ""
    while smoke.poll() is None:
        # The smoke's own boot may run the test as well, before the payload's; the last run counts.
        path, text = serial_text(started)
        last = text or last
        for case, kind, count in re.findall(r"\[DISKERR\] arm (\d+) (\w+) (-?\d+)\s", text):
            if (path, case) not in armed:
                armed.add((path, case))
                disk.arm(int(case), KINDS[kind], int(count))
        time.sleep(0.3)
    if not armed:
        sys.exit(f"host: the test never ran (smoke exit {smoke.returncode}), nothing to check")
    failures = check(disk, keep_cache, last)
    print("host: ", "PASS" if not failures else f"{failures} FAILED")
    sys.exit(smoke.returncode or bool(failures))


if __name__ == "__main__":
    main()
