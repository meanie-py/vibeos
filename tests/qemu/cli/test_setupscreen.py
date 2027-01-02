"""tests/qemu/setupscreen.py: text drawn the way blue.sys draws it is read back, and other
pictures are not taken for setup's pages."""

from __future__ import annotations

import struct

import pytest
from PIL import Image

from tests.qemu import ovmf
from tests.qemu import setupscreen as screen


def drawn(
    lines: list[str], size: tuple[int, int], path=screen.FONT, codepage: str = "cp437"
) -> Image.Image:
    """`lines` as white on blue, centred at the largest whole scale."""
    font = path.read_bytes()
    small = Image.new("RGB", (640, 400), (0, 0, 0xAA))
    for row, line in enumerate(lines):
        for column, c in enumerate(line.encode(codepage)):
            for y in range(8):
                for x in range(8):
                    if font[c * 8 + y] >> (7 - x) & 1:
                        small.putpixel((column * 8 + x, row * 8 + y), (0xFF, 0xFF, 0xFF))
    scale = min(size[0] // 640, size[1] // 400)
    big = small.resize((640 * scale, 400 * scale), resample=0)
    image = Image.new("RGB", size)
    image.paste(big, ((size[0] - big.width) // 2, (size[1] - big.height) // 2))
    return image


@pytest.mark.parametrize("size", [(640, 480), (1024, 768), (1280, 800), (1920, 1080), (3840, 2160)])
def test_text_is_read_back_at_every_size(size):
    lines = [
        "",
        "  Setup is updating the system configuration.",
        "\u2551 50% \u2588\u2588",
        "'\"!|",
    ]
    rows = screen.read(drawn(lines, size))
    # A full block is one colour, as a space is.
    assert rows[:4] == ["", lines[1], "\u2551 50%", lines[3]]
    assert len(rows) == 50 and not any(rows[4:])
    assert screen.page(rows) == "registry"


def test_the_western_font_is_read_too():
    lines = ["Bestätigen Sie die Auswahl: größer, ÄÖÜ", "│ G = Formatieren? [C:] │"]
    rows = screen.read(drawn(lines, (1280, 800), screen.WESTERN_FONT, "cp850"))
    assert rows[:2] == lines


def test_the_loader_font_reads_the_same_with_the_western_one_added():
    loader = screen._FONTS[:1]
    assert len(loader[0]) > 200
    for pixels in loader[0]:
        for paper in (0, 1):
            points = [b"ab"[p ^ paper : (p ^ paper) + 1] for p in pixels]
            if len(set(points)) == 2:
                alone = screen._character(points, loader)
                assert alone != screen.UNKNOWN and screen._character(points) == alone


def test_a_line_broken_by_setup_still_names_its_page():
    rows = [
        "   the selected partition. Choose a  directory where",
        "   you want ReactOS to be installed:",
    ]
    assert screen.page(rows) == "directory"


@pytest.mark.parametrize("lines", [[], ["You need to connect a debugger on port COM1"]])
def test_leftover_text_is_no_page(lines):
    assert screen.page(screen.read(drawn(lines, (1024, 768)))) is None


def test_a_picture_that_is_not_text_reads_as_none():
    image = Image.effect_noise((1024, 768), 60).convert("RGB")
    assert set("".join(screen.read(image))) <= {screen.UNKNOWN, " "}
    assert screen.read(Image.new("RGB", (320, 200))) == []


def test_the_operator_answers_each_visit_and_waits_for_the_page_to_react():
    pressed = []
    operator = screen.Operator(lambda _vm, key: pressed.append(key))
    looks = ["language", "language", None, "welcome", "license", "welcome", "file-copy"]
    for page in looks:
        operator.act(None, page)
    assert pressed == ["ret", "l", "ret", "ret"]


def test_the_operator_tries_again_when_its_keys_were_lost():
    pressed = []
    operator = screen.Operator(lambda _vm, key: pressed.append(key))
    for _ in range(6):
        operator.act(None, "directory")
    assert pressed == ["ret", "ret"]


def test_only_pages_that_exist_have_keys():
    assert set(screen.KEYS) <= set(screen.PAGES)


def test_a_resolution_is_added_after_the_variables_already_saved(tmp_path):
    store = tmp_path / "vars.fd"
    blank = bytearray(b"\xff" * 4096)
    blank[40:44], blank[48:50] = b"_FVH", struct.pack("<H", 72)
    blank[72:88] = ovmf._STORE.bytes_le
    store.write_bytes(blank)
    ovmf.set_resolution(store, 1920, 1080)
    ovmf.set_resolution(store, 3840, 2160)
    data = store.read_bytes()
    size = (60 + 30 + 8 + 3) & ~3
    first, second = data[100 : 100 + size], data[100 + size : 100 + 2 * size]
    assert first[60:90] == second[60:90] == "PlatformConfig\0".encode("utf-16le")
    assert struct.unpack("<II", first[90:98]) == (1920, 1080)
    assert struct.unpack("<II", second[90:98]) == (3840, 2160)
    assert data[100 + 2 * size :] == b"\xff" * (4096 - 100 - 2 * size)


def test_a_page_caught_while_it_is_drawn_gets_a_second_picture(tmp_path):
    line = next(iter(screen.PAGES.values()))
    looks = [[line], [line, "", "The rest of it."], [line, "", "Something else."]]

    class Machine:
        def screendump(self, path):
            drawn(looks.pop(0), (640, 400)).save(path)
            return path

    watch, machine = screen.Watch(tmp_path), Machine()
    name = watch.look(machine)
    assert watch.fresh == name
    watch.look(machine)
    assert watch.fresh is None
    watch.look(machine)
    text = (tmp_path / f"01-{name}.txt").read_text("utf-8")
    assert "The rest of it." in text and "Something else." not in text
    assert watch.pages == [name]
