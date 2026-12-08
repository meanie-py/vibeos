"""Controls for the win10_surface facade.

The tool is native now (`tools/codegen win10-surface`, vibeos_codegen::win10_surface), and
its controls moved with it: every case there is a way it would line out the WRONG stubs
quietly (a data export as a code stub, a missed forwarder or delay-load, a name declared
twice, the block reading its own output back as declared, a re-flowed spec). What stays
here is what stays in Python: `module_specs` and `spec_rows`, which tools/stub_hits.py
imports, and the exec into the native tool.
"""

from __future__ import annotations

import importlib.util
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("win10_surface", REPO / "tools" / "win10_surface.py")
assert _spec and _spec.loader
w = importlib.util.module_from_spec(_spec)
sys.modules["win10_surface"] = w
_spec.loader.exec_module(w)


def test_module_specs_finds_a_module_built_through_a_cmake_function(tmp_path):
    lit = tmp_path / "dll" / "plain"
    fn = tmp_path / "dll" / "d3dcompiler_47"
    lit.mkdir(parents=True)
    fn.mkdir(parents=True)
    (lit / "CMakeLists.txt").write_text("spec2def(plain.dll plain.spec)\n")
    (lit / "plain.spec").write_text("@ stdcall A()\n")
    (fn / "CMakeLists.txt").write_text("add_d3dcompiler_target(47)\n")
    (fn / "d3dcompiler_47.spec").write_text("@ stdcall D3DCompile()\n")
    specs = w.module_specs(tmp_path)
    assert specs["plain.dll"] == [(lit / "plain.spec").resolve()]
    assert specs["d3dcompiler_47.dll"] == [(fn / "d3dcompiler_47.spec").resolve()]


def test_spec_rows_reads_options_signature_and_forward_target():
    rows = w.spec_rows(
        "@ stdcall -version=0x600+ -arch=win64 F(ptr long) other.G # note\n"
        "@ stub Plain\n"
        "# @ stdcall Commented()\n"
    )
    assert set(rows) == {"F", "Plain"}
    f = rows["F"][0]
    assert (f.kind, f.opts, f.args, f.target) == (
        "stdcall",
        ["-version=0x600+", "-arch=win64"],
        "(ptr long)",
        "other.G",
    )


def _run(*argv: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(REPO / "tools" / "win10_surface.py"), *argv],
        capture_output=True,
        text=True,
    )


def test_the_facade_execs_the_native_tool_with_argparse_errors():
    cp = _run("frobnicate")
    assert cp.returncode == 2
    assert "invalid choice: 'frobnicate'" in cp.stderr


def test_a_missing_reference_says_how_to_make_one(tmp_path):
    cp = _run("--reference", str(tmp_path / "none.json"), "stubs")
    assert cp.returncode == 1
    assert f"no reference at {tmp_path / 'none.json'}" in cp.stderr
    assert "reference --windows /mnt/c/Windows" in cp.stderr
