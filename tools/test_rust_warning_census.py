"""The warnings census is native (vibeos_codegen::warning_census, whose tests are the
ported suite); this checks the compatibility facade still reaches it."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

FACADE = Path(__file__).resolve().parent / "rust_warning_census.py"


def test_running_the_facade_runs_the_native_census():
    cp = subprocess.run(
        [sys.executable, str(FACADE), "--deny", "x", "build-x"], capture_output=True, text=True
    )
    assert cp.returncode != 0 and "--deny moved to Rust" in cp.stderr, cp.stderr
