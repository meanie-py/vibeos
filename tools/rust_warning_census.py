#!/usr/bin/env python3
"""Census of the rustc warnings a build emitted, sorted by whether they can be a BUG.

The census is native: `tools/codegen warning-census` (vibeos_codegen::warning_census) --
tiers, build-dir and artifact-store reads, `--lint` toolchain checks, `--json`. Proven
byte-identical against this file's last full version (40c69f8b351) on stdout, stderr and
exit code across logs, build dirs, the stale refusal, the store diagnostics read and
`--json`.

    tools/codegen warning-census build-i386 build-amd64 build-arm64 --recheck-store-hits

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
        os.execv(str(tool), [str(tool), "warning-census", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native census {tool}: {error}") from error


if __name__ == "__main__":
    main()
