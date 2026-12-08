#!/usr/bin/env python3
"""Line out the Windows 10 export surface as dormant stubs, and rank what real programs need.

THIS FILE IS NOW A FACADE. The tool is `tools/codegen win10-surface` (vibeos_codegen::
win10_surface), proven byte-identical against this file's last full version (9d70b7c3353)
on every subcommand: stubs and forwards (dry run and --apply), gated,
forwards --check, verify, reference and gap. Running this file execs it with the same
arguments. Kept here: `module_specs` and `spec_rows`, which tools/stub_hits.py imports.

WHY THIS EXISTS
---------------
We report NT 5.2 and build exports for `DLL_EXPORT_VERSION=0x502`. Moving toward Win10 is
not a version-number change: a program built for Win10 fails on IMPORTS it cannot resolve,
and a version bump alone turns well-behaved programs' XP fallbacks into NULL calls. The work
is the export surface, and its size had only ever been guessed. This tool measures it from
two things that cannot drift: the export tables of a real Windows install, and our `.spec`s.

    reference   what a Windows install exports, per module we build (x64 System32, x86
                SysWOW64, kernel-mode from System32/drivers). Cached as JSON.
    stubs       write each module's missing names into its `.spec` as `@ stub` lines tagged
                `-version=0xA00+`, inside one generated block the tool owns and rewrites.
    verify      prove the block is dormant: spec2def's output at the tree's default version
                is byte-identical with and without it, and at 0xA00 it still generates.
    gap         rank what a corpus of real programs imports that we don't export.
    gated       for every row Windows exports that our spec gates behind a newer
                `-version`: is its body already LINKED into the built image (`--apply`
                exports it), imported from another DLL (a `forwards` provider), or absent?
                "absent" means absent from the IMAGE: a body in a static library the
                module links but nothing references yet is pulled in only by exporting it
                (ntoskrnl's RtlUTF8ToUnicodeN, in the utf8 crate via ntoskrnl_vista).

DORMANT ON PURPOSE
------------------
Every generated line is `-version=0xA00+`, so the shipping build (0x502) never sees one —
`verify` checks exactly that rather than trusting it. A stub only does something once a build
raises DLL_EXPORT_VERSION, and then it is a LOUD stub: spec2def's stub prints
`WARNING: calling stub X` and raises the noncontinuable EXCEPTION_WINE_STUB. So a program
that merely imports a name loads; one that calls it fails at the call, naming it. Nothing here
writes a body.

THE TIER IS "PRESENT IN THE REFERENCE", NOT "INTRODUCED IN WIN10"
-----------------------------------------------------------------
A name missing from our spec may be NT4-era and simply never declared by ReactOS. Nothing in
an export table dates it, so every generated line carries the same 0xA00 tier and the block
header names the reference build it was measured against.

WHAT IS LEFT OUT, AND SAID SO
-----------------------------
  * DATA exports (the RVA lands in a non-executable section): a code stub there is wrong, not
    dormant, so they are listed as comments for a human to give an `extern`.
  * Ordinal-only exports: no name to declare.
  * Forwarders become ordinary stubs; the Windows target rides along as a trailing comment
    (`# -> NTDLL.RtlFoo`) because it is the best hint for whoever implements it.
"""

from __future__ import annotations

import os
import re
import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
# The trees that build shipping modules. modules/ builds test DLLs. sdk/lib is IN: wdfldr.sys,
# the KMDF loader 227 driver packages import, builds from sdk/lib/drivers, and leaving it out
# reported it as a Windows module we do not build.
MODULE_TREES = ("dll", "win32ss", "ntoskrnl", "hal", "drivers", "base", "subsystems", "sdk/lib")


def module_specs(root: Path = ROOT) -> dict[str, list[Path]]:
    """{module file name (lower): [spec]} from every literal `spec2def(<name> <spec>)` call.

    Read from CMake rather than guessed from the spec's stem, because the stem lies for
    kernel modules (`ntoskrnl.exe` builds from `ntoskrnl.spec`, a driver's spec is often
    named for its directory) and the module name is what a Windows install calls it.
    """
    out: dict[str, list[Path]] = defaultdict(list)
    for top in MODULE_TREES:
        for cm in (root / top).rglob("CMakeLists.txt"):
            for m in re.finditer(r"\bspec2def\(\s*([^\s$)]+)\s+([^\s$)]+\.spec)", cm.read_text()):
                spec = (cm.parent / m.group(2)).resolve()
                # hal and win32k declare their module twice (per-arch CMake branches).
                if spec.is_file() and spec not in out[m.group(1).lower()]:
                    out[m.group(1).lower()].append(spec)
    # A module built through a CMake function has no literal call to find
    # (d3dcompiler_47 is `add_d3dcompiler_target(47)`, and gap reported it missing):
    # a directory whose CMakeLists has no spec2def of its own but sits beside
    # `<dir>.spec` builds `<dir>.dll`.
    known = {p for specs in out.values() for p in specs}
    for top in MODULE_TREES:
        for cm in (root / top).rglob("CMakeLists.txt"):
            spec = (cm.parent / f"{cm.parent.name}.spec").resolve()
            if spec.is_file() and spec not in known and "spec2def" not in cm.read_text():
                out[f"{cm.parent.name.lower()}.dll"].append(spec)
    return dict(out)


@dataclass
class SpecRow:
    kind: str  # stdcall / cdecl / stub / ...
    opts: list[str]
    name: str
    args: str  # "(ptr long)" or ""
    target: str  # forward target, or ""


def spec_rows(text: str) -> dict[str, list[SpecRow]]:
    """{name: every row declaring it}, from spec text (comments stripped)."""
    out: dict[str, list[SpecRow]] = defaultdict(list)
    for line in text.splitlines():
        toks = line.split("#", 1)[0].split()
        if len(toks) < 3 or not (toks[0] == "@" or toks[0].isdigit()):
            continue
        kind, rest = toks[1], toks[2:]
        opts = []
        while rest and rest[0].startswith("-"):
            opts.append(rest.pop(0))
        if not rest:
            continue
        m = re.match(r"([^(\s]+)(\([^)]*\))?", " ".join(rest))
        if not m:
            continue
        after = " ".join(rest)[m.end() :].split()
        out[m.group(1)].append(
            SpecRow(kind, opts, m.group(1), m.group(2) or "", after[0] if after else "")
        )
    return out


def main() -> NoReturn:
    tool = ROOT / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "win10-surface", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
