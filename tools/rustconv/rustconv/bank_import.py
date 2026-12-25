"""Bring a module's paid response banks over from a sibling worktree.

Each worktree keeps its own `tools/rustconv/.responses/`, so a module ported in one lane is a
total cache miss in the next: cicero's 2026-10-16 regeneration in `vibeos-cpp-cluster` found
every one of its 15 units empty, because its 2026-10-10 purchase lives in
`vibeos-msvcrt-homebrew`. The banks are keyed by content (each entry carries the hash of the
C body it answers), so they are safe to share; what is not safe is WRITING into another
worktree (AGENTS.md "fleet isolation"). So this only ever reads the sibling and writes here,
copies only what is missing, and never replaces a file that differs -- that is reported.
"""

from __future__ import annotations

import json
import os
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

MANIFEST = "manifest.json"
SOURCE_CLAIM = ".source"


@dataclass
class ImportReport:
    namespaces: list[str] = field(default_factory=list)
    files: int = 0
    entries: int = 0
    conflicts: list[str] = field(default_factory=list)
    foreign: list[str] = field(default_factory=list)  # claimed by a different source file


def namespace_bases(units: list[Path]) -> dict[str, Path]:
    """`<dir>__<stem>` (the prefix of every bank namespace a unit can own) -> the unit.
    The flags suffix (`__factseal_v1__callseal_v1`) varies with the run, so it is matched."""
    return {f"{u.parent.name}__{u.stem}": u for u in units}


def _owns(ns: str, base: str) -> bool:
    return ns == base or ns.startswith(base + "__")


def _claim(d: Path) -> str | None:
    f = d / SOURCE_CLAIM
    return f.read_text().strip() if f.is_file() else None


def _same_source(a: str | None, b: str | None, repo: Path) -> bool:
    if a is None or b is None:
        return True

    def norm(s: str) -> str:
        p = Path(s)
        return str((p if p.is_absolute() else repo / p).resolve())

    return norm(a) == norm(b)


def import_banks(
    units: list[Path], src: Path, dst: Path, repo: Path, *, dry_run: bool = False
) -> ImportReport:
    """Merge the namespaces of *units* from the bank dir *src* into *dst*."""
    rep = ImportReport()
    bases = namespace_bases(units)
    if not src.is_dir():
        return rep
    for d in sorted(p for p in src.iterdir() if p.is_dir()):
        base = next((b for b in bases if _owns(d.name, b)), None)
        if base is None:
            continue
        mine = dst / d.name
        unit_claim = str(bases[base])
        if not _same_source(_claim(d), unit_claim, repo) or not _same_source(
            _claim(mine), _claim(d), repo
        ):
            rep.foreign.append(d.name)
            continue
        theirs_manifest = _load(d / MANIFEST)
        mine_manifest = _load(mine / MANIFEST)
        copied: set[str] = set()
        for f in sorted(d.iterdir()):
            if f.name == MANIFEST or not f.is_file():
                continue
            target = mine / f.name
            if target.exists():
                if target.read_bytes() != f.read_bytes() and f.name != SOURCE_CLAIM:
                    rep.conflicts.append(f"{d.name}/{f.name}")
                continue
            rep.files += 1
            copied.add(f.name)
            if not dry_run:
                mine.mkdir(parents=True, exist_ok=True)
                target.write_bytes(f.read_bytes())
        # An entry is taken only when this bank has none for the name, and its file is
        # here now with the sibling's bytes (copied above, or already identical).
        merged = dict(mine_manifest)
        for name, entry in theirs_manifest.items():
            if name in merged:
                continue
            body = entry.get("file", "")
            here, there = mine / body, d / body
            if not body or not there.is_file():
                continue
            if body in copied or (here.is_file() and here.read_bytes() == there.read_bytes()):
                merged[name] = entry
                rep.entries += 1
        if len(merged) != len(mine_manifest) or copied:
            rep.namespaces.append(d.name)
            if not dry_run and len(merged) != len(mine_manifest):
                mine.mkdir(parents=True, exist_ok=True)
                tmp = mine / (MANIFEST + ".tmp")
                tmp.write_text(json.dumps(merged, indent=1, sort_keys=True))
                os.replace(tmp, mine / MANIFEST)
    return rep


def _load(p: Path) -> dict:
    try:
        return json.loads(p.read_text())
    except (OSError, ValueError):
        return {}


def sibling_bank_dirs(repo: Path) -> list[Path]:
    """Every OTHER worktree's `.responses`, from `git worktree list`."""
    try:
        out = subprocess.run(
            ["git", "-C", str(repo), "worktree", "list", "--porcelain"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        return []
    roots = [Path(ln.split(" ", 1)[1]) for ln in out.splitlines() if ln.startswith("worktree ")]
    here = repo.resolve()
    return [
        r / "tools" / "rustconv" / ".responses"
        for r in roots
        if r.resolve() != here and (r / "tools" / "rustconv" / ".responses").is_dir()
    ]


def banked_elsewhere(units: list[Path], names: set[str], repo: Path) -> dict[Path, int]:
    """For a refusal message: which sibling banks hold how many of *names* for *units*."""
    bases = namespace_bases(units)
    found: dict[Path, int] = {}
    for bank in sibling_bank_dirs(repo):
        hit: set[str] = set()
        for d in bank.iterdir():
            if d.is_dir() and any(_owns(d.name, b) for b in bases):
                hit |= names & set(_load(d / MANIFEST))
        if hit:
            found[bank.parent.parent.parent] = len(hit)
    return found


def staging_root() -> Path:
    return Path(os.environ.get("VIBEOS_RUST_STAGING", str(Path.home() / "vibeos-rust-staging")))


def _holds_work(entry: Path) -> bool:
    """A staging entry that could hold something bought: a file, or a directory with any file
    that is not a log. A directory made only to hold a translate's log (shimgvw's, created
    by `mkdir` just before its first buy) has nothing to import, and counting it refused that
    very buy as a re-buy of itself."""
    if not entry.is_dir():
        return True
    return any(f.is_file() and f.suffix != ".log" for f in entry.rglob("*"))


def units_banked_elsewhere(
    units: list[Path], repo: Path, *, banks: list[Path] | None = None, staging: Path | None = None
) -> dict[Path, list[str]]:
    """Where a module's units were already bought: before paying, not after a miss.

    Every sibling worktree's bank namespace a unit owns (same `.source` claim, or none) with
    at least one banked body, plus `~/vibeos-rust-staging/<dir>*` for the unit's module dir.
    avifil32 was nearly bought twice (2026-12-09): its 11 runs were banked in
    vibeos-conformance, and the only pre-buy check was a person remembering to look.
    Returns {sibling root or staging dir: [namespace or entry names]}; empty means fresh.
    """
    bases = namespace_bases(units)
    found: dict[Path, list[str]] = {}
    for bank in sibling_bank_dirs(repo) if banks is None else banks:
        if not bank.is_dir():
            continue
        for d in sorted(p for p in bank.iterdir() if p.is_dir()):
            base = next((b for b in bases if _owns(d.name, b)), None)
            if base is None or not _same_source(_claim(d), str(bases[base]), repo):
                continue
            if _load(d / MANIFEST):
                found.setdefault(bank.parent.parent.parent, []).append(d.name)
    stage = staging_root() if staging is None else staging
    mods = sorted({u.parent.name for u in units})
    if stage.is_dir():
        for p in sorted(stage.iterdir()):
            # A staged translation is a directory or a `.rs`. A loose log or note that only
            # shares the prefix (`msxml3-buy.log`, written by the very run being checked)
            # is not one: counting it refused msxml3's first buy on 2026-12-10.
            if p.is_file() and p.suffix != ".rs":
                continue
            if any(p.name == m or p.name.startswith((m + "-", m + "_")) for m in mods) and (
                _holds_work(p)
            ):
                found.setdefault(stage, []).append(p.name)
    return found


__all__ = [
    "ImportReport",
    "banked_elsewhere",
    "import_banks",
    "namespace_bases",
    "sibling_bank_dirs",
    "staging_root",
    "units_banked_elsewhere",
]
