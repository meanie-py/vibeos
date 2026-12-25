"""OVMF's saved settings, written into its variable store before the first boot."""

import struct
import uuid
from pathlib import Path

_STORE = uuid.UUID("aaf32c78-947b-439a-a180-2e144ec37792")  # authenticated variables
_PLATFORM = uuid.UUID("7235c51c-0c80-4cab-87ac-3b084a6304b1")
_VARIABLE = 0x55AA
_HEADER = 60


def set_resolution(store: Path, width: int, height: int) -> None:
    """The display resolution that OVMF's own setup screen would save.

    QEMU's `VGA.xres` can't ask for 4K: it reaches the firmware through the monitor's EDID,
    whose timing field is too small for that many pixels at 75 Hz."""
    data = bytearray(store.read_bytes())
    start = struct.unpack_from("<H", data, 48)[0]
    assert data[40:44] == b"_FVH" and data[start : start + 16] == _STORE.bytes_le, (
        f"{store} is no store of authenticated UEFI variables"
    )
    at = start + 28
    while struct.unpack_from("<H", data, at)[0] == _VARIABLE:
        name, value = struct.unpack_from("<II", data, at + 36)
        at += (_HEADER + name + value + 3) & ~3
    name = "PlatformConfig\0".encode("utf-16le")
    value = struct.pack("<II", width, height)
    header = struct.pack("<HBBI", _VARIABLE, 0x3F, 0, 0x3)  # added; non-volatile, boot services
    header += bytes(8 + 16 + 4) + struct.pack("<II", len(name), len(value)) + _PLATFORM.bytes_le
    record = header + name + value
    assert set(data[at : at + len(record)]) == {0xFF}, f"{store}: no free space at {at:#x}"
    data[at : at + len(record)] = record
    store.write_bytes(data)
