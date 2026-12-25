"""The port ledger's end-to-end ratchet, through the Python facade.

The unit cases (Wine is core, vendored is excluded first, longest prefix wins, a stale or
missing graph refuses, bindings and harnesses are never translation, ...) live with the
implementation in tools/vibeos-codegen/src/port_audit.rs. What stays here runs the real
native tool end to end on a FIXTURE worktree, never this one, so check-tooling does not
depend on what this tree has built (a livecd-only build once failed it forever: bootcd's
links had no depfile). Only the ledger refresh (--write-doc, the integrator) reads the real
built tree.
"""

import shutil
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import port_audit

REPO = Path(__file__).resolve().parents[1]


ARCHES = ("i386", "amd64", "arm64")


def _fixture_tree(root: Path) -> Path:
    """A worktree in miniature: one classified C source compiled into a cargo cell's engine
    lib, and that cell's reactos-link edge reached from `livecd`, with the depfile
    reactos-link writes, on all three arches. The tests run the REAL native tool on it, so
    they do not depend on what this worktree happens to have built."""
    src = root / "dll/win32/fix"
    src.mkdir(parents=True)
    (src / "fix.c").write_text("int x;\n")
    (root / "CMakeLists.txt").write_text("project(x)\n")
    # The registries the classifier reads are copied as they are: they name paths, and
    # nothing in them has to exist in the fixture.
    for reg in ("vendor.yaml", "media/doc/WINESYNC.txt"):
        (root / reg).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(REPO / reg, root / reg)
    for arch in ARCHES:
        bd = root / f"build-{arch}"
        (bd / "s").mkdir(parents=True)
        (bd / "build.ninja").write_text(
            "rule cc\n  command = cc\nrule AR\n  command = ar\n"
            "rule CUSTOM_COMMAND\n  command = x\n"
            f"build e/CMakeFiles/eng.dir/fix.c.obj: cc {src}/fix.c\n"
            "build e/libeng.a: AR e/CMakeFiles/eng.dir/fix.c.obj\n"
            "build s/s.dll: CUSTOM_COMMAND a.rs || e/libeng.a\n"
            f"  depfile = /tmp/vibeos/build-{arch}/s/s.d\n"
            "build livecd: phony s/s.dll\n"
        )
        (bd / "s/s.d").write_text("s/s.dll: a.rs e/libeng.a\n")
    return root


def _run(root: Path, *args: str, root_first: bool = False) -> subprocess.CompletedProcess:
    cmd = ["port-audit", "--root", str(root)]
    if root_first:  # `codegen --root X port-audit` must audit X too, not this checkout
        cmd = ["--root", str(root), "port-audit"]
    return subprocess.run(
        [str(REPO / "tools/codegen"), *cmd, *args],
        capture_output=True,
        text=True,
    )


def test_the_tool_classifies_every_compiled_source_of_a_built_tree(tmp_path):
    proc = _run(_fixture_tree(tmp_path), "--check")
    assert proc.returncode == 0, proc.stderr
    assert "every compiled source is classified" in proc.stdout


def test_a_shipped_link_without_its_depfile_refuses_and_names_the_target(tmp_path):
    root = _fixture_tree(tmp_path)
    (root / "build-i386/s/s.d").unlink()
    for args, root_first in (
        (("--check",), False),
        (("--check",), True),
        (("--write-doc",), False),
    ):
        proc = _run(root, *args, root_first=root_first)
        assert proc.returncode == 2, (args, proc.stdout, proc.stderr)
        assert "have no depfile yet" in proc.stderr, proc.stderr
        assert "./vibeos-cli build --arch i386 --extra-target s/s.dll" in proc.stderr, proc.stderr


def test_out_of_build_c_on_disk_moves_no_number(tmp_path):
    """The metric is live C (goal 0): translated C left on disk, outside every build graph,
    is not read. Adding it, or deleting it (upstream-sync's cleanup), leaves every figure
    as it was; the old `Covered %` divided by it and would have collapsed toward 0."""
    root = _fixture_tree(tmp_path)

    def audit() -> str:
        proc = _run(root, "--json")
        assert proc.returncode == 0, proc.stderr
        return proc.stdout

    before = audit()
    assert '"live_lines": 1' in before
    old = root / "dll/win32/fix/old.c"
    old.write_text("".join(f"int old{i};\n" for i in range(500)))
    assert audit() == before
    old.unlink()
    assert audit() == before
    assert "twin" not in before and "dead_" not in before


def test_the_facade_refuses_rather_than_returning_a_smaller_tree(tmp_path):
    with pytest.raises(port_audit.PortAuditError) as exc:
        port_audit.compiled_sources(tmp_path)
    assert "./vibeos-cli build --arch i386" in str(exc.value)
