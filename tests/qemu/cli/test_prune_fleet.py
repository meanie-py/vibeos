"""prune's per-worktree locks, --runs retention and the owner pin, all on fixtures."""

import json
import os
import time
from pathlib import Path
from types import SimpleNamespace

import pytest

from . import artifacts, hostlock, maintenance, prune, retention

MODERN = "INTERLOCK_PROTOCOL = 1\nWORKTREE_LOCKS = 1\n"
LEGACY = "INTERLOCK_PROTOCOL = 1\n"
MAIN = "    with maintenance.activity(REPO):\n"


@pytest.fixture
def fleet(tmp_path, monkeypatch):
    locks = tmp_path / "host"
    locks.mkdir()
    monkeypatch.setattr(hostlock, "HOSTLOCK_DIR", locks)
    owner = tmp_path / "owner"
    lanes = {}
    for name, code in [("owner", MODERN), ("idle", MODERN), ("busy", MODERN), ("old", LEGACY)]:
        cli = tmp_path / name / "tests/qemu/cli"
        cli.mkdir(parents=True)
        (cli / "maintenance.py").write_text(code)
        (cli / "__main__.py").write_text(MAIN)
        (tmp_path / name / "build-amd64").mkdir()
        (tmp_path / name / "build-amd64" / "x.o").write_bytes(b"regenerable")
        lanes[name] = tmp_path / name
    monkeypatch.setattr(prune, "git_worktrees", lambda _: list(lanes.values()))
    monkeypatch.setattr(prune, "active_build_worktrees", lambda _: set())
    monkeypatch.setattr(prune, "live_qemu_worktrees", lambda _: set())
    # Never the host's own notes: a lane's copy of this very file there names these runs.
    monkeypatch.setattr(prune, "note_dirs", lambda _: [tmp_path / "notes"])
    (locks / "maintenance-owner").write_text(str(owner))
    return owner, lanes, locks


def _apply(only):
    return SimpleNamespace(apply=True, self=False, idle_hours=0, retain_gib=None, only=only)


def test_only_prunes_an_idle_lane_while_another_lane_works(fleet):
    owner, lanes, _ = fleet
    with maintenance.activity(lanes["busy"]):  # a command running in `busy`
        assert prune.prune(_apply(["idle"]), owner) == 0
        assert not (lanes["idle"] / "build-amd64").exists()
        # ...but not the lane that is working, nor a whole-fleet prune
        assert prune.prune(_apply(["busy"]), owner) == 2
        assert (lanes["busy"] / "build-amd64").exists()
        assert prune.prune(_apply(None), owner) == 2
    assert (lanes["busy"] / "build-amd64").exists()


def test_a_full_prune_from_another_tree_leaves_the_off_limits_trees_alone(fleet, tmp_path, capsys):
    owner, lanes, _ = fleet
    off = lanes["vibeos-unsafe"] = tmp_path / "vibeos-unsafe"
    (off / "build-amd64").mkdir(parents=True)
    (off / "build-amd64/x.o").write_bytes(b"regenerable")
    assert prune.prune(_apply(["vibeos-unsafe"]), owner) == 2
    assert "vibeos-unsafe is off limits" in capsys.readouterr().out
    assert prune.prune(_apply(None), owner) == 0
    assert "skipped vibeos-unsafe: off limits" in capsys.readouterr().out
    assert (off / "build-amd64/x.o").exists()
    assert not (lanes["idle"] / "build-amd64").exists(), "the others are pruned as before"


def test_a_lane_predating_worktree_locks_falls_back_to_the_host_lock(fleet, capsys):
    owner, lanes, _ = fleet
    with maintenance.activity(lanes["busy"]):
        assert prune.prune(_apply(["old"]), owner) == 2
    assert "predate per-worktree locks" in capsys.readouterr().out
    assert (lanes["old"] / "build-amd64").exists()
    assert prune.prune(_apply(["old"]), owner) == 0  # quiet host: the global path works


def test_a_targeted_cleanup_blocks_that_lanes_commands_only(fleet):
    owner, lanes, _ = fleet
    with maintenance.activity(owner, targets=[lanes["idle"]]):
        with (
            pytest.raises(maintenance.MaintenanceError, match="cleanup of idle"),
            maintenance.activity(lanes["idle"]),
        ):
            pass
        with maintenance.activity(lanes["busy"]):
            pass  # another lane starts work freely


def test_runs_keeps_newest_running_pinned_and_recent(tmp_path, monkeypatch, fleet):
    owner, _, locks = fleet
    root = tmp_path / "runs"
    root.mkdir()
    monkeypatch.setattr(artifacts, "ARTIFACT_ROOT", root)
    old = time.time() - 10 * 86400
    names = {
        "gone": "20261101-100000-aaaaaa-build-amd64",
        "newest": "20261102-100000-bbbbbb-build-amd64",
        "pinned": "20261101-100000-cccccc-smoke-i386",
        "running": "20261101-090000-dddddd-smoke-i386",
        "recent": "20261127-100000-eeeeee-smoke-i386",
        "noted": "20261101-080000-ffffff-smoke-i386",
    }
    (tmp_path / "notes").mkdir()
    (tmp_path / "notes" / "lane.md").write_text(
        f"The crash is in /tmp/vibeos-cli/{names['noted']}.\n"
    )
    for key, name in names.items():
        d = root / name
        d.mkdir()
        summary = {"incomplete": True, "pid": os.getpid()} if key == "running" else {}
        (d / "summary.json").write_text(json.dumps(summary))
        if key == "pinned":
            (d / ".pin").touch()
        if key != "recent":
            for f in [d / "summary.json", *d.iterdir(), d]:
                os.utime(f, (old, old))
    (root / "gate-commands").mkdir()
    args = SimpleNamespace(runs=True, apply=False, max_age_days=None)
    assert prune.prune(args, owner) == 0
    assert all((root / n).exists() for n in names.values()), "a dry run deletes nothing"
    (locks / "maintenance-disabled").touch()
    args.apply = True
    assert prune.prune(args, owner) == 2
    assert (root / names["gone"]).exists(), "the kill switch stops it"
    (locks / "maintenance-disabled").unlink()
    assert prune.prune(args, owner) == 0
    assert sorted(p.name for p in root.iterdir()) == sorted(
        [n for k, n in names.items() if k != "gone"] + ["gate-commands"]
    )
    args.max_age_days = 0.5
    assert prune.prune(args, owner) == 2  # a window under a day is refused


def test_pin_owner_arms_unpins_and_never_steals(fleet, monkeypatch, capsys):
    owner, lanes, locks = fleet
    pin = locks / "maintenance-owner"
    pin.unlink()
    with pytest.raises(maintenance.MaintenanceError, match="--pin-owner"):
        maintenance.check_owner(owner)
    seen = {}
    monkeypatch.setattr(
        retention, "verify_fleet", lambda repo, require_quiet=True: seen.update(q=require_quiet)
    )
    pin_args = SimpleNamespace(pin_owner=True, unpin_owner=False)
    assert prune.prune(pin_args, owner) == 0
    assert pin.read_text().strip() == str(owner.resolve())
    assert seen == {"q": False}, "pinning checks the CLIs, not that the fleet is quiet"
    maintenance.check_owner(owner)  # armed
    assert prune.prune(pin_args, lanes["idle"]) == 2, "another checkout cannot take the pin"
    unpin = SimpleNamespace(pin_owner=False, unpin_owner=True)
    assert prune.prune(unpin, lanes["idle"]) == 2, "nor release it"
    assert prune.prune(unpin, owner) == 0
    assert not pin.exists()


def test_pin_owner_refuses_a_fleet_whose_clis_ignore_the_interlock(fleet):
    owner, lanes, locks = fleet
    (locks / "maintenance-owner").unlink()
    (lanes["old"] / "tests/qemu/cli/__main__.py").write_text("return _dispatch(args)\n")
    assert prune.prune(SimpleNamespace(pin_owner=True, unpin_owner=False), owner) == 2
    assert not (locks / "maintenance-owner").exists()


def test_trim_only_touches_nothing_outside_the_selected_worktrees(tmp_path, monkeypatch, capsys):
    # `prune --trim --only X --apply` once trimmed EVERY worktree (108.5 G, 2026-11-29),
    # because --trim never read --only. Real files, the real native apply.
    from . import trim

    locks = tmp_path / "host"
    locks.mkdir()
    monkeypatch.setattr(hostlock, "HOSTLOCK_DIR", locks)
    lanes = {n: tmp_path / n for n in ("lane-a", "lane-b")}
    junk = {}
    for name, lane in lanes.items():
        (lane / ".cache/binary-facts-rust").mkdir(parents=True)
        junk[name] = lane / ".cache/binary-facts-rust/k.json.zst"
        junk[name].write_bytes(b"x" * 10)
    staging = tmp_path / "port-staging/x/target-amd64"
    staging.mkdir(parents=True)
    (staging / "f").write_bytes(b"y")
    monkeypatch.setattr(prune, "git_worktrees", lambda _: list(lanes.values()))
    monkeypatch.setattr(
        trim,
        "plan_worktree",
        lambda wt, idle_hours=24: trim.TrimPlan(
            paths=[(wt / ".cache/binary-facts-rust", 10)], idle_caches=1
        ),
    )
    monkeypatch.setattr(
        trim, "plan_port_staging", lambda idle_hours=24: trim.TrimPlan(paths=[(staging, 1)])
    )
    args = SimpleNamespace(trim=True, apply=False, only=["lane-a"], idle_hours=24)
    assert prune.prune(args, lanes["lane-a"]) == 0
    listed = capsys.readouterr().out
    assert "lane-a" in listed and "lane-b" not in listed and "port-staging" not in listed
    args.apply = True
    assert prune.prune(args, lanes["lane-a"]) == 0
    assert not junk["lane-a"].exists(), "the selected worktree is trimmed"
    assert junk["lane-b"].exists(), "a worktree outside --only is untouched"
    assert staging.exists(), "the shared port staging is outside any --only"
    args.only = ["no-such-lane"]
    assert prune.prune(args, lanes["lane-a"]) == 2
    assert "--only names no worktree" in capsys.readouterr().out


def test_a_trim_from_another_tree_leaves_the_off_limits_trees_out(tmp_path, monkeypatch, capsys):
    from . import trim

    own, off = tmp_path / "lane-a", tmp_path / "vibeos-unsafe"
    planned = []
    monkeypatch.setattr(prune, "git_worktrees", lambda _: [own, off])
    monkeypatch.setattr(
        trim, "plan_worktree", lambda wt, idle_hours=24: planned.append(wt) or trim.TrimPlan()
    )
    monkeypatch.setattr(trim, "plan_port_staging", lambda idle_hours=24: trim.TrimPlan())
    args = SimpleNamespace(trim=True, apply=False, only=None, idle_hours=24)
    assert prune.prune(args, own) == 0
    assert planned == [own]
    assert "skipped vibeos-unsafe: off limits" in capsys.readouterr().out
    args.only = ["vibeos-unsafe"]
    assert prune.prune(args, own) == 2
    assert "vibeos-unsafe is off limits" in capsys.readouterr().out
    assert prune.prune(args, off) == 0
    assert planned == [own, off]


def test_a_selector_a_mode_cannot_honour_is_refused_not_widened(capsys):
    for args in (
        SimpleNamespace(runs=True, only=["x"]),
        SimpleNamespace(pin_owner=True, only=["x"]),
        SimpleNamespace(trim=True, retain_gib=10.0),
        SimpleNamespace(runs=True, min_free_gib=5.0),
    ):
        assert prune.prune(args, Path("/nonexistent")) == 2, args
        assert "PRUNE_REFUSED" in capsys.readouterr().out
