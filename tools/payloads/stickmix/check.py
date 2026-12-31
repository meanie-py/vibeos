"""The media of stickmix: writes them, and compares MIXB's image afterwards with what it was.

python3 check.py make DIR            writes DIR/a.img and DIR/b.img
python3 check.py compare BEFORE AFTER   what changed on the medium, sector by sector and file by file
"""

import os
import subprocess
import sys
import tempfile

START, MIB, SECTOR = 2048, 16, 512
FILES = {
    "OWNER.TXT": 4096,
    "KEPT.TXT": 20000,
    "CHANGE.TXT": 90000,
    "BIG.BIN": 5 << 20,
    "DIR/MORE.TXT": 50000,
    "DIR/LAST.BIN": 2 << 20,
}
ENV = dict(os.environ, MTOOLS_SKIP_CHECK="1")


def contents(letter, name):
    """Each sector names its medium, its file and its place there."""
    size = FILES[name]
    sectors = (f"{letter} {name} {i:08} ".encode().ljust(SECTOR, b".") for i in range(size // SECTOR + 1))
    return b"".join(sectors)[:size]


def make(folder):
    for letter in "AB":
        image = os.path.join(folder, letter.lower() + ".img")
        with open(image, "wb") as disk:
            disk.truncate((MIB + 2) << 20)
        table = f"start={START}, size={MIB * 2048}, type=6\n".encode()
        subprocess.run(["sfdisk", "--quiet", image], input=table, check=True)
        serial = {"A": "AAAA0001", "B": "BBBB0002"}[letter]
        command = ["mkfs.fat", "-F", "16", "-s", "4", "-i", serial, "-n", "MIX" + letter, "--offset", str(START), image]
        subprocess.run([*command, str(MIB * 1024)], check=True, capture_output=True)
        part = f"{image}@@{START * SECTOR}"
        subprocess.run(["mmd", "-i", part, "::/DIR"], check=True, env=ENV)
        with tempfile.NamedTemporaryFile() as file:
            # In another order on MIXB, so that its FAT and folders aren't those of MIXA.
            for name in FILES if letter == "A" else reversed(FILES):
                file.seek(0)
                file.truncate()
                file.write(contents(letter, name))
                file.flush()
                subprocess.run(["mcopy", "-i", part, file.name, "::/" + name], check=True, env=ENV)


def area(boot, sector):
    """Which part of the file system a sector of the partition belongs to."""

    def word(at):
        return int.from_bytes(boot[at : at + 2], "little")

    reserved, fats, fat = word(14), boot[16], word(22)
    root = reserved + fats * fat
    data = root + word(17) * 32 // SECTOR
    if sector < reserved:
        return "boot sector"
    if sector < root:
        return f"FAT {(sector - reserved) // fat + 1}"
    return "root folder" if sector < data else f"cluster {(sector - data) // boot[13] + 2}"


def compare(before, after):
    with open(before, "rb") as one, open(after, "rb") as two:
        old, new = one.read(), two.read()
    boot = old[START * SECTOR :][:SECTOR]
    changed = {}
    for at in range(0, len(old), SECTOR):
        if old[at : at + SECTOR] != new[at : at + SECTOR]:
            sector = at // SECTOR - START
            where = area(boot, sector) if sector >= 0 else "partition table"
            changed.setdefault(where, []).append(new[at : at + 24])
    for where, sectors in list(changed.items())[:40]:
        print(f"changed: {where}, {len(sectors)} sectors, the first starts {sectors[0]}")
    print(f"changed places: {len(changed)}")
    foreign = sum(new.count(f"A {name} 0".encode()) for name in FILES)
    marks = {letter: new.count(letter.encode() * SECTOR) for letter in "ckmsK"}
    print(f"sectors with MIXA's own contents: {foreign}; written by the test: {marks}")
    bad = foreign + marks["c"] + marks["k"] + marks["m"] + marks["K"]
    part = f"{after}@@{START * SECTOR}"
    for name, size in FILES.items():
        got = subprocess.run(["mcopy", "-n", "-i", part, "::/" + name, "-"], capture_output=True, env=ENV, check=False)
        same = got.stdout == contents("B", name)
        bad += not same
        print(f"{'ok  ' if same else 'FAIL'} {name}: {len(got.stdout)} of {size} bytes")
    listing = subprocess.run(
        ["mdir", "-b", "-/", "-i", part, "::/"], capture_output=True, text=True, env=ENV, check=False
    ).stdout
    print("files:", " ".join(sorted(line.removeprefix("::/") for line in listing.split())))
    with tempfile.NamedTemporaryFile() as volume:
        volume.write(new[START * SECTOR :][: MIB << 20])
        volume.flush()
        fsck = subprocess.run(["fsck.fat", "-n", volume.name], capture_output=True, text=True, check=False)
        bad += fsck.returncode != 0
        print("fsck.fat:", fsck.returncode, "|".join(fsck.stdout.splitlines()[1:])[:600])
    print("MIXB:", "MIXED UP" if bad else "its own")
    return bad != 0


if __name__ == "__main__":
    sys.exit(make(sys.argv[2]) if sys.argv[1] == "make" else compare(*sys.argv[2:4]))
