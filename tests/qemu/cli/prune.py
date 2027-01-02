"""`vibeos-cli prune` — reclaim disk by GC'ing idle worktrees' build + Rust target dirs.

Per the build-cache plan's disk-first reframing (docs/engineering/build-cache-and-determinism-
plan.md): build trees are *ephemeral scratch* — the shared cache (ccache/sccache) rehydrates a
pruned tree fast, so an idle worktree's 26-42 G build+target footprint can be reclaimed and
regenerated on demand. Measured ~150 G across 16 worktrees, most of it idle.

SAFETY (manual + gated, by user policy 2026-06-20):
- **dry-run by default** — prints what WOULD be freed; deletes nothing without `--apply`.
- never a worktree with a **live QEMU** (reads the same /tmp/vibeos-qemu-locks/*.json that
  `qemu/ps` uses), so a running smoke/boot is never yanked out from under itself;
- never a worktree with a **running ninja/cargo/rustc/clang/lld** (scans /proc cwd);
- never the **current** worktree unless `--self`;
- only ever deletes the build-`<arch>`/ and Rust target dirs — never source, never the
  worktree itself.
"""

from __future__ import annotations

import math
import shutil
import time
from dataclasses import dataclass
from pathlib import Path

from tools import build_infra_compat as native

from . import artifacts, canon, hostlock, maintenance, trim

TOOL_REPO = Path(__file__).resolve().parents[3]

# The decisions are native: tools/vibeos-build/src/prune.rs (which trees are live or building,
# the protection gates, sizes, the retention budget). This module keeps the maintenance lock,
# the printout and the delete loop, which rechecks liveness before every directory.


@dataclass
class Candidate:
    worktree: Path
    dirs: list[tuple[Path, int]]  # (path, size_bytes) that exist
    eligible: bool
    skip_reason: str | None

    @property
    def total(self) -> int:
        return sum(sz for _, sz in self.dirs)


def _call(op: str, **kwargs):
    try:
        return native.call("prune_" + op, kwargs)
    except native.NativeError as exc:
        if exc.kind == "maintenance":
            raise maintenance.MaintenanceError(str(exc)) from exc
        raise


def _num(value):
    """JSON cannot spell inf/nan, and refusing them is the native validator's job."""
    return None if value is None else repr(float(value))


def git_worktrees(repo: Path) -> list[Path]:
    """All worktree roots from `git worktree list --porcelain`."""
    return [Path(p) for p in _call("git_worktrees", repo=repo)]


def live_qemu_worktrees(worktrees: list[Path]) -> set[Path]:
    """Worktrees with a live QEMU, via the global lock files (the `ps` source of truth)."""
    return {Path(p) for p in _call("live_qemu", worktrees=worktrees)}


def active_build_worktrees(worktrees: list[Path]) -> set[Path]:
    """Worktrees with a running build process (cwd, or canonical bind source, under it)."""
    return {
        Path(p) for p in _call("active_builds", worktrees=worktrees, canonical=canon.canon_path())
    }


def _fmt(n: int) -> str:
    g = n / 1024**3
    return f"{g:6.1f} G" if g >= 0.1 else f"{n / 1024**2:6.0f} M"


def _unhonoured(args) -> str | None:
    """A selector the requested mode cannot honour. A delete tool must REFUSE it rather
    than quietly widen its scope: `--trim --only X --apply` once trimmed every worktree
    (108.5 G, including a lane --only excluded), because --trim never read --only."""
    mode = next(
        (m for m in ("pin_owner", "unpin_owner", "runs", "trim") if getattr(args, m, False)),
        None,
    )
    if mode is None:
        return None
    flag = "--" + mode.replace("_", "-")
    if getattr(args, "only", None) and mode != "trim":
        return f"--only selects worktrees, and {flag} does not act on worktrees"
    for knob in ("retain_gib", "min_free_gib"):
        if getattr(args, knob, None) is not None and mode in ("trim", "runs"):
            return f"--{knob.replace('_', '-')} is a full-prune budget; {flag} has none"
    return None


def _select(worktrees: list[Path], only) -> list[Path]:
    """The --only worktrees (all when unset), refusing a name that matches none."""
    if not only:
        return worktrees
    names = {wt.name: wt for wt in worktrees}
    unknown = sorted(set(only) - set(names))
    if unknown:
        raise maintenance.MaintenanceError(
            f"--only names no worktree: {', '.join(unknown)} (have: {', '.join(sorted(names))})"
        )
    return [names[n] for n in only]


def _keep_out(repo: Path, worktrees: list[Path], only) -> list[Path]:
    """Those a prune or trim started from `repo` may plan for; see off_limits.txt."""
    text = (TOOL_REPO / "tools/vibeos-build/src/off_limits.txt").read_text()
    never = {line.split("#")[0].strip() for line in text.splitlines()} - {""}
    out = [wt for wt in worktrees if wt.name in never and wt.resolve() != repo.resolve()]
    if only and out:
        raise maintenance.MaintenanceError(
            f"{out[0].name} is off limits to a prune from another tree: "
            "it stands in tools/vibeos-build/src/off_limits.txt"
        )
    if out:
        names = ", ".join(wt.name for wt in out)
        print(
            f"prune: skipped {names}: off limits to the fleet's tools "
            "(tools/vibeos-build/src/off_limits.txt)"
        )
    return [wt for wt in worktrees if wt not in out]


def prune(args, repo: Path) -> int:
    if getattr(args, "share", False):
        # Falling through would make `--share --apply` a full prune.
        print("PRUNE_REFUSED: --share is in the native door only (unset VIBEOS_PRUNE_DOOR)")
        return 2
    refusal = _unhonoured(args)
    if refusal:
        print(f"PRUNE_REFUSED: {refusal}")
        return 2
    if getattr(args, "pin_owner", False) or getattr(args, "unpin_owner", False):
        return _pin(args, repo)
    if getattr(args, "runs", False):
        return _runs(args, repo)
    if getattr(args, "trim", False):
        try:
            return _trim(args, repo)
        except maintenance.MaintenanceError as exc:
            print(f"PRUNE_REFUSED: {exc}")
            return 2
    try:
        if not getattr(args, "apply", False):
            return _prune(args, repo)
        targets = _lock_targets(args, repo)
        # Every running vibeos-cli command holds the maintenance lock SHARED (and, on a CLI
        # declaring WORKTREE_LOCKS, its own worktree's lock shared). A full prune needs the
        # host lock exclusive, so it fails whenever anything at all is building or gating;
        # `--only` lanes that all declare WORKTREE_LOCKS need only THEIR locks, so live
        # lanes elsewhere do not block it. --wait-minutes polls for the quiet moment rather
        # than leaving the caller to hand-roll a retry loop.
        deadline = time.monotonic() + 60 * float(getattr(args, "wait_minutes", 0) or 0)
        while True:
            try:
                with maintenance.activity(repo, exclusive=not targets, targets=targets):
                    return _prune(args, repo)
            except maintenance.MaintenanceError as exc:
                if "in progress" not in str(exc) or time.monotonic() >= deadline:
                    raise
            time.sleep(30)
    except maintenance.MaintenanceError as exc:
        print(f"PRUNE_REFUSED: {exc}")
        return 2


def _read(path: Path) -> str:
    try:
        return path.read_text(errors="replace")
    except OSError:
        return ""


def _lock_targets(args, repo: Path) -> list[Path]:
    """The `--only` worktrees, when every one of them runs a CLI that holds its own
    worktree lock; otherwise [] (lock the whole host, as before WORKTREE_LOCKS)."""
    only = getattr(args, "only", None)
    if not only:
        return []
    names = {wt.name: wt for wt in git_worktrees(repo)}
    targets = [names[n] for n in only if n in names]
    if len(targets) != len(only):
        return []  # _prune names the unknown worktree
    legacy = [
        wt.name
        for wt in targets
        if not native.call(
            "retention_worktree_locks",
            {
                "maintenance": _read(wt / "tests/qemu/cli/maintenance.py"),
                "main": _read(wt / "tests/qemu/cli/__main__.py"),
                "front": _read(wt / "tools/vibeos-test/src/cli_front.rs"),
            },
        )
    ]
    if legacy:
        print(
            f"prune: {', '.join(legacy)} predate per-worktree locks (merge master there to "
            "fix); locking the whole host instead, so every running command blocks this"
        )
        return []
    return targets


def _pin(args, repo: Path) -> int:
    """`--pin-owner` / `--unpin-owner`: arm or disarm --apply for this checkout. The pin is
    in the host lock dir, which a reboot clears: re-arming is always a deliberate act."""
    from . import retention  # retention imports this module

    pin = hostlock.HOSTLOCK_DIR / "maintenance-owner"
    me = str(repo.resolve())
    current = _read(pin).strip()
    if getattr(args, "unpin_owner", False):
        if not current:
            print(f"prune: no owner is pinned ({pin})")
            return 0
        if current != me:
            print(f"PRUNE_REFUSED: the pin belongs to {current}; unpin it from there")
            return 2
        pin.unlink()
        print(f"prune: unpinned {me}")
        return 0
    if current and current != me:
        print(f"PRUNE_REFUSED: {current} already owns cleanup; unpin it from there first")
        return 2
    try:
        # Every lane's CLI must honour the interlock. A quiet fleet is NOT required: --only
        # exists to prune closed lanes while live ones work, and the delete loop rechecks
        # raw builds and QEMUs before every directory.
        retention.verify_fleet(repo, require_quiet=False)
    except ValueError as exc:
        print(f"PRUNE_REFUSED: {exc}")
        return 2
    hostlock.HOSTLOCK_DIR.mkdir(parents=True, exist_ok=True)
    pin.write_text(me + "\n")
    print(f"prune: pinned {me} as cleanup owner ({pin}); `--unpin-owner` releases it")
    if (hostlock.HOSTLOCK_DIR / "maintenance-disabled").exists():
        print("  note: the maintenance-disabled kill switch is present, so --apply still refuses")
    return 0


def note_dirs(repo: Path) -> list[Path]:
    """Where a run that is named stays: the docs, and what the lanes write down."""
    return [repo / "docs", Path.home() / "vibeos-rust-staging"]


def _runs(args, repo: Path) -> int:
    """`--runs`: drop CLI run dirs past the retention window. Like --trim it needs no quiet
    fleet and no pinned owner: the plan (tools/vibeos-build/src/run_retention.rs) keeps every
    running, pinned, newest-per-command and still-referenced run, and failures that matter
    were already preserved to the durable farm. The host kill switch still stops it."""
    try:
        plan = native.call(
            "prune_runs_plan",
            {
                "root": str(artifacts.ARTIFACT_ROOT),
                "now": _num(time.time()),
                "max_age_days": _num(getattr(args, "max_age_days", None)),
                "named_in": [str(d) for d in note_dirs(repo)],
            },
        )
    except native.NativeError as exc:
        print(f"PRUNE_REFUSED: {exc}")
        return 2
    apply = getattr(args, "apply", False)
    header = "PRUNING" if apply else "DRY-RUN (nothing deleted; pass --apply)"
    days = plan["max_age_days"]
    print(
        f"vibeos-cli prune --runs — {header}  ({artifacts.ARTIFACT_ROOT}, older than {days:g}d)\n"
    )
    delete = [(Path(p), int(sz)) for p, sz in plan["delete"]]
    for why, n, sz in plan["kept"]:
        print(f"  keep   {_fmt(int(sz))}  {n:5d} runs  ({why})")
    mark = "PRUNE " if apply else "would "
    print(f"  {mark} {_fmt(sum(sz for _, sz in delete))}  {len(delete):5d} runs")
    if not apply:
        print("\n  → re-run with --apply to delete.")
        return 0
    freed = failures = 0
    for d, sz in delete:
        # rechecked per run, as the other modes do, so a kill switch stops it mid-way
        if (hostlock.HOSTLOCK_DIR / "maintenance-disabled").exists():
            print("PRUNE_REFUSED: host maintenance-disabled kill switch is present")
            return 2
        if d.is_symlink() or d.parent != artifacts.ARTIFACT_ROOT:
            failures += 1
            print(f"  FAILED {d}: not a run dir directly under {artifacts.ARTIFACT_ROOT}")
            continue
        try:
            shutil.rmtree(d)
            freed += sz
        except OSError as e:
            failures += 1
            print(f"  FAILED {d}: {e}")
    print(f"\n  freed {_fmt(freed)} ({len(delete) - failures} runs).")
    return 1 if failures else 0


def _trim(args, repo: Path) -> int:
    """`--trim`: superseded cargo units + idle ad-hoc target trees, every worktree. Needs no
    quiet fleet and no pinned owner, unlike a full prune: nothing it removes is reachable by
    any tree's current build (see trim.py), so it costs no lane a warm build. The host kill
    switch still stops it."""
    only = getattr(args, "only", None)
    worktrees = _select(git_worktrees(repo), only)
    if not worktrees:
        print("prune: no git worktrees found")
        return 1
    worktrees = _keep_out(repo, worktrees, only)
    idle = float(getattr(args, "idle_hours", 0) or 24)
    if not math.isfinite(idle) or idle < 1:
        print("PRUNE_REFUSED: --trim needs --idle-hours >= 1")
        return 2
    apply = getattr(args, "apply", False)
    header = "TRIMMING" if apply else "DRY-RUN (nothing deleted; pass --apply)"
    print(f"vibeos-cli prune --trim — {header}  (untouched >= {idle:g}h)\n")
    plans = [(wt, trim.plan_worktree(wt, idle_hours=idle)) for wt in worktrees]
    plans.sort(key=lambda x: x[1].total, reverse=True)
    for wt, plan in plans:
        if plan.paths:
            print(
                f"  {_fmt(plan.total)}  {wt.name}  "
                f"({plan.superseded_units} superseded units, {plan.adhoc_dirs} ad-hoc dirs, "
                f"{plan.dead_targets} dead custom targets, {plan.retired_dirs} retired layouts, "
                f"{plan.idle_caches} idle caches)"
            )
    # The rustconv port staging root is shared by every lane, so it is outside any --only.
    staging = trim.plan_port_staging(idle_hours=idle) if not only else trim.TrimPlan()
    if staging.paths:
        print(
            f"  {_fmt(staging.total)}  {trim.PORT_STATE_ROOT}  "
            f"({staging.adhoc_dirs} idle port cargo targets)"
        )
        plans.append((trim.PORT_STATE_ROOT, staging))
    total = sum(p.total for _, p in plans)
    print(f"\n  trimmable: {_fmt(total)}")
    if not apply:
        print("\n  → re-run with --apply to delete.")
        return 0
    if (hostlock.HOSTLOCK_DIR / "maintenance-disabled").exists():
        print("PRUNE_REFUSED: host maintenance-disabled kill switch is present")
        return 2
    freed = failures = 0
    for wt, plan in plans:
        f, n = trim.apply(wt, plan)
        freed += f
        failures += n
    print(f"  freed {_fmt(freed)}.")
    return 1 if failures else 0


def _prune(args, repo: Path) -> int:
    worktrees = git_worktrees(repo)
    if not worktrees:
        print("prune: no git worktrees found")
        return 1
    only = getattr(args, "only", None)
    worktrees = _keep_out(repo, _select(worktrees, only), only)
    if getattr(args, "apply", False):
        control = maintenance.hostlock.HOSTLOCK_DIR.resolve()
        if any(control.is_relative_to(wt.resolve()) for wt in worktrees):
            raise maintenance.MaintenanceError(
                "host maintenance controls must be outside all worktrees"
            )
    min_free = getattr(args, "min_free_gib", None)
    try:
        plan = _call(
            "plan",
            repo=repo,
            worktrees=worktrees,
            live=live_qemu_worktrees(worktrees),
            active=active_build_worktrees(worktrees),
            now=_num(time.time()),
            allow_self=bool(getattr(args, "self", False)),
            include_integration=bool(getattr(args, "include_integration", False)),
            idle_hours=_num(getattr(args, "idle_hours", 0) or 0),
            retain_gib=_num(getattr(args, "retain_gib", None)),
            min_free_gib=_num(min_free),
            free_bytes=None if min_free is None else shutil.disk_usage(repo).free,
        )
    except native.NativeError as exc:
        if exc.kind != "budget":
            raise
        print(f"PRUNE_REFUSED: {exc}")
        return 2
    budget = plan["budget"]
    candidates = [
        Candidate(
            Path(c["worktree"]),
            [(Path(d), int(sz)) for d, sz in c["dirs"]],
            c["eligible"],
            c["skip_reason"],
        )
        for c in plan["candidates"]
    ]
    reclaim = sum(c.total for c in candidates if c.eligible)
    held = sum(c.total for c in candidates if not c.eligible)

    apply = getattr(args, "apply", False)
    header = "PRUNING" if apply else "DRY-RUN (nothing deleted; pass --apply)"
    print(f"vibeos-cli prune — {header}\n")
    for c in candidates:
        mark = "PRUNE " if c.eligible else "keep  "
        note = "" if c.eligible else f"  ({c.skip_reason})"
        print(f"  {mark} {_fmt(c.total)}  {c.worktree.name}{note}")
        # Each folder that would go, so that whoever knows of something that must stay can look.
        for d, size in c.dirs if c.eligible and not apply else []:
            shown = d.relative_to(c.worktree) if d.is_relative_to(c.worktree) else d
            print(f"           {_fmt(size)}  {shown}")
    print()
    print(f"  reclaimable: {_fmt(reclaim)}   held (in use/recent): {_fmt(held)}")
    if budget is not None and held > budget * 1024**3:
        print("  budget cannot be met: protected outputs exceed it; protection takes precedence")

    if not apply:
        print("\n  → re-run with --apply to delete the PRUNE rows.")
        return 0

    freed = 0
    failures = 0
    for c in candidates:
        if not c.eligible:
            continue
        for d, sz in c.dirs:
            maintenance.check_owner(repo)  # kill switch rechecked for every directory
            # Never follow an ancestor symlink outside the selected worktree.
            if d.resolve() != c.worktree.resolve() / d.relative_to(c.worktree):
                raise maintenance.MaintenanceError(f"symlinked output path: {d}")
            # Also catch raw/legacy activity visible at deletion time. Those clients
            # are NOT race-safe; drain them before enabling the owner stamp.
            if live_qemu_worktrees(worktrees) or active_build_worktrees(worktrees):
                raise maintenance.MaintenanceError(
                    "live QEMU/build detected; nothing further removed"
                )
            try:
                shutil.rmtree(d)
                freed += sz
                print(f"  removed {d}")
            except OSError as e:
                failures += 1
                print(f"  FAILED {d}: {e}")
    print(f"\n  freed {_fmt(freed)}.")
    return 1 if failures else 0
