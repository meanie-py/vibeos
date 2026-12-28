#!/usr/bin/env python3
"""Flipped C files that upstream changed AFTER their Rust port was cut.

A cohab flip comments a `.c` out of CMake and lets Rust own its symbols; the C stays on
disk. The upstream sync keeps merging into that dead C, and nothing carries the change
into the Rust: ole32's ports were translated from the pre-wine-10.0 C, the wine-10.0 sync
landed on top, and the Rust never gained the objref moniker that ole32.spec, oleproxy and
ole32_winetest all name (2026-10-04). Smoke cannot see this; the C compiles to nothing.

METHOD (so a second count can be compared against this one): a flip is every C source that
(1) a comment line in a CMake file names (cohab_census's file walk), (2) the cohab registry
has, (3) the upstream merge-base has and we do not, or (4) both have and no live CMake line
names. (3) is what makes deleting C safe: it needs no file, comment or registry row of ours.
(4) is how ntoskrnl/io/pnpmgr and freeldr's BIOS disk code get in; it also takes in C this port
never built (PCIX). Until 2026-12-23 only (1) counted, and only while the C was on disk, so
win32k's C tree left the queue the day it was deleted (8d3c33ee41e).
Third-party libraries are left out and counted: they are re-synced, not ported. The text of C
that is gone comes from the tag that keeps it (C_TAG, or `--c-tag`), else from git history.
A source found nowhere, or a row of the old queue whose file is no source any more, is an ERROR.

Its PORT POINT is the commit that last REWROTE the Rust that owns it: the latest commit whose
diff touches at least half the lines of that `.rs`, or else the one that created it. The `.rs` comes
from the cohab registry (`tools/codegen cohab-registry`), else `<stem>.rs` inside the crate the
flip comment names; with several, the EARLIEST port point wins, so drift is over- rather than
undercounted. Where neither works, tools/upstream-c-map.toml names the `.rs`, or says why we
don't have the file at all; an entry of it that matches nothing is an ERROR.
The drift is the non-merge upstream commits in `port..merge-base(HEAD, upstream)` that touch
the C: commits the Rust was not translated from. Our own edits to dead C are never counted
(they are not upstream ancestors). When neither names a `.rs`, the Rust is located by SYMBOLS:
the files of those crates that define (with a body) the functions the C defines, a C++
`Cls::M` matching `Cls_M`, `Cls_M_body`, `Cls_<Iface>_M` or `impl Cls { fn M }` (`dated:
symbols`). A flip still unlocated is listed as UNLOCATED, never dated from its CMake comment:
a comment edited after an upstream merge made the merge look ported, which hid
CQueryAssociations' unported 777-line upstream rewrite (93f96e592b2).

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
    python3 tools/flipped_upstream_drift.py [--upstream upstream/master] [--c-tag REV] [--top N]
    python3 tools/flipped_upstream_drift.py \
        --doc docs/engineering/active-lanes/flipped-drift-queue.md
"""

from __future__ import annotations

import argparse
import functools
import json
import os
import re
import subprocess
import sys
from collections.abc import Callable, Container, Iterable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cohab_census
import source_walk

try:
    import tomllib  # type: ignore[reportMissingImports]
except ModuleNotFoundError:
    import tomli as tomllib  # type: ignore[reportMissingImports]

REPO = cohab_census.REPO
PATH_RE = re.compile(r"^#\s*(\$\{[A-Z_]+\}/)?([\w./+-]+\.(?:c|cpp|cc))\b")


class DriftError(Exception):
    """The queue would be incomplete: nothing is written."""


def git(*args: str) -> str:
    run = subprocess.run(
        ["git", "-C", str(REPO), *args], capture_output=True, text=True, errors="replace"
    )
    if run.returncode != 0:
        raise DriftError(f"git {' '.join(args)}: {run.stderr.strip()}")
    return run.stdout.strip()


# The user's tag on the last master commit that has the C only the i386 kernel used.
C_TAG = "i386-kernel-final"
SOURCE_SUFFIXES = (".c", ".cpp", ".cc")
# Upstream's third-party trees. Ours sit elsewhere or at another version (vendor.yaml).
THIRD_PARTY_RE = re.compile(r"(^|/)3rdparty/|^sdk/lib/vkd3d/")


def named_source(cmake: str, line: str) -> str | None:
    """The path a comment line of `cmake` (relative to the repo) names, if it names one."""
    m = PATH_RE.match(line.strip())
    if not m:
        return None
    return os.path.normpath(m.group(2) if m.group(1) else Path(cmake).parent / m.group(2))


def commented_sources() -> dict[str, list[str]]:
    """{path a CMake comment names: the CMake files that do}, whether or not it exists."""
    out: dict[str, list[str]] = {}
    for cm in cohab_census.cmake_files():
        rel = str(cm.relative_to(REPO))
        for line in cm.read_text(errors="replace").splitlines():
            path = named_source(rel, line)
            if path is None:
                continue
            if (REPO / path).is_file():
                path = str((REPO / path).resolve().relative_to(REPO))
            if rel not in out.setdefault(path, []):
                out[path].append(rel)
    return out


def tree_sources(rev: str) -> set[str]:
    names = git("-c", "core.quotePath=false", "ls-tree", "-r", "--name-only", rev).splitlines()
    return {n for n in names if n.endswith(SOURCE_SUFFIXES)}


# A source a CMake line names, with the variable its path starts with, if any.
_LIVE_RE = re.compile(r"((?:\$\{\w+\}/)?)([\w./+-]+\.(?:c|cpp|cc))\b")


def live_sources() -> tuple[set[str], set[str]]:
    """(paths a CMake line outside a comment names, file names whose directory it takes from a
    variable we don't expand, or that are named from another directory's file)."""
    paths: set[str] = set()
    names: set[str] = set()
    for cm in cohab_census.cmake_files():
        for line in cm.read_text(errors="replace").splitlines():
            for var, rel in _LIVE_RE.findall(line.split("#", 1)[0]):
                if var in ("", "${CMAKE_CURRENT_SOURCE_DIR}/"):
                    path = cm.parent / rel
                elif var in ("${REACTOS_SOURCE_DIR}/", "${CMAKE_SOURCE_DIR}/"):
                    path = REPO / rel
                else:
                    names.add(Path(rel).name)
                    continue
                paths.add(os.path.relpath(path, REPO))
                if not path.is_file():
                    names.add(Path(rel).name)
    return paths, names


@functools.cache
def deleted_sources() -> frozenset[str]:
    """Every C source our history once had and deleted (it may be back since)."""
    globs = [f"*{x}" for x in SOURCE_SUFFIXES]
    log = git("log", "--no-renames", "--diff-filter=D", "--format=", "--name-only", "--", *globs)
    return frozenset(log.splitlines())


def flipped_sources(
    commented: dict[str, list[str]],
    registered: Iterable[str],
    upstream: set[str],
    in_history: Container[str],
    live: tuple[set[str], set[str]],
) -> tuple[dict[str, tuple[str, ...]], list[str], list[str]]:
    """({source: CMake files naming it}, third-party left out, comments naming no source)."""
    out: dict[str, tuple[str, ...]] = {}
    prose = []
    for c, cmakes in commented.items():
        if (REPO / c).is_file() or c in upstream or c in in_history:
            out[c] = tuple(sorted(cmakes))
        else:
            prose.append(c)
    for c in registered:
        if c.endswith(SOURCE_SUFFIXES):
            out.setdefault(c, tuple(sorted(commented.get(c, []))))
    third_party = []
    for c in upstream:
        if c in out or c in live[0] or ((REPO / c).is_file() and Path(c).name in live[1]):
            continue
        if THIRD_PARTY_RE.search(c):
            third_party.append(c)
        else:
            out[c] = ()
    return dict(sorted(out.items())), sorted(third_party), sorted(prose)


def last_revs(c: str, c_tag: str | None) -> list[str]:
    """Where a source, or the CMake comment that names it, can still be read: the tag, then for
    a source that is gone from disk the last commit of ours that had it."""
    places = [c_tag] if c_tag else []
    if not (REPO / c).is_file() and c in deleted_sources():
        gone = git("log", "-1", "--no-renames", "--diff-filter=D", "--format=%H", "--", c)
        places.append(f"{gone}^")
    return places


def flip_texts(c: str, cmakes: tuple[str, ...], c_tag: str | None) -> list[str]:
    """The CMake files whose comment names `c`. Deleting a C file usually deletes its flip
    comment too, and with it the only link to the crate: read those from history. For C still
    on disk only the tag can have it: the i386 kernel took rosload.cmake, and so freeldr's
    headless.c its link to headless.rs, while both files stayed."""
    if cmakes:
        return [(REPO / cmake).read_text(errors="replace") for cmake in cmakes]
    for rev in last_revs(c, c_tag):
        run = subprocess.run(
            ["git", "-C", str(REPO), "grep", "-zF", "-e", Path(c).name, rev, "--",
             "*CMakeLists.txt", "*.cmake"],
            capture_output=True, text=True, errors="replace",
        )  # fmt: skip
        if run.returncode > 1:  # 1 is "no match"
            raise DriftError(f"git grep {Path(c).name} {rev}: {run.stderr.strip()}")
        hits = (hit.split("\0", 1) for hit in run.stdout.splitlines() if "\0" in hit)
        named = {
            path
            for path, line in ((where.removeprefix(f"{rev}:"), line) for where, line in hits)
            if named_source(path, line) == c
        }
        if named:
            return [git("show", f"{rev}:{path}") for path in sorted(named)]
    return []


def c_text(c: str, c_tag: str | None, base: str) -> str:
    """The C our Rust was translated from: on disk, in the tag, in the last commit of ours
    that had it, or upstream's."""
    try:
        return (REPO / c).read_text(errors="replace")
    except OSError:
        pass
    for rev in [*last_revs(c, c_tag), base]:
        try:
            return git("show", f"{rev}:{c}")
        except DriftError:
            continue
    raise DriftError(f"{c}: not on disk, in the tag, in history or upstream")


REWRITE_FRACTION = 0.5
_COMMENT_LINE_RE = re.compile(r"^\s*(//|/\*|\*|\*/|#\s*if\s+0\b)|^\s*$")
_CRATE_RE = re.compile(r"\b([\w-]+-rust)\b")
_NAMED_RS_RE = re.compile(r"\((?:sdk/lib/rust/)?([\w.-]+/src/[^\s()]+\.rs)\)")
_BODY_CRATE_RE = re.compile(r"^\s*BODY_CRATE\s+([\w-]+)", re.M)
_CRATE_PATH_RE = re.compile(r"sdk/lib/rust/([\w.-]+)")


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


def names_file(c: str, line: str) -> bool:
    """Whether the line has `c`'s whole file name: `ramdisk.c` does not name `disk.c`."""
    return re.search(rf"(?<![\w.+-]){re.escape(Path(c).name)}(?!\w)", line) is not None


def header_crates(c: str, text: str) -> list[str]:
    """The crate the nearest line above names, in the comment block that lists `c`:
    `# ke/i386/ — replaced by Rust (ntoskrnl-rust/src/ke/i386/)`, then one path a line."""
    lines = [line.strip() for line in text.splitlines()]
    out: list[str] = []
    for i, line in enumerate(lines):
        if not (line.startswith("#") and names_file(c, line)):
            continue
        for above in reversed(lines[:i]):
            if not above.startswith("#"):
                break
            if found := _CRATE_RE.findall(above):
                out += found
                break
    return out


def candidate_crates(c: str, texts: list[str], reg: dict[str, dict]) -> list[Path]:
    """The crate the flip comment (or registry) names, then the one named after the C's
    directory: ntoskrnl's ps/ moved out to ps-rust, and the flip comment (and so the
    registry) still says ntoskrnl-rust. Never the whole tree: four crates have a job.rs."""
    entry = reg.get(c) or {}
    named: list[str] = [entry["rust_crate"]] if entry.get("rust_crate") else []
    # Every crate the flip comment names, `-rust` or a bare `sdk/lib/rust/<dir>/` path:
    # rtl's comments say `sdk/lib/rust/rtl-heap/`, and the registry guesses rtl-rust.
    for line in (line for text in texts for line in text.splitlines()):
        if line.lstrip().startswith("#") and names_file(c, line):
            named += _CRATE_RE.findall(line) + _CRATE_PATH_RE.findall(line)
    if not named:  # the registry reads these headers too, but only in today's CMake files
        named = [crate for text in texts for crate in header_crates(c, text)]
    # Last, the crate the target links as its body, when the CMake file has only one: a flip
    # block that names its crate in a header comment (pciidex's 17 chipset/*.c) matches above
    # by neither line nor directory.
    bodies = {name for text in texts for name in _BODY_CRATE_RE.findall(text)}
    body = list(bodies) if len(bodies) == 1 else []
    roots = []
    for name in dict.fromkeys([*named, f"{Path(c).parent.name.lower()}-rust", *body]):
        root = REPO / "sdk" / "lib" / "rust" / name if name else None
        if root is not None and root.is_dir():
            roots.append(root)
    return roots


C_MAP = Path("tools/upstream-c-map.toml")


@functools.cache
def c_map() -> tuple[dict[str, str], dict[str, str]]:
    """The hand-kept table: C file -> its `.rs`, and file or directory -> why we lack it."""
    data = tomllib.loads((REPO / C_MAP).read_text())
    located = {c: f"sdk/lib/rust/{rs}" for c, rs in data["located"].items()}
    gone = sorted(rs for rs in located.values() if not (REPO / rs).is_file())
    if gone:
        raise DriftError(f"{C_MAP} names Rust that isn't there: {', '.join(gone)}")
    return located, data["left_out"]


def left_out(c: str, reasons: dict[str, str]) -> str | None:
    """The table's entry (a file, or a directory with its "/") that covers `c`."""
    return next((p for p in reasons if c == p or (p.endswith("/") and c.startswith(p))), None)


def unused_entries(
    located: dict[str, str], reasons: dict[str, str], sources: Iterable[str]
) -> list[str]:
    """Entries that match no upstream source: a typo, or a file upstream has dropped."""
    names = set(sources)
    used = {left_out(c, reasons) for c in names}
    return sorted([c for c in located if c not in names] + [p for p in reasons if p not in used])


def rust_files(
    c: str, texts: list[str], reg: dict[str, dict], text: Callable[[], str]
) -> tuple[list[str], str]:
    """The `.rs` that owns `c` and how it was found: the registry's (`rust`), else the one
    tools/upstream-c-map.toml names (`map`), else
    `<stem>.rs` in a candidate crate (`rust`), else the files of a candidate crate that
    DEFINE the C's functions (`symbols`). Empty means UNLOCATED: the caller lists it
    rather than guess a port point (the CMake comment's date once hid CQueryAssociations'
    unported 777-line upstream rewrite, 93f96e592b2: its Rust is query_associations.rs)."""
    entry = reg.get(c) or {}
    files = [f for f in entry.get("rust_files") or [] if (REPO / f).is_file()]
    if files:
        return files, "rust"
    if c in c_map()[0]:
        return [c_map()[0][c]], "map"
    # `# loaddlg.cpp  # replaced by Rust (sdk/lib/rust/rapps-rust/src/rapps/loaddlg_cpp_h.rs)`:
    # the flip comment names the owner outright, as every port-cppapp module does. Without
    # this, rapps' certificate-pinning rework (7772194f8f2) went unlisted.
    for line in (line for text_ in texts for line in text_.splitlines()):
        m = _NAMED_RS_RE.search(line) if names_file(c, line) else None
        if m and (REPO / (rs := f"sdk/lib/rust/{m.group(1)}")).is_file():
            return [rs], "rust"
    roots = candidate_crates(c, texts, reg)
    stem = Path(c).stem.lower()
    suffix = Path(c).suffix[1:]
    names = {f"{stem}.rs", f"{stem}_{suffix}.rs", f"{stem}_{suffix}_h.rs"}
    for root in roots:
        found = sorted(
            str(p.relative_to(REPO))
            for p in source_walk.source_files(root)
            if p.name.lower() in names
        )
        if found:
            return found, "rust"
    syms = c_definitions(text()) if roots else set()
    for root in roots:
        found = files_defining(syms, crate_index(root))
        if found:
            return [str(Path(p).relative_to(REPO)) for p in found], "symbols"
    return [], "unlocated"


_C_KEYWORDS = frozenset(
    [
        "if",
        "while",
        "for",
        "switch",
        "return",
        "sizeof",
        "do",
        "else",
        "case",
        "defined",
        "__declspec",
        "__attribute__",
        "_SEH2_TRY",
        "_SEH2_EXCEPT",
        "_SEH2_FINALLY",
    ]
)
_C_BLOCK_COMMENT_RE = re.compile(r"/\*.*?\*/", re.S)
_C_LINE_COMMENT_RE = re.compile(r"//[^\n]*")
# A definition starts at column 0 (ReactOS puts the return type on its own line, or on the
# same one); the name may be `Class::Method` or `Class::~Class`.
_C_DEF_RE = re.compile(r"^(?![ \t#])(?:[^\n;(){}=]*?[\s*&])?((?:\w+::)?~?\w+)\s*\(", re.M)


def c_definitions(text: str) -> set[str]:
    """Names of the functions `text` defines: a column-0 `name(` whose balanced parameter
    list is followed by `{` (not `;`, which is a prototype)."""
    text = _C_LINE_COMMENT_RE.sub("", _C_BLOCK_COMMENT_RE.sub(" ", text))
    out: set[str] = set()
    for m in _C_DEF_RE.finditer(text):
        name = m.group(1)
        if name.split("::")[-1].lstrip("~") in _C_KEYWORDS:
            continue
        depth, i = 1, m.end()
        while i < len(text) and depth:
            depth += {"(": 1, ")": -1}.get(text[i], 0)
            i += 1
        rest = text[i : i + 400].lstrip()
        # `)` then optional K&R / const / trailing-macro noise, then the body.
        nxt = re.match(r"[^;{}]*", rest)
        tail = rest[nxt.end() : nxt.end() + 1] if nxt else ""
        if tail == "{" and "=" not in (nxt.group(0) if nxt else ""):
            out.add(name)
    return out


_RS_FN_RE = re.compile(r"\bfn\s+(\w+)")
_RS_IMPL_RE = re.compile(r"^\s*impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?(\w+)", re.M)
_CRATE_INDEX: dict[Path, dict[str, tuple[set[str], set[str]]]] = {}


def rust_definitions(text: str) -> tuple[set[str], set[str]]:
    """(fn names with a body, impl'd type names) in `text`. An `fn x(..);` in an extern
    block is a declaration of a symbol someone ELSE defines, so it doesn't count."""
    fns: set[str] = set()
    for m in _RS_FN_RE.finditer(text):
        depth, i = 0, m.end()
        while i < len(text):
            ch = text[i]
            depth += {"(": 1, ")": -1}.get(ch, 0)
            if depth == 0 and ch in ";{":
                break
            i += 1
        if i < len(text) and text[i] == "{":
            fns.add(m.group(1))
    return fns, set(_RS_IMPL_RE.findall(text))


def crate_index(root: Path) -> dict[str, tuple[set[str], set[str]]]:
    if root not in _CRATE_INDEX:
        _CRATE_INDEX[root] = {
            str(p): rust_definitions(p.read_text(errors="replace"))
            for p in source_walk.source_files(root)
        }
    return _CRATE_INDEX[root]


def defines(sym: str, fns: set[str], impls: set[str]) -> bool:
    """Whether a file with these definitions owns C symbol `sym`. A C++ method
    `Cls::M` ports as `Cls_M`, `Cls_M_body`, `Cls_<Iface>_M` or `impl Cls { fn M }`."""
    if "::" not in sym:
        return sym in fns
    cls, m = sym.split("::", 1)
    if cls in impls and m.lstrip("~") in fns:
        return True
    return any(f.startswith(cls + "_") and f.endswith(("_" + m, "_" + m + "_body")) for f in fns)


def files_defining(syms: set[str], index: dict[str, tuple[set[str], set[str]]]) -> list[str]:
    """The files that define a real share of `syms`: each must own at least a quarter of
    the best file's count (and two, unless the C defines fewer than four functions), so a
    stray same-named helper elsewhere in the crate doesn't drag the port point back."""
    if not syms:
        return []
    hits = {p: sum(defines(s, *d) for s in syms) for p, d in index.items()}
    best = max(hits.values(), default=0)
    floor = max(1 if len(syms) < 4 else 2, best / 4)
    return sorted(p for p, n in hits.items() if n and n >= floor)


def port_point(rs: str) -> str | None:
    """The latest commit that rewrote at least REWRITE_FRACTION of `rs`, else the one that
    created it: a file that grew step by step, or came with a merge, has no such commit."""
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
    added = git("log", "-m", "--follow", "--diff-filter=A", "--format=%H", "--", rs).split()
    return added[-1] if added else None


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


@functools.cache
def first_rust() -> str:
    """The commit that added the first Rust: no port point is older."""
    return git("log", "--diff-filter=A", "--format=%H", "--reverse", "--", "sdk/lib/rust").split()[
        0
    ]


def drift(
    cmakes: tuple[str, ...], c: str, base: str, reg: dict[str, dict], c_tag: str | None = None
) -> dict | None:
    texts = flip_texts(c, cmakes, c_tag)
    rs, dated = rust_files(c, texts, reg, lambda: c_text(c, c_tag, base))
    points = [p for p in (port_point(f) for f in rs) if p]
    if not points:
        # No Rust found, or none with a rewrite in its history: say so instead of dating
        # the row from the CMake comment, which a later comment edit pushes past upstream
        # changes the Rust never had. Its window is every change since the first Rust, which
        # can only be too wide; when that is empty the file hides no drift, wherever its Rust is.
        commits = git("rev-list", "--no-merges", f"{first_rust()}..{base}", "--", c).split()
        kept = [(h, n) for h in commits if (n := real_lines(h, c)) > 0]
        if not kept:
            return None
        return {
            "c": c,
            "rs": rs,
            "dated": "UNLOCATED",
            "crates": [p.name for p in candidate_crates(c, texts, reg)],
            "point": None,
            "commits": kept,
            "cosmetic": len(commits) - len(kept),
            "lines": sum(n for _, n in kept),
        }
    # The earliest: a C split across files is current only where every part is.
    point = min(points, key=lambda h: int(git("show", "-s", "--format=%ct", h) or 0))
    commits = git("rev-list", "--no-merges", f"{point}..{base}", "--", c).split()
    if not commits:
        return None
    claimed = cited(rs)
    real = [(h, real_lines(h, c)) for h in commits]
    kept = [(h, n) for h, n in real if n > 0]
    return {
        "c": c,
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


QUEUE = Path("docs/engineering/active-lanes/flipped-drift-queue.md")

DOC_HEAD = """# Flipped-C drift queue

GENERATED by `python3 tools/flipped_upstream_drift.py --doc {doc}` -- regenerate, don't
hand-edit the counts. The **status** and **owner** columns are yours: regeneration keeps
them per file. Claim a row by writing your lane in **owner**; when you have read it against
the Rust, set **status** to `mirrored` (the Rust already does it), `cosmetic` (nothing to
port) or `REAL` (ported, or owed: say which), and drop the row once its fix lands.

Each row is a flipped C file (Rust owns its symbols; the C may be deleted) that upstream
changed AFTER its Rust was translated. **commits** are those upstream changes, newest first;
**lines** counts their changed lines, ignoring whitespace, blank lines and comments.
Comment- and whitespace-only commits are already filtered out ({cosmetic} of them).
`<sha>(cited)` marks a commit the Rust cites by SHA as ported ({cited} of them): a claim
someone looked, not proof the port is complete. Verify before setting `mirrored`.
**dated** says how the Rust was found: `rust` (the registry or `<stem>.rs`), `map`
(`tools/upstream-c-map.toml`, kept by hand) or `symbols`
(the crate files that define the C's functions); either way the port point is the commit
that last rewrote that `.rs`. UNLOCATED flips (no Rust found, so no port point) are listed
at the end: what we may still lack. What we leave out on purpose is in the same table, with
the reason, and not here.
Method and caveats: the docstring of `tools/flipped_upstream_drift.py`.

Upstream merge-base: `{base}`. {n} files, {lines} changed lines.
"""


def read_claims(doc: Path) -> dict[str, tuple[str, str]]:
    claims: dict[str, tuple[str, str]] = {}
    if not doc.is_file():
        return claims
    for line in doc.read_text().splitlines():
        cells = [x.strip() for x in line.strip().strip("|").split("|")]
        # status and owner are the last two cells of both the drift and UNLOCATED tables.
        if len(cells) >= 4 and cells[0].startswith("`") and cells[0].endswith("`"):
            claims[cells[0].strip("`")] = (cells[-2], cells[-1])
    return claims


def emit_doc(doc: Path, rows: list[dict], base: str, unlocated: list[dict] | None = None) -> None:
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
    gone = unlocated or []
    out.append(f"\n## UNLOCATED: no Rust found ({len(gone)} files)\n")
    out.append(
        "Neither the cohab registry, `<stem>.rs`, nor a symbol search of the crate the flip "
        "names found the Rust, so there is no port point. The commits are every upstream change "
        "since the first Rust landed, so some may predate the port; files with none are left "
        "out. For each, port it, or say in `tools/upstream-c-map.toml` where it is or why we "
        "don't take it, and regenerate.\n"
    )
    if gone:
        out.append(
            "| file | crates searched | commits since the first Rust | lines | status | owner |"
        )
        out.append("|---|---|---|---|---|---|")
        for r in gone:
            crates = ", ".join(f"`{c}`" for c in r.get("crates", [])) or "none"
            status, owner = claims.get(r["c"], ("", ""))
            shown = " ".join(h[:11] for h, _ in r["commits"][:5])
            shown += f" +{len(r['commits']) - 5}" if len(r["commits"]) > 5 else ""
            out.append(f"| `{r['c']}` | {crates} | {shown} | {r['lines']} | {status} | {owner} |")
    else:
        out.append("_none_\n")
    doc.write_text("\n".join(out) + "\n")


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--upstream", default="upstream/master")
    ap.add_argument(
        "--c-tag",
        metavar="REV",
        help=f"tag or commit to read deleted C from, before looking in history (default: {C_TAG})",
    )
    ap.add_argument("--top", type=int, default=40, help="directories to list (0 = all files)")
    ap.add_argument("--doc", type=Path, help="write the review queue as markdown to this path")
    a = ap.parse_args()
    try:
        return run(a)
    except DriftError as e:
        print(f"flipped_upstream_drift: {e}", file=sys.stderr)
        return 2


def missing_rows(claimed: Iterable[str], sources: Container[str]) -> list[str]:
    """Files the old queue lists that are no source any more: rows about to be lost."""
    return sorted(c for c in claimed if c.endswith(SOURCE_SUFFIXES) and c not in sources)


def run(a: argparse.Namespace) -> int:
    c_tag = a.c_tag
    if c_tag:
        git("rev-parse", "--verify", f"{c_tag}^{{commit}}")
    elif git("tag", "--list", C_TAG):
        c_tag = C_TAG
    else:
        print(f"no tag {C_TAG} in this clone: deleted C is read from history")
    base = git("merge-base", "HEAD", a.upstream)
    reg = registry()
    srcs, third_party, prose = flipped_sources(
        commented_sources(), reg, tree_sources(base), deleted_sources(), live_sources()
    )
    queue = a.doc or QUEUE
    lost = missing_rows(read_claims(queue if queue.is_absolute() else REPO / queue), srcs)
    if lost:
        raise DriftError(
            f"{len(lost)} file(s) in {queue} are on no list any more, so their rows would "
            f"vanish: {', '.join(lost)}. Delete a row by hand if it is finished."
        )
    # A file no upstream commit has touched since the first Rust has no drift (no port point
    # is older): one walk decides that for all of them, instead of three git runs for each.
    log = git("log", "--no-merges", "--no-renames", "--format=", "--name-only",
              f"{first_rust()}..{base}")  # fmt: skip
    touched = set(log.splitlines())
    located, reasons = c_map()
    unused = unused_entries(located, reasons, srcs)
    if unused:
        raise DriftError(f"{C_MAP} has entries that match no source: {', '.join(unused)}")
    skipped = {c: why for c in srcs if c in touched and (why := left_out(c, reasons))}
    todo = [(c, cmakes) for c, cmakes in srcs.items() if c in touched and c not in skipped]
    with ThreadPoolExecutor(16) as ex:
        found = [r for r in ex.map(lambda s: drift(s[1], s[0], base, reg, c_tag), todo) if r]
    changed_third_party = sum(c in touched for c in third_party)
    unlocated = sorted((r for r in found if r["dated"] == "UNLOCATED"), key=lambda r: r["c"])
    rows = [r for r in found if r["commits"] and r["dated"] != "UNLOCATED"]
    cosmetic_only = len(found) - len(rows) - len(unlocated)
    by_symbols = sum(r["dated"] == "symbols" for r in rows)
    print(
        f"{len(srcs)} flipped C sources; {len(rows)} with real upstream changes the Rust was not "
        f"translated from ({cosmetic_only} more had only cosmetic ones; {by_symbols} located by "
        f"symbols); {len(unlocated)} UNLOCATED (no Rust found, changed since "
        f"the first Rust) (upstream merge-base {base[:11]})"
    )
    gone = sum(not (REPO / c).is_file() for c in srcs)
    print(
        f"{gone} of the sources are no longer in our tree. Left out: {len(third_party)} "
        f"third-party files that upstream has and no CMake file of ours names "
        f"({changed_third_party} changed), {len(skipped)} changed files that "
        f"{C_MAP} gives a reason for, {len(prose)} names in comments that never were a file"
    )
    if a.doc is not None:
        doc = a.doc if a.doc.is_absolute() else REPO / a.doc
        emit_doc(doc, rows, base, unlocated)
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
