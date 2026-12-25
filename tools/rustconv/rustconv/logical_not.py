"""C's logical `!x` translated as Rust's BITWISE `!x`, then compared with zero.

`if (!(ChannelBitmap & (1 << i))) continue;` came back from the model as
`if !(ChannelBitmap & (1 << i)) != 0 { continue; }`. It compiles -- `!` on an integer is a
bitwise not in Rust, so `!(x) != 0` is `x != 0xFFFFFFFF` -- and it is true for every channel,
so pciidex enumerated no IDE channels and the `--ata-stack` boot died with BugCheck 0x6B. No
compile error means no repair rule ever sees it.

The shape is decidable from the two sides: if `!(E) != 0` (or `== 0`) compiles, E is an
integer, and the only C that means a bitwise not is `~`. So inside a function whose C never
writes `~` -- or where the C writes `!(E)` with the same operand -- `!(E) != 0` is `(E) == 0`
and `!(E) == 0` is `(E) != 0`. Anything else is reported, never guessed.
"""

from __future__ import annotations

import re
from collections.abc import Mapping
from typing import Protocol


class _Decls(Protocol):
    # Read-only, so a frozen dataclass (pointer_depth.CFunctionDecls) satisfies it.
    @property
    def bitwise_not(self) -> bool: ...
    @property
    def logical_nots(self) -> frozenset[str]: ...


# `!(E)`, or `!f(args)` / `!path::f(args)`: dmime's FreePMsg shipped `!list_empty(..) != 0`
# (always true) because only the parenthesised form was matched. The operand of the call form
# is the whole call; its `(` is the one the match ends on.
_SITE = re.compile(r"!\s*(?:[A-Za-z_][\w:]*\s*)?\(")
_OPERAND_START = re.compile(r"(?:[({,;]|&&|\|\||\bif|\bwhile|\breturn|[^=!<>]=)\s*$")


def _close(text: str, open_idx: int) -> int | None:
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    return None


def _fn_bodies(text: str, methods: bool = False):
    """Each top-level fn's (name, `{` index, `}` index). `methods` also yields the indented
    ones -- an `impl` block's, which is where a C++ module's member functions live."""
    indent = r"[ \t]*" if methods else ""
    for m in re.finditer(
        rf"^{indent}(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]+\"\s+)?fn\s+([A-Za-z_]\w*)\s*\(",
        text,
        re.M,
    ):
        brace = text.find("{", m.end())
        if brace < 0:
            continue
        depth, j = 0, brace
        while j < len(text):
            depth += {"{": 1, "}": -1}.get(text[j], 0)
            if depth == 0:
                break
            j += 1
        yield m.group(1), brace, j


def _block_end(text: str, brace: int) -> int:
    depth = 0
    for j in range(brace, len(text)):
        depth += {"{": 1, "}": -1}.get(text[j], 0)
        if depth == 0:
            return j
    return len(text)


def repair(rust: str, decls: Mapping[str, _Decls]) -> tuple[str, list[str], list[str]]:
    """Returns (text, fixed `fn: count` notes, refused `fn` notes)."""
    edits: list[tuple[int, int, str]] = []
    fixed: list[str] = []
    refused: list[str] = []
    seen: set[int] = set()
    impls = [
        (m.group(1), m.start(), _block_end(rust, rust.find("{", m.end() - 1)))
        for m in re.finditer(r"(?m)^impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?(\w+)[^{\n]*\{", rust)
    ]
    for name, lo, hi in _fn_bodies(rust, methods=True):
        # A method's C is cppapp's lowered `Class__method` (its synthetic unit's name).
        owner = next((c for c, a, b in impls if a < lo < b), None)
        if owner is not None:
            name = f"{owner}__{name}"
        n = 0
        for m in _SITE.finditer(rust, lo, hi):
            # `!=` is not a not; `!(` after an identifier char is a macro call (`ASSERT!(`).
            if m.start() > 0 and (rust[m.start() - 1].isalnum() or rust[m.start() - 1] == "_"):
                continue
            # Only a `!(..)` that STARTS the compared operand. After a binary operator it is a
            # mask -- `x & !(M) != 0` is `(x & ~M) != 0`, since `&` binds tighter than `!=`.
            if not _OPERAND_START.search(rust[lo : m.start()]):
                continue
            close = _close(rust, m.end() - 1)
            if close is None or close > hi:
                continue
            # A field or index chain on the parenthesized head is still the operand:
            # `!(*this_).m_fCapture != 0` is C++'s `if (!m_fCapture)` (portcls's capture
            # streams took the render path: `!1u8` is 254).
            chain = re.match(r"(?:\s*\.\s*[A-Za-z_]\w*(?!\s*\()|\[[^\[\]]*\])*", rust[close + 1 :])
            tail = chain.end() if chain else 0
            cmp = re.match(r"\s*(!=|==)\s*0\b(?!\.|x)", rust[close + 1 + tail :])
            if cmp is None or m.start() in seen:
                continue
            c = decls.get(name)
            if c is None:
                continue
            callee = rust[m.start() + 1 : m.end() - 1].strip()
            if callee:
                inner = callee + rust[m.end() - 1 : close + 1 + tail]
            else:
                inner = rust[m.end() : close] if not tail else rust[m.end() - 1 : close + 1 + tail]
            # The C spelling `!( same operand )` decides the site even where the function
            # uses `~` elsewhere (pciidex's QBR: `Bitmap & ~Seen` two lines above the test).
            same = re.sub(r"\s+", "", re.sub(r"\bas\s+[A-Za-z_]\w*", "", inner))
            if c.bitwise_not and same not in c.logical_nots:
                refused.append(name)
                continue
            op = "==" if cmp.group(1) == "!=" else "!="
            seen.add(m.start())
            new = f"{inner} {op} 0" if callee else f"({inner}) {op} 0"
            edits.append((m.start(), close + 1 + tail + cmp.end(), new))
            n += 1
        if n:
            fixed.append(f"{name}: {n}")
    for start, end, repl in sorted(edits, reverse=True):
        rust = rust[:start] + repl + rust[end:]
    return rust, fixed, sorted(set(refused))
