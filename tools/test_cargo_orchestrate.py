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
    """Every i386 cell links on the builtin triple. A cell with its own target json would share
    target/<json name>/ with every other such cell, and cargo does not fingerprint a target
    json's contents: bringing one back needs a target dir per variant."""
    cells = [c for c in co.CELLS.values() if "i386" in c.arches]
    assert cells
    assert {co.cell_stem(c, "i386") for c in cells} == {"i686-pc-windows-gnu"}


def test_the_cells_keep_the_shared_target_dir():
    for arch in ("i386", "amd64", "arm64"):
        dirs = {co.cargo_target_dir(REPO, c, arch) for c in co.CELLS.values() if arch in c.arches}
        assert dirs == {REPO / "sdk/lib/rust/target"}
