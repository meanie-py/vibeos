"""rename_module_refs: every way a test exe names the module, not just `name.dll`."""

import importlib.util
import struct
from pathlib import Path

_spec = importlib.util.spec_from_file_location(
    "rename_module_refs", Path(__file__).with_name("rename_module_refs.py")
)
assert _spec and _spec.loader
rmr = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rmr)


def test_dll_and_bare_names_in_ascii_and_utf16():
    data = (
        b"\x00CRYPT32.dll\x00"  # import table
        b"\x00crypt32\x00"  # GetModuleHandleA("crypt32") -- crypt32 store.c
        b"\x00not_crypt32\x00crypt32x\x00"  # neither is the module name
        + "crypt32.dll\x00".encode("utf-16le")
        + b"\x00\x00"
        + "crypt32\x00".encode("utf-16le")
    )
    out, counts = rmr.rename(data, "crypt32", "crypt3c")
    assert len(out) == len(data)
    assert b"\x00crypt3c.dll\x00" in out and b"\x00crypt3c\x00" in out
    assert b"not_crypt32" in out and b"crypt32x" in out
    assert "crypt3c.dll".encode("utf-16le") in out
    assert counts["ascii crypt32.dll"] == 1 and counts["ascii crypt32"] == 1
    assert counts["utf16 crypt32.dll"] == 1 and counts["utf16 crypt32"] == 1


def test_length_must_be_kept():
    try:
        rmr.rename(b"", "shlwapi", "shlwapic")
    except ValueError:
        return
    raise AssertionError("a length-changing rename must be refused")


def test_export_forwarders_are_renamed():
    """msxml6.dll forwards DllGetClassObject to msxml3; the oracle copy must forward to the C."""
    data = (
        b"\x00msxml3.DllGetClassObject\x00\x00notmsxml3.X\x00msxml3.dll.Y\x00"
        b"\x00_msxml3.DllCanUnloadNow\x00"  # i386's decorated spelling
    )
    out, counts = rmr.rename(data, "msxml3", "msxmlc")
    assert b"\x00msxmlc.DllGetClassObject\x00" in out
    assert b"\x00_msxmlc.DllCanUnloadNow\x00" in out
    assert b"notmsxml3.X" in out
    assert counts["forwarder msxml3.*"] == 2


def _pe(rdata: bytes, data_sec: bytes, text: bytes, wide: bool) -> bytes:
    """A minimal PE: .rdata at RVA 0x1000, .data at 0x2000, .text (executable) at 0x3000."""
    base = 0x140000000 if wide else 0x400000
    opt_size = 240 if wide else 224
    hdr = bytearray(0x400)
    hdr[0:2] = b"MZ"
    struct.pack_into("<I", hdr, 0x3C, 0x80)
    hdr[0x80:0x84] = b"PE\x00\x00"
    struct.pack_into("<HH", hdr, 0x84, 0x8664 if wide else 0x14C, 3)
    struct.pack_into("<H", hdr, 0x94, opt_size)
    opt = 0x98
    struct.pack_into("<H", hdr, opt, 0x20B if wide else 0x10B)
    if wide:
        struct.pack_into("<Q", hdr, opt + 24, base)
    else:
        struct.pack_into("<I", hdr, opt + 28, base)
    secs = [(b".rdata", 0x1000, rdata, 0x40000040), (b".data", 0x2000, data_sec, 0xC0000040),
            (b".text", 0x3000, text, 0x60000020)]
    body = b""
    for i, (name, va, raw, chars) in enumerate(secs):
        raw = raw.ljust(0x200, b"\x00")
        o = opt + opt_size + 40 * i
        hdr[o : o + 8] = name.ljust(8, b"\x00")
        struct.pack_into("<IIII", hdr, o + 8, len(raw), va, len(raw), 0x400 + len(body))
        struct.pack_into("<I", hdr, o + 36, chars)
        body += raw
    return bytes(hdr) + body


def test_the_suite_name_a_testlist_points_at_is_spared():
    """usp10's one suite is named usp10: renaming it left the C exe with no such test."""
    for wide in (False, True):
        base = 0x140000000 if wide else 0x400000
        fmt = "<Q" if wide else "<I"
        rdata = b"\x00usp10\x00\x00\x00usp10\x00\x00\x00usp10.dll\x00"
        # .data's testlist {name, func} points at the first `usp10` (RVA 0x1001); .text's
        # push imm32 of the second (RVA 0x1009) is a GetModuleHandleA("usp10") argument.
        data_sec = struct.pack(fmt, base + 0x1001) + struct.pack(fmt, base + 0x3000)
        text = b"\x68" + struct.pack("<I", (base + 0x1009) & 0xFFFFFFFF)
        img = _pe(rdata, data_sec, text, wide)
        out, counts = rmr.rename(img, "usp10", "usp1c")
        assert out[0x401:0x407] == b"usp10\x00", "the suite name must survive"
        assert out[0x409:0x40F] == b"usp1c\x00", "the module lookup must be renamed"
        assert b"usp1c.dll" in out
        assert counts["ascii usp10"] == 1


def test_nothing_to_rename_fails_unless_allow_none(tmp_path):
    """A COM suite (itss, msxml3) may never name its module: --allow-none copies it as is.
    Without it, no reference is still an error: the oracle would test the shipping module."""
    src, dst = tmp_path / "in.exe", tmp_path / "out.exe"
    src.write_bytes(b"\x00nothing here\x00")
    assert rmr.main(["x", str(src), str(dst), "itss", "itsc"]) == 1
    assert not dst.exists()
    assert rmr.main(["x", "--allow-none", str(src), str(dst), "itss", "itsc"]) == 0
    assert dst.read_bytes() == src.read_bytes()
    assert rmr.main(["x", "--keep-bare", str(src), str(dst), "itss", "itsc"]) == 2
