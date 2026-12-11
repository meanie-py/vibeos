#!/usr/bin/env python3
"""Rename a bitfield constructor's parameter that a glob-imported `const` would capture.

bindgen's `pub fn new_bitfield_1(WaitAny: UINT, ..)` and its body's `let WaitAny: u32 = ..`
are PATTERNS. With the island's `pub use ntdll_sys::nt::*` in scope, ntdll-sys's
`pub const WaitAny: _WAIT_TYPE` (a KWAIT_TYPE enumerator) turned both into a match against
that constant: E0005 "refutable pattern" in the island itself, on wine-11.23's d3dkmthk.h
(D3DKMT_WAITFORSYNCHRONIZATIONOBJECTFROMCPU's `WaitAny : 1` bitfield).

Only a parameter whose name IS a `pub const` -- in the island, or in a `-sys` bindgen file
it may glob -- is renamed (`WaitAny` -> `WaitAny_`), so every other island stays
byte-identical on regeneration. Callers pass arguments positionally; nothing else changes.

usage: bindgen_bitfield_ctor_params.py ISLAND.rs [CONST_SOURCE.rs ...]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

_CTOR = re.compile(r"^(\s*)pub fn new_bitfield_\d+\(([^)]*)\)[^{]*\{\n", re.M)
_CONST = re.compile(r"^\s*pub const (\w+)\s*:", re.M)


def const_names(texts: list[str]) -> set[str]:
    return {n for t in texts for n in _CONST.findall(t)}


def rename(island: str, consts: set[str]) -> tuple[str, list[str]]:
    out: list[str] = []
    renamed: list[str] = []
    pos = 0
    for m in _CTOR.finditer(island):
        params = re.findall(r"(\w+)\s*:", m.group(2))
        hit = [p for p in params if p in consts]
        if not hit:
            continue
        # The constructor ends at the first line indented like its `pub fn` that closes it.
        end = island.index(f"\n{m.group(1)}}}\n", m.end()) + len(m.group(1)) + 3
        body = island[m.start() : end]
        for p in hit:
            body = re.sub(rf"\b{re.escape(p)}\b", f"{p}_", body)
        out.append(island[pos : m.start()])
        out.append(body)
        pos = end
        renamed += hit
    out.append(island[pos:])
    return "".join(out), renamed


def main(argv: list[str]) -> int:
    island_path = Path(argv[1])
    island = island_path.read_text()
    consts = const_names([island] + [Path(p).read_text(errors="replace") for p in argv[2:]])
    new, renamed = rename(island, consts)
    if new != island:
        island_path.write_text(new)
        print(f"bitfield ctor params renamed past a glob const: {', '.join(sorted(set(renamed)))}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
