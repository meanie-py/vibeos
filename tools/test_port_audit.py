"""The port ledger's end-to-end ratchet, through the Python facade.

The unit cases (Wine is core, vendored is excluded first, longest prefix wins, a stale or
missing graph refuses, bindings and harnesses are never translation, ...) live with the
implementation in tools/vibeos-codegen/src/port_audit.rs. What stays here is what only a
real worktree can say: every source this tree COMPILES is classified, and the facade
upstream_triage.py imports still answers with the native tool's sets.
"""

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import port_audit

REPO = Path(__file__).resolve().parents[1]


def _skip_without_a_fresh_graph(stderr: str) -> None:
    """A fresh worktree has no build graph (gitignored), and the integration worktree runs
    this beside builds, so a graph older than a CMakeLists edit is routine there. The tool
    still refuses to report from either, which is the guard that matters."""
    if "no build graph" in stderr:
        pytest.skip("no build dirs in this worktree: ./vibeos-cli build --arch i386")
    if "predates a CMakeLists edit" in stderr:
        pytest.skip("build graph older than a CMakeLists edit: reconfigure, then rerun")


def test_the_tool_runs_against_this_worktree_and_classifies_everything():
    proc = subprocess.run(
        [sys.executable, "tools/port_audit.py", "--check"],
        cwd=REPO,
        capture_output=True,
        text=True,
    )
    if proc.returncode == 2:
        _skip_without_a_fresh_graph(proc.stderr)
    assert proc.returncode == 0, proc.stderr
    assert "every compiled source is classified" in proc.stdout


def test_the_facade_refuses_rather_than_returning_a_smaller_tree(tmp_path):
    with pytest.raises(port_audit.PortAuditError) as exc:
        port_audit.compiled_sources(tmp_path)
    assert "./vibeos-cli build --arch i386" in str(exc.value)
