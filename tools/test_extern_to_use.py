"""Pins apply_agent_edits and the Python half of extern_to_use: the crate module walk that
rustconv's struct_to_island/drop_crate_globals import. The conversion itself is native
(vibeos_codegen::extern_to_use, whose tests are the ported suite); the facade must reach it."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import apply_agent_edits as ae
import extern_to_use as e2u

FACADE = Path(__file__).resolve().parent / "extern_to_use.py"


def test_agent_edit_applies_only_on_a_unique_match(tmp_path: Path):
    (tmp_path / "a.rs").write_text("let x = 1;\nlet y = 1;\nlet y = 1;\n")
    rows = [
        {"id": "A1", "edit": {"file": "a.rs", "old": "let x = 1;", "new": "let x = 2;"}},
        {"id": "A2", "edit": {"file": "a.rs", "old": "let y = 1;", "new": "let y = 2;"}},
    ]
    p = tmp_path / "out.jsonl"
    p.write_text("\n".join(json.dumps(r) for r in rows))
    ok, skipped = ae.apply(ae.load([p]), tmp_path)
    assert ok == 1
    assert skipped == ["SKIP A2 a.rs: old occurs 2x"]
    assert (tmp_path / "a.rs").read_text().startswith("let x = 2;")


def test_module_walk_nested_path_mounted_and_inline(tmp_path):
    src = tmp_path / "src"
    (src / "misc").mkdir(parents=True)
    (src / "reg").mkdir()
    (src / "mspaint").mkdir()
    (src / "lib.rs").write_text(
        'pub mod misc;\n#[path = "reg/reg.rs"]\npub mod reg;\n'
        "pub mod mspaint {\n    pub mod cpp_classes;\n}\n"
    )
    (src / "misc" / "mod.rs").write_text("pub mod ddemisc;\n")
    (src / "misc" / "ddemisc.rs").write_text("")
    (src / "reg" / "reg.rs").write_text("")
    (src / "mspaint" / "cpp_classes.rs").write_text("")
    files = e2u.module_files(src)
    # `#[path = "reg/reg.rs"] mod reg;` is crate::reg; an inline mod is a directory.
    assert sorted(files) == ["", "misc", "misc::ddemisc", "mspaint::cpp_classes", "reg"]
    assert e2u.module_path(src, "misc") == src / "misc" / "mod.rs"
    assert e2u.module_path(src, "reg") == src / "reg" / "reg.rs"
    assert e2u.GENERATED.search("// Do Not Edit By Hand")


def test_running_the_facade_runs_the_native_command():
    cp = subprocess.run([sys.executable, str(FACADE)], capture_output=True, text=True)
    assert cp.returncode == 1 and "usage: extern-to-use" in cp.stderr, cp.stderr
