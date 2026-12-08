#!/usr/bin/env python3
"""For every export a DLL declares, say what actually backs it — Rust, C, or neither.

THIS FILE IS NOW A FACADE. The tool is `tools/codegen export-census`
(vibeos_codegen::export_census), proven byte-identical against this file's last full
version (902c68ec086) on 16 worktrees' real builds, every mode; running this file execs it
with the same arguments. Kept here: `parse_spec`, which tools/ucrt_tier2_refset.py
imports. One deliberate divergence: when two spellings of a backing symbol are both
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
import re
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent

# The arches a `-arch=` spec filter can name, and which build each one belongs to. spec2def
# resolves these; the list mirrors its own, and a name absent here is a spec typo rather than
# something to pass through silently.
ARCH_TAGS = {
    "i386": {"i386", "win32"},
    "amd64": {"x86_64", "win64"},
    "arm64": {"arm64", "win64"},
}

# Tags that are real spec2def arches but no build here. `arm` is 32-bit ARM, which this tree
# does not target; msvcrt.spec carries a full set of `-arch=arm` C++ ABI thunks for it.
# Listed rather than tolerated silently, because the alternative to naming them is accepting
# any tag at all — and a typo'd one would drop its export from every arch's census with
# nothing to notice.
UNBUILT_ARCH_TAGS = {"arm"}


def parse_spec(path: Path, arch: str) -> dict[str, tuple[str, str]]:
    """`export name -> (kind, backing symbol)` for one arch.

    Three things here are easy to get wrong, and each one silently inflates or deflates the
    census rather than failing:

      * `extern` is the ONLY directive whose export name and backing symbol differ —
        `@ extern _mbctype MSVCRT_mbctype`. For every other directive the trailing word, when
        present, is the implementation name and the leading word is the export.
      * the backing symbol comes AFTER the argument list: `@ cdecl time(ptr) MSVCRT_time`.
        A regex that stops at the first word finds `time`, does not find it in any archive,
        and files a real Rust export under "unresolved". That inflated one run by 22.
      * `-arch=` restricts a line to some builds. Ignoring it counts i386's whole x87 and
        port-IO surface against amd64, which inflated another run by 27.
    """
    exports: dict[str, tuple[str, str]] = {}
    for raw in path.read_text().splitlines():
        line = raw.split("#")[0].rstrip()
        m = re.match(
            r"^\s*(?:@|\d+)\s+(\S+)((?:\s+-\S+)*)\s+(\S+?)\s*(\(.*\))?(?:\s+(\S+))?\s*$", line
        )
        if not m:
            continue
        directive, flags, name, _args, second = m.groups()
        am = re.search(r"-arch=(\S+)", flags or "")
        if am:
            want = ARCH_TAGS[arch]
            tags = am.group(1).split(",")
            # spec2def accepts NEGATED tags — `-arch=!i386` is "every arch but i386" — and
            # msvcrt.spec uses them for the C++ ABI thunk families. Reading `!i386` as a
            # positive tag inverts the answer for that whole group.
            yes = {t for t in tags if not t.startswith("!")}
            no = {t[1:] for t in tags if t.startswith("!")}
            known = set().union(*ARCH_TAGS.values()) | UNBUILT_ARCH_TAGS
            unknown = (yes | no) - known
            if unknown:
                sys.exit(f"export_census: {path.name}: unknown -arch= tag(s) {sorted(unknown)}")
            if no & want:
                continue
            if yes and not (yes & want):
                continue
        backing = second or name
        kind = directive
        if "." in backing:
            kind = "forward"  # `kernel32.GetLogicalDrives` — the export table names another DLL
        exports[name] = (kind, backing)
    return exports


def main() -> NoReturn:
    tool = ROOT / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "export-census", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
