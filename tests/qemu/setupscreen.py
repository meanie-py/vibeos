"""Reads text setup's pages back from screenshots.

blue.sys draws setup's 80x50 characters into the loader's framebuffer with an 8x8 font. This
finds each character again by comparing its pixels with that font, so a page counts as visible
only if what is on the screen is the text setup wrote, not merely something.
"""

from __future__ import annotations

import re
from pathlib import Path

from tests.qemu.vm import PROJECT_DIR

COLUMNS, ROWS, GLYPH = 80, 50, 8
FONT = PROJECT_DIR / "sdk/lib/rust/textscreen-rust/src/437-8x8.bin"
WESTERN_FONT = PROJECT_DIR / "media/vgafonts/850-8x8.bin"
UNKNOWN = "\ufffd"


def _glyphs(path: Path, codepage: str) -> dict[bytes, str]:
    """A font's characters by their pixels, one byte (0 or 1) each. Where two look the same,
    ASCII wins."""
    font = path.read_bytes()
    glyphs: dict[bytes, str] = {}
    for code in [*range(0x20, 0x7F), *range(0x80, 0x100), *range(0x20)]:
        rows = font[code * GLYPH :][:GLYPH]
        pixels = bytes(row >> (7 - x) & 1 for row in rows for x in range(GLYPH))
        glyphs.setdefault(pixels, bytes([code]).decode(codepage) if code >= 0x20 else "*")
    return glyphs


# The loader's font, then the one setup loads for most languages of western Europe: that one
# only reads what the first doesn't know.
_FONTS = (_glyphs(FONT, "cp437"), _glyphs(WESTERN_FONT, "cp850"))


def _character(points: list[bytes], fonts=_FONTS) -> str:
    """The character with these pixels, in two colours."""
    # Which colour is the paper isn't known; most glyphs leave their first pixel unset.
    paper = points[0]
    ways = (bytes(p != paper for p in points), bytes(p == paper for p in points))
    return next((font[way] for font in fonts for way in ways if way in font), UNKNOWN)


def read(image) -> list[str]:
    """The text of a PIL image, one string per row; empty if the image is too small for it."""
    width, height = image.size
    scale = min(width // (COLUMNS * GLYPH), height // (ROWS * GLYPH))
    if scale == 0:
        return []
    across, down = COLUMNS * GLYPH * scale, ROWS * GLYPH * scale
    left, top = (width - across) // 2, (height - down) // 2
    text = image.convert("RGB").crop((left, top, left + across, top + down))
    # One pixel per font pixel: the middle of each enlarged one.
    text = text.resize((COLUMNS * GLYPH, ROWS * GLYPH), resample=0)
    pixels = text.tobytes()
    line = COLUMNS * GLYPH * 3

    def character(column: int, row: int) -> str:
        cell = b"".join(
            pixels[(row * GLYPH + y) * line + column * GLYPH * 3 :][: GLYPH * 3]
            for y in range(GLYPH)
        )
        points = [cell[i : i + 3] for i in range(0, len(cell), 3)]
        colours = set(points)
        if len(colours) == 1:
            return " "
        if len(colours) != 2:
            return UNKNOWN
        return _character(points)

    return ["".join(character(x, y) for x in range(COLUMNS)).rstrip() for y in range(ROWS)]


# A line of each page that no other page has, by the names of usetup.h's PAGE_NUMBER.
PAGES = {
    # Shown over the list of partitions
    "answer-disk": "the partition that the answer file names",
    "gpt-message": "disk with a GUID partition table",
    "boot-disk-data": "Your computer starts from another disk",
    "boot-disk-asks": "Your computer starts from this disk",
    "disk-data": "It seems to hold data that Setup",
    "delete": "You have chosen to delete the partition",
    "change-system": "The current system partition of your computer",
    "format-warning": "All data on this partition will be lost",
    "language": "Please choose the language used for the installation",
    "welcome": "This part of the setup copies the",
    "license": "This is free software; see the source for copying",
    "version-status": "is in Alpha stage",
    "upgrade-repair": "can upgrade one of the available",
    "device-settings": "The list below shows the current device settings",
    "computer": "You want to change the type of computer",
    "display": "You want to change the type of display",
    "keyboard": "You want to change the type of keyboard",
    "layout": "Please select a layout to be installed",
    "partitions": "The list below shows existing partitions",
    "file-system": "Select a file system",
    "format": "Setup will now format the partition",
    "check": "Setup is now checking the selected partition",
    "directory": "directory where you want ReactOS to be installed",
    "file-copy": "copies files to your",
    "registry": "Setup is updating the system configuration",
    "boot-loader": "Please select where Setup should install the bootloader",
    "success": "have been installed successfully",
    "flush": "making sure all data is stored on your disk",
}


def page(rows: list[str]) -> str | None:
    """Which of setup's pages this text is, if any."""
    text = re.sub(r"\s+", " ", " ".join(rows))
    return next((name for name, line in PAGES.items() if line in text), None)


class Watch:
    """Keeps a screenshot of every page of setup seen on a VM's screen."""

    def __init__(self, folder: Path):
        self.folder = folder
        self.pages: list[str] = []
        self.looks = 0
        # Looks that showed no text at all, one after the other, and the most there were.
        self.blank = self.most_blank = 0
        self.rows: list[str] = []
        # The page whose only picture so far may have been taken while it was being drawn.
        self.fresh: str | None = None
        folder.mkdir(parents=True, exist_ok=True)

    def look(self, vm) -> str | None:
        """Takes a screenshot; returns the page it shows."""
        from PIL import Image

        shot = Path(vm.screendump(self.folder / "last.ppm"))
        with Image.open(shot) as image:
            image.load()
            self.rows = read(image)
            self.looks += 1
            text = "".join(self.rows).replace(UNKNOWN, "")
            seen = len(re.findall(r"[A-Za-z]{3,}", text)) >= 3
            self.blank = 0 if seen else self.blank + 1
            self.most_blank = max(self.most_blank, self.blank)
            name = page(self.rows)
            again, self.fresh = self.fresh, None
            if name is not None and name not in self.pages:
                self.pages.append(name)
                again = self.fresh = name
            if name is not None and name == again:
                stem = f"{self.pages.index(name) + 1:02d}-{name}"
                image.save(self.folder / f"{stem}.png")
                (self.folder / f"{stem}.txt").write_text("\n".join(self.rows) + "\n", "utf-8")
        return name


# What to press on a page, visit by visit; the last entry also serves every later visit. The
# answers are the ones setup offers, after a look at each page that can be reached.
KEYS: dict[str, list[list[str]]] = {
    "language": [["ret"]],
    "welcome": [["l"], ["ret"]],
    "license": [["ret"]],
    "version-status": [["ret"]],
    "upgrade-repair": [["esc"]],
    # The bar starts on "Accept" and stays where it was between visits: up through all four.
    "device-settings": [["up", "ret"]] * 4 + [["down"] * 4 + ["ret"]],
    "computer": [["esc"]],
    "display": [["esc"]],
    "keyboard": [["esc"]],
    "layout": [["esc"]],
    "partitions": [["ret"]],
    "file-system": [["ret"]],
    "format": [["ret"]],
    "directory": [["ret"]],
    "boot-loader": [["ret"]],
}


class Operator:
    """Installs by hand: reads the page on the screen and presses the keys for it."""

    def __init__(self, press):
        self.press = press
        self.keys = dict(KEYS)
        self.visits: dict[str, int] = {}
        self.last: str | None = None
        self.same = 0

    def act(self, vm, page: str | None) -> None:
        # A page still there after the keys has not taken them yet, or was drawn anew: give it
        # a few looks before trying again.
        self.same = self.same + 1 if page == self.last else 0
        if page not in self.keys or (page == self.last and self.same % 5):
            self.last = page
            return
        self.last = page
        visit = self.visits.get(page, 0)
        self.visits[page] = visit + 1
        for key in self.keys[page][min(visit, len(self.keys[page]) - 1)]:
            self.press(vm, key)
