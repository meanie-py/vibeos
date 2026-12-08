#!/usr/bin/env python3
"""How much of msvcrt.dll's export table is Rust-backed, measured from the BINARIES.

THIS FILE IS NOW A FACADE. The tool is `tools/codegen msvcrt-export-coverage`
(vibeos_codegen::export_census), proven byte-identical against this file's last full
version (902c68ec086) on 16 worktrees' real builds, every mode; running this file execs it
with the same arguments. One deliberate divergence: when two spellings of a backing symbol
are both defined, the census now names the one the spec writes (the symbol the export
binds) instead of whichever a hash-ordered set yielded first.

WHY THIS IS A TOOL AND NOT A NUMBER IN A DOC
--------------------------------------------
`docs/engineering/rust-port-status.md` carries this figure in its summary table, and it
has been re-derived BY HAND three times (2026-07-14, 2026-07-26, 2026-08-07). Each time
it went stale within weeks — the last hand figure said 44% while the true value was 91%,
because eight waves landed in between and nobody re-ran the recipe that was written out
in prose beside it. A recipe you have to remember is a recipe that rots; this is the
command behind the rule.

WHAT IT MEASURES
----------------
For each export the DLL builds on the arch, which input of its REAL link line answers it:
the census (`tools/codegen export-census`), which reads the link line and asks `llvm-nm`
which of those inputs defines the backing symbol, in resolution order. Rust-backed means a
Rust archive answered (msvcrt-crt-rust, or the pseh-rust / setjmp-rust user builds named
ahead of ntdll's import library).

Excluded from the denominator: spec2def stubs (no body anywhere), DLL forwards (another
module answers), and `?`-mangled C++ (a separate lane). Imported means another DLL's import
library answers the name; `memmove` is that on purpose (field manual §9.65: LLVM folds a
byte-copy loop back into a call to itself), anything else there is a misbinding to fix.

This tool used to resolve on its own: the spec without `-arch=` filtering (i386's x87 and
port-I/O surface counted as amd64 "still C") and only msvcrt-crt-rust's archive counted as
Rust. Once no C was linked at all (2026-10-04) its "still C: 83" was entirely those two
errors, so it now asks the census instead of being a second resolver.

FLEET ISOLATION: reads THIS worktree's build-<arch> only, and hard-fails if it is missing
or older than the Rust sources (the census's own checks).

Usage:
    tools/codegen msvcrt-export-coverage [--arch amd64] [--list] [--dll msvcrt]
"""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent


def main() -> NoReturn:
    tool = ROOT / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "msvcrt-export-coverage", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
