#!/usr/bin/env python3
"""Tree-wide translation status: how much C the OS still COMPILES, by surface.

NATIVE SINCE 2026-12-08: `tools/codegen port-audit` (vibeos_codegen::port_audit) is the
implementation; this module is a COMPATIBILITY FACADE. Running it execs the native
command with the same arguments, and `compiled_sources()` stays importable for
upstream_triage.py by asking the native tool (`--sources-json`), so there is one model.
The rationale below describes the native tool.

WHY THIS EXISTS
---------------
`rust-port-status.md` is the single source of truth for Rust-vs-C coverage, and its
headline ledger is prose: per-surface claims a human wrote after a hand audit. It was
re-measured on 2026-07-03 and not again, so by the time anyone read it the numbers were
twelve weeks old and there was no command to refresh them. That is the same shape the
repo has been bitten by repeatedly — a number that lived in a message or a document
instead of in a tool, re-derived from scratch by whoever looked next and landing
somewhere different each time.

So this computes the ledger instead of asserting it.

THE ORACLE IS THE LINK, NOT THE SOURCE TREE
-------------------------------------------
Convention here is that a translated `.c` is never deleted: it is commented out of its
CMakeLists (`# replaced by Rust`) and left on disk as dead source while `#[no_mangle]`
Rust takes the symbol. So `find -name '*.c' | wc -l` answers a question nobody asked.
Reading CMakeLists for commented-out entries is not much better: it parses a comment,
misses `if(ARCH)` guards, and cannot see a file dropped by a variable.

The ninja graph knows exactly which translation units the build compiles, after every
conditional. A source is LIVE if some arch's graph has a compile edge for it, and
OUT-OF-BUILD otherwise. Both halves are reported, because their ratio is the coverage
number and neither alone is meaningful.

THREE ARCHES, UNIONED
---------------------
i386, amd64 and arm64 do not compile the same set: `hal/halx86/` is i386+amd64, the
arm64 board support is arm64-only, and a file live on ONE arch is live C. Taking the
union is therefore not a convenience, it is the definition. It also makes the tool
refuse to run on a partial set of build dirs rather than quietly report a smaller tree
as more translated than it is.

WHAT "OUT OF BUILD" DOES AND DOES NOT MEAN
------------------------------------------
It means the link does not contain it. It does NOT mean "translated to Rust" — upstream
ReactOS carries `.c` this port never built (an unreferenced sample, a driver for a
device we do not enable), and those land in the same bucket as a cohab flip. So the
out-of-build figure alone is an UPPER BOUND on progress, and reporting it as coverage
would be the tree's favourite error: a predicate that is TRUE carrying a label that is
FALSE.

The `Rust twin` column is what narrows it. A file counts as twinned when its module
directory (or a parent, up to three levels) has a crate of that name in
`sdk/lib/rust/`, which is the naming the cohab flip actually uses — `cdfs` -> `cdfs-rust`,
`basesrv` -> `basesrv-cargo`. That is still a statement about the MODULE and not about
the individual file, so it too is an upper bound; it is simply a much tighter one, and
the gap between the two columns is exactly the C that left the build with nothing in
Rust standing behind it. At the time of writing that gap is 8% of the out-of-build core,
and it is mostly code this port never compiled: `drivers/bus/acpi_new/uacpi`, the
unbuilt DirectX cluster, and freeldr's i386/pc arch on a UEFI-only boot.

For a claim about a specific export, ask `export_census.py`; for whether a flip actually
took at the symbol level, ask `verify_cohab_coverage.py`, which reads object files.

WHAT COUNTS AS CORE
-------------------
Owner's definition (2026-09-25): core is the base Windows XP/Vista OS -- the kernel,
HAL, drivers, the in-box DLLs, services, shell and control panel, everything a user
expects out of the box. PROVENANCE DOES NOT DECIDE IT. Wine-derived code is ours: once
imported it is translated like everything else, so ole32 and msvcrt are core exactly as
kernel32 is. An earlier cut of this tool excluded Wine as "a separate tier", which hid
876,000 live lines of core DLLs from the core number and made the OS look 60% done when
the honest answer was about half that.

What does come out, each with a source of truth that is not this file:

  * VENDORED trees (`vendor.yaml` `trees:`) -- third-party libraries we keep in C and
    bump as versioned dependencies (ACPICA, FreeType, Mesa, ...). Not ours to translate.
  * APPLICATIONS -- calc, mspaint, regedit. Ours and shipped, reported in their own
    table with the same columns, never folded into the core headline.
  * TESTS and HOST TOOLS -- never ship.

Provenance is still REPORTED (the `Wine` column), because it predicts cost: a Wine
module has an upstream to diff against and a winetest suite to grade it.

Everything else is classified by path, and `--check` FAILS on a compiled directory that
matches no rule. That is deliberate: a new top-level area must be classified before it
can pass, the same ratchet `vendored.py --check` applies to a new vendor drop. A silent
default is how 53,679 lines of Mesa sat in the core bucket unnoticed: `--suspects` could
not see it, because that scan matches CORPORATE copyright holders and Mesa's headers
name Brian Paul, and `dll/opengl` is not one of vendor.yaml's three containers either.
This ratchet asks a different question -- what does the LINK contain -- and caught what
a copyright grep structurally cannot. It only sees UNCLASSIFIED top-level areas,
though: third-party code nested inside a classified directory passes silently.

LINES OF C ARE NOT LINES OF RUST
--------------------------------
Every column above counts C. The Rust that replaced it is roughly twice as long
(explicit casts, unsafe blocks, bindgen-shaped FFI, no macros doing the work), so
"3M lines of Rust" and "1.4M lines of C covered" describe the same progress. The
`--rust` inventory reports the Rust side separately and splits out generated bindings
and host test harnesses, which are neither translation nor shipped code.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path
from typing import NoReturn

REPO = Path(__file__).resolve().parents[1]
ARCHES = ("i386", "amd64", "arm64")
TOOL = REPO / "tools" / "codegen"


class PortAuditError(RuntimeError):
    """A measurement that cannot be trusted is not reported as a smaller number."""


def compiled_sources(repo: Path = REPO, arches=ARCHES) -> dict[str, set[str]]:
    """Repo-relative sources with a compile edge, per arch (from the native tool)."""
    proc = subprocess.run(
        [str(TOOL), "port-audit", "--root", str(repo), "--sources-json"],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise PortAuditError(proc.stderr.strip().removeprefix("port_audit: "))
    return {a: set(v) for a, v in json.loads(proc.stdout).items() if a in arches}


def main() -> NoReturn:
    try:
        os.execv(str(TOOL), [str(TOOL), "port-audit", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native port-audit {TOOL}: {error}") from error


if __name__ == "__main__":
    main()
