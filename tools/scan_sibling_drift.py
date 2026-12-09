#!/usr/bin/env python3
"""Find near-identical sibling functions in sdk/lib/rust that diverge on one line.

THIS FILE IS NOW A FACADE. The tool is `tools/codegen scan-sibling-drift`
(vibeos_codegen::sibling_drift), proven byte-identical against this file's last full
version (e301ad925b4) on 16 worktrees' sdk/lib/rust, every mode; running this file execs
it with the same arguments (cwd, and so the `--root .` default, is kept). One fix: a
`keyword:` reason is listed once per finding, not once per diff opcode that carried it.

No oracle needed: this does not compare against upstream ReactOS. It looks for pairs
of Rust functions in the SAME FILE whose names are conventionally paired (Shared/
Exclusive, Acquire/Release, Nt<X>/Zw<X>, <X>/<X>Ex), or that are textually identical
twins gated on different `#[cfg(target_arch = ...)]` / `#[cfg(target_pointer_width =
...)]` attributes, or that are two loop constructs adjacent inside one function.
A/W (ANSI/wide) and Get/Set pairs were tried and dropped -- see the report for why.
It normalises each pair's bodies (so the pair's own names and the token that
legitimately differs between them collapse to a placeholder) and reports the
residual diff. A residual diff on an otherwise-identical body is exactly the shape
of bug this tool exists to find: a guard, a variable, or a call argument that is
present on one side and not the other for no principled reason.

This is a heuristic source scanner, not a Rust parser. It is deliberately tuned to
produce few, high-confidence candidates rather than exhaustive coverage -- see
docs/engineering/active-lanes/sibling-drift-findings.md for the false-positive
classes and the hand-verified results.

Usage:
    tools/codegen scan-sibling-drift [--root DIR] [--top N] [--min-lines N] [--json] [-v]

Read-only: never writes, never touches git, never builds anything.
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
        os.execv(str(tool), [str(tool), "scan-sibling-drift", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
