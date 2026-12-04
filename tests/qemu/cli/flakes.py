"""Flake signatures and `vibeos-cli flake-report` -- which failures are FLAKES, ranked.

Two questions a pass/fail tally cannot answer, and both have cost us:

  * WHICH failure is this? The durable ledger recorded verdict + classification
    and nothing else, so "arm64 HANG_TIMEOUT" pooled a GIC wedge with a WoW64
    stall, and naming the flake meant scraping run dirs under /tmp -- which a
    reboot deletes. `boot_signature`/`conformance_signatures` reduce a failure to
    a stable cluster key that goes INTO the ledger row, so the row alone names
    it after the artifacts are gone.

  * Is it a flake at all? A deterministic fault with a variable observable looks
    exactly like a flake in a tally, and a lane iterating on an uncommitted tree
    looks like a flaky commit. The grade therefore comes from one definition:
    the SAME signature at the SAME commit on the SAME arch, on a CLEAN tree, both
    present and absent across runs. Everything else is reported as what it is --
    deterministic at that commit, a single sample, or dirty and ungradeable.

A run-level failure reported per item manufactures N findings from one event
(95 kmtests "never launched" in one round is one lost boot, not 95 flakes), so
any transition shared by several unrelated items in one round collapses to a
single `mass:` signature. The tell is the shared constant.
"""

from __future__ import annotations

import time
from pathlib import Path

FARM_DIR = Path.home() / "vibeos-flake-farm"
PRESERVED = FARM_DIR / "fails" / "auto"
CONF_ROUNDS = FARM_DIR / "conformance.jsonl"


def _native_signature(operation, **arguments):
    from tools import qemu_infra_compat as native

    return native.call("cli_report_" + operation, arguments)


def norm(s: str, width: int = 70) -> str:
    return _native_signature("norm", text=s, width=width)


def _pc_symbol(line: str) -> str | None:
    return _native_signature("pc_symbol", line=line)


def boot_signature(boot: dict) -> str:
    return _native_signature("boot_signature", boot=boot)


def run_signature(summary: dict) -> str | None:
    return _native_signature("run_signature", summary=summary)


def conformance_signatures(rec: dict) -> list[str]:
    """One conformance round -> its distinct failure signatures (empty when clean).
    Native (`cli_report.rs`), shared with the native controller host."""
    return _native_signature("conformance_signatures", record=rec)


# --------------------------------------------------------------------------- report
#
# Sampling, grading and the report itself are native (`vibeos-test/src/flake_report.rs`,
# which explains what a sample SEES and why). These are the facades `python -m
# tests.qemu.cli` and the tests call; the paths stay module globals so tests can point
# them at fixtures.


def _ledger_path(repo: Path) -> Path:
    from . import cachecfg

    return cachecfg.vibeos_root(repo) / "vibeos-ledger.jsonl"


def collect(repo: Path, since: float) -> list[dict]:
    """Every smoke and conformance run since `since`, as samples."""
    return _native_signature(
        "flake_collect",
        ledger=_ledger_path(repo),
        preserved=PRESERVED,
        conf_rounds=CONF_ROUNDS,
        since=since,
    )


def grade(samples: list[dict]) -> list[dict]:
    """Per (source, arch, signature): FLAKE, DETERMINISTIC or UNGRADED."""
    return _native_signature("flake_grade", samples=samples)


def flake_report(args, repo: Path) -> int:
    """`vibeos-cli flake-report` -- the fleet's failures clustered by signature and graded."""
    days = float(getattr(args, "days", 14) or 14)
    samples = collect(repo, time.time() - days * 86400)
    print(
        _native_signature(
            "flake_render",
            samples=samples,
            rows=grade(samples),
            days=days,
            arch=getattr(args, "arch", None),
            source=getattr(args, "source", "all") or "all",
            min=int(getattr(args, "min", 2)),
            json=bool(getattr(args, "json", False)),
        ),
        end="",
    )
    return 0
