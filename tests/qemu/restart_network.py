"""VIBEOS_INSTALL_NIC: the installed disk boots with a network card that an NDIS driver runs.

QEMU's own default, the e1000, is driven by netstack itself. With any other card, the first boot
installs the driver after netstack has registered with NDIS, and every later boot starts the card
before it. So each boot after the first must bind the card and get an address.
"""

from __future__ import annotations

# What QEMU calls them. Each needs an NDIS driver on the install CD.
CARDS = frozenset({"rtl8139"})
_BOOT = "[FLDR] phase: system hive load begin"
_BOUND = "[NETSTACK] NDIS: bound adapter"
LEASE = "[NETSTACK] dhcp lease "


def check_card(card: str) -> None:
    """A name that isn't known here is an error: the default card would pass the install."""
    if card and card not in CARDS:
        raise ValueError(f"VIBEOS_INSTALL_NIC={card!r}: only {', '.join(sorted(CARDS))}, or unset")


def qemu_args(card: str) -> list[str]:
    check_card(card)
    return ["-nic", f"user,model={card}"] if card else []


def boots(serial: str) -> list[str]:
    return serial.split(_BOOT)[1:]


def has_address(serial: str) -> bool:
    """Whether the last boot has got one."""
    return any(LEASE in boot for boot in boots(serial)[-1:])


def problems(serial: str, expected: int) -> list[str]:
    """What is wrong with the network of the boots after the first, of `expected` boots in all."""
    seen = boots(serial)
    wrong = []
    if expected < 2 or len(seen) != expected:
        wrong.append(f"the network after a restart: {len(seen)} boots in the log, not {expected}")
    for n, boot in enumerate(seen[1:], 2):
        for marker, meaning in ((_BOUND, "netstack didn't bind it"), (LEASE, "it got no address")):
            if marker not in boot:
                lines = [ln.strip() for ln in boot.splitlines() if "[NETSTACK] NDIS" in ln]
                wrong.append(f"the network card in boot {n}: {meaning}\n" + "\n".join(lines[:10]))
                break
    return wrong


def verdict(card: str, wrong: list[str], expected: int) -> str:
    """One fixed line for whoever starts the install with a card and wants to see it was used."""
    return f"[install] network card {card}, {expected - 1} restarts: {'FAIL' if wrong else 'OK'}"
