"""A module's OWN function-like C macros, ported once into its prelude as `macro_rules!`.

WHY THIS EXISTS
---------------
bindgen emits no function-like macros, and the call seal deliberately leaves them alone
(macro_authority.py: a macro occurrence does not lower to one Rust call). So when a body
calls `DoesFileExist(Root, Name)` -- filesup.h's `#define DoesFileExist(R, F)
DoesPathExist((R), (F), FALSE)` -- the translation keeps the name and the crate has nothing
to resolve it to. SDK header macros are ported once in win32macros-rust; a module's own
macros (setuplib has 27, a Wine DLL routinely more) have had no home but hand-writing.

WHAT IT DOES
------------
Takes the names `cargo check` cannot find, keeps those #defined function-like in the
module's own sources, adds the local macros their bodies use (transitively), and asks the
model for all of them in ONE cheap call -- definitions are a few lines each. The answer is
checked mechanically: exactly the requested names, each once, nothing else, and nothing
but `macro_rules!` items. It lands between generated markers in the prelude and is banked
by a hash of the definitions, so a re-run is $0. integrate's `fix_macro_calls` then turns
every `NAME(` call site into `NAME!(`, and cargo check is the judge.
"""

from __future__ import annotations

import hashlib
import json
import re
from dataclasses import dataclass
from pathlib import Path

from . import generated_items

BEGIN = "// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ===="
END = "// ==== end port macros ===="

_DEFINE = re.compile(r"^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)\(([^)]*)\)(.*)$")
# Object-like: `#define SpInfFindFirstLine (SpInfExports.SpInfFindFirstLine)`. Only kept when
# the body is an expression -- a literal is bindgen's or the fact seal's, and an empty body
# is a header switch.
_OBJECT = re.compile(r"^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)(?![\w(])[ \t]+(\S.*)$")
_LITERAL = re.compile(
    r'^\(?\s*(?:-?(?:0[xX][0-9A-Fa-f]+|\d+)[uUlL]*|L?"(?:[^"\\]|\\.)*"|L?\'.\')\s*\)?$'
)
_IDENT = re.compile(r"\b[A-Za-z_]\w*\b")


@dataclass(frozen=True)
class CMacro:
    name: str
    params: tuple[str, ...] | None  # None: an object-like macro
    body: str
    where: str
    #: "macro", or "fn" for a function DEFINED in a module header (`FORCEINLINE VOID
    #: INF_FreeData(..) {..}` in infsupp.h): no TU's worklist covers a header, so its inline
    #: bodies were never translated. `body` is then the whole C definition.
    kind: str = "macro"

    def c_text(self) -> str:
        if self.kind == "fn":
            return self.body
        if self.params is None:
            return f"#define {self.name} {self.body}"
        return f"#define {self.name}({', '.join(self.params)}) {self.body}"


def _logical_lines(text: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    buf, start = "", 0
    for no, line in enumerate(text.splitlines(), 1):
        if not buf:
            start = no
        if line.endswith("\\"):
            buf += line[:-1] + " "
            continue
        out.append((start, buf + line))
        buf = ""
    return out


def _strip_comments(s: str) -> str:
    s = re.sub(r"/\*.*?\*/", " ", s)
    return re.sub(r"//.*$", "", s)


def module_macros(
    files: list[Path], root: Path, defined: dict[str, int] | None = None
) -> tuple[dict[str, CMacro], set[str]]:
    """Function-like macros these files define: (unambiguous defs, names defined twice apart).

    `defined` names macros every TU of the module has on its command line; a `#define` in an
    arm they make dead (or that __REACTOS__ does) is not a definition of this build."""
    from .dead_regions import never_compiled_lines

    found: dict[str, list[CMacro]] = {}
    for f in files:
        try:
            text = f.read_text(errors="replace")
        except OSError:
            continue
        dead = never_compiled_lines(text, defined)
        for no, line in _logical_lines(text):
            if no in dead:
                continue
            rel = f.relative_to(root) if f.is_relative_to(root) else f
            m = _DEFINE.match(line)
            if m:
                params: tuple[str, ...] | None = tuple(
                    p.strip() for p in m.group(2).split(",") if p.strip()
                )
                body = " ".join(_strip_comments(m.group(3)).split())
            elif (o := _OBJECT.match(line)) is not None:
                body = " ".join(_strip_comments(o.group(2)).split())
                if not body or _LITERAL.match(body):
                    continue
                m, params = o, None
            else:
                continue
            found.setdefault(m.group(1), []).append(CMacro(m.group(1), params, body, f"{rel}:{no}"))
    defs: dict[str, CMacro] = {}
    ambiguous: set[str] = set()
    for name, ms in found.items():
        if len({(m.params, m.body) for m in ms}) == 1:
            defs[name] = ms[0]
        else:
            ambiguous.add(name)
    return defs, ambiguous


def header_functions(headers: list[Path], root: Path) -> dict[str, CMacro]:
    """Functions DEFINED in the module's own headers (inline helpers), by the C scanner."""
    from .scanner import scan_file

    out: dict[str, CMacro] = {}
    for h in headers:
        try:
            scan = scan_file(h)
        except Exception:  # a header the scanner cannot read has nothing for us
            continue
        rel = h.relative_to(root) if h.is_relative_to(root) else h
        text = h.read_text(errors="replace")
        for fn in scan.functions:
            # ndis's efilter.h: three semicolon-less `DECLARE_UNKNOWN_*(X)` invocations and
            # then `typedef struct ETHI_FILTER {` read to the scanner as one "function"
            # ETHI_FILTER with no return type, and the macros stage then tried to BUY a port
            # of a struct. C has no function without a return type; a struct is not one.
            # But a struct of the same name ELSEWHERE in the header is no evidence: wine names
            # its container-of helpers after their struct (wined3d_gl.h's
            # `struct wined3d_context_gl *wined3d_context_gl(struct wined3d_context *)`), and
            # skipping those left wined3d 500-odd "expected function, found struct" errors.
            # Only a struct definition inside the scanned "function" itself is the misread.
            if not fn.return_type or any(
                fn.line_start <= text.count("\n", 0, s.start()) + 1 <= fn.line_end
                for s in re.finditer(rf"\bstruct\s+{re.escape(fn.name)}\s*\{{", text)
            ):
                continue
            out[fn.name] = CMacro(fn.name, None, fn.body_text, f"{rel}:{fn.line_start}", "fn")
    return out


def closure(names: set[str], defs: dict[str, CMacro]) -> dict[str, CMacro]:
    """`names` plus every local macro their bodies use, transitively."""
    want: dict[str, CMacro] = {}
    todo = [n for n in sorted(names) if n in defs]
    while todo:
        n = todo.pop()
        if n in want:
            continue
        want[n] = defs[n]
        for ident in _IDENT.findall(defs[n].body):
            # Object-like macros join only by request: inside a body they are VALUES.
            if (
                ident in defs
                and ident not in want
                and ident != n
                and defs[ident].params is not None
            ):
                todo.append(ident)
    return want


SYSTEM = (
    "You port C preprocessor macros to Rust `macro_rules!` for a no_std crate. You output "
    "exactly one ```rust fenced block and nothing else."
)


#: Bumped whenever the prompt's rules change, so a reply bought under old rules never replays.
PROMPT_VERSION = 3


def prompt(macros: dict[str, CMacro], in_scope: frozenset[str] | set[str] = frozenset()) -> str:
    defs = "\n".join(
        m.c_text() + f"    /* {m.where} */"
        for m in sorted(macros.values(), key=lambda m: m.name)
        if m.kind == "macro"
    )
    fns = "\n\n".join(
        f"/* {m.where} */\n{m.c_text()}"
        for m in sorted(macros.values(), key=lambda m: m.name)
        if m.kind == "fn"
    )
    fn_part = (
        "\n\nAlso port these C functions, which the module's HEADERS define inline, as "
        "`#[inline] pub unsafe fn NAME(..)` items of the SAME name (not `extern`, not "
        "`#[no_mangle]`), parameters and return typed by the C's own type NAMES:\n\n" + fns
        if fns
        else ""
    )
    scope = (
        "\n- These are ALREADY Rust macros where yours expand, so call them with `!` too: "
        + ", ".join(sorted(in_scope))
        if in_scope
        else ""
    )
    return f"""Port each of these C function-like macros to a Rust `macro_rules!` of the SAME name.

{defs}{fn_part}

Rules:
- One `macro_rules! NAME {{ ... }}` per macro above (and one `pub unsafe fn` per function, if
  any), and nothing else: no consts, no `use`, no helpers, no comments outside the items.
- An OBJECT-like macro (no parameter list) is CALLED like a function in the crate, so it
  takes `($($arg:expr),* $(,)?)` and calls its expansion with them. A bindgen function-pointer
  field is an `Option<fn>`: `(SpInfExports.SpInfFindFirstLine)` is
  `(SpInfExports.SpInfFindFirstLine.unwrap())($($arg),*)`.
- Each C parameter becomes `$param:expr` (or `$param:ty` where C uses it as a type, `$param:ident`
  where C uses it as a field name), in the same order. Accept an optional trailing comma.
- Wrap an expression body in parentheses; a statement body (`{{...}}`, `do {{...}} while (0)`)
  becomes a `{{ ... }}` block.
- Keep C's meaning exactly: `p->f` is `(*$p).f`; `(T)x` is `($x) as T`; `sizeof(T)` is
  `core::mem::size_of::<T>()`; `L'c'` is `(b'c' as u16)`. Pointer arithmetic on bytes uses
  `.cast::<u8>().add(n)` / `wrapping_add` as the C does.
- A comparison or `&&`/`||`/`!` result is a Rust `bool`. Any other macro yields the value C
  computes, with C's type: do NOT convert an integer result to bool.
- Another macro from this list is called with `!`. Every other name (functions, constants,
  types, struct fields) is spelled exactly as in the C; it resolves where the macro is used.{scope}
- Follow the C's TYPES through every operator. `(T*)(int_expr + n)` adds INTEGERS and casts
  last -- never cast to the pointer first and `.add()`, which scales by the pointee size. An
  array field used as a pointer (`p->szKey + n`) is `(*$p).szKey.as_ptr().add(n)`; `*array` is
  `array[0]`. Narrow operands (WORD/USHORT) are widened with `as` before mixing with ULONG_PTR.
- A macro returning a POINTER from CONTAINING_RECORD is dereferenced `(*CONTAINING_RECORD!(..)).f`.
- A macro that is used as a type, or as a value with a cast to a pointer type, keeps that cast.
"""


_MACRO_RULES = re.compile(r"macro_rules!\s+([A-Za-z_]\w*)\s*\{")
_ITEM = re.compile(
    r"macro_rules!\s+([A-Za-z_]\w*)\s*\{|(?:pub\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_]\w*)\b"
)


def parse_reply(text: str, want: set[str]) -> dict[str, str]:
    """{name: macro_rules text}. Raises ValueError unless it is exactly the requested set."""
    # batch_runner already strips the fence; a raw reply still carries it.
    m = re.search(r"```rust\s*\n(.*?)```", text, re.S)
    code = m.group(1) if m else text
    out: dict[str, str] = {}
    pos = 0
    for mm in _ITEM.finditer(code):
        if mm.start() < pos:
            continue
        gap = code[pos : mm.start()].strip()
        if gap and not re.fullmatch(r"(?:#\[[^\]]*\]\s*)+(?:pub\s+)?(?:unsafe\s+)?", gap):
            raise ValueError(f"non-macro text in the reply: {gap[:80]!r}")
        depth, i = 0, code.index("{", mm.end() - 1)
        while i < len(code):
            if code[i] == "{":
                depth += 1
            elif code[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        else:
            raise ValueError(f"unbalanced braces in item {mm.group(1) or mm.group(2)}")
        name = mm.group(1) or mm.group(2)
        if name in out:
            raise ValueError(f"item {name} defined twice")
        out[name] = code[pos : i + 1].strip()  # with its attributes, which the gap held
        pos = i + 1
    tail = code[pos:].strip()
    if tail:
        raise ValueError(f"non-macro text in the reply: {tail[:80]!r}")
    if set(out) != want:
        missing, extra = sorted(want - set(out)), sorted(set(out) - want)
        raise ValueError(f"reply does not match the request: missing {missing}, extra {extra}")
    # A C call through a function-pointer table (`SpInfExports.SpInfFindFirstLine(..)`) came
    # back as `(T.f.unwrap())(..)` in all 18 of setuplib's table macros: a panic where C just
    # calls. Calling NULL is undefined in both, so the faithful spelling is unwrap_unchecked.
    out = {n: re.sub(r"\.unwrap\(\)\)\s*\(", ".unwrap_unchecked())(", t) for n, t in out.items()}
    for n, t in out.items():
        bad = _PANICKING.search(t)
        if bad:
            raise ValueError(f"macro {n} uses `{bad.group(0)}`: C has no panic path here")
    return out


_PANICKING = re.compile(
    r"\.unwrap\(\)|\.expect\(|\btry_into\b|\btry_from\b|\bpanic!|\btodo!|\bunimplemented!|"
    r"\btransmute\b"
)


def key(macros: dict[str, CMacro], thinking: str = "on") -> str:
    blob = json.dumps(
        [
            PROMPT_VERSION,
            thinking,
            sorted((m.name, m.params, m.body, m.kind) for m in macros.values()),
        ]
    )
    return hashlib.sha256(blob.encode()).hexdigest()[:16]


def legacy_key(macros: dict[str, CMacro], thinking: str = "on") -> str:
    """`key` as spelled before header functions joined (no `kind`), for macro-only sets."""
    blob = json.dumps(
        [PROMPT_VERSION, thinking, sorted((m.name, m.params, m.body) for m in macros.values())]
    )
    return hashlib.sha256(blob.encode()).hexdigest()[:16]


def c_source_location(text: str) -> str:
    """Spell C's `__FILE__`/`__LINE__` where a reply used Rust's `file!()`/`line!()`.

    `__FILE__` is a NUL-terminated `char *`; `file!()` is a `&str` with no NUL, so passing it
    on is a type error at best and an unterminated read at worst. `__LINE__` is an `int`;
    `line!()` is a `u32`. timedate's `DisplayWin32Error(e)` came back as
    `DisplayWin32ErrorDbg($e, file!(), line!())`. Applied at render so banked replies are
    corrected on replay, for $0.
    """

    # A reply's own `.as_ptr()` after `file!()` is swallowed (portcls's PC_ASSERT wrote
    # `file!().as_ptr() as PVOID`; left behind, it trailed the cast: `.. as *const c_char
    # .as_ptr()`), and the cast is parenthesized so whatever follows applies to it whole.
    def file(m: re.Match) -> str:
        cast = 'concat!(file!(), "\\0").as_ptr() as *const core::ffi::c_char'
        return f"({cast})" if re.match(r"\s*(?:as\b|\.)", m.string[m.end() :]) else cast

    text = re.sub(r"(?<![\w!(])file!\(\)(?:\.as_ptr\(\))?(?!\s*,\s*\"\\0\")", file, text)

    # C's `#exp` is a NUL-terminated string; `stringify!` is a `&str` with none, so
    # `stringify!($exp).as_ptr()` handed RtlAssert (portcls's PC_ASSERT) an unterminated read.
    text = re.sub(
        r"(?<![\w!])stringify!\(([^()]*)\)\.as_ptr\(\)",
        lambda m: f'concat!(stringify!({m.group(1)}), "\\0").as_ptr()',
        text,
    )

    def line(m: re.Match) -> str:
        # Into an ASSERT function (RtlAssert's `ULONG LineNumber`, CRT's `unsigned`), whose
        # parameter is never variadic, `as _` takes the declared type; elsewhere C's `int`,
        # which a variadic DbgPrint-style callee needs spelled.
        depth, i = 0, m.start() - 1
        while i >= 0 and not (text[i] == "(" and depth == 0):
            depth += (text[i] == ")") - (text[i] == "(")
            i -= 1
        callee = re.search(r"(\w+)\s*$", text[: max(i, 0)])
        if i >= 0 and callee and re.search(r"assert", callee.group(1), re.I):
            return "(line!() as _)"
        return "(line!() as core::ffi::c_int)"

    text = re.sub(r"(?<![\w!])line!\(\)(?!\s*as\b)", line, text)
    # C's `__FUNCTION__`/`__func__` (cmd's ERR/WARN/TRACE pass it to CmdTrace) has no stable
    # Rust spelling; the caller's module path is the nearest, as the same NUL-terminated
    # `char *`. A divergence in the logged text only, never in what the macro does.
    text = re.sub(
        r"(?<![\w!])__(?:FUNCTION|func)__(?!\w)",
        lambda _m: 'concat!(module_path!(), "\\0").as_ptr() as *const core::ffi::c_char',
        text,
    )
    # C's `NULL` converts to any pointer; the prelude's `NULL` is a typed `*mut c_void`
    # (console's UpdateFontPreview(.., NULL, ..) wanted an HFONT). `null_mut()` infers.
    return re.sub(r"(?<![\w:])NULL(?![\w(])", "core::ptr::null_mut()", text)


def bindgen_field_names(text: str) -> str:
    """A C field named by a Rust keyword is bindgen's `<kw>_`, never the raw `r#<kw>`.

    The model escapes the keyword the Rust way; the island has bindgen's rename. wininet's
    req_file_addref (internet.h) wrote `(*req_file).r#ref`, and `ref_` is the field -- the
    crate's last error on every arch.
    """
    from .crate_repair import _BINDGEN_KEYWORDS

    text = re.sub(
        r"\.r#(\w+)\b",
        lambda m: f".{m.group(1)}_" if m.group(1) in _BINDGEN_KEYWORDS else m.group(0),
        text,
    )
    # `wide_bytes!` takes the UTF-16LE BYTES of a wide literal, NUL included (`L""` is
    # `wide_bytes!(b"\0\0")`); jscript's JS_ReportErrorNumber came back `wide_bytes!("")`.
    return re.sub(r'wide_bytes!\(\s*"((?:[^"\\]|\\.)*)"\s*\)', _wide_bytes_literal, text)


def _wide_bytes_literal(m: re.Match) -> str:
    s = m.group(1)
    if "\\" in s or not s.isascii():
        return m.group(0)  # escapes / non-ASCII: left for the compiler to flag, never guessed
    return 'wide_bytes!(b"' + "".join(f"{c}\\0" for c in s) + '\\0\\0")'


#: C's truth test on any scalar -- integer, BOOL, pointer -- which a `macro_rules!` parameter
#: can be at different call sites (portcls's PC_ASSERT(exp) takes a pointer, a comparison
#: and a ULONG). Emitted into the block when an item uses it, unless the prelude has one.
CTRUTH = (
    "pub trait CTruth { fn c_truth(self) -> bool; }\n"
    "macro_rules! c_truth_int { ($($t:ty)*) => { $(impl CTruth for $t { #[inline(always)] "
    "fn c_truth(self) -> bool { self != 0 } })* }; }\n"
    "c_truth_int!(i8 u8 i16 u16 i32 u32 i64 u64 isize usize);\n"
    "impl CTruth for bool { #[inline(always)] fn c_truth(self) -> bool { self } }\n"
    "impl<T: ?Sized> CTruth for *const T { #[inline(always)] fn c_truth(self) -> bool "
    "{ !self.is_null() } }\n"
    "impl<T: ?Sized> CTruth for *mut T { #[inline(always)] fn c_truth(self) -> bool "
    "{ !self.is_null() } }"
)


def c_truth_conditions(text: str) -> str:
    """A macro PARAMETER that is an `if` condition whole -- `if !($exp)`, `if ($exp)` -- is
    C's truth test, whatever the caller passes. Rust's `!` on an integer is BITWISE and an
    `if` wants `bool`, so the reply's literal C (`!($exp)`) compiled for no caller of
    portcls's PC_ASSERT that passes a pointer or ULONG. Only a bare metavariable is
    rewritten: an expression the reply wrote has a type the reply chose."""
    return re.sub(
        r"\b(if|while)\s+(!?)\s*\(\s*(\$\w+)\s*\)\s*\{",
        lambda m: f"{m.group(1)} {m.group(2)}$crate::prelude::CTruth::c_truth({m.group(3)}) {{",
        text,
    )


def c_promoted_masks(text: str) -> str:
    """`(($status) & MPU401_DSR) == 0`: C promotes both operands to `int` before the `&`, so
    a UCHAR status masked by a constant compiles; Rust has no `u8 & u32` (portcls's
    UartFifoOkForRead/Write). Only under a comparison with 0, where the widened result is
    never stored -- the test is the same in any width that holds both operands."""
    return re.sub(
        r"\(\s*\(\s*(\$\w+)\s*\)\s*([&|^])\s*([A-Za-z_]\w*)\s*\)(\s*[!=]=\s*0\b)",
        lambda m: f"((({m.group(1)}) as i64) {m.group(2)} ({m.group(3)} as i64)){m.group(4)}",
        text,
    )


_VTBL_SLOT_CALL = re.compile(
    r"(\(\s*\*\s*\(\s*\*\s*[^()]*?\)\s*\.\s*lpVtbl\s*\)\s*\.\s*\$?\w+)\s*\)\s*\("
)


def com_vtbl_slot_calls(text: str) -> str:
    """`((*(*$m).lpVtbl).$method)(..)` -> `((*(*$m).lpVtbl).$method.unwrap_unchecked())(..)`.

    A bindgen COM vtable slot is `Option<unsafe extern "system" fn ..>`, so a macro that
    calls through it bare is E0618 at every expansion (d3dx9's SET_D3D_STATE_: 16). C calls
    the slot without a check; calling NULL is undefined in both, so this is the C, not a guess.
    """
    return _VTBL_SLOT_CALL.sub(lambda m: f"{m.group(1)}.unwrap_unchecked())(", text)


def c_promotion_of(name: str, text: str, c_body: str) -> str:
    """C's integer promotion in a model-written `macro_rules!` (c_promotion.py).

    The prompt asks for it, but a parameter's type is the caller's, so the model cannot
    spell it with `as`, and nothing checked: mcicda's FRAME_OF_ADDR (`(a)[1] * CDFRAMES_PERMIN`
    over a UCHAR[4]) came back as `u8 * c_int`, 140 errors, and a `u8 * u8` body would have
    compiled and wrapped at 256. Deterministic, applied at render, so a banked reply gets it
    on replay for $0. An arm the parser cannot read stops the stage, naming the macro."""
    from .c_promotion import PromotionError, c_body_bitnot, c_result_cast, promote_macro_rules

    try:
        return promote_macro_rules(
            text, bitnot=c_body_bitnot(c_body), result_cast=c_result_cast(c_body)
        )
    except PromotionError as e:
        raise PromotionError(
            f"macro {name}: C integer promotion cannot read the port ({e}); hand-port it "
            "above the generated block with C's promotions spelled as `as` casts"
        ) from e


def render_items(ported: dict[str, str], macros: dict[str, CMacro]) -> dict[str, str]:
    """Each ported item as it stands in the block, `gen:`-stamped (generated_items.py)."""
    out = {}
    for name, text in ported.items():
        m = macros[name]
        text = com_vtbl_slot_calls(
            bindgen_field_names(c_promoted_masks(c_truth_conditions(c_source_location(text))))
        )
        if m.kind == "macro":
            text = c_promotion_of(name, text, m.body)
        if m.kind == "fn":
            item = f"// {m.where}: header-inline `{name}`\n#[allow(dead_code)]\n{text}"
        else:
            item = (
                f"// {m.where}: {m.c_text()}\n#[allow(unused_macros)]\n{text}\n"
                f"#[allow(unused_imports)]\npub(crate) use {name};"
            )
        out[name] = generated_items.stamp(item)
    return out


def render(ported: dict[str, str], macros: dict[str, CMacro]) -> str:
    return render_block(render_items(ported, macros))


def render_block(items: dict[str, str]) -> str:
    return "\n".join([BEGIN, *(items[n] for n in sorted(items)), END]) + "\n"


# An item's first line is its `// <file>:<line>: ...` provenance comment (render_items).
_ITEM_HEAD = re.compile(r"^// [^\s:]+:\d+: ", re.M)


def split_block(body: str) -> dict[str, str]:
    """A block body back into {name: item text}, the inverse of render_items."""
    starts = [m.start() for m in _ITEM_HEAD.finditer(body)]
    out = {}
    for a, b in zip(starts, [*starts[1:], len(body)][: len(starts)], strict=True):
        item = body[a:b].strip("\n")
        m = _ITEM.search(item)
        if m:
            out[m.group(1) or m.group(2)] = item
    return out


def in_scope_macros(prelude: Path) -> set[str]:
    """Rust macros the prelude already provides OUTSIDE the generated block."""
    text = prelude.read_text()
    text = re.sub(re.escape(BEGIN) + r".*?" + re.escape(END), "", text, flags=re.S)
    names = set(_MACRO_RULES.findall(text))
    # The shared crate re-exports functions and constants too (`max`, `InterlockedIncrement`,
    # `UNICODE_NULL`): listing `max` here told the model to write `max!`, a halting error.
    shared = prelude.parents[2] / "win32macros-rust" / "src" / "lib.rs"
    shared_macros = set(_MACRO_RULES.findall(shared.read_text())) if shared.is_file() else set()
    for m in re.finditer(r"pub use win32macros_rust::\{([^}]*)\}", text):
        names |= {n.strip() for n in m.group(1).split(",") if n.strip() in shared_macros}
    return names


def existing(prelude: Path) -> set[str]:
    m = re.search(re.escape(BEGIN) + r"(.*?)" + re.escape(END), prelude.read_text(), re.S)
    if not m:
        return set()
    return {a or b for a, b in _ITEM.findall(m.group(1))}


def hand_ported(prelude: Path) -> set[str]:
    """Items defined OUTSIDE the generated block: a hand port, which the stage must not shadow.

    The block is rebuilt from the bank on every replay, so a fix made inside it is undone by
    the next run; moving the item above the block is how it stays fixed (atapi's
    NUM_TO_BITMAP needed C's integer promotion spelled out).
    """
    text = prelude.read_text()
    m = re.search(re.escape(BEGIN) + r".*?" + re.escape(END), text, re.S)
    outside = text[: m.start()] + text[m.end() :] if m else text
    return {a or b for a, b in _ITEM.findall(outside)}


def write_block(prelude: Path, block: str) -> bool:
    text = prelude.read_text()
    m = re.search(re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n?", text, re.S)
    outside = text[: m.start()] + text[m.end() :] if m else text
    if "CTruth::c_truth" in block and not re.search(r"\btrait CTruth\b", outside):
        block = block.replace(BEGIN + "\n", BEGIN + "\n" + CTRUTH + "\n", 1)
    new = text[: m.start()] + block + text[m.end() :] if m else text.rstrip("\n") + "\n\n" + block
    if new == text:
        return False
    prelude.write_text(new)
    return True


# --------------------------------------------------------------------------------------
# expanding them in the C instead
# --------------------------------------------------------------------------------------

_C_LITERAL_OR_COMMENT = re.compile(
    r'/\*.*?\*/|//[^\n]*|L?"(?:\\.|[^"\\\n])*"|L?\'(?:\\.|[^\'\\\n])+\'', re.S
)


def _expandable(m: CMacro) -> bool:
    """A macro worth expanding before the model sees the body.

    Function-like ones always (their arguments' TYPES are only known at the call site, where
    C promotes silently and Rust does not -- a ported `macro_rules!` body has one typing for
    every caller, and setuplib's GetPartEntryOffsetInBytes (`i64 * u32`) failed in it). An
    object-like one only when it NAMES something -- a member (`(SpInfExports.SpInfFindFirstLine)`)
    or a function (`InstallFatBootCode`) -- never a constant: those stay names for the seal.
    `#`/`##` bodies are left alone (stringizing and pasting are not textual substitution).
    """
    if m.kind != "macro" or "#" in m.body:
        return False
    if m.params is not None:
        return True
    body = m.body.strip()
    return bool(
        re.fullmatch(r"\(?\s*[A-Za-z_]\w*\s*(?:(?:\.|->)\s*[A-Za-z_]\w*\s*)+\)?", body)
        or (re.fullmatch(r"[A-Za-z_]\w*", body) and not re.fullmatch(r"[A-Z0-9_]+", body))
    )


def _split_args(text: str, open_idx: int) -> tuple[list[str], int] | None:
    """Arguments of the call whose `(` is at open_idx, and the index past its `)`."""
    depth, i, start, args = 0, open_idx, open_idx + 1, []
    while i < len(text):
        lit = _C_LITERAL_OR_COMMENT.match(text, i)
        if lit:
            i = lit.end()
            continue
        c = text[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                args.append(text[start:i])
                return [a.strip() for a in args] if any(a.strip() for a in args) else [], i + 1
        elif c == "," and depth == 1:
            args.append(text[start:i])
            start = i + 1
        i += 1
    return None


_GOTO = re.compile(r"\bgoto\s+[A-Za-z_]\w*")


def leaves_caller(m: CMacro) -> bool:
    """A macro that jumps to a label of the function that USES it (mmc_new's
    `CHK_HR(stmt) do { hr = (stmt); if (FAILED(hr)) goto CleanUp; } while (0)`).

    No `macro_rules!` port can work: Rust labels are hygienic, so a `break 'CleanUp` written in
    the macro never names the caller's block, and no parameter can carry a label. The only
    faithful lowering is the C preprocessor's own -- substitute it into the body before the
    model sees it, where the goto becomes the body's own control flow.
    """
    return m.kind == "macro" and bool(_GOTO.search(_C_LITERAL_OR_COMMENT.sub(" ", m.body)))


def _c_string(arg: str) -> str:
    return '"' + " ".join(arg.split()).replace("\\", "\\\\").replace('"', '\\"') + '"'


def expand(
    text: str, defs: dict[str, CMacro], depth: int = 16, *, control_flow: bool = False
) -> tuple[str, set[str]]:
    """`text` with the module's own expandable macros substituted, and the names expanded.

    C's rules where they matter here: arguments are expanded before substitution, a
    parameter is replaced as a whole token, and a macro's name is NOT re-expanded inside its
    own expansion -- `#define SpInfFindFirstLine (SpInfExports.SpInfFindFirstLine)` would
    otherwise nest forever. String literals and comments are never touched.

    `control_flow` expands ONLY the macros that leave the caller (`leaves_caller`), and those
    with C's whole rule set: a `#param` stringizes the unexpanded argument (imm32's
    `CHECK_IME_FN(name)` logs `#name`), and a statement body (`do { .. } while (0)`) is not
    wrapped in parentheses, which would make it an expression C cannot parse.
    """
    if control_flow:
        usable = {n: m for n, m in defs.items() if leaves_caller(m) and "##" not in m.body}
    else:
        usable = {n: m for n, m in defs.items() if _expandable(m)}
    if not usable:
        return text, set()
    used: set[str] = set()
    names = re.compile(
        r"\b(" + "|".join(map(re.escape, sorted(usable, key=len, reverse=True))) + r")\b"
    )

    def run(text: str, disabled: frozenset[str], level: int) -> str:
        if level > depth:
            return text
        out, i = [], 0
        while i < len(text):
            lit = _C_LITERAL_OR_COMMENT.match(text, i)
            if lit:
                out.append(lit.group(0))
                i = lit.end()
                continue
            m = names.match(text, i)
            if (
                not m
                or m.group(1) in disabled
                or (i and (text[i - 1].isalnum() or text[i - 1] == "_"))
            ):
                out.append(text[i])
                i += 1
                continue
            mac = usable[m.group(1)]
            inner = disabled | {mac.name}
            if mac.params is None:
                out.append(run(mac.body, inner, level + 1))
                used.add(mac.name)
                i = m.end()
                continue
            j = m.end()
            while j < len(text) and text[j] in " \t\n":
                j += 1
            split = _split_args(text, j) if j < len(text) and text[j] == "(" else None
            if split is None:
                out.append(m.group(1))  # named, not called (or unbalanced): leave it
                i = m.end()
                continue
            args, end = split
            variadic = bool(mac.params) and mac.params[-1] == "..."
            fixed = mac.params[:-1] if variadic else mac.params
            if len(args) < len(fixed) or (not variadic and len(args) != len(fixed)):
                out.append(text[i:end])  # arity mismatch: leave it for the compiler to judge
                i = end
                continue
            expanded_args = [run(a, disabled, level + 1) for a in args]
            body = mac.body
            if control_flow:
                for p, a in zip(fixed, args, strict=False):
                    body = re.sub(rf"#\s*{re.escape(p)}\b", lambda _m, a=a: _c_string(a), body)
            for p, a in zip(fixed, expanded_args, strict=False):
                # Outside literals only in the control-flow mode: the plain mode's output is
                # a banked question, and changing what it substitutes would re-buy bodies.
                body = (
                    _substitute_param(body, p, a)
                    if control_flow
                    else re.sub(rf"\b{re.escape(p)}\b", lambda _m, a=a: a, body)
                )
            if variadic:
                body = body.replace("__VA_ARGS__", ", ".join(expanded_args[len(fixed) :]))
            body = run(body, inner, level + 1)
            statement = control_flow and (body.startswith(("do", "{")) or ";" in body)
            out.append(
                body if statement or (body.startswith("(") and body.endswith(")")) else f"({body})"
            )
            used.add(mac.name)
            i = end
        return "".join(out)

    return run(text, frozenset(), 0), used


def _substitute_param(body: str, param: str, arg: str) -> str:
    """Replace `param` as a whole token, outside string literals: a stringized parameter is
    already a literal by now, and `"%s lacks x"` must not become `"%s lacks glFinish"`."""
    out, i = [], 0
    tok = re.compile(rf"\b{re.escape(param)}\b")
    for lit in _C_LITERAL_OR_COMMENT.finditer(body):
        out.append(tok.sub(lambda _m: arg, body[i : lit.start()]))
        out.append(lit.group(0))
        i = lit.end()
    out.append(tok.sub(lambda _m: arg, body[i:]))
    return "".join(out)


def strip_literals(text: str) -> str:
    """`text` with C comments and string/char literals blanked, for name scans."""
    return _C_LITERAL_OR_COMMENT.sub(" ", text)
