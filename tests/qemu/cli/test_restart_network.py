"""restart_network: every boot after the first must bind the card and get an address."""

from __future__ import annotations

import pytest

from tests.qemu import restart_network as net

_BOOT = "[FLDR] phase: system hive load begin\n"
_GOOD = " [NETSTACK] NDIS: bound adapter MAC 52\n [NETSTACK] dhcp lease 10.0.2.15 on adapter 0\n"


def test_an_address_after_each_restart_passes() -> None:
    assert net.problems(_BOOT + (_BOOT + _GOOD) * 2, 3) == []


@pytest.mark.parametrize(
    ("serial", "expected", "says"),
    [
        (_BOOT + _GOOD, 3, "1 boots in the log, not 3"),
        (_BOOT + _GOOD, 1, "1 boots in the log, not 1"),
        ("", 3, "0 boots in the log, not 3"),
        ((_BOOT + _GOOD) * 2 + _BOOT, 3, "boot 3: netstack didn't bind it"),
        ((_BOOT + _GOOD) * 2 + _BOOT + _GOOD.split("\n")[0], 3, "boot 3: it got no address"),
    ],
)
def test_what_is_missing_fails(serial: str, expected: int, says: str) -> None:
    wrong = net.problems(serial, expected)
    assert len(wrong) == 1 and says in wrong[0]
    assert net.verdict("rtl8139", wrong, 3) == "[install] network card rtl8139, 2 restarts: FAIL"


def test_the_last_boot_is_the_one_that_needs_an_address() -> None:
    assert net.has_address(_BOOT + _BOOT + _GOOD)
    assert not net.has_address(_BOOT + _GOOD + _BOOT)
    assert not net.has_address("")


def test_a_card_nobody_knows_is_an_error() -> None:
    with pytest.raises(ValueError, match="rtl8193"):
        net.qemu_args("rtl8193")
    assert net.qemu_args("") == []
    assert net.qemu_args("rtl8139") == ["-nic", "user,model=rtl8139"]
