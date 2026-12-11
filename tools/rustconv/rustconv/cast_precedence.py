"""`x as T << n` and `x as T < y`: parenthesize the cast's TYPE so the body parses.

C's `(int)x << n` lowers naturally to `x as c_int << n`, and rustc refuses it: after `as`,
a `<` is read as the start of generic arguments for `T` ("`<<` is interpreted as a start of
generic arguments for `c_int`, not a shift"). The meaning is never in doubt -- a cast target
in a translated C body is a primitive or pointer type, which takes no generic arguments --
so this is a pure spelling repair. `as (T)` is a parenthesized type: the operand needs no
locating, and the result is the same expression rustc would build from `(x as T) << n`.

oleaut32's wine-11.19 `ITypeLib2_Constructor_SLTG` was refused by the parse audit for one
such site in an otherwise good 300-line body. `<=` and `<<=` lex as single tokens and parse
fine, so they are left alone. Strings, chars and comments are skipped.
"""

from __future__ import annotations

import re

_TYPE = r"(?:\*\s*(?:const|mut)\s+)*(?:[A-Za-z_]\w*::)*[A-Za-z_]\w*"

_TOKEN = re.compile(
    r"//[^\n]*"  # line comment
    r"|/\*.*?\*/"  # block comment
    r'|b?"(?:[^"\\]|\\.)*"'  # string / byte string
    r"|b?'(?:[^'\\\n]|\\.){1,10}'"  # char / byte char (a lifetime has no closing quote)
    r"|\bas\s+(?P<ty>" + _TYPE + r")(?P<ws>\s*)(?=<<(?!=)|<(?![=<]))",
    re.S,
)


def parenthesize_cast_targets(rust: str) -> str:
    """`as T <<` -> `as (T) <<`, and the same before a `<` comparison."""

    def sub(m: re.Match[str]) -> str:
        if m.group("ty") is None:
            return m.group(0)
        return f"as ({m.group('ty')}){m.group('ws')}"

    return _TOKEN.sub(sub, rust)
