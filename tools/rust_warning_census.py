#!/usr/bin/env python3
"""Census of the rustc warnings a build emitted, sorted by whether they can be a BUG.

The census is native: `tools/codegen warning-census` (vibeos_codegen::warning_census) --
tiers, build-dir and artifact-store reads, `--lint` toolchain checks, `--json`. Proven
byte-identical against this file's last full version (40c69f8b351) on stdout, stderr and
exit code across logs, build dirs, the stale refusal, the store diagnostics read and
`--json`.

    tools/codegen warning-census build-i386 build-amd64 build-arm64 --recheck-store-hits

This module is a COMPATIBILITY FACADE: running it execs that command with the same
arguments, and the build-LOG parser (Site, template, parse_log, attribute, merge, arch_of)
stays importable because rank_unused_assignments.py ranks sites parsed with it. Delete
this file when that tool is ported.
"""

from __future__ import annotations

import os
import re
import sys
from collections import defaultdict
from dataclasses import dataclass, field
from pathlib import Path
from typing import NoReturn

REPO = Path(__file__).resolve().parent.parent

_HEAD = re.compile(r"^warning: (?P<msg>.+)$")
_SUMMARY = re.compile(
    r"^warning: `(?P<crate>[^`]+)` \((?P<kind>[^)]+)\) generated (?P<n>\d+) warnings?"
)
_LOC = re.compile(r"^\s*--> (?P<path>[^:\s]+):(?P<line>\d+):(?P<col>\d+)")
_NOTE = re.compile(r"#\[warn\((?P<lint>[a-z0-9_]+)\)\]")
_BACKTICK = re.compile(r"`[^`]*`")
_NUM = re.compile(r"\b\d+\b")


_LIST = re.compile(r"`_`(?:(?:, | and |, and | or |, or )`_`)+")
_PLURAL = re.compile(
    r"\b(import|variant|field|function|method|constant|associated item|macro|label)s\b"
)


def template(msg: str) -> str:
    """The message with its specifics blanked: `unused imports: `A`, `B`, and `C`` and
    `unused import: `D`` are one shape, so a list collapses and a plural folds."""
    t = _NUM.sub("N", _BACKTICK.sub("`_`", msg))
    return _PLURAL.sub(r"\1", _LIST.sub("`_`", t)).strip()


# Messages whose first occurrence in a log may carry no note at all (the note went to an
# earlier invocation of the same crate, or the shape varies by pluralization in a way no
# template catches). Consulted ONLY when no annotated block taught the template -- a
# taught template always wins, so this cannot override what rustc itself said.
_FALLBACK = [
    (re.compile(r"^unused imports?: "), "unused_imports"),
    (re.compile(r" is never read$"), "unused_assignments"),
    (re.compile(r"should have an upper camel case name$"), "non_camel_case_types"),
    (re.compile(r"should have a snake case name$"), "non_snake_case"),
    (re.compile(r"should have an upper case name$"), "non_upper_case_globals"),
    (re.compile(r" (is|are) never (used|constructed|read)"), "dead_code"),
    (re.compile(r"^unnecessary parentheses"), "unused_parens"),
    (re.compile(r"^unnecessary braces"), "unused_braces"),
    (re.compile(r"^unused variables?: "), "unused_variables"),
    (re.compile(r"^variable does not need to be mutable$"), "unused_mut"),
    (re.compile(r"^unnecessary `unsafe` block$"), "unused_unsafe"),
    (re.compile(r"^unused label$"), "unused_labels"),
    (re.compile(r"^unnecessary transmute$"), "unnecessary_transmutes"),
]


@dataclass
class Site:
    path: str
    line: int
    col: int
    msg: str
    lint: str | None
    snippet: str = ""
    arches: set[str] = field(default_factory=set)

    @property
    def crate(self) -> str:
        return self.path.split("/", 1)[0]

    def key(self) -> tuple:
        return (self.path, self.line, self.col, template(self.msg))


def parse_log(text: str) -> tuple[list[Site], dict[str, int]]:
    """(warning sites in order, {crate: warnings rustc says it generated})."""
    sites: list[Site] = []
    claimed: dict[str, int] = {}
    cur: Site | None = None
    want_snippet = False
    for raw in text.splitlines():
        line = raw.rstrip()
        m = _SUMMARY.match(line)
        if m:
            cur = None
            # The same crate is reported once per cargo invocation that builds it; keep
            # the largest claim rather than summing repeats of one crate.
            claimed[m["crate"]] = max(claimed.get(m["crate"], 0), int(m["n"]))
            continue
        m = _HEAD.match(line)
        if m:
            cur = Site("", 0, 0, m["msg"], None)
            want_snippet = False
            continue
        if line.startswith("error"):
            cur = None
            continue
        if cur is None:
            continue
        if not cur.path:
            m = _LOC.match(line)
            if m:
                cur.path, cur.line, cur.col = m["path"], int(m["line"]), int(m["col"])
                sites.append(cur)
                want_snippet = True
            continue
        if want_snippet:
            sm = re.match(rf"^\s*{cur.line}\s+\|\s?(.*)$", line)
            if sm:
                cur.snippet = sm.group(1).strip()[:160]
                want_snippet = False
        if cur.lint is None:
            m = _NOTE.search(line)
            if m:
                cur.lint = m["lint"]
    return sites, claimed


def attribute(sites: list[Site]) -> None:
    """Fill each un-annotated site's lint from the template an annotated one taught.

    A template taught two DIFFERENT lints is ambiguous and teaches nothing: guessing
    between them would be a confident wrong answer."""
    taught: dict[str, set[str]] = defaultdict(set)
    for s in sites:
        if s.lint:
            taught[template(s.msg)].add(s.lint)
    for s in sites:
        if s.lint is None:
            lints = taught.get(template(s.msg), set())
            if len(lints) == 1:
                s.lint = next(iter(lints))
            elif not lints:
                s.lint = next((lint for rx, lint in _FALLBACK if rx.search(s.msg)), None)


def merge(per_arch: dict[str, list[Site]]) -> list[Site]:
    out: dict[tuple, Site] = {}
    for arch, sites in per_arch.items():
        for s in sites:
            k = s.key()
            if k not in out:
                out[k] = Site(s.path, s.line, s.col, s.msg, s.lint, s.snippet)
            elif out[k].lint is None and s.lint:
                out[k].lint = s.lint
            out[k].arches.add(arch)
    return sorted(out.values(), key=lambda s: (s.path, s.line, s.col))


def arch_of(log: Path) -> str:
    m = re.search(r"-build-(i386|amd64|arm64)", str(log))
    return m.group(1) if m else log.parent.name


def main() -> NoReturn:
    tool = REPO / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "warning-census", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native census {tool}: {error}") from error


if __name__ == "__main__":
    main()
