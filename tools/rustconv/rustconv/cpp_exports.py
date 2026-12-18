"""A C++ module's .spec exports of class members, rendered as Rust export shims.

A C++ DLL can export its classes' members. framedyn.spec maps each MSVC-decorated name to the
Itanium symbol our compiler gives the member:

    @ thiscall -arch=i386 ?AllocBuffer@CHString@@IAEXH@Z(long) _ZN8CHString11AllocBufferEi

A cppapp port renders a member as a Rust METHOD (`impl CHString { fn AllocBuffer(..) }`), which
has no C symbol at all. So a flip would silently export none of them; framedyn exports 80.
Each one gets a shim here: a function under the member's exact symbol, with the member's
exact C++ calling convention, that forwards to the Rust method.

The convention is clang's own lowering of the member, read off its IR on all three targets
(`define x86_thiscallcc void @_ZNK8CHString4LeftEi(ptr sret %0, ptr %this, i32)`):

* `this` is an explicit first parameter. A class returned BY VALUE whose copy or destruction
  is non-trivial goes through a hidden result pointer that comes BEFORE `this`, and the
  callee returns that pointer.
* i386: a `thiscall` member is `extern "thiscall"`, whose first parameter goes in ECX (the
  result pointer, when there is one, which is what clang does too), and the rest go on the
  stack, callee-popped. A `stdcall` export pops all of its stack, the result pointer
  included, but is DECORATED without it (`__ZplRK8CHStringS1_@8` pops 12). Rust would
  decorate `@12`, so the shim keeps its Rust name and a `global_asm!` `.set` aliases clang's
  spelling onto it.
* x86_64: the C convention, with the parameter order above.
* aarch64: the result pointer travels in x8, which no Rust signature can ask for, so a naked
  trampoline moves it into x0 (shifting the rest up) and branches to the shim.

Every spec export that names an Itanium symbol must bind to a member or free function of
the model, or this refuses: a missing export is a link failure at best, and at worst a
caller that binds to nothing.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from .cpp_model import ClassModel, FreeFunc, Method, ModuleModel


class CppExportError(RuntimeError):
    pass


# spec2def's -arch names -> ours. `win32` is i386, `win64` both 64-bit arches. 32-bit ARM
# (`arm`) is not a target we build.
_ARCHES = {
    "i386": {"i386"},
    "x86": {"i386"},
    "win32": {"i386"},
    "x86_64": {"amd64"},
    "amd64": {"amd64"},
    "arm64": {"arm64"},
    "win64": {"amd64", "arm64"},
}
ALL_ARCHES = frozenset({"i386", "amd64", "arm64"})
_CFG = {"i386": 'target_arch = "x86"', "amd64": 'target_arch = "x86_64"',
        "arm64": 'target_arch = "aarch64"'}  # fmt: skip


@dataclass
class SpecExport:
    convention: str  # thiscall | stdcall | cdecl | fastcall
    name: str  # the exported (MSVC) name
    target: str  # the Itanium symbol as the spec writes it (maybe with `@N`)
    arches: set[str] = field(default_factory=set)


def itanium_key(symbol: str) -> str:
    """One spelling for an Itanium symbol however it is decorated: clang's i386 stdcall
    `\\x01__ZN8CHString7ReleaseEP12CHStringData@4`, the spec's `..Data@4`, and the plain
    64-bit name all become `_ZN8CHString7ReleaseEP12CHStringData`. The complete- and
    base-object constructor (C1/C2) and destructor (D1/D2) are one body without virtual
    bases, and the spec names C1/D1 where clang's AST may name either."""
    s = re.sub(r"@\d+$", "", symbol.lstrip("\x01"))
    s = "_Z" + s.split("_Z", 1)[1] if "_Z" in s else s
    return re.sub(r"(?<=[0-9A-Za-z_])([CD])2(?=E)", r"\g<1>1", s)


def parse_spec(text: str) -> list[SpecExport]:
    """The spec's exports whose target is an Itanium (`_Z`) symbol, one entry per target with
    every arch that exports it. A commented (`;@`) line is no export."""
    # The same symbol exported under per-arch MSVC names (`IAEXH` on i386, `IEAAXH` on
    # win64) is ONE shim: merged by symbol and convention.
    out: dict[tuple[str, str], SpecExport] = {}
    for line in text.splitlines():
        m = re.match(r"^\s*(?:@|\d+)\s+(\w+)\s+((?:-\S+\s+)*)(\S+?)(\([^)]*\))?\s+(\S+)", line)
        if not m:
            continue
        convention, flags, name, _args, target = m.groups()
        if convention in ("stub", "extern", "variable") or "_Z" not in target:
            continue
        arches: set[str] = set()
        for flag in re.findall(r"-arch=(\S+)", flags):
            for a in flag.split(","):
                arches |= _ARCHES.get(a, set())
        if "-arch=" not in flags:
            arches = set(ALL_ARCHES)
        if not arches:
            continue  # only arches we do not build (32-bit ARM)
        e = out.setdefault((itanium_key(target), convention), SpecExport(convention, name, target))
        e.arches |= arches
    return list(out.values())


@dataclass
class _Bound:
    export: SpecExport
    cls: ClassModel | None
    method: Method | None
    func: FreeFunc | None
    mangled: str  # clang's i386 symbol for it


def bind(model: ModuleModel, exports: list[SpecExport]) -> list[_Bound]:
    index: dict[str, tuple[ClassModel | None, Method | None, FreeFunc | None, str]] = {}
    for cls in model.classes.values():
        for m in cls.methods:
            if m.mangled and m.body is not None:
                index.setdefault(itanium_key(m.mangled), (cls, m, None, m.mangled))
    for f in model.functions:
        if f.mangled:
            index.setdefault(itanium_key(f.mangled), (None, None, f, f.mangled))
    bound, missing = [], []
    for e in exports:
        hit = index.get(itanium_key(e.target))
        if hit is None:
            missing.append(f"{e.name} -> {e.target}")
            continue
        bound.append(_Bound(e, *hit))
    if missing:
        raise CppExportError(
            f"{len(missing)} spec export(s) name a C++ symbol no member or function of the "
            "module defines (a flip would leave each unexported):\n  "
            + "\n  ".join(sorted(missing))
            + "\nfix: the member is defined in a TU or header the model did not read "
            "(`port cppapp --own <header>`), or the spec names a symbol nothing defines"
        )
    return bound


def _by_value_class(c_type: str, model: ModuleModel) -> ClassModel | None:
    """The module class `c_type` returns by value, if it does (not a pointer or reference)."""
    t = re.sub(r"\b(?:const|volatile|class|struct)\b", "", c_type).strip()
    if "*" in t or "&" in t:
        return None
    return next((c for c in model.classes.values() if c.name == t or c.qualified == t), None)


def _indirect_return(cls: ClassModel) -> bool:
    """Itanium returns a class through the hidden result pointer when it is not trivial for
    the purposes of calls: a user destructor or copy constructor makes it so."""
    for m in cls.methods:
        if m.kind == "dtor":
            return True
        if m.kind == "ctor" and len(m.params) == 1:
            t = re.sub(r"\s+", " ", m.params[0].c_type)
            if re.fullmatch(rf"(?:const )?(?:class )?{re.escape(cls.name)} ?&", t):
                return True
    return False


def render(
    model: ModuleModel,
    exports: list[SpecExport],
    *,
    params_of,
    rust_type,
    is_virtual,
) -> str:
    """The shims, one per export. `params_of(m)` / `rust_type(c)` / `is_virtual(cls, m)` are
    cpp_app's own, so a shim's types are the very ones the method was rendered with."""
    if not exports:
        return ""
    out = [
        "// ---- .spec exports of C++ members (cpp_exports): each forwards, under the member's",
        "// Itanium symbol and C++ calling convention, to the Rust method that is its body. ----",
    ]
    for i, b in enumerate(bind(model, exports)):
        out.append(_render_one(i, b, model, params_of, rust_type, is_virtual))
    return "\n".join(out) + "\n"


def _render_one(i, b: _Bound, model, params_of, rust_type, is_virtual) -> str:
    e, cls, m = b.export, b.cls, b.method
    slug = f"__cxx_export_{i}"
    if m is not None:
        assert cls is not None
        params = params_of(m)
        ret_c = m.return_type if m.kind in ("method", "operator") else "void"
        conv = re.fullmatch(r"operator\s+([A-Za-z_].*)", m.name)
        if conv and ret_c in ("void", ""):
            # A conversion operator's type IS its name (`operator const unsigned short *`);
            # the model records `void` for it.
            ret_c = conv.group(1).strip()
        has_this = not m.static
        if m.kind == "ctor":
            ctors = [x for x in cls.methods if x.kind == "ctor"]
            call = f"(*this).__ctor_{ctors.index(m)}(__ARGS__)"
        elif m.kind == "dtor":
            call = "core::ptr::drop_in_place(this)"
        elif m.static:
            call = f"{cls.name}::{m.rust_name}(__ARGS__)"
        else:
            # A qualified call (`Provider::Flush`), never dispatch: the exported symbol IS
            # this class's definition.
            suffix = "__body" if is_virtual(cls, m) else ""
            call = f"(*this).{m.rust_name}{suffix}(__ARGS__)"
        what = f"{cls.qualified}::{m.name}"
        this_ty = f"*mut {cls.name}"
    else:
        f = b.func
        assert f is not None
        sig = re.match(r"\s*(.*?)\b" + re.escape(f.name) + r"\s*\((.*)\)\s*$", f.signature, re.S)
        if sig is None:
            raise CppExportError(f"{f.name}: cannot read its signature {f.signature!r}")
        ret_c = re.sub(r"\b(?:static|inline|WINAPI|__stdcall|__cdecl|extern)\b", "", sig.group(1))
        ret_c = " ".join(ret_c.split())
        params = []
        for k, p in enumerate(x for x in _split_params(sig.group(2)) if x and x != "void"):
            pm = re.match(r"(.*?)(\w+)$", p.strip())
            c_type, name = (
                (pm.group(1), pm.group(2)) if pm and pm.group(1).strip() else (p, f"a{k}")
            )
            params.append((name, rust_type(c_type.strip())))
        has_this = False
        args_decl = ", ".join(f"{n}: {t}" for n, t in params)
        ret_rust = rust_type(ret_c) if ret_c != "void" else ""
        # The translated free function is `#[no_mangle] extern "C"` in whichever unit module
        # its TU became; cpp_classes names it by symbol, as _allocator_exports does.
        # ... and in the ABI its declaration asks for: framedyn's `CHString WINAPI
        # operator+(..)` is stdcall, so an `extern "C"` declaration of it names
        # `_cxx_op_add__4` on i386 where the definition is `_cxx_op_add__4@8`.
        f_abi = (
            "system"
            if re.search(
                r"\b(?:WINAPI|__stdcall|CALLBACK|APIENTRY|STDMETHODCALLTYPE)\b", sig.group(1)
            )
            else "C"
        )
        call = (
            f'{{ extern "{f_abi}" {{ fn {f.name}({args_decl})'
            f"{' -> ' + ret_rust if ret_rust else ''}; }} {f.name}(__ARGS__) }}"
        )
        what = f.name
        this_ty = ""
    by_value = _by_value_class(ret_c, model)
    sret = by_value is not None and _indirect_return(by_value)
    sret_ty = by_value.name if by_value is not None else ""
    if by_value is not None and not sret:
        raise CppExportError(
            f"{what}: returns {by_value.name} by value, trivially copyable: Itanium returns that "
            "in registers by size class, which cpp_exports does not lay out yet"
        )
    ret_rust = "" if ret_c in ("void", "") else rust_type(ret_c)
    # A C++ reference is a pointer at the ABI. A Rust `&T` in an extern signature needs a
    # lifetime it cannot name (E0106), so the shim takes and returns raw pointers and
    # reborrows for the method, which keeps its own reference types.
    args = ", ".join(_reborrow(n, t) for n, t in params)
    params = [(n, _as_pointer(t)) for n, t in params]
    body_call = call.replace("__ARGS__", args)
    if ret_rust.startswith("&"):
        ret_rust = _as_pointer(ret_rust)
        body_call = f"{body_call} as {ret_rust}"
    decl = []
    if sret:
        decl.append(f"__ret: *mut {sret_ty}")
    if has_this:
        decl.append(f"this: {this_ty}")
    decl += [f"{n}: {t}" for n, t in params]
    sig = ", ".join(decl)
    if sret:
        body = f"{{ __ret.write({body_call}); __ret }}"
        ret_sig = f" -> *mut {sret_ty}"
    else:
        body = f"{{ {body_call} }}"
        ret_sig = f" -> {ret_rust}" if ret_rust else ""

    lines = [f"// {e.name} -> {e.target}: {what}"]
    i386 = "i386" in e.arches
    wide = sorted(e.arches - {"i386"})
    if i386:
        # The convention is the MEMBER's, as clang compiled it, never the spec's label:
        # framedyn.spec calls the static `__stdcall CHString::Release(CHStringData*)`
        # "thiscall" (and hand-writes its `@4`). A non-static member is thiscall; a symbol
        # clang decorated `@N` is stdcall, and that `@N` (which leaves out a result pointer
        # the callee still pops) is the one to export. Rust's own decoration would count
        # `__ret`, so the shim keeps Rust's name and a `global_asm!` alias gives it clang's.
        # (An `export_name` behind LLVM's `\x01` no-mangle prefix is the obvious spelling
        # and is WRONG: from opt-level 1 rustc internalizes and drops it, and framedyn's
        # i386 link found none of its seven stdcall exports.)
        deco = re.search(r"@(\d+)$", b.mangled)
        if b.method is not None and b.method.variadic:
            # A `...` member is cdecl with `this` pushed first (Itanium i386; clang's
            # `define void @_ZN8CHString6FormatEPKtz(ptr %this, ptr %0, ...)`), never thiscall:
            # a thiscall shim would read `this` from ECX, which the caller never set.
            # The variadic tail is not reachable from stable Rust; the caller pops it.
            abi, name = "C", itanium_key(e.target)
        elif has_this:
            abi, name = "thiscall", itanium_key(e.target)
        elif deco:
            abi, name = "stdcall", slug
            rust_sym = f"_{slug}@{int(deco.group(1)) + (4 if sret else 0)}"
            clang_sym = "_" + itanium_key(b.mangled) + f"@{deco.group(1)}"
            alias = (
                f"#[cfg({_CFG['i386']})]\ncore::arch::global_asm!(\n"
                f'    ".globl \\"{clang_sym}\\"",\n'
                f'    ".set \\"{clang_sym}\\", {rust_sym}",\n);'
            )
        else:
            abi, name = "C", itanium_key(e.target)
        lines.append(
            f'#[cfg({_CFG["i386"]})]\n#[export_name = "{name}"]\n'
            f'pub unsafe extern "{abi}" fn {slug}({sig}){ret_sig} {body}'
        )
        if abi == "stdcall":
            lines.append(alias)
    if wide:
        name = itanium_key(e.target)
        direct = [a for a in wide if not (sret and a == "arm64")]
        if direct:
            cfg = " , ".join(_CFG[a] for a in direct)
            cfg = cfg if len(direct) == 1 else f"any({cfg})"
            lines.append(
                f'#[cfg({cfg})]\n#[export_name = "{name}"]\n'
                f'pub unsafe extern "C" fn {slug}({sig}){ret_sig} {body}'
            )
        if sret and "arm64" in wide:
            # AAPCS64 passes the result pointer in x8: shift x0.. up one and put it first.
            n = len(decl) - 1  # the register parameters after __ret
            if n > 7:
                raise CppExportError(f"{what}: {n} parameters after the result pointer on arm64")
            moves = [f'"mov x{k + 1}, x{k}",' for k in range(n - 1, -1, -1)]
            lines.append(
                f"#[cfg({_CFG['arm64']})]\n"
                f'unsafe extern "C" fn {slug}__impl({sig}){ret_sig} {body}\n'
                f'#[cfg({_CFG["arm64"]})]\n#[unsafe(naked)]\n#[export_name = "{name}"]\n'
                f'pub unsafe extern "C" fn {slug}() {{\n'
                f'    core::arch::naked_asm!({" ".join(moves)} "mov x0, x8", '
                f'"b {{f}}", f = sym {slug}__impl)\n}}'
            )
    return "\n".join(lines)


def _as_pointer(t: str) -> str:
    """`&T` / `&'a T` / `&mut T` -> `*const T` / `*mut T`; anything else unchanged."""
    m = re.fullmatch(r"&\s*(?:'\w+\s+)?(mut\s+)?(.+)", t.strip())
    if m is None:
        return t
    return f"*{'mut' if m.group(1) else 'const'} {m.group(2).strip()}"


def _reborrow(name: str, t: str) -> str:
    m = re.fullmatch(r"&\s*(?:'\w+\s+)?(mut\s+)?.+", t.strip())
    if m is None:
        return name
    return f"&mut *{name}" if m.group(1) else f"&*{name}"


def _split_params(text: str) -> list[str]:
    out, depth, cur = [], 0, ""
    for ch in text:
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
            continue
        depth += (ch in "(<") - (ch in ")>")
        cur += ch
    out.append(cur.strip())
    return out
