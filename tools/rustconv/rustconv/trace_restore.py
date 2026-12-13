"""Restore a function's ENTRY debug trace the translation dropped ($0, deterministic).

A thinking-off translation pass (`port translate --escalate`) routinely drops the Wine
`TRACE(...)`/`FIXME(...)` a function opens with: winedlls4's advpack came back with 1 of its
C's 20 traces in advpack.c, and every stub's `FIXME("stub\\n")` turned into a comment. The
behaviour is unchanged, but the debug channel -- the first thing anyone reads when a suite
fails -- goes silent.

Only the trace that OPENS the body is restored, and only when it can be carried across
without interpretation:

* it is the first statement after the leading declarations, and none of those
  declarations calls anything (so the trace runs first in the C, and still runs first when
  put at the top of the Rust body);
* its format is one string literal, and every argument is a parameter of the function, or
  `debugstr_*(param)` / `wine_dbgstr_*(param)` of one;
* the Rust function has the same parameters and contains NO trace of that level at all.

Anything else is reported and left for a human: guessing at a mid-body trace's position is
how a "debug-only" edit changes control flow. Variadic promotion of the inserted arguments
(`u16` -> `c_int`) is crate-repair's job, run afterwards.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

from .scanner import scan_file

LEVELS = ("TRACE", "WARN", "FIXME", "ERR")
_DBGSTR = re.compile(r"(?:debugstr_\w+|wine_dbgstr_\w+)\(\s*([A-Za-z_]\w*)\s*\)")
_IDENT = re.compile(r"[A-Za-z_]\w*")
_DECL = re.compile(
    r"(?:(?:const|static|unsigned|signed|struct|enum|volatile)\s+)*[A-Za-z_]\w*[\s\*]+"
    r"[\*\s]*[A-Za-z_]\w*(?:\s*\[[^\]]*\])?(?:\s*=\s*(?P<init>[^;]*))?"
    r"(?:\s*,\s*\*?\s*[A-Za-z_]\w*(?:\s*\[[^\]]*\])?(?:\s*=\s*[^,;]*)?)*;",
    re.S,
)


@dataclass
class Finding:
    fn: str
    level: str
    why: str


def _strip_comments(body: str) -> str:
    body = re.sub(r"/\*.*?\*/", " ", body, flags=re.S)
    return re.sub(r"//[^\n]*", " ", body)


def _split_args(text: str) -> list[str]:
    out, depth, cur, quote = [], 0, [], None
    i = 0
    while i < len(text):
        ch = text[i]
        if quote:
            cur.append(ch)
            if ch == "\\":
                cur.append(text[i + 1])
                i += 2
                continue
            if ch == quote:
                quote = None
        elif ch in "\"'":
            quote = ch
            cur.append(ch)
        elif ch in "([{":
            depth += 1
            cur.append(ch)
        elif ch in ")]}":
            depth -= 1
            cur.append(ch)
        elif ch == "," and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
        i += 1
    if "".join(cur).strip():
        out.append("".join(cur).strip())
    return out


_IMPL_FROM = re.compile(r"impl_from_\w+\(\s*([A-Za-z_]\w*)\s*\)")


def _param_of_arg(arg: str) -> str:
    d = _DBGSTR.fullmatch(arg)
    return d.group(1) if d else arg


def entry_trace(body_text: str, params: set[str]) -> tuple[str, list[str], list[str]] | str:
    """(level, [format, args...], [impl_from locals the args read]) of the trace that opens
    `body_text`, or why there is none."""
    body = _strip_comments(body_text).strip()
    # The scanner's body_text carries the signature too: start after the body's '{'.
    brace = body.find("{")
    if brace < 0:
        return "no body"
    body = body[brace + 1 :]
    pos = 0
    pure_locals: set[str] = set()
    while True:
        rest = body[pos:].lstrip()
        skipped = len(body[pos:]) - len(rest)
        m = re.match(rf"({'|'.join(LEVELS)})\s*\(", rest)
        if m:
            level = m.group(1)
            # find the matching ')'
            depth, j = 0, m.end() - 1
            quote = None
            while j < len(rest):
                ch = rest[j]
                if quote:
                    if ch == "\\":
                        j += 2
                        continue
                    if ch == quote:
                        quote = None
                elif ch in "\"'":
                    quote = ch
                elif ch == "(":
                    depth += 1
                elif ch == ")":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            args = _split_args(rest[m.end() : j])
            if not args or not re.fullmatch(r'"(?:[^"\\]|\\.)*"', args[0]):
                return "format is not one string literal"
            for a in args[1:]:
                d = _DBGSTR.fullmatch(a)
                name = d.group(1) if d else a
                if not _IDENT.fullmatch(name) or name not in params:
                    return f"argument `{a}` is not a parameter (or debugstr_* of one)"
            used = sorted({n for a in args[1:] for n in [_param_of_arg(a)] if n in pure_locals})
            return level, args, used
        if rest.startswith("#"):
            return "preprocessor line before the first statement"
        d = _DECL.match(rest)
        if not d or re.match(r"(?:return|if|while|for|do|switch|goto)\b", rest):
            return "first statement is not a trace"
        init = (d.group("init") or "").strip()
        pure = _IMPL_FROM.fullmatch(init)
        if pure and pure.group(1) in params:
            # `T *This = impl_from_X(iface);` is Wine's CONTAINING_RECORD accessor: pure, so
            # the trace may read `This`; restore() puts it after the Rust binding.
            local = re.search(r"\*?\s*([A-Za-z_]\w*)\s*=", rest[: d.end()])
            if local:
                params = params | {local.group(1)}
                pure_locals.add(local.group(1))
        elif "(" in init:
            return "a leading declaration calls something before the trace"
        pos += skipped + d.end()


# Rust types narrower than `int`: C's default argument promotions widen them at a variadic
# call, but Rust refuses to pass them to one (E0617). The C trace passed the promoted value,
# so the restored call casts exactly as C promoted.
_NARROW_INT = {
    "VARIANT_BOOL",
    "WORD",
    "USHORT",
    "SHORT",
    "BYTE",
    "UCHAR",
    "CHAR",
    "BOOLEAN",
    "WCHAR",
    "VARTYPE",
    "OLECHAR",
    "u16",
    "i16",
    "u8",
    "i8",
    "c_short",
    "c_ushort",
    "c_char",
    "c_uchar",
    "c_schar",
}
_NARROW_FLOAT = {"FLOAT", "f32", "c_float"}


def _promote(arg: str, ptypes: dict[str, str]) -> str:
    ty = ptypes.get(arg, "").split("::")[-1].strip()
    if ty in _NARROW_INT:
        return f"{arg} as i32"
    if ty in _NARROW_FLOAT:
        return f"{arg} as f64"
    return arg


def _param_types(sig: str) -> dict[str, str]:
    return {
        m.group(1): m.group(2).strip()
        for m in re.finditer(r"(?:^|,)\s*(?:mut\s+)?([A-Za-z_]\w*)\s*:\s*([^,]+)", sig)
    }


_SIGS: dict[str, str] = {}


def _rust_fns(text: str) -> dict[str, tuple[int, int, list[str]]]:
    """name -> (index just after the body's '{', index of its closing '}', param names)."""
    _SIGS.clear()
    out = {}
    for m in re.finditer(
        r"^[ \t]*(?:pub\s+)?(?:unsafe\s+)?(?:extern\s+\"\w+\"\s+)?fn\s+(\w+)\s*\(", text, re.M
    ):
        depth, j = 1, m.end()
        while j < len(text) and depth:
            depth += (text[j] == "(") - (text[j] == ")")
            j += 1
        params = re.findall(r"(?:^|,)\s*(?:mut\s+)?([A-Za-z_]\w*)\s*:", text[m.end() : j - 1])
        a = text.find("{", j)
        if a < 0 or ";" in text[j:a]:
            continue
        depth, k = 0, a
        while k < len(text):
            depth += (text[k] == "{") - (text[k] == "}")
            if depth == 0:
                break
            k += 1
        out[m.group(1)] = (a + 1, k, params)
        _SIGS[m.group(1)] = text[m.end() : j - 1]
    return out


def _macro_name(prelude: str, level: str) -> str:
    if re.search(
        rf"macro_rules!\s*{level}\b|\b{level}\b[^;\n]*\bas\b|use [^;]*\b{level}\b", prelude
    ):
        return level
    return f"WINE_{level}"


def restore(c_path: Path, rs_path: Path, prelude: str = "") -> tuple[str, int, list[Finding]]:
    """The Rust text with entry traces restored, how many were inserted, and what was refused."""
    text = rs_path.read_text()
    fns = _rust_fns(text)
    scan = scan_file(c_path)
    inserts: list[tuple[int, str, int]] = []
    refused: list[Finding] = []
    for f in scan.functions:
        if f.name not in fns:
            continue
        params = {n for _, n in f.params if n}
        got = entry_trace(f.body_text, params)
        if isinstance(got, str):
            if re.search(rf"\b(?:{'|'.join(LEVELS)})\s*\(", f.body_text):
                refused.append(Finding(f.name, "?", got))
            continue
        level, args, locals_used = got
        start, end, rparams = fns[f.name]
        body = text[start:end]
        at = start
        for loc in locals_used:
            # The Rust must bind the same local from the same impl_from_ accessor; the trace
            # goes right after that statement.
            b = re.search(
                rf"^[ \t]*let\s+(?:mut\s+)?{loc}\b[^;]*?=\s*impl_from_\w+\s*\([^;]*;[ \t]*\n?",
                body,
                re.M,
            )
            before = body[: b.start()] if b else ""
            # Only other `let` bindings may precede it: nothing that runs code first.
            if not b or any(
                ln.strip() and not ln.strip().startswith(("let ", "//"))
                for ln in before.splitlines()
            ):
                at = -1
                break
            at = max(at, start + b.end() - (1 if body[b.end() - 1 : b.end()] == "\n" else 0))
        if at < 0:
            refused.append(Finding(f.name, level, "Rust does not open with the impl_from_ binding"))
            continue
        rparams = list(rparams) + list(locals_used)
        if re.search(rf"\b(?:WINE_)?{level}!\s*\(", body):
            continue

        def _param_of(arg: str) -> str:
            d = _DBGSTR.fullmatch(arg)
            return d.group(1) if d else arg

        missing = [a for a in args[1:] if _param_of(a) not in rparams]
        if missing:
            refused.append(Finding(f.name, level, f"Rust parameters differ: {missing}"))
            continue
        ptypes = _param_types(_SIGS.get(f.name, ""))
        args = [args[0], *(_promote(a, ptypes) for a in args[1:])]
        line = f"\n    {_macro_name(prelude, level)}!({', '.join(args)});"
        # A trace the model kept only as a comment (`// FIXME("stub\n");`) is replaced, not
        # duplicated beside the restored call.
        ghost = re.match(rf"\s*//\s*{level}\s*\([^\n]*\n", text[at:end])
        inserts.append((at, line, at + (ghost.end() - 1 if ghost else 0)))
    for at, line, upto in sorted(inserts, reverse=True):
        text = text[:at] + line + text[upto:]
    return text, len(inserts), refused


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        prog="python -m rustconv.trace_restore", description=(__doc__ or "").split("\n")[0]
    )
    ap.add_argument("c_dir", type=Path, help="module directory holding the .c files")
    ap.add_argument("rs_dir", type=Path, help="crate source dir holding <tu>.rs for each <tu>.c")
    ap.add_argument(
        "--prelude", type=Path, help="the crate's prelude.rs (decides TRACE! vs WINE_TRACE!)"
    )
    ap.add_argument(
        "--write", action="store_true", help="rewrite the .rs files (default: report only)"
    )
    a = ap.parse_args(argv)
    prelude = a.prelude.read_text() if a.prelude else ""
    total = 0
    for c in sorted(a.c_dir.glob("*.c")):
        rs = a.rs_dir / f"{c.stem}.rs"
        if not rs.is_file():
            continue
        new, n, refused = restore(c, rs, prelude)
        total += n
        print(f"{c.name}: {n} entry trace(s) restored, {len(refused)} left for review")
        for r in refused:
            print(f"    {r.fn}: {r.why}")
        if a.write and n:
            rs.write_text(new)
    print(f"total restored: {total}{'' if a.write else ' (dry run; pass --write)'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
