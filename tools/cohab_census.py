#!/usr/bin/env python3
"""Census of commented-out source references across every CMake file.

WHY THIS EXISTS
---------------
A cohab flip is held in place by a COMMENT. `ntos.cmake:216` reads
`#${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c`, and that single `#` is the only
thing keeping a 31KB C translation unit out of the link while `lpc-rust`'s
`reply.rs` owns its symbols. Delete the `#` and both definitions are live.

That is a partial cohab flip, and it is the failure that froze the guest on
2026-09-19: 58 live C++ symbols silently captured, the taskbar hung inside
`OnCreate`, `ProcessStartupItems` never ran, the conformance sweep launched
0 of 91 tests -- and SMOKE PASSED ON ALL THREE ARCHES, because the freeze is
after the `[WIN32K] shell ready` marker. Smoke cannot see this class of bug.

The upstream sync makes that reachable by accident. Upstream has touched 400
CMake files since our fork; 197 of ours carry a commented-out source. The
intersection is 80 files -- and a merge does not need a CONFLICT to disturb one.
A clean three-way auto-merge can drop or revive a comment line with no marker,
no resolution, and no human in the loop. Review scales to the handful that
conflict; only a census scales to all 80.

WHY THE PATTERN IS DELIBERATELY WIDE
------------------------------------
It matches any comment line mentioning a source-file name, which sweeps in
prose like `# replaced by Rust (sdk/lib/rust/mouhid-rust): mouhid.c`. That is
intentional and is not a bug to fix. This tool is a DIFFER, not a classifier:
stable prose is stable in the baseline, so a false positive costs exactly one
baseline line, while a false negative costs a frozen guest that smoke calls
green. When in doubt, widen it.

Line numbers are deliberately NOT part of the key -- a merge shifts every line
in the file and we would drown in noise. The key is (file, normalized text),
with a count so a duplicated line cannot hide.

USAGE
-----
    tools/codegen cohab-census --write        # snapshot -> tools/cohab-census.txt
    ./vibeos-cli check                        # the `cohab_census` lint: the diff

The census itself is native (vibeos_codegen::cohab_census, shared with the lint). This
module is a COMPATIBILITY FACADE: running it execs `tools/codegen cohab-census` with the
same arguments, and `cmake_files` / `SRC_IN_COMMENT` stay importable because
upstream_triage.py and flipped_upstream_drift.py walk the tree with them.

Findings baseline is EMPTY = strict. After a DELIBERATE flip (or un-flip),
re-run --write in the same commit that makes the change, so the snapshot always
records a decision somebody made on purpose.
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path
from typing import NoReturn

REPO = Path(__file__).resolve().parent.parent

# Any comment line naming something that looks like a source file.
SRC_IN_COMMENT = re.compile(
    r"^\s*#.*?[A-Za-z0-9_${}/.+-]*[A-Za-z0-9_+-]\.(?:c|cpp|cxx|cc|S|s|asm|inc)\b"
)

SKIP_DIRS = {".cache", ".git", "build", "output", "target", "__pycache__", ".claude"}


def cmake_files(root: Path = REPO) -> list[Path]:
    """Walk the SOURCE tree, PRUNING build dirs instead of filtering them afterwards.

    This used `rglob("*")` and filtered the results, which is wrong in a way that
    only shows up under load: rglob must DESCEND into a directory to yield
    anything from it, so it walked `build-*/` in full and raised FileNotFoundError
    when a cargo temp dir vanished mid-walk. The gate builds while check-tooling
    runs, so that race is routine there and never happens on a quiet desktop tree
    -- it cost two merge-queue rejections to see. `os.walk` with in-place pruning
    never enters those directories at all (and is much faster); `onerror` is
    ignored so a directory disappearing underneath us can never fail the scan.

    NOT tools/source_walk.py, though scan_unpruned_walk nudges that way and I tried
    it: that walker excludes only `target` plus caller-supplied prefixes, so it does
    NOT prune `build-*` -- and build-amd64 alone holds 856 generated `.cmake` files.
    It also uses onerror=_raise, which is precisely the crash this pruning exists to
    prevent. It is the right walker for a scan rooted INSIDE sdk/lib/rust; this one
    is rooted at the repo, where `build-*` is a child. The census came out
    BYTE-IDENTICAL either way, which is exactly why the swap looked safe and was not.

    `.claude` is pruned for a different reason, and it is the fleet-isolation law
    (AGENTS.md rule 8) rather than a performance one: the harness keeps subagent
    worktrees under `.claude/worktrees/<name>`, which are WHOLE SECOND CHECKOUTS of
    this repo at whatever commit that agent was working from. Walking one reports
    ANOTHER tree's CMake comments as drift in THIS one, so the census fails in
    exactly the checkouts that have run a subagent and passes everywhere else -- a
    verdict that depends on which agents happen to have run is not a verdict. It
    surfaced as 1,900 phantom [CENSUS-ADDED] lines blocking an unrelated landing.
    `vendored.py` carries the same guard (`_SUSPECT_SKIP`, `_is_nested_checkout`).
    """
    out = []
    for dirpath, dirnames, filenames in os.walk(root, onerror=lambda _e: None):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS and not d.startswith("build-")]
        for name in filenames:
            if name == "CMakeLists.txt" or name.endswith(".cmake"):
                out.append(Path(dirpath) / name)
    return sorted(out)


def main() -> NoReturn:
    tool = REPO / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "cohab-census", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native census {tool}: {error}") from error


if __name__ == "__main__":
    main()
