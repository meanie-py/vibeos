"""Cached per-binary lint findings must equal recomputed ones, on a real build dir.

The binary rules memoize each binary's raw findings (vibeos-lint `BinaryContext::memo`,
keyed by the content of every extraction they read). This is the equivalence proof:
`VIBEOS_LINT_FINDINGS_CACHE=0` recomputes everything, and the cache, both while filling
and when hit, must reproduce it byte for byte. If a binary lint ever looks stale, run this
test, or the rule with the variable set to 0.
"""

import os
import subprocess
from pathlib import Path

import pytest

from tests.qemu.cli import rustlints

REPO = Path(__file__).resolve().parents[1]
MEMOIZED = ["scan_ud2", "scan_self_recursive", "scan_flex_array_panic", "scan_export_thunks"]


def _invoke(cache: str):
    def run(cmd):
        env = dict(os.environ, VIBEOS_LINT_FINDINGS_CACHE=cache)
        return subprocess.run(cmd, cwd=REPO, env=env, capture_output=True, text=True, timeout=2400)

    return run


# The build tree is live: inside `gate`, check-tooling runs while the same worktree's
# builds rewrite build-<arch> (batches 391 and 394, 2026-12-15: the ud2 offsets moved
# between the uncached and cached passes). So bracket the cached passes with a second
# uncached pass. If the two uncached passes disagree, the inputs moved mid-test and
# nothing was compared: try again, then skip and say so. Only a cached result that differs
# from a STABLE uncached result is a cache bug.
ATTEMPTS = 3


def _triple(cp: subprocess.CompletedProcess):
    return (cp.returncode, cp.stdout, cp.stderr)


# Four full passes of four rules over a whole build dir per attempt (about 90 s on a
# quiet host, but one three-pass run at fleet peak took 2,166 s), plus a possible
# vibeos-lint bootstrap.
@pytest.mark.timeout(7200)
def test_cached_binary_findings_equal_uncached():
    # A built tree, not just a build dir: `build --headers-only` (which `check` needs)
    # makes build-<arch> with no binaries, and every binary rule then dies FATAL.
    built = [a for a in ("amd64", "i386", "arm64") if (REPO / f"build-{a}/ntoskrnl").is_dir()]
    arch = next((a for a in built if (REPO / f"build-{a}/ntoskrnl/ntoskrnl.exe").is_file()), None)
    assert arch, "needs a built tree (ntoskrnl.exe): ./vibeos-cli build --arch amd64"
    names = [n for n in MEMOIZED if n in rustlints.binary_names(arch)]
    moved: list[str] = []
    for _ in range(ATTEMPTS):
        before = rustlints.run_binary(REPO, arch, names, _invoke("0"))
        filling = rustlints.run_binary(REPO, arch, names, _invoke("1"))
        hitting = rustlints.run_binary(REPO, arch, names, _invoke("1"))
        after = rustlints.run_binary(REPO, arch, names, _invoke("0"))
        for name in names:
            assert "FATAL" not in before[name].stderr, before[name].stderr
        moved = [n for n in names if _triple(before[n]) != _triple(after[n])]
        if moved:
            continue
        for name in names:
            expected = _triple(before[name])
            for run in (filling, hitting):
                assert _triple(run[name]) == expected, (
                    f"{arch} {name}: cached findings differ from uncached"
                )
        return
    pytest.skip(
        f"build-{arch} changed under every one of {ATTEMPTS} attempts (uncached passes "
        f"disagreed: {', '.join(moved)}); a concurrent build is rewriting it. Re-run on a "
        "quiet tree."
    )
