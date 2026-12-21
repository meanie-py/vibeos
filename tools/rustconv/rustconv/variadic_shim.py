"""variadic_shim — a translated C-variadic DEFINITION, moved onto stable Rust.

Stable Rust can declare and call a C-variadic function but cannot DEFINE one (`c_variadic`,
E0658), so c2rust's `fn F(a: A, mut args: ...)` never compiles here. The tree's answer is
`varargs-rust`: a `va_entry!` naked thunk lays the argument list out contiguously and calls
a fixed-arity Rust twin `F_v(a, ap_list)`, which reads arguments through `VaArgs`. This
writes the twin and the crate's `src/va_entries.rs` (through `tools/codegen va-entries`);
modules translated before that carried a generated C trampoline, `rust_varargs_shim.c`.

THE ORACLE IS THE C. A twin is written only for a function the module's C defines with `...`
after the same number of fixed parameters. The trampoline's prototype is spelled in primitive
C types read off the twin through the islands' alias chains, and must come out the same on
every arch (`ULONG_PTR` is the one pointer-sized pair allowed) -- or generation refuses.

Only the PULL flavour is rewritten: the body walks the list with `ap.arg::<T>()`. A body that
hands the list on (`args.as_va_list()` into a `v*printf`) is refused by name -- forwarding
needs the callee's `va_list` spelling, which is a decision, not a rewrite.
"""

from __future__ import annotations

import re
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

_REPO = Path(__file__).resolve().parents[3]

_DEF = re.compile(
    r"(?P<attrs>(?:#\[[^\]]*\]\s*)*)(?P<vis>pub(?:\([^)]*\))?\s+)?unsafe\s+extern\s+\"C\"\s+fn\s+"
    r"(?P<name>[A-Za-z_]\w*)\s*\("
)
# The name is optional: net.exe's `PrintMessageStringV(dwMessage: DWORD, ...)` came back with
# the C's bare `...`, which rustc parses and this used to skip, leaving a nightly-only
# definition in the crate.
_VARIADIC_PARAM = re.compile(r",?\s*(?:(?:mut\s+)?(?P<arg>[A-Za-z_]\w*)\s*:\s*)?\.\.\.\s*,?\s*$")
_VALIST_TYPE = re.compile(r"(?:::)?(?:core::ffi::)?VaList(?:Impl)?\b(?:\s*<[^>]*>)?")

# c2rust's `core::ffi::VaList` as a parameter, field or fn-pointer TYPE (a C `va_list` taken by
# value: cmd's ConPrintfVPaging, Wine's `dbg_vlog` field). It is `c_variadic`, i.e. nightly. On
# every Windows target `va_list` is `char *` by value, so `*mut c_void` is the same ABI and is
# what strsafe-rust already spells `_vsnwprintf`'s parameter. Only a TYPE position (after `:`,
# `(`, `,` or `->`): a twin body's `VaListImpl` walking is the variadic rewrite's business.
_VALIST_PARAM_TYPE = re.compile(
    r"(?P<lead>(?:(?<!:):(?!:)|\(|,|->|\*const|\*mut)\s*)"
    r"(?:::)?(?:core::ffi::)?VaList\b(?:\s*<[^<>]*>)?"
)


def lower_va_list_types(text: str) -> tuple[str, int]:
    """`x: core::ffi::VaList<'_, '_>` -> `x: *mut core::ffi::c_void` (see above)."""
    return _VALIST_PARAM_TYPE.subn(r"\g<lead>*mut ::core::ffi::c_void", text)


@dataclass
class Rewrite:
    text: str
    names: list[str] = field(default_factory=list)
    refused: dict[str, str] = field(default_factory=dict)


def _close_paren(text: str, open_idx: int) -> int | None:
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    return None


def _close_brace(text: str, open_idx: int) -> int | None:
    depth = 0
    i = open_idx
    while i < len(text):
        c = text[i]
        if c == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return None


_VA_START_LOCAL = re.compile(
    r"let\s+(?P<mut>mut\s+)?(?P<v>[A-Za-z_]\w*)\s*:\s*va_list\s*;(?P<gap>\s*)va_start!\s*\(\s*(?P=v)\s*,[^)]*\)\s*;"
)


def _forwarded_va_list(body: str) -> str:
    """C's forwarding shape -- `va_list args; va_start(args, last); FooV(.., args);
    va_end(args);` (progman's PrintString) -- translated as a local `va_list` plus the
    lowered `va_start!`/`va_end!`, which mean nothing in Rust. In the twin the trampoline has
    already done the va_start: the local IS `*ap_list` (a `va_list` is a pointer on every
    Windows ABI, so copying it is va_copy), and the va_end is the trampoline's too."""
    m = _VA_START_LOCAL.search(body)
    if m is not None:
        v = m.group("v")
        # `mut` kept: a list handed on by address (cmd's `ConMsgPrintfV(.., &raw mut arg_ptr)`)
        # needs it.
        mut = "mut " if m.group("mut") else ""
        body = (
            body[: m.start()]
            + f"let {mut}{v}: va_list = *(ap_list as *mut va_list);"
            + body[m.end() :]
        )
        return re.sub(rf"\s*va_end!\s*\(\s*{v}\s*\)\s*;", "", body)
    # The same with code between the declaration and the va_start (cmd's ErrorMessage starts
    # its list inside an `if`, DirPrintf after a local): the va_start becomes the assignment,
    # so the declaration stays where it is and Rust's deferred initialisation holds.
    # Either spelling of the local's type: lower_va_list_types writes c2rust's VaList as the
    # pointer it is (cmd's ConOutPrintfPaging_v), and only a va_list is ever va_start!ed.
    for d in re.finditer(
        r"let\s+(?:mut\s+)?(?P<v>[A-Za-z_]\w*)\s*:\s*"
        r"(?P<ty>va_list|\*mut\s+(?:::)?(?:core::ffi::)?c_void)\s*;",
        body,
    ):
        v, ty = d.group("v"), d.group("ty")
        start = re.compile(rf"va_start!\s*\(\s*{v}\s*,[^)]*\)\s*;")
        if not start.search(body, d.end()):
            continue
        body = body[: d.end()] + start.sub(f"{v} = *(ap_list as *mut {ty});", body[d.end() :])
        body = re.sub(rf"\s*va_end!\s*\(\s*{v}\s*\)\s*;", "", body)
    return _pulled_va_list(body)


# C's `va_arg(vl, T)` on a local list. The model spells the type either as the C does or as
# `core::mem::size_of::<T>()` (avifil32's AVISaveA pulled `va_arg(vl, size_of::<PAVISTREAM>())`,
# E0425 on all three arches: there is no `va_arg` in Rust).
_VA_ARG_CALL = (
    r"\bva_arg\s*!?\s*\(\s*{v}\s*,\s*"
    r"(?:(?:::)?(?:core|std)::mem::size_of::<(?P<sz>[^()]+?)>\s*\(\s*\)|(?P<ty>[^(),]+?))\s*\)"
)


def _pulled_va_list(body: str) -> str:
    """A local list the body only PULLS from (C `va_list vl; va_start(vl, x); .. va_arg(vl, T)`)
    becomes the caller's list as `VaArgs`, each `va_arg` its `.arg::<T>()`. `_forwarded_va_list`
    bound it as a by-value copy of `*ap_list`, right for a list handed on to a `v*printf`, but
    then nothing implements the pulls. A list that is ALSO used any other way is left as it is:
    mixing the pullers with a forwarded copy is a decision, not a rewrite."""
    for d in re.finditer(
        r"let\s+mut\s+(?P<v>[A-Za-z_]\w*)\s*:\s*va_list\s*=\s*\*\(ap_list as \*mut va_list\);",
        body,
    ):
        v = d.group("v")
        pull = re.compile(_VA_ARG_CALL.format(v=re.escape(v)))
        rest = body[d.end() :]
        if not pull.search(rest) or re.search(rf"\b{v}\b", pull.sub("", rest)):
            continue
        rest = pull.sub(
            lambda m, v=v: f"{v}.arg::<{(m.group('sz') or m.group('ty')).strip()}>()", rest
        )
        return body[: d.start()] + f"let mut {v} = varargs_rust::VaArgs::from_ptr(ap_list);" + rest
    return body


def lower_twin_va_starts(text: str) -> tuple[str, int]:
    """`_forwarded_va_list` over every EXISTING `F_v` twin body in `text`.

    The rewrite applies it only when it first makes a twin; a body bought or fixed later
    (cmd's ConFormatMessage_v, ErrorMessage_v, ConOutPrintfPaging_v, DirPrintf_v, after the
    paid fix stage) can carry `va_start!`/`va_end!` again, which lower to builtins Rust lacks.
    """
    count, pos = 0, 0
    while (m := _TWIN.search(text, pos)) is not None:
        close = _close_paren(text, m.end() - 1)
        open_b = text.find("{", close) if close is not None else -1
        end = _close_brace(text, open_b) if open_b >= 0 else None
        if end is None or "ap_list" not in text[m.end() : close or m.end()]:
            pos = m.end()
            continue
        body = text[open_b : end + 1]
        new = _forwarded_va_list(body)
        if new != body:
            text = text[:open_b] + new + text[end + 1 :]
            count += 1
        pos = open_b + len(new)
    return text, count


def rewrite(text: str) -> Rewrite:
    """Every variadic DEFINITION in `text` -> its `_v` twin plus an extern declaration of the
    variadic entry (so references to `F` still resolve -- to the C trampoline)."""
    out = Rewrite(text)
    pos = 0
    while True:
        m = _DEF.search(out.text, pos)
        if not m:
            return out
        open_p = m.end() - 1
        close_p = _close_paren(out.text, open_p)
        if close_p is None:
            return out
        params = out.text[open_p + 1 : close_p]
        v = _VARIADIC_PARAM.search(params)
        body_open = out.text.find("{", close_p)
        if not v or body_open < 0 or out.text[close_p:body_open].count(";"):
            pos = close_p
            continue
        body_close = _close_brace(out.text, body_open)
        if body_close is None:
            return out
        # An unnamed `...` has no binding the body could walk or forward.
        name, arg = m.group("name"), v.group("arg") or "__unnamed_variadic"
        fixed = params[: v.start()].rstrip().rstrip(",")
        ret = out.text[close_p + 1 : body_open].strip()
        body = out.text[body_open : body_close + 1]
        body = _forwarded_va_list(body)
        body = _VALIST_TYPE.sub("varargs_rust::VaArgs", body)
        body = re.sub(
            rf"\b{arg}\s*\.\s*clone\s*\(\s*\)", "varargs_rust::VaArgs::from_ptr(ap_list)", body
        )
        # The PARAMETER itself `va_start`ed (mode's UnderlinedResPrintf:
        # `va_start!(args, uID); ConResPrintfV(.., args.as_va_list()); va_end!(args);`): bind
        # it to the caller's list at the top, and the local rule below does the rest.
        if re.search(rf"\bva_start!?\s*\(\s*{arg}\s*,", body) and not re.search(
            rf"\blet\s+(?:mut\s+)?{arg}\b", body
        ):
            body = "{\n    let mut " + arg + ": va_list = core::mem::zeroed();" + body[1:]
        body, forwarded = _forwarding_locals(body)
        body = _pulled_va_list(body)
        if re.search(rf"\b{arg}\b", body) and arg not in forwarded:
            out.refused[name] = (
                f"`{arg}` is passed on, not walked (forwarding a va_list): write this one by hand"
            )
            pos = body_close
            continue
        sep = ",\n    " if "\n" in params else ", "
        # The C trampoline calls `F_v` by name, so the twin is always unmangled -- even for a
        # C `static` variadic, whose definition had no `#[no_mangle]` to copy (cmd's DirPrintf:
        # LINK_FAIL `DirPrintf_v: undefined` on all three arches).
        attrs = m.group("attrs") or ""
        if "no_mangle" not in attrs:
            attrs += "#[no_mangle]\n"
        twin = (
            f'{attrs}{m.group("vis") or ""}unsafe extern "C" fn {name}_v('
            f"{fixed}{sep}ap_list: *mut ::core::ffi::c_void{',' if sep != ', ' else ''}"
            f"{chr(10) if sep != ', ' else ''})"
            f"{' ' + ret if ret else ''} {body}"
        )
        # Only a parameter's `mut` BINDING goes (`mut buf: T`); `*mut T` is the type. Stripping
        # every `mut` declared ftfd's `sprintf(buf: *i8, ...)`, which is not Rust.
        decl_params = " ".join(re.sub(r"(^|,)(\s*)mut\s+", r"\1\2", fixed).split())
        # The comment sits INSIDE the block so it rides with the declaration: integrate drops
        # the declaration when the island already has one, and must not orphan the comment.
        decl = (
            f'\n\nextern "C" {{\n'
            f"    // The C-variadic entry is a trampoline in src/va_entries.rs (stable Rust\n"
            f"    // cannot define one): a va_entry! thunk that calls `{name}_v` above.\n"
            f"    pub fn {name}({decl_params}, ...){' ' + ret if ret else ''};\n}}\n"
        )
        out.text = out.text[: m.start()] + twin + decl + out.text[body_close + 1 :]
        out.names.append(name)
        pos = m.start() + len(twin) + len(decl)


_VA_LOCAL = re.compile(
    r"let\s+mut\s+(?P<v>[A-Za-z_]\w*)\s*:\s*"
    r"(?:va_list|__builtin_va_list|__gnuc_va_list|varargs_rust::VaArgs)\s*(?:=\s*[^;]+)?;"
)


_VA_WRAP = re.compile(
    r"let\s+(?:mut\s+)?(?P<v>[A-Za-z_]\w*)\s*:\s*varargs_rust::VaArgs\s*=\s*"
    r"varargs_rust::VaArgs::from_ptr\(ap_list\)\s*;"
)


def _forwarding_locals(body: str) -> tuple[str, set[str]]:
    """The PUSH flavour C writes by hand: `va_list args; va_start(args, last); vfoo(.., args);
    va_end(args);`. Every Windows target here has `va_list` = `char *`, so in the twin the
    local IS the caller's list, read through the trampoline's pointer, and va_start/va_end
    have nothing left to do. regedit's InfoMessageBox hands it to _vscwprintf and then
    _vsnwprintf -- by value, so each callee walks its own copy, as in the C.
    Only a local that a `va_start!` opens is taken; anything else stays as written."""
    names: set[str] = set()
    # C's `FormatMessage(.., &args)` hands on a `va_list *`, which IS `ap_list`. Wrapped as
    # `let args_0: VaArgs = VaArgs::from_ptr(ap_list)` and passed as `&raw mut args_0`, it is
    # a `va_list **` (regedit's ErrorMessageBox, error.c:24).
    for m in list(_VA_WRAP.finditer(body)):
        v = m.group("v")
        addr = re.compile(
            rf"(?:&raw\s+mut\s+{v}\b|(?:core::ptr::)?addr_of_mut!\(\s*{v}\s*\)|&mut\s+{v}\b)"
        )
        if not addr.search(body) or re.search(rf"\b{v}\s*\.\s*arg\b", body):
            continue
        body = body.replace(m.group(0), "", 1)
        body = addr.sub("(ap_list as *mut va_list)", body)
        body = re.sub(rf"\bdrop\(\s*{v}\s*\)\s*;", "", body)
        names.add(v)
    for m in list(_VA_LOCAL.finditer(body)):
        v = m.group("v")
        start = re.compile(rf"\bva_start!?\s*\(\s*{v}\s*,[^;]*\)\s*;")
        # ...or `ap = args.clone()` (already `VaArgs::from_ptr(ap_list)` here) on a list that
        # is only ever handed on, never walked: regedit's edit.c warning().
        cloned = re.compile(rf"\b{v}\s*=\s*varargs_rust::VaArgs::from_ptr\(ap_list\)\s*;")
        if not start.search(body):
            if not cloned.search(body) or re.search(rf"\b{v}\s*\.\s*arg\b", body):
                continue
            start = cloned
        body = body.replace(m.group(0), f"let mut {v}: va_list = *(ap_list as *mut va_list);", 1)
        body = start.sub("", body)
        body = cloned.sub("", body)  # a body may carry both spellings
        body = re.sub(rf"\bva_end!?\s*\(\s*{v}\s*\)\s*;", "", body)
        # c2rust's VaListImpl spelling hands the list on as `ap.as_va_list()`; the local is
        # the va_list itself now.
        body = re.sub(rf"\b{v}\s*\.\s*as_va_list\s*\(\s*\)", v, body)
        names.add(v)
    if names:
        # A deleted `va_start!(..);` leaves its indentation behind.
        body = re.sub(r"(?m)[ \t]+$", "", body)
    return body, names


def c_variadic_arity(c_text: str, name: str) -> int | None:
    """How many fixed parameters the C DEFINITION of `name` has before `...`; None if the text
    does not define it variadic. The oracle that the Rust twin is what the C defines."""
    from .crate_fix import _matching_paren  # same scanner the fix stage reads C with

    for m in re.finditer(rf"\b{re.escape(name)}\s*\(", c_text):
        close = _matching_paren(c_text, m.end() - 1)
        if close is None or not c_text[close + 1 :].lstrip().startswith("{"):
            continue
        parts = [p.strip() for p in _split_top(c_text[m.end() : close])]
        # A SAL annotation may precede the ellipsis: bmfd's `DbgPrint(IN PCHAR Format, IN ...)`.
        if parts and re.sub(r"^(?:(?:IN|OUT|OPTIONAL|_In_|_Inout_)\s+)+", "", parts[-1]) == "...":
            return len(parts) - 1
    return None


_TWIN = re.compile(r'unsafe\s+extern\s+"C"\s+fn\s+(?P<name>[A-Za-z_]\w*)_v\s*\(')
_ALIAS = re.compile(r"^pub type (\w+) = ([^;]+);|^pub use self::(\w+) as (\w+);", re.M)
_PRIM = {
    "c_int": "int",
    "i32": "int",
    "c_uint": "unsigned int",
    "u32": "unsigned int",
    "c_long": "long",
    "c_ulong": "unsigned long",
    "c_short": "short",
    "i16": "short",
    "c_ushort": "unsigned short",
    "u16": "unsigned short",
    "c_char": "char",
    "c_schar": "signed char",
    "i8": "signed char",
    "c_uchar": "unsigned char",
    "u8": "unsigned char",
    "c_longlong": "long long",
    "i64": "long long",
    "c_ulonglong": "unsigned long long",
    "u64": "unsigned long long",
    "usize": "__UINTPTR_TYPE__",
    "isize": "__INTPTR_TYPE__",
    "f64": "double",
    "c_double": "double",
}
# One C name per arch is the point; these pairs are the same pointer-sized integer.
_PTR_SIZED = {
    frozenset({"unsigned long", "unsigned long long"}): "__UINTPTR_TYPE__",
    frozenset({"long", "long long"}): "__INTPTR_TYPE__",
}


def twins(text: str) -> dict[str, tuple[list[tuple[str, str]], str]]:
    """`{name: ([(param, rust type)], rust return type or "")}` for every `F_v` twin."""
    out: dict[str, tuple[list[tuple[str, str]], str]] = {}
    for m in _TWIN.finditer(text):
        close = _close_paren(text, m.end() - 1)
        body = text.find("{", close or 0)
        if close is None or body < 0:
            continue
        parts = [p.strip() for p in _split_top(text[m.end() : close]) if p.strip()]
        if not parts or not parts[-1].startswith("ap_list"):
            continue
        params = []
        for p in parts[:-1]:
            pm = re.fullmatch(r"(?:mut\s+)?(\w+)\s*:\s*(.+)", p, re.S)
            if pm is None:
                break
            params.append((pm.group(1), " ".join(pm.group(2).split())))
        else:
            ret = text[close + 1 : body].strip()
            out[m.group("name")] = (params, ret[2:].strip() if ret.startswith("->") else "")
    return out


def alias_maps(per_arch_sources: list[list[str]]) -> list[dict[str, str]]:
    """One `alias -> target` map per arch, from that arch's island and -sys bindgen text."""
    maps = []
    for texts in per_arch_sources:
        aliases: dict[str, str] = {}
        for text in texts:
            for a, b, src, dst in _ALIAS.findall(text):
                if a:
                    aliases.setdefault(a, b.strip())
                else:
                    aliases.setdefault(dst, src)
        maps.append(aliases)
    return maps


def c_primitive(rust_type: str, maps: list[dict[str, str]]) -> str:
    """The C type a trampoline spells for `rust_type`: identical ABI on every arch, or raise."""
    seen: set[str] = set()
    for aliases in maps:
        t = rust_type.strip()
        for _ in range(12):
            # bindgen spells a nullable fn pointer `::core::option::Option<..>` (avifil32's
            # AVISAVECALLBACK), a translation the bare `Option<..>`: both are one pointer.
            t = re.sub(r"^(?:::)?(?:core|std)::option::", "", t)
            if t.startswith(("*mut", "*const", "&", "Option<")):
                seen.add("void *")
                break
            last = t.split("::")[-1].strip()
            if last in _PRIM:
                seen.add(_PRIM[last])
                break
            if last not in aliases:
                raise ValueError(f"no primitive C spelling for `{rust_type}` (stuck at `{last}`)")
            t = aliases[last]
        else:
            raise ValueError(f"alias chain for `{rust_type}` does not end")
    if len(seen) == 1:
        return seen.pop()
    if frozenset(seen) in _PTR_SIZED:
        return _PTR_SIZED[frozenset(seen)]
    raise ValueError(f"`{rust_type}` is {sorted(seen)} across the arches")


def c_trampoline(
    name: str, params: list[tuple[str, str]], ret: str, maps: list[dict[str, str]]
) -> str:
    """The shim entry: `name(..., ...)` -> `name_v(..., &ap)`, in primitive C types only.

    No module header is included: atapi.h pulls in <initguid.h>, so a shim that included it
    DEFINED every WMI GUID a second time beside the Rust crate's (link-guard caught
    MSIde_PortDeviceInfo_GUID). A trampoline needs the ABI, not the names.
    """
    if not params:
        raise ValueError(f"{name}: a variadic needs a named parameter to va_start from")
    typed = [f"{c_primitive(t, maps)} {p}" for p, t in params]
    c_ret = c_primitive(ret, maps) if ret and ret != "()" else "void"
    call = f"{name}_v({', '.join(p for p, _ in params)}, (void *)&ap)"
    void = c_ret == "void"
    return (
        f"extern {c_ret} {name}_v({', '.join(typed)}, void *ap);\n\n"
        f"{c_ret} __cdecl {name}({', '.join(typed)}, ...)\n{{\n    va_list ap;\n"
        + ("" if void else f"    {c_ret} r;\n")
        + f"    va_start(ap, {params[-1][0]});\n"
        + (f"    {call};\n" if void else f"    r = {call};\n")
        + "    va_end(ap);\n"
        + ("" if void else "    return r;\n")
        + "}\n"
    )


def _split_top(params: str) -> list[str]:
    out, depth, cur = [], 0, []
    for ch in params:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    out.append("".join(cur))
    return out


def write_entries(crate: Path, entries: dict[str, tuple[str, str]]) -> Path:
    """(Re)write `<crate>/src/va_entries.rs`: one varargs-rust `va_entry!` per C-variadic entry.

    `entries` = {name: (tu path, C trampoline)}. The trampolines are the spec, handed to
    `tools/codegen va-entries` (the one implementation of the C -> `va_entry!` mapping, which
    also converts the modules' older `rust_varargs_shim.c`); nothing C is left in the module.
    Generated whole each time from the crate's twins, so it never drifts from them.
    """
    body = "\n".join(
        f"/* {name} -- C definition in {Path(tu).name}. */\n{tramp}"
        for name, (tu, tramp) in sorted(entries.items())
    )
    out = crate / "src" / "va_entries.rs"
    with tempfile.TemporaryDirectory() as tmp:
        spec = Path(tmp) / "trampolines.c"
        spec.write_text("#include <stdarg.h>\n\n" + body)
        subprocess.run(
            [
                str(_REPO / "tools" / "codegen"),
                "va-entries",
                "--shim",
                str(spec),
                "--label",
                "the crate's `_v` twins (rustconv variadic_shim)",
                "--output",
                str(out),
            ],
            check=True,
        )
    lib = crate / "src" / "lib.rs"
    text = lib.read_text()
    if not re.search(r"^mod va_entries;", text, re.M):
        line = (
            "// The C-variadic entry points (va_entry! thunks over the `_v` twins).\n"
            "mod va_entries;\n"
        )
        m = re.search(r"^pub mod prelude;[^\n]*\n", text, re.M)
        text = text[: m.end()] + line + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + line
        lib.write_text(text)
    return out


def drop_generated_shim(module_dir: Path) -> bool:
    """Delete a `rust_varargs_shim.c` this generator wrote before it emitted `va_entries.rs`
    (hand-written shims are left for a person: they do more than forward)."""
    shim = module_dir / "rust_varargs_shim.c"
    if shim.is_file() and "GENERATED by rustconv (variadic_shim.py)" in shim.read_text(
        errors="replace"
    ):
        shim.unlink()
        return True
    return False


def ensure_dependency(cargo_toml: Path) -> bool:
    text = cargo_toml.read_text()
    dep = 'varargs-rust = { path = "../varargs-rust", features = ["rust-pullers"] }'
    if dep in text:
        return False
    # An older crate's plain dependency (its C shim defined the pullers) gains the feature.
    text, n = re.subn(
        r'^varargs-rust\s*=\s*\{\s*path\s*=\s*"\.\./varargs-rust"\s*\}', dep, text, flags=re.M
    )
    if not n:
        text = re.sub(
            r"^\[dependencies\]\s*\n",
            "[dependencies]\n"
            "# C-variadic entry points: va_entry! thunks (src/va_entries.rs); `rust-pullers` for\n"
            "# the vibeos_va_arg_* readers the `_v` twins call.\n" + dep + "\n",
            text,
            count=1,
            flags=re.M,
        )
    cargo_toml.write_text(text)
    return True
