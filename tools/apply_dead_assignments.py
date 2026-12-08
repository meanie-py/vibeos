#!/usr/bin/env python3
"""Remove the `unused_assignments` sites the C proves harmless (DEAD_INIT / DEAD_STORE /
LOST_CALL rows of a C_DEAD or C_NO_INIT verdict), guarded against raw borrows rustc cannot see.

The tool is native: `tools/codegen apply-dead-assignments` (vibeos_codegen::dead_assignments,
whose module doc holds the rules). Proven byte-identical against this file's last full
version (ea7f4d8e373) on stdout, stderr, exit code and the rewritten tree: 27,212 rows over
1,622 real sdk/lib/rust files (13,931 edits, 10,300 SKIPs), dry-run and writing, plus
`--skip`, OVERLAP and argument errors.

    tools/codegen rank-unused-assignments <full.log x3> --json > rank.json
    tools/codegen apply-dead-assignments rank.json [--dry-run] [--skip path:line ...]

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
        os.execv(str(tool), [str(tool), "apply-dead-assignments", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native tool {tool}: {error}") from error


if __name__ == "__main__":
    main()
