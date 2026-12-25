"""cargo_orchestrate builds every i386 cell for the builtin triple, in one shared target dir."""

import importlib.util
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location(
    "cargo_orchestrate", REPO / "tools/cargo_orchestrate.py"
)
assert _spec and _spec.loader
co = importlib.util.module_from_spec(_spec)
sys.modules["cargo_orchestrate"] = co
_spec.loader.exec_module(co)


def test_no_i386_cell_has_a_target_of_its_own():
    """The i386 kernel cells had an i686-kernel.json each, soft-float in the kernel and hard-float
    in win32k. They went with that kernel. Two such files in one CARGO_TARGET_DIR would share
    target/i686-kernel/, and cargo does not fingerprint a target json's contents: a cell that
    brings one back needs a target dir per variant again."""
    cells = [c for c in co.CELLS.values() if "i386" in c.arches]
    assert cells
    assert [c.target for c in cells if co.build_std(c, "i386")] == []
    assert {co.cell_stem(c, "i386") for c in cells} == {"i686-pc-windows-gnu"}


def test_the_builtin_triple_cells_keep_the_shared_target_dir():
    for arch in ("i386", "amd64", "arm64"):
        dirs = {
            co.cargo_target_dir(REPO, c, arch)
            for c in co.CELLS.values()
            if arch in c.arches and not co.build_std(c, arch)
        }
        assert dirs == {REPO / "sdk/lib/rust/target"}
