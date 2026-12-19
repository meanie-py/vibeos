"""Render a C++ application module's classes as Rust, deterministically.

The split is the one the COM path established: the model translates method BODIES, and
never invents layout, dispatch or lifetime. Here the source of truth is `cpp_model` (clang's
own view of the classes) and the target is what the C++ compiler itself builds:

* a class is a `#[repr(C)]` struct; each base class is an embedded field `__baseK` (the
  primary base first, so a pointer to the derived object is a pointer to it), and a class
  that starts a polymorphic hierarchy carries `__vtbl` first;
* each virtual method is a slot in that vtable, filled per concrete class with the final
  overrider, through a `this`-adjusting thunk for a secondary base (`offset_of!`);
* a virtual method `m` is a generated dispatcher, `m(&mut self, ..)`, that calls through the
  vtable; its translated body is `m__body`. A non-virtual method is its body;
* the destructor body becomes `Drop`, so Rust destroys bases and members after it, as C++
  does; `delete` of a polymorphic object goes through a vtable `__delete` slot;
* constructors are `__ctor_N(&mut self, ..)`; `T__make_N(..) -> T`, `T__new_N(..) -> *mut T`
  and `T__zeroed() -> T` are the free functions the lowered text (`cpp_lower`) calls.

Bodies come from translating SYNTHETIC TUs: every lowered method as a free function
`RET <Class>__<name>(Class *this_, ..)`, every lowered free function as itself. `assemble`
then moves each translated `<Class>__<name>` into `impl <Class>` as `name(&mut self, ..)`
with `let this_: *mut Self = self;` — a textual move, so the model's own types survive and
nothing here re-states a signature the model already wrote.
"""

from __future__ import annotations

import functools
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

from . import atl_contract, cpp_exports, cpp_templates
from .cpp_core import c_type_to_rust
from .cpp_model import (
    ATL_IMPL_METHODS,
    ATL_WINDOW_STATE_FIELD,
    RUST_UNRAWABLE,
    ClassModel,
    Field,
    FreeFunc,
    GlobalVar,
    Method,
    ModuleModel,
    _is_interface,
    atl_base_alias,
    short_name,
)


class CppAppError(RuntimeError):
    pass


# ---------------------------------------------------------------------------------------
# types
# ---------------------------------------------------------------------------------------

#: `SM_RESULT (ControllerResetMachine::*)(CrEvent) __attribute__((thiscall))`: a pointer to
#: a member function. cppapp renders every method `fn m(&mut self, ..)`, so the pointer is that
#: fn's type with the receiver first, and `&C::m` is `Some(C::m)`.
_MEMFNPTR_RE = re.compile(
    r"^(?P<ret>.+?)\s*\(\s*(?P<cls>[A-Za-z_][\w:]*)::\*\s*\)\s*\((?P<args>.*?)\)"
    r"(?:\s*const)?(?:\s*__attribute__\(\(\w+\)\))?$"
)
_FNPTR_RE = re.compile(
    r"^(?P<ret>.+?)\s*\(\s*(?P<cc>__stdcall|__cdecl|CALLBACK|WINAPI)?\s*\*\s*\)\s*\((?P<args>.*?)\)"
    # A C++ TU's desugared `PFN_HUB_TIMER_FIRED`: `void (*)(PVOID) __attribute__((stdcall))`.
    r"(?:\s*__attribute__\(\((?P<attr>\w+)\)\))?$"
)


def _is_member_fn_ptr(c_type: str, model) -> bool:
    """A pointer to a member function is TWO words in the Itanium ABI clang uses here --
    `{ fn-or-vtable-offset, this-adjustment }` -- where its Rust rendering, `Option<unsafe fn>`,
    is one. The field keeps that Rust type (the bodies call through it) and is followed by a
    zero `__<name>_adj`, so the object is laid out as C++'s: ucx01000's UcxUsbDevice was a
    word short after m_PendingOperationDone, harmless only while no C++ ever reads it."""
    c = " ".join(re.sub(r"\bvolatile\b", " ", c_type).split())
    for ns in _namespaces(model):
        c = c.replace(f"{ns}::", "")
    return _MEMFNPTR_RE.match(c) is not None


def short(name: str) -> str:
    """A class's short name; ATL's window templates are their CWindow (cpp_model)."""
    return atl_base_alias(name)


def needs_atl_window_state(cls: ClassModel) -> bool:
    """Whether `cls` carries ATL's window-implementation state as data: it derives from the
    ATL window template itself and either overrides `GetWindowProc` (its own procedure then
    keeps the state, as CShellBrowser's does) or a body of its own reads that state, which
    cpp_model.base_path routes to the `__atl_win` field. Every other window keeps none:
    atl_rust::win routes it by window property and holds nothing of ATL's thunk state."""
    if atl_template(cls) is None:
        return False
    if any(m.name == "GetWindowProc" and not m.static for m in cls.methods):
        return True
    return any(f"{ATL_WINDOW_STATE_FIELD}." in (m.lowered or "") for m in cls.methods)


_ATL_WINDOW_STATE = """\
/// ATL's `CWindowImplRoot` / `CWindowImplBaseT` data, for a window class whose own code
/// reads it (`needs_atl_window_state`): the message being dispatched, the WINSTATE_DESTROYED
/// bit, and the superclass procedure. atl_rust::win sets `m_pfnSuperWindowProc` before the
/// class's own procedure first runs, to what ATL's would be (the subclassed window's previous
/// procedure, else `DefWindowProc`); the other two belong to that procedure alone.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CWindowImplState {
    pub m_pCurrentMsg: *const _ATL_MSG,
    pub m_dwState: DWORD,
    pub m_pfnSuperWindowProc: WNDPROC,
}
/// atlwin.h's `CWindowImplRoot::WINSTATE_DESTROYED`.
pub const WINSTATE_DESTROYED: DWORD = 0x00000001;
"""


def island_pointer_types(text: str) -> frozenset[str]:
    """`pub type X = *...;` names, closed over `pub type Y = X;` aliases."""
    ptrs = set(re.findall(r"^pub type (\w+) = \*", text, re.M))
    aliases = re.findall(r"^pub type (\w+) = (\w+);", text, re.M)
    grew = True
    while grew:
        grew = False
        for a, b in aliases:
            if b in ptrs and a not in ptrs:
                ptrs.add(a)
                grew = True
    return frozenset(ptrs)


def atl_template(cls: ClassModel) -> str | None:
    """`CWindowImpl` / `CDialogImpl` / `CPropertyPageImpl` when the class derives from one."""
    for b in cls.bases:
        t = b.name.split("<")[0].split("::")[-1].strip()
        if t in ("CWindowImpl", "CDialogImpl", "CPropertyPageImpl"):
            return t
    return None


def rust_type(c: str, model: ModuleModel, *, field: bool = False) -> str:
    """C++ declarator -> Rust type. Module classes and enums by their short name; a
    reference FIELD is a pointer (a struct cannot hold a borrow), a reference parameter or
    return is `&mut T` / `&T`."""
    # Rust has no volatile TYPE, only volatile accesses: CUnknownImpl's `volatile LONG m_Ref`
    # is touched through InterlockedIncrement/Decrement, which are the atomic accesses.
    c = " ".join(re.sub(r"\bvolatile\b", " ", c).split())
    for ns in _namespaces(model):
        c = c.replace(f"{ns}::", "")
    mp = _MEMFNPTR_RE.match(c)
    if mp:
        args = [a.strip() for a in _split(mp.group("args")) if a.strip() not in ("", "void")]
        ret = mp.group("ret").strip()
        r = "" if ret == "void" else f" -> {rust_type(ret, model)}"
        recv = f"&mut {short(mp.group('cls').split('::')[-1])}"
        return f"Option<unsafe fn({', '.join([recv, *(rust_type(a, model) for a in args)])}){r}>"
    m = _FNPTR_RE.match(c)
    if m:
        args = [a.strip() for a in _split(m.group("args")) if a.strip() not in ("", "void")]
        stdcall = m.group("cc") in ("__stdcall", "CALLBACK", "WINAPI")
        abi = "system" if stdcall or m.group("attr") == "stdcall" else "C"
        ret = m.group("ret").strip()
        r = "" if ret == "void" else f" -> {rust_type(ret, model)}"
        return (
            f'Option<unsafe extern "{abi}" fn({", ".join(rust_type(a, model) for a in args)}){r}>'
        )
    arr = re.match(r"^(.*?)\s*\[(.+)\]$", c)
    if arr:
        return f"[{rust_type(arr.group(1), model)}; {arr.group(2).strip()} as usize]"
    if c == "bool":
        return "bool"
    if c in ("float",):
        return "f32"
    if c in ("double",):
        return "f64"
    if "<" in c:
        # A field or global of a registered template type (`CicArray<GUID> m_array`).
        tb = cpp_templates.template_base(c, lambda a: rust_type(a, model))
        if tb is not None:
            return tb.rust_type
    t = c_type_to_rust(c)
    if field and t.startswith("&"):
        t = (
            "*"
            + ("const " if t.startswith("&") and not t.startswith("&mut") else "mut ")
            + t.lstrip("&").removeprefix("mut ").strip()
        )
    return t


#: A bit-field's declared type -> (storage bits, signed). The Windows targets lay bit-fields
#: out the MS way: a run of same-typed bit-fields shares one unit OF THAT TYPE, and a field
#: that does not fit, or a change of type size, starts the next unit. A type not listed is
#: refused, not guessed: its unit's size IS the layout.
_BITFIELD_TYPES: dict[str, tuple[int, bool]] = {
    **dict.fromkeys(
        (
            "UINT",
            "ULONG",
            "DWORD",
            "unsigned int",
            "unsigned",
            "unsigned long",
            "UINT32",
            "ULONG32",
            "DWORD32",
        ),
        (32, False),
    ),
    **dict.fromkeys(
        ("int", "INT", "BOOL", "LONG", "long", "signed", "signed int", "INT32", "LONG32"),
        (32, True),
    ),
    **dict.fromkeys(("USHORT", "WORD", "unsigned short", "UINT16"), (16, False)),
    **dict.fromkeys(("SHORT", "short", "INT16"), (16, True)),
    **dict.fromkeys(("BYTE", "UCHAR", "unsigned char", "BOOLEAN", "UINT8"), (8, False)),
    **dict.fromkeys(("CHAR", "char", "signed char", "INT8"), (8, True)),
    **dict.fromkeys(
        ("ULONGLONG", "DWORD64", "ULONG64", "UINT64", "unsigned long long"), (64, False)
    ),
    **dict.fromkeys(("LONGLONG", "LONG64", "INT64", "long long"), (64, True)),
}


@dataclass
class BitField:
    field: Field
    unit: int  # the 1-based `_bitfield_N` storage member it lives in
    offset: int  # its lowest bit within that unit
    size: int  # the unit's width in bits
    signed: bool


def bitfield_layout(cls: ClassModel) -> dict[str, BitField]:
    """Each bit-field of `cls` by name, placed in its storage unit (`_BITFIELD_TYPES`)."""
    out: dict[str, BitField] = {}
    unit = 0
    open_size: int | None = None
    used = 0
    for f in cls.fields:
        if f.static:
            continue
        if f.bits is None:
            open_size = None
            continue
        c = " ".join(re.sub(r"\b(?:const|volatile)\b", " ", f.c_type).split())
        if c not in _BITFIELD_TYPES:
            raise CppAppError(
                f"{cls.qualified}::{f.name}: bit-field of type `{f.c_type}`, whose storage unit "
                "cpp_app does not know (_BITFIELD_TYPES)"
            )
        size, signed = _BITFIELD_TYPES[c]
        if not 0 < f.bits <= size:
            raise CppAppError(
                f"{cls.qualified}::{f.name}: bit-field width {f.bits} in a {size}-bit type"
            )
        if open_size is not None and open_size != size:
            # MS starts a new unit here; the Itanium ABI may share the open one. The two
            # disagree, so neither is assumed.
            raise CppAppError(
                f"{cls.qualified}::{f.name}: a {size}-bit bit-field right after a "
                f"{open_size}-bit one; hand-port the layout"
            )
        if open_size is None or used + f.bits > size:
            unit += 1
            open_size, used = size, 0
        out[f.name] = BitField(f, unit, used, size, signed)
        used += f.bits
    return out


def _bitfield_accessors(cls: ClassModel, layout: dict[str, BitField], model) -> list[str]:
    """bindgen's accessor pair per bit-field, `X()` and `set_X(v)`, over `_bitfield_N`: C's
    `s.X` / `s.X = v` read and write only those bits, and a signed one sign-extends."""
    lines = [f"impl {cls.name} {{"]
    for name, b in layout.items():
        ty = rust_type(b.field.c_type, model, field=True)
        u, i = f"u{b.size}", f"i{b.size}"
        mask = (1 << b.field.bits) - 1  # type: ignore[operator]
        place = f"0x{mask << b.offset:X}"
        unit = f"self._bitfield_{b.unit}"
        if b.signed:
            up = b.size - b.offset - b.field.bits  # type: ignore[operator]
            get = f"((({unit} as {u}) << {up}) as {i} >> {b.size - b.field.bits}) as {ty}"  # type: ignore[operator]
        else:
            get = f"((({unit} as {u}) >> {b.offset}) & 0x{mask:X}) as {ty}"
        lines += [
            f"    pub fn {name}(&self) -> {ty} {{ {get} }}",
            f"    pub fn set_{name}(&mut self, v: {ty}) {{",
            f"        {unit} = ((({unit} as {u}) & !{place})"
            f" | (((v as {u}) << {b.offset}) & {place})) as _;",
            "    }",
        ]
    lines.append("}")
    lines.append("")
    return lines


@functools.cache
def guid_literal(name: str) -> str | None:
    """A `DEFINE_GUID` constant's value as a Rust `GUID { .. }` literal, read from the SDK
    headers; None when no header defines it, or two disagree. A static initializer cannot read
    an extern GUID static (E0080), so shellfind's `g_pidlBrowseDir = { .., CLSID_FindFolder,
    0 }` copies the value the header gives, as the C compiler's constant folding did."""
    if not re.fullmatch(r"(?:CLSID|IID|DIID|GUID|SID|CGID|FMTID|LIBID|CATID)_\w+", name):
        return None
    from .port import _guid_values  # port imports this module

    hits = subprocess.run(
        ["grep", "-rlw", "--include=*.h", name, str(_SDK_INCLUDE)],
        capture_output=True,
        text=True,
        check=False,
    ).stdout.split()
    values = _guid_values(name, [Path(h) for h in hits])
    if len(values) != 1:
        return None
    d1, d2, d3, d4 = values.pop()
    return f"GUID {{ Data1: {d1}, Data2: {d2}, Data3: {d3}, Data4: [{d4}] }}"


def _init_tree_static(g, model: ModuleModel) -> str | None:
    """A global whose initializer only clang can lay out -- portcls's
    `DEFINE_KSPROPERTY_TOPOLOGYSET(PortFilterWaveRTTopologySet, TopologyPropertyHandler);`,
    a macro that expands to the table -- from cpp_model's InitListExpr tree. The model, given
    the macro, wrote each of the ten tables from memory: two left every PropertyId 0, one
    invented `MinGetPropertyDataSize`. Each element is built as clang's literal is: zeroed,
    then every non-zero member assigned by its path, anonymous unions as bindgen names them."""
    tree = getattr(g, "init_tree", None)
    if not tree:
        return None
    t = re.sub(r"\b(?:const|volatile|struct|class|union)\b", " ", g.c_type)
    t = " ".join(t.split())

    def ty(c: str) -> str:
        return rust_type(c, model)

    wides: list[str] = []

    def wide(lit: str) -> str:
        units = _wide_units(lit[1:-1])
        if units is None:
            raise ValueError(lit)
        name = f"{g.name.upper()}__W{len(wides)}"
        wides.append(
            f"static {name}: [u16; {len(units) + 1}] = [{', '.join(map(str, [*units, 0]))}];"
        )
        return f"{name}.as_ptr()"

    def value(v: str) -> str:
        v = re.sub(r"@@T:(.*?)@@", lambda m: ty(m.group(1)), v)
        v = enum_members_in(v, model)
        if v.startswith("@@W:") and v.endswith("@@"):
            return f"{wide(v[4:-2])} as _"
        # A bare literal under `as _` is typed i32 BEFORE the cast, so a GUID's
        # `Data1 = 3878015840` overflowed (overflowing_literals, deny). i64 holds every
        # C integer constant the fields can take; the cast then narrows exactly as C does.
        lit = re.fullmatch(r"\(?\s*(-?)\s*(0[xX][0-9A-Fa-f]+|\d+)[uUlL]*\s*\)?", v)
        if lit is not None:
            n = int(lit.group(2), 0)
            sfx = "i64" if n <= 2**63 - (0 if lit.group(1) else 1) else "u64"
            return f"({lit.group(1)}{lit.group(2)}{sfx}) as _"
        return (
            v
            if v.startswith(("Some(", "core::ptr::addr_of!", "true", "false"))
            or (" as *const () as _" in v)
            or (v.startswith("unsafe {") and v.endswith(" as _"))
            else f"({v}) as _"
        )

    def render(node: dict, rty: str) -> str | None:
        if node["kind"] == "record":
            body = "".join(f" __lit{p} = {value(v)};" for p, v in node["sets"])
            # The assignments in one `unsafe`: a path through a union (KSDATARANGE's
            # `__bindgen_anon_1`) and `addr_of!(STATIC_MUT[i])` both need it, and a const
            # initializer allows it.
            body = f" unsafe {{{body} }}" if body else ""
            return f"{{ let mut __lit: {rty} = unsafe {{ core::mem::zeroed() }};{body} __lit }}"
        if node["kind"] == "value":
            return value(node["text"])
        return None

    arr = re.fullmatch(r"(.+?)\s*\[(\d*)\]", t)
    if tree["kind"] == "array":
        if arr is None:
            return None
        ety = ty(arr.group(1))
        try:
            items = [render(x, ety) for x in tree["items"]]
        except ValueError:
            return None
        if any(x is None for x in items):
            return None
        n = int(arr.group(2) or tree["len"])
        items += ["unsafe { core::mem::zeroed() }"] * (n - len(items))
        body = "".join(f"    {x},\n" for x in items)
        pre = "".join(f"{w}\n" for w in wides)
        return f"{pre}pub static mut {g.name}: [{ety}; {n}] = [\n{body}];"
    if arr is not None:
        return None
    try:
        one = render(tree, ty(t))
    except ValueError:
        return None
    pre = "".join(f"{w}\n" for w in wides)
    return None if one is None else f"{pre}pub static mut {g.name}: {ty(t)} = {one};"


def _types_in(v: str | None, model: ModuleModel) -> str | None:
    """`@@T:<C type>@@` placeholders as the Rust type each names."""
    return None if v is None else re.sub(r"@@T:(.*?)@@", lambda m: rust_type(m.group(1), model), v)


def _data_static_value(
    v: str, arrays: dict[str, int], c_type: str = "*", scalars: dict[str, str] | None = None
) -> str | None:
    """Three initializer values a static's own initializer can only spell one way.
    portcls's miniport_dmus descriptor tables: a static may take a `static mut`'s ADDRESS
    but never read it, so `SIZEOF_ARRAY(MiniportPins)` is the array's length and
    `MiniportPins` (decaying to a pointer) its `addr_of!`; and a C `0`/NULL in a
    function-pointer slot is `None`, which `0 as Option<fn>` is not -- zeroed is right for
    an integer, a pointer and an Option<fn> alike."""
    bare = v.strip()
    while bare.startswith("(") and bare.endswith(")") and bare.count("(") == 1:
        bare = bare[1:-1].strip()
    # Only where the field could be a function pointer: one the island alone lays out
    # (its type unknown here, "*") or one declared as such. An integer keeps `(0) as _`.
    if bare in ("0", "NULL", "nullptr", "0L", "0UL") and (c_type == "*" or "(" in c_type):
        return "unsafe { core::mem::zeroed() }"
    m = re.fullmatch(r"SIZEOF_ARRAY\s*\(\s*(\w+)\s*\)", bare) or re.fullmatch(
        # ks.h's DEFINE_KSPROPERTY_SET: `sizeof(PortFilterWaveRTTopologySet) /
        # sizeof(KSPROPERTY_ITEM)` -- rendered as `size_of::<PortFilterWaveRTTopologySet>()`,
        # a static measured as if it were a type.
        r"sizeof\s*\(\s*(\w+)\s*\)\s*/\s*sizeof\s*\(\s*(?:\1\s*\[\s*0\s*\]|[\w\s\*]+)\)",
        bare,
    )
    if m and m.group(1) in arrays:
        return f"{arrays[m.group(1)]} as _"
    # The same measure of a NON-array static (pin_wavecyclic's single
    # `KSEVENT_ITEM PinWaveCyclicStreamingEventSet`): its declared type's size, which needs no
    # read of the `static mut` -- `size_of_val(&X)` takes a reference to it (E0133).
    sz = re.fullmatch(
        r"sizeof\s*\(\s*(\w+)\s*\)\s*/\s*sizeof\s*\(\s*([\w\s\*]+)\)", bare
    ) or re.fullmatch(r"sizeof\s*\(\s*(\w+)\s*\)()", bare)
    if sz and scalars and sz.group(1) in scalars:
        whole = f"core::mem::size_of::<@@T:{scalars[sz.group(1)]}@@>()"
        part = sz.group(2).strip()
        return f"({whole} / core::mem::size_of::<@@T:{part}@@>()) as _" if part else f"{whole} as _"
    if bare in arrays:
        return f"core::ptr::addr_of!({bare}) as _"
    # A C pointer cast of an address (ks.h's DEFINE_KSPROPERTY_SET:
    # `(const KSPROPERTY_ITEM*)&PinWaveCyclicConnectionSet`): `as _` is the cast.
    cast = re.fullmatch(r"\(\s*(?:const\s+)?[A-Za-z_][\w\s]*\*+\s*\)\s*(&?)\s*(\w+)", bare)
    if cast and (cast.group(1) or cast.group(2) in arrays):
        return f"core::ptr::addr_of!({cast.group(2)}) as _"
    return None


_SDK_INCLUDE = Path(__file__).resolve().parents[3] / "sdk" / "include"


@functools.cache
def _static_guid(name: str) -> str | None:
    """ks.h's `{STATICGUIDOF(KSCATEGORY_AUDIO)}` -- `STATIC_##guid`, whose body is the GUID's
    eleven numbers -- as a GUID literal. The model wrote it as `GUID { Data1:
    STATICGUIDOF(..) }` (portcls's miniport_dmus); an extern `__uuid__` static cannot be
    read in a static's initializer, so the literal is the only exact form."""
    pat = re.compile(rf"#\s*define\s+STATIC_{re.escape(name)}(?!\w)\s*\\?\s*\n?([^\n]*)")
    for d in ("psdk", "dxsdk", "ddk"):
        for h in sorted((_SDK_INCLUDE / d).glob("*.h")):
            m = pat.search(h.read_text(errors="replace"))
            if m is None:
                continue
            nums = re.findall(r"0[xX][0-9A-Fa-f]+|\d+", m.group(1))
            if len(nums) != 11:
                return None
            n = [re.sub(r"[lLuU]+$", "", x) for x in nums]
            return (
                f"GUID {{ Data1: {n[0]}, Data2: {n[1]}, Data3: {n[2]}, "
                f"Data4: [{', '.join(n[3:])}] }}"
            )
    return None


def _split(text: str) -> list[str]:
    out, depth, cur = [], 0, []
    for ch in text:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur))
            cur = []
            continue
        cur.append(ch)
    out.append("".join(cur))
    return out


def _namespaces(model: ModuleModel) -> list[str]:
    ns = set()
    for q in model.classes:
        parts = q.split("::")
        for i in range(1, len(parts)):
            ns.add("::".join(parts[:i]))
    return sorted(ns, key=len, reverse=True)


# ---------------------------------------------------------------------------------------
# hierarchy
# ---------------------------------------------------------------------------------------


@dataclass
class ComSlot:
    name: str
    params: list[tuple[str, str]]  # after `This`
    ret: str  # "" for unit
    optional: bool = True  # bindgen wraps each slot in Option<>; a hand-written table may not


_VTBL_RE = re.compile(r"pub struct (\w+)Vtbl \{(.*?)\n\}", re.S)
_VTBL_FIELD_RE = re.compile(
    r"pub (\w+):\s*((?:::core::option::)?Option<)?\s*unsafe extern \"system\" fn\s*"
    r"\((.*?)\)\s*(?:->\s*([^,>]+(?:<[^>]*>)?))?\s*>?,",
    re.S,
)


def parse_com_vtbls(island: str) -> dict[str, list[ComSlot]]:
    """`IFooVtbl` structs from the island (WIDL's flattened vtable: IUnknown first)."""
    out: dict[str, list[ComSlot]] = {}
    for m in _VTBL_RE.finditer(island):
        slots = []
        for f in _VTBL_FIELD_RE.finditer(m.group(2)):
            params = [p.strip() for p in _split(f.group(3)) if p.strip()]
            pairs = [tuple(x.strip() for x in p.split(":", 1)) for p in params[1:]]
            slots.append(
                ComSlot(
                    f.group(1),
                    [(a, b) for a, b in pairs],
                    (f.group(4) or "").strip(),
                    optional=bool(f.group(2)),
                )
            )
        if slots:
            out[m.group(1)] = slots
    return out


def _module_interface_slots(
    cls: ClassModel, com: dict[str, list[ComSlot]], model: ModuleModel
) -> list[ComSlot] | None:
    """A module-declared COM interface's flattened slots, or None when `cls` is not one: an
    `I`-named class with no fields, every method pure virtual, deriving only from interfaces
    the island lays out."""
    if cls.external or not re.fullmatch(r"I[A-Z]\w*", cls.name) or len(cls.bases) != 1:
        return None
    base = short(cls.bases[0].name)
    if base not in com or any(not f.static for f in cls.fields) or not cls.methods:
        return None
    # A method with a BODY named like a slot of the base implements it (an override need not
    # say `virtual`): browseui's `template<class T> class IProfferServiceImpl :
    # IProfferService` defines ProfferService/RevokeService, and taken for an interface it
    # left CShellBrowser's IProfferService slots with no implementation.
    if any(
        m.body is not None and not m.static and m.name in {sl.name for sl in com[base]}
        for m in cls.methods
    ):
        return None
    # A virtual declared without PURE and defined nowhere is abstract all the same: portcls's
    # interfaces.hpp writes `STDMETHOD_(NTSTATUS, Work)(THIS);` in IKsWorkSink and
    # TerminatePacket in IIrpStream's macro without it, and C++ accepts that because no
    # such object is ever made. Refused, each became a CLASS calling a `__body` nobody has.
    if not all(
        (m.pure or (m.virtual and m.body is None)) and m.kind == "method" and not m.static
        for m in cls.methods
        if m.virtual or m.pure  # a non-virtual inline helper (IDmaChannel's) is no slot
    ):
        return None
    own = [
        ComSlot(
            m.name,
            [
                (
                    (p.name + "_" if p.name in _PARAM_HAZARDS else p.name) or f"arg{i}",
                    rust_type(p.c_type, model),
                )
                for i, p in enumerate(m.params)
            ],
            "" if m.return_type.strip() == "void" else rust_type(m.return_type, model),
        )
        for m in cls.methods
        if m.virtual or m.pure
    ]
    # A re-declared base method OVERRIDES its slot, it adds none: portcls's interfaces.hpp
    # opens every interface with kcom.h's DEFINE_ABSTRACT_UNKNOWN() (QueryInterface, AddRef,
    # Release again), and each Vtbl got the three twice -- 735 duplicate fields, and every
    # thunk after the third pointing one slot off from the C++ layout.
    inherited = {(s.name, len(s.params)) for s in com[base]}
    return [*com[base], *(s for s in own if (s.name, len(s.params)) not in inherited)]


_ALIAS_DEFINE = re.compile(
    r"(?m)^[ \t]*#[ \t]*define[ \t]+(\w+)\(([^)]*)\)[ \t]*\\?\s*"
    r"(\w+)\(((?:[^()\n]|\([^()\n]*\))*)\)[ \t]*$"
)


@functools.cache
def _sdk_defines(name: str) -> bool:
    """Whether any SDK header `#define`s `name` or lists it as an enumerator."""
    pat = re.compile(
        rf"(?m)^\s*#\s*define\s+{re.escape(name)}\b|^\s*{re.escape(name)}\s*(?:=[^=]|,|$)"
    )
    return any(
        pat.search(h.read_text(errors="replace"))
        for h in sorted(_SDK_INCLUDE.rglob("*.h"))
        if name.encode() in h.read_bytes()
    )


def _alias_methods(name: str, slots: list[ComSlot], header: Path | None) -> list[str]:
    """portcls.h's `#define FindTranslatedPort(n) FindTranslatedEntry(CmResourceTypePort,
    (n))`: a METHOD alias only the preprocessor knows, spelled as a method call on an
    interface. cpp_lower expands it where clang saw it, but a call inside a compiled-out
    DPRINT never reached clang, and the prelude's DPRINT! type-checks its arguments, so the
    alias is also a method here: a wrapper over its slot, each parameter typed by the slot
    position it lands in."""
    if header is None or not header.is_file():
        return []
    by_name = {sl.name: sl for sl in slots}
    out = []
    for m in _ALIAS_DEFINE.finditer(header.read_text(errors="replace")):
        alias, target = m.group(1), m.group(3)
        sl = by_name.get(target)
        if sl is None or alias in by_name:
            continue
        params = [p.strip() for p in m.group(2).split(",") if p.strip()]
        args = [a.strip() for a in m.group(4).split(",")] if m.group(4).strip() else []
        if len(args) != len(sl.params):
            continue
        typed: dict[str, str] = {}
        call = []
        for (_, ty), a in zip(sl.params, args, strict=True):
            bare = a.strip("() ")
            if bare in params:
                typed[bare] = ty
                call.append(bare)
            elif re.fullmatch(r"\d+", bare) or (
                # portcls.h aliases `CmResourceTypeAssignedResource`, which NO header defines:
                # the C macro was dead until called, so the wrapper must be too.
                re.fullmatch(r"[A-Za-z_]\w*", bare) and _sdk_defines(bare)
            ):
                call.append(f"({bare}) as _")
            else:
                break
        else:
            if set(typed) != set(params):
                continue
            own = ", ".join(f"{p}: {typed[p]}" for p in params)
            ret = f" -> {sl.ret}" if sl.ret else ""
            out.append(
                f"    /// `#define {alias}(..) {target}(..)` ({header.name}).\n"
                f"    pub unsafe fn {alias}(&mut self{', ' if own else ''}{own}){ret} {{\n"
                f"        self.{target}({', '.join(call)})\n    }}"
            )
    return out


def _render_module_interface(name: str, slots: list[ComSlot], header: Path | None = None) -> str:
    """`IFoo { lpVtbl }`, `IFooVtbl` and the call wrappers, in the island's own shape."""
    fields, calls = [], []
    for sl in slots:
        sig = ", ".join([f"This: *mut {name}", *(f"{a}: {t}" for a, t in sl.params)])
        ret = f" -> {sl.ret}" if sl.ret else ""
        fields.append(f'    pub {sl.name}: Option<unsafe extern "system" fn({sig}){ret}>,')
        own = ", ".join(f"{a}: {t}" for a, t in sl.params)
        args = ", ".join(["self", *(a for a, _ in sl.params)])
        # never a parameter's name (com_vtables: IBrowserService2::AllowViewResize(f))
        slot = "__slot" if any(a == "f" for a, _ in sl.params) else "f"
        calls.append(
            f"    pub unsafe fn {sl.name}(&mut self{', ' if own else ''}{own}){ret} {{\n"
            f"        match (*self.lpVtbl).{sl.name} {{\n"
            f"            Some({slot}) => {slot}({args}),\n"
            f'            None => panic!("{name}::{sl.name}: null vtable slot"),\n'
            "        }\n    }"
        )
    calls += _alias_methods(name, slots, header)
    return "\n".join(
        [
            f"/// `{name}`: an interface the module declares in C++, laid out as WIDL would.",
            "#[repr(C)]",
            "#[derive(Copy, Clone)]",
            f"pub struct {name}Vtbl {{",
            *fields,
            "}",
            "#[repr(C)]",
            # Debug too: the island's `#[derive(Debug)]` records embed a header interface
            # (portcls's types_* hold an IDmaChannel, IPort, IMiniportWaveRTStream by value)
            # and now find this definition in place of the island's.
            "#[derive(Copy, Clone, Debug)]",
            f"pub struct {name} {{",
            f"    pub lpVtbl: *mut {name}Vtbl,",
            "}",
            f"impl {name} {{",
            *calls,
            "}",
            "",
        ]
    )


@dataclass
class Slot:
    owner: str  # the class whose vtable struct declares this slot (short name)
    method: Method


class Hierarchy:
    def __init__(self, model: ModuleModel, com: dict[str, list[ComSlot]] | None = None) -> None:
        self.model = model
        self.by_short: dict[str, ClassModel] = {short(q): c for q, c in model.classes.items()}
        # COM interfaces the island lays out (`IFooVtbl`), by interface name.
        self.com = com or {}
        # Every type name the island defines (render_classes sets it): _nested_names.
        self.island_names: frozenset[str] = frozenset()
        # Statics the crate's `port data` modules define `#[no_mangle]` (portcls's guid.cpp).
        self.data_names: frozenset[str] = frozenset()
        # island struct -> its field names in order, for a brace-list static initializer.
        self.island_fields: dict[str, list[str]] = {}
        # ...and those whose fields include a bindgen anonymous union/struct (see
        # island_anon_holders): positional zipping cannot initialize those.
        self.island_anon: frozenset[str] = frozenset()
        # Type names the island/substrate defines as raw pointers (`LPCWSTR`): a static table
        # with such a field is not Sync, though its C type spells no `*`.
        self.island_ptr_types: frozenset[str] = frozenset()
        self.island_enum_consts: dict[str, str] = {}  # island_enum_constants
        self.dep_classes: frozenset[str] = frozenset()
        self.hand_methods: dict[str, set[str]] = {}
        # Interfaces the module declares in C++ itself (zipfldr's `struct IZip : IUnknown`
        # with one pure `getZip`): no IDL, so the island never lays them out. They are
        # interfaces, not classes -- laid out here as WIDL would, and dispatched like the
        # island's (an implementing class gets a filled IZipVtbl, callers the impl wrappers).
        self.module_ifaces: dict[str, ClassModel] = {}
        # To a fixpoint: an interface is one only once its base is (portcls's IPortTopology
        # : IPort came first in declaration order, was refused, and became a "class").
        changed = bool(self.com)
        while changed:
            changed = False
            for name, cls in list(self.by_short.items()):
                slots = _module_interface_slots(cls, self.com, model)
                if slots is not None:
                    self.com[name] = slots
                    self.module_ifaces[name] = cls
                    del self.by_short[name]
                    changed = True

    def com_bases(self, cls: ClassModel) -> list[tuple[int, str]]:
        out = []
        for i, b in enumerate(cls.bases):
            name = short(b.name)
            if name in self.by_short:
                continue
            if name in self.com:
                out.append((i, name))
            elif self.com and b.template is None and re.fullmatch(r"I[A-Z]\w*", name):
                # An interface base the island does not lay out was skipped here: its field
                # was embedded, its vptr never set, so the first call through it jumped to
                # address 0 (mmcshext's IPersistFile, absent from the island).
                raise CppAppError(
                    f"{cls.qualified}: base {name} looks like a COM interface, but the island "
                    f"lays out no {name}Vtbl\nfix: re-run `port derive` (profile_derive "
                    "allowlists class-head interfaces) and `port island`"
                )
        return out

    def implements_com(self, cls: ClassModel, m: Method) -> bool:
        """`m` is the class's implementation of a COM interface method: dispatched through
        that interface's vtable (the island's IFooVtbl), never a slot of a vtable of ours."""
        for _, iface in self.com_bases(cls):
            if any(
                slot.name == m.name and not _names_module_type(m, slot, self)
                for slot in self.com[iface]
            ):
                return True
        return any(self.implements_com(b, m) for _, b in self.module_bases(cls))

    def module_bases(self, cls: ClassModel) -> list[tuple[int, ClassModel]]:
        return [
            (i, self.by_short[short(b.name)])
            for i, b in enumerate(cls.bases)
            if short(b.name) in self.by_short
        ]

    def has_own_vtbl(self, cls: ClassModel) -> bool:
        """A class owns `__vtbl` when it declares virtuals and its primary base does not
        already carry a vtable pointer it can share."""
        if not cls.polymorphic:
            return False
        if (
            self.com_bases(cls)
            and not self.new_slots(cls)
            and not (
                any(m.kind == "dtor" and m.virtual for m in cls.methods)
                and _module_subclasses(self, cls)
            )
        ):
            # Every virtual is an interface method: the interface's lpVtbl IS the vptr. A
            # virtual DESTRUCTOR is not an interface slot, though. With no module subclass it
            # is the class's own and deletes statically (cabview's CEnumIDList). With one --
            # shlwapi's CBasePropertyBag, COM bases only, `delete this` in Release, derived
            # CMemPropertyBag/CRegPropertyBag -- it needs a table of its own for the derived
            # destructors to dispatch through.
            return False
        if (
            cls.bases
            and short(cls.bases[0].name) in self.by_short
            # A COM interface base's vptr is its lpVtbl -- slots only, no room for the
            # destructor -- so a class with a virtual destructor over one (portcls's
            # CUnknownImpl<IPortTopology, ..>, once the interfaces it CALLS are recorded) keeps
            # a table of its own, as it did while the interface was the island's alone.
            and short(cls.bases[0].name) not in self.module_ifaces
        ):
            return not self.by_short[short(cls.bases[0].name)].polymorphic
        if cls.bases:
            tb = cpp_templates.template_base(cls.bases[0].name, lambda a: a)
            if tb is not None and tb.polymorphic:
                # The vptr lives inside the template base (CUIFObjectArray : CicArray<T>), so
                # a second one here would shift the whole layout by a pointer. Sharing it
                # with the base's table is only right while the class adds nothing that table
                # would have to describe: no slots of its own and no fields to destroy.
                # (Dropped by the per-instantiation rework and restored: cicero's
                # regeneration gave CUIFObjectArray its own `__vtbl`.)
                if self.new_slots(cls) or any(not f.static for f in cls.fields):
                    raise CppAppError(
                        f"{cls.name} extends polymorphic template {cls.bases[0].name} with "
                        "virtuals or fields; its vtable would need the template's slots"
                    )
                return False
        return not cls.bases or short(cls.bases[0].name) not in self.by_short

    def vtbl_root(self, cls: ClassModel) -> ClassModel:
        """The class whose `__vtbl` field this class's primary vtable pointer is."""
        while not self.has_own_vtbl(cls):
            cls = self.by_short[short(cls.bases[0].name)]
        return cls

    def is_virtual(self, cls: ClassModel, m: Method) -> bool:
        if self.implements_com(cls, m):
            return False
        if m.virtual:
            return True
        return any(self._virtual_above(b, m) for _, b in self.module_bases(cls))

    def _virtual_above(self, b: ClassModel, m: Method) -> bool:
        """`m` overrides a virtual of `b` or of ANY class above it. A base that does not
        redeclare the method passes the question up: RubberTool : SmoothDrawTool : ToolBase
        with OnSpecialTweak declared only in ToolBase made the unit ask for a plain
        `RubberTool__OnSpecialTweak` while the vtable thunk called `OnSpecialTweak__body`."""
        bm = next(
            (x for x in b.methods if x.name == m.name and x.signature_key == m.signature_key),
            None,
        )
        if bm is not None:
            return self.is_virtual(b, bm)
        return any(self._virtual_above(bb, m) for _, bb in self.module_bases(b))

    def slots(self, root: ClassModel) -> list[Method]:
        """The vtable of a root class: its virtual methods in declaration order, the
        destructor first if virtual (as `__delete`)."""
        return [m for m in root.methods if m.virtual and m.kind != "dtor"]

    def final_overrider(self, cls: ClassModel, m: Method) -> tuple[ClassModel, Method] | None:
        for x in cls.methods:
            if x.name == m.name and x.signature_key == m.signature_key and not x.pure:
                return cls, x
        for _, b in self.module_bases(cls):
            r = self.final_overrider(b, m)
            if r is not None:
                return r
        return None

    def subobjects(self, cls: ClassModel, path: str = "") -> list[tuple[str, ClassModel]]:
        """Every polymorphic base subobject that owns a vtable pointer, by field path."""
        out = []
        if self.has_own_vtbl(cls):
            out.append((path, cls))
        for i, b in self.module_bases(cls):
            out.extend(self.subobjects(b, f"{path}__base{i}."))
        return out

    def primary(self, cls: ClassModel) -> ClassModel | None:
        if cls.bases and short(cls.bases[0].name) in self.by_short:
            return self.by_short[short(cls.bases[0].name)]
        return None

    def overrides_base(self, cls: ClassModel, m: Method) -> bool:
        return any(
            any(
                bm.name == m.name and bm.signature_key == m.signature_key and self.is_virtual(b, bm)
                for bm in b.methods
            )
            or self.overrides_base(b, m)
            for _, b in self.module_bases(cls)
        )

    def new_slots(self, cls: ClassModel) -> list[Method]:
        """Virtual methods this class INTRODUCES (overriding nothing in a base), in order."""
        return [
            m
            for m in cls.methods
            if m.virtual
            and m.kind not in ("ctor", "dtor")
            and not m.static
            and not self.overrides_base(cls, m)
            and not self.implements_com(cls, m)
        ]

    def owns_vt_type(self, cls: ClassModel) -> bool:
        """A class with its own vtable STRUCT: a root, or one that extends its primary
        base's table with slots of its own (mspaint's SmoothDrawTool adds OnDraw over
        ToolBase) -- the layout C++ compilers use: the derived table begins with the base's."""
        return cls.polymorphic and (self.has_own_vtbl(cls) or bool(self.new_slots(cls)))

    def vt_type(self, cls: ClassModel) -> ClassModel:
        while not self.owns_vt_type(cls):
            nxt = self.primary(cls)
            if nxt is None:
                raise CppAppError(f"{cls.qualified}: polymorphic with no vtable on its chain")
            cls = nxt
        return cls

    def chain(self, top: ClassModel) -> list[ClassModel]:
        """`top`, its primary base, that one's primary base... down to the vtable root."""
        out = [top]
        while not self.has_own_vtbl(out[-1]):
            nxt = self.primary(out[-1])
            if nxt is None:
                break
            out.append(nxt)
        return out

    def has_chain(self, cls: ClassModel) -> bool:
        """A vtable of OURS on this class's primary chain (a class whose only virtuals are
        COM interface methods has none: the interface's lpVtbl is its vptr)."""
        if self.has_own_vtbl(cls):
            return True
        p = self.primary(cls)
        return p is not None and p.polymorphic and self.has_chain(p)

    def tops(
        self, cls: ClassModel, path: str = "", own: bool = True
    ) -> list[tuple[str, ClassModel]]:
        """Every vtable-bearing subobject, as (path, the class whose primary chain it is):
        the object itself, then each NON-primary polymorphic base, recursively (a primary
        base shares its derived class's table)."""
        out = [(path, cls)] if own and self.has_chain(cls) else []
        for i, b in self.module_bases(cls):
            out.extend(self.tops(b, f"{path}__base{i}.", own=i != 0))
        return out

    def root_path(self, path: str, top: ClassModel) -> str:
        """The field path from the complete object to `top`'s `__vtbl` owner."""
        return path + "__base0." * (len(self.chain(top)) - 1)

    def virtual_dtor(self, cls: ClassModel) -> bool:
        if any(m.kind == "dtor" and m.virtual for m in cls.methods):
            return True
        return any(self.virtual_dtor(b) for _, b in self.module_bases(cls))


# ---------------------------------------------------------------------------------------
# rendering
# ---------------------------------------------------------------------------------------


#: Constant names in scope of cpp_classes.rs (the island's and its substrate's `pub const`s),
#: set while render_classes runs: a parameter spelled like one is a PATTERN matching that
#: constant, not a binding. browseui's `IRegTreeOptions::ShowHelp(HTREEITEM, DWORD Unknown)`
#: met ntdll-sys's `pub const Unknown: _MEDIA_TYPE` (E0005, refutable pattern). Only the
#: rendered classes see it: prompts and synthetic units keep the C++ spelling.
_PARAM_HAZARDS: frozenset[str] = frozenset()


def _params(m: Method, model: ModuleModel) -> list[tuple[str, str]]:
    # `_ident`: certmgr's `CStoreList(StoreType type)` reached its __make/__new wrappers bare.
    return [
        (
            (p.name + "_" if p.name in _PARAM_HAZARDS else _ident(p.name)) if p.name else f"a{i}",
            rust_type(p.c_type, model),
        )
        for i, p in enumerate(m.params)
    ]


def _ret(m: Method, model: ModuleModel) -> str:
    return "" if m.return_type in ("void", "") else f" -> {rust_type(m.return_type, model)}"


def drop_generated_statics(text: str, generated: set[str]) -> str:
    """Remove a translated unit's own definition of a static that cpp_classes.rs renders
    (aggregate_static): two definitions are E0428, and the model's copy is the one that
    guessed the field names. The item's attribute lines go with it: rshell's
    `#[no_mangle]` above CLSID_QuickLaunchBand stayed behind and bound itself to whatever
    item came next."""
    out, i = [], 0
    item = re.compile(r"^(?:[ \t]*#\[[^\]\n]*\][ \t]*\n)*pub static (?:mut )?(\w+)\s*:", re.M)
    for m in item.finditer(text):
        if m.group(1) not in generated or m.start() < i:
            continue
        depth, j = 0, m.end()
        while j < len(text):
            c = text[j]
            depth += (c in "([{") - (c in ")]}")
            if c == ";" and depth == 0:
                break
            j += 1
        out.append(text[i : m.start()])
        i = j + 1
        if text[i : i + 1] == "\n":
            i += 1
    return "".join(out) + text[i:]


def render_classes(*args, **kwargs) -> str:
    """See `_render_classes`; this sets `_PARAM_HAZARDS` around it."""
    global _PARAM_HAZARDS
    island = kwargs.get("island", args[2] if len(args) > 2 else "")
    substrate = kwargs.get("substrate", args[5] if len(args) > 5 else "")
    _PARAM_HAZARDS = frozenset(
        re.findall(r"^pub const ([A-Z]\w*)\s*:", island + "\n" + substrate, re.M)
    )
    try:
        return _render_classes(*args, **kwargs)
    finally:
        _PARAM_HAZARDS = frozenset()


def _render_classes(
    model: ModuleModel,
    island_structs: frozenset[str] = frozenset(),
    island: str = "",
    hand_methods: dict[str, set[str]] | None = None,
    hand_names: frozenset[str] = frozenset(),
    substrate: str = "",
    kernel: bool = False,
    data_names: frozenset[str] = frozenset(),
    exported_creators: tuple[str, ...] = (),
    spec_exports: list[cpp_exports.SpecExport] | None = None,
) -> str:
    """`island_structs`: names the crate's bindgen island already lays out. A plain struct
    (no methods, no bases, no vtable) the island has is the island's -- its C layout is the
    authority, and a second definition makes every use of the name ambiguous (E0659).
    `island`: its text, for the COM interfaces a class implements (their IFooVtbl).
    `hand_methods` / `hand_names`: what the crate's hand-written modules already define --
    methods per class, and the names its prelude re-exports from them. The hand version wins:
    mmc_new's MDI frame needs ATL's `m_pfnSuperWindowProc` honoured (DefFrameProc /
    DefMDIChildProc), which the generic glue's DefWindowProc does not do, and its
    `CWndProcThunk` is a `{ proc, this }` pair, not the island's instruction bytes. Rendering
    both is E0592/E0252, and dropping the hand one silently loses the MDI behaviour."""
    h = Hierarchy(model, parse_com_vtbls(island))
    _close_implicit_copies(model, h)
    h.island_names = island_type_names(island)
    h.data_names = data_names
    # `substrate`: the -sys bindgen the island globs (ntdll-sys: RECT is `tagRECT` there),
    # read only for struct field names.
    h.island_fields = island_struct_fields(island + "\n" + substrate)
    h.island_anon = island_anon_holders(island + "\n" + substrate)
    h.island_ptr_types = island_pointer_types(island + "\n" + substrate)
    h.island_enum_consts = island_enum_constants(island + "\n" + substrate)
    h.hand_methods = hand_methods or {}
    # Classes a path dependency owns (`pub use cicero_rust::cicero::cpp_classes::X;`, from
    # port's _dep_classes). Whether one drops is not knowable from here.
    h.dep_classes = frozenset(
        re.findall(r"^pub use \w+(?:::\w+)*::cpp_classes::(\w+);", island, re.M)
    )
    out: list[str] = [
        "//! The module's C++ classes: layout, vtables, dispatch, construction, destruction.",
        "//! GENERATED by rustconv.cpp_app from the clang class model (cpp_model) -- do not edit;",
        "//! regenerate. Method BODIES are translated and assembled into the `impl` blocks of the",
        "//! per-TU modules; nothing here re-states a signature the model wrote.",
        "#![allow(non_camel_case_types, non_snake_case, dead_code, unused_unsafe)]",
        "use crate::prelude::*;",
        "",
        _KM_HELPERS if kernel else _HELPERS,
        _allocator_helpers(model, kernel=kernel),
        # The module's .spec exports of its C++ members: none of them has a symbol until
        # a shim gives it one (framedyn exports 80 CHString/Provider members).
        cpp_exports.render(
            model,
            spec_exports or [],
            params_of=lambda m: _params(m, model),
            rust_type=lambda c: rust_type(c, model),
            is_virtual=h.is_virtual,
        ),
    ]
    # A plain enum's member is bare in C++ and here. A SCOPED one never is: C++ names it only
    # through its enum, and a glob-exported bare constant shadows every binding of that name
    # in the crate -- usbhub3's `enum class HubIdKind { Device, .. }` made each parameter
    # `Device: WDFDEVICE` a constant pattern, and `HubErrataGate { None }` turned every
    # `None` into a u8. A translation that dropped the qualifier is E0425, which crate-repair's
    # scoped_enum_member resolves where rustc proves no binding shadows it.
    bare_unsafe = {
        id(e): {n for n, _ in e.members if e.scoped or n in RUST_PRELUDE_NAMES} for e in model.enums
    }
    for e in model.enums:
        if e.name and re.search(rf"^\s*pub type {re.escape(e.name)}\b", island, re.M):
            # The island has it (mspaint's HITTEST, as c_uint): an i32 copy here made every
            # prelude alias of its members a type error, 255 of them.
            continue
        ty = rust_type(e.underlying, model)
        if e.name:
            out.append(f"pub type {e.name} = {ty};")
        for name, val in e.members:
            if e.name:
                # `Enum_Member`, the name enum_member spells `Enum::Member` with (bindgen's).
                out.append(f"pub const {e.name}_{name}: {e.name} = {val};")
            if name in bare_unsafe.get(id(e), ()):
                continue
            if not e.name and re.search(rf"^\s*pub const {re.escape(name)}\b", island, re.M):
                continue
            # The value is clang's, from the module's OWN header -- authoritative for this
            # module. A same-named constant in the -sys substrate is a different enum
            # (devmgr's restypes.h INTERFACE_TYPE has Vmcs, so MaximumInterfaceType = 17 where
            # the SDK's says 16), which verify_constants_enums would report as a mismatch.
            note = (
                " // nolint: const-contradiction (module-private enum from "
                f"{Path(e.file).name}; the substrate's {name} is a different enum)"
                if re.search(rf"^pub const {re.escape(name)}\b", substrate, re.M)
                # An enum a SOURCE file declares is private to that TU in C: another
                # module's same-named constant (netsh's STATE_GROUP = 2 beside regtreeoptions
                # .cpp's 8) is a different one.
                else f" // nolint: const-contradiction (private to {Path(e.file).name})"
                if Path(e.file).suffix.lower() in (".c", ".cpp", ".cc", ".cxx")
                # The rule reads CONSTANT_CASE names only; a CamelCase member needs no note.
                and re.fullmatch(r"[A-Z_][A-Z0-9_]*", name)
                else ""
            )
            out.append(f"pub const {name}: {e.name or ty} = {val};{note}")
        out.append("")
    for name in h.module_ifaces:
        # Not h.by_short: a module interface is taken OUT of it (it is no class).
        icls = next((c for q, c in model.classes.items() if short(q) == name), None)
        header = _SDK_INCLUDE.parents[1] / icls.file if icls is not None and icls.file else None
        out.append(_render_module_interface(name, h.com[name], header))
    for cls in model.classes.values():
        if short(cls.qualified) in h.module_ifaces:
            continue
        out.append(_render_class(cls, h, model, cls.name in island_structs and _plain(cls)))
    out += _simple_map_equal_impls("\n".join(out), frozenset(h.by_short))
    if any(c.method("GetWndClassInfo") for c in model.classes.values() if not c.external):
        out.append(_START_WINDOW_PROC)
    if any(needs_atl_window_state(c) for c in model.classes.values() if not c.external):
        out.append(_ATL_WINDOW_STATE)
    out.append(_render_globals(model, h))
    out.append(_render_global_init(model, h))
    out.append(_render_island_glue(model, island, hand_names))
    out.extend(export_creators(model, list(exported_creators)))
    if model.extern_classes:
        # The crates implementing them are linked into this DLL with their own atl_rust
        # copies (feature `guest-module-lock`): they count their objects on this one's lock,
        # so DllCanUnloadNow sees all of them, as C++'s single _pAtlModule did.
        out.append("// The DLL's module lock, which its guest crates' objects hold too.")
        out.append("atl_rust::export_module_lock!();")
    rendered = "\n".join(out)
    defined = set(re.findall(r"^pub (?:struct|union|type) (\w+)", rendered + "\n" + island, re.M))
    aliases = [
        f"pub type {name} = {ty};"
        for name, ty in typedef_struct_aliases(model).items()
        if re.search(rf"^pub (?:struct|union) {re.escape(ty.split()[-1])}\b", rendered, re.M)
        and name not in defined
        and name not in hand_names
    ]
    if aliases:
        out.append("// ---- typedef names of the structs above (`typedef struct TAG {..} N, *PN;`)")
        out.extend(aliases)
    helpers = _typedef_helper_aliases(rendered, model, island, hand_names)
    if helpers:
        out.append("// ---- the construction helpers under each struct's typedef name")
        out.extend(helpers)
    return "\n".join(out) + "\n"


def _typedef_helper_aliases(
    rendered: str, model: ModuleModel, island: str, hand_names: frozenset[str]
) -> list[str]:
    """`T__zeroed`, `T__make_N`, `T__new_in_N`, `T__new_N` again under every plain typedef
    name of T -- ours (`typedef struct T {..} N;`) or the island's (`pub type N = T;`, from a
    forward `typedef struct _UCXENDPOINT_INIT UcxEndpointInit;`). A body written against the
    typedef name asks for `UcxEndpointInit__zeroed()`: the type resolves, its helpers did
    not (ucx01000's pipe.cpp, E0425)."""
    names = {n: t for n, t in typedef_struct_aliases(model).items() if not t.startswith("*")}
    for n, t in re.findall(r"(?m)^\s*pub type (\w+) = (\w+);", island):
        names.setdefault(n, t)
    have = set(re.findall(r"(?m)^pub (?:unsafe )?fn (\w+)", rendered))
    out: list[str] = []
    for n, t in sorted(names.items()):
        if n == t:
            continue
        for fn in sorted(f for f in have if f.startswith(f"{t}__")):
            alias = n + fn[len(t) :]
            if alias in have or alias in hand_names:
                continue
            out.append(f"pub use self::{fn} as {alias};")
    return out


_RE_TYPEDEF_STRUCT = re.compile(
    r"^\s*typedef\s+(?:struct|union)\s+(\w+)\s*\{.*\}\s*([^;{}]+);\s*$", re.S
)


def typedef_struct_aliases(model: ModuleModel) -> dict[str, str]:
    """`typedef struct TAG {..} N, *PN;` for a TAG the module model has: `{N: TAG, PN: *mut TAG}`.

    cppapp lays the struct out by its TAG, and the unit head still hands the model the whole
    typedef, so the model translated a SECOND, unrelated layout under the typedef name.
    devmgr's hwpage.cpp got `pub struct HWCLASSDEVINFO` beside cppapp's `_HWCLASSDEVINFO`,
    and `_HARDWARE_PAGE_DATA { ClassDevInfo: [HWCLASSDEVINFO; 1] }` mixed the two (E0277).
    The names become aliases of the tag, and translate drops the model's copies."""
    out: dict[str, str] = {}
    for _file, text in model.typedefs:
        m = _RE_TYPEDEF_STRUCT.match(text)
        if m is None or m.group(1) not in model.classes:
            continue
        tag = m.group(1)
        for decl in m.group(2).split(","):
            d = decl.strip()
            ptr = re.fullmatch(r"\*\s*(\w+)", d)
            if ptr:
                out[ptr.group(1)] = f"*mut {tag}"
            elif re.fullmatch(r"\w+", d) and d != tag:
                out[d] = tag
    return out


def _generic_args(text: str, i: int) -> tuple[list[str], int]:
    """The top-level comma-separated arguments of the `<...>` whose `<` is just before `i`,
    and the index past its `>`."""
    args, depth, start = [], 1, i
    while i < len(text) and depth:
        c = text[i]
        if c in "<([":
            depth += 1
        elif c in ">)]":
            depth -= 1
        if (depth == 1 and c == ",") or depth == 0:
            args.append(text[start:i].strip())
            start = i + 1
        i += 1
    return args, i


def _simple_map_equal_impls(rendered: str, own: frozenset[str]) -> list[str]:
    """ATL's third `CSimpleMap` parameter, `TEqual`, is a class of static `IsEqualKey` /
    `IsEqualValue` that `FindKey` calls; atl_rust spells it as the `CSimpleMapEqual` trait. A
    module class used there (shlwapi's `CPropMapEqual`, whose CompareNoCase makes property
    names case-insensitive) gets the impl here, forwarding to its translated static. Without
    it the field does not compile; with `operator==` instead, `Read("Mode")` after
    `Write("mode")` would miss."""
    out, seen = [], set()
    for m in re.finditer(r"\bCSimpleMap\s*<", rendered):
        args, _ = _generic_args(rendered, m.end())
        if len(args) != 3 or args[2] not in own or (args[0], args[2]) in seen:
            continue
        key, eq = args[0], args[2]
        seen.add((key, eq))
        out.append(
            f"impl atl_rust::CSimpleMapEqual<{key}> for {eq} {{\n"
            f"    fn IsEqualKey(k1: &{key}, k2: &{key}) -> bool {{\n"
            f"        unsafe {{ {eq}::IsEqualKey(k1, k2) }}\n"
            "    }\n"
            "}\n"
        )
    return out


# atl_rust's own spellings of ATL types, re-exported by every C++ crate's prelude.
_ATL_RUST_PROVIDED = frozenset(
    {
        "CStringW",
        "CStringA",
        "CString",
        "CAtlStringW",
        "CAtlString",
        "CSimpleString",
        "CComPtr",
        "CHeapPtr",
        "CComHeapPtr",
        "CSimpleArray",
        "CSimpleMap",
        "CAtlList",
        "POSITION",
        # atl_rust::connpt's (an IConnectionPointImpl's m_vec), not bindgen's ATL_ copy.
        "CComDynamicUnkArray",
        "CLocalAllocator",
        "CCRTAllocator",
        "CPath",
        "CPathW",
        "CRegKey",
        # CStringW's own template machinery: a module's `CStringT<..>` spelling IS CStringW.
        "CStringT",
        "CSimpleStringT",
        "ChTraitsCRT",
        "StrTraitATL",
    }
)


# ATL types bindgen lays out uselessly, rendered for real instead of aliased to `ATL_<name>`.
# CContainedWindow is atl_rust's (subclassing by window property; the island's is the thunk
# struct with no methods), viewed as the module's CWindow for CWindow's own methods.
# _ATL_MSG is `MSG` + `bHandled`; bindgen gave it opaque padding where the MSG base is.
_ATL_ISLAND_REPLACED = {
    "CContainedWindow": """\
/// ATL `CContainedWindow` (`CContainedWindowT<CWindow>`): atl_rust's, which subclasses
/// by window property rather than a thunk. It derefs to this module's CWindow for CWindow's
/// methods (its `m_hWnd` is that layout's only field, at offset 0).
#[repr(C)]
pub struct CContainedWindow(pub atl_rust::win::CContainedWindow);
const _: () = core::assert!(
    core::mem::size_of::<CWindow>() == core::mem::size_of::<HWND>()
        && core::mem::offset_of!(atl_rust::win::CContainedWindow, m_hWnd) == 0
);
impl core::ops::Deref for CContainedWindow {
    type Target = CWindow;
    fn deref(&self) -> &CWindow { unsafe { &*(self as *const Self as *const CWindow) } }
}
impl core::ops::DerefMut for CContainedWindow {
    fn deref_mut(&mut self) -> &mut CWindow { unsafe { &mut *(self as *mut Self as *mut CWindow) } }
}
impl CContainedWindow {
    /// `CContainedWindowT(LPCTSTR lpszClassName, CMessageMap *pObject, DWORD dwMsgMapID = 0)`.
    pub fn new<T: atl_rust::win::MessageMap>(
        class_name: LPCWSTR,
        object: *mut T,
        map_id: DWORD,
    ) -> Self {
        let class_name = class_name as *const u16;
        CContainedWindow(atl_rust::win::CContainedWindow::new(class_name, object, map_id as u32))
    }
    pub unsafe fn SubclassWindow(&mut self, hwnd: HWND) -> BOOL {
        self.0.SubclassWindow(hwnd as _) as BOOL
    }
    pub unsafe fn UnsubclassWindow(&mut self, force: BOOL) -> HWND {
        self.0.UnsubclassWindow(force != 0) as HWND
    }
    pub unsafe fn DefWindowProc(&mut self, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        self.0.DefWindowProc(msg as u32, w as usize, l as isize) as LRESULT
    }
}""",
    "_ATL_MSG": """\
/// atlwin.h `struct _ATL_MSG : public MSG { BOOL bHandled; }`, on the island's MSG.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct _ATL_MSG {
    pub __base0: MSG,
    pub bHandled: BOOL,
}
const _: () = core::assert!(
    core::mem::size_of::<_ATL_MSG>() == core::mem::size_of::<ATL__ATL_MSG>()
);
impl core::ops::Deref for _ATL_MSG {
    type Target = MSG;
    fn deref(&self) -> &MSG { &self.__base0 }
}
impl core::ops::DerefMut for _ATL_MSG {
    fn deref_mut(&mut self) -> &mut MSG { &mut self.__base0 }
}
/// `_ATL_MSG(HWND hWnd, UINT uMsg, WPARAM wParamIn, LPARAM lParamIn, BOOL bHandledIn = TRUE)`.
pub unsafe fn _ATL_MSG__make_0(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> _ATL_MSG {
    let mut m: _ATL_MSG = core::mem::zeroed(); // time = 0, pt = { 0, 0 }
    m.__base0.hwnd = hwnd;
    m.__base0.message = msg;
    m.__base0.wParam = w;
    m.__base0.lParam = l;
    m.bHandled = 1;
    m
}""",
}

# C++ namespaces whose types bindgen prefixes and whose members the module names bare.
_ISLAND_NAMESPACES = ("ATL", "Gdiplus")
# Never re-exported bare: a const named `Ok` would shadow Result::Ok across the crate.
_RUST_PRELUDE = frozenset({"Ok", "Err", "Some", "None", "Option", "Result", "Box", "Vec"})


def _model_words(model: ModuleModel) -> frozenset[str]:
    """Every identifier in the module's lowered bodies and declared types."""
    texts: list[str] = []
    for c in model.classes.values():
        texts += [f.c_type for f in c.fields]
        for m in c.methods:
            texts += [m.lowered or "", m.return_type, *(p.c_type for p in m.params)]
    texts += [f.lowered + f.signature for f in model.functions]
    texts += [g.c_type for g in model.globals]
    return frozenset(re.findall(r"[A-Za-z_]\w*", "\n".join(texts)))


def _render_island_glue(
    model: ModuleModel, island: str, hand_names: frozenset[str] = frozenset()
) -> str:
    """Two C++ spellings bindgen's island has no name for.

    A class-scoped anonymous enum (`class CUIFWindow { enum { USER_TIMER_ID = 0x5461 }; }`)
    is `CUIFWindow_USER_TIMER_ID` in the island, but the class's own methods say
    `USER_TIMER_ID`: re-export it bare when exactly one class has that member and nothing
    else owns the name. And a C++ struct base (`struct INPUTCONTEXTDX : INPUTCONTEXT`) is a
    `_base` field, while C++ reaches its members as the struct's own (`pIC->hCandInfo`):
    the struct derefs to it, as a class with an SDK base already does.
    """
    island_names = frozenset(re.findall(r"^\s*pub (?:type|struct|union|enum) (\w+)", island, re.M))
    lines: list[str] = []
    owners: dict[str, list[tuple[str, str]]] = {}
    for cls in model.classes:
        for m in re.finditer(rf"^pub const {re.escape(cls)}_(\w+): (\w+) = ", island, re.M):
            owners.setdefault(m.group(1), []).append((cls, m.group(2)))
    for name, found in sorted(owners.items()):
        if (
            len(found) == 1
            and name not in island_names
            and not re.search(rf"^pub const {re.escape(name)}\b", island, re.M)
        ):
            cls, ty = found[0]
            lines.append(f"pub const {name}: {ty} = {cls}_{name};")
    # The same for a TYPE nested in a class: member code names `FN_COMPARE`, bindgen emits
    # `CActiveLanguageProfileNotifySink_FN_COMPARE`. Aliased only when one class owns it.
    types: dict[str, list[str]] = {}
    for cls in model.classes:
        pat = rf"^pub (?:type|struct|union|enum) {re.escape(cls)}_(\w+)\b"
        for m in re.finditer(pat, island, re.M):
            types.setdefault(m.group(1), []).append(cls)
    rendered = {c.name for c in model.classes.values()}  # cppapp lays these out itself
    for name, found in sorted(types.items()):
        if len(found) == 1 and name not in island_names and name not in rendered:
            lines.append(f"pub type {name} = {found[0]}_{name};")
    # And a type in ATL's namespace: bindgen spells `ATL::CWndClassInfo` `ATL_CWndClassInfo`,
    # the module's own `GetWndClassInfo()` says `CWndClassInfo`. Only names the module uses
    # and atl_rust does not provide (its CStringW/CComPtr/... are the prelude's).
    # GDI+'s C++ API lives in `namespace Gdiplus` the same way (`Gdiplus_Status`), and so do
    # its enum constants (`Gdiplus_Unit_UnitPixel`, which the bodies say `UnitPixel`).
    used = _model_words(model)
    if any(needs_atl_window_state(c) for c in model.classes.values() if not c.external):
        used |= {"_ATL_MSG"}  # CWindowImplState's m_pCurrentMsg
    aliased: set[str] = set()
    for ns in _ISLAND_NAMESPACES:
        # Not a GENERIC one (`ATL_StrTraitATL<..>`): a bare alias of it is missing arguments.
        for m in re.finditer(rf"^pub (?:type|struct|union) {ns}_(\w+)\b(?!\s*<)", island, re.M):
            name = m.group(1)
            if (
                name in used
                and name not in island_names
                and name not in rendered
                and name not in _ATL_RUST_PROVIDED
                and name not in hand_names
                and name not in aliased
            ):
                aliased.add(name)
                if ns == "ATL" and name in _ATL_ISLAND_REPLACED:
                    if "CWindow" not in rendered:
                        raise CppAppError(
                            f"ATL {name} is used but the module lays out no CWindow to view it as"
                        )
                    lines.append(_ATL_ISLAND_REPLACED[name])
                else:
                    lines.append(f"pub type {name} = {ns}_{name};")
                if ns == "ATL" and name == "CWndClassInfo":
                    # atl_rust registers the class from these bytes as ITS CWndClassInfo.
                    # class_info_ptr's size assert is an inline const in a generic fn, which
                    # `cargo check` never evaluates; this item it does. browseui's island,
                    # derived without UNICODE, was 12 bytes short (TCHAR m_szAutoName).
                    lines.append(
                        "const _: () = ::core::assert!(::core::mem::size_of::<CWndClassInfo>()"
                        " == ::core::mem::size_of::<atl_rust::win::CWndClassInfo>(),"
                        " \"the island's CWndClassInfo is not atl_rust's layout:"
                        " derive the island with the module's -DUNICODE\");"
                    )
        for m in re.finditer(rf"^pub const {ns}_(\w+?)_(\w+): ({ns}_\1) = ", island, re.M):
            name = m.group(2)
            if (
                name in used
                and name not in island_names
                and name not in _RUST_PRELUDE
                and name not in aliased
                and not re.search(rf"^pub const {re.escape(name)}\b", island, re.M)
            ):
                aliased.add(name)
                lines.append(f"pub const {name}: {m.group(3)} = {ns}_{m.group(1)}_{name};")
    for m in re.finditer(
        r"((?:^#\[[^\n]*\]\n)*)^pub struct (\w+) \{\n\s*pub _base: (\w+),", island, re.M
    ):
        attrs, name, base = m.groups()
        if name in model.classes:
            continue
        if "packed" in attrs:
            # A struct under `#pragma pack` (shlobj.h's IShellFolder & co): a reference to its
            # `_base` field is unaligned (E0793), so it gets no Deref -- the 36 such impls
            # were msctf's entire E0793 count.
            continue
        lines.append(
            f"impl core::ops::Deref for {name} {{ type Target = {base}; "
            f"fn deref(&self) -> &{base} {{ &self._base }} }}"
        )
        lines.append(
            f"impl core::ops::DerefMut for {name} {{ "
            f"fn deref_mut(&mut self) -> &mut {base} {{ &mut self._base }} }}"
        )
    return "\n".join(lines) + "\n" if lines else ""


def _plain(cls: ClassModel) -> bool:
    """A struct the island may lay out. Not one holding an ATL type by value: bindgen lays
    rapps' `CStringW DownloadFileName` out as its own `ATL_CStringW` and derives Copy over it;
    cppapp's layout uses atl_rust's CStringW, which owns and frees its buffer."""
    return (
        not cls.methods
        and not cls.bases
        and not cls.polymorphic
        and not any(not f.static and _ATL_OWNING.search(f.c_type) for f in cls.fields)
    )


def _render_class(
    cls: ClassModel, h: Hierarchy, model: ModuleModel, island_owned: bool = False
) -> str:
    n = cls.name
    # A class nothing destroys meaningfully is a C++ trivially-copyable value: Copy gives
    # Rust the implicit copy constructor's semantics, so `fmt = A44100_16BIT_STEREO` is a
    # copy rather than a move out of a static.
    # A base or by-value member that a DEPENDENCY's cppapp laid out (msctfime's
    # CDefCompFrameGripper : cicero's CUIFGripper) may own a destructor this module cannot see,
    # and is not Copy there; deriving Copy over it fails to compile. Leaving Copy off is safe.
    derive = "#[derive(Clone, Copy)]\n" if _copyable(cls, h) else ""
    kw = "union" if cls.tag == "union" else "struct"
    repr_ = "C" if cls.pack is None else "C, packed" if cls.pack == 1 else f"C, packed({cls.pack})"
    lines = [
        f"// ---- {cls.qualified} ({cls.file})",
        f"{derive}#[repr({repr_})]",
        f"pub {kw} {n} {{",
    ]
    order = _base_layout_order(cls, h)
    own_vtbl = h.has_own_vtbl(cls)
    # C++ gives such a class no vptr of its own: its virtual destructor is a slot in the
    # PRIMARY base's table, so the object still starts with that interface's vptr. Ours is a
    # Rust-side table and must not take offset 0 from it: `CComPtr<CMemPropertyBag>`
    # AddRefs and Releases through slots 1 and 2 of whatever pointer is at offset 0, and with
    # `__vtbl` there it called `__drop` on a fresh bag and then read past the table.
    com_first = _starts_with_com_vptr(cls, h, order)
    if own_vtbl and not com_first:
        lines.append(f"    pub __vtbl: *const {n}__vtbl,")
    for i in order:
        b = cls.bases[i]
        bn = short(b.name)
        if bn in h.by_short:
            lines.append(f"    pub __base{i}: {bn},")
        else:
            lines.append(f"    pub __base{i}: {_external_base(b.name, model)},")
    if own_vtbl and com_first:
        lines.append(f"    pub __vtbl: *const {n}__vtbl,")
    if atl_template(cls) == "CPropertyPageImpl":
        # The base's `PROPSHEETPAGE m_psp`, kept where the derived class can write it (acppage
        # sets its title in its constructor); filled by `__psp_init` before the body runs.
        lines.append("    pub m_psp: atl_rust::win::PropSheetPage,")
    if needs_atl_window_state(cls):
        lines.append(f"    pub {ATL_WINDOW_STATE_FIELD}: CWindowImplState,")
    bitfields = bitfield_layout(cls)
    units_done: set[int] = set()
    for f in cls.fields:
        if f.static:
            continue
        ty = _nested_names(
            rust_type(f.c_type, model, field=True), cls, h.island_names, frozenset(h.by_short)
        )
        b = bitfields.get(f.name)
        if b is not None:
            # One storage member per unit, in bindgen's name; the bits are `X()`/`set_X()`.
            if b.unit not in units_done:
                units_done.add(b.unit)
                lines.append(f"    pub _bitfield_{b.unit}: {ty},")
            continue
        lines.append(f"    pub {_ident(f.name)}: {ty},")
        if _is_member_fn_ptr(f.c_type, model):
            lines.append(f"    pub __{f.name}_adj: isize,")
    lines.append("}")
    lines.append("")
    if bitfields and not island_owned:
        clash = [n for n in bitfields if cls.method(n) or cls.method(f"set_{n}")]
        if clash:
            raise CppAppError(f"{cls.qualified}: bit-field accessor names a method: {clash}")
        lines += _bitfield_accessors(cls, bitfields, model)
    if island_owned:
        lines = [f"// ---- {cls.qualified}: laid out by the bindgen island (types_<arch>.rs)"]
    # vtable struct: a root's, or an extension of the primary base's
    if h.owns_vt_type(cls):
        root = h.vtbl_root(cls)
        lines.append("#[repr(C)]")
        lines.append(f"pub struct {n}__vtbl {{")
        if h.has_own_vtbl(cls):
            lines.append(f"    pub __delete: unsafe fn(*mut {n}),")
            lines.append(f"    pub __drop: unsafe fn(*mut {n}),")
        else:
            base_vt = h.vt_type(h.primary(cls))  # type: ignore[arg-type]
            lines.append(f"    pub __base: {base_vt.name}__vtbl,")
        for m in h.new_slots(cls):
            args = ", ".join([f"*mut {root.name}", *(t for _, t in _params(m, model))])
            lines.append(f"    pub {m.rust_name}: unsafe fn({args}){_ret(m, model)},")
        lines.append("}")
        lines.append("")
    # static members
    for f in cls.fields:
        if f.static:
            ty = rust_type(f.c_type, model, field=True)
            lines.append(
                f"pub static mut {n}__{f.name}: {ty} = "
                f"{_static_member_init(cls, f, ty, model, h.island_fields, h.island_enum_consts)};"
            )
    # vtable instances, one per vtable-bearing subobject (every class: abstract ones are never
    # built, but their constructors install their own table, as C++ does mid-construction)
    impl = [f"impl {n} {{"]
    vt_install = []
    for path, top in h.tops(cls):
        root = h.vtbl_root(top)
        rn = root.name
        rp = h.root_path(path, top)
        tag = rp.replace(".", "").replace("__base", "b") or "own"
        thunks = [
            f"unsafe fn {n}__vt_delete_{tag}(p: *mut {rn}) {{ let d = {_down(n, rp, 'p')}; "
            f"core::ptr::drop_in_place(d); cpp_free(d as *mut core::ffi::c_void); }}",
            f"unsafe fn {n}__vt_drop_{tag}(p: *mut {rn}) {{ "
            f"core::ptr::drop_in_place({_down(n, rp, 'p')}); }}",
        ]

        def slot_entries(
            x: ClassModel,
            rn: str = rn,
            rp: str = rp,
            tag: str = tag,
            thunks: list[str] = thunks,
        ) -> list[str]:
            out = []
            for m in h.new_slots(x):
                fo = h.final_overrider(cls, m)
                params = _params(m, model)
                args = ", ".join(f"a{i}" for i in range(len(params)))
                sig = ", ".join(
                    [f"p: *mut {rn}", *(f"a{i}: {t}" for i, (_, t) in enumerate(params))]
                )
                if fo is None:
                    body = f'cpp_pure_virtual_call("{cls.qualified}::{m.name}")'
                else:
                    owner, om = fo
                    opath = h_path(h, cls, owner)
                    via = "." + opath.rstrip(".") if opath else ""
                    body = f"(*{_down(n, rp, 'p')}){via}.{om.rust_name}__body({args})"
                thunk = f"{n}__vt_{tag}_{m.rust_name}"
                if any(t.startswith(f"unsafe fn {thunk}(") for t in thunks):
                    # A new slot that HIDES an inherited one of the same name: cicero's
                    # CUIFWindow adds `OnTimer(WPARAM)` over CUIFObject's `OnTimer()`. Each
                    # vtable struct holds its own field, but both thunks were one fn (E0428).
                    thunk += f"__{x.name}"
                thunks.append(f"unsafe fn {thunk}({sig}){_ret(m, model)} {{ {body} }}")
                out.append(f"{m.rust_name}: {thunk}")
            return out

        def literal(x: ClassModel, tag: str = tag) -> str:
            if h.has_own_vtbl(x):
                fields = [f"__delete: {n}__vt_delete_{tag}", f"__drop: {n}__vt_drop_{tag}"]
                return f"{x.name}__vtbl {{ {', '.join(fields + slot_entries(x))} }}"
            inner = literal(h.primary(x))  # type: ignore[arg-type]
            if not h.owns_vt_type(x):
                return inner
            fields = [f"__base: {inner}", *slot_entries(x)]
            return f"{x.name}__vtbl {{ {', '.join(fields)} }}"

        lit = literal(top)
        vt = h.vt_type(top).name
        lines.extend(thunks)
        lines.append(f"pub static {n}__VTBL_{tag}: {vt}__vtbl = {lit};")
        vt_install.append(
            f"        (*this).{rp}__vtbl = "
            f"&{n}__VTBL_{tag} as *const {vt}__vtbl as *const {rn}__vtbl;"
        )
        if path == h.tops(cls)[0][0] and _dynamic_cast_target(model, n):
            if _module_subclasses(h, cls):
                raise CppAppError(
                    f"dynamic_cast<{n} *> with module classes deriving from {n}: the vptr "
                    "test below is exact only for a leaf; hand-port it"
                )
            lines.append(
                f"/// `dynamic_cast<{n} *>(p)`, `p` pointing at a `{rn}`: nothing in the module\n"
                f"/// derives from {n}, so `p` is one exactly when its vptr is {n}'s own table\n"
                f"/// (only {n}'s constructor installs it). devmgr cast `GetSelectedNode()`\n"
                "/// unchecked, and a selected CLASS row was then disabled as a device.\n"
                f"pub unsafe fn {n}__dynamic_cast(p: *mut {rn}) -> *mut {n} {{\n"
                f"    if !p.is_null() && core::ptr::eq((*p).__vtbl, "
                f"&{n}__VTBL_{tag} as *const {vt}__vtbl as *const {rn}__vtbl) {{\n"
                f"        {_down(n, rp, 'p')}\n"
                "    } else {\n"
                "        core::ptr::null_mut()\n"
                "    }\n"
                "}"
            )
    for k, iface in h.com_bases(cls):
        lines.extend(_com_vtable(cls, f"__base{k}.", iface, h))
        vt_install.append(
            f"        (*this).__base{k}.lpVtbl = "
            f"&{n}__{iface}_VTBL as *const {iface}Vtbl as *mut {iface}Vtbl;"
        )
    cp_lines, cp_install = _connpt_tables(cls, h)
    lines.extend(cp_lines)
    vt_install.extend(cp_install)
    if cls.com_map is not None or _overrides_base_iface(cls, h):
        # The COM object's IUnknown is the final overrider of EVERY interface it holds,
        # including those inside a CRTP template base (ntobjshex's CNtObjectFolder ->
        # CCommonFolder<..>::IShellFolder2): this class installs its own tables there, after
        # the base's (C++: the most-derived constructor sets the vptrs last).
        for iface, path in _iface_paths(h, cls):
            if "." not in path or iface not in h.com:
                continue
            tag = path.rstrip(".").replace(".", "_")
            lines.extend(_com_vtable(cls, path + ".", iface, h, tag=tag))
            vt_install.append(
                f"        (*this).{path}.lpVtbl = "
                f"&{n}__{tag}_{iface}_VTBL as *const {iface}Vtbl as *mut {iface}Vtbl;"
            )
    impl.append(
        "    /// Point every vtable this object contains at this class's tables: what a C++"
    )
    impl.append("    /// constructor does after its bases are built and before its members are.")
    impl.append("    pub unsafe fn __init_vtables(&mut self) {")
    impl.append("        let this: *mut Self = self;")
    impl.extend(vt_install or ["        let _ = this;"])
    impl.append("    }")
    # dispatchers
    for m in cls.methods:
        if m.kind in ("ctor", "dtor") or m.static:
            continue
        if h.is_virtual(cls, m):
            rp, root, decl = _slot_home(h, cls, m)
            params = _params(m, model)
            sig = ", ".join(["&mut self", *(f"{a}: {t}" for a, t in params)])
            args = ", ".join(a for a, _ in params)
            sub = f"core::ptr::addr_of_mut!((*this).{rp.rstrip('.')})" if rp else "this"
            impl.append(
                f"    /// virtual `{m.name}`: dispatch through the vtable to the final overrider."
            )
            impl.append(f"    pub unsafe fn {m.rust_name}({sig}){_ret(m, model)} {{")
            impl.append("        let this: *mut Self = self;")
            impl.append(f"        let sub = {sub} as *mut {root.name};")
            impl.append(f"        let vt = (*sub).__vtbl as *const {decl.name}__vtbl;")
            # The slot is the DECLARING class's field: ntobjshex's CCommonFolder overloads
            # IsFolder (slots IsFolder__0/__1) and CNtObjectFolder's lone override is plain
            # `IsFolder`, so its own rust_name named no field.
            field = next(
                (
                    sl.rust_name
                    for sl in h.new_slots(decl)
                    if sl.name == m.name and sl.signature_key == m.signature_key
                ),
                m.rust_name,
            )
            impl.append(f"        ((*vt).{field})(sub{', ' + args if args else ''})")
            impl.append("    }")
    if atl_window(cls, h) is None:
        # A class-scoped `enum { FSATTS = .. };` is `CABITEM::FSATTS` to the bodies (cabview).
        # A window class gets these from its ATL glue instead, beside IDD.
        impl.extend(f"    pub const {k}: i32 = {v};" for k, v in cls.constants)
    impl.append("}")
    lines.extend(impl)
    lines.append("")
    if cls.com_map is not None:
        lines.append(_render_com_object_glue(cls, h, model))
    elif (fwd := _forwarding_coclass_base(cls, h)) is not None:
        lines.append(_render_forwarding_coclass(cls, h, model, *fwd))
    win = atl_window(cls, h)
    if win is not None:
        lines.append(_render_atl_glue(cls, h, model, win))
    elif _exe_module_base(cls) is not None:
        lines.append(_render_exe_module_glue(cls, model))
    elif cls.bases and not h.com_bases(cls):
        # C++ reaches a base's members as the class's own: an SDK struct base's fields
        # (CRect : tagRECT, `rc.top`), and a base CLASS's methods -- msctfime's
        # CDefCompFrameWindow calls CUIFWindow's `Move` through its own base
        # CCompFrameWindow. Deref to the primary base gives exactly that lookup, chained up
        # the hierarchy; a method the class defines itself still wins, as in C++. Virtual
        # ones stay correct either way: the base's dispatcher reads the vptr this object's
        # constructor installed.
        own = h.by_short.get(short(cls.bases[0].name))
        base = own.name if own is not None else _external_base(cls.bases[0].name, model)
        lines.append(
            f"impl core::ops::Deref for {n} {{ type Target = {base}; "
            f"fn deref(&self) -> &{base} {{ &self.__base0 }} }}"
        )
        lines.append(
            f"impl core::ops::DerefMut for {n} {{ "
            f"fn deref_mut(&mut self) -> &mut {base} {{ &mut self.__base0 }} }}"
        )
    # construction / destruction (locals are `__`-named: a ctor parameter `t` or `p`,
    # CRect(l, t, r, b), would shadow them)
    ctors = [m for m in cls.methods if m.kind == "ctor"]
    lines.append(f"pub unsafe fn {n}__zeroed() -> {n} {{ core::mem::zeroed() }}")
    if not ctors:
        lines.append(
            f"pub unsafe fn {n}__make_0() -> {n} {{ "
            f"let mut __obj = {n}__zeroed(); __obj.__ctor_0(); __obj }}"
        )
        lines.append(
            f"pub unsafe fn {n}__new_in_0(__p: *mut {n}) -> *mut {n} "
            f"{{ if __p.is_null() {{ return __p; }} (*__p).__ctor_0(); __p }}"
        )
        lines.append(
            f"pub unsafe fn {n}__new_0() -> *mut {n} {{ {n}__new_in_0(cpp_alloc::<{n}>()) }}"
        )
    for i, m in enumerate(ctors):
        if m.body is None:
            # Declared, never defined: SelectionModel's private `SelectionModel(const
            # SelectionModel&);` is the pre-C++11 "not copyable". Nothing to construct with.
            continue
        params = _params(m, model)
        sig = ", ".join(f"{a}: {t}" for a, t in params)
        args = ", ".join(a for a, _ in params)
        lines.append(
            f"pub unsafe fn {n}__make_{i}({sig}) -> {n} {{ let mut __obj = {n}__zeroed(); "
            f"__obj.__ctor_{i}({args}); __obj }}"
        )
        lines.append(
            f"pub unsafe fn {n}__new_in_{i}(__p: *mut {n}{', ' if sig else ''}{sig}) -> *mut {n} "
            f"{{ if __p.is_null() {{ return __p; }} (*__p).__ctor_{i}({args}); __p }}"
        )
        lines.append(
            f"pub unsafe fn {n}__new_{i}({sig}) -> *mut {n} {{ "
            f"{n}__new_in_{i}(cpp_alloc::<{n}>(){', ' if args else ''}{args}) }}"
        )
    if cls.implicit_copy:
        lines.append(_render_implicit_copy(cls, h))
    if h.virtual_dtor(cls) and not h.tops(cls) and not _module_subclasses(h, cls):
        # A virtual destructor with no vtable of ours (cabview's CEnumIDList: every other
        # virtual is a COM interface method, and the interface's lpVtbl is the vptr) and no
        # module class deriving from it: nothing can delete it through a base pointer, so
        # the static destructor is exactly what the virtual one would reach.
        lines.append(
            f"pub unsafe fn {n}__delete(p: *mut {n}) {{ if p.is_null() {{ return; }} "
            f"core::ptr::drop_in_place(p); cpp_free(p as *mut core::ffi::c_void); }}"
        )
    elif h.virtual_dtor(cls):
        root_path, root = _vtbl_path(h, cls)
        field = root_path.rstrip(".")
        sub = f"core::ptr::addr_of_mut!((*p).{field})" if field else "p"
        lines.append(
            f"pub unsafe fn {n}__delete(p: *mut {n}) {{ if p.is_null() {{ return; }} "
            f"let sub = {sub} as *mut {root.name}; ((*(*sub).__vtbl).__delete)(sub); }}"
        )
    else:
        lines.append(
            f"pub unsafe fn {n}__delete(p: *mut {n}) {{ if p.is_null() {{ return; }} "
            f"core::ptr::drop_in_place(p); cpp_free(p as *mut core::ffi::c_void); }}"
        )
    if any(m.kind == "dtor" and m.body and not _empty_body(m) for m in cls.methods):
        lines.append(f"impl Drop for {n} {{")
        if cls.polymorphic:
            # A C++ destructor runs with the object's vtables pointing at ITS OWN class:
            # CPointerArray's destructor calls OnRemoveItem through DPA_DestroyCallback and
            # gets the BASE version, which deletes nothing. Dispatching to the derived
            # CUiCollection::OnRemoveItem (`delete ptr`) freed rapps' CAppInfoDisplay a
            # second time after ~CApplicationView had. Each base's own Drop resets in turn.
            lines.append(
                "    fn drop(&mut self) { unsafe { self.__init_vtables(); self.__dtor__body() } }"
            )
        else:
            lines.append("    fn drop(&mut self) { unsafe { self.__dtor__body() } }")
        lines.append("}")
    lines.append("")
    return "\n".join(lines)


def _empty_body(m: Method) -> bool:
    text = re.sub(r"//[^\n]*|/\*.*?\*/", "", m.lowered or "", flags=re.S)
    return not text.replace("{", "").replace("}", "").strip()


# atl_rust types that own something (they implement Drop): a member of one makes its class
# non-Copy, exactly as a member with a user destructor does in C++.
_ATL_OWNING = re.compile(
    r"\b(?:CStringW|CAtlStringW|CString|CAtlString|CComPtr|CComHeapPtr|CHeapPtr|"
    r"CSimpleArray|CSimpleMap|CAtlList|CRegKey)\b"
    # atl_rust::stl's containers (drwtsn32's `std::string ModuleName;`)
    r"|\bstd::(?:w?string|vector|map)\b"
)


def _copyable(cls: ClassModel, h: Hierarchy, seen: frozenset[str] = frozenset()) -> bool:
    """Whether `cls` derives Copy: nothing destroys it meaningfully, nothing a dependency
    laid out is in it, and -- the part a per-class check missed -- every base it embeds is
    Copy too. portcls's CUnknownImpl<..> is not, and the 23 classes deriving from it each
    failed E0204."""
    if cls.qualified in seen:
        return True
    dep = h.dep_classes
    if any(short(b.name) in dep for b in cls.bases) or any(
        not f.static and short(f.c_type.replace("const", "").strip()) in dep for f in cls.fields
    ):
        return False
    if has_drop(cls, h):
        return False
    return all(_copyable(b, h, seen | {cls.qualified}) for _, b in h.module_bases(cls))


def has_drop(cls: ClassModel, h: Hierarchy) -> bool:
    """A destructor with a body that does something, here or in any base or member."""
    if any(m.kind == "dtor" and m.body and not _empty_body(m) for m in cls.methods):
        return True
    if any(not f.static and _ATL_OWNING.search(f.c_type) for f in cls.fields):
        return True
    if any(_ATL_OWNING.match(b.name) for b in cls.bases):  # rapps' CLocalPtr<T> : CHeapPtr
        return True
    if _connpt_points(cls):  # ~IConnectionPointImpl releases every sink
        return True
    if any(has_drop(b, h) for _, b in h.module_bases(cls)):
        return True
    # A hand-written generic that frees what it owns (cicero's CicArray<T>): not Copy.
    if any(cpp_templates.drops(b.name) for b in cls.bases):
        return True
    if any(not f.static and cpp_templates.drops(f.c_type) for f in cls.fields):
        return True
    return any(
        has_drop(h.by_short[t], h)
        for f in cls.fields
        if not f.static and (t := short(f.c_type.replace("const", "").strip())) in h.by_short
    )


def h_path(h: Hierarchy, frm: ClassModel, to: ClassModel) -> str:
    if frm is to:
        return ""
    for i, b in h.module_bases(frm):
        sub = h_path(h, b, to)
        if sub is not None and (b is to or sub):
            return f"__base{i}." + sub
        if b is to:
            return f"__base{i}."
    return ""


def _module_ancestors(h: Hierarchy, cls: ClassModel) -> list[ClassModel]:
    """`cls`'s module bases at every depth, breadth-first in declaration order (direct
    bases before their own bases: the nearest definition wins, as C++ lookup finds it in an
    unambiguous hierarchy)."""
    out: list[ClassModel] = []
    frontier = [b for _, b in h.module_bases(cls)]
    while frontier:
        nxt = []
        for b in frontier:
            if b is not cls and all(b is not o for o in out):
                out.append(b)
                nxt.extend(x for _, x in h.module_bases(b))
        frontier = nxt
    return out


_IUNKNOWN_SLOTS = ("QueryInterface", "AddRef", "Release")


def _names_module_type(m: Method, slot, h: Hierarchy) -> bool:
    """`m` takes one of the module's own types where the interface slot does not: a COM
    method cannot, so `m` is a same-named helper (its arity can match; ntobjshex's
    `CompareIDs(LPARAM, const NtPidlEntry*, const NtPidlEntry*)` beside IShellFolder's)."""
    slot_text = " ".join(t for _, t in slot.params)
    for p in m.params:
        for word in re.findall(r"[A-Za-z_]\w*", p.c_type):
            if word in h.by_short and word not in slot_text:
                return True
    return False


def _overrides_base_iface(cls: ClassModel, h: Hierarchy) -> bool:
    """`cls` overrides a method of a COM interface held by one of its module BASES, without
    an ATL COM map of its own: shlwapi's CMemPropertyBag/CRegPropertyBag override
    IPropertyBag::Read/Write that CBasePropertyBag (hand-written QueryInterface) leaves
    pure. C++'s derived constructor re-points those base subobjects' vptrs; without this the
    interface slot stayed CBasePropertyBag's pure-virtual thunk."""
    names = {m.name for m in cls.methods if m.kind not in ("ctor", "dtor") and not m.static}
    return any(
        "." in path and iface in h.com and any(sl.name in names for sl in h.com[iface])
        for iface, path in _iface_paths(h, cls)
    )


def _com_vtable(cls: ClassModel, path: str, iface: str, h: Hierarchy, tag: str = "") -> list[str]:
    """The island's IFooVtbl filled with this class's implementations, each behind a thunk
    that turns `This` (the interface subobject at `path`) back into the object -- C++'s
    adjustor. `tag` names a table for an interface nested in a module base."""
    n = cls.name
    prefix = f"{n}__{tag}_{iface}" if tag else f"{n}__{iface}"
    entries, thunks = [], []

    def pick(methods: list, owner_cls: ClassModel = cls) -> Method | None:
        # Overloads across interfaces (mmc_new's CConsoleWnd: IConsole2::Expand(item, bExpand)
        # beside IConsoleNameSpace2::Expand(item)): the slot's arity chooses. An override of
        # a module base's own (non-COM) virtual is never the interface's: ntobjshex's
        # CNtObjectFolder::CompareIDs(LPARAM, const NtPidlEntry*, ..) has IShellFolder's
        # arity and overrides CCommonFolder's helper, not IShellFolder::CompareIDs.
        cands = [m for m in methods if m.name == slot.name and not _names_module_type(m, slot, h)]
        exacts = [m for m in cands if len(m.params) == len(slot.params)]
        if len(exacts) > 1:
            # Same arity twice (browseui's CInternetToolbar: IExplorerToolbar::SetState(guid,
            # long, long) beside its private SetState(guid, long, OLECMD*)): the slot's own
            # parameter types choose, then the virtual one -- the first by declaration order
            # handed the OLECMD* helper a long.
            typed = [
                m
                for m in exacts
                if [rust_type(p.c_type, h.model) for p in m.params] == [t for _, t in slot.params]
            ]
            exacts = typed or [m for m in exacts if m.virtual] or exacts
        if exacts:
            return exacts[0]
        # No arity match: a same-named method whose arity IS another interface's slot belongs
        # to that interface. shlwapi's CBasePropertyBag implements IPropertyBag2::Read (5
        # params) and leaves IPropertyBag::Read (3) to its derived bags; the name-only fallback
        # put the 5-param Read in IPropertyBag's slot (refused below), and the derived bags'
        # 3-param Read, padded, into IPropertyBag2's -- silently wrong.
        other = {
            len(s.params)
            for i, slots in h.com.items()
            if i != iface
            for s in slots
            if s.name == slot.name
        }
        return next((m for m in cands if len(m.params) not in other), None)

    for slot in h.com[iface]:
        sig = ", ".join([f"This: *mut {iface}", *(f"{a}: {t}" for a, t in slot.params)])
        ret = f" -> {slot.ret}" if slot.ret else ""
        name = f"{prefix}_{slot.name}"
        if slot.name in _IUNKNOWN_SLOTS and (cls.com_map is not None or tag):
            # The COM object's own QueryInterface/AddRef/Release (its CComObject glue).
            target = f"(*{_down(n, path, 'This')})"
            args = ", ".join(a for a, _ in slot.params)
            # A hand-written IUnknown (no ATL map: shlwapi's CBasePropertyBag, reached here
            # through a derived bag's re-installed table) takes `REFIID` as a reference, so
            # the slot's pointer is reborrowed as in the general path below.
            own = None
            if cls.com_map is None:
                own = pick(cls.methods) or next(
                    (x for _, b in h.module_bases(cls) if (x := pick(b.methods)) is not None),
                    None,
                )
            if own is not None and len(own.params) == len(slot.params):
                args = ", ".join(
                    _ref_arg(a, p) for (a, _), p in zip(slot.params, own.params, strict=True)
                )
            thunks.append(
                f'unsafe extern "system" fn {name}({sig}){ret} {{ {target}.{slot.name}({args}) }}'
            )
            entries.append(
                f"{slot.name}: Some({name})" if slot.optional else f"{slot.name}: {name}"
            )
            continue
        impl = pick(cls.methods)
        owner = cls
        if (
            impl is not None
            and not impl.body
            and (impl.pure or slot.name in _IUNKNOWN_SLOTS)
            and cls.com_map is None
        ):
            # An abstract base's own table (ntobjshex's CCommonFolder<..>, whose COM map moved
            # to the derived class): installed only mid-construction, and a call through a
            # slot it only DECLARES is C++'s pure virtual call too.
            thunks.append(
                f'unsafe extern "system" fn {name}({sig}){ret} {{ '
                f'cpp_pure_virtual_call("{cls.qualified}::{slot.name}") }}'
            )
            entries.append(
                f"{slot.name}: Some({name})" if slot.optional else f"{slot.name}: {name}"
            )
            continue
        if impl is None:
            # Every module ancestor, nearest first: shdocvw's CMruPidlList inherits
            # IMruDataList::InitData from CMruBase through CMruNode and CMruLongList, so a
            # direct-bases-only search refused a slot C++ name lookup finds three levels up.
            for b in _module_ancestors(h, cls):
                impl = pick(b.methods, b)
                if impl is not None:
                    owner = b
                    break
        if impl is None and cls.com_map is None and not tag:
            # An abstract base that leaves this slot to its derived classes (CBasePropertyBag's
            # IPropertyBag::Read): its own table is installed only mid-construction, and a call
            # through the slot there is C++'s pure virtual call.
            thunks.append(
                f'unsafe extern "system" fn {name}({sig}){ret} {{ '
                f'cpp_pure_virtual_call("{cls.qualified}::{slot.name}") }}'
            )
            entries.append(
                f"{slot.name}: Some({name})" if slot.optional else f"{slot.name}: {name}"
            )
            continue
        if impl is None:
            raise CppAppError(f"{cls.qualified} implements {iface} but defines no {slot.name}")
        if len(impl.params) > len(slot.params):
            raise CppAppError(
                f"{cls.qualified}: {owner.name}::{slot.name} takes {len(impl.params)} "
                f"parameter(s), but {iface}'s slot has {len(slot.params)}"
            )
        via = h_path(h, cls, owner).rstrip(".")
        target = f"(*{_down(n, path, 'This')})" + (f".{via}" if via else "")
        args = ", ".join(
            _ref_arg(a, p) for (a, _), p in zip(slot.params, _pad(impl.params, slot), strict=True)
        )
        thunks.append(
            f'unsafe extern "system" fn {name}({sig}){ret} {{ {target}.{impl.rust_name}({args}) }}'
        )
        entries.append(f"{slot.name}: Some({name})" if slot.optional else f"{slot.name}: {name}")
    return [
        *thunks,
        f"pub static {prefix}_VTBL: {iface}Vtbl = {iface}Vtbl {{ {', '.join(entries)} }};",
    ]


def _pad(params: list, slot) -> list:
    return [*params, *([None] * (len(slot.params) - len(params)))]


def _ref_arg(arg: str, param) -> str:
    """The slot hands a POINTER where the C++ implementation takes a REFERENCE (`REFIID riid`,
    `const T&`): reborrow it. `&*p` also coerces back to `*const T`, so the thunk is right
    whichever spelling the implementation's Rust signature uses."""
    c = " ".join((param.c_type if param is not None else "").split())
    if c.endswith("&") or re.fullmatch(r"REF[A-Z]+", c):
        mutable = c.endswith("&") and not c.startswith("const ")
        return f"&mut *{arg}" if mutable else f"&*{arg}"
    return arg


def _slot_home(h: Hierarchy, cls: ClassModel, m: Method) -> tuple[str, ClassModel, ClassModel]:
    """Where slot `m` lives for `cls`: (field path to the vtable owner, the root class, the
    class whose vtable struct DECLARES the slot -- the type to read the table as)."""
    for path, top in h.tops(cls):
        for x in h.chain(top):
            if any(s.name == m.name and s.signature_key == m.signature_key for s in h.new_slots(x)):
                return h.root_path(path, top), h.vtbl_root(top), x
    raise CppAppError(f"{cls.qualified}::{m.name} is virtual but no vtable declares it")


def _dynamic_cast_target(model: ModuleModel, name: str) -> bool:
    """Whether any body in the module says `dynamic_cast<name *>`."""
    pat = re.compile(rf"\bdynamic_cast\s*<\s*{re.escape(name)}\s*\*\s*>")
    texts = [m.lowered or "" for c in model.classes.values() for m in c.methods]
    texts += [f.lowered for f in model.functions]
    return any(pat.search(t) for t in texts)


def _module_subclasses(h: Hierarchy, cls: ClassModel) -> list[ClassModel]:
    """By RESOLVED base: portcls's CPortTopology names its base as written,
    `CUnknownImpl<IPortTopology, ISubdevice, IPortEvents>`, never as the instance's name."""
    return [
        c
        for c in h.by_short.values()
        if any(short(b.name) == short(cls.name) for b in c.bases)
        or any(b is cls for _, b in h.module_bases(c))
    ]


def _vtbl_path(h: Hierarchy, cls: ClassModel) -> tuple[str, ClassModel]:
    tops = h.tops(cls)
    if not tops:
        raise CppAppError(f"{cls.qualified} has a virtual destructor but no vtable")
    path, top = tops[0]
    return h.root_path(path, top), h.vtbl_root(top)


def _down(n: str, path: str, p: str) -> str:
    """A pointer to the subobject at `path` back to the complete `n` (the C++ thunk). A
    nested path is a nested `offset_of!` (stable since Rust 1.82)."""
    if not path:
        return f"({p} as *mut {n})"
    field = path.rstrip(".")
    return f"(({p} as *mut u8).sub(core::mem::offset_of!({n}, {field})) as *mut {n})"


def _ident(name: str) -> str:
    # `r#self`/`r#Self`/`r#super`/`r#crate` are errors, not identifiers: those take a `_`,
    # as cpp_model.rename_rust_reserved names them everywhere else.
    if name in RUST_UNRAWABLE:
        return name + "_"
    return f"r#{name}" if name in _RUST_KEYWORDS else name


#: `sizeof(USB_CONTROLLER_INFO_0)` -- a type, not an expression (`sizeof x` has no parens).
_SIZEOF_TYPE_RE = re.compile(r"\bsizeof\s*\(\s*((?:struct\s+|const\s+)?[A-Za-z_]\w*\s*\**)\s*\)")


def _c_sizeof(v: str, model: ModuleModel) -> str:
    """C's `sizeof(T)` in a static initializer, as `core::mem::size_of::<T>()`: ucx01000's
    request-size table. A `sizeof(variable)` becomes a type that does not resolve -- a
    compile error naming it, never a silently wrong size."""
    v = _SIZEOF_TYPE_RE.sub(
        lambda m: f"core::mem::size_of::<{rust_type(' '.join(m.group(1).split()), model)}>()", v
    )
    # winnt.h's FIELD_OFFSET(T, f) (shellfind's g_pidlBrowseDir.cb): `offset_of!`, which a
    # static initializer may evaluate. Left as written it is a call of a macro name (E0423).
    return re.sub(
        r"\bFIELD_OFFSET\s*\(\s*([A-Za-z_]\w*)\s*,\s*([A-Za-z_][\w.]*)\s*\)",
        lambda m: f"core::mem::offset_of!({rust_type(m.group(1), model)}, {m.group(2)})",
        v,
    )


_RUST_KEYWORDS = {
    "type",
    "match",
    "fn",
    "mod",
    "use",
    "ref",
    "move",
    "loop",
    "impl",
    "box",
    "in",
    "where",
}


# ---- ATL window glue ------------------------------------------------------------------

_CMD = "msg == WM_COMMAND as u32"
_NFY = "msg == WM_NOTIFY as u32"
_LO = "(w & 0xFFFF) as u32"  # LOWORD(wParam)
_HI = "((w >> 16) & 0xFFFF) as u32"  # HIWORD(wParam)
_ID_FROM = "(*(l as *const NMHDR)).idFrom as usize"
_CODE = "(*(l as *const NMHDR)).code as i64"

# atlwin.h's message-map macros: (condition over msg/w/l, handler call arguments). The handler
# returns LRESULT and takes `BOOL& bHandled` last; ATL sets bHandled = TRUE before the call and
# the entry answers only if the handler left it TRUE.
_MSG_ENTRY = {
    "MESSAGE_HANDLER": (1, "msg == ({0}) as u32", "msg as _, w as _, l as _"),
    "MESSAGE_RANGE_HANDLER": (
        2,
        "msg >= ({0}) as u32 && msg <= ({1}) as u32",
        "msg as _, w as _, l as _",
    ),
    "COMMAND_HANDLER": (
        2,
        f"{_CMD} && {_LO} == ({{0}}) as u32 && {_HI} == ({{1}}) as u32",
        "((w >> 16) & 0xFFFF) as _, (w & 0xFFFF) as _, l as _",
    ),
    "COMMAND_ID_HANDLER": (
        1,
        f"{_CMD} && {_LO} == ({{0}}) as u32",
        "((w >> 16) & 0xFFFF) as _, (w & 0xFFFF) as _, l as _",
    ),
    "COMMAND_CODE_HANDLER": (
        1,
        f"{_CMD} && {_HI} == ({{0}}) as u32",
        "((w >> 16) & 0xFFFF) as _, (w & 0xFFFF) as _, l as _",
    ),
    "COMMAND_RANGE_HANDLER": (
        2,
        f"{_CMD} && {_LO} >= ({{0}}) as u32 && {_LO} <= ({{1}}) as u32",
        "((w >> 16) & 0xFFFF) as _, (w & 0xFFFF) as _, l as _",
    ),
    "NOTIFY_HANDLER": (
        2,
        f"{_NFY} && {_ID_FROM} == ({{0}}) as usize && {_CODE} == ({{1}}) as i64",
        "w as _, l as _",
    ),
    "NOTIFY_ID_HANDLER": (
        1,
        f"{_NFY} && {_ID_FROM} == ({{0}}) as usize",
        "w as _, l as _",
    ),
    "NOTIFY_CODE_HANDLER": (
        1,
        f"{_NFY} && {_CODE} == ({{0}}) as i64",
        "w as _, l as _",
    ),
}


def _handler(cls: ClassModel, name: str, arity: int, h: Hierarchy | None = None) -> str:
    """The receiver path and method a message-map entry calls, relative to `self`."""
    if "." in name:
        # `MESSAGE_HANDLER(WM_SIZE, m_Splitter.OnSize)` (certmgr): a member object's handler.
        member, _, meth = name.partition(".")
        fld = next((f for f in cls.fields if f.name == member and not f.static), None)
        owner = h.by_short.get(short(fld.c_type.strip())) if (fld and h) else None
        if owner is None:
            raise CppAppError(
                f"{cls.qualified}: message map names `{name}`, and `{member}` is not a member "
                "of a module class"
            )
        return f"{member}.{_handler(owner, meth, arity)}"
    cands = [m for m in cls.methods if m.name == name]
    pick = next((m for m in cands if len(m.params) == arity), cands[0] if cands else None)
    if pick is None:
        raise CppAppError(f"{cls.qualified}: message map names `{name}`, which the class lacks")
    return pick.rust_name + ("__body" if pick.virtual else "")


def _render_msg_map(cls: ClassModel, h: Hierarchy) -> list[str]:
    out = ["        let mut handled: BOOL = 1;"]
    for e in cls.msg_map or []:
        if e.macro in _MSG_ENTRY:
            nargs, cond, call = _MSG_ENTRY[e.macro]
            keys, func = e.args[:nargs], e.args[nargs]
            arity = call.count(" as _") + 1
            cond = cond.format(*keys)
            out.append(f"        // {e.macro}({', '.join(e.args)})")
            out.append(f"        if {cond} {{")
            out.append("            handled = 1;")
            out.append(
                f"            *result = self.{_handler(cls, func, arity, h)}({call}, &mut handled) "
                "as isize;"
            )
            out.append("            if handled != 0 { return true; }")
            out.append("        }")
        elif e.macro == "CHAIN_MSG_MAP" and _template_name(e.args[0]) == "CPropertyPageImpl":
            # The base's own map: MESSAGE_HANDLER(WM_NOTIFY, OnNotify), dispatching PSN_* to
            # the class's overridables through its `PropertyPage` impl.
            out.append(f"        // CHAIN_MSG_MAP({e.args[0]})")
            out.append(
                "        if atl_rust::win::property_page_map(self as *mut Self, hwnd, msg, l, "
                "result) { return true; }"
            )
        elif e.macro == "CHAIN_MSG_MAP":
            base = short(e.args[0])
            out.append(f"        // CHAIN_MSG_MAP({e.args[0]})")
            path = h_path(h, cls, h.by_short[base]) if base in h.by_short else None
            if path is None:
                raise CppAppError(
                    f"{cls.qualified}: CHAIN_MSG_MAP({e.args[0]}) is not a module base"
                )
            out.append(
                "        if atl_rust::win::MessageMap::process_window_message("
                f"&mut self.{path.rstrip('.')}, "
                "hwnd, msg, w, l, result, map_id) { return true; }"
            )
        elif e.macro == "CHAIN_MSG_MAP_MEMBER":
            out.append(f"        // CHAIN_MSG_MAP_MEMBER({e.args[0]})")
            out.append(
                "        if atl_rust::win::MessageMap::process_window_message("
                f"&mut self.{e.args[0]}, "
                "hwnd, msg, w, l, result, map_id) { return true; }"
            )
        else:
            raise CppAppError(f"{cls.qualified}: message-map entry {e.macro} is not rendered yet")
    out.append("        let _ = (hwnd, map_id, &mut handled);")
    out.append("        false")
    return out


def _template_name(name: str) -> str:
    return name.split("<")[0].split("::")[-1].strip()


def _starts_with_com_vptr(cls: ClassModel, h: Hierarchy, order: list[int] | None = None) -> bool:
    """The first base laid out is a COM interface, or a module class that itself starts with
    one (ntobjshex's CNtObjectFolder : CCommonFolder<..> : IShellFolder2): offset 0 is then
    an interface vptr, which `CComPtr<cls>` and every `(IFoo *)obj` cast rely on."""
    order = _base_layout_order(cls, h) if order is None else order
    if not order:
        return False
    first = order[0]
    if first in {i for i, _ in h.com_bases(cls)}:
        return True
    base = h.by_short.get(short(cls.bases[first].name))
    return base is not None and _starts_with_com_vptr(base, h)


def _base_layout_order(cls: ClassModel, h: Hierarchy) -> list[int]:
    """The order base subobjects are LAID OUT in (their `__baseK` names keep declaration
    order). C++ puts the primary base -- the first one with a vptr -- at offset 0, ahead of
    non-polymorphic bases declared before it. That matters for ATL's COM roots: rapps'
    `CDownloadManager : CComCoClass<..>, CComObjectRootEx<..>, IUnknown` has its IUnknown
    vptr at offset 0, and a `CComPtr<CDownloadManager>` releases through offset 0. Only
    those roots are moved: an ATL window base, non-polymorphic in this model, is polymorphic
    in C++ and already first."""
    order = list(range(len(cls.bases)))
    roots = {i for i, b in enumerate(cls.bases) if _template_name(b.name) in _ATL_COM_ROOTS}
    if not roots:
        return order
    first = next(
        (
            i
            for i, b in enumerate(cls.bases)
            if i not in roots
            and (
                short(b.name) in h.com
                or (short(b.name) in h.by_short and h.by_short[short(b.name)].polymorphic)
            )
        ),
        None,
    )
    if first is None or any(i not in roots for i in range(first)):
        return order
    return [first, *(i for i in order if i != first)]


def _iface_path(h: Hierarchy, cls: ClassModel, iface: str) -> str | None:
    """The field path to `cls`'s subobject for COM interface `iface`, through module bases."""
    for i, b in enumerate(cls.bases):
        if short(b.name) == iface or (
            iface == "IConnectionPointContainer" and _template_name(b.name) == _CONNPT_CONTAINER
        ):
            return f"__base{i}"
    for i, b in h.module_bases(cls):
        sub = _iface_path(h, b, iface)
        if sub is not None:
            return f"__base{i}.{sub}"
    return None


def _iface_paths(h: Hierarchy, cls: ClassModel, pre: str = "") -> list[tuple[str, str]]:
    """Every (interface, field path) `cls` derives, through module bases."""
    out = [(short(b.name), f"{pre}__base{i}") for i, b in enumerate(cls.bases)]
    for i, b in h.module_bases(cls):
        out += _iface_paths(h, b, f"{pre}__base{i}.")
    return out


def _iface_upcast_path(h: Hierarchy, cls: ClassModel, iface: str) -> str | None:
    """The path for an interface `cls` reaches only as an ANCESTOR of one it derives:
    ATL's `COM_INTERFACE_ENTRY_IID(IID_IPersist, IPersist)` on a class deriving
    IPersistFile is `static_cast<IPersist*>`, which lands on the IPersistFile subobject.
    COM interfaces inherit singly, so the ancestor's WIDL slots are a prefix of the
    derived one's; two derived bases sharing it is C++'s ambiguous cast, refused."""
    want = [s.name for s in h.com.get(iface, [])]
    if not want:
        return None
    hits = {
        path
        for d, path in _iface_paths(h, cls)
        if d != iface and [s.name for s in h.com.get(d, [])][: len(want)] == want
    }
    if len(hits) > 1:
        raise CppAppError(
            f"{cls.qualified}: {iface} is an ambiguous base ({', '.join(sorted(hits))})"
        )
    return next(iter(hits), None)


def _root_ex_path(h: Hierarchy, cls: ClassModel) -> str | None:
    """The field path to `cls`'s CComObjectRootEx, through module bases: ntobjshex's
    CNtObjectFolder holds it inside its CCommonFolder<..> template base."""
    for i, b in enumerate(cls.bases):
        if _template_name(b.name) == "CComObjectRootEx":
            return f"__base{i}"
    for i, b in h.module_bases(cls):
        sub = _root_ex_path(h, b)
        if sub is not None:
            return f"__base{i}.{sub}"
    return None


def inherit_crtp_com_maps(model: ModuleModel) -> list[str]:
    """A CRTP template base's `BEGIN_COM_MAP(TSelf)` is the DERIVED class's map: ntobjshex's
    `CCommonFolder<CNtObjectFolder, ..>` declares the IShellFolder2/IPersistFolder2 entries
    and `CNtObjectFolder` (the object-map class) has none of its own. The map moves to the
    class it names, which is the one CComObject<T> wraps; left on the instance, the derived
    class got no QueryInterface, AddRef, Release or CoClass at all. Returns the classes."""
    by_name = {c.name: c for c in model.classes.values()}
    moved = []
    for base in list(model.classes.values()):
        if base.com_map is None:
            continue
        for _param, arg in base.template_args:
            derived = by_name.get(short(arg))
            if (
                derived is None
                or derived.com_map is not None
                or not any(short(b.name) == base.name for b in derived.bases)
            ):
                continue
            derived.com_map, base.com_map = base.com_map, None
            moved.append(derived.name)
            break
    return moved


def _render_com_object_glue(cls: ClassModel, h: Hierarchy, model: ModuleModel) -> str:
    """What `CComObject<T>` adds over a class with a COM map, given to the class itself:
    QueryInterface over the map, AddRef/Release on CComObjectRootEx's count (destroying at
    0 the way `CComObject`'s destructor does: FinalRelease, module Unlock, then the class's
    own destructor), and `CComObject<T>::CreateInstance` as atl_rust::com::ComObject."""
    n = cls.name
    root = _root_ex_path(h, cls)
    if root is None:
        raise CppAppError(f"{cls.qualified}: a COM map, but no CComObjectRootEx base")
    unk = {slot.name: slot for slot in h.com.get("IUnknown", [])}
    if set(unk) < {"QueryInterface", "AddRef", "Release"}:
        raise CppAppError(f"{cls.qualified}: the island lays out no IUnknownVtbl")
    qi = unk["QueryInterface"]
    entries = []
    for e in cls.com_map or []:
        if e.macro == "COM_INTERFACE_ENTRY" and len(e.args) == 1:
            iid, via = f"IID_{e.args[0]}", e.args[0]
        elif e.macro == "COM_INTERFACE_ENTRY_IID" and len(e.args) == 2:
            iid, via = e.args[0], e.args[1]
        elif e.macro == "COM_INTERFACE_ENTRY2" and len(e.args) == 2:
            iid, via = f"IID_{e.args[0]}", e.args[1]
        elif e.macro == "COM_INTERFACE_ENTRY2_IID" and len(e.args) == 3:
            # static_cast<x*>(static_cast<x2*>(this)): the vptr is x2's, which settles an
            # ancestor two bases share (rshell: IID_IOleWindow through IDeskBand).
            iid, via = e.args[0], e.args[2]
        else:
            raise CppAppError(f"{cls.qualified}: COM map entry {e.macro}({', '.join(e.args)})")
        path = _iface_path(h, cls, short(via)) or _iface_upcast_path(h, cls, short(via))
        if path is None:
            raise CppAppError(f"{cls.qualified}: {e.macro} names {via}, which it does not derive")
        entries.append(
            f"atl_rust::com::ComMapEntry {{ iid: core::ptr::addr_of!({iid}) as *const c_void, "
            f"offset: core::mem::offset_of!({n}, {path}) }}"
        )
    ctor = next(
        (i for i, m in enumerate(m for m in cls.methods if m.kind == "ctor") if not m.params),
        None if any(m.kind == "ctor" for m in cls.methods) else 0,
    )
    if ctor is None:
        raise CppAppError(f"{cls.qualified}: CComObject<T> needs a default constructor")
    (a_riid, t_riid), (a_ppv, t_ppv) = qi.params
    construct = _final_construct(cls, "(*p)", root, cls.atl_declares)
    fr = cls.method("FinalRelease")
    release = f"(*p).{fr[0].rust_name}(); " if fr else ""
    if cls.name in object_map_classes(model):
        coclass = _render_coclass_glue(cls, model)
        if "DECLARE_AGGREGATABLE" in cls.atl_declares:
            # browseui's CCommonBrowser: OBJECT_ENTRY's creator is then CComAggObject's.
            coclass += _aggregatable_impl(n, ctor, "", root, construct)
    elif any(_template_name(b.name) == "CComCoClass" for b in cls.bases):
        # A CComCoClass in no object map is still created through its `_CreatorClass`:
        # shellbars' RSHELL_CBandSite_CreateInstance calls it directly (lower_creator_class).
        # The creator needs CoClass and nothing else; the registry glue is the map's.
        coclass = _coclass_impl(n)
        if "DECLARE_AGGREGATABLE" in cls.atl_declares:
            coclass += _aggregatable_impl(n, ctor, "", root, construct)
    else:
        coclass = []
    map_walk = [
        f"        let map: [atl_rust::com::ComMapEntry; {len(entries)}] = [{', '.join(entries)}];",
        "        atl_rust::com::internal_query_interface(self as *mut Self as *mut c_void, "
        f"&map, {a_riid} as *const c_void, {a_ppv} as *mut *mut c_void) as {qi.ret}",
    ]
    add_ref = [f"        atl_rust::com::internal_add_ref(&mut self.{root}) as {unk['AddRef'].ret}"]
    rel = [
        f"        let n = atl_rust::com::internal_release(&mut self.{root});",
        f"        if n == 0 {{ {n}__com_destroy(self); }}",
        f"        n as {unk['Release'].ret}",
    ]
    if n in _aggregated_map_owners(model, h):
        # CComContainedObject<T>: aggregated (m_pOuterUnknown set by CComAggObject), the
        # object's IUnknown is the controlling unknown's. The map walk itself stays callable
        # as __InternalQueryInterface, which is what the aggregate's inner unknown runs.
        outer = f"        let __outer = self.{root}.m_pOuterUnknown;"
        qi_body = [
            outer,
            "        if !__outer.is_null() { return atl_rust::com::com_query_interface(__outer, "
            f"{a_riid} as *const c_void, {a_ppv} as *mut *mut c_void) as {qi.ret}; }}",
            f"        self.__InternalQueryInterface({a_riid}, {a_ppv})",
            "    }",
            f"    /// `_InternalQueryInterface`: {n}'s COM map, first match, never the outer's.",
            f"    pub unsafe fn __InternalQueryInterface(&mut self, {a_riid}: {t_riid}, "
            f"{a_ppv}: {t_ppv}) -> {qi.ret} {{",
            *map_walk,
        ]
        add_ref = [
            outer,
            "        if !__outer.is_null() { return atl_rust::com::com_add_ref(__outer) as "
            f"{unk['AddRef'].ret}; }}",
            *add_ref,
        ]
        rel = [
            outer,
            "        if !__outer.is_null() { return atl_rust::com::com_release(__outer) as "
            f"{unk['Release'].ret}; }}",
            *rel,
        ]
    else:
        qi_body = map_walk
    return "\n".join(
        [
            f"impl {n} {{",
            f"    /// `CComObject<{n}>::QueryInterface`: the COM map, first match.",
            f"    pub unsafe fn QueryInterface(&mut self, {a_riid}: {t_riid}, {a_ppv}: {t_ppv})"
            f" -> {qi.ret} {{",
            *qi_body,
            "    }",
            f"    pub unsafe fn AddRef(&mut self) -> {unk['AddRef'].ret} {{",
            *add_ref,
            "    }",
            f"    pub unsafe fn Release(&mut self) -> {unk['Release'].ret} {{",
            *rel,
            "    }",
            "}",
            f"/// `delete` of a `CComObject<{n}>`: its destructor's FinalRelease and module "
            f"Unlock, then {n}'s own.",
            f"unsafe fn {n}__com_destroy(p: *mut {n}) {{ {release}"
            f"atl_rust::com::module_unlock(); {n}__delete(p); }}",
            f"impl atl_rust::com::ComObject for {n} {{",
            "    unsafe fn create_instance(pp: *mut *mut Self) -> i32 {",
            "        *pp = core::ptr::null_mut();",
            f"        let p = {n}__new_{ctor}();",
            "        if p.is_null() { return atl_rust::com::E_OUTOFMEMORY; }",
            "        atl_rust::com::module_lock();",
            f"        let hr: i32 = {construct};",
            f"        if hr < 0 {{ {n}__com_destroy(p); return hr; }}",
            "        *pp = p;",
            "        hr",
            "    }",
            "}",
            *coclass,
        ]
    )


def _final_construct(cls: ClassModel, recv: str, root: str, declares: dict[str, str]) -> str:
    """CComCreator's FinalConstruct step on `recv` (`(*p)`, or a base subobject of it), as
    an i32 expression: 0 without a FinalConstruct."""
    fc = cls.method("FinalConstruct")
    construct = f"{recv}.{fc[0].rust_name}() as i32" if fc else "0"
    if fc and "DECLARE_PROTECT_FINAL_CONSTRUCT" in declares:
        # InternalFinalConstructAddRef/Release: a FinalConstruct that hands `this` out and
        # takes it back (AddRef, Release) would otherwise destroy the object it is building.
        r = f"core::ptr::addr_of_mut!({recv}.{root})"
        construct = (
            f"{{ atl_rust::com::internal_add_ref({r}); let hr = {construct}; "
            f"atl_rust::com::internal_release({r}); hr }}"
        )
    return construct


def _forwarding_coclass_base(cls: ClassModel, h: Hierarchy) -> tuple[int, ClassModel] | None:
    """A CComCoClass with no COM map of its own over a direct module base that has one,
    and nothing else: no data, no destructor, no FinalConstruct/FinalRelease, the base laid
    out at offset 0. shellbars' `CBandSite : CComCoClass<..>, CBandSiteBase` is the shape:
    its CComObject<T> is the base's object under the derived class's creator."""
    if cls.external or cls.com_map is not None:
        return None
    if not any(_template_name(b.name) == "CComCoClass" for b in cls.bases):
        return None
    owner = next(((i, b) for i, b in h.module_bases(cls) if b.com_map is not None), None)
    if owner is None:
        return None
    if (
        any(not f.static for f in cls.fields)
        or any(m.kind == "dtor" and m.body and not _empty_body(m) for m in cls.methods)
        or cls.method("FinalConstruct")
        or cls.method("FinalRelease")
        or _base_layout_order(cls, h)[0] != owner[0]
    ):
        return None
    return owner


def _aggregated_map_owners(model: ModuleModel, h: Hierarchy) -> set[str]:
    """The COM-map classes whose IUnknown must delegate to an outer unknown: each
    DECLARE_AGGREGATABLE class's own map, or the base map it forwards to. The other
    aggregating forms are refused (atl_rust::dll has only CComAggObject's creator)."""
    out = set()
    for c in model.classes.values():
        for d in _AGGREGATING_DECLARES[1:]:
            if d in c.atl_declares:
                raise CppAppError(f"{c.qualified}: {d} is not ported (atl_rust::dll)")
        if "DECLARE_AGGREGATABLE" not in c.atl_declares:
            continue
        if c.com_map is not None:
            out.add(c.name)
            continue
        fwd = _forwarding_coclass_base(c, h)
        if fwd is None:
            raise CppAppError(
                f"{c.qualified}: DECLARE_AGGREGATABLE with no COM map of its own, and not an "
                "empty coclass over a base that has one"
            )
        out.add(fwd[1].name)
    return out


def _aggregatable_impl(n: str, ctor: int, pre: str, root: str, construct: str) -> list[str]:
    """`atl_rust::dll::Aggregatable`: CComAggObject<n>'s construction (the outer stored
    before FinalConstruct) and its inner unknown's map walk. `pre` is the path to the class
    that owns the map (`__base1.` for a forwarding coclass), `root` its CComObjectRootEx."""
    return [
        f"impl atl_rust::dll::Aggregatable for {n} {{",
        "    unsafe fn create_aggregated(outer: *mut c_void, pp: *mut *mut Self) -> i32 {",
        "        *pp = core::ptr::null_mut();",
        f"        let p = {n}__new_{ctor}();",
        "        if p.is_null() { return atl_rust::com::E_OUTOFMEMORY; }",
        "        atl_rust::com::module_lock();",
        f"        (*p).{pre}{root}.m_pOuterUnknown = outer;",
        f"        let hr: i32 = {construct};",
        f"        if hr < 0 {{ {n}__com_destroy(p); return hr; }}",
        "        *pp = p;",
        "        hr",
        "    }",
        "    unsafe fn inner_query_interface(p: *mut Self, riid: *const c_void, "
        "ppv: *mut *mut c_void) -> i32 {",
        f"        (*p).{pre}__InternalQueryInterface(riid as _, ppv as _) as i32",
        "    }",
        "}",
    ]


def _render_forwarding_coclass(
    cls: ClassModel, h: Hierarchy, model: ModuleModel, i: int, base: ClassModel
) -> str:
    """CComObject<T> for an empty coclass over a map-owning base (_forwarding_coclass_base):
    the IUnknown is the base's, construction is T's own constructor (which builds the base),
    and the creator glue (CoClass, Aggregatable) is T's, since `T::_CreatorClass` names T."""
    n, b = cls.name, base.name
    root = _root_ex_path(h, base)
    if root is None:
        raise CppAppError(f"{base.qualified}: a COM map, but no CComObjectRootEx base")
    unk = {slot.name: slot for slot in h.com.get("IUnknown", [])}
    if set(unk) < {"QueryInterface", "AddRef", "Release"}:
        raise CppAppError(f"{cls.qualified}: the island lays out no IUnknownVtbl")
    (a_riid, t_riid), (a_ppv, t_ppv) = unk["QueryInterface"].params
    ctors = [m for m in cls.methods if m.kind == "ctor"]
    ctor = next((k for k, m in enumerate(ctors) if not m.params), None if ctors else 0)
    if ctor is None:
        raise CppAppError(f"{cls.qualified}: CComObject<T> needs a default constructor")
    declares = {**base.atl_declares, **cls.atl_declares}
    construct = _final_construct(base, f"(*p).__base{i}", root, declares)
    fr = base.method("FinalRelease")
    release = f"(*p).__base{i}.{fr[0].rust_name}(); " if fr else ""
    lines = [
        f"impl {n} {{",
        f"    /// `CComObject<{n}>`'s IUnknown: {b}'s COM map, {n} adds no entry.",
        f"    pub unsafe fn QueryInterface(&mut self, {a_riid}: {t_riid}, {a_ppv}: {t_ppv})"
        f" -> {unk['QueryInterface'].ret} {{ self.__base{i}.QueryInterface({a_riid}, {a_ppv}) }}",
        f"    pub unsafe fn AddRef(&mut self) -> {unk['AddRef'].ret} {{ self.__base{i}.AddRef() }}",
        f"    pub unsafe fn Release(&mut self) -> {unk['Release'].ret} "
        f"{{ self.__base{i}.Release() }}",
        "}",
        f"// {b}'s Release frees through its own pointer: the same address as {n}'s.",
        f"const _: () = ::core::assert!(core::mem::offset_of!({n}, __base{i}) == 0);",
        f"/// `delete` of a `CComObject<{n}>`: FinalRelease, the module Unlock, the destructor.",
        f"unsafe fn {n}__com_destroy(p: *mut {n}) {{ {release}"
        f"atl_rust::com::module_unlock(); {n}__delete(p); }}",
        f"impl atl_rust::com::ComObject for {n} {{",
        "    unsafe fn create_instance(pp: *mut *mut Self) -> i32 {",
        "        *pp = core::ptr::null_mut();",
        f"        let p = {n}__new_{ctor}();",
        "        if p.is_null() { return atl_rust::com::E_OUTOFMEMORY; }",
        "        atl_rust::com::module_lock();",
        f"        let hr: i32 = {construct};",
        f"        if hr < 0 {{ {n}__com_destroy(p); return hr; }}",
        "        *pp = p;",
        "        hr",
        "    }",
        "}",
        *_coclass_impl(n),
    ]
    if "DECLARE_AGGREGATABLE" in cls.atl_declares:
        lines += _aggregatable_impl(n, ctor, f"__base{i}.", root, construct)
    return "\n".join(lines)


# Class-level ATL macros atl_rust::dll does not provide: refused, never approximated.
_UNPORTED_DECLARES = (
    "DECLARE_AGGREGATABLE",
    "DECLARE_ONLY_AGGREGATABLE",
    "DECLARE_POLY_AGGREGATABLE",
    "DECLARE_CLASSFACTORY",
    "DECLARE_CLASSFACTORY_EX",
    "DECLARE_CLASSFACTORY2",
    "DECLARE_CLASSFACTORY_SINGLETON",
    "DECLARE_CLASSFACTORY_AUTO_THREAD",
    "DECLARE_REGISTRY",
    "DECLARE_REGISTRY_RESOURCE",
)


_AGGREGATING_DECLARES = (
    "DECLARE_AGGREGATABLE",
    "DECLARE_ONLY_AGGREGATABLE",
    "DECLARE_POLY_AGGREGATABLE",
)


def _coclass_impl(n: str) -> list[str]:
    """`atl_rust::dll::CoClass`: what CComCreator needs of a class past construction."""
    return [
        f"impl atl_rust::dll::CoClass for {n} {{",
        "    unsafe fn query_interface(p: *mut Self, riid: *const c_void, ppv: *mut *mut c_void)"
        " -> i32 {",
        "        (*p).QueryInterface(riid as _, ppv as _) as i32",
        "    }",
        f"    unsafe fn destroy(p: *mut Self) {{ {n}__com_destroy(p) }}",
        "}",
    ]


def _render_coclass_glue(cls: ClassModel, model: ModuleModel) -> list[str]:
    """An object-map class: `atl_rust::dll::CoClass` (what CComCreator needs past
    construction), its `UpdateRegistry` from DECLARE_REGISTRY_RESOURCEID / DECLARE_NO_REGISTRY
    (or the class's own static), and the `extern "system"` thunk the map entry holds."""
    n = cls.name
    for d in _UNPORTED_DECLARES:
        # DECLARE_AGGREGATABLE is (atl_rust::dll::agg_creator); _aggregated_map_owners
        # still refuses the other aggregating forms.
        if d in cls.atl_declares and d != "DECLARE_AGGREGATABLE":
            raise CppAppError(f"{cls.qualified}: {d} is not ported (atl_rust::dll)")
    # No DECLARE_NOT_AGGREGATABLE is still not aggregatable HERE: ReactOS's atlcom.h has
    # CComCoClass's `DECLARE_AGGREGATABLE(T)` commented out ("This should be here, but
    # gcc..."), so its creator refuses an outer unknown with CLASS_E_NOAGGREGATION, exactly
    # what atl_rust::dll::creator does. ntobjshex's modrun suite measured the pre-flip C doing
    # so. The aggregating DECLARE_* forms stay refused above.
    if cls.method("ObjectMain"):
        raise CppAppError(f"{cls.qualified}: its own ObjectMain is not called by atl_rust::dll")
    lines = _coclass_impl(n)
    reg = cls.atl_declares.get("DECLARE_REGISTRY_RESOURCEID")
    if reg is not None:
        rid = model.defines.get(reg, reg)
        lines += [
            f"impl {n} {{",
            f"    /// DECLARE_REGISTRY_RESOURCEID({reg}): the module's REGISTRY resource.",
            "    pub unsafe fn UpdateRegistry(bRegister: BOOL) -> HRESULT {",
            f"        atl_rust::dll::update_registry_from_resource(({rid}) as u32, "
            "bRegister as i32, core::ptr::null()) as HRESULT",
            "    }",
            "}",
        ]
    elif "DECLARE_NO_REGISTRY" in cls.atl_declares:
        lines += [
            f"impl {n} {{",
            "    /// DECLARE_NO_REGISTRY().",
            "    pub unsafe fn UpdateRegistry(_bRegister: BOOL) -> HRESULT { 0 }",
            "}",
        ]
    elif not any(m.static for m in cls.method("UpdateRegistry")):
        raise CppAppError(f"{cls.qualified}: in an object map with no UpdateRegistry")
    lines.append(
        f'unsafe extern "system" fn {n}__UpdateRegistry_thunk(b: i32) -> i32 '
        f"{{ {n}::UpdateRegistry(b as _) as i32 }}"
    )
    return lines


# rosdlgs.h `CPropertyPageImpl<T>` overridable -> (atl_rust::win::PropertyPage method, its
# parameters, the arguments passed on, the return cast or None for a `void`).
_PROPERTY_PAGE_HOOKS = {
    "OnPageCreate": ("on_page_create", "", "", "i32"),
    "OnPageAddRef": ("on_page_add_ref", "", "", None),
    "OnPageRelease": ("on_page_release", "", "", None),
    "OnSetActive": ("on_set_active", "", "", "i32"),
    "OnKillActive": ("on_kill_active", "", "", "i32"),
    "OnApply": ("on_apply", "", "", "i32"),
    "OnReset": ("on_reset", "", "", None),
    "OnHelp": ("on_help", "", "", None),
    "OnWizardBack": ("on_wizard_back", "", "", "i32"),
    "OnWizardNext": ("on_wizard_next", "", "", "i32"),
    "OnWizardFinish": ("on_wizard_finish", "", "", "i32"),
    "OnQueryCancel": ("on_query_cancel", "", "", "i32"),
    "OnGetObject": ("on_get_object", ", notify: atl_rust::win::LPARAM", "notify as _", "i32"),
    "OnTranslateAccelerator": (
        "on_translate_accelerator",
        ", msg: atl_rust::win::LPARAM",
        "msg as _",
        "i32",
    ),
    "OnQueryInitialFocus": (
        "on_query_initial_focus",
        ", focus: atl_rust::win::HWND",
        "focus as _",
        "atl_rust::win::HWND",
    ),
}


def _property_page_glue(cls: ClassModel, idd: str, base: str) -> list[str]:
    """`CPropertyPageImpl<T>`'s members, and the class's overrides of its overridables: the
    C++ base calls them through `static_cast<T*>(this)`, i.e. the derived class's own when it
    declares one -- exactly a trait default and its override."""
    lines = [
        "    /// rosdlgs.h `CPropertyPageImpl(LPCTSTR lpszTitle = NULL)`: what it puts in `m_psp`.",
        "    /// Every constructor's prologue stores this before its body runs.",
        f"    pub unsafe fn __psp_init(this_: *mut {cls.name}) -> atl_rust::win::PropSheetPage {{",
        f"        atl_rust::win::property_page_init(this_, {idd} as u16, core::ptr::null())",
        "    }",
        "    /// `CPropertyPageImpl(lpszTitle)`: the same, titled (PSP_USETITLE).",
        f"    pub unsafe fn __psp_init_titled(this_: *mut {cls.name}, title: *const u16) "
        "-> atl_rust::win::PropSheetPage {",
        f"        atl_rust::win::property_page_init(this_, {idd} as u16, title)",
        "    }",
        "    /// rosdlgs.h `CPropertyPageImpl::Create`: `::CreatePropertySheetPage(&m_psp)`.",
        "    pub unsafe fn Create(&mut self) -> HPROPSHEETPAGE {",
        # The constructor stored `this` in m_psp.lParam, but a page built by value
        # (zipfldr's `CExtractSettingsPage extractPage(..)` -> `__make_0`) has moved since;
        # C++ constructs in place. Where it sits NOW is where its procs must find it.
        "        self.m_psp.lParam = self as *mut Self as _;",
        "        atl_rust::win::create_property_page_from(&self.m_psp) as HPROPSHEETPAGE",
        "    }",
        "    /// A page is not a modal dialog: the C++ `EndDialog` is `return FALSE`.",
        "    pub unsafe fn EndDialog(&mut self, code: INT_PTR) -> BOOL {",
        "        let _ = code; 0",
        "    }",
        "    pub unsafe fn SetModified(&mut self, changed: BOOL) {",
        f"        atl_rust::win::property_page_set_modified(self.{base}.m_hWnd as _, changed != 0)",
        "    }",
        "    pub unsafe fn SetWizardButtons(&mut self, flags: DWORD) {",
        "        // PSM_SETWIZBUTTONS",
        f"        PostMessageW(GetParent(self.{base}.m_hWnd), 0x0470, 0, flags as _);",
        "    }",
        "}",
        f"impl atl_rust::win::PropertyPage for {cls.name} {{",
    ]
    for name, (hook, params, args, ret) in _PROPERTY_PAGE_HOOKS.items():
        if not cls.method(name):
            continue
        # Safe trait methods (atl_rust's defaults do nothing unsafe); the class's translated
        # handler is called in the override's own `unsafe` block.
        sig = f"    fn {hook}(&mut self{params})"
        call = f"self.{_handler(cls, name, 1 if args else 0)}({args})"
        if ret is None:
            lines.append(f"{sig} {{ unsafe {{ {call}; }} }}")
        else:
            lines.append(f"{sig} -> {ret} {{ unsafe {{ {call} as {ret} }} }}")
    return lines


# An external ATL template base whose data atl_rust lays out.
_ATL_RUST_BASES = {
    "CAtlExeModuleT": "atl_rust::exe::CAtlExeModule",
    # atlcom.h's COM object roots: the reference count, and CComCoClass's empty base.
    "CComObjectRootEx": "atl_rust::com::CComObjectRootEx",
    "CComCoClass": "atl_rust::com::CComCoClass",
}
_ATL_COM_ROOTS = ("CComObjectRootEx", "CComCoClass")

_REPO = Path(__file__).resolve().parents[3]


def _exe_module_base(cls: ClassModel) -> int | None:
    """The index of a `CAtlExeModuleT<T>` base, if the class derives from one."""
    for i, b in enumerate(cls.bases):
        if _template_name(b.name) == "CAtlExeModuleT":
            return i
    return None


# atlbase.h `CAtlExeModuleT<T>` overridable -> (atl_rust::exe::ExeModule method, parameters,
# arguments, the call's rendering of its result). `{}` is the call.
_EXE_MODULE_HOOKS = {
    "ParseCommandLine": (
        "parse_command_line",
        "&mut self, cmd_line: *const u16, ret_code: *mut i32",
        "cmd_line as _, ret_code as _",
        "-> bool { ({}) as i32 != 0 }",
    ),
    "Run": ("run", "&mut self, show: i32", "show as _", "-> i32 { {} as i32 }"),
    "PreMessageLoop": (
        "pre_message_loop",
        "&mut self, show: i32",
        "show as _",
        "-> i32 { {} as i32 }",
    ),
    "RunMessageLoop": ("run_message_loop", "&mut self", "", "{ {}; }"),
    "PostMessageLoop": ("post_message_loop", "&mut self", "", "-> i32 { {} as i32 }"),
    "InitializeCom": ("initialize_com", "", "", "-> i32 where Self: Sized { {} as i32 }"),
    "UninitializeCom": ("uninitialize_com", "", "", "where Self: Sized { {}; }"),
}


def _render_exe_module_glue(cls: ClassModel, model: ModuleModel) -> str:
    """`CAtlExeModuleT<T>`: its `WinMain` and class-object members on the class, and the
    class's overrides as an `ExeModule` impl. atl_rust has no COM object map, so a module that
    declares one cannot take this glue: its class objects would silently never register."""
    files = {c.file for c in model.classes.values() if not c.external}
    for f in sorted(files):
        p = _REPO / f
        text = p.read_text("latin-1") if p.is_file() else ""
        if re.search(r"\b(OBJECT_ENTRY\w*|BEGIN_OBJECT_MAP)\b", text):
            raise CppAppError(
                f"{cls.qualified}: {f} declares a COM object map, which atl_rust::exe does not "
                "register; port the object map first"
            )
    n, base = cls.name, f"__base{_exe_module_base(cls)}"
    lines = [
        f"impl {n} {{",
        "    /// `CAtlExeModuleT::WinMain(nShowCmd)`.",
        "    pub unsafe fn WinMain(&mut self, show: c_int) -> c_int {",
        f"        if self.{base}.m_dwMainThreadID == 0 {{",
        "            // The C++ base constructor's GetCurrentThreadId(): a global module is built",
        "            // on the thread that then runs WinMain, so this is the same thread.",
        f"            self.{base} = atl_rust::exe::CAtlExeModule::new();",
        "        }",
        "        atl_rust::exe::win_main(self as *mut Self, show as i32) as c_int",
        "    }",
        "    pub unsafe fn RegisterClassObjects(&mut self, ctx: DWORD, flags: DWORD) -> HRESULT {",
        "        let _ = (ctx, flags); atl_rust::exe::register_class_objects() as HRESULT",
        "    }",
        "    pub unsafe fn RevokeClassObjects(&mut self) -> HRESULT {",
        "        atl_rust::exe::revoke_class_objects() as HRESULT",
        "    }",
        "}",
        f"impl atl_rust::exe::ExeModule for {n} {{",
    ]
    own = {m.rust_name for m in cls.methods if m.kind == "method"}
    lines[1:-2] = _drop_hidden_glue(lines[1:-2], own)
    for name, (hook, params, args, body) in _EXE_MODULE_HOOKS.items():
        ms = cls.method(name)
        if not ms:
            continue
        recv = "Self::" if ms[0].static else "self."
        call = f"{recv}{_handler(cls, name, args.count(' as _'))}({args})"
        lines.append(f"    unsafe fn {hook}({params}) {body.replace('{}', call)}")
    lines.append("}")
    return "\n".join(lines)


def _object_macro_literal(name: str, cls: ClassModel) -> str:
    """`DECLARE_WND_CLASS_EX(NSCBANDCLASSNAME, ..)` (shdocvw's CNSCBand): the macro args are
    kept as written, so a class name spelled through an object-like `#define` in the class's
    own header resolves to the wide literal it names. Anything else comes back unchanged."""
    ident = name.strip()
    if not re.fullmatch(r"[A-Za-z_]\w*", ident) or ident in ("NULL",):
        return name
    p = _REPO / cls.file
    text = p.read_text("latin-1") if p.is_file() else ""
    m = re.search(
        rf'^[ \t]*#[ \t]*define[ \t]+{re.escape(ident)}[ \t]+(L"(?:[^"\\\n]|\\.)*")'
        r"[ \t]*(?://[^\n]*|/\*.*?\*/[ \t]*)?$",
        text,
        re.M,
    )
    return m.group(1) if m else name


def _wnd_class_info(cls: ClassModel) -> list[str]:
    """DECLARE_WND_CLASS_EX(name, style, bkgnd) / DECLARE_WND_CLASS(name) as a static."""
    args = cls.wnd_class
    n = cls.name
    if args:
        name = args[0]
        style = args[1] if len(args) > 1 else "CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS"
        bkgnd = args[2] if len(args) > 2 else "COLOR_WINDOW"
    else:
        name, style, bkgnd = f'L"ATL:{n}"', "CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS", "COLOR_WINDOW"
    name = _object_macro_literal(name, cls)
    m = re.fullmatch(r'L"((?:[^"\\]|\\.)*)"', name.strip())
    if m is None:
        if name.strip() not in ("NULL", "0"):
            raise CppAppError(f"{cls.qualified}: window class name {name} is not a wide literal")
        # A NULL name: ATL generates "ATL:<address>"; a fixed per-class name serves the same
        # purpose (one registration per class) without the address.
        literal = f"ATL:{n}"
    else:
        literal = m.group(1)
    text = literal.encode().decode("unicode_escape") + "\0"
    units = ", ".join(str(ord(c)) for c in text)
    return [
        f"pub static {n}__CLASS_NAME: [u16; {len(text)}] = [{units}];",
        f"pub static {n}__WND_CLASS: atl_rust::win::WndClassInfo = atl_rust::win::WndClassInfo {{",
        f"    class_name: {n}__CLASS_NAME.as_ptr(),",
        f"    style: ({style}) as u32,",
        f"    background_color: ({bkgnd}) as i32,",
        "};",
    ]


def _nested_names(
    ty: str, cls: ClassModel, island_names: frozenset[str], own: frozenset[str] = frozenset()
) -> str:
    """A type named bare inside its class (`FN_Shutdown` in CImageDx::SHARED) is the
    island's `CImageDx_FN_Shutdown`: bindgen spells a nested name Outer_Inner. Innermost
    enclosing scope first, as C++ lookup goes; a name the island has bare is left alone.
    A class cpp_classes.rs renders itself (`own`) is never the island's: ToolsModel's
    `VirtualBrush m_fgBrush` became bindgen's method-less `ToolsModel_VirtualBrush`."""
    scopes = cls.qualified.split("::")
    prefixes = ["_".join(scopes[:k]) for k in range(len(scopes), 0, -1)]

    def fix(m: re.Match) -> str:
        w = m.group(0)
        if w in island_names or w in own:
            return w
        return next((f"{p}_{w}" for p in prefixes if f"{p}_{w}" in island_names), w)

    return re.sub(r"\b[A-Za-z_]\w*\b", fix, ty)


def _drop_hidden_glue(lines: list[str], own: set[str]) -> list[str]:
    """Remove each `pub unsafe fn NAME(` glue method (with its preceding /// lines) whose
    NAME the class declares itself."""
    out: list[str] = []
    skip = False
    for ln in lines:
        m = re.match(r"\s*pub unsafe fn (\w+)\(", ln)
        if m:
            skip = m.group(1) in own
            if skip:
                while out and out[-1].lstrip().startswith("///"):
                    out.pop()
        if not skip:
            out.append(ln)
        elif ln.rstrip() == "    }":
            skip = False
    return out


@dataclass
class AtlWindow:
    """Where a class's ATL window template is: which one, the field path to its CWindow
    subobject, and (CWindowImpl) its window-traits argument."""

    template: str
    path: str
    traits: str | None = None


_ATL_WINDOW_TEMPLATES = ("CWindowImpl", "CDialogImpl", "CPropertyPageImpl")


def _template_args(name: str) -> list[str]:
    if "<" not in name:
        return []
    return [a.strip() for a in _split(name[name.index("<") + 1 : name.rindex(">")]) if a.strip()]


def atl_window(cls: ClassModel, h: Hierarchy) -> AtlWindow | None:
    """The ATL window template `cls` IS (CRTP: `CWindowImpl<cls, ..>`), found among its bases
    or, through a template instance, deeper: rapps' `CAppInfoDisplay :
    CUiWindow<CWindowImpl<CAppInfoDisplay>>` is the window, at `__base0.__base2`, while the
    instance `CUiWindow_CWindowImpl_CAppInfoDisplay` is not one (its CRTP argument is the
    derived class, whose message map ATL calls)."""

    def to_cwindow(name: str, seen: frozenset[str] = frozenset()) -> str | None:
        if name == "CWindow":
            return ""
        c = h.by_short.get(name)
        if c is None or name in seen:
            return None
        for i, b in enumerate(c.bases):
            sub = to_cwindow(atl_base_alias(b.name), seen | {name})
            if sub is not None:
                return f"__base{i}" + (f".{sub}" if sub else "")
        return None

    def search(c: ClassModel, prefix: str) -> AtlWindow | None:
        for i, b in enumerate(c.bases):
            t = _template_name(b.name)
            if t not in _ATL_WINDOW_TEMPLATES:
                continue
            args = _template_args(b.name)
            if args and short(args[0]) != cls.name:
                continue
            sub = to_cwindow(atl_base_alias(b.name))
            if sub is None:
                raise CppAppError(f"{cls.qualified}: {b.name} reaches no CWindow")
            traits = args[2] if t == "CWindowImpl" and len(args) > 2 else None
            return AtlWindow(t, f"{prefix}__base{i}" + (f".{sub}" if sub else ""), traits)
        for i, b in h.module_bases(c):
            r = search(b, f"{prefix}__base{i}.")
            if r is not None:
                return r
        return None

    return search(cls, "")


# atlwin.h window traits -> (dwStyle, dwExStyle) that `T::GetWndStyle(0)` /
# `GetWndExStyle(0)` substitute for a zero style. CWindowImpl's default is CControlWinTraits.
_WIN_TRAITS = {
    "CControlWinTraits": ("WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS", "0"),
    "CFrameWinTraits": (
        "WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS",
        "WS_EX_APPWINDOW | WS_EX_WINDOWEDGE",
    ),
    "CMDIChildWinTraits": (
        "WS_OVERLAPPEDWINDOW | WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS",
        "WS_EX_MDICHILD",
    ),
}

_START_WINDOW_PROC = """/// ATL `CWindowImplBaseT::StartWindowProc`, which a module's own
/// `GetWndClassInfo()` names as its class's window procedure. ATL's is the thunk's
/// entry; atl_rust routes the object by window property instead and registers its own
/// procedure in its place
/// (`atl_rust::win::create_window_info`), so this one is never the class's procedure.
pub unsafe extern "system" fn StartWindowProc(
    hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, w, l)
}
"""


def _render_process_window_message(cls: ClassModel, h: Hierarchy) -> list[str]:
    """The `MessageMap` body: from BEGIN_MSG_MAP, or the class's hand-written
    `ProcessWindowMessage` (rapps' CUiSplitPanel, CAppInfoDisplay), which IS the map."""
    if cls.msg_map is not None:
        return _render_msg_map(cls, h)
    own = cls.method("ProcessWindowMessage")
    if not own:
        raise CppAppError(
            f"{cls.qualified}: an ATL window with neither BEGIN_MSG_MAP nor ProcessWindowMessage"
        )
    return [
        "        let mut r: LRESULT = 0;",
        f"        let handled = self.{own[0].rust_name}(hwnd as _, msg as _, w as _, l as _, "
        "&mut r, map_id as _) != 0;",
        "        *result = r as isize;",
        "        handled",
    ]


def _render_atl_glue(cls: ClassModel, h: Hierarchy, model: ModuleModel, win: AtlWindow) -> str:
    n, t = cls.name, win.template
    base = win.path
    lines = [
        f"impl core::ops::Deref for {n} {{ type Target = CWindow; "
        f"fn deref(&self) -> &CWindow {{ &self.{base} }} }}",
        f"impl core::ops::DerefMut for {n} {{ "
        f"fn deref_mut(&mut self) -> &mut CWindow {{ &mut self.{base} }} }}",
        f"impl atl_rust::win::MessageMap for {n} {{",
        "    unsafe fn process_window_message(&mut self, hwnd: atl_rust::win::HWND, msg: u32, "
        "w: usize, l: isize, result: &mut isize, map_id: u32) -> bool {",
        *_render_process_window_message(cls, h),
        "    }",
        "    unsafe fn hwnd_slot(&mut self) -> *mut atl_rust::win::HWND {",
        f"        core::ptr::addr_of_mut!(self.{base}.m_hWnd) as *mut atl_rust::win::HWND",
        "    }",
    ]
    if cls.method("OnFinalMessage"):
        lines.append(
            "    fn on_final_message(&mut self, hwnd: atl_rust::win::HWND) "
            f"{{ unsafe {{ self.{_handler(cls, 'OnFinalMessage', 1)}(hwnd as _) }} }}"
        )
    own_proc = any(m.name == "GetWindowProc" and not m.static for m in cls.methods)
    if own_proc:
        # ATL's StartWindowProc asks the virtual GetWindowProc() once and thunks to it with
        # `this` in the HWND slot; atl_rust asks here and calls it the same way. Before it
        # runs, the superclass procedure is put where ATL keeps it.
        # The trait methods are safe (atl_rust's defaults do nothing unsafe); the override's
        # translated calls are its own `unsafe` block.
        lines += [
            "    fn get_window_proc(&mut self) -> Option<atl_rust::win::WndProc> {",
            "        unsafe {",
            f"            if self.{ATL_WINDOW_STATE_FIELD}.m_pfnSuperWindowProc.is_none() {{",
            f"                self.{ATL_WINDOW_STATE_FIELD}.m_pfnSuperWindowProc = "
            f"core::mem::transmute(atl_rust::win::super_window_proc(self.{base}.m_hWnd as _));",
            "            }",
            "            core::mem::transmute(self.GetWindowProc())",
            "        }",
            "    }",
        ]
    lines.append("}")
    lines.append(f"impl {n} {{")
    glue_start = len(lines)
    words = _model_words(model) if own_proc else frozenset()
    if "ProcessWindowMessage" in words and not cls.method("ProcessWindowMessage"):
        # BEGIN_MSG_MAP's dispatcher, called BY NAME from the class's own procedure.
        lines += [
            "    /// BEGIN_MSG_MAP's `ProcessWindowMessage`, as the class's own procedure "
            "calls it.",
            "    pub unsafe fn ProcessWindowMessage(&mut self, hwnd: HWND, msg: UINT, w: WPARAM, "
            "l: LPARAM, result: *mut LRESULT, map_id: DWORD) -> BOOL {",
            "        let mut r: isize = 0;",
            "        let handled = atl_rust::win::MessageMap::process_window_message("
            "self, hwnd as _, "
            "msg as u32, w as usize, l as isize, &mut r, map_id as u32);",
            "        *result = r as LRESULT;",
            "        handled as BOOL",
            "    }",
        ]
    if "OnFinalMessage" in words and not cls.method("OnFinalMessage"):
        lines += [
            "    /// ATL's virtual `OnFinalMessage`, which the class does not override: a no-op.",
            "    pub unsafe fn OnFinalMessage(&mut self, _hwnd: HWND) {}",
        ]
    lines.append(
        "    /// ATL `DefWindowProc(uMsg, wParam, lParam)`: the superclass procedure, else the "
        "default."
    )
    lines.append(
        "    pub unsafe fn DefWindowProc(&mut self, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {"
    )
    lines.append(
        f"        atl_rust::win::def_window_proc(self.{base}.m_hWnd as _, msg as u32, "
        "w as usize, l as isize) as LRESULT"
    )
    lines.append("    }")
    # The same member as the C++ may spell it (winuser.h maps DefWindowProc to the W name).
    lines.append(
        "    pub unsafe fn DefWindowProcW(&mut self, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT "
        "{ self.DefWindowProc(msg, w, l) }"
    )
    for k, v in cls.constants:
        lines.append(f"    pub const {k}: i32 = {v};")
    if t == "CWindowImpl":
        traits = _template_name(win.traits) if win.traits else "CControlWinTraits"
        if traits in _WIN_TRAITS:
            style, ex_style = _WIN_TRAITS[traits]
        elif traits == "CWinTraits" and len(_template_args(win.traits or "")) == 2:
            style, ex_style = _template_args(win.traits or "")
        elif traits in model.win_traits:
            style, ex_style = model.win_traits[traits]
        else:
            raise CppAppError(f"{cls.qualified}: window traits {win.traits}")
        params = (
            "parent: HWND, rect: *mut RECT, name: LPCWSTR, style: DWORD, ex_style: DWORD, "
            "menu_or_id: impl atl_rust::win::MenuOrId"
        )
        lines.append(
            "    /// ATL `CWindowImpl::Create(hWndParent, rect, szWindowName, dwStyle, dwExStyle, "
            f"MenuOrID)`; a zero style is {traits}'s (`T::GetWndStyle`). Named as the C++ "
            "qualifies it, since a class's own `Create` hides it."
        )
        lines.append(f"    pub unsafe fn CWindowImpl_Create(&mut self, {params}) -> HWND {{")
        lines.append(
            f"        let style = if style == 0 {{ ({style}) as DWORD }} else {{ style }};"
        )
        lines.append(
            f"        let ex_style = if ex_style == 0 {{ ({ex_style}) as DWORD }} "
            "else { ex_style };"
        )
        if cls.method("GetWndClassInfo"):
            # The class registers its own CWndClassInfo (icon, menu, cursor), as ATL's
            # CWindowImpl::Create does through T::GetWndClassInfo().Register().
            lines.append(
                "        atl_rust::win::create_window_info(self as *mut Self, "
                "atl_rust::win::class_info_ptr(Self::GetWndClassInfo() as *mut _), parent as _, "
                "rect as *const i32, name as *const u16, style as u32, ex_style as u32, "
                "menu_or_id.menu_or_id()) as HWND"
            )
        else:
            lines.append(
                "        atl_rust::win::create_window("
                f"self as *mut Self, &{n}__WND_CLASS, parent as _, "
                "rect as *const i32, name as *const u16, style as u32, ex_style as u32, "
                "menu_or_id.menu_or_id()) as HWND"
            )
        lines.append("    }")
        lines.append(f"    pub unsafe fn Create(&mut self, {params}) -> HWND {{")
        lines.append(
            "        self.CWindowImpl_Create(parent, rect, name, style, ex_style, menu_or_id)"
        )
        lines.append("    }")
        lines.append("    pub unsafe fn SubclassWindow(&mut self, hwnd: HWND) -> BOOL {")
        lines.append("        atl_rust::win::subclass_window(self as *mut Self, hwnd as _) as BOOL")
        lines.append("    }")
        if not cls.method("UnsubclassWindow"):
            # `UnsubclassWindow(BOOL bForce = FALSE)`: the default, which is every call in the
            # tree (shellbars' CISFBand::OnDestroy). A forcing caller fails to compile.
            lines.append("    pub unsafe fn UnsubclassWindow(&mut self) -> HWND {")
            lines.append(
                "        atl_rust::win::unsubclass_window(self as *mut Self, false) as HWND"
            )
            lines.append("    }")
    elif t == "CPropertyPageImpl":
        idd = dict(cls.constants).get("IDD")
        if idd is None:
            raise CppAppError(
                f"{cls.qualified}: a CPropertyPageImpl without `enum {{ IDD = ... }}`"
            )
        lines.extend(_property_page_glue(cls, str(idd), base))
    else:
        idd = dict(cls.constants).get("IDD")
        if idd is None:
            raise CppAppError(f"{cls.qualified}: a CDialogImpl without `enum {{ IDD = ... }}`")
        lines.append("    /// ATL `CDialogImpl::DoModal(hWndParent, dwInitParam)`.")
        lines.append(
            "    pub unsafe fn DoModal(&mut self, parent: HWND, init: LPARAM) -> INT_PTR {"
        )
        lines.append(
            f"        atl_rust::win::do_modal(self as *mut Self, {idd}, parent as _, "
            "init as isize) as INT_PTR"
        )
        lines.append("    }")
        lines.append("    pub unsafe fn Create(&mut self, parent: HWND, init: LPARAM) -> HWND {")
        lines.append(
            "        let _ = init; atl_rust::win::create_dialog("
            f"self as *mut Self, {idd}, parent as _) as HWND"
        )
        lines.append("    }")
        lines.append("    pub unsafe fn EndDialog(&mut self, code: INT_PTR) -> BOOL {")
        lines.append(f"        EndDialog(self.{base}.m_hWnd, code as _)")
        lines.append("    }")
    # C++ name hiding: a class that declares its own `Create(HWND)` (CTextEditWindow) hides
    # every inherited Create, so the glue of that name is not rendered (E0592 otherwise).
    own = {m.rust_name for m in cls.methods if m.kind == "method"}
    own |= h.hand_methods.get(n, set())
    lines[glue_start:] = _drop_hidden_glue(lines[glue_start:], own)
    lines.append("}")
    if t == "CWindowImpl" and not cls.method("GetWndClassInfo"):
        lines.extend(_wnd_class_info(cls))
    return "\n".join(lines)


# atlcom.h's connection points, laid out by atl_rust::connpt. `IConnectionPointContainerImpl<T>`
# is the IConnectionPointContainer vptr and no data; each `IConnectionPointImpl<T, piid, CDV>`
# is a vptr and the sink array. Their vtables depend on T (AddRef/Release are the object's,
# GetConnectionPointContainer is its QueryInterface) and on piid, so each class gets one per
# base, every slot a thunk into atl_rust::connpt.
_CONNPT_CONTAINER = "IConnectionPointContainerImpl"
#: A connection point template -> the atl_rust::connpt function its Advise is.
_CONNPT_POINTS = {
    "IConnectionPointImpl": "cp_advise",
    # browseui's newatlinterfaces.h: IConnectionPointImpl with only Advise overridden (the
    # sink is asked for IDispatch). Hand-ported once as connpt::cp_advise_dispatch.
    "MyIConnectionPointImpl": "cp_advise_dispatch",
}
#: Module templates over IConnectionPointImpl that atl_rust ports by hand: the header that
#: must define them and the only methods they may declare (anything else is unported code).
_CONNPT_MODULE_POINTS = {"MyIConnectionPointImpl": ("newatlinterfaces.h", frozenset({"Advise"}))}
_CP_SLOTS = (
    "QueryInterface",
    "AddRef",
    "Release",
    "GetConnectionInterface",
    "GetConnectionPointContainer",
    "Advise",
    "Unadvise",
    "EnumConnections",
)
_CPC_SLOTS = ("QueryInterface", "AddRef", "Release", "EnumConnectionPoints", "FindConnectionPoint")


def _connpt_iid(arg: str) -> str:
    """`&DIID_DWebBrowserEvents2` (a template's `const IID *` argument) -> the IID's name."""
    return arg.strip().lstrip("&").strip().split("::")[-1]


def _connpt_container(cls: ClassModel) -> int | None:
    return next(
        (i for i, b in enumerate(cls.bases) if _template_name(b.name) == _CONNPT_CONTAINER), None
    )


def _connpt_points(cls: ClassModel) -> list[tuple[int, str, str]]:
    """(base index, the point's IID name, its Advise in atl_rust::connpt) per point base."""
    out = []
    for i, b in enumerate(cls.bases):
        t = _template_name(b.name)
        if t not in _CONNPT_POINTS:
            continue
        args = cpp_templates._split_args(b.name[b.name.index("<") + 1 : b.name.rindex(">")])
        if len(args) < 2:
            raise CppAppError(f"{cls.qualified}: {b.name}: no piid argument")
        if len(args) > 2 and short(args[2]) != "CComDynamicUnkArray":
            raise CppAppError(
                f"{cls.qualified}: {b.name}: only CComDynamicUnkArray sinks are ported"
            )
        out.append((i, _connpt_iid(args[1]), _CONNPT_POINTS[t]))
    return out


def fold_connpt_templates(model: ModuleModel) -> list[str]:
    """A module template over IConnectionPointImpl (browseui's MyIConnectionPointImpl) is an
    external connection point base whose overrides atl_rust ports by hand: each class deriving
    an instance takes `MyIConnectionPointImpl<T, piid, CDV>` as its base, and the instance's
    class (whose Advise would otherwise be bought) leaves the model. Anything the registry
    does not describe -- another template, an extra method or field -- is refused: it would
    be unported behaviour. Returns the instances folded."""
    folded: set[str] = set()
    for q, c in list(model.classes.items()):
        if c.external or not any(_template_name(b.name) in _CONNPT_POINTS for b in c.bases):
            continue
        if c.template is None or c.template not in _CONNPT_MODULE_POINTS:
            if _template_name(c.name) in _CONNPT_POINTS or c.template is not None:
                raise CppAppError(
                    f"{q} derives a connection point and is a module template atl_rust does "
                    "not port; hand-port its overrides into atl_rust::connpt and register it "
                    "in cpp_app._CONNPT_MODULE_POINTS"
                )
            continue
        header, methods = _CONNPT_MODULE_POINTS[c.template]
        extra = sorted({m.name for m in c.methods if m.kind == "method"} - methods)
        if not c.file.endswith(header) or extra or any(not f.static for f in c.fields):
            raise CppAppError(
                f"{q}: {c.template} is not the {header} template atl_rust::connpt ports"
                + (f" (it declares {', '.join(extra)})" if extra else "")
            )
        args = ", ".join(a for _, a in c.template_args)
        spelled = f"{c.template}<{args}>"
        for other in model.classes.values():
            for b in other.bases:
                if b.name == q or short(b.name) == c.name:
                    b.name = spelled
        del model.classes[q]
        folded.add(c.name)
    return sorted(folded)


def _connpt_tables(cls: ClassModel, h: Hierarchy) -> tuple[list[str], list[str]]:
    """The class's connection point vtables (one per point base, and the container's over
    its BEGIN_CONNECTION_POINT_MAP) and the lines installing them."""
    points = _connpt_points(cls)
    cpc = _connpt_container(cls)
    if not points and cpc is None:
        return [], []
    n = cls.name
    if cls.com_map is None:
        raise CppAppError(f"{cls.qualified}: connection points, but no COM map (no IUnknown)")
    for iface, want in (("IConnectionPoint", _CP_SLOTS), ("IConnectionPointContainer", _CPC_SLOTS)):
        got = tuple(sl.name for sl in h.com.get(iface, []))
        if got != want:
            raise CppAppError(
                f"{cls.qualified}: the island's {iface}Vtbl is {list(got) or 'missing'}, "
                f"not ocidl.idl's {list(want)}"
            )
    lines: list[str] = []
    install: list[str] = []

    def table(iface: str, prefix: str, bodies: dict[str, str]) -> None:
        entries = []
        for sl in h.com[iface]:
            sig = ", ".join([f"This: *mut {iface}", *(f"{a}: {t}" for a, t in sl.params)])
            ret = f" -> {sl.ret}" if sl.ret else ""
            args = [a for a, _ in sl.params]
            fn = f"{prefix}_{sl.name}"
            lines.append(
                f'unsafe extern "system" fn {fn}({sig}){ret} {{ {bodies[sl.name].format(*args)} }}'
            )
            entries.append(f"{sl.name}: Some({fn})" if sl.optional else f"{sl.name}: {fn}")
        lines.append(
            f"pub static {prefix}_VTBL: {iface}Vtbl = {iface}Vtbl {{ {', '.join(entries)} }};"
        )

    for k, piid, advise in points:
        if advise == "cp_advise_dispatch" and not any(
            _template_name(b.name) == "CComObjectRootEx"
            and re.search(
                r"<\s*(?:ATL::)?(?:CComMultiThreadModelNoCS|CComSingleThreadModel)\s*>", b.name
            )
            for b in cls.bases
        ):
            # MyIConnectionPointImpl::Advise brackets the Add with pThis->Lock()/Unlock(),
            # a no-op only for those roots; a real critical section is not ported.
            raise CppAppError(
                f"{cls.qualified}: {cls.bases[k].name} locks the object, and only a NoCS / "
                "single-threaded CComObjectRootEx (whose Lock is a no-op) is ported"
            )
        obj = f"(*{_down(n, f'__base{k}.', 'This')})"
        cp = "This as *mut atl_rust::connpt::IConnectionPointImpl"
        iid = f"core::ptr::addr_of!({piid}) as *const c_void"
        adv = (
            f"atl_rust::connpt::cp_advise({cp}, {iid}, {{0}} as *mut c_void, {{1}} as *mut u32)"
            if advise == "cp_advise"
            else f"atl_rust::connpt::{advise}({cp}, {{0}} as *mut c_void, {{1}} as *mut u32)"
        )
        lines.append(f"// {cls.bases[k].name}: {piid}'s connection point")
        table(
            "IConnectionPoint",
            f"{n}__cp{k}",
            {
                "QueryInterface": f"atl_rust::connpt::cp_loc_query_interface({cp}, "
                "{0} as *const c_void, {1} as *mut *mut c_void) as _",
                "AddRef": f"{obj}.AddRef()",
                "Release": f"{obj}.Release()",
                "GetConnectionInterface": "atl_rust::connpt::cp_get_connection_interface("
                f"{iid}, {{0}} as *mut c_void) as _",
                # `static_cast<T *>(this)->QueryInterface(IID_IConnectionPointContainer, ..)`
                "GetConnectionPointContainer": f"{obj}.QueryInterface(atl_rust::connpt::"
                "IID_ICONNECTIONPOINTCONTAINER.as_ptr() as _, {0} as _)",
                "Advise": adv + " as _",
                "Unadvise": f"atl_rust::connpt::cp_unadvise({cp}, {{0}} as u32) as _",
                "EnumConnections": f"atl_rust::connpt::cp_enum_connections({cp}, "
                "{0} as *mut *mut c_void) as _",
            },
        )
        install.append(
            f"        (*this).__base{k}.__vtbl = &{n}__cp{k}_VTBL as *const IConnectionPointVtbl"
            " as *const c_void;"
        )
    if cpc is None:
        if cls.conn_map:
            raise CppAppError(f"{cls.qualified}: a connection point map, but no container")
        return lines, install
    if cls.conn_map is None:
        raise CppAppError(
            f"{cls.qualified}: IConnectionPointContainerImpl without BEGIN_CONNECTION_POINT_MAP"
        )
    by_iid = {piid: k for k, piid, _ in points}
    offs = []
    for e in cls.conn_map:
        k = by_iid.get(_connpt_iid(e))
        if k is None:
            raise CppAppError(
                f"{cls.qualified}: CONNECTION_POINT_ENTRY({e}) names no IConnectionPointImpl base"
            )
        # offsetofclass(_ICPLocator<&iid>, T) - offsetofclass(IConnectionPointContainerImpl<T>, T)
        offs.append(
            f"core::mem::offset_of!({n}, __base{k}) as isize - "
            f"core::mem::offset_of!({n}, __base{cpc}) as isize"
        )
    lines.append(f"/// BEGIN_CONNECTION_POINT_MAP({n}): each point's offset from the container.")
    lines.append(
        f"pub const {n}__CONNMAP: [atl_rust::connpt::ConnMapEntry; {len(offs)}] = "
        f"[{', '.join(offs)}];"
    )
    obj = f"(*{_down(n, f'__base{cpc}.', 'This')})"
    table(
        "IConnectionPointContainer",
        f"{n}__cpc",
        {
            "QueryInterface": f"{obj}.QueryInterface({{0}} as _, {{1}} as _)",
            "AddRef": f"{obj}.AddRef()",
            "Release": f"{obj}.Release()",
            "EnumConnectionPoints": "atl_rust::connpt::cpc_enum_connection_points(This as *mut "
            f"c_void, &{n}__CONNMAP, {{0}} as *mut *mut c_void) as _",
            "FindConnectionPoint": "atl_rust::connpt::cpc_find_connection_point(This as *mut "
            f"c_void, &{n}__CONNMAP, {{0}} as *const c_void, {{1}} as *mut *mut c_void) as _",
        },
    )
    install.append(
        f"        (*this).__base{cpc}.lpVtbl = &{n}__cpc_VTBL as *const "
        "IConnectionPointContainerVtbl as *mut IConnectionPointContainerVtbl;"
    )
    return lines, install


def _external_base(name: str, model: ModuleModel | None = None) -> str:
    """A base class the module does not define. ATL's window templates never get here (they
    alias to the module's CWindow); what does is a plain C struct from the SDK --
    `BITMAPINFOEX : BITMAPINFO` -- which is embedded by value as the island lays it out. A
    zero-size placeholder here would shift every field after it, silently."""
    if _template_name(name) in _ATL_RUST_BASES:
        return _ATL_RUST_BASES[_template_name(name)]
    if _template_name(name) == _CONNPT_CONTAINER:
        return "IConnectionPointContainer"  # no data: the interface's vptr alone
    if _template_name(name) in _CONNPT_POINTS:
        return "atl_rust::connpt::IConnectionPointImpl"
    if "<" in name:
        tb = cpp_templates.template_base(name, lambda a: rust_type(a, model) if model else a)
        if tb is not None:
            return tb.rust_type
        if _ATL_OWNING.match(name.strip()) and model is not None:
            # An atl_rust generic (`CLocalPtr<T> : CHeapPtr<T, CLocalAllocator>`): the same
            # layout a field of that type gets.
            return rust_type(name, model)
        raise CppAppError(f"external template base {name} has no Rust layout; port it first")
    return name.split("::")[-1].strip()


def _is_reference(c_type: str) -> bool:
    """`T &` / `const T &`, or the SDK's reference typedefs (REFGUID, REFIID, REFCLSID, ...)."""
    t = c_type.strip()
    return t.endswith("&") or re.fullmatch(r"(?:const\s+)?REF[A-Z]+", t) is not None


_ZERO_INIT = re.compile(
    r"(?:NULL|nullptr|FALSE|false|0+[uUlL]*|0[xX]0+[uUlL]*|\{\s*(?:NULL|nullptr|0)?\s*\})"
)


def island_enum_constants(island: str) -> dict[str, str]:
    """C enum constants as bindgen spells them, by their C name: `pub const
    _SM_EVENT_CLASS_SmEventRequest: _SM_EVENT_CLASS = 1;` is `SmEventRequest`. A C name two
    enums' constants share (impossible in one C scope, but islands span headers) is left out."""
    out: dict[str, str] = {}
    dup: set[str] = set()
    for m in re.finditer(r"^pub const (\w+): (\w+) = ", island, re.M):
        full, ty = m.groups()
        if not full.startswith(ty + "_") or len(full) == len(ty) + 1:
            continue
        name = full[len(ty) + 1 :]
        if name in out and out[name] != full:
            dup.add(name)
        out[name] = full
    for name in dup:
        del out[name]
    return out


def island_struct_fields(island: str) -> dict[str, list[str]]:
    """Each island struct's field names, in declaration order."""
    out: dict[str, list[str]] = {}
    for m in re.finditer(r"^pub struct (\w+) \{\n(.*?)^\}", island, re.M | re.S):
        out.setdefault(m.group(1), re.findall(r"^\s*pub (\w+):", m.group(2), re.M))
    for alias, target in re.findall(r"^pub type (\w+) = (\w+);", island, re.M):
        if target in out:
            out.setdefault(alias, out[target])
    return out


def island_anon_holders(island: str) -> frozenset[str]:
    """Island structs with a field of a bindgen anonymous type (`n1: tagVARIANT__bindgen_ty_1`),
    aliases included. C's brace elision initializes the union's FIRST member's first field
    from a positional value; zipping it onto the union field itself does not compile
    (shdocvw's `static VARIANT s_vaEmpty = { VT_EMPTY };`, E0605)."""
    out: set[str] = set()
    for m in re.finditer(r"^pub struct (\w+) \{\n(.*?)^\}", island, re.M | re.S):
        if re.search(r"^\s*pub \w+: \w*__bindgen_ty_\d+", m.group(2), re.M):
            out.add(m.group(1))
    for alias, target in re.findall(r"^pub type (\w+) = (\w+);", island, re.M):
        if target in out:
            out.add(alias)
    return frozenset(out)


@functools.cache
def _module_object_macros(module_dir: str) -> dict[str, str | None]:
    """`NAME -> expansion` for the module's own object-like `#define`s whose expansion is ONE
    identifier or integer literal; None for a name defined two different ways."""
    out: dict[str, str | None] = {}
    d = _SDK_INCLUDE.parents[1] / module_dir
    for f in sorted([*d.glob("*.cpp"), *d.glob("*.h"), *d.glob("*.hpp")]):
        for m in re.finditer(
            r"(?m)^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)[ \t]+"
            r"([A-Za-z_]\w*|0[xX][0-9A-Fa-f]+|\d+)[ \t]*$",
            f.read_text(errors="replace"),
        ):
            prev = out.get(m.group(1), m.group(2))
            out[m.group(1)] = m.group(2) if prev == m.group(2) else None
    return out


def _module_macro_alias(v: str, cls: ClassModel | None) -> str | None:
    if cls is None or not cls.file or not re.fullmatch(r"[A-Za-z_]\w*", v):
        return None
    return _module_object_macros(str(Path(cls.file).parent)).get(v)


def _static_element(
    v: str, cls=None, model: ModuleModel | None = None, consts: dict[str, str] | None = None
) -> str | None:
    """One element of a brace-list initializer, typed by the field it lands in (`as _`).

    In a module class's static (`cls`), also: a string literal (`"RootHubOn"` for a PCSTR),
    a member function's address (`&C::OnRootHubOn` -> `Some(C::OnRootHubOn)`), and another
    static member's (`&Resetting` -> its `C__Resetting`) -- smengine.h's state tables."""
    v = v.strip()
    # Zero in any spelling is the all-zero value, never `0 as _`: an integer cannot be cast to a
    # member-function pointer (`Option<unsafe fn ..>`), and smengine's states write the absent
    # Entry as a bare `0`/NULL.
    if v in ("NULL", "nullptr", "FALSE", "false") or _ZERO_INIT.fullmatch(v):
        return "unsafe { core::mem::zeroed() }"
    if cls is not None and model is not None:
        lit = re.fullmatch(r'"((?:[^"\\\n]|\\.)*)"', v)
        if lit is not None:
            return f'c"{lit.group(1)}".as_ptr() as _'
        ref = re.fullmatch(r"&\s*(?:([A-Za-z_]\w*)::)?([A-Za-z_]\w*)", v)
        if ref is not None:
            owner = model.classes.get(ref.group(1)) if ref.group(1) else cls
            owner = owner or next(
                (c for c in model.classes.values() if c.name == ref.group(1)), None
            )
            if owner is None and ref.group(1):
                # A file-scope class ALIAS: usbhub3's state tables are written against
                # `typedef HubMachine M;` (`&M::OnAwaitingAddDevice`).
                owner = model.classes.get(_class_alias(ref.group(1), model, cls) or "")
            if owner is not None and owner.method(ref.group(2)):
                return f"Some({short(owner.name)}::{ref.group(2)})"
            if owner is not None and any(f.static and f.name == ref.group(2) for f in owner.fields):
                return f"(&raw const {short(owner.name)}__{ref.group(2)}) as _"
            return None
        # A static member ARRAY named bare decays to its first element's address: usbhub3's
        # states carry `ResetDiscards` (`static const HubEvent ResetDiscards[];`).
        if re.fullmatch(r"[A-Za-z_]\w*", v) and any(
            f.static and f.name == v and "[" in f.c_type for f in cls.fields
        ):
            return f"(&raw const {short(cls.name)}__{v}) as _"
        # ...and so does a module GLOBAL array (portsm.cpp's file-static `IdleRequests[]`),
        # rendered under its own name.
        if re.fullmatch(r"[A-Za-z_]\w*", v) and any(
            g.name == v and "[" in g.c_type for g in model.globals
        ):
            return f"(&raw const {v}) as _"
    # An OR of flag constants (`SM_STATE_TAKES_REQUESTS | PSM_STATE_IDLE`, usbhub3's port
    # states): the operands as written, one cast. Mixed operand types are a compile error
    # that names them, never a silent value.
    parts = [x.strip() for x in v.split("|")]
    if len(parts) > 1 and all(
        re.fullmatch(r"[A-Z_][A-Z0-9_]*|0[xX][0-9A-Fa-f]+|\d+", x) for x in parts
    ):
        return f"({' | '.join(parts)}) as _"
    # A module enum's constant, scoped (`HubEvent::ResetRequested`) or not: cppapp renders
    # its members as `Enum_Member` consts (ucx01000's `CrEvent_ControllerLost`).
    e = re.fullmatch(r"([A-Za-z_]\w*)::([A-Za-z_]\w*)", v)
    if e is not None and model is not None:
        named = enum_member(e.group(1), e.group(2), model)
        if named is not None:
            return f"{named} as _"
    m = re.fullmatch(r"\(?\s*(-?)\s*(0[xX][0-9A-Fa-f]+|\d+)[uUlL]*\s*\)?", v)
    if m is not None:
        return f"({m.group(1)}{m.group(2)}i64) as _"
    alias = _module_macro_alias(v, cls)
    if alias is not None:
        # The module's own `#define HSM_PASSIVE SM_STATE_NEEDS_PASSIVE` (usbhub3's hubsm.cpp),
        # #undef'd at the end of its TU, so no constant of that name exists anywhere: the
        # expansion is what the C compiled.
        return _static_element(alias, cls, model, consts)
    if re.fullmatch(r"[A-Z_][A-Z0-9_]*", v):  # an SDK constant (CW_USEDEFAULT): the island's
        return f"{v} as _"
    # A C enum constant (smengine's `SmEventRequest`): bindgen names it after its enum's tag,
    # `_SM_EVENT_CLASS_SmEventRequest`. Only an unambiguous island constant; anything else
    # stays unrenderable and is refused by the caller.
    if consts and re.fullmatch(r"[A-Za-z_]\w*", v) and v in consts:
        return f"{consts[v]} as _"
    return None


def _class_alias(name: str, model: ModuleModel, cls=None) -> str | None:
    """`typedef HubMachine M;` among the module's file-scope typedefs: the class `M` names.
    Each .cpp may alias a different class to the same short name, so the class whose static
    is being initialized wins; otherwise only an unambiguous alias is taken."""
    targets = set()
    for _file, text in model.typedefs:
        m = re.fullmatch(
            r"\s*typedef\s+(?:class\s+|struct\s+)?([A-Za-z_]\w*)\s+"
            + re.escape(name)
            + r"\s*;?\s*",
            text,
        )
        if m is not None and m.group(1) in model.classes:
            targets.add(m.group(1))
    if cls is not None and cls.name in targets:
        return cls.name
    return targets.pop() if len(targets) == 1 else None


def _static_member_init(
    cls,
    f,
    ty: str,
    model: ModuleModel,
    fields: dict[str, list[str]] | None = None,
    consts: dict[str, str] | None = None,
) -> str:
    """A static data member's value before any code runs: its definition's initializer
    (`DWORD TLS::s_dwTlsIndex = (DWORD)-1;`), rendered as a Rust constant. Zero-like and
    absent initializers are the zeroed storage C++ also starts from. Anything else this
    cannot render is refused: a static silently left at zero is a wrong value nobody sees."""
    v = (f.default_init or "").strip()
    if not v or _ZERO_INIT.fullmatch(v):
        return "unsafe { core::mem::zeroed() }"
    if v in ("TRUE", "true"):
        return "true" if ty == "bool" else "1"
    # `static_cast<USHORT>(DsmEvent::TimerFired)` (usbhub3's SmTimerEventId): the operand,
    # rendered as an element, then cast to the static's type.
    sc = re.fullmatch(r"static_cast\s*<[^<>]+>\s*\((.*)\)", v, re.S)
    if sc is not None:
        inner = _static_element(sc.group(1), cls, model, consts)
        if inner is not None and inner.endswith(" as _"):
            return f"({inner[: -len(' as _')]}) as {ty}"
    m = re.fullmatch(
        r"(?:\(\s*([A-Za-z_][\w ]*?)\s*\))?\s*\(?\s*(-?)\s*(0[xX][0-9A-Fa-f]+|\d+)[uUlL]*\s*\)?", v
    )
    if m is not None:
        cast, neg, num = m.groups()
        lit = f"({neg}{num}i64)"
        if cast is not None and " ".join(cast.split()) != " ".join(f.c_type.split()):
            lit = f"({lit} as {rust_type(cast, model)})"  # `(BYTE)-1` is 0xFF in any field
        return f"{lit} as {ty}"
    folded = _fold_int_constant(v)
    if folded is not None:
        return f"({folded:#x}i64) as {ty}"
    # A named constant (`static const USHORT SmTimerEventId = SM_NO_EVENT;`, smengine.h): the
    # name, cast. If neither the island nor the module's ported macros define it, that is a
    # compile error naming it -- never a silently zeroed static.
    n = re.fullmatch(r"(?:\(\s*([A-Za-z_][\w ]*?)\s*\))?\s*\(?\s*([A-Za-z_]\w*)\s*\)?", v)
    if n is not None and n.group(2) not in ("NULL", "nullptr", "FALSE", "false"):
        return f"({n.group(2)}) as {ty}"
    # `RECT CWindow::rcDefault = { CW_USEDEFAULT, CW_USEDEFAULT, 0, 0 };` -- a brace list for
    # an island struct, as a named literal. rapps and cleanmgr shipped this static zeroed
    # before the refusal below existed.
    b = re.fullmatch(r"\{(.*)\}", v, re.S)
    arr = re.fullmatch(r"\[(.+); .+ as usize\]", ty)
    if b is not None and arr is not None:
        # `const SM_EVENT_INFO EventInfo[8] = { { "ControllerLost", SmEventRequest, FALSE }, ..}`
        elem_ty = arr.group(1)
        items = [e for e in _brace_items(b.group(1))]
        rendered = [
            _struct_literal(cls, elem_ty, e, model, fields, consts)
            if e.strip().startswith("{")
            # An array of scalars (usbhub3's `HubEvent ResetDiscards[]`): each element alone.
            else _static_element(e, cls, model, consts)
            for e in items
        ]
        whole = [r for r in rendered if r is not None]
        if len(whole) == len(rendered):
            return "[" + ", ".join(whole) + "]"
    if b is not None:
        lit = _struct_literal(cls, ty, v, model, fields, consts)
        if lit is not None:
            return lit
    raise CppAppError(
        f"{cls.qualified}::{f.name} = {v}: a static member initializer this cannot render "
        "(cpp_app._static_member_init); extend it rather than leave the static zeroed"
    )


_CHAR_LIT = re.compile(r"'(\\?.)'")


def _fold_int_constant(v: str) -> int | None:
    """An integer constant expression of literals (char literals too) and integer operators,
    folded as C does in `int`: internettoolbar.h's `ITBARSTATE::SIG = ('R' << 0) | ('O' << 8)
    | ('S' << 16) | (('i' ^ 't' ^ 'b') << 24)`. None for anything else (names, casts, calls):
    those are not this function's to guess."""
    esc = {"\\n": 10, "\\t": 9, "\\0": 0, "\\\\": 92, "\\'": 39}
    text = _CHAR_LIT.sub(lambda m: str(esc.get(m.group(1), ord(m.group(1)[-1]))), v)
    text = re.sub(r"\b(0[xX][0-9A-Fa-f]+|\d+)[uUlL]*\b", r"\1", text)
    if not re.fullmatch(r"[\s0-9a-fA-FxX()|^&~+\-*<>]+", text) or re.search(
        r"[a-fA-F]", re.sub(r"0[xX][0-9A-Fa-f]+", "", text)
    ):
        return None
    try:
        val = eval(compile(text, "<const>", "eval"), {"__builtins__": {}}, {})
    except (SyntaxError, TypeError, ValueError):
        return None
    if not isinstance(val, int) or not -(2**63) <= val < 2**64:
        return None
    return val


def _brace_items(text: str) -> list[str]:
    """Top-level comma-separated items of a brace list's inside (nested braces, parens and
    string literals kept whole); a trailing comma adds nothing."""
    out, depth, cur, quote = [], 0, [], False
    i = 0
    while i < len(text):
        ch = text[i]
        if quote:
            cur.append(ch)
            if ch == "\\" and i + 1 < len(text):
                cur.append(text[i + 1])
                i += 1
            elif ch == '"':
                quote = False
        elif ch == '"':
            quote = True
            cur.append(ch)
        elif ch in "{(":
            depth += 1
            cur.append(ch)
        elif ch in "})":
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


def _struct_literal(
    cls, ty: str, v: str, model: ModuleModel, fields, consts: dict[str, str] | None = None
) -> str | None:
    """`{ a, b }` as `Ty { f0: a, f1: b, rest: zeroed }` -- an island struct by its bindgen
    field names, or a module class by its own. C zero-fills the members a brace list leaves
    out (smengine's states omit `Discards`)."""
    b = re.fullmatch(r"\{(.*)\}", v.strip(), re.S)
    if b is None:
        return None
    names = (fields or {}).get(ty)
    adj: list[str] = []
    if not names:
        mod = model.classes.get(ty) or next(
            (c for c in model.classes.values() if short(c.name) == ty), None
        )
        names = [f.name for f in mod.fields if not f.static] if mod is not None else None
        if mod is not None and any(f.bits is not None for f in mod.fields):
            return None  # a bit-field is no struct-literal member (`_bitfield_N` holds it)
        # A member-function pointer's second word (`_is_member_fn_ptr`): zero, a non-virtual
        # member's this-adjustment.
        adj = [
            f"__{f.name}_adj: 0"
            for f in (mod.fields if mod is not None else [])
            if not f.static and _is_member_fn_ptr(f.c_type, model)
        ]
    if not names:
        return None
    rendered = [_static_element(e, cls, model, consts) for e in _brace_items(b.group(1))]
    if len(rendered) > len(names) or None in rendered:
        return None
    rendered += ["unsafe { core::mem::zeroed() }"] * (len(names) - len(rendered))
    body = ", ".join([*(f"{n}: {r}" for n, r in zip(names, rendered, strict=True)), *adj])
    return f"{ty} {{ {body} }}"


_DEFINE_GUID_RE = re.compile(
    r"DEFINE_GUID\s*\(\s*(\w+)\s*,((?:\s*(?:0[xX][0-9a-fA-F]+|\d+)[uUlL]*\s*,){10}"
    r"\s*(?:0[xX][0-9a-fA-F]+|\d+)[uUlL]*)\s*\)\s*$"
)
_OBJECT_ENTRY_RE = re.compile(r"\b(OBJECT_ENTRY\w*)\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)")


def object_map(g) -> list[tuple[str, str]] | None:
    """`BEGIN_OBJECT_MAP(x) OBJECT_ENTRY(clsid, class) .. END_OBJECT_MAP()`: its entries, or
    None when `g` is not an object map."""
    if "_ATL_OBJMAP_ENTRY" not in g.c_type or not g.init or "BEGIN_OBJECT_MAP" not in g.init:
        return None
    entries = []
    # zipfldr: `//OBJECT_ENTRY(CLSID_ZipFolderDropHandler, CZipFolderDropHandler) // FIXME`
    # named a class the module never defines.
    for m in _OBJECT_ENTRY_RE.finditer(_strip_c_comments(g.init)):
        if m.group(1) != "OBJECT_ENTRY":
            raise CppAppError(f"{g.name}: {m.group(1)}({m.group(2)}, {m.group(3)}) is not ported")
        entries.append((m.group(2), m.group(3)))
    return entries


def _extern_class_glue(cls: str, ext: dict, model: ModuleModel) -> list[str]:
    """An object-map row for a class another crate implements: its `_CreatorClass` is that
    crate's exported creator, and its UpdateRegistry this module's (the REGISTRY resource is
    this DLL's, and so is the atl_rust registrar that reads it). A creator exported as
    `(riid, ppv)` (shellbars' RSHELL_CBandSiteMenu_CreateInstance) is a NOT_AGGREGATABLE
    class's: the row refuses an outer unknown first, as CComFailCreator does."""
    sym, arity, declares = ext["symbol"], ext["arity"], ext.get("declares", {})
    agg = "DECLARE_AGGREGATABLE" in declares
    if arity == 2 and agg:
        raise CppAppError(f"{cls}: DECLARE_AGGREGATABLE, but {sym} takes no outer unknown")
    if arity == 3:
        decl = f"fn {sym}(pv: *mut c_void, riid: *const c_void, ppv: *mut *mut c_void) -> i32;"
        body = f"{sym}(pv, riid, ppv)"
    elif arity == 2:
        decl = f"fn {sym}(riid: *const c_void, ppv: *mut *mut c_void) -> i32;"
        body = (
            "if ppv.is_null() { return atl_rust::com::E_POINTER; } "
            "*ppv = core::ptr::null_mut(); "
            "if !pv.is_null() { return atl_rust::dll::CLASS_E_NOAGGREGATION; } "
            f"{sym}(riid, ppv)"
        )
    else:
        raise CppAppError(f"{cls}: {sym} takes {arity} parameters; a creator takes 2 or 3")
    out = [
        f"// {cls}: implemented by {ext.get('crate', 'another crate')}, linked into this module.",
        f'extern "system" {{ {decl} }}',
        f"/// `{cls}::_CreatorClass::CreateInstance`, from the crate that implements {cls}.",
        f'pub unsafe extern "system" fn {cls}__extern_creator(pv: *mut c_void, riid: *const '
        f"c_void, ppv: *mut *mut c_void) -> i32 {{ {body} }}",
    ]
    reg = declares.get("DECLARE_REGISTRY_RESOURCEID")
    if reg is not None:
        rid = model.defines.get(reg, reg)
        out.append(
            f'unsafe extern "system" fn {cls}__UpdateRegistry_thunk(b: i32) -> i32 {{ '
            f"atl_rust::dll::update_registry_from_resource(({rid}) as u32, b, "
            "core::ptr::null()) as i32 }"
        )
    elif "DECLARE_NO_REGISTRY" in declares:
        out.append(f'unsafe extern "system" fn {cls}__UpdateRegistry_thunk(_b: i32) -> i32 {{ 0 }}')
    else:
        raise CppAppError(f"{cls}: an extern object-map class needs a DECLARE_*REGISTRY*")
    return out


def fold_extern_classes(model: ModuleModel, spec: dict[str, dict]) -> list[str]:
    """Object-map classes another crate implements (`port cppapp --extern-class`): browseui's
    map names CBandSite/CBandSiteMenu/CISFBand (shellbars-rust) and CFindFolder/CSearchBar
    (shellfind-rust), whose headers it includes but whose bodies are not its TUs. Rendered
    here, each would be a second layout and a second purchase of its inline bodies. Every
    class and free function of those headers' directories leaves the model (the other crate
    owns them); each mapped class keeps only what its row needs (`model.extern_classes`), and
    `ShellObjectCreator<X>(riid, ppv)` in a body becomes X's creator. A remaining class or
    body that still names a dropped class is refused: it would need the other crate's
    layout. `spec` is class -> {"symbol", "arity", "crate"}. Returns the classes dropped."""
    if not spec:
        return []
    by_short = {c.name: (q, c) for q, c in model.classes.items()}
    unknown = sorted(set(spec) - set(by_short) - set(model.extern_classes))
    if unknown:
        raise CppAppError(f"--extern-class: {', '.join(unknown)} is not a class of the module")
    dirs = {str(Path(by_short[c][1].file).parent) + "/" for c in spec if c in by_short}
    for c, ext in spec.items():
        if c in by_short:
            model.extern_classes[c] = {**ext, "declares": dict(by_short[c][1].atl_declares)}
    dropped = sorted(
        q for q, c in model.classes.items() if not c.external and c.file.startswith(tuple(dirs))
    )
    names = {model.classes[q].name for q in dropped}
    for q in dropped:
        del model.classes[q]
    model.functions = [f for f in model.functions if not f.file.startswith(tuple(dirs))]
    creator = re.compile(r"\bShellObjectCreator\s*<\s*(\w+)\s*>\s*\(")

    def rewrite(text: str) -> str:
        return creator.sub(
            lambda m: (
                f"{m.group(1)}__extern_creator(NULL, "
                if m.group(1) in model.extern_classes
                else m.group(0)
            ),
            text,
        )

    bodies: list[tuple[str, Method | FreeFunc]] = [
        (f"{c.name}::{m.name}", m) for c in model.classes.values() for m in c.methods
    ]
    bodies += [(f.name, f) for f in model.functions]
    word = re.compile(rf"\b(?:{'|'.join(map(re.escape, sorted(names)))})\b") if names else None
    for where, b in bodies:
        if b.lowered:
            b.lowered = rewrite(b.lowered)
            hit = word.search(re.sub(r"//[^\n]*", "", b.lowered)) if word else None
            if hit:
                raise CppAppError(
                    f"{where} names {hit.group(0)}, which another crate implements "
                    "(--extern-class); only its object-map row and ShellObjectCreator reach it"
                )
    for c in model.classes.values():
        for t in [b.name for b in c.bases] + [f.c_type for f in c.fields]:
            hit = word.search(t) if word else None
            if hit:
                raise CppAppError(
                    f"{c.qualified} embeds {hit.group(0)}, which another crate implements"
                )
    return dropped


def export_creators(model: ModuleModel, classes: list[str]) -> list[str]:
    """`<X>_CreatorClass_CreateInstance`, exported for a host crate's object map
    (fold_extern_classes on the other side): X's ATL creator, aggregating or not as X
    declares. shellfind's CFindFolder/CSearchBar are created by browseui's map."""
    by_name = {c.name: c for c in model.classes.values()}
    out = []
    for n in classes:
        cls = by_name.get(n)
        if cls is None or cls.com_map is None:
            raise CppAppError(f"--export-creator {n}: not a COM class of the module")
        fn = "agg_creator" if "DECLARE_AGGREGATABLE" in cls.atl_declares else "creator"
        out += [
            f"/// `{n}::_CreatorClass::CreateInstance`, for the object map of the DLL that links",
            "/// this crate (its `--extern-class` row).",
            "#[no_mangle]",
            f'pub unsafe extern "system" fn {n}_CreatorClass_CreateInstance(pv: *mut c_void, '
            f"riid: *const c_void, ppv: *mut *mut c_void) -> i32 {{ "
            f"atl_rust::dll::{fn}::<{n}>(pv, riid, ppv) }}",
        ]
    return out


def object_map_classes(model: ModuleModel) -> set[str]:
    return {c for g in model.globals for _, c in (object_map(g) or [])}


def atl_module_static(g, model: ModuleModel) -> str | None:
    """The ATL in-process server's file-scope statics, rendered here rather than translated:
    a `DEFINE_GUID` CLSID, the `CComModule` global (atl_rust::dll, const-constructed), and
    the object map, whose entries name the generated `UpdateRegistry` thunk and
    `atl_rust::dll::creator::<T>`."""
    t = " ".join(g.c_type.split())
    if g.init and re.fullmatch(r"(?:const )?(?:GUID|CLSID|IID)", t):
        m = _DEFINE_GUID_RE.search(g.init.strip())
        if m is None or m.group(1) != g.name:
            return None
        v = [x.strip().rstrip("uUlL") for x in m.group(2).split(",")]
        return (
            f"pub static {g.name}: GUID = GUID {{ Data1: {v[0]}, Data2: {v[1]}, Data3: {v[2]}, "
            f"Data4: [{', '.join(v[3:])}] }};"
        )
    if short(t) == "CComModule":
        return (
            f"pub static mut {g.name}: atl_rust::dll::CComModule = "
            "atl_rust::dll::CComModule::new();"
        )
    entries = object_map(g)
    if entries is None:
        if "_ATL_OBJMAP_ENTRY" in t:
            # OBJECT_ENTRY_AUTO's `__objMap_X`: a linker-section map atl_rust does not walk.
            raise CppAppError(f"{g.name}: OBJECT_ENTRY_AUTO is not ported (atl_rust::dll)")
        return None
    by_name = {c.name: c for c in model.classes.values()}
    central = [
        cls
        for _, cls in entries
        if cls in by_name
        and "DECLARE_CENTRAL_INSTANCE_NOT_AGGREGATABLE" in by_name[cls].atl_declares
    ]

    def creator_of(cls: str) -> str:
        if cls in model.extern_classes:
            return f"{cls}__extern_creator"
        if cls in central:
            return f"{cls}__central_creator"
        if "DECLARE_AGGREGATABLE" in by_name[cls].atl_declares:
            return f"atl_rust::dll::agg_creator::<{cls}>"
        return f"atl_rust::dll::creator::<{cls}>"

    missing = [c for _, c in entries if c not in by_name and c not in model.extern_classes]
    if missing:
        raise CppAppError(
            f"{g.name}: OBJECT_ENTRY names {', '.join(missing)}, which the module neither "
            "defines nor maps to another crate (`port cppapp --extern-class`)"
        )
    externs = [
        line
        for _, cls in entries
        if cls in model.extern_classes
        for line in _extern_class_glue(cls, model.extern_classes[cls], model)
    ]

    rows = [
        f"    atl_rust::dll::ObjMapEntry::new(core::ptr::addr_of!({clsid}) as *const c_void, "
        f"{cls}__UpdateRegistry_thunk, {creator_of(cls)}),"
        for clsid, cls in entries
    ]
    # shellutils.h's DECLARE_CENTRAL_INSTANCE_NOT_AGGREGATABLE: one instance per process
    # (netshell's CLanStatus, which explorer's tray and the folder must share). The plain
    # creator made a fresh, empty object per request.
    centrals = [
        line
        for cls in central
        for line in (
            f"static {cls}__CENTRAL: core::sync::atomic::AtomicPtr<c_void> = "
            "core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());",
            f'unsafe extern "system" fn {cls}__central_creator(pv: *mut c_void, riid: *const '
            "c_void, ppv: *mut *mut c_void) -> i32 { "
            f"atl_rust::dll::central_creator::<{cls}>(&{cls}__CENTRAL, pv, riid, ppv) }}",
        )
    ]
    return "\n".join(
        [
            *centrals,
            *externs,
            f"/// BEGIN_OBJECT_MAP({g.name}): what `CComModule::Init` is given.",
            f"pub static {g.name}: [atl_rust::dll::ObjMapEntry; {len(entries) + 1}] = [",
            *rows,
            "    atl_rust::dll::ObjMapEntry::END,",
            "];",
        ]
    )


_STDCALL_MARKERS = re.compile(r"\b(?:WINAPI|STDMETHODCALLTYPE|CALLBACK|APIENTRY|NTAPI|__stdcall)\b")


def _fn_pointer_value(v: str, model: ModuleModel) -> str | None:
    """A table entry naming one of the module's functions, as the `Option<fn>` bindgen gives
    a function-pointer member: `Some(name)`; `(name) as _` cannot cast a fn item to it.
    stobject's `{VOLUME_SERVICE_FLAG, Volume_Init, .., Volume_Message}`: a C++ REFERENCE
    parameter (`LRESULT &lResult`) is `&mut` in the Rust function and `*mut` in bindgen's
    pointer type, the same ABI, so that one goes through a transmute (C++ checked the
    types match)."""
    name = v.strip().removeprefix("&").strip()
    fn = next((f for f in model.functions if f.name == name), None)
    if fn is None or "(" not in fn.signature:
        return None
    sig = fn.signature
    start = sig.index("(", sig.index(name) if name in sig else 0)
    depth, end = 0, len(sig)
    for i in range(start, len(sig)):
        depth += (sig[i] == "(") - (sig[i] == ")")
        if depth == 0:
            end = i
            break
    params = [p for p in _split(sig[start + 1 : end]) if p.strip() and p.strip() != "void"]
    if not any("&" in p for p in params):
        return f"Some({name})"
    abi = "system" if _STDCALL_MARKERS.search(sig[:start]) else "C"
    holes = ", ".join("_" for _ in params)
    return (
        f'Some(unsafe {{ core::mem::transmute({name} as unsafe extern "{abi}" fn({holes}) -> _) }})'
    )


def aggregate_static(g, h: Hierarchy, model: ModuleModel) -> str | None:
    """The text zipper (_aggregate_static_text) where it can; clang's own layout of the
    initializer (_init_tree_static) where it cannot: nested braces, a macro-built table."""
    if getattr(g, "per_tu", False):
        return None  # one name, several file-local objects: each TU renders its own
    return _aggregate_static_text(g, h, model) or _init_tree_static(g, model)


def _aggregate_static_text(g, h: Hierarchy, model: ModuleModel) -> str | None:
    """A module struct (or array of them) with a brace initializer, as a Rust static:
    positional C values zipped with the struct's DECLARED field order. The model, given
    `{ID_FREESEL, TOOL_FREESEL}`, invented the field names (`nCommand`, `nTool` for `id`,
    `tool`). None when the initializer is not plain enough to zip here (strings, nesting
    deeper than one struct, a class with constructors or bases): the model gets it."""
    if not g.init or not g.init.lstrip().startswith("{"):
        return None
    # zipfldr's g_ColumnDefs ends with two commented-out rows (`// IDS_COL_METHOD, ... },`),
    # which split as rows of their own: the table went to the model, which invented every
    # field name.
    init = _strip_c_comments(g.init)
    t = " ".join(g.c_type.split())
    const = t.startswith("const ")
    t = t.removeprefix("const ").strip()
    # `static const struct FOLDERCOLUMN {..} g_Columns[] = {..}` (cabview) records its type
    # with the elaborated keyword, which hid the table from this and handed it to the model,
    # which invented every field name.
    t = re.sub(r"^(?:struct|class)\s+", "", t)
    arr = re.fullmatch(r"(\w+)\s*\[(\d*)\]", t)
    tname = arr.group(1) if arr else t
    cls = h.by_short.get(tname)
    if cls is None and tname in h.island_anon:
        return None  # clang's own layout of it (_init_tree_static) reaches the union member
    if cls is None and tname in h.island_fields:
        # A struct the ISLAND lays out (netshell's `typedef struct { .. } shvheader;` in its
        # own header, which the model never sees as a class): its declared field order is
        # bindgen's, the types are unknown here, so the table is `static mut` below.
        cls = ClassModel(tname, tname, "struct", "")
        cls.fields = [Field(name, "*") for name in h.island_fields[tname]]
    if cls is None or cls.bases or any(m.kind == "ctor" for m in cls.methods):
        return None
    fields = [f for f in cls.fields if not f.static]
    if any(f.bits is not None for f in fields):
        return None  # positional values are per BIT there, not per storage member
    # A wide literal field (`{ HKEY_CLASSES_ROOT, L"HKEY_CLASSES_ROOT" }`, ntobjshex's
    # RootKeys) is its own static [u16; N], NUL included, and the field its pointer. Any
    # other quote (a narrow string, a char) is still left to the model.
    wides: list[str] = []
    wide_lit = re.compile(r'L"((?:[^"\\]|\\.)*)"')

    def wide_value(v: str) -> str | None:
        m = wide_lit.fullmatch(v.strip())
        units = _wide_units(m.group(1)) if m else None
        if units is None:
            return None
        name = f"{g.name.upper()}__W{len(wides)}"
        vals = ", ".join(str(u) for u in [*units, 0])
        wides.append(f"static {name}: [u16; {len(units) + 1}] = [{vals}];")
        return f"{name}.as_ptr()"

    rest = wide_lit.sub("", init)
    if '"' in rest or "'" in rest:
        return None
    arrays = {
        x.name: int(m.group(1))
        for x in model.globals
        if (m := re.fullmatch(r"[^\[]*\[(\d+)\]", x.c_type.strip()))
    }
    scalars = {
        x.name: re.sub(r"\b(?:const|volatile|struct|class|union)\b", " ", x.c_type).strip()
        for x in model.globals
        if "[" not in x.c_type and not x.per_tu
    }

    def split(text: str) -> list[str]:  # top-level commas; braces nest too
        out, depth, cur = [], 0, []
        for ch in text:
            depth += (ch in "({[") - (ch in ")}]")
            if ch == "," and depth == 0:
                out.append("".join(cur))
                cur = []
            else:
                cur.append(ch)
        return [*out, "".join(cur)]

    def one(text: str) -> str | None:
        text = text.strip()
        sg = re.fullmatch(r"\{\s*STATICGUIDOF\s*\(\s*(\w+)\s*\)\s*\}", text)
        if sg is not None and [f.name for f in fields] == ["Data1", "Data2", "Data3", "Data4"]:
            return _static_guid(sg.group(1))
        if not (text.startswith("{") and text.endswith("}")):
            return None
        vals = [v.strip() for v in split(text[1:-1]) if v.strip()]
        if len(vals) > len(fields) or any("{" in v for v in vals):
            return None

        def _scalar_text(v: str) -> str:
            return _c_scalar(_strip_ns(v, model), model)

        parts = [
            f"{_ident(f.name)}: {dv}"
            if (dv := _types_in(_data_static_value(v, arrays, f.c_type, scalars), model))
            is not None
            else f"{_ident(f.name)}: {wv} as _"
            if (wv := wide_value(v)) is not None
            else f"{_ident(f.name)}: {fn_value}"
            if (fn_value := _fn_pointer_value(v, model)) is not None
            # A REFERENCE member (`REFGUID m_guid;`, msctfime's MODEBIAS) is laid out as a
            # pointer and binds to its initializer's object: the address, never a cast of
            # the value (`GUID as *const GUID` does not even compile).
            else f"{_ident(f.name)}: core::ptr::addr_of!({_strip_ns(v, model)}) as _"
            if _is_reference(f.c_type)
            # A GUID member initialized from a DEFINE_GUID constant (shellfind's
            # g_pidlBrowseDir.Cls = CLSID_FindFolder): the header's value, since a static
            # cannot read the extern GUID static (E0080).
            else f"{_ident(f.name)}: {gl}"
            if (gl := guid_literal(v.strip())) is not None
            else f"{_ident(f.name)}: core::ptr::addr_of!({_strip_ns(a.group(1), model)}) as _"
            if (a := re.fullmatch(r"&\s*(\w+)", v))
            else f"{_ident(f.name)}: ({_c_sizeof(_scalar_text(v), model)}) as _"
            for f, v in zip(fields, vals, strict=False)
        ]
        if len(vals) < len(fields) or any(
            not f.static and _is_member_fn_ptr(f.c_type, model) for f in fields
        ):
            parts.append("..unsafe { core::mem::zeroed() }")
        return f"{cls.name} {{ {', '.join(parts)} }}"

    body = init.strip()
    # A `static` must be Sync, and a raw pointer is not: cabview's const g_Columns holds
    # `const GUID *pkg` (E0277). C's const table is never written, so `static mut` is exact.
    # A pointer TYPEDEF too: browseui's `static const PREFIX_INFO s_prefixes[]` holds an
    # `LPCWSTR psz` and rendered as a plain `static` (E0277, `*const u16` is not Sync).
    mut = (
        ""
        if const
        and not any(
            "*" in f.c_type
            or re.sub(r"\b(?:const|volatile)\b", "", f.c_type).strip() in h.island_ptr_types
            for f in fields
        )
        else "mut "
    )
    if arr:
        items = [v for v in split(body[1:-1]) if v.strip()]
        rendered = [one(v) for v in items]
        if any(r is None for r in rendered):
            return None
        n = arr.group(2) or str(len(rendered))
        lines = ",\n    ".join(r for r in rendered if r)
        table = f"pub static {mut}{g.name}: [{cls.name}; {n}] = [\n    {lines},\n];"
        return "\n".join([*wides, table])
    single = one(body)
    if single is None:
        return None
    return "\n".join([*wides, f"pub static {mut}{g.name}: {cls.name} = {single};"])


def _strip_c_comments(text: str) -> str:
    """`//` and `/* */` comments removed, string and character literals left intact."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c in "\"'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            out.append(text[i : j + 1])
            i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


_C_ESCAPES = {"n": 10, "t": 9, "r": 13, "0": 0, "a": 7, "b": 8, "f": 12, "v": 11}


def _wide_units(body: str) -> list[int] | None:
    """A wide literal's body as UTF-16 code units, C escapes decoded; None for an escape
    this does not know (the model gets the global instead)."""
    out: list[int] = []
    i = 0
    while i < len(body):
        c = body[i]
        if c != "\\":
            out.extend(
                int.from_bytes(c.encode("utf-16-le")[k : k + 2], "little")
                for k in range(0, len(c.encode("utf-16-le")), 2)
            )
            i += 1
            continue
        nxt = body[i + 1 : i + 2]
        if nxt in ("\\", '"', "'", "?"):
            out.append(ord(nxt))
            i += 2
        elif nxt == "x":
            m = re.match(r"[0-9A-Fa-f]+", body[i + 2 :])
            if m is None:
                return None
            out.append(int(m.group(0), 16) & 0xFFFF)
            i += 2 + m.end()
        elif nxt in "1234567":
            m = re.match(r"[0-7]{1,3}", body[i + 1 :])
            out.append(int(m.group(0), 8))  # type: ignore[union-attr]
            i += 1 + m.end()  # type: ignore[union-attr]
        elif nxt in _C_ESCAPES:
            out.append(_C_ESCAPES[nxt])
            i += 2
        else:
            return None
    return out


def wide_string_static(g) -> str | None:
    """`const WCHAR UsageString[] = L"..";` as a static `[u16; N]`, units and NUL padding
    exactly as the C array holds them. A wide literal needs no model, and a header-only
    unit holding nothing else is one translate refuses."""
    t = " ".join(g.c_type.split())
    m = re.fullmatch(r"(const )?(?:WCHAR|wchar_t)\s*\[(\d*)\]", t)
    if m is None or not g.init:
        return None
    lit = re.fullmatch(r'L"((?:[^"\\]|\\.)*)"', g.init.strip(), re.S)
    units = _wide_units(lit.group(1)) if lit else None
    if units is None:
        return None
    n = int(m.group(2)) if m.group(2) else len(units) + 1
    if len(units) > n:
        return None
    vals = ", ".join(str(u) for u in [*units, *([0] * (n - len(units)))])
    return f"pub static {'' if m.group(1) else 'mut '}{g.name}: [u16; {n}] = [{vals}];"


_WIDE_PTR_TYPES = r"(?:LPCWSTR|PCWSTR|LPWSTR|PWSTR|(?:const )?(?:WCHAR|wchar_t) \*)"


def wide_pointer_table(g) -> str | None:
    """`const LPCWSTR RegistryTypeNames[] = { L"REG_NONE", .. };` (ntobjshex): each literal
    its own NUL-terminated `[u16; N]`, the table their pointers. Left to the model, five of
    twelve sizes came back miscounted."""
    t = " ".join(g.c_type.split())
    m = re.fullmatch(rf"(?:const )?({_WIDE_PTR_TYPES})(?: const)?\s*\[(\d*)\]", t)
    if m is None or not g.init or not g.init.strip().startswith("{"):
        return None
    body = g.init.strip()[1:-1]
    items = [v.strip() for v in re.split(r",(?=(?:[^\"]*\"[^\"]*\")*[^\"]*$)", body) if v.strip()]
    lines, ptrs = [], []
    for i, v in enumerate(items):
        if v in ("0", "NULL", "nullptr"):  # ObjectTypeNames ends `.., L"Port", 0`
            ptrs.append("core::ptr::null_mut()")
            continue
        lit = re.fullmatch(r'L"((?:[^"\\]|\\.)*)"', v)
        units = _wide_units(lit.group(1)) if lit else None
        if units is None:
            return None
        name = f"{g.name.upper()}__W{i}"
        vals = ", ".join(str(u) for u in [*units, 0])
        lines.append(f"static {name}: [u16; {len(units) + 1}] = [{vals}];")
        ptrs.append(f"{name}.as_ptr() as _")
    n = int(m.group(2)) if m.group(2) else len(ptrs)
    if len(ptrs) > n:
        return None
    ptrs += ["core::ptr::null_mut()"] * (n - len(ptrs))
    # A raw-pointer static is not Sync; C's const table is never written, so `static mut`.
    # acppage's `const WCHAR* g_AllowedExtensions[]` named its element `WCHAR *`, which is no
    # Rust type; a pointer spelling is `*const WCHAR`, an LPCWSTR-style typedef is itself.
    elem = m.group(1).replace("const ", "").strip()
    if elem.endswith("*"):
        elem = f"*const {elem[:-1].strip()}"
    lines.append(f"pub static mut {g.name}: [{elem}; {n}] = [{', '.join(ptrs)}];")
    return "\n".join(lines)


def _render_globals(model: ModuleModel, h: Hierarchy) -> str:
    """Module globals of CLASS type, zeroed until `__cxx_global_init` constructs them."""
    out = []
    for g in model.globals:
        wide = wide_string_static(g) or wide_pointer_table(g)
        if wide is not None:
            out.append(wide)
            continue
        atl = atl_module_static(g, model)
        if atl is not None:
            # A GUID `port data` already stores is the island's extern, not a second
            # definition: portcls's copy of IID_IIrpTarget shadowed guid.cpp's through the
            # prelude's explicit re-export (scan_extern_copy).
            if g.name not in h.data_names:
                out.append(atl)
            continue
        agg = aggregate_static(g, h, model)
        if agg is not None:
            out.append(agg)
            continue
        cls = h.by_short.get(short(g.c_type.replace("*", "").strip()))
        if cls is None or "*" in g.c_type:
            continue
        const = constant_initializer(g, h, model)
        if const is not None:
            out.append(const)
            continue
        out.append(f"pub static mut {g.name}: {cls.name} = unsafe {{ core::mem::zeroed() }};")
    return "\n".join(out)


_CRT_EXTERNS = """extern "C" {
    fn malloc(n: usize) -> *mut core::ffi::c_void;
    fn calloc(n: usize, size: usize) -> *mut core::ffi::c_void;
    fn free(p: *mut core::ffi::c_void);
}
"""
_HELPERS_BODY = """\
/// `new T(v)` for a non-class T, into storage from an allocator (NULL stays NULL).
pub unsafe fn cpp_new_in<T>(p: *mut T, v: T) -> *mut T {
    if p.is_null() { return p; } // a nothrow new's NULL; never construct into it
    core::ptr::write(p, v);
    p
}
pub unsafe fn cpp_new<T>(v: T) -> *mut T { cpp_new_in(cpp_alloc::<T>(), v) }
pub unsafe fn cpp_delete<T>(p: *mut T) {
    if !p.is_null() { core::ptr::drop_in_place(p); cpp_free(p as *mut _); }
}
/// atlbase.h's ATLASSERT: a DEBUG assertion, so a no-op MACRO (never an out-of-line no-op fn,
/// which is an optimization barrier that has uncloaked ABI bugs before).
macro_rules! ATLASSERT { ($($t:tt)*) => {}; }
pub(crate) use ATLASSERT;
/// atltrace.h's ATLTRACE: debug output, compiled out in a release ReactOS build. Its arguments
/// still type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error.
macro_rules! ATLTRACE { ($($t:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($t)*) }; }
pub(crate) use ATLTRACE;
/// A pure virtual reached at runtime: the C++ runtime's `_purecall` terminates the process.
pub fn cpp_pure_virtual_call(what: &str) -> ! { panic!("pure virtual call: {}", what) }
"""
_HELPERS = (
    "// ---- C++ runtime pieces the lowered bodies call (cpp_lower) ----\n"
    + _CRT_EXTERNS
    + _HELPERS_BODY
)
# A kernel-mode module has no CRT: no malloc/calloc/free to fall back on, and ReactOS's C++
# runtime (cpprt) is user-mode only, so a driver's `new` is ALWAYS its own operator (usbhub3's
# and portcls's pool-backed ones). The ATL macros are user-mode too.
_KM_HELPERS = (
    "// ---- C++ runtime pieces the lowered bodies call (cpp_lower; kernel mode) ----\n"
    + _HELPERS_BODY.split("/// atlbase.h's ATLASSERT")[0]
    + "/// A pure virtual reached at runtime: the C++ runtime's `_purecall` bugchecks.\n"
    + "pub fn cpp_pure_virtual_call(what: &str) -> ! "
    + '{ panic!("pure virtual call: {}", what) }\n'
)


# ---------------------------------------------------------------------------------------
# synthetic TUs
# ---------------------------------------------------------------------------------------


def _link_name(i386: str, alias: str, sig: str) -> str:
    """An extern for an Itanium-mangled operator: `size_t` is `j` on i386, `y` on 64-bit."""
    wide = re.sub(r"^(_Z(?:nw|na))j", r"\1y", i386)
    wide = re.sub(r"^(_Zd[la]Pv)j$", r"\1y", wide)
    return (
        f'    #[cfg_attr(target_pointer_width = "32", link_name = "{i386}")]\n'
        f'    #[cfg_attr(target_pointer_width = "64", link_name = "{wide}")]\n'
        f"    fn {alias}{sig};"
    )


def _allocator_helpers(model: ModuleModel, *, kernel: bool = False) -> str:
    """cpp_alloc/cpp_free and friends. Where the module (or a library it links, cicero's
    cicbase.h) REPLACES a global allocation operator, they call that operator by its mangled
    name -- what the C++ calls -- so an object a C++ half allocates and a Rust half frees
    (or the reverse) stays on one heap while a static lib's users flip one at a time. The
    defaults are msvcrt's calloc/free, zeroed as before.

    A KERNEL module has no CRT and no global operator to default to: where it defines none,
    the role calls an extern that exists nowhere, so a `new` the module uses without its own
    operator fails the link by NAME, exactly as the C++ would -- never a silent CRT call."""
    a = model.allocators
    ext: list[str] = []
    out: list[str] = []
    void = "*mut core::ffi::c_void"
    if kernel:
        missing = [r for r in ("new", "delete", "new[]", "delete[]") if r not in a]
        suffix = {
            "new": "new",
            "delete": "delete",
            "new[]": "new_array",
            "delete[]": "delete_array",
        }
        for role in missing:
            sig = f"(p: {void})" if "delete" in role else f"(n: usize) -> {void}"
            ext.append(
                f'    #[link_name = "cppapp_kernel_module_defines_no_operator_{suffix[role]}"]\n'
                f"    fn __km_no_operator_{suffix[role]}{sig};"
            )
    if "new" in a:
        ext.append(_link_name(a["new"], "__cxx_op_new", f"(n: usize) -> {void}"))
        alloc = "__cxx_op_new(core::mem::size_of::<T>())"
    elif kernel:
        alloc = "__km_no_operator_new(core::mem::size_of::<T>())"
    else:
        alloc = "calloc(1, core::mem::size_of::<T>())"
    out.append("/// `operator new` for a class: storage, constructed by the caller.")
    out.append(f"pub unsafe fn cpp_alloc<T>() -> *mut T {{ {alloc} as *mut T }}")
    if "delete" in a:
        ext.append(_link_name(a["delete"], "__cxx_op_delete", f"(p: {void})"))
        out.append(f"pub unsafe fn cpp_free(p: {void}) {{ __cxx_op_delete(p) }}")
    else:
        free_fn = "__km_no_operator_delete" if kernel else "free"
        out.append(f"pub unsafe fn cpp_free(p: {void}) {{ {free_fn}(p) }}")
    if "new[]" in a:
        ext.append(_link_name(a["new[]"], "__cxx_op_new_array", f"(n: usize) -> {void}"))
        arr = "__cxx_op_new_array(n.max(1) * core::mem::size_of::<T>())"
    elif kernel:
        arr = "__km_no_operator_new_array(n.max(1) * core::mem::size_of::<T>())"
    else:
        arr = "calloc(n.max(1), core::mem::size_of::<T>())"
    out.append("/// `new T[n]` (trivial T: no cookie, no per-element construction).")
    out.append(
        "pub unsafe fn cpp_new_array<T>(n: impl TryInto<usize>) -> *mut T { "
        f"let n: usize = n.try_into().unwrap_or(0); {arr} as *mut T }}"
    )
    free_arr = (
        "__cxx_op_delete_array(p as *mut _)"
        if "delete[]" in a
        else ("__km_no_operator_delete_array" if kernel else "free") + "(p as *mut _)"
    )
    if "delete[]" in a:
        ext.append(_link_name(a["delete[]"], "__cxx_op_delete_array", f"(p: {void})"))
    out.append(
        f"pub unsafe fn cpp_delete_array<T>(p: *mut T) {{ if !p.is_null() {{ {free_arr}; }} }}"
    )
    tag_ptr = "core::ptr::NonNull::<u8>::dangling().as_ptr() as *const core::ffi::c_void"
    for role, mangled in sorted(a.items()):
        op, _, tag = role.partition(":")
        if not tag:
            continue
        alias = f"__cxx_op_{'new_array' if op == 'new[]' else 'new'}_{tag}"
        ext.append(
            _link_name(mangled, alias, f"(n: usize, tag: *const core::ffi::c_void) -> {void}")
        )
        if op == "new":
            out.append(f"/// `new({tag}{{}}) T`: {tag}'s allocator, NULL on failure.")
            out.append(
                f"pub unsafe fn cpp_alloc_{tag}<T>() -> *mut T {{ "
                f"{alias}(core::mem::size_of::<T>(), {tag_ptr}) as *mut T }}"
            )
        else:
            out.append(
                f"pub unsafe fn cpp_new_array_{tag}<T>(n: impl TryInto<usize>) -> *mut T {{ "
                "let n: usize = n.try_into().unwrap_or(0); "
                f"{alias}(n.max(1) * core::mem::size_of::<T>(), {tag_ptr}) as *mut T }}"
            )
    head = 'extern "C" {\n' + "\n".join(ext) + "\n}\n" if ext else ""
    return head + "\n".join(out) + "\n" + _allocator_exports(model)


def _allocator_exports(model: ModuleModel) -> str:
    """The module's own operators, translated as `cxx_operator_*`, exported under the
    Itanium symbol every caller links against (the externs above, and any C++ left). The
    tag argument is an empty object nobody reads; transmute passes it whichever way the
    translation spelled the reference (`&CicNoThrow` or `*const CicNoThrow`)."""
    out = []
    void = "*mut core::ffi::c_void"
    for role, fn in sorted(model.allocator_fns.items()):
        i386 = model.allocators.get(role)
        if not i386:
            continue
        wide = re.sub(r"^(_Z(?:nw|na))j", r"\1y", i386)
        op, _, tag = role.partition(":")
        slug = re.sub(r"\W", "_", role)
        # The operator by its SYMBOL, through a body-local extern: the translation defines it
        # `#[no_mangle]` in whichever module its TU became (portcls's miniport_cpp_h), which
        # cpp_classes neither imports nor can name (E0425 on all three arches). The C ABI is
        # the contract: a `const T &` tag is a pointer, PVOID is `*mut c_void`.
        if op.startswith("new"):
            sig = (
                f"n: usize, tag: *const core::ffi::c_void) -> {void}"
                if tag
                else f"n: usize) -> {void}"
            )
            call = (
                f'extern "C" {{ fn {fn}(n: usize, tag: *const core::ffi::c_void) -> {void}; }} '
                f"{fn}(n, tag)"
                if tag
                else f'extern "C" {{ fn {fn}(n: usize) -> {void}; }} {fn}(n)'
            )
        else:
            sig = f"p: {void})"
            call = f'extern "C" {{ fn {fn}(p: {void}); }} {fn}(p)'

        out.append(
            f'#[cfg_attr(target_pointer_width = "32", export_name = "{i386}")]\n'
            f'#[cfg_attr(target_pointer_width = "64", export_name = "{wide}")]\n'
            f'pub unsafe extern "C" fn __cxx_export_{slug}({sig} {{ {call} }}'
        )
    return "\n".join(out) + "\n" if out else ""


#: Names a bare enum constant must not take: a glob-exported `pub const None` shadows
#: `Option::None` in every module of the crate (usbhub3's `enum class HubErrataGate {None}`).
RUST_PRELUDE_NAMES = frozenset(
    {"None", "Some", "Ok", "Err", "Option", "Result", "Box", "Vec", "String", "Default",
     "Drop", "Copy", "Clone", "Send", "Sync", "Sized", "Fn", "FnMut", "FnOnce", "Iterator"}
)  # fmt: skip


def enum_member(enum: str, member: str, model: ModuleModel) -> str | None:
    """How the crate names `Enum::Member`: `Enum_Member`, which every named enum carries --
    bindgen's name for a header enum, and the renderer emits it for a module one. None when
    `enum` is no enum of the module, or has no such member."""
    e = next((x for x in model.enums if x.name and short(x.name) == enum), None)
    if e is None or member not in {m for m, _ in e.members}:
        return None
    return f"{enum}_{member}"


def enum_members_in(text: str, model: ModuleModel) -> str:
    """Every `Enum::Member` of a module enum in `text`, spelled by `enum_member`."""
    return re.sub(
        r"\b([A-Za-z_]\w*)::([A-Za-z_]\w*)\b",
        lambda m: enum_member(m.group(1), m.group(2), model) or m.group(0),
        text,
    )


def prelude_named_enum_members(rust: str, model: ModuleModel) -> str:
    """A bare `Ok` / `Some` / `Err` that is not called is an ENUM MEMBER, never Rust's
    constructor (uncalled, that is a fn item): usbhub3's `enum Verdict { Ok, .. }` is
    written `Result = Ok;`, `== Ok`. The renderer withholds those bare names (they would
    shadow Rust's prelude), so the use is spelled `Verdict_Ok` -- when exactly one module
    enum has the member. `None` is left alone: bare, it is Option's as often as not."""
    owners: dict[str, list[str]] = {}
    for e in model.enums:
        if e.name:
            for n, _ in e.members:
                if n in ("Ok", "Some", "Err"):
                    owners.setdefault(n, []).append(short(e.name))
    for n, es in owners.items():
        if len(es) == 1:
            rust = re.sub(rf"(?<![\w.:]){n}\b(?!\s*[(!:])", f"{es[0]}_{n}", rust)
    return rust


def _c_scalar(text: str, model: ModuleModel) -> str:
    """A C++ scalar initializer as Rust: a module enum's scoped constant as cppapp renders it
    (`HubFlag::ResetTtOnCancel` -> `HubFlag_ResetTtOnCancel`), and a C cast of one operand as
    an `as` cast that keeps the cast's narrowing (`(ULONG)HubFlag::X` -> `(HubFlag_X as
    ULONG)`), from usbhub3's hubregistry.cpp errata tables."""
    text = enum_members_in(text, model)
    return re.sub(
        r"\(\s*([A-Z][A-Z0-9_]*)\s*\)\s*([A-Za-z_]\w*|0[xX][0-9A-Fa-f]+|\d+)\b",
        r"(\2 as \1)",
        text,
    )


def _strip_ns(text: str, model: ModuleModel) -> str:
    """Drop namespace qualifiers (`snd::audio_membuffer`): Rust names a class by its short
    name. A CLASS that merely encloses another (`CImageDx::SHARED`) loses its qualifier only
    before a nested type -- `CImageDx::_shared()` is a static call and keeps it, or it reads
    as a free function that does not exist (33 mspaint errors)."""
    for ns in _namespaces(model):
        if ns in model.classes:
            nested = sorted(
                (q[len(ns) + 2 :] for q in model.classes if q.startswith(ns + "::")),
                key=len,
                reverse=True,
            )
            if nested:
                alt = "|".join(re.escape(n) for n in nested)
                text = re.sub(rf"\b{re.escape(ns)}::(?=(?:{alt})\b)", "", text)
            continue
        text = re.sub(rf"\b{re.escape(ns)}::", "", text)
    return text


#: atl_rust's own types, as the generated prelude re-exports them (profile_derive's ATL block).
ATL_RUST_TYPES = frozenset(
    {
        "CStringW",
        "CStringA",
        "CSimpleString",
        "CAtlStringW",
        "CString",
        "CAtlString",
        "CComPtr",
        "CHeapPtr",
        "CComHeapPtr",
        "CSimpleArray",
        "CSimpleMap",
        "CAtlList",
        "CPath",
        "POSITION",
    }
)


def island_type_names(island: str) -> frozenset[str]:
    """The type names a bindgen island defines (nested ones spelled Outer_Inner)."""
    return frozenset(re.findall(r"^\s*pub (?:type|struct|union|enum) (\w+)", island, re.M))


def synthetic_tus(model: ModuleModel, island: str = "") -> dict[str, str]:
    """{body file (repo-relative): C-like text}: every lowered body, grouped by the file
    its text lives in, as free functions a worker can translate one at a time. `island` as
    for render_classes: a COM interface method is a plain body, not a `__body` behind a
    dispatcher -- the two must agree or assemble's names miss the vtable's."""
    h = Hierarchy(model, parse_com_vtbls(island))
    # constant_initializer must answer here as it does in render_classes: a global it
    # renders as data must not ALSO be constructed in the synthetic __cxx_global_init.
    h.island_enum_consts = island_enum_constants(island)
    h.island_fields = island_struct_fields(island)
    h.island_anon = island_anon_holders(island)
    # The signature/body renames (_synthetic_method) need the island's type names.
    h.island_names = island_type_names(island)
    reached = external_reached(model)
    by_file: dict[str, list[str]] = {}
    for cls in model.classes.values():
        if short(cls.qualified) in h.module_ifaces:
            continue  # an interface: nothing to construct (zipfldr's IZip got a __ctor_0)
        for m in cls.methods:
            if m.body is None or m.lowered is None:
                continue
            if m.kind == "dtor" and _empty_body(m):
                continue  # no Drop is rendered for it (has_drop)
            if (
                cls.external
                and m.kind not in ("ctor", "dtor")  # Drop calls the dtor: always reached
                and (cls.name, m.rust_name) not in reached
            ):
                continue  # an ATL method the module never calls: never translated
            by_file.setdefault(m.body[0], []).append(_synthetic_method(cls, m, h, model))
        if not any(x.kind == "ctor" for x in cls.methods):
            by_file.setdefault(cls.file, []).append(_implicit_ctor(cls, h, model))
    # File-scope globals that are not class OBJECTS (those live in cpp_classes.rs): `HWND
    # main_win;`, `snd::audio_membuffer *AUD_BUF;`. They head their file's unit, where the
    # translator's file-scope preamble pass turns them into statics.
    heads: dict[str, list[str]] = {}
    for file, text in model.typedefs:  # before the globals that use them (s_pHtmlHelpW)
        heads.setdefault(file, []).append(text)
    for g in model.globals:
        cls = h.by_short.get(short(g.c_type))
        if cls is not None and "*" not in g.c_type and "[" not in g.c_type:
            continue
        if g.name.startswith("__wine_dbch_"):
            # WINE_DEFAULT_DEBUG_CHANNEL's storage: `port resolve` writes it, deterministically,
            # and integrate strips the model's. Left here, ntobjshex's precomp.h became a unit
            # of nothing but these two, which translate refuses (no function to buy).
            continue
        if (
            aggregate_static(g, h, model) is not None
            or wide_string_static(g) is not None
            or wide_pointer_table(g) is not None
            or atl_module_static(g, model) is not None
        ):
            continue  # rendered in cpp_classes.rs, field by field / unit by unit
        decl = _c_declarator(g.c_type, g.name)
        init = f" = {g.init}" if g.init and not g.init.startswith("(") else ""
        heads.setdefault(g.file, []).append(
            _strip_ns(f"{'static ' if g.static else ''}{decl}{init};", model)
        )
    for file, decls in heads.items():
        by_file[file] = ["\n".join(decls) + "\n", *by_file.get(file, [])]
    init = _global_init(model, h)
    constructs = bool(_global_init_calls(model, h))
    for f in model.functions:
        body = f.lowered
        if constructs and f.name in _ENTRY_POINTS:
            # C++ runs static constructors before the entry point; the Rust entry runs them
            # first thing instead (there is no CRT initializer table for a Rust staticlib).
            brace = body.index("{")
            body = body[: brace + 1] + "\n    __cxx_global_init();" + body[brace + 1 :]
        by_file.setdefault(f.file, []).append(_strip_ns(f"{f.signature}\n{body}\n", model))
    if constructs:
        entry = next((f.file for f in model.functions if f.name in _ENTRY_POINTS), None)
        if entry is None:
            raise CppAppError("module globals need construction but no entry point was found")
        if init:
            by_file.setdefault(entry, []).append(init)
    names = frozenset(
        re.findall(r"^\s*pub (?:type|struct|union|enum|const|static(?: mut)?) (\w+)", island, re.M)
    )
    return {
        k: "\n".join(_flatten_island_ns(_apply_using(c, names), names) for c in v)
        for k, v in by_file.items()
    }


def _apply_using(chunk: str, island_names: frozenset[str]) -> str:
    """A function-scope `using namespace Gdiplus;` (atlimagedx.h's LoadDx): its bare names
    (`GpBitmap`, `Status`) are the island's `Gdiplus_GpBitmap`, `Gdiplus_Status`. One chunk
    is one function, which is exactly the directive's scope; the directive is dropped."""
    spaces = re.findall(r"\busing\s+namespace\s+([\w:]+)\s*;", chunk)
    if not spaces:
        return chunk
    chunk = re.sub(r"[ \t]*\busing\s+namespace\s+[\w:]+\s*;[ \t]*\n?", "", chunk)
    prefixes = [n.replace("::", "_") for n in spaces]

    def fix(m: re.Match) -> str:
        w = m.group(0)
        if w in island_names:
            return w
        return next((f"{p}_{w}" for p in prefixes if f"{p}_{w}" in island_names), w)

    return re.sub(r"(?<![\w:.>])[A-Za-z_]\w*\b", fix, chunk)


def _flatten_island_ns(text: str, island_names: frozenset[str]) -> str:
    """`Gdiplus::GpImage` -> the island's `Gdiplus_GpImage` (bindgen flattens a namespace
    path with `_`). Only where the island has that exact name; the rest is untouched."""

    def fix(m: re.Match) -> str:
        flat = m.group(0).replace("::", "_")
        return flat if flat in island_names else m.group(0)

    return re.sub(r"\b[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+\b", fix, text)


_QUALIFIED_CALL_RE = re.compile(r"\b\w+::\s*([A-Za-z_]\w*)\s*\(")
_CALL_RE = re.compile(r"(?:\.|->)\s*([A-Za-z_]\w*)\s*\(")


def fold_module_subclasses(model: ModuleModel) -> list[str]:
    """`class CLayerUIPropPageModule : public CComModule {};` (acppage) IS the module: fold it
    into `CComModule`, so its global is atl_rust::dll's and its workers get CComModule's
    contract. Rendered as its own class, it lost the CComModule base (atl_rust has no C++
    layout for it) and the model, given no module API, invented
    `ATL_CAtlDllModuleT_DllGetClassObject`.

    A subclass that hides a CComModule method with its own (fontext's `Init` creates the font
    cache, then calls `CComModule::Init`) keeps that method as a module function
    `CFontExtModule_Init(CComModule *this_, ..)`, and every `gModule.Init(..)` in the module
    calls it: folding it away would boot with no font cache. ONE underscore: integrate reads
    `C__m` as class C's method m, and turned `this_->Init` into a call to itself. A subclass
    with FIELDS is refused: atl_rust::dll::CComModule has no room for them. Returns the names."""
    from .cpp_model import FreeFunc

    folded: list[str] = []
    hidden: dict[str, list[str]] = {}  # folded class -> its own method names
    for q, c in list(model.classes.items()):
        if c.external or [short(b.name) for b in c.bases] != ["CComModule"]:
            continue
        if c.fields:
            raise CppAppError(
                f"{c.qualified}: a CComModule subclass with fields; port them onto "
                "atl_rust::dll::CComModule first"
            )
        for m in c.methods:
            if m.kind in ("ctor", "dtor") and not m.body:
                continue
            if m.kind != "method" or m.static or m.virtual or m.lowered is None:
                raise CppAppError(
                    f"{c.qualified}::{m.name}: only plain methods of a CComModule subclass "
                    "can be kept as module functions"
                )
            body = re.sub(r"\b(?:CComModule::\s*)?this_->__base0\.", "this_->", m.lowered).replace(
                "CComModule::", "this_->"
            )
            params = ", ".join(["CComModule *this_", *(f"{p.c_type} {p.name}" for p in m.params)])
            name = f"{c.name}_{m.rust_name}"  # one `_`: `C__m` is a METHOD to integrate
            model.functions.append(
                FreeFunc(name, f"{m.return_type} {name}({params})", c.file, body, static=True)
            )
            hidden.setdefault(c.name, []).append(m.rust_name)
        del model.classes[q]
        folded.append(c.name)
    globals_of = {
        g.name: short(" ".join(g.c_type.split()))
        for g in model.globals
        if short(" ".join(g.c_type.split())) in folded
    }
    for g in model.globals:
        if g.name in globals_of:
            g.c_type = "CComModule"

    def reroute(text: str) -> str:
        for g, cls in globals_of.items():
            # Inherited calls reached the base through `.__base0`; the global IS the base now.
            text = re.sub(rf"\b{g}\s*\.\s*__base0\s*\.", f"{g}.", text)
            for meth in hidden.get(cls, []):

                def call(
                    m: re.Match[str], g: str = g, fn: str = f"{cls}_{meth}", src: str = text
                ) -> str:
                    rest = src[m.end() :].lstrip()
                    return f"{fn}(&{g}" + ("" if rest.startswith(")") else ", ")

                text = re.sub(rf"\b{g}\s*\.\s*{meth}\s*\(", call, text)
        return text

    if globals_of:
        for c in model.classes.values():
            for m in c.methods:
                if m.lowered:
                    m.lowered = reroute(m.lowered)
        for f in model.functions:
            f.lowered = reroute(f.lowered)
    return folded


def prune_unused_external(model: ModuleModel) -> list[str]:
    """Drop the EXTERNAL classes (EXTERNAL_CLASSES: CRegKey, CWindow, ..) that nothing in the
    module names. Their constructors and destructor are translated unconditionally (Drop calls
    the destructor), so a class merely DEFINED by an included header -- mmcshext includes
    atlbase.h and never touches CRegKey -- was rendered and bought as dead code. Used means
    named by a module class (base, field, method text), a global, a free function, or a used
    external class in turn. Returns the names dropped."""
    ext = {n: c for n, c in model.classes.items() if c.external}
    if not ext:
        return []

    def words(c: ClassModel) -> str:
        # A base names its alias too: an ATL window template IS the module's CWindow
        # (`short`), so acppage's `CPropertyPageImpl<CLayerUIPropPage>` base uses CWindow
        # though no text spells it, and pruning it left the base with no layout.
        parts = [b.name for b in c.bases] + [short(b.name) for b in c.bases]
        parts += [f.c_type for f in c.fields]
        for m in c.methods:
            parts += [m.return_type, m.lowered or "", *(p.c_type for p in m.params)]
            parts += [t for _, t in m.lowered_inits]
        return "\n".join(parts)

    texts = [words(c) for c in model.classes.values() if not c.external]
    texts += [g.c_type for g in model.globals]
    texts += [f.lowered or "" for f in model.functions]
    texts += [f.signature for f in model.functions]
    used: set[str] = set()
    pending = "\n".join(texts)
    while True:
        new = {
            n
            for n, c in ext.items()
            if n not in used and re.search(rf"\b{re.escape(c.name)}\b", pending)
        }
        if not new:
            break
        used |= new
        pending = "\n".join(words(ext[n]) for n in new)
    dropped = sorted(ext[n].name for n in ext if n not in used)
    for n in [n for n in ext if n not in used]:
        del model.classes[n]
    return dropped


def external_reached(model: ModuleModel) -> set[tuple[str, str]]:
    """(class, method) pairs of EXTERNAL classes (ATL's CWindow: 134 inline methods) that the
    module's code calls, directly or through another reached method. Only these are
    translated -- mspaint reaches about 45 -- and a name shared with a module method is
    included rather than missed."""
    ext = [c for c in model.classes.values() if c.external]
    if not ext:
        return set()
    if any(m.calls for c in model.classes.values() for m in c.methods) or any(
        f.calls for f in model.functions
    ):
        return _reached_by_calls(model, ext)
    texts = [m.lowered or "" for c in model.classes.values() if not c.external for m in c.methods]
    texts += [t for c in model.classes.values() for m in c.methods for _, t in m.lowered_inits]
    texts += [f.lowered for f in model.functions]
    # CWindow's own Create/DefWindowProc/... (below): every module call of those names is a
    # CWindowImpl/CDialogImpl subclass's, answered by its generated glue. Counting them
    # translated ATL's raw CWindow::Create (_U_RECT, _AtlBaseModule) for nothing. A call on a
    # PLAIN CWindow would then be missing, which fails to compile -- loud, never silent.
    joined = "\n".join(texts)
    called = set(_CALL_RE.findall(joined))
    # A static call is `Class::name(` (CWaitCursor::IsWaiting()), not `.name(`.
    called |= set(_QUALIFIED_CALL_RE.findall(joined))
    # A module class on PLAIN CWindow (CPaintToolBar : CWindow) calls ATL's own Create; only
    # CWindowImpl/CDialogImpl subclasses have glue answering those names.
    plain_cwindow = any(
        not c.external and not atl_template(c) and any(short(b.name) == "CWindow" for b in c.bases)
        for c in model.classes.values()
    )
    glue_only = frozenset() if plain_cwindow else ATL_IMPL_METHODS
    reached: set[tuple[str, str]] = set()
    while True:
        new = {
            (c.name, m.rust_name)
            for c in ext
            for m in c.methods
            if m.rust_name in called
            # Only CWindow: CRegKey::Create is a real call (registry.cpp).
            and not (c.name == "CWindow" and m.rust_name in glue_only)
            and (c.name, m.rust_name) not in reached
        }
        if not new:
            return reached
        reached |= new
        for c in ext:
            for m in c.methods:
                if (c.name, m.rust_name) in new:
                    called |= set(_CALL_RE.findall(m.lowered or ""))
                    # and its static calls, lowered `CImage::InitGDIPlus()`
                    called |= set(_QUALIFIED_CALL_RE.findall(m.lowered or ""))


def _c_declarator(c_type: str, name: str) -> str:
    """`TCHAR[100]` + `szTitle` -> `TCHAR szTitle[100]`; `void (*)(int)` -> `void (*name)(int)`."""
    arr = re.match(r"^(.*?)\s*((?:\[[^\]]*\])+)$", c_type)
    if arr:
        return f"{arr.group(1)} {name}{arr.group(2)}"
    if "(*)" in c_type:
        return c_type.replace("(*)", f"(*{name})", 1)
    return f"{c_type} {name}"


_ENTRY_POINTS = ("wWinMain", "WinMain", "_tWinMain", "wmain", "main", "_tmain", "DllMain")


def _global_init_calls(model: ModuleModel, h: Hierarchy) -> list[tuple[str, int, str]]:
    """`audio_format UNKNOWN_FORMAT(0, 0, 0);` -> (global, constructor index, argument text),
    in definition order (the order C++ guarantees within one TU)."""
    calls = []
    for g in model.globals:
        cls = h.by_short.get(short(g.c_type))
        if cls is None or "*" in g.c_type or "[" in g.c_type:
            continue
        if constant_initializer(g, h, model) is not None:
            continue  # data, not a constructor call: see constant_initializer
        if g.init and g.init.lstrip().startswith("{") and aggregate_static(g, h, model) is not None:
            # `CHStringData afxNullData = {0, 0, 0};` is aggregate initialization, rendered
            # field by field in cpp_classes.rs; there is no constructor to call.
            continue
        ctors = [m for m in cls.methods if m.kind == "ctor"]
        if (
            g.init is None
            and not ctors
            and not cls.polymorphic
            and not any(f.default_init for f in cls.fields if not f.static)
        ):
            continue  # zeroed storage IS its value-initialized state
        arg = g.init if g.init and g.init.startswith("(") else "()"
        idx = _match_ctor(cls, arg) if ctors else 0
        calls.append((g.name, idx, arg))
    return calls


def _constant_value(text: str, cls: ClassModel, model: ModuleModel, h: Hierarchy) -> str | None:
    """An argument C++ can evaluate at compile time, as a Rust constant expression: a literal,
    or an enumerator (`CHeap_Exception::E_ALLOCATION_ERROR`, bare or qualified) -- a module
    enum's value, a class constant, or the island's const for a header enum
    (`CHeap_Exception_HEAP_ERROR_E_ALLOCATION_ERROR`)."""
    t = text.strip()
    if re.fullmatch(r"-?(?:0[xX][0-9a-fA-F]+|\d+)[uUlL]*", t):
        return str(int(t.rstrip("uUlL"), 0))
    member = t.rsplit("::", 1)[-1]
    for e in model.enums:
        for name, value in e.members:
            if name == member:
                return str(value)
    const = next((v for k, v in cls.constants if k == member), None)
    if const is not None:
        return str(const)
    return h.island_enum_consts.get(member)


def constant_initializer(g: GlobalVar, h: Hierarchy, model: ModuleModel) -> str | None:
    """The Rust literal for a global C++ CONSTANT-initializes, or None.

    `CHeap_Exception HeapException(CHeap_Exception::E_ALLOCATION_ERROR);` calls a constructor
    whose whole effect is `m_Error(e)`: the compiler evaluates that at compile time and emits
    no dynamic initializer ([basic.start.static]). Rendering it as data keeps it out of
    `__cxx_global_init`, which a module whose entry point is C (framedyn's main.c) has no
    Rust place to call from. Only the plain case: no vtable, no bases, an empty constructor
    body, and every field set by an initializer of a constant argument."""
    cls = h.by_short.get(short(g.c_type))
    if cls is None or "*" in g.c_type or "[" in g.c_type or not g.init:
        return None
    if cls.polymorphic or cls.bases or not g.init.startswith("("):
        return None
    ctors = [m for m in cls.methods if m.kind == "ctor"]
    if not ctors:
        return None
    ctor = ctors[_match_ctor(cls, g.init)]
    if ctor.body is None or not _empty_body(ctor):
        return None
    args = _split(g.init.strip()[1:-1]) if g.init.strip() != "()" else []
    if len(args) != len(ctor.params):
        return None
    bound = {p.name: a for p, a in zip(ctor.params, args, strict=True)}
    inits = dict(ctor.lowered_inits or ctor.inits)
    fields = [f for f in cls.fields if not f.static]
    if not fields:
        return None  # nothing to render as data: the constructor call costs nothing
    sets = []
    for f in fields:
        text = inits.get(f.name)
        if text is None:
            return None
        text = text.strip()
        if text.startswith("(") and text.endswith(")"):
            text = text[1:-1].strip()
        value = _constant_value(bound.get(text, text), cls, model, h)
        if value is None:
            return None
        sets.append(f"{f.name}: {value} as _")
    return (
        f"// {g.c_type} {g.name}{g.init}: constant-initialized, as C++ does it\n"
        f"pub static mut {g.name}: {cls.name} = {cls.name} {{ {', '.join(sets)} }};"
    )


def _global_init_is_rendered(calls: list[tuple[str, int, str]]) -> bool:
    """No constructor ARGUMENTS anywhere (`CCertMgrModule _AtlModule;`): cpp_classes.rs renders
    the whole __cxx_global_init, so nothing is bought. Twice (cleanmgr, certmgr) the model
    turned the C stub's `_AtlModule.__ctor_0();` into an invented `_AtlModule___ctor_0`
    extern that failed the link. With arguments, those are C expressions to translate."""
    return bool(calls) and all(arg == "()" for _, _, arg in calls)


def _global_init(model: ModuleModel, h: Hierarchy) -> str:
    """The synthetic C `__cxx_global_init` for the model -- or nothing, when cpp_classes.rs
    renders it (the entry point still calls it: see `_global_init_calls` at the call site)."""
    calls = _global_init_calls(model, h)
    if not calls:
        return ""
    if _global_init_is_rendered(calls):
        # Nothing at all, not even a prototype: a new preamble line would be a unit the
        # response cache never bought (certmgr's replay refused on exactly that).
        return ""
    return _strip_ns(
        "// C++ static initialization of the module's global objects\n"
        "void __cxx_global_init(void)\n{\n"
        + "\n".join(f"    {n}.__ctor_{i}{a};" for n, i, a in calls)
        + "\n}\n",
        model,
    )


def _render_global_init(model: ModuleModel, h: Hierarchy) -> str:
    calls = _global_init_calls(model, h)
    if not _global_init_is_rendered(calls):
        return ""
    body = "\n".join(f"    (*core::ptr::addr_of_mut!({n})).__ctor_{i}();" for n, i, _ in calls)
    return (
        "/// C++ static initialization of the module's global objects, in definition order. The\n"
        "/// entry point calls it first thing (no CRT initializer table runs for a staticlib).\n"
        "#[no_mangle]\n"
        f'pub unsafe extern "C" fn __cxx_global_init() {{\n{body}\n}}'
    )


def _ctor_prologue(
    cls: ClassModel, m: Method | None, h: Hierarchy, model: ModuleModel
) -> list[str]:
    """What a C++ constructor does before its body, as explicit statements: bases in
    declaration order, then the vtable pointers, then every member in DECLARATION order
    (not init-list order) from its init-list entry, else its in-class initializer."""
    inits = dict(m.lowered_inits) if m else {}
    lines = []
    page_title = None
    for i, b in enumerate(cls.bases):
        bn = short(b.name)
        arg = inits.get(b.name) or inits.get(bn)
        if short_name(b.name).startswith("CPropertyPageImpl"):
            # `CPropertyPageImpl<T>(lpszTitle)` is m_psp's title, below -- not an argument
            # to the CWindow the template is aliased to (zipfldr's wizard pages: the title
            # went to CWindow(HWND) and m_psp got NULL). The window is default-constructed.
            page_title = arg[1:-1].strip() if arg and arg.startswith("(") else arg
            arg = None
        base = h.by_short.get(bn)
        if base is None:
            continue
        idx, call = _ctor_call(base, arg or "()")
        lines.append(f"    this_->__base{i}.__ctor_{idx}{call};")
    if cls.polymorphic:
        lines.append("    this_->__init_vtables();")
    if atl_template(cls) == "CPropertyPageImpl":
        # The CPropertyPageImpl base constructor (the derived body may then edit m_psp).
        if page_title:
            lines.append(f"    this_->m_psp = {cls.name}::__psp_init_titled(this_, {page_title});")
        else:
            lines.append(f"    this_->m_psp = {cls.name}::__psp_init(this_);")
    for f in cls.fields:
        if f.static:
            continue
        val = inits.get(f.name)
        if val is not None:
            v = val[1:-1] if val.startswith("(") and val.endswith(")") else val
            lines.append(f"    this_->{f.name} = {v};")
        elif f.default_init is not None:
            v = f.default_init.lstrip("=").strip()
            lines.append(f"    this_->{f.name} = {v};")
        else:
            # A class-typed member with no initializer is DEFAULT-CONSTRUCTED. rapps'
            # CUiContainer (no constructor of its own) left `m_Children` zeroed, so its
            # CPointerArray never ran DPA_Create, and the first GetCount read address 0 on
            # all three arches.
            member = None if re.search(r"[*&\[]", f.c_type) else h.by_short.get(short(f.c_type))
            if member is not None and _needs_construction(member, h):
                idx, call = _ctor_call(member, "()")
                lines.append(f"    this_->{f.name}.__ctor_{idx}{call};")
    return lines


def _needs_construction(cls: ClassModel, h: Hierarchy, seen: frozenset = frozenset()) -> bool:
    """Whether default-constructing `cls` does anything zeroed storage does not already
    hold: a constructor, a vtable, an in-class initializer, or a base or by-value member
    that needs one."""
    if cls.name in seen:
        return False
    seen = seen | {cls.name}
    if cls.polymorphic or any(m.kind == "ctor" for m in cls.methods):
        return True
    if any(f.default_init is not None for f in cls.fields if not f.static):
        return True
    parts = [h.by_short.get(short(b.name)) for b in cls.bases] + [
        h.by_short.get(short(f.c_type))
        for f in cls.fields
        if not f.static and not re.search(r"[*&\[]", f.c_type)
    ]
    return any(p is not None and _needs_construction(p, h, seen) for p in parts)


def _copy_ctor_index(cls: ClassModel) -> int | None:
    """The index of `cls`'s DECLARED copy constructor, `X(const X &)`, or None."""
    ctors = [m for m in cls.methods if m.kind == "ctor"]
    want = f"const{cls.name}&"
    for i, m in enumerate(ctors):
        if len(m.params) == 1 and m.params[0].c_type.replace(" ", "") == want:
            if m.body is None:
                raise ValueError(f"{cls.name}'s copy constructor is declared but never defined")
            return i
    return None


def _close_implicit_copies(model: ModuleModel, h: Hierarchy) -> None:
    """A used implicit copy constructor copies its bases: one without a declared copy
    constructor needs its own implicit one rendered too, before anything renders."""
    todo = [c for c in model.classes.values() if c.implicit_copy]
    while todo:
        for b in todo.pop().bases:
            base = h.by_short.get(short(b.name))
            if base is not None and not base.implicit_copy and _copy_ctor_index(base) is None:
                base.implicit_copy = True
                todo.append(base)


def _render_implicit_copy(cls: ClassModel, h: Hierarchy) -> str:
    """C++'s compiler-generated copy constructor, for a class whose copy is used.

    What the compiler writes: each base copy-constructed from the source's base subobject,
    this class's vptrs, then each member copy-constructed. Rendered only where every member
    is TRIVIALLY copyable (a bitwise copy is the member's own copy constructor); an owning
    member (a CStringW, a CComPtr, a module class) is refused, since a bitwise copy of one
    would double-free. A base without a declared copy constructor gets its own implicit one.
    """
    n = cls.name
    if len(cls.bases) > 1:
        raise ValueError(f"{n}: implicit copy constructor with {len(cls.bases)} bases")
    body = ["        let this_: *mut Self = self;"]
    for b in cls.bases:
        base = h.by_short.get(short(b.name))
        if base is None:
            raise ValueError(f"{n}: implicit copy of a base the module does not lay out ({b.name})")
        idx = _copy_ctor_index(base)
        call = "__ctor_copy" if idx is None else f"__ctor_{idx}"
        body.append(f"        (*this_).__base0.{call}(&__src.__base0);")
    if cls.polymorphic:
        body.append("        (*this_).__init_vtables();")
    for f in cls.fields:
        if f.static or f.name.startswith("__base") or f.name == "__vtbl":
            continue
        ty = short(f.c_type.replace("const ", "").strip())
        owner = h.by_short.get(ty)
        if (
            ty in _ATL_RUST_PROVIDED
            or re.match(r"C(Com|Heap|Atl|Simple)\w*<", f.c_type)
            or (owner is not None and any(m.kind in ("ctor", "dtor") for m in owner.methods))
        ):
            raise ValueError(
                f"{n}: implicit copy of non-trivial member {f.name}: {f.c_type}; hand-port it"
            )
        body.append(
            f"        core::ptr::copy_nonoverlapping(core::ptr::addr_of!(__src.{f.name}), "
            f"core::ptr::addr_of_mut!((*this_).{f.name}), 1);"
        )
    lines = [
        f"impl {n} {{",
        "    /// C++'s IMPLICIT copy constructor: bases copied, vptrs set, members copied.",
        f"    pub unsafe fn __ctor_copy(&mut self, __src: &{n}) {{",
        *body,
        "    }",
        "}",
        f"pub unsafe fn {n}__make_copy(__src: &{n}) -> {n} {{ let mut __obj = {n}__zeroed(); "
        "__obj.__ctor_copy(__src); __obj }",
        f"pub unsafe fn {n}__new_in_copy(__p: *mut {n}, __src: &{n}) -> *mut {n} "
        "{ if __p.is_null() { return __p; } (*__p).__ctor_copy(__src); __p }",
        f"pub unsafe fn {n}__new_copy(__src: &{n}) -> *mut {n} {{ "
        f"{n}__new_in_copy(cpp_alloc::<{n}>(), __src) }}",
    ]
    return "\n".join(lines)


def _ctor_call(base: ClassModel, arg: str) -> tuple[int, str]:
    """(constructor index, argument list) for constructing `base` with `arg` as written,
    trailing DEFAULT arguments filled in: a base left to default-construct through
    `CWindow(HWND hWnd = NULL)` is `__ctor_0(NULL)`, never `__ctor_0()`."""
    written = [] if arg.strip() in ("()", "") else _split(arg.strip()[1:-1])
    ctors = [m for m in base.methods if m.kind == "ctor"]
    for i, m in enumerate(ctors):
        n = len(written)
        if len(m.params) >= n and all(p.default is not None for p in m.params[n:]):
            full = [w.strip() for w in written] + [p.default or "" for p in m.params[n:]]
            return i, "(" + ", ".join(full) + ")"
    return _match_ctor(base, arg), arg


def _match_ctor(base: ClassModel, arg: str) -> int:
    n = 0 if arg.strip() in ("()", "") else len(_split(arg.strip()[1:-1]))
    ctors = [m for m in base.methods if m.kind == "ctor"]
    for i, m in enumerate(ctors):
        if len(m.params) == n:
            return i
    return 0


_QUALIFIED_BASE_CALL = re.compile(r"\b(\w+)::this_->((?:__base\d+\.)+)(\w+)(\s*\()")


def _qualified_base_calls(body: str, h: Hierarchy) -> str:
    """`Base::M(..)` from a derived class -- the lowering leaves `Base::this_->__baseK.M(` --
    is a NON-virtual call to Base's own M. Spelled `this_->__baseK.M(` it reaches the virtual
    dispatcher, i.e. the derived override that is making the call: rapps' CUiWindow<CToolbar>
    ::ComputeMinimalSize (`return CUiBox::ComputeMinimalSize(size);`) spun forever, and
    cicero's CUIFWindow::Initialize shipped the same recursion. A virtual M is called as its
    body, `M__body`; a non-virtual one just loses the qualifier. Only when the lowering gave
    a base path: without one, dropping the qualifier would name the derived class's own M."""

    def fix(mt: re.Match) -> str:
        qual, path, name, paren = mt.group(1), mt.group(2), mt.group(3), mt.group(4)
        start = h.by_short.get(qual)
        if start is None:
            return mt.group(0)
        queue, seen = [start], set()
        while queue:
            c = queue.pop(0)
            if c.name in seen:
                continue
            seen.add(c.name)
            decl = next((x for x in c.methods if x.rust_name == name), None)
            if decl is not None:
                virtual = h.is_virtual(c, decl) and decl.body is not None and not decl.pure
                return f"this_->{path}{name}{'__body' if virtual else ''}{paren}"
            queue += [b for _, b in h.module_bases(c)]
        return mt.group(0)

    return _QUALIFIED_BASE_CALL.sub(fix, body)


def _synthetic_method(cls: ClassModel, m: Method, h: Hierarchy, model: ModuleModel) -> str:
    n = cls.name
    # atl_rust's types are named bare on purpose (the prelude maps CSimpleString to CStringW);
    # ATL::CImage's `CSimpleString&` must not become bindgen's opaque ATL_CSimpleString.
    own = frozenset(h.by_short) | ATL_RUST_TYPES

    def ty(c_type: str) -> str:
        # A nested type named bare in the declaration (`WallpaperStyle style` inside
        # RegistrySettings) is the island's RegistrySettings_WallpaperStyle, as for fields.
        return _nested_names(c_type, cls, h.island_names, own)

    params = ", ".join([f"{n} *this_", *(f"{ty(p.c_type)} {p.name}" for p in m.params)])
    if m.static:
        params = ", ".join(f"{ty(p.c_type)} {p.name}" for p in m.params) or "void"
    suffix = (
        "__body" if (h.is_virtual(cls, m) and m.kind not in ("ctor",)) or m.kind == "dtor" else ""
    )
    ret = ty(m.return_type) if m.kind == "method" or m.kind == "operator" else "void"
    # The body too: atlimagedx.h's `FN_Startup Startup = ..` inside CImageDx is bindgen's
    # CImageDx_FN_Startup. Only names whose Outer_name the island HAS are rewritten.
    body = _qualified_base_calls(ty(m.lowered or "{}"), h)
    if m.kind == "ctor":
        pro = _ctor_prologue(cls, m, h, model)
        if not pro and re.fullmatch(r"\{\s*\}", body.strip()):
            # `CUIFSystemInfo() { }` wrapped as `{ { } }` reads to tree-sitter-cpp as a
            # declaration with a brace initializer: the scanner dropped the definition, and
            # every `CUIFSystemInfo__make_0` called a `__ctor_0` that was never translated.
            body = "{\n}"
        else:
            body = "{\n" + "\n".join(pro) + "\n    " + body + "\n}"
    head = f"// {cls.qualified}::{m.name} -- {m.body[0] if m.body else ''}"
    return _strip_ns(f"{head}\n{ret} {n}__{m.rust_name}{suffix}({params})\n{body}\n", model)


def _implicit_ctor(cls: ClassModel, h: Hierarchy, model: ModuleModel) -> str:
    pro = _ctor_prologue(cls, None, h, model)
    body = "{\n" + "\n".join(pro) + "\n}" if pro else "{\n}"
    return _strip_ns(
        f"// {cls.qualified}: the implicit default constructor\n"
        f"void {cls.name}____ctor_0({cls.name} *this_)\n{body}\n",
        model,
    )


# ---------------------------------------------------------------------------------------
# assembly
# ---------------------------------------------------------------------------------------

_FN_HEAD_RE = re.compile(
    r"(?P<attrs>(?:#\[[^\]]*\]\s*)*)(?:pub\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]+\"\s+)?fn\s+"
    # `<'a>`: a worker's accessor returning a reference names its lifetime
    # (mmc_new's `CRecentFileEntry__FileName<'a>(this_..) -> &'a CAtlString`); without it here
    # the item stayed a free fn, and every caller's `entry.FileName()` failed.
    r"(?P<name>[A-Za-z_]\w*)\s*(?P<gen><[^>(]*>)?\s*\(\s*"
    r"(?P<this>this_\s*:\s*\*(?:mut|const)\s+[\w:]+)?\s*,?\s*"
)


def assemble(rust: str, model: ModuleModel) -> str:
    """Move each translated `<Class>__<name>(this_: *mut Class, ..)` into `impl <Class>`."""
    classes = {c.name for c in model.classes.values()}
    out: list[str] = []
    impls: dict[str, list[str]] = {}
    pos = 0
    externs = _extern_block_spans(rust)
    for m in _FN_HEAD_RE.finditer(rust):
        name = m.group("name")
        # The LONGEST class the name starts with: a nested class's name contains its outer
        # class's and `__` (`CTextEventSink__anon0____ctor_0`), and the first match out of a
        # set put the union's constructor on CTextEventSink as `anon0____ctor_0`.
        cls = max((c for c in classes if name.startswith(c + "__")), key=len, default=None)
        if cls is None or m.start() < pos:
            continue
        # A DECLARATION is not a method: inside an `extern {}` block, or a head whose `;`
        # comes before any `{`. A worker that declared `CImage__s_gdiplus_X(..);` in an
        # extern block had it moved into `impl CImage`, tearing the block apart.
        if any(lo <= m.start() < hi for lo, hi in externs):
            continue
        semi, brace = rust.find(";", m.end()), rust.find("{", m.end())
        if brace < 0 or (0 <= semi < brace and "(" not in rust[semi:brace]):
            continue
        end = _fn_end(rust, m.end())
        out.append(rust[pos : m.start()])
        method = name[len(cls) + 2 :]
        text = rust[m.start() : end]
        head_end = m.end() - m.start()
        rest = text[head_end:]
        gen = m.group("gen") or ""
        if m.group("this"):
            sig = f"    pub unsafe fn {method}{gen}(&mut self" + (
                "" if rest.lstrip().startswith(")") else ", "
            )
            brace = rest.index("{")
            rest = rest[: brace + 1] + "\n    let this_: *mut Self = self;" + rest[brace + 1 :]
        else:
            # A stdcall static member is a callback the OS calls: keep its ABI (the model's
            # own `extern "system"`, or the model's record of the C++ declaration).
            target = next((c for c in model.classes.values() if c.name == cls), None)
            decl = next(
                (x for x in (target.methods if target else []) if x.rust_name == method), None
            )
            system = (decl is not None and decl.abi == "system") or (
                'extern "system"' in rust[m.start() : m.end()]
            )
            abi = 'extern "system" ' if system else ""
            sig = f"    pub unsafe {abi}fn {method}{gen}("
        impls.setdefault(cls, []).append(sig + rest.replace("\n", "\n    "))
        pos = end
    out.append(rust[pos:])
    for cls, fns in impls.items():
        out.append(f"\nimpl {cls} {{\n" + "\n".join(fns) + "\n}\n")
    return "".join(out)


def system_statics(rust: str, model: ModuleModel) -> str:
    """An ALREADY-assembled static member the model declares stdcall gets `extern "system"`.

    `assemble` decides the ABI when it moves `Class__m` into `impl Class`, and only then; a
    unit assembled before cpp_model learned to read the convention through a function
    typedef (`static EVT_WDF_OBJECT_CONTEXT_DESTROY EvtDestroy;`) kept its Rust-ABI method,
    and integrate's re-assembly never looks at it again. Idempotent."""
    for cls in model.classes.values():
        names = [m.rust_name or m.name for m in cls.methods if m.static and m.abi == "system"]
        if not names:
            continue
        alt = "|".join(map(re.escape, names))
        for imp in list(re.finditer(rf"(?m)^impl {re.escape(cls.name)} \{{", rust)):
            start = imp.end() - 1
            depth, end = 0, len(rust)
            for i in range(start, len(rust)):
                if rust[i] == "{":
                    depth += 1
                elif rust[i] == "}":
                    depth -= 1
                    if depth == 0:
                        end = i
                        break
            body = re.sub(
                rf"(?m)^(\s*pub unsafe )fn ({alt})\b(?=\s*[(<])",
                r'\1extern "system" fn \2',
                rust[start:end],
            )
            rust = rust[:start] + body + rust[end:]
    return rust


_NAMED_LITERAL = re.compile(
    r"(?m)^(?P<lhs>[ \t]*[^\n;=]*[^\n;=<>!]=[ \t]*)"
    r"(?P<lit>-?(?:0[xX][0-9A-Fa-f]+|[0-9]+))(?P<cast>[ \t]+as[ \t]+\w+)?;"
    r"(?P<gap>[ \t]*//[ \t]?)(?P<name>[A-Z][A-Za-z0-9_]*)[ \t]*$"
)


def named_literals(rust: str) -> str:
    """`x = 1; // WdfExecutionLevelPassive` -> `x = WdfExecutionLevelPassive as _;`. The model
    wrote the C's constant NAME in a comment and a number it RECALLED as the value; usbhub3 and
    cdrom shipped wrong ones (WdfExecutionLevelPassive is 2, not 1; cdrom's GESN path sent
    0x4D014 for IOCTL_SCSI_EXECUTE_IN, 0x1B0011). The name is the C's; spelling it makes rustc
    the judge, and a name the crate cannot see fails loudly instead of shipping a guess. Only
    an assignment statement (a comparison or an argument would need type inference this
    cannot promise), never TRUE/FALSE/NULL, never a `const`/`static` item. Idempotent."""

    def sub(m: re.Match) -> str:
        if m.group("name") in ("TRUE", "FALSE", "NULL") or re.match(
            r"\s*(?:pub\s+)?(?:const|static)\b", m.group("lhs")
        ):
            return m.group(0)
        cast = m.group("cast") or " as _"
        return (
            f"{m.group('lhs')}{m.group('name')}{cast};{m.group('gap')}C name; was {m.group('lit')}"
        )

    return _NAMED_LITERAL.sub(sub, rust)


def variadic_method_calls(rust: str, model: ModuleModel) -> str:
    """`Text.Format(fmt, a, b)` -> `HubIdText_Format!(Text, fmt, a, b)` for a C++ member
    declared with `...`. Stable Rust can neither define a variadic method nor call one, so
    every such call is E0061 (usbhub3: 13); the class's hand-ported `Class_Method!` macro (in
    the module prelude) does what the C body does with the arguments in hand. Only a method
    NAME no other class declares, so the receiver's class is certain. The receiver is a
    place: a local, `(*p)`, or a `.field` chain of either."""
    names: dict[str, list[tuple[str, Method]]] = {}
    for c in model.classes.values():
        for m in c.methods:
            names.setdefault(m.rust_name or m.name, []).append((c.name, m))
    for name, owners in sorted(names.items()):
        if len(owners) != 1 or not owners[0][1].variadic:
            continue
        cls = owners[0][0]
        call = re.compile(
            rf"(?<![\w.:])((?:\(\*\w+\)|[A-Za-z_]\w*)(?:\.[A-Za-z_]\w*)*)\.{re.escape(name)}\s*\("
        )
        out, pos = [], 0
        for m in call.finditer(rust):
            if m.start() < pos:
                continue
            open_paren = m.end() - 1
            depth, close = 0, -1
            for i in range(open_paren, len(rust)):
                depth += (rust[i] == "(") - (rust[i] == ")")
                if depth == 0:
                    close = i
                    break
            if close < 0:
                continue
            args = rust[open_paren + 1 : close]
            out.append(rust[pos : m.start()] + f"{cls}_{name}!({m.group(1)}, {args.strip()})")
            pos = close + 1
        rust = "".join(out) + rust[pos:]
    return rust


def declaring_macro_statements(rust: str) -> str:
    """`DECLARE_CONST_UNICODE_STRING!(UxdName, s);` as a STATEMENT -> `let UxdName:
    UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(UxdName, s);`. The C macro DECLARES its first
    argument; the Rust one (win32macros) is an expression, so the statement form the model
    copied from the C declared nothing and every later `&UxdName` was E0425 (usbhub3,
    hubregistry). Idempotent: the rewritten line no longer starts with the macro."""
    return re.sub(
        r"(?m)^([ \t]*)(DECLARE_CONST_UNICODE_STRING!\(\s*([A-Za-z_]\w*)\s*,)",
        r"\1let \3: UNICODE_STRING = \2",
        rust,
    )


def typed_returns(rust: str, model: ModuleModel) -> str:
    """Give a method head the return type its C declares when the model left it off. A method
    declared through a function typedef (`static EVT_WDFDEVICE_WDM_IRP_PREPROCESS EvtShutdown;`)
    was lowered as `void` until cpp_model read the desugared type, and the bodies banked before
    that fix end in `return STATUS_SUCCESS;` under a head with no `->` -- right body, wrong
    head, every KMDF callback slot an E0308. Only when the body returns a VALUE, which no
    unit-returning head can be right about. Idempotent; $0 (replayed bodies)."""
    for cls in model.classes.values():
        for meth in cls.methods:
            ret = " ".join(meth.return_type.split())
            if not ret or ret == "void" or meth.kind != "method":
                continue
            name = meth.rust_name or meth.name
            for imp in list(re.finditer(rf"(?m)^impl {re.escape(cls.name)} \{{", rust)):
                lo = imp.end() - 1
                hi = _fn_end(rust, lo)
                head = re.compile(
                    rf"(?m)^\s*pub unsafe (?:extern \"(?:system|C)\" )?fn {re.escape(name)}\s*\("
                )
                m = head.search(rust, lo, hi)
                if m is None:
                    continue
                close = m.end() - 1
                depth = 0
                for i in range(close, hi):
                    depth += (rust[i] == "(") - (rust[i] == ")")
                    if depth == 0:
                        close = i
                        break
                brace = rust.find("{", close)
                if brace < 0 or rust[close + 1 : brace].strip():
                    continue  # already typed (or a where-clause): not this shape
                body_end = _fn_end(rust, brace)
                body = rust[brace:body_end]
                # Told `void`, the model also DISCARDED the C's value: `let _ = STATUS_SUCCESS;
                # return;` for `return STATUS_SUCCESS;` (EvtArmWakeFromS0). Restore it.
                fixed = re.sub(r"(?m)^([ \t]*)let _ = ([^;]+);\s*return;", r"\1return \2;", body)
                if fixed == body and not re.search(r"\breturn\s+[^;\s]", body):
                    continue
                rt = rust_type(ret, model)
                rust = (
                    rust[: close + 1]
                    + f" -> {rt}"
                    + rust[close + 1 : brace]
                    + fixed
                    + rust[body_end:]
                )
    return rust


def unthis_free_functions(rust: str, model: ModuleModel) -> str:
    """Drop a `this_` the model invented on a FREE function. desccheck's
    `static VOID NTAPI StartCheck(const HubDescContext* Ctx, Verdict* Result)` came back as
    `fn StartCheck(this_: *mut HubDescContext, Ctx, Result)` -- the class conventions in its
    prompt, generalized to a free function whose first parameter is a class pointer -- and
    all 17 callers, passing the C's two arguments, failed. Only when the body never reads
    `this_`: then the parameter is provably surplus, and its removal restores the C's
    arity exactly. Idempotent."""
    free = {f.name for f in model.functions} - {
        f"{c.name}__{m.rust_name or m.name}" for c in model.classes.values() for m in c.methods
    }
    for name in sorted(free):
        for m in reversed(
            list(
                re.finditer(
                    rf"\bfn {re.escape(name)}\s*\(\s*"
                    r"(this_\s*:\s*\*(?:mut|const)\s+[\w:]+\s*,?\s*)",
                    rust,
                )
            )
        ):
            semi, brace = rust.find(";", m.end()), rust.find("{", m.end())
            if brace < 0 or 0 <= semi < brace:
                continue  # a declaration: no body to prove `this_` unused
            body = rust[brace : _fn_end(rust, m.end())]
            if re.search(r"\bthis_\b", body):
                continue
            rust = rust[: m.start(1)] + rust[m.end(1) :]
    return rust


def unthis_globals(rust: str, model: ModuleModel) -> str:
    """`(*this_).selectionModel` -> `selectionModel` where `selectionModel` is a module
    GLOBAL and no class has a field of that name: the lowered C says `selectionModel.x`,
    and a worker that invents the member (mspaint's OnCommand, 100+ sites) is wrong in a
    way that has exactly one reading."""
    fields = {f.name for c in model.classes.values() for f in c.fields}
    names = {g.name for g in model.globals} - fields
    if not names:
        return rust
    alt = "|".join(sorted(map(re.escape, names), key=len, reverse=True))
    return re.sub(rf"\(\*this_\)\.(?=(?:{alt})\b)", "", rust)


def qualify_static_calls(rust: str, model: ModuleModel) -> str:
    """A bare `_shared()` where `_shared` is a static method of exactly one class and
    nothing else in the module (no free function, no other class's method) is that class's
    `CImageDx::_shared()`: the lowered C said so, and a worker inside `impl CImageDx`
    dropped the qualifier, which Rust does not allow for an associated fn."""
    owners: dict[str, set[str]] = {}
    for c in model.classes.values():
        for m in c.methods:
            owners.setdefault(m.rust_name or m.name, set()).add(c.name if m.static else "")
    free = {f.name for f in model.functions} | {g.name for g in model.globals}
    names = {n for n, o in owners.items() if len(o) == 1 and "" not in o and n not in free}
    if not names:
        return rust
    alt = "|".join(sorted(map(re.escape, names), key=len, reverse=True))

    def fix(m: re.Match) -> str:
        if re.search(r"\bfn\s+$", rust[max(0, m.start() - 8) : m.start()]):
            return m.group(0)  # the definition itself
        return f"{next(iter(owners[m.group(1)]))}::{m.group(0)}"

    return re.sub(rf"(?<![\w.:>])({alt})\s*\(", fix, rust)


def _static_owners(cls: ClassModel, model: ModuleModel) -> dict[str, str]:
    """Static method name -> the Rust type that declares it, for `cls` and its bases. A
    name two different bases declare is ambiguous (as in C++) and left out."""
    found: dict[str, set[str]] = {}
    seen: set[str] = set()

    def walk(c: ClassModel) -> None:
        if c.name in seen:
            return
        seen.add(c.name)
        for m in c.methods:
            if m.static:
                found.setdefault(m.rust_name or m.name, set()).add(short(c.name))
        for b in c.bases:
            base = model.classes.get(b.name)
            if base is not None:
                walk(base)

    walk(cls)
    own = {m.rust_name or m.name for m in cls.methods if m.static}
    return {
        n: short(cls.name) if n in own else next(iter(o))
        for n, o in found.items()
        if n in own or len(o) == 1
    }


_IMPL_HEAD = re.compile(r"(?m)^impl\s+(\w+)\s*\{[ \t]*$")


def inherited_static_calls(rust: str, model: ModuleModel) -> str:
    """Inside `impl Cls`, a call to a STATIC member of Cls or of one of its bases names its
    owner. usbhub3's state handlers call smengine.h's `SmHandled()` / `SmTransition(&S)`
    (statics of `SmMachine<M, E>`) bare or as `(*this_).__base0.SmUnhandled()`: 615
    E0599s, because Deref reaches a base's METHODS but an associated fn has no receiver.
    Four instantiations declare them, so `qualify_static_calls` (one owner module-wide)
    cannot choose; the enclosing impl's class does. A receiver is dropped only when it is a
    plain `this_` / `self` place, which has no effect to lose."""
    by_rust = {short(c.name): c for c in model.classes.values()}
    out, pos = [], 0
    for head in _IMPL_HEAD.finditer(rust):
        if head.start() < pos:
            continue
        cls = by_rust.get(head.group(1))
        end = rust.find("\n}", head.end())
        if cls is None or end < 0:
            continue
        owners = _static_owners(cls, model)
        if not owners:
            continue
        alt = "|".join(sorted(map(re.escape, owners), key=len, reverse=True))
        body = rust[head.end() : end]
        body = re.sub(
            rf"(?:\(\*this_\)|\(\*self\)|this_|self)(?:\.__base\d+)*\.({alt})\s*\(",
            lambda m, owners=owners: f"{owners[m.group(1)]}::{m.group(1)}(",
            body,
        )

        def bare(m: re.Match, body: str = body, owners: dict = owners) -> str:
            if re.search(r"\bfn\s+$", body[max(0, m.start() - 8) : m.start()]):
                return m.group(0)
            return f"{owners[m.group(1)]}::{m.group(0)}"

        body = re.sub(rf"(?<![\w.:>])({alt})\s*\(", bare, body)
        out.append(rust[pos : head.end()] + body)
        pos = end
    return "".join(out) + rust[pos:]


def _reached_by_calls(model: ModuleModel, ext: list[ClassModel]) -> set[tuple[str, str]]:
    """External reach from the calls the AST RESOLVED (cpp_lower records them), not from
    names: `img.Attach(..)` on a CImageDx no longer reaches CImage::Attach. mspaint reached
    21 CImage methods by name and needs 8. An unresolved call ("*", name) -- an inherited
    ATL window-template member through an implicit `this` -- is CWindow's."""
    ext_names = {c.name for c in ext}
    by = {(c.name, m.rust_name): m for c in ext for m in c.methods}
    plain_cwindow = any(
        not c.external and not atl_template(c) and any(short(b.name) == "CWindow" for b in c.bases)
        for c in model.classes.values()
    )
    glue_only = frozenset() if plain_cwindow else ATL_IMPL_METHODS

    def targets(calls) -> set[tuple[str, str]]:
        out: set[tuple[str, str]] = set()
        for cls, name in calls:
            if cls == "*":
                # Unresolved only through an ATL window template base: CWindow's member.
                out |= {k for k in by if k[0] == "CWindow" and k[1] == name}
            elif cls in ext_names:
                out.add((cls, name))
        return {k for k in out if k in by and not (k[0] == "CWindow" and k[1] in glue_only)}

    todo = set()
    for c in model.classes.values():
        if not c.external:
            for m in c.methods:
                todo |= targets(m.calls)
    for f in model.functions:
        todo |= targets(f.calls)
    # An external class's ctors and dtor are always translated (synthetic_tus: Drop calls
    # the dtor), so what THEY call is reached too: CImage's dtor calls Destroy.
    for c in ext:
        for m in c.methods:
            if m.kind in ("ctor", "dtor"):
                todo |= targets(m.calls)
    reached: set[tuple[str, str]] = set()
    while todo:
        k = todo.pop()
        if k in reached:
            continue
        reached.add(k)
        todo |= targets(by[k].calls) - reached
    return reached


def static_paths(rust: str, model: ModuleModel) -> str:
    """`CPaintToolBar__ToolBarWndProc` (the synthetic unit's name for a static method, used
    as a VALUE -- a window procedure pointer) -> `CPaintToolBar::ToolBarWndProc`, its name
    after assembly. An INSTANCE method has a value form too: C++'s `&Cls::Method` member
    pointer, laid out as `Option<unsafe fn(&mut Cls, ..)>`, which `Cls::Method` coerces to
    (usbhub3's `AtPassive(&DeviceMachine::ReportMissingAndLeave)`, 41 E0425). A name that is
    also a static MEMBER (`DeviceMachine__Enumerating`, a state) is that static, never a
    method."""
    static_members = {
        f"{c.name}__{f.name}" for c in model.classes.values() for f in c.fields if f.static
    }
    pairs = {
        f"{c.name}__{m.rust_name or m.name}": f"{c.name}::{m.rust_name or m.name}"
        for c in model.classes.values()
        for m in c.methods
        if (m.static or m.kind == "method")
        and f"{c.name}__{m.rust_name or m.name}" not in static_members
    }
    if not pairs:
        return rust
    alt = "|".join(sorted(map(re.escape, pairs), key=len, reverse=True))

    def fix(m: re.Match) -> str:
        if re.search(r"\bfn\s+$", rust[max(0, m.start() - 8) : m.start()]):
            return m.group(0)
        return pairs[m.group(0)]

    return re.sub(rf"\b(?:{alt})\b", fix, rust)


def publish_header_statics(rust: str) -> str:
    """A `static inline` function in a module HEADER (toolsmodel.h's `UnZoomed`) is one copy
    per including TU in C++, and every TU calls it. Translated, it is one private `fn` in the
    header's unit, which the crate prelude re-exports: E0603. One copy visible to the crate is
    the same program. `pub`, not `pub(crate)`: the prelude's `pub use` of a `pub(crate)` item
    is E0364. Top-level items only; already-public ones are left as they are."""
    return re.sub(
        r'^(?:pub\(crate\) )?((?:unsafe )?(?:extern "[\w-]+" )?fn )', r"pub \1", rust, flags=re.M
    )


_FROM_RAW_NEW = re.compile(
    r"\bCComPtr(\s*(?:::\s*<[^<>]*>)?\s*::\s*)from_raw(\s*\(\s*\w+__new_\d+\s*\()"
)


def c_linkage_statics(rust: str, model: ModuleModel) -> str:
    """`#[no_mangle]` on each global the C++ defines inside `extern "C" { .. }`.

    The worker translates a file-scope global as a plain `pub static mut`, which rustc
    mangles: propbag.cpp's `extern "C" CRITICAL_SECTION g_csBagCacheLock;` is initialized
    by shlwapi_main.c, and the flipped shlwapi.dll failed to link with it undefined. The
    linkage is a fact of the AST, so it is restored here rather than asked of the model."""
    for g in model.globals:
        if not g.c_linkage:
            continue
        rust = re.sub(
            rf"^(?<!#\[no_mangle\]\n)(?:pub\s+)?static\s+mut\s+{re.escape(g.name)}\b",
            f"#[no_mangle]\npub static mut {g.name}",
            rust,
            flags=re.M,
        )
    return rust


_SDK_INTERFACE = re.compile(r"I[A-Z][A-Za-z0-9]*")


def interface_paths(cls: ClassModel, model: ModuleModel) -> dict[str, str]:
    """Each COM interface `cls` derives from -> the field path of its subobject, as cppapp
    lays bases out (`__baseK` in declaration order, nested through non-interface bases such
    as portcls's `CUnknownImpl<IPortTopology, ISubdevice, IPortEvents>`). An interface's own
    ancestors share its subobject; the FIRST base reaching one wins, as C++'s conversion of
    `this` to an ambiguous `IUnknown*` is spelled through the primary base everywhere."""
    out: dict[str, str] = {}

    def ancestors(i: ClassModel, path: str) -> None:
        out.setdefault(i.name, path)
        for b in i.bases:
            a = model.classes.get(short(b.name))
            if a is not None:
                ancestors(a, path)

    def walk(c: ClassModel, prefix: str, seen: frozenset[str]) -> None:
        for k, b in enumerate(c.bases):
            sub = model.classes.get(short(b.name))
            if sub is None and "<" not in b.name and _SDK_INTERFACE.fullmatch(short(b.name)):
                # An SDK interface (the island's IDeskBar): a `__baseK` field like a module
                # one. shellbars' CBaseBar had `static_cast<IDeskBar *>(this)` spelled as its
                # IInputObjectSite subobject at three sites, invisible while only module
                # interfaces were known. Its ancestors are not modelled, so a cast naming one
                # (IOleWindow) is left as written.
                out.setdefault(short(b.name), f"{prefix}__base{k}")
                continue
            if sub is None or sub.name in seen:
                continue
            path = f"{prefix}__base{k}"
            if _is_interface(sub):
                ancestors(sub, path)
            else:
                walk(sub, path + ".", seen | {sub.name})

    walk(cls, "", frozenset({cls.name}))
    return out


_THIS_BASE = re.compile(
    r"addr_of_mut!\(\(\*this_\)\.((?:__base\d+\.)*__base\d+)\)"
    r"(?P<cast>\)?\s*as\s+(?:\*mut\s+(?P<ptr>\w+)|(?P<td>P[A-Z0-9_]+)\b))?"
)


def secondary_base_casts(rust: str, model: ModuleModel) -> str:
    """`PSUBDEVICE(this)` inside a class with several COM interfaces is the address of the
    ISubdevice SUBOBJECT, not of the object: each interface has its own vptr. Workers spelled
    every such cast `addr_of_mut!((*this_).__base0.__base0)`, the primary interface, and
    portcls shipped it in all eight multi-interface classes (21 sites): PcRegisterSubdevice
    then called ISubdevice methods through IPortTopology's vtable, so ac97's topology never
    registered on amd64, and on i386 the arity mismatch of those stdcall slots unbalanced the
    stack until InstallSubdevice returned to 0 (BUGCHECK 0x1E at EIP 0).

    The right subobject is read off the cast where the worker kept its type (`as PSERVICESINK`,
    `as *mut ISubdevice`), else off the QueryInterface branch it answers (`IID_ISubdevice`).
    A site naming no interface of the class is left as written."""
    impl = re.compile(r"(?m)^impl (\w+) \{\n")
    marks = list(impl.finditer(rust))
    if not marks:
        return rust
    out = [rust[: marks[0].start()]]
    for n, m in enumerate(marks):
        end = marks[n + 1].start() if n + 1 < len(marks) else len(rust)
        block = rust[m.start() : end]
        cls = model.classes.get(m.group(1))
        paths = interface_paths(cls, model) if cls is not None else {}
        if len(set(paths.values())) > 1:
            block = _fix_block(block, paths)
        out.append(block)
    return "".join(out)


def _iface_of(name: str, paths: dict[str, str]) -> str | None:
    """`ISubdevice` or its pointer typedef `PSUBDEVICE` -> the interface's model name."""
    for i in paths:
        if name == i or name.upper() == "P" + i[1:].upper():
            return i
    return None


def _fix_block(block: str, paths: dict[str, str]) -> str:
    def repl(m: re.Match) -> str:
        named = m.group("ptr") or m.group("td")
        if named in ("PVOID", "c_void"):
            named = None  # `as PVOID` says nothing about which subobject
        iface = _iface_of(named, paths) if named else None
        if iface is None and named is None:
            # Untyped (`as PVOID`): the QueryInterface branch this site answers.
            head = block[: m.start()]
            ifs = list(re.finditer(r"\bif\b", head))
            cond = head[ifs[-1].start() :] if ifs else ""
            cond = cond[: cond.find("{")] if "{" in cond else cond
            hits = {paths[i] for i in re.findall(r"IID_(\w+)", cond) if i in paths}
            if len(hits) == 1:
                path = hits.pop()
                return m.group(0).replace(m.group(1), path, 1)
            return m.group(0)
        if iface is None:
            return m.group(0)
        return m.group(0).replace(m.group(1), paths[iface], 1)

    return _THIS_BASE.sub(repl, block)


def ccomptr_new_addrefs(rust: str) -> str:
    """`CComPtr<T> p(new T(..))` AddRefs: ATL's `CComPtr(T* lp)` calls `lp->AddRef()`, and so
    does `p = new T`. A worker that spells it `CComPtr::from_raw(T__new_N(..))` (atl_rust's
    adopt-without-AddRef, i.e. `Attach`) drops that reference, and with the usual
    `m_cRefs(0)` constructor the object is freed while still in use: shlwapi's five
    property-bag factories all came back that way, each returning an object its own
    `pBag` drop had already released (QueryInterface 0->1, drop 1->0). No C++ spelling hands a
    FRESH `new` to a CComPtr without the AddRef (`Attach` is lowered as `.Attach(..)`), so
    this is rewritten, not flagged."""
    return _FROM_RAW_NEW.sub(r"CComPtr\1from_addref\2", rust)


def lower_creator_class(rust: str, model: ModuleModel) -> str:
    """`X::_CreatorClass::CreateInstance(pUnkOuter, riid, ppv)`: for a class that is not
    aggregatable (CComCoClass's default here, its DECLARE_AGGREGATABLE being commented out),
    the creator is `atl_rust::dll::creator::<X>` (an inherent associated type is not Rust,
    E0223). Its parameters are untyped pointers, so each argument is cast; an argument with
    its own parentheses is left for review rather than split by guesswork.

    DECLARE_AGGREGATABLE's creator is `atl_rust::dll::agg_creator::<X>`, which builds a
    CComAggObject when given an outer unknown: shellbars' CBandSite, which explorer's taskbar
    site aggregates (tbsite.cpp passes itself as the outer), so the non-aggregating creator
    would answer CLASS_E_NOAGGREGATION on the boot path. DECLARE_ONLY_AGGREGATABLE and
    DECLARE_POLY_AGGREGATABLE are refused (no creator for them)."""

    def fix(m: re.Match) -> str:
        cls = model.classes.get(m.group(1))
        declares = cls.atl_declares if cls is not None else {}
        for d in _AGGREGATING_DECLARES[1:]:
            if d in declares:
                raise CppAppError(f"{m.group(1)}::_CreatorClass: {d} is not ported (atl_rust::dll)")
        args = [a.strip() for a in m.group(2).split(",")]
        if len(args) != 3 or not all(args):
            return m.group(0)
        cast = ", ".join(f"{a} as _" for a in args)
        fn = "agg_creator" if "DECLARE_AGGREGATABLE" in declares else "creator"
        return f"atl_rust::dll::{fn}::<{m.group(1)}>({cast})"

    return re.sub(r"\b(\w+)::_CreatorClass::CreateInstance\(([^()]*)\)", fix, rust)


def drop_global_qualifier(rust: str) -> str:
    """C++'s `::IsWindow(m_hWnd)` (the global function, not CWindow::IsWindow) copied into
    Rust, where a leading `::` names a CRATE: `cannot find crate IsWindow`. Dropped unless
    the name really is a crate (`::core::ptr`, `::atl_rust::`)."""

    def fix(m: re.Match) -> str:
        name = m.group(1)
        if name in ("core", "std", "alloc") or name.endswith(("_rust", "_sys")):
            return m.group(0)
        return name

    return re.sub(r"(?<![\w:>)\]])::([A-Za-z_]\w*)(?=\s*[(!])", fix, rust)


def _extern_block_spans(text: str) -> list[tuple[int, int]]:
    """(start, end) of every `extern "..." {` block."""
    spans = []
    for m in re.finditer(r'\bextern\s*(?:"[^"]*"\s*)?\{', text):
        depth, i = 0, m.end() - 1
        while i < len(text):
            depth += (text[i] == "{") - (text[i] == "}")
            if depth == 0:
                spans.append((m.start(), i + 1))
                break
            i += 1
    return spans


_CHAR_LITERAL = re.compile(r"b?'(?:\\(?:x[0-9A-Fa-f]{2}|u\{[0-9A-Fa-f]+\}|.)|[^\\'\n])'")


def _fn_end(text: str, start: int) -> int:
    """The end of the function body whose `{` follows `start`. Braces inside a char or string
    literal or a comment are not structure: browseui's LoadMRUList compares against `'}' as
    u16`, and counting that brace ended the method early -- its tail was left at the top of
    the file and the crate stopped parsing. A lifetime (`'a`) is no literal."""
    i = text.index("{", start)
    depth = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == "'":
            lit = _CHAR_LITERAL.match(text, i)
            if lit is not None:
                i = lit.end()
                continue
        elif ch == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif text.startswith("//", i):
            i = text.find("\n", i)
            if i < 0:
                break
        elif text.startswith("/*", i):
            i = text.find("*/", i + 2)
            if i < 0:
                break
            i += 1
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise CppAppError("unbalanced braces in a translated function")


# ---------------------------------------------------------------------------------------
# the worker contract
# ---------------------------------------------------------------------------------------

_CONVENTIONS = """
## C++ class context (deterministic — the classes are generated, and in scope)
This C++ was lowered to C before you saw it: a member function is a free function whose
first parameter `this_` is the object pointer, every member access is explicit, overloads
are already resolved to distinct names, and object creation is an explicit call.
Mandatory mapping:
- `this_->field` → `(*this_).field`; `this_->m(args)` → `(*this_).m(args)` — every class
  method is a Rust method taking `&mut self`. `p->m(args)` → `(*p).m(args)`, `o.m(args)` →
  `o.m(args)`.
- `__baseK` is the K-th base class subobject: `this_->__base1.x` → `(*this_).__base1.x`.
- `x.__ctor_N(args)` constructs `x` in place — keep it as a method call, never drop it.
- `T__make_N(args)` (an object by value), `T__new_N(args)` (heap), `T__delete(p)`,
  `T__zeroed()` are free functions in scope: call them by exactly these names.
- `cpp_new_array<T>(n)` → `cpp_new_array::<T>(n)`; `cpp_delete_array(p)`, `cpp_delete(p)`,
  `cpp_new::<T>(v)` likewise. Never use Box, Vec or alloc.
- A distinct name like `alloc_seconds__1` IS the overload the C++ called: keep it exactly.
- A C++ reference parameter `T &x` → `x: &mut T`, `const T &x` → `x: &T`.
- OUTPUT SHAPE: a free function with the C function's own name and its `this_: *mut T`
  first parameter, exactly as given. Do NOT write it as a method (`&mut self`): rustconv
  moves it into the class itself, by that name.
"""


def declared_types(model: ModuleModel, worker: str, body: str) -> str:
    """The C++ types of the module globals and class fields the body names: what
    `atl_contract.contract` must see to know a `g_str.Format(..)` is CString's. Only what
    the body NAMES -- the contract is part of the purchase key, and handing every method of
    a class with one CComPtr field the CComPtr contract re-keyed 20 of stobject's 24."""

    def named(name: str) -> bool:
        return re.search(rf"\b{re.escape(name)}\b", body) is not None

    out = [g.c_type for g in model.globals if named(g.name)]
    for c in model.classes.values():
        out += [f.c_type for f in c.fields if not f.static and named(f.name)]
    return "\n".join(out)


def worker_contract(model: ModuleModel, worker: str, body: str) -> str:
    """The class context for one synthetic-TU worker: conventions, plus the Rust shape of
    each module class the worker's text names (its own class first)."""
    h = Hierarchy(model)
    names = sorted(
        (
            c
            for c in h.by_short.values()
            if re.search(rf"\b{re.escape(c.name)}\b", body + " " + worker)
        ),
        key=lambda c: (not worker.startswith(c.name + "__"), c.name),
    )
    # A folded subclass's own method (`CFontExtModule_Init(CComModule *this_, ..)`) names the
    # module by type, not by its global: it needs the CComModule API as much as DllMain does.
    by_type = re.search(r"\bCComModule\s*\*\s*this_\b", body) is not None
    module_globals = [
        g.name
        for g in model.globals
        if short(" ".join(g.c_type.split())) == "CComModule"
        and (by_type or re.search(rf"\b{re.escape(g.name)}\b", body))
    ]
    maps = [
        g.name
        for g in model.globals
        if object_map(g) is not None and re.search(rf"\b{re.escape(g.name)}\b", body)
    ]
    atl = atl_contract.com_module_contract(module_globals, maps) if module_globals else ""
    if not names and "this_" not in body:
        return atl
    parts = [_CONVENTIONS, atl]
    own = next((c for c in names if worker.startswith(c.name + "__")), None)
    if own is not None:
        member = worker[len(own.name) + 2 :].removesuffix("__body")
        static = any(m.static and m.rust_name == member for m in own.methods)
        if static:
            # A STATIC member has no object: told to take `this_`, the model turned
            # audio_wavein::recording_procedure (a CreateThread routine) into a method.
            system = any(
                m.static and m.rust_name == member and m.abi == "system" for m in own.methods
            )
            abi = 'extern "system" ' if system else ""
            parts.append(
                f"\nRequired signature: `unsafe {abi}fn {worker}(...)` with exactly the C's "
                "parameters -- a STATIC member function: there is no `this_`.\n"
            )
        else:
            parts.append(
                f"\nRequired signature: `unsafe fn {worker}(this_: *mut {own.name}, ...)` "
                "with the remaining parameters as in the C.\n"
            )
    for cls in names[:6]:
        parts.append(f"\n`{cls.name}`:\n```rust\n{_class_api(cls, h, model)}\n```\n")
    return "".join(parts)


def _class_api(cls: ClassModel, h: Hierarchy, model: ModuleModel) -> str:
    lines = [f"pub struct {cls.name} {{"]
    if h.has_own_vtbl(cls):
        lines.append(f"    pub __vtbl: *const {cls.name}__vtbl,")
    for i, b in enumerate(cls.bases):
        bn = short(b.name)
        lines.append(
            f"    pub __base{i}: {bn if bn in h.by_short else _external_base(b.name, model)},"
        )
    bitfields = bitfield_layout(cls)
    for f in cls.fields:
        if f.static:
            continue
        ty = rust_type(f.c_type, model, field=True)
        b = bitfields.get(f.name)
        if b is not None:
            if next(x for x in bitfields.values() if x.unit == b.unit) is b:
                lines.append(f"    pub _bitfield_{b.unit}: {ty},")
            continue
        lines.append(f"    pub {_ident(f.name)}: {ty},")
        if _is_member_fn_ptr(f.c_type, model):
            lines.append(f"    pub __{f.name}_adj: isize,")
    lines.append("}")
    for name, b in bitfields.items():
        ty = rust_type(b.field.c_type, model, field=True)
        lines.append(f"// bit-field `{name}` (C `o.{name}`): `o.{name}()`, `o.set_{name}(v: {ty})`")
    lines.append(f"// methods, called on a `{cls.name}` object `o` as `o.m(args)`:")
    reached = external_reached(model) if cls.external else set()
    for m in cls.methods:
        if m.kind == "dtor" or m.static:
            continue
        if cls.external and (cls.name, m.rust_name) not in reached:
            continue
        params = ", ".join(f"{a}: {t}" for a, t in _params(m, model))
        lines.append(f"//   {m.rust_name}({params}){_ret(m, model)}")
    return "\n".join(lines)
