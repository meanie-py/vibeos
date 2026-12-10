"""Control for the scan_sibling_drift facade.

The scanner is native now (`tools/codegen scan-sibling-drift`, vibeos_codegen::
sibling_drift); its controls (comment stripping, brace matching across string and char
literals, the name-pair rules, difflib's opcodes, the adjacent-loop filter) are Rust tests.
This one keeps the Python entry point honest.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent


def test_facade_execs_the_native_scanner(tmp_path):
    (tmp_path / "sdk/lib/rust/x/src").mkdir(parents=True)
    cp = subprocess.run(
        [sys.executable, str(REPO / "tools/scan_sibling_drift.py"), "--root", str(tmp_path)],
        capture_output=True,
        text=True,
    )
    assert cp.returncode == 0, cp.stderr
    assert cp.stdout == "# scan_sibling_drift: 0 candidate(s) total, showing top 0\n\n"
