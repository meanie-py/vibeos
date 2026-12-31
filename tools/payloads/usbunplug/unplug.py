"""Host side of usbunplug, usbremove and cdchange. Start it before the smoke: QEMU connects to it.

It unplugs a disk (device_del) when the guest prints "[UNPLUG] cycle N reading" and plugs it in
again (device_add) when the guest prints "[UNPLUG] cycle N gone". A " dev=NAME" on that line names
the disk; without one it is storm2.

"[UNPLUG] cycle N disc dev=ID drive=NAME" puts the disc that -drive id=NAME had at the start in the CD drive.

--fat IMAGE: first create that image, 64 MiB with one FAT16 partition (usbremove needs it).
"""

import glob
import json
import os
import re
import socket
import struct
import subprocess
import sys
import tempfile
import time

PORT = 47611  # as in the payload.yaml files, so one of these boots at a time
MIB = 1 << 20


def make_fat_image(path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as disk:
        disk.truncate(64 * MIB)
    size = 63 * MIB
    subprocess.run(
        ["/usr/sbin/mkfs.vfat", "-F", "16", "-n", "USBFAT", "--offset", "2048", path, str(size // 1024)], check=True
    )
    with open(path, "r+b") as disk:
        disk.seek(446)
        disk.write(struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", 0x0E, b"\xfe\xff\xff", 2048, size // 512))
        disk.seek(510)
        disk.write(b"\x55\xaa")


def command(qmp, name, **arguments):
    request = {"execute": name}
    if arguments:
        request["arguments"] = arguments
    qmp.write(json.dumps(request) + "\n")
    qmp.flush()
    while True:
        reply = json.loads(qmp.readline())
        if "event" not in reply:
            return reply


def serial_text(since):
    logs = glob.glob("/mnt/c/temp/vibeos-qemu/*-a*/serial.copy")
    logs += glob.glob(os.path.join(tempfile.gettempdir(), "vibeos-cli", "*", "*", "serial.copy"))  # QEMU on Linux
    for path in sorted(logs, key=os.path.getmtime, reverse=True)[:6]:
        with open(path, "rb") as log:
            text = log.read()
        if b"[UNPLUG]" in text and os.path.getmtime(path) > since:
            return text.decode("latin1")
    return ""


def main():
    if sys.argv[1:2] == ["--fat"]:
        make_fat_image(sys.argv[2])
    server = socket.socket()
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", PORT))
    server.listen(1)
    print("listening", flush=True)
    connection, _ = server.accept()  # however long: the VM may have to wait for its place
    started = time.time()
    connection.settimeout(30)
    qmp = connection.makefile("rw")
    print("greeting", qmp.readline().strip()[:80])
    print(command(qmp, "qmp_capabilities"), flush=True)
    done = set()
    changed = set()
    drives = command(qmp, "query-block")["return"]
    discs = {drive["device"]: drive["inserted"]["file"] for drive in drives if "inserted" in drive}
    while time.time() < started + 2400:
        text = serial_text(started)
        for cycle, what, name in re.findall(r"\[UNPLUG\] cycle (\d+) (reading|gone)(?: dev=(\w+))?", text):
            if (cycle, what) in done:
                continue
            done.add((cycle, what))
            drive = name or "storm2"
            if what == "reading":
                time.sleep(1.5)
                reply = command(qmp, "device_del", id=drive + "dev")
            else:
                reply = command(qmp, "device_add", driver="usb-storage", bus="xhci.0", drive=drive, id=drive + "dev")
            print(time.strftime("%T"), cycle, what, "->", reply, flush=True)
        for cycle, drive, disc in re.findall(r"\[UNPLUG\] cycle (\d+) disc dev=(\w+) drive=(\w+)\s", text):
            if cycle in changed:
                continue
            changed.add(cycle)
            reply = command(qmp, "blockdev-change-medium", id=drive, filename=discs[disc], format="raw", force=True)
            print(time.strftime("%T"), cycle, "disc", disc, "->", reply, flush=True)
        if "[UNPLUG] done" in text:
            break
        time.sleep(0.5)
    print("end", flush=True)


if __name__ == "__main__":
    main()
