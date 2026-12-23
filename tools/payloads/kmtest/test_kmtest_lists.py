"""Every name in kmtest-tests-<arch>.txt must be a test kmtest actually has on that arch.

The lists are hand-maintained, and were seeded by copying amd64's. A name the arch's
testlist.c compiles out makes kmtest fail the lookup (support.c: error 0x7b) and the
sweep records a NO-END row that reads like a crash -- RtlCaptureContextKM/UM sat on the
i386 and arm64 lists, and HalPortIo on arm64's, that way until 2026-10-09.

And the reverse: every test kmtest has must be on the list, or in NOT_SWEPT with the reason.
HalDmaExports was built into the driver and on no list, so the sweep that was meant to prove
a fix came back green without running it (2026-12-22).
"""
from __future__ import annotations

import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
TESTLISTS = (
    ROOT / "modules/rostests/kmtests/kmtest_drv/testlist.c",
    ROOT / "modules/rostests/kmtests/kmtest/testlist.c",
)
ARCH_MACROS = {"i386": {"_M_IX86"}, "amd64": {"_M_AMD64"}, "arm64": {"_M_ARM64"}}

# Built tests that no sweep runs, and why. A name may carry an arch: "RtlException@i386".
NOT_SWEPT = {
    "ObTypeClean": "half of ObType, which is swept: only removes what ObTypeNoClean left",
    "ObTypeNoClean": "half of ObType, which is swept: leaves its object types behind",
    "FltMgrLoad": "never run here: ReactOS marks it unfinished, untested and crashing",
    "FltMgrReg": "never run here: ReactOS marks it unfinished, untested and crashing",
    "ExHardErrorInteractive": "waits for a person to answer the message boxes",
    "KeProcessor": "times KeStallExecutionProcessor and checks nothing",
    "KernelType": "an example: prints the kernel type and checks nothing",
    "IoPnpEventStorm": "a soak, run by the kmtest-pnpstorm payload",
    "IoPnpEventStormPaced": "a soak, run by the kmtest-pnpstorm payload",
    "RtlException@i386": "a compiler limit loses its results; kmtest-tests-i386.txt has the detail",
}
_ENTRY = re.compile(r'^\s*\{\s*"([^"]+)"\s*,')


def _cond_value(cond: str, defined: set[str]) -> bool:
    """Evaluate the only conditional shapes testlist.c uses; refuse anything else."""
    cond = cond.strip()
    if m := re.fullmatch(r"#ifdef\s+(\w+)", cond):
        return m.group(1) in defined
    if m := re.fullmatch(r"#ifndef\s+(\w+)", cond):
        return m.group(1) not in defined
    if m := re.fullmatch(r"#if\s+(.+)", cond):
        terms = [t.strip() for t in m.group(1).split("||")]
        if all(re.fullmatch(r"defined\s*\(\s*\w+\s*\)", t) for t in terms):
            return any(re.search(r"\((\w+)\)", t.replace(" ", "")).group(1) in defined for t in terms)
    raise ValueError(f"testlist.c conditional this check cannot evaluate: {cond!r}")


def built_tests(arch: str) -> set[str]:
    defined = ARCH_MACROS[arch]
    names: set[str] = set()
    for path in TESTLISTS:
        stack: list[bool] = []
        for line in path.read_text().splitlines():
            s = line.strip()
            if s.startswith(("#if", "#ifdef", "#ifndef")):
                stack.append(_cond_value(s, defined))
            elif s.startswith("#else"):
                stack[-1] = not stack[-1]
            elif s.startswith("#endif"):
                stack.pop()
            elif all(stack) and (m := _ENTRY.match(line)):
                names.add(m.group(1))
    return names


def listed(arch: str) -> list[str]:
    path = ROOT / f"tools/payloads/kmtest/kmtest-tests-{arch}.txt"
    return [ln.strip() for ln in path.read_text().splitlines() if ln.strip() and not ln.startswith("#")]


@pytest.mark.parametrize("arch", sorted(ARCH_MACROS))
def test_every_listed_test_is_built_for_the_arch(arch: str) -> None:
    # A leading "-" only hides a test from kmtest's own list: it runs by its plain name.
    built = built_tests(arch)
    missing = sorted(set(listed(arch)) - built - {name.removeprefix("-") for name in built})
    assert not missing, f"{arch} list names tests kmtest does not build there: {missing}"


def exempt(arch: str) -> set[str]:
    return {n.split("@")[0] for n in NOT_SWEPT if "@" not in n or n.endswith(f"@{arch}")}


@pytest.mark.parametrize("arch", sorted(ARCH_MACROS))
def test_every_built_test_is_swept_or_exempt(arch: str) -> None:
    built = {name.removeprefix("-") for name in built_tests(arch)}
    swept = {name.removeprefix("-") for name in listed(arch)}
    unrun = sorted(built - swept - exempt(arch))
    assert not unrun, (
        f"no {arch} sweep runs {unrun}: add them to kmtest-tests-{arch}.txt, "
        "or to NOT_SWEPT here with the reason"
    )
    stale = sorted(exempt(arch) & swept) + sorted(exempt(arch) - built)
    assert not stale, f"NOT_SWEPT names tests that {arch} sweeps or does not build: {stale}"


@pytest.mark.parametrize("arch", sorted(ARCH_MACROS))
def test_every_swept_test_has_a_row_in_the_gates_baseline(arch: str) -> None:
    # The gate boots two CPUs and compares with kmtest-smp2.txt. A test without a row there is
    # only a "new pass", and nothing notices when it breaks. Nine landed that way on 2026-12-22,
    # with rows in kmtest.txt (one CPU) alone.
    text = (ROOT / f"tools/conformance-baseline/{arch}/kmtest-smp2.txt").read_text()
    rows = {ln.split()[0] for ln in text.splitlines() if ln.strip() and not ln.startswith(("#", " "))}
    missing = sorted(set(listed(arch)) - rows)
    assert not missing, f"no row in {arch}/kmtest-smp2.txt for {missing}: the gate doesn't grade them"


def test_parser_sees_the_arch_gated_entries() -> None:
    # Guards the parser itself: if it stopped honouring #ifdef, the check above would
    # pass vacuously on every arch.
    assert "RtlCaptureContextKM" in built_tests("amd64")
    assert "RtlCaptureContextKM" not in built_tests("arm64")
    assert "HalPortIo" in built_tests("i386")
    assert "HalPortIo" not in built_tests("arm64")
