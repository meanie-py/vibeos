#!/usr/bin/env python3
"""Flipped C files that upstream changed AFTER their Rust port was cut.

A cohab flip comments a `.c` out of CMake and lets Rust own its symbols; the C stays on
disk. The upstream sync keeps merging into that dead C, and nothing carries the change
into the Rust: ole32's ports were translated from the pre-wine-10.0 C, the wine-10.0 sync
landed on top, and the Rust never gained the objref moniker that ole32.spec, oleproxy and
ole32_winetest all name (2026-10-04). Smoke cannot see this; the C compiles to nothing.

METHOD (so a second count can be compared against this one): every comment line in a CMake
file that names an existing `.c`/`.cpp` (cohab_census's file walk) is a flip. Its PORT POINT is
the commit that last REWROTE the Rust that owns it: the latest commit whose diff touches at
least half the lines of that `.rs` (its creation always does). The `.rs` comes from the cohab
registry (`tools/codegen cohab-registry`), else `<stem>.rs` inside the crate the flip comment
names; with several, the EARLIEST port point wins, so drift is over- rather than undercounted.
The drift is the non-merge upstream commits in `port..merge-base(HEAD, upstream)` that touch
the C: commits the Rust was not translated from. Our own edits to dead C are never counted
(they are not upstream ancestors). A flip whose `.rs` cannot be found falls back to the commit
that last touched its CMake comment, and says so (`dated: cmake`).

Dating from the CMake comment alone was the old method and it HID drift: a comment edited
after an upstream merge made that merge an ancestor of the "flip". explorer's taskswnd.cpp
never showed up although upstream's volume buttons (aba47033dd2) were merged and the Rust never
had them.

A commit is COSMETIC when, ignoring whitespace and blank lines, every line it changes in the C
is a comment. Those are filtered out of the queue (and counted), so a row is real work. A row
is still a review item, not a proven bug: the change may already be mirrored by hand.

A commit is CITED when the Rust says it was ported: its SHA (9+ hex digits, at least one a-f)
appears in a commit message that touches the `.rs`, or in the `.rs` text. A hand port touches
far less than half the file, so it never moves the port point and its row stays queued. Cited
commits are MARKED (`<sha>(cited)`), never dropped: a citation says someone looked, not that
the port is complete. user32 edit.rs's 11.11 port (c0302a551d8) cited 39fee16a692 and in the
same message recorded its IME rework as owed; that and a lost `#ifdef __REACTOS__` mask were
both real (2026-12-12). A row whose commits are all cited is a quick read, not a done one.

USAGE
    python3 tools/flipped_upstream_drift.py [--upstream upstream/master] [--top N]
    python3 tools/flipped_upstream_drift.py \
        --doc docs/engineering/active-lanes/flipped-drift-queue.md
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cohab_census
import source_walk

REPO = cohab_census.REPO
PATH_RE = re.compile(r"^#\s*(\$\{[A-Z_]+\}/)?([\w./+-]+\.(?:c|cpp|cc))\b")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", "-C", str(REPO), *args], capture_output=True, text=True, errors="replace"
    ).stdout.strip()


def flipped_sources() -> list[tuple[str, str]]:
    """(cmake file, C path) for every commented-out source that still exists."""
    out = []
    for cm in cohab_census.cmake_files():
        for line in cm.read_text(errors="replace").splitlines():
            m = PATH_RE.match(line.strip())
            if not m:
                continue
            c = (REPO / m.group(2)) if m.group(1) else (cm.parent / m.group(2))
            if c.is_file():
                out.append((str(cm.relative_to(REPO)), str(c.resolve().relative_to(REPO))))
    return sorted(set(out))


REWRITE_FRACTION = 0.5
_COMMENT_LINE_RE = re.compile(r"^\s*(//|/\*|\*|\*/|#\s*if\s+0\b)|^\s*$")
_CRATE_RE = re.compile(r"\b([\w-]+-rust)\b")


def registry() -> dict[str, dict]:
    run = subprocess.run(
        [str(REPO / "tools" / "codegen"), "cohab-registry", "--stdout"],
        capture_output=True,
        text=True,
        cwd=REPO,
    )
    if run.returncode != 0:
        raise SystemExit(f"cohab-registry failed ({run.returncode}): {run.stderr.strip()}")
    return json.loads(run.stdout)


def rust_files(c: str, cmake: str, reg: dict[str, dict]) -> list[str]:
    """The `.rs` that owns `c`: the registry's, else `<stem>.rs` in the crate it names."""
    entry = reg.get(c) or {}
    files = [f for f in entry.get("rust_files") or [] if (REPO / f).is_file()]
    if files:
        return files
    crate = entry.get("rust_crate")
    if crate is None:
        for line in (REPO / cmake).read_text(errors="replace").splitlines():
            if Path(c).name in line and (m := _CRATE_RE.search(line)):
                crate = m.group(1)
                break
    stem = Path(c).stem.lower()
    names = {f"{stem}.rs", f"{stem}_{Path(c).suffix[1:]}.rs"}
    # The named crate, then the one named after the C's directory: ntoskrnl's ps/ moved out
    # to ps-rust, and the flip comment (and so the registry) still says ntoskrnl-rust. Never
    # a tree-wide search by stem: four crates have a job.rs.
    for name in dict.fromkeys([crate, f"{Path(c).parent.name.lower()}-rust"]):
        root = REPO / "sdk" / "lib" / "rust" / name if name else None
        if root is None or not root.is_dir():
            continue
        found = sorted(
            str(p.relative_to(REPO))
            for p in source_walk.source_files(root)
            if p.name.lower() in names
        )
        if found:
            return found
    return []


def port_point(rs: str) -> str | None:
    """The latest commit that rewrote at least REWRITE_FRACTION of `rs`."""
    try:
        size = max(1, len((REPO / rs).read_text(errors="replace").splitlines()))
    except OSError:
        return None
    log = git("log", "--format=@%H", "--numstat", "--follow", "--", rs)
    commit = None
    for line in log.splitlines():
        if line.startswith("@"):
            commit = line[1:]
            continue
        parts = line.split("\t")
        numeric = len(parts) == 3 and parts[0].isdigit() and parts[1].isdigit()
        if commit and numeric and int(parts[0]) + int(parts[1]) >= REWRITE_FRACTION * size:
            return commit  # newest first
    return None


_SHA_RE = re.compile(r"\b[0-9a-f]{9,40}\b")


def cited(rs: list[str]) -> set[str]:
    """SHA prefixes the Rust cites as ported: in commit messages touching it, or its text."""
    text = [git("log", "--format=%B", "--follow", "--", f) for f in rs]
    for f in rs:
        try:
            text.append((REPO / f).read_text(errors="replace"))
        except OSError:
            pass
    return {t for blob in text for t in _SHA_RE.findall(blob) if re.search("[a-f]", t)}


def is_cited(commit: str, prefixes: set[str]) -> bool:
    return any(commit.startswith(p) for p in prefixes)


def real_lines(commit: str, c: str) -> int:
    """Lines `commit` changes in `c`, ignoring whitespace, blank lines and comments."""
    diff = git("show", "-w", "--ignore-blank-lines", "--format=", "--unified=0", commit, "--", c)
    n = 0
    for line in diff.splitlines():
        if line.startswith(("+++", "---")) or not line.startswith(("+", "-")):
            continue
        if not _COMMENT_LINE_RE.match(line[1:]):
            n += 1
    return n


def cmake_point(cmake: str, c: str) -> str:
    """The OLDEST commit that touched a comment line naming `c` in `cmake`: when it was
    flipped. The newest would let any later edit of that comment (a reworded flip line, a
    neighbour split onto its own line) silently re-date the row and drop its drift: rtl's
    locale.c left the queue that way (2026-12-13). Oldest errs toward showing a row."""
    name = re.escape(Path(c).name)
    hits = git("log", "--reverse", "--format=%H", "-G", rf"^\s*#.*{name}", "--", cmake)
    return hits.split("\n", 1)[0] if hits else ""


def drift(cmake: str, c: str, base: str, reg: dict[str, dict]) -> dict | None:
    rs = rust_files(c, cmake, reg)
    points = [p for p in (port_point(f) for f in rs) if p]
    dated = "rust"
    if points:
        # The earliest: a C split across files is current only where every part is.
        point = min(points, key=lambda h: int(git("show", "-s", "--format=%ct", h) or 0))
    else:
        point = cmake_point(cmake, c)
        dated = "cmake"
    if not point:
        return None
    commits = git("rev-list", "--no-merges", f"{point}..{base}", "--", c).split()
    if not commits:
        return None
    claimed = cited(rs)
    real = [(h, real_lines(h, c)) for h in commits]
    kept = [(h, n) for h, n in real if n > 0]
    return {
        "c": c,
        "cmake": cmake,
        "rs": rs,
        "dated": dated,
        "point": point,
        "commits": kept,
        "cosmetic": len(real) - len(kept),
        "cited": [h for h, _ in kept if is_cited(h, claimed)],
        "lines": sum(n for _, n in kept),
    }


_WINE_SYNCED: set[str] | None = None


def wine_synced() -> set[str]:
    global _WINE_SYNCED
    if _WINE_SYNCED is None:
        _WINE_SYNCED = set()
        for line in (REPO / "media/doc/WINESYNC.txt").read_text(errors="replace").splitlines():
            parts = line.split("#", 1)
            if len(parts) == 2 and "Synced to" in parts[1] and parts[0].strip():
                _WINE_SYNCED.add(parts[0].strip())
    return _WINE_SYNCED


TIERS = {
    1: "Shell and UI (user-visible)",
    2: "Input and devices",
    3: "Kernel and core runtime",
    4: "Boot loader",
    5: "Wine-synced DLLs (re-sync + re-buy changed functions is a USER decision)",
}


def tier(c: str) -> int:
    if any(c.startswith(w + "/") for w in wine_synced()):
        return 5
    if c.startswith("boot/"):
        return 4
    if c.startswith("drivers/"):
        return 2
    if c.startswith(("base/", "dll/cpl/", "dll/shellext/", "dll/win32/", "win32ss/user/user32/")):
        return 1
    return 3


DOC_HEAD = """# Flipped-C drift queue

GENERATED by `python3 tools/flipped_upstream_drift.py --doc {doc}` -- regenerate, don't
hand-edit the counts. The **status** and **owner** columns are yours: regeneration keeps
them per file. Claim a row by writing your lane in **owner**; when you have read it against
the Rust, set **status** to `mirrored` (the Rust already does it), `cosmetic` (nothing to
port) or `REAL` (ported, or owed: say which), and drop the row once its fix lands.

Each row is a flipped C file (commented out of CMake, Rust owns its symbols) that upstream
changed AFTER its Rust was translated. **commits** are those upstream changes, newest first;
**lines** counts their changed lines, ignoring whitespace, blank lines and comments.
Comment- and whitespace-only commits are already filtered out ({cosmetic} of them).
`<sha>(cited)` marks a commit the Rust cites by SHA as ported ({cited} of them): a claim
someone looked, not proof the port is complete. Verify before setting `mirrored`.
**dated** says where the port point came from: `rust` (the commit that last rewrote the
`.rs`) or `cmake` (no `.rs` found; the flip comment's date, which can HIDE drift).
Method and caveats: the docstring of `tools/flipped_upstream_drift.py`.

Upstream merge-base: `{base}`. {n} files, {lines} changed lines.
"""


def read_claims(doc: Path) -> dict[str, tuple[str, str]]:
    claims: dict[str, tuple[str, str]] = {}
    if not doc.is_file():
        return claims
    for line in doc.read_text().splitlines():
        cells = [x.strip() for x in line.strip().strip("|").split("|")]
        if len(cells) >= 7 and cells[0].startswith("`") and cells[0].endswith("`"):
            claims[cells[0].strip("`")] = (cells[5], cells[6])
    return claims


def emit_doc(doc: Path, rows: list[dict], base: str) -> None:
    claims = read_claims(doc)
    rel = doc.relative_to(REPO) if doc.is_absolute() and doc.is_relative_to(REPO) else doc
    out = [
        DOC_HEAD.format(
            doc=rel,
            cosmetic=sum(r["cosmetic"] for r in rows),
            cited=sum(len(r.get("cited", [])) for r in rows),
            base=base[:11],
            n=len(rows),
            lines=sum(r["lines"] for r in rows),
        )
    ]
    for t, title in TIERS.items():
        mine = sorted((r for r in rows if tier(r["c"]) == t), key=lambda r: (-r["lines"], r["c"]))
        out.append(
            f"\n## Tier {t}: {title} ({len(mine)} files, {sum(r['lines'] for r in mine)} lines)\n"
        )
        if not mine:
            out.append("_none_\n")
            continue
        out.append("| file | rust | commits | lines | dated | status | owner |")
        out.append("|---|---|---|---|---|---|---|")
        for r in mine:
            cited_set = set(r.get("cited", []))
            hashes = [h[:11] + ("(cited)" if h in cited_set else "") for h, _ in r["commits"]]
            shown = " ".join(hashes[:5]) + (f" +{len(hashes) - 5}" if len(hashes) > 5 else "")
            rs = "<br>".join(f"`{Path(f).relative_to('sdk/lib/rust')}`" for f in r["rs"]) or "?"
            status, owner = claims.get(r["c"], ("", ""))
            out.append(
                f"| `{r['c']}` | {rs} | {shown} | {r['lines']} | {r['dated']} "
                f"| {status} | {owner} |"
            )
    doc.write_text("\n".join(out) + "\n")


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--upstream", default="upstream/master")
    ap.add_argument("--top", type=int, default=40, help="directories to list (0 = all files)")
    ap.add_argument("--doc", type=Path, help="write the review queue as markdown to this path")
    a = ap.parse_args()
    base = git("merge-base", "HEAD", a.upstream)
    if not base:
        print(f"no merge-base with {a.upstream}; fetch it first", file=sys.stderr)
        return 2
    srcs = flipped_sources()
    reg = registry()
    with ThreadPoolExecutor(16) as ex:
        found = [r for r in ex.map(lambda s: drift(s[0], s[1], base, reg), srcs) if r]
    rows = [r for r in found if r["commits"]]
    cosmetic_only = len(found) - len(rows)
    cmake_dated = sum(r["dated"] == "cmake" for r in rows)
    print(
        f"{len(srcs)} flipped C sources; {len(rows)} with real upstream changes the Rust was not "
        f"translated from ({cosmetic_only} more had only cosmetic ones; {cmake_dated} dated from "
        f"the CMake comment, no .rs found) (upstream merge-base {base[:11]})"
    )
    if a.doc is not None:
        doc = a.doc if a.doc.is_absolute() else REPO / a.doc
        emit_doc(doc, rows, base)
        print(f"wrote {doc.relative_to(REPO) if doc.is_relative_to(REPO) else doc}")
        return 0
    if a.top == 0:
        for r in sorted(rows, key=lambda r: r["c"]):
            print(f"{len(r['commits']):4d} commits {r['lines']:6d} lines  {r['c']}  [{r['dated']}]")
        return 0
    by: dict[str, list[dict]] = {}
    for r in rows:
        by.setdefault("/".join(r["c"].split("/")[:3]), []).append(r)
    for d in sorted(by, key=lambda d: -sum(r["lines"] for r in by[d]))[: a.top]:
        print(f"{len(by[d]):4d} files  {sum(r['lines'] for r in by[d]):6d} lines  {d}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
