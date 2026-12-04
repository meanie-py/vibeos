#!/usr/bin/env python3
"""Per-subtest counts from a fontgrade (apitest sweep) serial log, and a before/after diff.

    summarize.py RUN_SERIAL.log                 # one table
    summarize.py --diff BEFORE.log AFTER.log    # rows whose counts changed, then totals

A row is `suite subtest executed todo failures skipped`, taken from the wine-test summary
line every subtest prints at exit. A subtest that printed no summary (it was cut off or
crashed) is reported as MISSING, never as zero: a silent subtest is the failure this grade
exists to catch. The failing assertion LINES are also compared, because a count that holds
steady can hide one failure trading places with another.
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
FAILED = re.compile(r"^\[APITEST:(?P<suite>\S+?)(?: [^\]]+)?\] (?P<what>\S+?:\d+: Test failed: .*)$")
LAUNCHED = re.compile(r"^\[APITEST-SWEEP\] (?:run|launch(?:ing)?) (?P<suite>\S+\.exe)(?: (?P<sub>\S+))?")
TIMEOUT = re.compile(r"^\[APITEST-SWEEP\] TIMEOUT (?P<suite>\S+) (?P<sub>\S+)")


def parse(log: Path) -> tuple[dict[tuple[str, str], tuple[int, int, int, int]], set[str], list[str]]:
    rows: dict[tuple[str, str], tuple[int, int, int, int]] = {}
    fails: set[str] = set()
    notes: list[str] = []
    for line in log.read_text(errors="replace").splitlines():
        m = SUMMARY.match(line)
        if m:
            key = (m["suite"], m["sub"])
            rows[key] = (int(m["n"]), int(m["todo"]), int(m["fail"]), int(m["skip"]))
            continue
        m = FAILED.match(line)
        if m:
            # Strip the numbers a test prints about itself (handles, addresses) only when
            # comparing lines would otherwise churn: keep the text exact, it is the evidence.
            fails.add(f"{m['suite']} {m['what']}")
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


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("logs", nargs="+", type=Path)
    ap.add_argument("--diff", action="store_true", help="compare exactly two logs: BEFORE AFTER")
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
            fmt = lambda v: "MISSING" if v is None else "exec=%d todo=%d fail=%d skip=%d" % v  # noqa: E731
            print(f"{key[0]} {key[1]}: {fmt(b.get(key))}  ->  {fmt(a.get(key))}")
    gone, new = sorted(bf - af), sorted(af - bf)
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
