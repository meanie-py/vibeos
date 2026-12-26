"""Local conftest for the vibeos-cli unit tests.

The parent tests/qemu/conftest.py has an autouse `restore_vm` fixture that pulls
in the session `vm` fixture — which boots QEMU. These CLI unit tests are pure
(no hypervisor), so shadow `restore_vm` with a no-op autouse fixture (nearer
scope wins) to keep them fast and hermetic.
"""

import pytest


@pytest.fixture(autouse=True)
def restore_vm():
    yield


@pytest.fixture(autouse=True)
def _artifact_root_is_never_the_real_one(tmp_path, monkeypatch):
    """No unit test may write into the LIVE artifact tree.

    artifacts.ARTIFACT_ROOT is resolved from the environment at IMPORT time, so a
    test that does `monkeypatch.setenv("VIBEOS_ARTIFACT_ROOT", ...)` changes
    nothing and its Run() lands in the real root. Under `check-tooling` — which
    the gate runs with VIBEOS_ARTIFACT_ROOT pointed at the gate's own tooling dir
    — that meant test_run_summary_json deposited a synthetic
    `20231114-171320-smoke-i386/summary.json` carrying verdict FAIL /
    classification BUGCHECK directly into the gate's artifact tree. It is the
    first summary.json a `find` turns up, it looks exactly like a real verdict,
    and it has now twice been read as one, including in a report to the user.

    Pinning the root per-test kills the whole class instead of the four call
    sites that happened to hit it. Tests that patch ARTIFACT_ROOT themselves
    still win: their monkeypatch applies after this one."""
    monkeypatch.setattr("tests.qemu.cli.artifacts.ARTIFACT_ROOT", tmp_path / "artifacts")


@pytest.fixture(autouse=True)
def _lint_bin_store_is_never_the_real_one(tmp_path, monkeypatch):
    """No unit test may publish into the host's shared linter store.

    rustlints.ensure publishes what it builds to ~/.cache/vibeos/lint-bin, which every
    worktree fetches from. The bootstrap tests fake the build, so their 8-byte stand-ins
    went there (16 entries, 2026-12-21) and, being newest, would have evicted real linters
    from a store that keeps eight. The collection-time prebuild runs before fixtures, so
    the real linter still comes from, and goes to, the real store."""
    monkeypatch.setenv("VIBEOS_LINT_BIN_STORE", str(tmp_path / "lint-bin"))


@pytest.fixture(autouse=True)
def _artifact_store_is_never_the_real_one(tmp_path, monkeypatch):
    """No unit test may read the host's shared artifact store, let alone write to it.

    The staleness check looks a lane's references up among everybody's: on a tree of four files
    it read 538,000 of them and ran into the 300 s limit (2026-12-25)."""
    monkeypatch.setenv("VIBEOS_ARTIFACT_STORE_ROOT", str(tmp_path / "artifact-store"))


@pytest.fixture(autouse=True)
def _land_lock_opt_out_does_not_leak_in(monkeypatch):
    """The land-lock tests assert the lock EXCLUDES; they must not inherit the opt-out.

    VIBEOS_LAND_LOCK=0 is the documented single-agent/rescue switch, and it reaches every
    child of a land run with it -- including the gate's own check-tooling. There it made
    land_lock() a no-op, six "must raise LandLockBusy" tests failed, and the merge train
    declared origin/master red (TOOLING_FAIL, 2026-10-03) on a tree that passes."""
    monkeypatch.delenv("VIBEOS_LAND_LOCK", raising=False)


def pytest_collection_finish(session):
    """Build the linter before any test's timeout starts (rustlints.prebuild)."""
    from pathlib import Path

    from tests.qemu.cli import rustlints

    repo = Path(__file__).resolve().parents[3]
    rustlints.prebuild([Path(str(item.path)) for item in session.items], repo)
