"""apply-dead-assignments is native (vibeos_codegen::dead_assignments, whose tests are the
ported suite); this checks the compatibility facade still reaches it, end to end."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

FACADE = Path(__file__).resolve().parent / "apply_dead_assignments.py"


def test_the_facade_needs_a_rank_file():
    cp = subprocess.run([sys.executable, str(FACADE)], capture_output=True, text=True)
    assert cp.returncode == 2 and "usage: apply-dead-assignments" in cp.stderr, cp.stderr


def test_the_facade_applies_a_dead_init(tmp_path):
    crate = tmp_path / "sdk" / "lib" / "rust" / "x-rust"
    crate.mkdir(parents=True)
    (crate / "lib.rs").write_text(
        "fn f() -> i32 {\n    let mut s: i32 = 0;\n    s = g();\n    s\n}\n"
    )
    rank = tmp_path / "rank.json"
    row = {
        "path": "x-rust/lib.rs",
        "line": 2,
        "var": "s",
        "shape": "DEAD_INIT",
        "verdict": "C_DEAD",
    }
    rank.write_text(json.dumps([row]))
    cp = subprocess.run(
        [sys.executable, str(FACADE), str(rank), "--root", str(tmp_path)],
        capture_output=True,
        text=True,
    )
    assert cp.returncode == 0, cp.stderr
    assert cp.stdout == "applied 1, skipped 0 of 1 harmless sites\n"
    assert "    let mut s: i32;\n" in (crate / "lib.rs").read_text()
