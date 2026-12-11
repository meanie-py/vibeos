"""`translate --fn` accumulates repeats instead of keeping only the last one."""

from __future__ import annotations

import argparse

from rustconv.__main__ import _CommaAppend


def _parse(argv: list[str]) -> argparse.Namespace:
    p = argparse.ArgumentParser()
    p.add_argument("--fn", dest="fn", action=_CommaAppend)
    return p.parse_args(argv)


def test_repeated_fn_flags_accumulate():
    assert _parse(["--fn", "a", "--fn", "b,c", "--fn", "d"]).fn == "a,b,c,d"


def test_single_and_absent_fn_are_unchanged():
    assert _parse(["--fn", "a,b"]).fn == "a,b"
    assert _parse([]).fn is None
