"""Fleet retention interlock. Apply is disabled until an operator pins an owner.

Rollout requires draining older CLI processes before creating maintenance-owner.
Per-worktree locks (WORKTREE_LOCKS) need no such drain: see rust-output-retention-plan.md.
The lock is cooperative, not protection against raw tools or older CLI copies.

The flock lives here because it must be held for the life of the command; the owner and
kill-switch decision is native (`tools/vibeos-build/src/retention.rs`).
"""

from __future__ import annotations

import contextlib
import fcntl
import hashlib
import time
from collections.abc import Iterator, Sequence
from pathlib import Path

from tools import build_infra_compat as native

from . import hostlock

# The interlock protocol this file implements: shared flock on maintenance.lock for every
# command, exclusive for cleanup, plus the owner pin and the kill switch. Scheduled
# retention accepts a lane only if its copy of this file declares the same protocol (or is
# byte-identical), so editing this file no longer blocks retention until every lane merges.
# Bump it ONLY when the protocol itself changes.
INTERLOCK_PROTOCOL = 1

# On top of protocol 1, every command ALSO holds its own worktree's lock shared, so
# `prune --only X --apply` can take X's exclusively and leave the rest of the fleet working.
# A separate marker, not a protocol bump: a lane without it still honours everything a full
# prune and scheduled retention rely on, and `--only` falls back to the global lock for it.
WORKTREE_LOCKS = 1

# Default new commands to protected, including generated-artifact readers.
UNLOCKED = {"prune", "host-status", "disk-status", "land-status", "ps", "kill"}


class MaintenanceError(RuntimeError):
    pass


def check_owner(repo: Path) -> None:
    refusal = native.call(
        "retention_owner_refusal",
        {"dir": str(hostlock.HOSTLOCK_DIR), "repo": str(repo.resolve())},
    )
    if refusal:
        raise MaintenanceError(refusal)


def worktree_lock(worktree: Path) -> Path:
    """The per-worktree lock: named for the tree, keyed by its resolved path."""
    resolved = worktree.resolve()
    key = hashlib.sha256(str(resolved).encode()).hexdigest()[:12]
    return hostlock.HOSTLOCK_DIR / "worktrees" / f"{resolved.name}-{key}.lock"


def _flock(stack: contextlib.ExitStack, path: Path, mode: int, busy: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    stream = stack.enter_context(path.open("a+"))
    # For a second, not once: a process its last holder was starting has a copy until its exec.
    end = time.monotonic() + 1
    while True:
        try:
            return fcntl.flock(stream, mode | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            if time.monotonic() >= end:
                raise MaintenanceError(busy) from exc
        time.sleep(0.02)


@contextlib.contextmanager
def activity(
    repo: Path, *, exclusive: bool = False, targets: Sequence[Path] = ()
) -> Iterator[None]:
    """A command's lease (shared host lock + its own worktree's, shared); cleanup of the
    whole fleet (`exclusive`: the host lock exclusive); or cleanup of `targets` only (the
    host lock shared, so no full prune can start, plus each target's lock exclusive)."""
    root = hostlock.HOSTLOCK_DIR
    root.mkdir(parents=True, exist_ok=True)
    with contextlib.ExitStack() as stack:
        mode = fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH
        _flock(
            stack,
            root / "maintenance.lock",
            mode,
            "fleet activity/cleanup in progress; retry after it completes",
        )
        if targets:
            for wt in targets:
                _flock(
                    stack,
                    worktree_lock(wt),
                    fcntl.LOCK_EX,
                    f"activity in progress in {wt.name}; retry after it completes",
                )
        elif not exclusive:
            _flock(
                stack,
                worktree_lock(repo),
                fcntl.LOCK_SH,
                f"cleanup of {repo.name} in progress; retry after it completes",
            )
        if exclusive or targets:
            check_owner(repo)
        yield
