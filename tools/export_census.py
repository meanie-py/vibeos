#!/usr/bin/env python3
"""For every export a DLL declares, say what actually backs it — Rust, C, or neither.

THIS FILE IS NOW A FACADE. The tool is `tools/codegen export-census`
(vibeos_codegen::export_census), proven byte-identical against this file's last full
version (902c68ec086) on 16 worktrees' real builds, every mode; running this file execs it
with the same arguments. Its last importer (`parse_spec`, for tools/ucrt_tier2_refset.py)
went native with `tools/codegen ucrt-refset`, so nothing but the exec is left. One
deliberate divergence: when two spellings of a backing symbol are both
defined, the census now names the one the spec writes (the symbol the export binds)
instead of whichever a hash-ordered set yielded first.

WHY THIS EXISTS
---------------
"How far along is msvcrt?" was answered from prose for months, and the prose was wrong twice
in two days. Once because the headline counted only the Wine-derived `.c` and quietly skipped
`reactos/`, and once because the build tree was three days stale, so three landed waves still
read as C. Both times the claim was confident and specific and nobody could see the error
without redoing the measurement by hand — which is the definition of a missing tool.

So: no prose, no allowlist, no source scanning. The `.spec` says what the DLL exports; the
build tree says who defines each symbol; the linker's own command line says in what ORDER it
would pick. Everything else is derived.

WHAT "BACKS AN EXPORT" MEANS
----------------------------
Link order, and nothing else:

  1. the MODULE's own objects (`CMakeFiles/<name>.dir/*.obj`) — always linked, never
     lazily, so they win outright. This is where the `va_start` trampolines live: stable Rust
     cannot define a C-variadic function, so those shells are C on purpose and forever.
  2. any archive inside `--whole-archive` — every member is linked whether referenced or
     not, so it beats every lazy archive after it. This is how the Rust cohab wins.
  3. the remaining archives, in command-line order, each pulled member-by-member and only
     to satisfy a still-undefined symbol.

A cohab flip is exactly "the Rust archive got to a name before msvcrt_static did", and
`--allow-multiple-definition` means the loser is silent. That silence is the whole reason to
ask the binaries instead of the sources.

WHAT IS NOT A PORT CANDIDATE
----------------------------
Four buckets are counted separately because reporting them as "still C" overstates the work
left, and folding them into "done" overstates the progress:

  * `stub`   — spec2def generates a body that returns failure. There is no implementation
               in any language to port.
  * `forward`— `@ cdecl __threadid() kernel32.GetCurrentThreadId`. The export table names
               another DLL; no code is emitted here at all.
  * a module object — the `...` trampolines above.
  * an archive that is not this module's own C — `libcrtmath.a`, `libdbgrpt.a`. Real code
               and real port candidates, but they belong to a DIFFERENT lane with a
               different set of consumers. An IMPORT library lands here too and is not a
               port candidate at all: msvcrt's `memmove` resolves through `libntdll.a`, so
               the DLL's exported `memmove` is a six-byte `jmp *__imp_memmove` into
               ntdll.dll — where it is already Rust.

STALENESS
---------
A census computed from an old build tree is not a weaker answer, it is a wrong one that looks
identical to a right one. If any workspace `.rs` is newer than the DLL, this exits non-zero
and tells you to rebuild rather than printing numbers.

USAGE
    tools/codegen export-census --module msvcrt --arch amd64
    tools/codegen export-census --module msvcrt --arch amd64 --detail C   # the still-C ones
    tools/codegen export-census --module msvcrt --arch all --json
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
        os.execv(str(tool), [str(tool), "export-census", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
