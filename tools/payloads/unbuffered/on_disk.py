#!/usr/bin/env python3
"""Compare the stick a guest wrote with what unbuffered.exe read back in the guest.

on_disk.py <usbdisk.qcow2> <serial log>: runs fsck.fat on the volume, then compares every file's
length and bytes with windows11.txt, and four files that grew by 600 KB a write. Any complaint of
fsck.fat is a failure. Nothing of ours reads the disk here.
"""

import re
import subprocess
import sys
import tempfile
from itertools import groupby
from pathlib import Path


def runs(data: bytes) -> str:
    """Return the file as runs of equal bytes, such as o8192 n4096."""
    return " ".join(f"{chr(b) if b else '0'}{len(list(g))}" for b, g in groupby(data))


def main() -> int:
    """Check one image; the exit code says whether it is right."""
    image, log = sys.argv[1:3]
    if "[UNBUF] volume flushed: 1" not in Path(log).read_text(errors="replace"):
        sys.exit("the guest did not write to the stick, or could not flush it")
    lines = Path(__file__).with_name("windows11.txt").read_text().splitlines()
    want = [m.group() if (m := re.search(r"(?:[on0]\d+(?: |$))+$", x)) else "" for x in lines]
    files = {f"unbuf{'abcd'[i // 12]}{i % 12:02}.tmp": x for i, x in enumerate(want)}
    files |= {f"grow{k}.tmp": " ".join(f"{i}614400" for i in range(1, 5)) for k in "abcd"}
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        raw, fat = Path(tmp, "raw"), Path(tmp, "fat")
        subprocess.run(["qemu-img", "convert", "-O", "raw", image, raw], check=True)
        table = subprocess.run(
            ["/sbin/sfdisk", "-d", raw], capture_output=True, text=True, check=False
        )
        start = re.search(r"start= *(\d+)", table.stdout)
        fat.write_bytes(raw.read_bytes()[int(start.group(1)) * 512 if start else 0 :])
        fsck = subprocess.run(
            ["/sbin/fsck.fat", "-n", fat], capture_output=True, text=True, check=False
        )
        # Its version and the closing count are all that a good volume makes it say.
        said = fsck.stdout.strip().splitlines()
        complaints = [x for x in said if not re.search(r"^fsck\.fat \d|\d+ files, \d+/\d+ cl", x)]
        print("\n".join(said), f"(fsck.fat: {fsck.returncode})")
        for name, expected in files.items():
            got = subprocess.run(
                ["mcopy", "-i", fat, f"::{name}", "-"], capture_output=True, check=False
            )
            found = runs(got.stdout) if got.returncode == 0 else "missing"
            if found != expected:
                bad += 1
                print(f"{name}: {found}, want {expected}")
    print(f"{len(files)} files, {bad} differ")
    return 1 if bad or complaints or fsck.returncode else 0


if __name__ == "__main__":
    sys.exit(main())
