#!/usr/bin/env python3
"""Per-subtest counts from a fontgrade (apitest sweep) serial log, and a before/after diff.

    summarize.py RUN_SERIAL.log                 # one table
    summarize.py --diff BEFORE.log AFTER.log    # rows whose counts changed, then totals

A row is `suite subtest executed todo failures skipped`, taken from the wine-test summary
line every subtest prints at exit. A subtest that printed no summary (it was cut off or
crashed) is reported as MISSING, never as zero: a silent subtest is the failure this grade
exists to catch. Failing assertions are also compared, by SITE (`file.c:line`, with how often
it failed), because a count that holds steady can hide one failure trading places with
another. Not by full text: an assertion's message carries the values it saw, and those move with
state the grade does not control. wine_vdmx printed `tmHeight 116 != 39` in some runs and
`0 != 39` in others, depending on arch and on which subtests ran before it. A text diff
would report that as change at an unchanged site. `--text` compares the full lines instead.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

SUMMARY = re.compile(
    r"^\[APITEST:(?P<suite>\S+?)(?: (?P<tag>[^\]]+))?\] (?:\S+: )?(?P<sub>[\w.-]+): "
    r"(?P<n>\d+) tests executed \((?P<todo>\d+) marked as todo, (?:\d+ as flaky, )?"
    r"(?P<fail>\d+) failures?\), (?P<skip>\d+) skipped"
)
FAILED = re.compile(
    r"^\[APITEST:(?P<suite>\S+?)(?: [^\]]+)?\] (?P<what>\S+?:\d+: Test failed: .*)$"
)
TIMEOUT = re.compile(r"^\[APITEST-SWEEP\] TIMEOUT (?P<suite>\S+) (?P<sub>\S+)")


def _records(text: str) -> list[str]:
    """Log lines, re-split at every harness marker. arm64's kernel prints its `[UEXC]`
    user-exception trace with no trailing newline, so the next subtest line lands mid-line
    (AddFontResourceEx's summary did, 2026-12-04) and a line-start match would call it MISSING."""
    out: list[str] = []
    for line in text.splitlines():
        out.extend(re.sub(r"(?<!^)(\[APITEST(?:-SWEEP)?[:\]])", r"\n\1", line).split("\n"))
    return out


def parse(
    log: Path,
) -> tuple[dict[tuple[str, str], tuple[int, int, int, int]], list[str], list[str]]:
    rows: dict[tuple[str, str], tuple[int, int, int, int]] = {}
    fails: list[str] = []
    notes: list[str] = []
    for line in _records(log.read_text(errors="replace")):
        m = SUMMARY.match(line)
        if m:
            key = (m["suite"], m["sub"])
            rows[key] = (int(m["n"]), int(m["todo"]), int(m["fail"]), int(m["skip"]))
            continue
        m = FAILED.match(line)
        if m:
            # Strip the numbers a test prints about itself (handles, addresses) only when
            # comparing lines would otherwise churn: keep the text exact, it is the evidence.
            fails.append(f"{m['suite']} {m['what']}")
            continue
        m = TIMEOUT.match(line)
        if m:
            notes.append(f"TIMEOUT {m['suite']} {m['sub']}")
        if line.startswith("[APITEST-SWEEP] done") or line.startswith("*** BUGCHECK"):
            notes.append(line)
    return rows, fails, notes


def table(rows: dict[tuple[str, str], tuple[int, int, int, int]]) -> list[str]:
    out = [f"{'suite':24} {'subtest':28} {'exec':>6} {'todo':>5} {'fail':>5} {'skip':>5}"]
    for (suite, sub), (n, todo, fail, skip) in sorted(rows.items()):
        out.append(f"{suite:24} {sub:28} {n:6} {todo:5} {fail:5} {skip:5}")
    tot = [sum(v[i] for v in rows.values()) for i in range(4)]
    out.append(f"{'TOTAL':24} {len(rows):<28} {tot[0]:6} {tot[1]:5} {tot[2]:5} {tot[3]:5}")
    return out


def _counted(lines: list[str], by_site: bool) -> set[str]:
    """`<key> xCOUNT` per failing assertion: the key is `suite file.c:N` by site, else the line."""
    counts: dict[str, int] = {}
    for line in lines:
        key = line
        if by_site:
            suite, what = line.split(" ", 1)
            key = f"{suite} {what.split(': Test failed', 1)[0]}"
        counts[key] = counts.get(key, 0) + 1
    return {f"{key} x{n}" for key, n in counts.items()}


def _fmt(v: tuple[int, int, int, int] | None) -> str:
    return "MISSING" if v is None else "exec={} todo={} fail={} skip={}".format(*v)


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("logs", nargs="+", type=Path)
    ap.add_argument("--diff", action="store_true", help="compare exactly two logs: BEFORE AFTER")
    ap.add_argument("--text", action="store_true", help="--diff failing assertions by full text")
    args = ap.parse_args()
    if not args.diff:
        for log in args.logs:
            rows, _, notes = parse(log)
            print(f"== {log}")
            print("\n".join(table(rows)))
            print("\n".join(notes))
        return 0
    if len(args.logs) != 2:
        ap.error("--diff takes BEFORE AFTER")
    (b, bf, bn), (a, af, an) = parse(args.logs[0]), parse(args.logs[1])
    changed = 0
    for key in sorted(set(b) | set(a)):
        if b.get(key) != a.get(key):
            changed += 1
            print(f"{key[0]} {key[1]}: {_fmt(b.get(key))}  ->  {_fmt(a.get(key))}")
    bs, as_ = _counted(bf, not args.text), _counted(af, not args.text)
    gone, new = sorted(bs - as_), sorted(as_ - bs)
    print(f"\n{changed} subtest rows changed; failing assertions: {len(new)} new, {len(gone)} gone")
    for line in new:
        print(f"  NEW   {line}")
    for line in gone:
        print(f"  GONE  {line}")
    print("before:", *bn, sep="\n  ")
    print("after:", *an, sep="\n  ")
    return 1 if any(a.get(k) is None for k in b) else 0


if __name__ == "__main__":
    sys.exit(main())
