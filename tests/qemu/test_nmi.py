"""An NMI that nothing in the guest claims must end in bugcheck 0x80, on the screen too.

On a PC the chipset reports a hardware error this way, so it may be neither lost nor a hang.
QEMU's `inject-nmi` sends one to every processor at once. Run it on its own, with one
processor and with several (the ones that lose the race must not block the bugcheck):

    pytest tests/qemu/test_nmi.py --arch amd64-uefi --timeout 600
    VIBEOS_QEMU_SMP=4 pytest tests/qemu/test_nmi.py --arch amd64-uefi --timeout 600

The kmtest KeNmi covers the other half: a claimed NMI, after which the system runs on.
"""

from __future__ import annotations

import time
from collections import Counter
from pathlib import Path

from tests.qemu.vm import QemuVM

# The bugcheck code, and the first parameter for "no callback claimed it".
BUGCHECK = "*** BUGCHECK: 0x00000080 (0x00000000004f4454"


def _log(vm: QemuVM) -> str:
    return vm.live_log_path.read_text(errors="replace")


def _has_bugcheck_panel(ppm: Path) -> bool:
    """Whether the picture has bootvid's 640x480 bugcheck panel, with text on it.

    The panel is centred, and black around it where the display is larger.
    """
    _, size, _, pixels = ppm.read_bytes().split(b"\n", 3)
    width, height = map(int, size.split())
    colours = Counter(pixels[i : i + 3] for i in range(0, width * height * 3, 3))
    panel = 640 * 480
    return panel * 3 // 4 < colours[b"\x00\x00\x80"] < panel and len(colours) > 2


def test_unclaimed_nmi_is_a_bugcheck(vm: QemuVM, tmp_path: Path) -> None:
    assert BUGCHECK not in _log(vm)
    vm.qmp.execute("inject-nmi")

    deadline = time.monotonic() + 120
    while BUGCHECK not in _log(vm):
        assert time.monotonic() < deadline, f"no bugcheck; serial tail:\n{_log(vm)[-1500:]}"
        time.sleep(0.5)

    # The serial line comes first; the screen follows once the stacks have been printed.
    picture = tmp_path / "nmi.ppm"
    while not _has_bugcheck_panel(vm.screendump(picture)):
        assert time.monotonic() < deadline, f"no bugcheck screen, see {picture}"
        time.sleep(1)

    assert _log(vm).count("*** BUGCHECK:") == 1, "a second bugcheck followed the first"
