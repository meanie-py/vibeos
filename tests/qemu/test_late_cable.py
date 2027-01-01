"""A network cable plugged in only after the boot: that adapter gets its address too.

Two NICs, as in test_multinic.py; the first has no link until the desktop is up:

    late   e1000 (8086:100E), which netstack drives itself     10.0.3.0/24  adapter 0
    ndis   e1000-82544gc (8086:100C), through the NDIS miniport 10.0.2.0/24  adapter 1

Run it on its own (it sets VIBEOS_QEMU_EXTRA_ARGS for the session's boot):

    pytest tests/qemu/test_late_cable.py --arch amd64-uefi --timeout 900

netstack leases by itself; the DHCP service (dhcpcsvc) adds an adapter to its list once that
has a link. It once took an Ethernet adapter without one as well, dropped it at the next
round and took it again, every three seconds: `count == 0` before the cable is that test.
"""

from __future__ import annotations

import os
import time

from tests.qemu.vm import QemuVM

# Read by vm.py when the session's VM launches, which is after collection.
os.environ["VIBEOS_QEMU_EXTRA_ARGS"] = (
    "-nic user,id=late,net=10.0.3.0/24,model=e1000 -nic user,id=ndis,model=e1000-82544gc"
)

LEASE_LATE = "[NETSTACK] dhcp lease 10.0.3.15 on adapter 0"
LEASE_NDIS = "[NETSTACK] dhcp lease 10.0.2.15 on adapter 1"
SERVICE_TAKES = "DHCPCSVC: Adapter Name: ["
#: Two rounds of the service's discovery thread (3 s each) and some room
ROUNDS = 10.0

_start = QemuVM.start


def _start_without_cable(self: QemuVM) -> None:
    _start(self)
    if "id=late" not in os.environ["VIBEOS_QEMU_EXTRA_ARGS"]:
        return  # collected together with another test that brings its own cards
    self.qmp.execute("set_link", name="late", up=False)


QemuVM.start = _start_without_cable


def _count(vm: QemuVM, marker: str) -> int:
    try:
        return vm.live_log_path.read_text(errors="replace").count(marker)
    except OSError:
        return vm._boot_output.count(marker)


def _wait(vm: QemuVM, marker: str, count: int, timeout: float) -> float:
    began = time.monotonic()
    while time.monotonic() < began + timeout:
        if _count(vm, marker) >= count:
            return time.monotonic() - began
        time.sleep(0.2)
    raise AssertionError(f"{marker!r} (x{count}) never appeared; seen {_count(vm, marker)}")


def test_cable_after_boot(vm: QemuVM) -> None:
    _wait(vm, LEASE_NDIS, 1, 180)
    _wait(vm, SERVICE_TAKES, 1, 60)
    time.sleep(ROUNDS)
    assert _count(vm, LEASE_LATE) == 0, "a lease without a cable: the link was never down"
    taken = _count(vm, SERVICE_TAKES)
    assert taken == 1, f"the DHCP service took an adapter {taken} times; only one has a link"

    vm.qmp.execute("set_link", name="late", up=True)
    leased = _wait(vm, LEASE_LATE, 1, 120)
    listed = _wait(vm, SERVICE_TAKES, taken + 1, 60)
    print(f"\n[late cable] lease after {leased:.1f} s, in the service's list {listed:.1f} s later")
    time.sleep(ROUNDS)
    assert _count(vm, SERVICE_TAKES) == taken + 1, "dropped, and taken again"
