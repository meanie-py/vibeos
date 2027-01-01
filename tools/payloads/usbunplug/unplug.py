"""Host side of usbunplug, usbremove and cdchange. Start it before the smoke: QEMU connects to it.

It unplugs a disk (device_del) when the guest prints "[UNPLUG] cycle N reading" and plugs it in
again (device_add) when the guest prints "[UNPLUG] cycle N gone". A " dev=NAME" on that line names
the disk; without one it is storm2.

"[UNPLUG] cycle N disc dev=ID drive=NAME" puts the disc that -drive id=NAME
had at the start in the drive. With " pause=SECONDS" the drive is empty before that, and with
" edit" after it, what --edit names changes the image meanwhile, as another computer would.

--fat IMAGE: first create that image, 64 MiB with one FAT16 partition (usbremove needs it).
"""

import argparse
import contextlib
import glob
import json
import os
import re
import shlex
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import time

PORT = 47611  # as in the payload.yaml files: two tests at once need --port and a port of their own
MIB = 1 << 20


def make_fat_image(path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as disk:
        disk.truncate(64 * MIB)
    size = 63 * MIB
    subprocess.run(
        [
            "/usr/sbin/mkfs.vfat",
            "-F",
            "16",
            "-n",
            "USBFAT",
            "--offset",
            "2048",
            path,
            str(size // 1024),
        ],
        check=True,
    )
    with open(path, "r+b") as disk:
        disk.seek(446)
        disk.write(
            struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", 0x0E, b"\xfe\xff\xff", 2048, size // 512)
        )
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


def on_linux(path):
    """QEMU on Windows names its files C:/..."""
    drive = re.match(r"([A-Za-z]):[/\\]", path)
    return f"/mnt/{drive[1].lower()}/" + path[3:].replace("\\", "/") if drive else path


def serial_text(logs):
    """What this VM has printed so far. Other VMs run tests with the same lines at the same time."""
    for path in logs:
        # Not there yet, or no memory for the read: there's another look in half a second.
        with contextlib.suppress(OSError), open(path, "rb") as log:
            return log.read().decode("latin1")
    return ""


def main():
    options = argparse.ArgumentParser()
    options.add_argument("--fat", metavar="IMAGE", help="create this image first")
    options.add_argument("--save", metavar="DIR", default="", help="keep images of the media here")
    options.add_argument("--edit", metavar="COMMAND", default="", help="gets the image's name")
    options.add_argument("--port", type=int, default=PORT, help="as in the payload.yaml")
    options = options.parse_args()
    if options.fat:
        make_fat_image(options.fat)
    save = options.save
    server = socket.socket()
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", options.port))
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
    refused = False
    late = []
    drives = command(qmp, "query-block")["return"]
    discs = {drive["device"]: drive["inserted"]["file"] for drive in drives if "inserted" in drive}
    # The VM's own copies of its drives are in one folder with its serial.copy.
    folders = {os.path.dirname(on_linux(path)) for path in discs.values()}
    logs = [os.path.join(folder, "serial.copy") for folder in sorted(folders)]
    logs = [log for log in logs if os.path.isfile(log)]
    if not logs:  # QEMU on Linux has the drives' own files, and the log in the run's folder
        runs = glob.glob(os.path.join(tempfile.gettempdir(), "vibeos-cli", "*", "*", "serial.copy"))
        logs = sorted(runs, key=os.path.getmtime)[-1:]
    if len(logs) != 1:
        sys.exit(f"which serial log is this VM's? {logs} for the drives {discs}")
    # A usb-storage device's disk is a child of it: /machine/peripheral/ID/ID.0/legacy[0].
    attached = [drive["qdev"] for drive in drives if "qdev" in drive]
    disks = {part: path for path in attached for part in path.split("/")}
    # A drive no device has only lends its file; free it, or the file can't be opened for writing.
    for drive in drives:
        if "qdev" not in drive and drive["device"] in discs:
            command(
                qmp, "human-monitor-command", **{"command-line": "drive_del " + drive["device"]}
            )
    if save:
        for disc, path in discs.items():
            if os.path.isfile(on_linux(path)):  # and no null-co or the like
                shutil.copyfile(on_linux(path), os.path.join(save, disc + ".before.img"))
    while time.time() < started + 2400:
        text = serial_text(logs)
        for cycle, what, name in re.findall(
            r"\[UNPLUG\] cycle (\d+) (reading|gone)(?: dev=(\w+))?", text
        ):
            if (cycle, what) in done:
                continue
            done.add((cycle, what))
            drive = name or "storm2"
            if what == "reading":
                time.sleep(1.5)
                reply = command(qmp, "device_del", id=drive + "dev")
            else:
                reply = command(
                    qmp,
                    "device_add",
                    driver="usb-storage",
                    bus="xhci.0",
                    drive=drive,
                    id=drive + "dev",
                )
            print(time.strftime("%T"), cycle, what, "->", reply, flush=True)
        for cycle, drive, disc, pause, edit in re.findall(
            r"\[UNPLUG\] cycle (\d+) disc dev=(\w+) drive=(\w+)(?: pause=([\d.]+))?( edit)?\s", text
        ):
            if cycle in changed:
                continue
            changed.add(cycle)
            if pause:  # the drive is empty for so many seconds
                command(qmp, "eject", id=disks.get(drive, drive), force=True)
                time.sleep(float(pause))
            if edit:
                editor = subprocess.run(
                    [*shlex.split(options.edit), on_linux(discs[disc])], check=False
                )
                print(time.strftime("%T"), cycle, "edited", disc, editor.returncode, flush=True)
            reply = command(
                qmp,
                "blockdev-change-medium",
                id=disks.get(drive, drive),
                filename=discs[disc],
                format="raw",
                force=True,
            )
            print(time.strftime("%T"), cycle, "disc", disc, "->", reply, flush=True)
            refused |= "error" in reply
            # Should the guest never ask for the image: copies of it while it's in the drive.
            if (
                save and int(cycle) < 600
            ):  # stickmix's many quick changes at its end come after that
                late += [
                    (time.time() + after, disc, f"{disc}.cycle{cycle}.after{after}s")
                    for after in (10, 30, 90, 300)
                ]
        for cycle, disc in re.findall(r"\[UNPLUG\] cycle (\d+) grow dev=\w+ drive=(\w+)\s", text):
            if (cycle, "grow") in done:
                continue
            done.add((cycle, "grow"))
            # The medium stays, and the drive reports a unit attention: another capacity.
            size = os.path.getsize(on_linux(discs[disc])) + (1 << 20)
            # By the node that has this image now: block_resize doesn't know the drive's id.
            node = next(
                drive["inserted"]["node-name"]
                for drive in command(qmp, "query-block")["return"]
                if drive.get("inserted", {}).get("file") == discs[disc]
            )
            reply = command(qmp, "block_resize", **{"node-name": node}, size=size)
            refused |= "error" in reply
            print(time.strftime("%T"), cycle, "grow", disc, size, "->", reply, flush=True)
        for cycle, disc, name in re.findall(
            r"\[UNPLUG\] cycle (\d+) save drive=(\w+) as=(\w+)\s", text
        ):
            if (
                save and (cycle, "save") not in done and str(2 * int(cycle)) in changed
            ):  # it's out of the drive again
                done.add((cycle, "save"))
                shutil.copyfile(on_linux(discs[disc]), os.path.join(save, name + ".img"))
                shutil.copyfile(
                    os.path.join(save, disc + ".before.img"), on_linux(discs[disc])
                )  # for the next round
                print(time.strftime("%T"), cycle, "saved", disc, "as", name, flush=True)
        for cycle, disc, name in re.findall(
            r"\[UNPLUG\] cycle (\d+) copy drive=(\w+) as=([\w-]+)\s", text
        ):
            if save and (cycle, "copy") not in done:  # it stays in the drive
                done.add((cycle, "copy"))
                shutil.copyfile(on_linux(discs[disc]), os.path.join(save, name + ".img"))
                print(time.strftime("%T"), cycle, "copied", disc, "as", name, flush=True)
        for copy in [copy for copy in late if copy[0] <= time.time()]:
            late.remove(copy)
            with contextlib.suppress(OSError):
                shutil.copyfile(on_linux(discs[copy[1]]), os.path.join(save, copy[2] + ".img"))
                print(time.strftime("%T"), "copied", copy[2], flush=True)
        if "[UNPLUG] done" in text:
            break
        time.sleep(0.5)
    print("FAIL a change was refused, see above" if refused else "end", flush=True)
    return refused


if __name__ == "__main__":
    sys.exit(main())
