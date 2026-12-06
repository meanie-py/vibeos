"""Lower a C `do { .. } while (c);` whose OWN `continue` jumps to its condition, BEFORE the model.

C's `continue` in a do-while runs the condition; Rust's `continue` in a `loop` does not, and a
model asked to translate the shape gets it wrong in a direction that compiles: tftpd's
1,015-line `processRequest` (`do { .. continue .. } while (cleanReq(&req));`) came back with the
condition pasted at 31 of its `continue`s, several inside inner loops where the pasted `break`
leaves the wrong loop. The rewrite is exact C, so every later stage (seals, audits, cache key)
reads ordinary C:

    { int rustconv_dw_brk_N = 0;          // only when the body has an own `break`
      for (;;) {
        do { B' } while (0);               // own `continue` -> `break;`
        if (rustconv_dw_brk_N || !(c)) break;   // own `break` -> `{ brk = 1; break; }`
      } }

`do { .. } while (0)` with plain `break`s is the shape every model renders as `loop { ..; break }`.
Refused (a hard error, never a skip) where the rewrite cannot be exact: an own `continue` or
`break` inside a `switch` (C's `break` there means the switch), or a braceless nested loop/switch
body the scanner cannot delimit.
"""

from __future__ import annotations

import re

_COMMENT_OR_STRING = re.compile(
    r"//[^\n]*|/\*.*?\*/|L?\"(?:\\.|[^\"\\])*\"|L?'(?:\\.|[^'\\])'", re.S
)
_NESTED_OPEN = re.compile(r"\b(?:do\b|for\s*\(|while\s*\(|switch\s*\()")
_JUMP = re.compile(r"\b(continue|break)\s*;")


class DoWhileLowerError(ValueError):
    """The do-while's own jumps cannot be lowered exactly; translate refuses the body."""


_DIRECTIVE = re.compile(r"^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b")
_STRUCTURE = re.compile(r"[{}]|\b(?:continue|break|for|while|do|switch)\b")


def _blank(line: str) -> str:
    return re.sub(r"[^\n]", " ", line)


def _mask_preprocessor(text: str) -> tuple[str, list[tuple[int, int]]]:
    """Dead `#if` arms blanked, LENGTH PRESERVED; directive lines blanked too.

    tftpd keeps both arms of `#ifdef __REACTOS__ / for (...) / #else / for (...) / #endif`
    above ONE body; read as C, the first header became a braceless loop and the body's
    `break`s were charged to the do-while. `dead_regions.cond_truth` settles what it can (the
    tree-wide `__REACTOS__` above). An arm it cannot settle is left as text, and its lines
    that hold a brace, loop, switch or jump are returned: `lower` refuses a do-while whose
    body contains one, since it could change which loop a jump belongs to."""
    from .dead_regions import cond_truth

    out: list[str] = []
    unsettled: list[tuple[int, int]] = []
    pos = 0
    # per open #if: [truth of the current arm (True/False/None), some earlier arm was True]
    stack: list[list[bool | None]] = []
    for line in text.splitlines(keepends=True):
        d = _DIRECTIVE.match(line)
        if d:
            kind = d.group(1)
            if kind in ("if", "ifdef", "ifndef"):
                t = cond_truth(line.strip())
                stack.append([t, t is True])
            elif kind == "elif" and stack:
                top = stack[-1]
                top[0] = False if top[1] else None
            elif kind == "else" and stack:
                top = stack[-1]
                top[0] = False if top[1] else (True if top[0] is False else None)
            elif kind == "endif" and stack:
                stack.pop()
            out.append(_blank(line))
            pos += len(line)
            continue
        arms = [t for t, _ in stack]
        if False in arms:
            out.append(_blank(line))
        else:
            if None in arms and _STRUCTURE.search(line):
                unsettled.append((pos, pos + len(line)))
            out.append(line)
        pos += len(line)
    return "".join(out), unsettled


def _mask(text: str) -> tuple[str, list[tuple[int, int]]]:
    """Comments and literals blanked to spaces, then dead `#if` arms: LENGTH PRESERVED so
    indexes map back to the original text. Also the unsettled structural lines."""
    text = _COMMENT_OR_STRING.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    return _mask_preprocessor(text)


def _match(text: str, i: int, open_ch: str, close_ch: str) -> int:
    depth = 0
    for k in range(i, len(text)):
        if text[k] == open_ch:
            depth += 1
        elif text[k] == close_ch:
            depth -= 1
            if depth == 0:
                return k
    return -1


def _skip_ws(text: str, i: int) -> int:
    while i < len(text) and text[i].isspace():
        i += 1
    return i


def _do_while_at(m: str, i: int) -> tuple[int, int, int, int] | None:
    """For `do {` at `i`: (open brace, close brace, cond open paren, end after `;`)."""
    j = _skip_ws(m, i + 2)
    if j >= len(m) or m[j] != "{":
        return None
    close = _match(m, j, "{", "}")
    if close < 0:
        return None
    w = _skip_ws(m, close + 1)
    if not m.startswith("while", w) or (w + 5 < len(m) and (m[w + 5].isalnum() or m[w + 5] == "_")):
        return None
    p = _skip_ws(m, w + 5)
    if p >= len(m) or m[p] != "(":
        return None
    pe = _match(m, p, "(", ")")
    s = _skip_ws(m, pe + 1) if pe >= 0 else -1
    if s < 0 or s >= len(m) or m[s] != ";":
        return None
    return j, close, p, s + 1


def _nested_extent(m: str, n: re.Match[str], limit: int) -> tuple[int, int]:
    """[start, end] of the nested loop/switch statement `n` opens, within `m[:limit]`."""
    if n.group(0).startswith("do"):
        j = _skip_ws(m, n.end())
        if j >= limit or m[j] != "{":
            raise DoWhileLowerError("a braceless nested `do` body")
        return n.start(), _match(m, j, "{", "}")
    pe = _match(m, n.end() - 1, "(", ")")
    j = _skip_ws(m, pe + 1)
    if j < limit and m[j] == "{":
        return n.start(), _match(m, j, "{", "}")
    if n.group(0).startswith("while") and m[j : j + 1] == ";":
        return n.start(), j  # the `while (c);` closing a nested do-while, or an empty loop
    semi = m.find(";", j)
    if semi < 0 or semi >= limit or "{" in m[j:semi]:
        raise DoWhileLowerError("a braceless nested loop/switch body the scanner cannot delimit")
    return n.start(), semi


def _own_jumps(m: str, lo: int, hi: int) -> list[tuple[int, int, str]]:
    """(start, end, kind) of each `continue;`/`break;` in m[lo:hi] that belongs to THIS loop."""
    loops: list[tuple[int, int]] = []
    switches: list[tuple[int, int]] = []
    for n in _NESTED_OPEN.finditer(m, lo, hi):
        if any(a < n.start() <= b for a, b in loops):
            continue  # inside a nested loop already: its jumps are its own
        a, b = _nested_extent(m, n, hi)
        (switches if n.group(0).startswith("switch") else loops).append((a, b))
    own = []
    for j in _JUMP.finditer(m, lo, hi):
        if any(a < j.start() <= b for a, b in loops):
            continue
        if any(a < j.start() <= b for a, b in switches):
            if j.group(1) == "continue":
                raise DoWhileLowerError(
                    "an own `continue` inside a `switch`: `break` there would leave the switch"
                )
            continue  # a switch's own `break`
        own.append((j.start(), j.end(), j.group(1)))
    return own


def lower(c_body: str) -> tuple[str, int]:
    """The body with every continue-carrying do-while lowered, and how many were."""
    text, count = c_body, 0
    if not re.search(r"\bdo\b", text) or not re.search(r"\bcontinue\b", text):
        return text, count
    while True:
        m, unsettled = _mask(text)
        found = None
        # innermost first: the LAST `do` whose own jumps include a `continue`
        for d in reversed(list(re.finditer(r"\bdo\b", m))):
            dw = _do_while_at(m, d.start())
            if dw is None or not re.search(r"\bcontinue\b", text[dw[0] : dw[1]]):
                continue
            bad = next((a for a, b in unsettled if dw[0] < a < dw[1]), None)
            if bad is not None:
                line = text[bad : text.find("\n", bad)].strip()
                raise DoWhileLowerError(
                    f"control flow inside a preprocessor arm the scanner cannot settle: {line}"
                )
            jumps = _own_jumps(m, dw[0] + 1, dw[1])
            if any(k == "continue" for _, _, k in jumps):
                found = (d.start(), dw, jumps)
                break
        if found is None:
            return text, count
        start, (bo, bc, po, end), jumps = found
        brk = f"rustconv_dw_brk_{count}"
        has_break = any(k == "break" for _, _, k in jumps)
        body = text[bo + 1 : bc]
        for s, e, kind in sorted(jumps, reverse=True):
            s, e = s - bo - 1, e - bo - 1
            body = (
                body[:s]
                + ("break;" if kind == "continue" else f"{{ {brk} = 1; break; }}")
                + body[e:]
            )
        cond = text[po + 1 : _match(m, po, "(", ")")]
        test = f"{brk} || !({cond})" if has_break else f"!({cond})"
        new = (
            ("{ int " + brk + " = 0; " if has_break else "{ ")
            + "for (;;) { do {"
            + body
            + "} while (0); if ("
            + test
            + ") break; } }"
        )
        text = text[:start] + new + text[end:]
        count += 1
