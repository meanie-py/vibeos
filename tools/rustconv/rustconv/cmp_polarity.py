"""C's `!wcscmp(a, b)` (EQUAL) translated as `wcscmp(a, b) != 0` (NOT equal): the `!` dropped.

msxml3's wine-11.23 re-intake (Haiku) wrote every one of xpath_is_axis_name's thirteen
`if (!wcscmp(name, L"ancestor")) return AXIS_ANCESTOR;` as `if wcscmp(..) != 0 { .. }`, so
any axis name resolved to the FIRST axis in the table and the right name to none; the same
inversion sat in 40-odd property/namespace lookups across the crate. It compiles, and no
repair rule sees it: `logical_not.py` catches the `!` kept as a bitwise not (`!(x) != 0`),
this is the `!` lost.

Decidable from the two texts for the comparator family only (`strcmp`/`wcscmp`/`memcmp`/
`lstrcmpiW`/..), whose result C tests only against zero: `!f(..)` and `f(..) == 0` mean
equal, anything else (`f(..)`, `!= 0`, `< 0`) does not. Sealing keeps every call, in order,
so the k-th `wcscmp` of the C function is the k-th of the Rust one. Where the counts agree
and the polarity at a position differs, a Rust `f(..) != 0` / `== 0` is flipped -- but only
when both sides sit in the same statement shape (the same consequence keyword after an
`if`, the same assignment target): the model may legitimately invert a branch, and
mxwriter's `if (wcsncmp(..)) continue;` came back as `if !(wcsncmp(..) != 0) { *index = i;
return S_OK; }`, correct and opposite in polarity. Anything else is reported, never guessed.

This is integrate's $0 REPAIR. Detection lives in vibeos-lint (`scan_cmp_polarity_vs_c`,
`scan_strcmp_polarity_vs_c`), which `vibeos-cli check` runs on the whole tree.
"""

from __future__ import annotations

import re
from collections.abc import Mapping
from typing import Protocol

from .dead_regions import never_compiled_lines
from .logical_not import _fn_bodies

#: One comparator call: whether it tests for EQUAL, and the key of the statement it sits in
#: (see `_context`).
Call = tuple[bool, str]


class _Decls(Protocol):
    @property
    def cmp_polarity(self) -> Mapping[str, tuple[Call, ...]]: ...


#: Functions whose int result C tests against zero for EQUAL. Not CompareString* (returns
#: CSTR_EQUAL == 2) and not xmlStrEqual (returns 1 for equal).
COMPARATOR = re.compile(
    r"^_?(?:wcs|str|mbs)n?i?cmp$|^_?(?:wcs|str|mbs)n?casecmp$|^_?memi?cmp$|^lstrcmpi?[AW]?$"
    r"|^xmlStrn?(?:case)?cmp$"
)
_CALL = re.compile(r"(!\s*)?\b([A-Za-z_]\w*)\s*\(")
_EQ0 = re.compile(r"\s*==\s*(?:0|FALSE|false)\b")
_NE0 = re.compile(r"\s*!=\s*0\b(?:\s+as\s+[\w:]+)?")
_RUST_EQ0 = re.compile(r"\s*==\s*0(?:\s+as\s+[\w:]+)?\b")


def _close(text: str, open_idx: int) -> int:
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    return -1


def _after(text: str, call_start: int, close: int) -> int:
    """Where a trailing comparison would start: past the `)`s that close parentheses opened
    right before the call -- `((wcsicmp(p, X)) == 0)` tests the call itself."""
    k = call_start
    opened = 0
    while k > 0 and text[k - 1] in " \t\n(":
        k -= 1
        opened += text[k] == "("
    i = close + 1
    while opened:
        j = i
        while j < len(text) and text[j] in " \t\n":
            j += 1
        if j < len(text) and text[j] == ")":
            i = j + 1
            opened -= 1
        else:
            break
    return i


def _first_word(text: str) -> str:
    text = re.sub(r"//[^\n]*|/\*.*?\*/", " ", text, flags=re.S)
    m = re.search(r"[A-Za-z_]\w*", text)
    return re.sub(r"_\d*$", "", m.group(0)) if m else ""


def _context(text: str, call_start: int, close: int, rust: bool) -> str:
    """The statement a call sits in: `if:<first word of the consequence>` for a condition,
    else the statement's first word (`return`, an assignment target)."""
    depth = 0
    i = call_start - 1
    while i >= 0:
        c = text[i]
        if c in ")]":
            depth += 1
        elif c in "([":
            depth -= 1
        elif c in ";{}" and depth <= 0:
            break
        i -= 1
    prefix = text[i + 1 : call_start]
    # A label or a bare `else` opens the statement without being part of it.
    lead = re.match(r"(?:\s*(?:case\b[^:]*|default\s*):(?!:)|\s*else\b(?!\s+if\b))*", prefix)
    lead_end = lead.end() if lead else 0  # the pattern is all `*`: it always matches
    off = i + 1 + lead_end
    prefix = prefix[lead_end:]
    m = re.match(r"\s*(?:else\s+)?(?:if|while)\b", prefix)
    if not m:
        return _first_word(prefix)
    if rust:
        # The condition ends at the first `{` outside parentheses after the call.
        depth, j = 0, close + 1
        while j < len(text):
            c = text[j]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c == "{" and depth <= 0:
                break
            j += 1
        return "if:" + _first_word(text[j + 1 : j + 300])
    o = text.find("(", off + m.end())
    e = _close(text, o) if o >= 0 else -1
    if 0 < e < call_start:
        # A brace-less `if (x) return !wcscmp(..);`: the call is in the consequence.
        return _first_word(text[e + 1 : call_start])
    return "if:" + (_first_word(text[e + 1 : e + 300]) if e > 0 else "")


def _strip_c(body: str) -> str:
    return re.sub(
        r"/\*.*?\*/|//[^\n]*|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])'",
        lambda m: " " * len(m.group(0)),
        body,
        flags=re.S,
    )


def c_polarity(body_text: str) -> dict[str, tuple[Call, ...]]:
    """Per comparator callee, each call in source order: (tests for EQUAL, statement key)."""
    # Only the arm this tree compiles: mpr's get_drive_connection keeps Wine's mount-manager
    # body (`!strncmp(mount_point, "unc/", 4)`) under `#ifndef __REACTOS__` and ours under
    # `#else`, and reading both refused a correct translation as "C 1 call, Rust 0".
    # Directive lines go too: they are not statements, and the statement key would read
    # `ifndef` as the context of the call after one.
    dead = never_compiled_lines(body_text)
    body_text = "\n".join(
        "" if n in dead or ln.lstrip().startswith("#") else ln
        for n, ln in enumerate(body_text.split("\n"), 1)
    )
    code = _strip_c(body_text)
    out: dict[str, list[Call]] = {}
    for m in _CALL.finditer(code):
        name = m.group(2)
        if not COMPARATOR.match(name):
            continue
        close = _close(code, m.end() - 1)
        if close < 0:
            continue
        at = _after(code, m.start(2), close)
        # `!(wcscmp(..))`: a `!` before parentheses that close right after the call.
        k = m.start(2)
        while k > 0 and code[k - 1] in " \t\n(":
            k -= 1
        opened = code.count("(", k, m.start(2))
        wrapped_not = (
            k > 0 and code[k - 1] == "!" and opened > 0 and opened == code.count(")", close + 1, at)
        )
        # `!!memcmp(..)` (dwrite's format_set_trimming) is a double negation: count the run.
        bangs = _trailing_bangs(code[: m.start(2)])
        if wrapped_not:
            pre = code[: k - 1]
            bangs = 1 + _trailing_bangs(pre)
        eq = bangs % 2 == 1 or (bangs == 0 and bool(_EQ0.match(code, at)))
        out.setdefault(name, []).append((eq, _context(code, m.start(), close, rust=False)))
    return {k: tuple(v) for k, v in out.items()}


#: One Rust comparator call: (operator start or -1, operator end, a `!( .. )` wraps the test,
#: tests for EQUAL, statement key, where the callee's name starts).
_RCall = tuple[int, int, bool, bool, str, int]


def _trailing_bangs(text: str) -> int:
    """How many `!` end `text`, whitespace between them allowed (`! !memcmp`)."""
    return text[len(text.rstrip("! \t\n")) :].count("!")


def _rust_calls(s: str, lo: int, hi: int) -> dict[str, list[_RCall]]:
    out: dict[str, list[_RCall]] = {}
    for m in _CALL.finditer(s, lo, hi):
        name = m.group(2)
        if not COMPARATOR.match(name) or s[m.start(2) - 3 : m.start(2)] == "fn ":
            continue
        close = _close(s, m.end() - 1)
        if close < 0 or close > hi:
            continue
        key = _context(s, m.start(), close, rust=True)
        at = _after(s, m.start(2), close)
        cmp = _RUST_EQ0.match(s, at) or _NE0.match(s, at)
        if cmp is None:
            out.setdefault(name, []).append((-1, -1, False, bool(m.group(1)), key, m.start(2)))
            continue
        # `!(memcmp(..) != 0)`: a bool `!` over the whole test is a logical not in Rust.
        j = m.start(2)
        while j > 0 and s[j - 1] in " \t\n":
            j -= 1
        k = cmp.end()
        while k < len(s) and s[k] in " \t\n":
            k += 1
        wrapped = j > 1 and s[j - 1] == "(" and s[j - 2] == "!" and k < len(s) and s[k] == ")"
        # `(_wcsicmp(..) != 0) as BOOL ^ 1` (apphelp's SdbpMatchLayer): `^ 1` is the C `!`.
        if re.match(r"(?:\s*\)\s*(?:as\s+[\w:]+\s*)?)+\^\s*1\b", s[cmp.end() : cmp.end() + 60]):
            wrapped = not wrapped
        op = at + len(cmp.group(0)) - len(cmp.group(0).lstrip())
        eq = (cmp.re is _RUST_EQ0) != wrapped
        out.setdefault(name, []).append((op, cmp.end(), wrapped, eq, key, m.start(2)))
    return out


#: A site reviewed by hand, the same marker `scan_cmp_polarity_vs_c` (vibeos-lint) honours: the
#: Rust inverts the branch relative to the C, so the opposite polarity is right there.
_ACK = re.compile(r"\bnolint:[\w\s,-]*\bcmp-polarity-vs-c\b")


def _acknowledged(rust: str, at: int) -> bool:
    """The marker on the call's line or the line above it."""
    lo = rust.rfind("\n", 0, rust.rfind("\n", 0, at))
    hi = rust.find("\n", at)
    return _ACK.search(rust[lo + 1 : hi if hi >= 0 else len(rust)]) is not None


def repair(rust: str, decls: Mapping[str, _Decls]) -> tuple[str, list[str], list[str]]:
    """Flip each Rust comparator test whose polarity contradicts the C call at the same
    position. Returns (text, fixed `fn:callee#k`, refused `fn:callee` with why)."""
    edits: list[tuple[int, int, str]] = []
    fixed: list[str] = []
    refused: list[str] = []
    # Comments blanked to the same length: a call named in a comment is not a call. Block
    # comments too, newlines kept: xmllite's fix note `/* (C: `!wcscmp(prefix, L"xml")` .. */`
    # counted as a sixth call against the C's five, and the whole function was refused.
    masked = re.sub(
        r"//[^\n]*|/\*.*?\*/",
        lambda m: re.sub(r"[^\n]", " ", m.group(0)),
        rust,
        flags=re.S,
    )
    for name, lo, hi in _fn_bodies(rust):
        d = decls.get(name)
        if d is None or not d.cmp_polarity:
            continue
        rcalls = _rust_calls(masked, lo, hi)
        for callee, ccalls in d.cmp_polarity.items():
            rs = rcalls.get(callee, [])
            cpol = tuple(eq for eq, _ in ccalls)
            rpol = tuple(r[3] for r in rs)
            if rpol == cpol:
                continue
            if len(rs) != len(cpol):
                if sum(cpol) != sum(rpol):
                    refused.append(
                        f"{name}:{callee} (C {len(cpol)} call(s), {sum(cpol)} equal-tests; "
                        f"Rust {len(rs)}, {sum(rpol)})"
                    )
                continue
            for k, ((op, end, wrapped, req, rkey, at), (ceq, ckey)) in enumerate(
                zip(rs, ccalls, strict=True)
            ):
                if req == ceq:
                    continue
                if op < 0:
                    refused.append(f"{name}:{callee}#{k} (Rust has no `== 0`/`!= 0` to flip)")
                    continue
                if _acknowledged(rust, at):
                    continue
                if rkey != ckey:
                    refused.append(
                        f"{name}:{callee}#{k} (statement differs: C `{ckey}`, Rust `{rkey}`)"
                    )
                    continue
                # Under `!( .. )` the operator is the opposite of the test it makes.
                edits.append((op, end, "== 0" if ceq != wrapped else "!= 0"))
                fixed.append(f"{name}:{callee}#{k}")
    for start, end, rep in sorted(edits, reverse=True):
        rust = rust[:start] + rep + rust[end:]
    return rust, fixed, refused
