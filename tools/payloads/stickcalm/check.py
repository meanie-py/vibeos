"""The images of stickcalm's media: python3 check.py DIR, where unplug.py --save DIR put them.

calm-a and calm-b hold what the guest wrote, calm-c is as it was before it came into the drive.
"""

import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "stickmix"))
import check as mix

BIG, CACHED = 4 << 20, 3 << 20


def written(image, letter, mark):
    """Every file is the medium's own, but for the start of BIG.BIN; CACHED.BIN is new."""
    part = f"{image}@@{mix.START * mix.SECTOR}"
    expected = {name: mix.contents(letter, name) for name in mix.FILES}
    expected["BIG.BIN"] = mark * BIG + expected["BIG.BIN"][BIG:]
    expected["CACHED.BIN"] = mark * CACHED
    bad = 0
    for name, data in expected.items():
        command = ["mcopy", "-n", "-i", part, "::/" + name, "-"]
        got = subprocess.run(command, capture_output=True, env=mix.ENV, check=False).stdout
        bad += got != data
        print(f"{'ok  ' if got == data else 'FAIL'} {name}: {len(got)} of {len(data)} bytes")
    with open(image, "rb") as disk, tempfile.NamedTemporaryFile() as volume:
        disk.seek(mix.START * mix.SECTOR)
        volume.write(disk.read(mix.MIB << 20))
        volume.flush()
        command = ["fsck.fat", "-n", volume.name]
        fsck = subprocess.run(command, capture_output=True, text=True, check=False).stdout
    harmless = ("fsck.fat", "Dirty bit is set", " Automatically removing", "Leaving file")
    problems = [
        line
        for line in fsck.splitlines()
        if line.strip() and not line.startswith((*harmless, volume.name))
    ]
    print("fsck.fat:", problems or "clean")
    return bad + bool(problems)


def main(folder):
    bad = 0
    for name, letter, mark in (("calm-a", "A", b"p"), ("calm-b", "B", b"q")):
        print("==", name)
        bad += written(os.path.join(folder, name + ".img"), letter, mark)
    print("== calm-c")
    before, after = (os.path.join(folder, name) for name in ("mixc.before.img", "calm-c.img"))
    bad += mix.compare(before, after)
    print("host:", "FAIL" if bad else "PASS")
    return bad != 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
