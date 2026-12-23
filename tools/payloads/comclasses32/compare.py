#!/usr/bin/env python3
"""compare.py NATIVE.log WOW64.log: the classes a 32-bit process can use natively and not under WoW64."""

import re
import sys
from pathlib import Path

LINE = re.compile(r"\[COMCLASSES\] (\{[0-9A-Fa-f-]+\}) (no-inproc-server|load=(\d+) class=([0-9a-f]{8}) (.*))")


def classes(path: str) -> dict[str, tuple[str, str]]:
    """Class id -> (what happened, server file name)."""
    text = Path(path).read_text(errors="replace")
    if "[COMCLASSES] done classes=" not in text:
        sys.exit(f"{path}: the walk did not finish")
    out = {}
    for m in LINE.finditer(text):
        if m[2] == "no-inproc-server":
            out[m[1].lower()] = ("no in-proc server", "")
        else:
            state = f"load error {m[3]}" if m[3] != "0" else "ok" if m[4] == "00000000" else f"class {m[4]}"
            out[m[1].lower()] = (state, m[5].strip().rsplit("\\", 1)[-1].lower())
    return out


def main() -> int:
    native, wow = classes(sys.argv[1]), classes(sys.argv[2])
    absent = ("not registered", "")
    for name, side in (("native", native), ("WoW64", wow)):
        print(f"{name}: {len(side)} classes, {sum(s == 'ok' for s, _ in side.values())} usable")
    worse = {c: (n, wow.get(c, absent)) for c, n in native.items() if n[0] == "ok" and wow.get(c, absent)[0] != "ok"}
    better = sum(s == "ok" and native.get(c, absent)[0] != "ok" for c, (s, _) in wow.items())
    print(f"usable natively and not under WoW64: {len(worse)}; the other way round: {better}")
    for c, (n, w) in sorted(worse.items(), key=lambda kv: kv[1][0][1]):
        print(f"  {c} {n[1]}: {w[0]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
