"""Controls for the export_census and msvcrt_export_coverage facades.

Both tools are native now (`tools/codegen export-census` / `msvcrt-export-coverage`,
vibeos_codegen::export_census), and their controls moved with them: every case there is a
wrong number the census once printed (22 Rust exports filed unresolved, 27 i386-only
exports counted against amd64, a backing symbol read as `()`, `extern`'s two names, an
archive named only in LINK_FLAGS, a retired shim object counted as live). What stays here
is that the Python entry points still reach the native tool, with argparse's wording.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent


def _run(tool: str, *argv: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(REPO / "tools" / tool), *argv],
        capture_output=True,
        text=True,
    )


def test_census_facade_execs_the_native_tool():
    cp = _run("export_census.py", "--module", "nope")
    assert cp.returncode == 2
    assert "export_census.py: error: argument --module: invalid choice: 'nope'" in cp.stderr


def test_census_help_is_the_tools_own():
    cp = _run("export_census.py", "-h")
    assert cp.returncode == 0
    assert cp.stdout.startswith("usage: export_census.py [-h] [--module")


def test_coverage_facade_execs_the_native_tool_and_keeps_list():
    # `--list` is this tool's flag, not tools/codegen's generator listing.
    cp = _run("msvcrt_export_coverage.py", "--list", "--bogus")
    assert cp.returncode == 2
    assert "msvcrt_export_coverage.py: error: unrecognized arguments: --bogus" in cp.stderr
