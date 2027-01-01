"""The media of stickmix: writes them, and compares the image of one with what it was.

python3 check.py make DIR            writes DIR/a.img, DIR/b.img and DIR/c.img
python3 check.py compare BEFORE AFTER   what changed, sector by sector and file by file
python3 check.py same ONE TWO            whether two images are the same
python3 check.py load IMAGE              whether all of LOAD.BIN is there (the same medium again)
python3 check.py new IMAGE               whether the new files N00.BIN to N39.BIN are
python3 check.py edit IMAGE              what another computer does: DIR/READ.TXT becomes longer,
                                         DIR/CUT.TXT shorter the next time
python3 check.py edited IMAGE            whether both still are, and nothing was written over them
python3 check.py compared LOG            whether the verifies under load did compare the FAT
python3 check.py checked IMAGE           what fsck.fat says
python3 check.py busy IMAGE              whether W0.BIN to W3.BIN and the file system are whole
"""

import os
import re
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
    "DIR/READ.TXT": 50000,
    "DIR/CUT.TXT": 50000,
}
ENV = dict(os.environ, MTOOLS_SKIP_CHECK="1")


def contents(letter, name):
    """Each sector names its medium, its file and its place there."""
    size = FILES[name]
    sectors = (
        f"{letter} {name} {i:08} ".encode().ljust(SECTOR, b".") for i in range(size // SECTOR + 1)
    )
    return b"".join(sectors)[:size]


def make(folder):
    for letter in "ABC":
        image = os.path.join(folder, letter.lower() + ".img")
        with open(image, "wb") as disk:
            disk.truncate((MIB + 2) << 20)
        table = f"start={START}, size={MIB * 2048}, type=6\n".encode()
        subprocess.run(["sfdisk", "--quiet", image], input=table, check=True)
        serial = {"A": "AAAA0001", "B": "BBBB0002", "C": "AAAA0001"}[letter]  # MIXC says it's MIXA
        command = [
            "mkfs.fat",
            "-F",
            "16",
            "-s",
            "4",
            "-i",
            serial,
            "-n",
            "MIXB" if letter == "B" else "MIXA",
            "--offset",
            str(START),
            image,
        ]
        subprocess.run([*command, str(MIB * 1024)], check=True, capture_output=True)
        part = f"{image}@@{START * SECTOR}"
        subprocess.run(["mmd", "-i", part, "::/DIR"], check=True, env=ENV)
        with tempfile.NamedTemporaryFile() as file:
            # In another order on the others, so that their FAT and folders aren't those of MIXA.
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


def same(one, two):
    with open(one, "rb") as first, open(two, "rb") as second:
        equal = first.read() == second.read()
    print("the same" if equal else "still changing")
    return not equal


def load(image):
    part = f"{image}@@{START * SECTOR}"
    command = ["mcopy", "-n", "-i", part, "::/LOAD.BIN", "-"]
    got = subprocess.run(command, capture_output=True, env=ENV, check=False).stdout
    wrong = [at for at in range(0, len(got), SECTOR) if got[at : at + SECTOR].strip(b"L")]
    print(
        f"LOAD.BIN: {len(got)} of {96 << 16} bytes, {len(wrong)} sectors wrong, first {wrong[:5]}"
    )
    return len(got) != 96 << 16 or bool(wrong)


def read(image, name):
    command = ["mcopy", "-n", "-i", f"{image}@@{START * SECTOR}", "::/" + name, "-"]
    return subprocess.run(command, capture_output=True, env=ENV, check=False).stdout


def new(image):
    bad = [i for i in range(40) if read(image, f"N{i:02}.BIN") != b"1" * 3000 + b"2" * 3000]
    print(f"new files: {40 - len(bad)} of 40 right, wrong: {bad}")
    return bool(bad)


LONGER = contents("A", "DIR/READ.TXT") + b"E" * 1000
SHORTER = contents("A", "DIR/CUT.TXT")[:20000]


def edit(image):
    """READ.TXT grows within its last cluster. The next time CUT.TXT loses clusters."""
    with open(image, "r+b") as disk:
        data = bytearray(disk.read())
        boot = data[START * SECTOR :][:SECTOR]
        reserved, fats, fat = boot[14] | boot[15] << 8, boot[16], boot[22] | boot[23] << 8
        first = reserved + fats * fat + (boot[17] | boot[18] << 8) * 32 // SECTOR
        size = boot[13] * SECTOR

        def entry(name):
            at = data.index(name)
            chain = [int.from_bytes(data[at + 26 : at + 28], "little")]
            while (following := word(0, chain[-1])) < 0xFFF8:
                chain.append(following)
            return at, chain

        def place(copy, cluster):
            return (START + reserved + copy * fat) * SECTOR + 2 * cluster

        def word(copy, cluster):
            return int.from_bytes(data[place(copy, cluster) :][:2], "little")

        def cluster_at(cluster):
            return (START + first) * SECTOR + (cluster - 2) * size

        def write():
            disk.seek(0)
            disk.write(data)

        at, chain = entry(b"READ    TXT")
        first_time = int.from_bytes(data[at + 28 : at + 32], "little") != len(LONGER)
        data[at + 28 : at + 32] = len(LONGER).to_bytes(4, "little")
        last = (len(LONGER) - 1) // size
        text = LONGER[last * size :]
        data[cluster_at(chain[last]) : cluster_at(chain[last]) + len(text)] = text
        if first_time:
            write()
            return False

        at, chain = entry(b"CUT     TXT")
        print(f"CUT.TXT: {len(chain)} clusters before")
        data[at + 28 : at + 32] = len(SHORTER).to_bytes(4, "little")
        kept = (len(SHORTER) - 1) // size + 1
        for copy in range(fats):
            for number, cluster in enumerate(chain[kept - 1 :]):
                value = b"\0\0" if number else b"\xff\xff"
                data[place(copy, cluster) : place(copy, cluster) + 2] = value
        # Free now, and so it has to stay as it is.
        for cluster in chain[kept:]:
            data[cluster_at(cluster) : cluster_at(cluster) + size] = b"F" * size
        write()
    return read(image, "DIR/READ.TXT") != LONGER or read(image, "DIR/CUT.TXT") != SHORTER


def checked(image, spare=()):
    """Prints what fsck.fat finds, and whether it's more than the mark of a volume in use.

    The files in `spare` may have more clusters than they need: those allocated ahead while the file
    grew are given back when it's closed, which a handle to the medium before can't do.
    """
    with tempfile.NamedTemporaryFile() as volume:
        with open(image, "rb") as disk:
            disk.seek(START * SECTOR)
            volume.write(disk.read(MIB << 20))
        volume.flush()
        command = ["fsck.fat", "-n", volume.name]
        fsck = subprocess.run(command, capture_output=True, text=True, check=False)
    print("fsck.fat:", fsck.returncode, "|".join(fsck.stdout.splitlines()[1:])[:600])
    found = fsck.stdout
    for name in spare:
        found = re.sub(
            rf"^/{name}\n  File size is \d+ bytes, cluster chain length is > \d+ bytes\.\n"
            r"  Truncating file to \d+ bytes\.\n",
            "",
            found,
            flags=re.MULTILINE,
        )
    return any(word in found for word in ("Reclaimed", "differ", "share", "truncat", "size is"))


def busy(image):
    """W0.BIN to W3.BIN; their sizes are in the guest's log."""
    bad = checked(image)
    for name in (f"W{i}.BIN" for i in range(4)):
        text = read(image, name)
        whole = bool(text) and text == b"w" * len(text)
        bad |= not whole
        print(f"{'ok  ' if whole else 'FAIL'} {name}: {len(text)} bytes")
    return bad


def compared(log):
    """These rounds prove something only if the verifies did compare sectors, under the load."""
    with open(log, errors="replace") as file:
        text = file.read()
    bad = False
    for name, first, last, least in (
        # Of 24 changes; two may be so close together that one verify is for both.
        ("busy", "busy, the same medium: begins", "as=busy", 20),
        ("another capacity", "cycle 213 grow", "another capacity: ", 1),
    ):
        begin = text.index(first)
        part = text[begin : text.index(last, begin)]
        found = re.findall(
            r"the same medium, (\d+) sectors of the FAT compared, (\d+) waiting", part
        )
        some = [int(clean) for clean, _ in found if int(clean)]
        waiting = [int(count) for _, count in found]
        others = part.count("so this is another medium")
        print(f"{name}: {len(found)} verifies, {len(some)} of them compared sectors: {some}")
        print(f"{name}: sectors waiting to be written: {waiting}; taken for another: {others}")
        bad |= len(some) < least or others != 0
    return bad


def edited(image):
    bad = False
    for name, text in {
        "DIR/READ.TXT": LONGER,
        "DIR/CUT.TXT": SHORTER,
        "AFTER.BIN": b"3" * 3000,
    }.items():
        good = read(image, name) == text
        bad |= not good
        print(f"{'ok  ' if good else 'FAIL'} {name}: {len(read(image, name))} of {len(text)}")
    # Three writes of 3000 bytes before the change that counts; refused after it.
    for name in ("GROW.BIN", "DIR/SUB/DEEP.BIN"):
        text = read(image, name)
        good = text == b"1" * 9000
        bad |= not good
        print(f"{'ok  ' if good else 'FAIL'} {name}: {len(text)} of 9000 bytes")
    with open(image, "rb") as disk:
        freed = disk.read().count(b"F" * SECTOR)
    print(f"sectors of the freed clusters as they were: {freed}")
    return checked(image, spare=("GROW.BIN", "DIR/SUB/DEEP.BIN")) or bad


def compare(before, after):
    with open(before, "rb") as one, open(after, "rb") as two:
        old, new = one.read(), two.read()
    letter = next(name for name in "ABC" if f"{name} OWNER.TXT 0".encode() in old)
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
    marks = {letter: new.count(letter.encode() * SECTOR) for letter in "ckmsKb"}
    print(f"sectors with MIXA's own contents: {foreign}; written by the test: {marks}")
    bad = sum(marks[name] for name in "ckmKb") + (foreign if letter != "A" else 0)
    part = f"{after}@@{START * SECTOR}"
    for name, size in FILES.items():
        got = subprocess.run(
            ["mcopy", "-n", "-i", part, "::/" + name, "-"],
            capture_output=True,
            env=ENV,
            check=False,
        )
        same = got.stdout == contents(letter, name)
        bad += not same
        print(f"{'ok  ' if same else 'FAIL'} {name}: {len(got.stdout)} of {size} bytes")
    listing = subprocess.run(
        ["mdir", "-b", "-/", "-i", part, "::/"],
        capture_output=True,
        text=True,
        env=ENV,
        check=False,
    ).stdout
    print("files:", " ".join(sorted(line.removeprefix("::/") for line in listing.split())))
    with tempfile.NamedTemporaryFile() as volume:
        volume.write(new[START * SECTOR :][: MIB << 20])
        volume.flush()
        fsck = subprocess.run(
            ["fsck.fat", "-n", volume.name], capture_output=True, text=True, check=False
        )
        # A volume that's in use is marked as dirty, and a copy made meanwhile shows it.
        harmless = ("fsck.fat", "Dirty bit is set", " Automatically removing", "Leaving file")
        lines = [line for line in fsck.stdout.splitlines() if line.strip()]
        problems = [line for line in lines if not line.startswith((*harmless, volume.name))]
        bad += fsck.returncode != 0 and bool(problems)
        print("fsck.fat:", fsck.returncode, "|".join(fsck.stdout.splitlines()[1:])[:600])
    print(f"medium {letter}:", "MIXED UP" if bad else "its own")
    return bad != 0


if __name__ == "__main__":
    commands = (make, compare, same, load, new, busy, compared, checked, edit, edited)
    sys.exit({command.__name__: command for command in commands}[sys.argv[1]](*sys.argv[2:]))
