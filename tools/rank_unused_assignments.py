#!/usr/bin/env python3
"""Rank rustc's `unused_assignments` sites by whether the C READ them.

The ranker is native: `tools/codegen rank-unused-assignments` (vibeos_codegen::rank_unused)
-- the tree-sitter C/C++ and Rust match and the structural C liveness. Proven
byte-identical against this file's last full version (163d04ece65) on stdout, stderr and
exit code, in snippet-relocation and receipt (exact) mode, on 87 real sites. One fix on the
way: the Python crashed in exact mode on the first warning (of any lint) whose path was
absolute, such as a generated `/tmp/vibeos/.../out/*.rs`.

    tools/codegen rank-unused-assignments <full.log x3> [--verdict V] [--crate C] [--json]

This module is a COMPATIBILITY FACADE: running it execs that command with the same
arguments, and `parser` / `text` stay importable because apply_dead_assignments.py
re-parses the Rust with them. Delete this file when that tool is ported.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Any, NoReturn

REPO = Path(__file__).resolve().parent.parent

_PARSERS: dict[str, Any] = {}


def parser(lang: str) -> Any:
    if lang not in _PARSERS:
        from tree_sitter import Language, Parser

        if lang == "rust":
            import tree_sitter_rust as m
        elif lang == "c":
            import tree_sitter_c as m
        else:
            import tree_sitter_cpp as m
        _PARSERS[lang] = Parser(Language(m.language()))
    return _PARSERS[lang]


def text(n: Any) -> str:
    return n.text.decode("utf8", "replace")


def main() -> NoReturn:
    tool = REPO / "tools" / "codegen"
    try:
        os.execv(str(tool), [str(tool), "rank-unused-assignments", *sys.argv[1:]])
    except OSError as error:
        raise SystemExit(f"cannot launch native ranker {tool}: {error}") from error


if __name__ == "__main__":
    main()
