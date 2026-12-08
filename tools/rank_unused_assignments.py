#!/usr/bin/env python3
"""Rank rustc's `unused_assignments` sites by whether the C READ them.

The ranker is native: `tools/codegen rank-unused-assignments` (vibeos_codegen::rank_unused)
-- the tree-sitter C/C++ and Rust match and the structural C liveness. Proven
byte-identical against this file's last full version (163d04ece65) on stdout, stderr and
exit code, in snippet-relocation and receipt (exact) mode, on 87 real sites. One fix on the
way: the Python crashed in exact mode on the first warning (of any lint) whose path was
absolute, such as a generated `/tmp/vibeos/.../out/*.rs`.

    tools/codegen rank-unused-assignments <full.log x3> [--verdict V] [--crate C] [--json]

This file is a COMPATIBILITY FACADE: running it execs that command with the same arguments.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import NoReturn

REPO = Path(__file__).resolve().parent.parent


def main() -> NoReturn:
    tool = REPO / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "rank-unused-assignments", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native ranker {tool}: {error}") from error


if __name__ == "__main__":
    main()
