"""The C++ class model of a module, read from the compiler, not from regexes.

`cpp_com.analyze_class` reads class text with patterns, which is right for the narrow,
proven COM subset it accepts and wrong for an application: mspaint's `CCanvasWindow`,
sndrec32's `audio_membuffer : public audio_receiver, public audio_producer` (pure-virtual
bases in other headers), header-inline method bodies, in-class member initializers,
constructor init lists, and `audio_format UNKNOWN_FORMAT(0, 0, 0);` globals are all things
clang has already resolved. So this asks clang: each TU's real compile command
(`compile_commands.json`) with `-Xclang -ast-dump=json`, keeping only declarations whose
source lives in the module's own directory.

The output is a plain-data model (`ModuleModel`) that `cpp_app` renders into the Rust
skeleton. Bodies are kept as SOURCE TEXT spans: the model translates text, and the span is
how a worker's prompt and its seal find the body.

A TU costs ~20 s and a few hundred MB of JSON (the whole of windows.h and ATL), so the
extracted model is cached per TU, keyed on the TU's include-closure mtimes.
"""

from __future__ import annotations

import hashlib
import json
import re
from dataclasses import asdict, dataclass, field
from pathlib import Path

from . import c_data_port as cdp
from . import cpp_lower, cpp_templates
from .cpp_templates import instance_key, instance_name

#: clang's spelling of a NAMED field's unnamed record type: `union (unnamed union at f.h:12:3)`.
_UNNAMED_TYPE = re.compile(r"\((?:unnamed|anonymous) (?:struct|union|class) at ")


def _anon_field(anon: ClassModel) -> str:
    """`CTextEventSink__anon0` -> its member name in the class, `__anon0`."""
    return "__" + anon.name.rsplit("__", 1)[1]


def _header_interface_shape(n: dict, repo: Path) -> bool:
    """`struct IFoo : IBar { STDMETHOD(..) = 0; .. }` in a checked-in header: one base, no
    fields, every method pure. Generated (WIDL) headers live in a build dir and the island
    lays those out already, so only source-tree headers qualify."""
    name = n.get("name") or ""
    if not re.fullmatch(r"I[A-Z]\w*", name) or len(n.get("bases", [])) != 1:
        return False
    f = (_file_of(n) or "").replace("\\", "/")
    if not f or re.search(r"/build-[^/]+/|^/tmp/vibeos/", f):
        return False
    try:
        Path(f).resolve().relative_to(repo.resolve())
    except ValueError:
        return False
    # clang adds implicit operator=/ctors to every record: not the interface's. Nor is a
    # NON-virtual inline helper, which is no vtable slot: portcls.h's IDmaChannel carries
    # `PHYSICAL_ADDRESS PhysicalAddress() { .. PhysicalAddress(&tmp) .. }` beside the real
    # slot (its "C++ ABI HACK" for a struct return), and it kept the whole interface --
    # 16 methods portcls calls -- from being recorded.
    methods = [
        c
        for c in n.get("inner", [])
        if c.get("kind") == "CXXMethodDecl"
        and not c.get("isImplicit")
        and (c.get("virtual") or c.get("pure"))
    ]
    if not methods or any(c.get("kind") == "FieldDecl" for c in n.get("inner", [])):
        return False
    return all(m.get("pure") for m in methods)


class CppModelError(RuntimeError):
    pass


@dataclass
class Param:
    name: str
    c_type: str
    default: str | None = None  # the default argument's text


@dataclass
class Method:
    name: str
    kind: str  # "method" | "ctor" | "dtor" | "operator"
    params: list[Param]
    return_type: str
    virtual: bool = False
    pure: bool = False
    static: bool = False
    const: bool = False
    access: str = "public"
    # Where the BODY is: (file relative to the repo, begin offset, end offset), or None for a
    # declaration with no definition anywhere in the module (pure virtual, or defined in a
    # TU this module does not compile).
    body: tuple[str, int, int] | None = None
    # Constructor member/base initializers, in written order: (member-or-base, init text).
    inits: list[tuple[str, str]] = field(default_factory=list)
    inline: bool = False  # body written inside the class definition
    rust_name: str = ""  # unique within the class: overloads get `__N` (see _assign_names)
    lowered: str | None = None  # the body after cpp_lower, what a worker translates
    lowered_inits: list[tuple[str, str]] = field(default_factory=list)
    unplaced: list[str] = field(default_factory=list)
    # The member calls its lowered body resolved (cpp_lower.Lowered.calls): external reach.
    calls: list[tuple[str, str]] = field(default_factory=list)
    # "system" for a WINAPI/CALLBACK (stdcall) member: a static one is handed to the OS as a
    # callback (`EnumWindows(EnumSingleInstanceCallback, ..)`), so its Rust ABI must match.
    abi: str = ""
    # Declared with a trailing `...` (usbhub3's `HubIdText::Format(PCWSTR Format, ...)`):
    # stable Rust cannot define one, so its calls become a hand-ported macro.
    variadic: bool = False
    # clang's `mangledName` for the member (Itanium, as the AST's target spells it): what a
    # .spec export names (`?AllocBuffer@CHString@@IAEXH@Z` -> `_ZN8CHString11AllocBufferEi`),
    # so cpp_app can bind the export to this member (`spec_exports`).
    mangled: str = ""

    @property
    def signature_key(self) -> str:
        return f"{self.name}({', '.join(p.c_type for p in self.params)})"


@dataclass
class Field:
    name: str
    c_type: str
    access: str = "public"
    static: bool = False
    default_init: str | None = None  # the in-class initializer's text
    #: A bit-field's declared width (`UINT Menubar : 1;` is 1); None for an ordinary member.
    #: cpp_app packs a run of them into storage units -- one field per bit was ITBARSTATE's
    #: 28 bytes where C's are 12, and the toolbar state it persists to a stream.
    bits: int | None = None


@dataclass
class Base:
    name: str  # as written, template arguments included (`CWindowImpl<CCanvasWindow>`)
    access: str
    virtual: bool = False

    @property
    def template(self) -> str | None:
        m = re.match(r"^\s*([A-Za-z_][\w:]*)\s*<", self.name)
        return m.group(1).split("::")[-1] if m else None


@dataclass
class MsgMapEntry:
    macro: str  # MESSAGE_HANDLER, COMMAND_ID_HANDLER, NOTIFY_CODE_HANDLER, CHAIN_MSG_MAP, ...
    args: list[str]


def _is_interface(cls: ClassModel) -> bool:
    """No data, and every method a virtual with no body here: a COM interface, which C++
    accepts with or without PURE (portcls's `STDMETHOD_(NTSTATUS, Work)(THIS);`)."""
    virtual = [m for m in cls.methods if m.virtual or m.pure]
    return (
        bool(virtual)
        and not cls.fields
        and all(
            m.kind == "method" and not m.static and (m.pure or (m.virtual and m.body is None))
            for m in cls.methods
            if m.virtual or m.pure  # a non-virtual inline helper is no slot
        )
    )


@dataclass
class ClassModel:
    name: str
    qualified: str
    tag: str  # class | struct | union
    file: str
    bases: list[Base] = field(default_factory=list)
    fields: list[Field] = field(default_factory=list)
    methods: list[Method] = field(default_factory=list)
    msg_map: list[MsgMapEntry] | None = None
    polymorphic: bool = False
    nested_in: str | None = None
    # `enum { IDD = IDD_MIRRORROTATE };` -- class-scoped constants, by clang's folded value.
    constants: list[tuple[str, int]] = field(default_factory=list)
    # DECLARE_WND_CLASS_EX(name, style, bkgnd) / DECLARE_WND_CLASS(name) arguments, as written.
    wnd_class: list[str] | None = None
    # A class from outside the module the module's classes build on (ATL's CWindow): rendered
    # like a module class, but only the methods the module reaches are translated.
    external: bool = False
    # The class template this class instantiates (`CUiWindow` for `CUiWindow_CTreeView`):
    # inside its own bodies the bare template name is the injected class name, i.e. itself.
    template: str | None = None
    # Its template parameters and the arguments bound to them, `[("T", "CTreeView")]`: a
    # body's text still spells `T` and `GrowthRate`, which mean the arguments here.
    template_args: list[tuple[str, str]] = field(default_factory=list)
    # BEGIN_COM_MAP entries (COM_INTERFACE_ENTRY(IFoo), ...), in order; None without a map.
    com_map: list[MsgMapEntry] | None = None
    # BEGIN_CONNECTION_POINT_MAP's CONNECTION_POINT_ENTRY(iid) arguments, in order (the
    # order EnumConnectionPoints hands the points out); None without a map.
    conn_map: list[str] | None = None
    # atlcom.h's in-class DECLARE_* macros, name -> argument text as written
    # (`DECLARE_REGISTRY_RESOURCEID` -> `IDR_EXTRACTICON`). The methods they generate are
    # dropped from `methods` (macro-generated, see _method); cpp_app renders their effect.
    atl_declares: dict[str, str] = field(default_factory=dict)
    # `#pragma pack` in force at the definition (pshpack1.h -> 1), or None for natural
    # alignment. cabview's CABITEM (a PIDL item, read at 2-byte-aligned addresses) is packed.
    pack: int | None = None
    # The compiler-generated copy constructor is USED (`new CRootNode(*This->m_RootNode)`):
    # cpp_lower spells the call `X__new_copy`, cpp_app renders it.
    implicit_copy: bool = False
    # Class-scope typedefs, name -> the type as clang spells it in this class
    # (smengine.h's `typedef SmState<Machine, Event> State;` inside SmMachine). Resolved
    # through the base chain into every signature and field (resolve_member_typedefs).
    typedefs: dict[str, str] = field(default_factory=dict)

    def method(self, name: str) -> list[Method]:
        return [m for m in self.methods if m.name == name]


@dataclass
class GlobalVar:
    name: str
    c_type: str
    file: str
    init: str | None  # constructor arguments / initializer text, None for default
    static: bool = False
    # Defined inside `extern "C" { .. }`: its symbol is the bare name, and C TUs of the
    # module reference it (propbag.cpp's g_csBagCacheLock, initialized by shlwapi_main.c).
    c_linkage: bool = False
    # The initializer as clang laid it out, when it is an aggregate (cpp_model._init_tree):
    # {"kind": "array", "items": [..], "len": N} | {"kind": "record", "sets": [[path, value]]}
    # | {"kind": "value", "text": ..}. portcls's `DEFINE_KSPROPERTY_TOPOLOGYSET(..)` tables are
    # a macro's expansion the text alone cannot zip; this is what renders them exactly.
    init_tree: dict | None = None
    # A file-`static` the module defines under ONE name in SEVERAL files: portcls's five
    # `static GUID InterfaceGuids[N]` (2, 3 or 4 GUIDs each). Each TU owns its own copy;
    # hoisting one into the shared crate gave four ports another port's interface list.
    per_tu: bool = False


@dataclass
class EnumModel:
    name: str
    underlying: str  # the C type, `int` when unspecified
    members: list[tuple[str, int]]
    file: str
    scoped: bool = False  # `enum class`: members are reached only through the enum's name


@dataclass
class FreeFunc:
    name: str
    signature: str  # the declarator text up to the body, as written
    file: str
    lowered: str
    static: bool = False
    unplaced: list[str] = field(default_factory=list)
    # The member calls its lowered body resolved (cpp_lower.Lowered.calls): external reach.
    calls: list[tuple[str, str]] = field(default_factory=list)
    # clang's `mangledName` (see Method.mangled): a free C++ function a .spec exports
    # (framedyn's `operator+(const CHString&, const CHString&)`).
    mangled: str = ""


@dataclass
class ModuleModel:
    classes: dict[str, ClassModel] = field(default_factory=dict)
    globals: list[GlobalVar] = field(default_factory=list)
    functions: list[FreeFunc] = field(default_factory=list)
    enums: list[EnumModel] = field(default_factory=list)
    # User-declared global allocation operators (cicbase.h's LocalAlloc pair), by role --
    # "new", "new[]", "delete", "delete[]", "new:<Tag>", "new[]:<Tag>" -- to their i386
    # Itanium name without the C decoration underscore (`_ZnwjRK10CicNoThrow`). The
    # generated cpp_alloc/cpp_free call THESE, so a C++ half and a Rust half of one heap
    # never cross allocators mid-flip.
    allocators: dict[str, str] = field(default_factory=dict)
    # role -> the translatable name of the module's OWN definition of that operator
    # (`cxx_operator_new`): cpp_classes exports it under the mangled symbol, so the operator
    # is Rust too and no C++ half has to stay behind to provide it (cicero's cicbase.cpp).
    allocator_fns: dict[str, str] = field(default_factory=dict)
    # File-scope typedefs of the module's .cpp files, as (file, text): main.cpp's
    # `typedef HWND (WINAPI *FN_HtmlHelpW)(..)`. A header's are the island's.
    typedefs: list[tuple[str, str]] = field(default_factory=list)
    # Each spelling of a template instantiation (cpp_templates.instance_key) -> the concrete
    # class that lays it out (`CUiWindow<CTreeView>` -> `CUiWindow_CTreeView`).
    instances: dict[str, str] = field(default_factory=dict)
    # The compile's `-DNAME=VALUE` macros: mmcshext's IDR_EXTRACTICON is defined by its
    # CMakeLists, not a header, so the island has no constant for it.
    defines: dict[str, str] = field(default_factory=dict)
    # A module's own `typedef CWinTraits<style, exStyle> Name;` -> [style, exStyle] as
    # written: stobject's CMessageWndClass, which its CWindowImpl names as the traits.
    win_traits: dict[str, list[str]] = field(default_factory=dict)
    # Object-map classes ANOTHER crate implements (cpp_app.fold_extern_classes): class ->
    # {"symbol": its exported creator, "arity": 2 (riid, ppv) or 3 (outer, riid, ppv),
    # "declares": its DECLARE_* macros}. The class itself is not in `classes`.
    extern_classes: dict[str, dict] = field(default_factory=dict)

    def to_json(self) -> str:
        return json.dumps(asdict(self), indent=1, sort_keys=True)

    @classmethod
    def from_json(cls, text: str) -> ModuleModel:
        raw = json.loads(text)
        out = cls()
        for name, c in raw["classes"].items():
            c["bases"] = [Base(**b) for b in c["bases"]]
            c["fields"] = [Field(**f) for f in c["fields"]]
            methods = []
            for m in c["methods"]:
                m["params"] = [Param(**p) for p in m["params"]]
                m["body"] = tuple(m["body"]) if m["body"] else None
                m["inits"] = [tuple(i) for i in m["inits"]]
                m["lowered_inits"] = [tuple(i) for i in m["lowered_inits"]]
                methods.append(Method(**m))
            c["methods"] = methods
            c["constants"] = [tuple(k) for k in c.get("constants", [])]
            c["template_args"] = [tuple(k) for k in c.get("template_args", [])]
            if c["msg_map"] is not None:
                c["msg_map"] = [MsgMapEntry(**e) for e in c["msg_map"]]
            if c.get("com_map") is not None:
                c["com_map"] = [MsgMapEntry(**e) for e in c["com_map"]]
            out.classes[name] = ClassModel(**c)
        out.globals = [GlobalVar(**g) for g in raw["globals"]]
        out.functions = [FreeFunc(**f) for f in raw.get("functions", [])]
        out.enums = [
            EnumModel(
                e["name"],
                e["underlying"],
                [tuple(m) for m in e["members"]],
                e["file"],
                e.get("scoped", False),
            )
            for e in raw.get("enums", [])
        ]
        out.allocators = raw.get("allocators", {})
        out.allocator_fns = raw.get("allocator_fns", {})
        out.typedefs = [tuple(t) for t in raw.get("typedefs", [])]
        out.instances = raw.get("instances", {})
        out.defines = raw.get("defines", {})
        out.win_traits = raw.get("win_traits", {})
        out.extern_classes = raw.get("extern_classes", {})
        return out


_ALLOC_ROLE = [
    (re.compile(r"void \*\(size_t\)"), "{op}"),
    (re.compile(r"void \*\(size_t, const (\w+) &\) noexcept"), "{op}:{tag}"),
    (re.compile(r"void \(void \*\)(?: noexcept)?"), "{op}"),
]


def allocator_role(name: str, qual_type: str) -> str | None:
    """`operator new` + `void *(size_t, const CicNoThrow &) noexcept` -> "new:CicNoThrow".
    None for a shape nothing calls by role (sized delete, placement into a buffer)."""
    op = name.removeprefix("operator ").replace(" ", "")
    if op not in ("new", "new[]", "delete", "delete[]"):
        return None
    # portcls's `void __cdecl operator delete(PVOID ptr)` is `void (PVOID) noexcept` to clang,
    # with no desugared form: the kernel module's own delete went unseen and cpp_free called
    # the link-failing sentinel. PVOID is void * on every target; cdecl is the default.
    qual_type = re.sub(r"\bPVOID\b", "void *", qual_type)
    qual_type = qual_type.replace(" __attribute__((cdecl))", "")
    for pat, role in _ALLOC_ROLE:
        m = pat.fullmatch(qual_type)
        if m and (op.startswith("new") == ("size_t" in qual_type)):
            return role.format(op=op, tag=m.group(1) if m.groups() else "")
    return None


# ---------------------------------------------------------------------------------------
# AST helpers
# ---------------------------------------------------------------------------------------


_TEMPLATE_USE_RE = re.compile(r"\b(?:\w+::)*\w+\s*<")


def _instance_spellings(written: str, desugared: str) -> list[tuple[str, str]]:
    """Pair each template-id in `written` with its counterpart in `desugared`, in order:
    `CLocalPtr<WCHAR> *` / `CLocalPtr<wchar_t> *` -> [("CLocalPtr<WCHAR>",
    "CLocalPtr<wchar_t>")]. Only when both spell the same templates in the same order."""

    def ids(text: str) -> list[str]:
        out = []
        for m in _TEMPLATE_USE_RE.finditer(text):
            j, depth = m.end(), 1
            while j < len(text) and depth:
                depth += (text[j] == "<") - (text[j] == ">")
                j += 1
            if not depth:
                out.append(text[m.start() : j])
        return out

    a, b = ids(written), ids(desugared)
    if len(a) != len(b) or any(short_name(x) != short_name(y) for x, y in zip(a, b, strict=True)):
        return []
    return list(zip(a, b, strict=True))


def _template_args(spec: dict) -> list[str]:
    """A ClassTemplateSpecializationDecl's arguments as written by clang: a type's spelling,
    an integer's value."""
    out = []

    def take(args: list) -> None:
        for a in args:
            if a.get("kind") != "TemplateArgument":
                continue
            if "type" in a:
                out.append(a["type"]["qualType"])
            elif "value" in a:
                out.append(str(a["value"]))
            elif "decl" in a and a["decl"].get("name"):
                # A pointer-to-object argument: atlcom.h's `IConnectionPointImpl<T, const IID
                # *piid>`, written `&DIID_DWebBrowserEvents2` (browseui's CShellBrowser).
                out.append("&" + a["decl"]["name"])
            elif a.get("inner") and all(i.get("kind") == "TemplateArgument" for i in a["inner"]):
                # A pack (`template<typename... Interfaces>`, portcls's CUnknownImpl): its
                # arguments, in order, as if written one by one.
                take(a["inner"])
            else:
                raise CppModelError(
                    f"template {spec.get('name')}: an argument that is neither a type nor a value"
                )

    take(spec.get("inner", []))
    return out


def _signature_from_ast(n: dict) -> str:
    """`int fnFileClose(INT_PTR hf)`: a FunctionDecl's declarator from its type and parameter
    names, with its calling convention as winnt.h spells it."""
    qt = _fn_type(n)
    params = []
    for i, p in enumerate(x for x in n.get("inner", []) if x.get("kind") == "ParmVarDecl"):
        t, name = p["type"]["qualType"], p.get("name", f"arg{i}")
        # A reference/pointer to an array or function spells its name inside: `(&Base)[260]`.
        # clang writes an instantiated one without the parentheses (`const char &[4]`).
        m = re.fullmatch(r"(.*?)\(?([&*])\)?(\[.*\]|\(.*\))", t)
        params.append(f"{m.group(1)}({m.group(2)}{name}){m.group(3)}" if m else f"{t} {name}")
    cc = " WINAPI" if "stdcall" in qt else ""
    static = "static " if n.get("storageClass") == "static" else ""
    return f"{static}{_return_type(qt)}{cc} {n['name']}({', '.join(params) or 'void'})"


def _template_param_names(tmpl: dict) -> list[str]:
    return [
        p.get("name", f"__param{i}")
        for i, p in enumerate(
            p
            for p in tmpl.get("inner", [])
            if p.get("kind")
            in ("TemplateTypeParmDecl", "NonTypeTemplateParmDecl", "TemplateTemplateParmDecl")
        )
    ]


def _template_defaults(tmpl: dict) -> list[tuple[str, ...] | None]:
    """Each template parameter's default argument -- its spelling then clang's desugared
    form, or an integer's value -- None if it has none."""
    out: list[tuple[str, ...] | None] = []
    for p in tmpl.get("inner", []):
        if p.get("kind") not in ("TemplateTypeParmDecl", "NonTypeTemplateParmDecl"):
            continue
        d = p.get("defaultArg")
        if d is None:
            out.append(None)
        elif "type" in d:
            t = d["type"]
            out.append(tuple(x for x in (t["qualType"], t.get("desugaredQualType")) if x))
        else:
            v = _const_value(p) if p.get("inner") else None
            out.append(None if v is None else (str(v),))
    return out


_STDCALL_SPELLED = re.compile(
    r"\b(?:CALLBACK|WINAPI|APIENTRY|__stdcall|PASCAL|NTAPI|STDMETHODCALLTYPE)\b"
)


def _signature_key(n: dict, typedefs: dict[str, str] | None = None) -> str:
    """A function's type with its typedefs resolved, so one function declared through two
    spellings is one signature: fontext's precomp.h says `PCWSTR` and fontext.cpp `LPCWSTR`,
    and the two "overloads" `DoGetFontTitle__0`/`__1` left the caller naming one nobody
    defined. A real overload (`Fill(.., COLORREF)` / `Fill(.., HBRUSH)`) still differs."""
    params = [x for x in n.get("inner", []) if x.get("kind") == "ParmVarDecl"]
    if not params:
        t = n.get("type", {})
        return t.get("desugaredQualType") or t.get("qualType", "")
    # C++ overloads on the parameter list alone, so that is the key; clang desugars each
    # parameter's typedef (`PCWSTR` -> `const wchar_t *`), not the function type's.
    # clang desugars only the OUTER type: portcls's private.hpp declares
    # `NewPortPinDMus(PPORTPINDMUS *)` -- a pointer, so no desugaring at all -- and
    # pin_dmus.cpp defines `NewPortPinDMus(IPortPinDMus **)`. One function, not two: every
    # typedef name inside is resolved through the TU's typedefs, and an elaborated keyword
    # is spelling too.
    td = typedefs or {}

    def canon(t: str) -> str:
        def one(m: re.Match) -> str:
            name, seen = m.group(0), set()
            while name in td and name not in seen:
                seen.add(name)
                name = td[name]
            return name

        for _ in range(4):
            t = re.sub(r"\b[A-Za-z_]\w*\b", one, t)
        t = re.sub(r"\b(?:struct|class|union|enum)\s+", "", t)
        t = re.sub(r"\s*([*&])\s*", r"\1", t)  # `IPortPinDMus * *` is `IPortPinDMus**`
        return re.sub(r"\s+", " ", t).strip()

    return (
        "("
        + ", ".join(
            canon(
                p.get("type", {}).get("desugaredQualType") or p.get("type", {}).get("qualType", "")
            )
            for p in params
        )
        + ")"
    )


def _spell_stdcall(sig: str, name: str, qual_type: str) -> str:
    """A free function's declarator with its stdcall written out. `STDAPI_(BOOL) DllMain(..)`
    is `EXTERN_C BOOL STDAPICALLTYPE`, but the macro hides that: stobject's DllMain came
    back `extern "C"`, which on i386 leaves the loader's 12 bytes on the stack. The macro
    becomes its expansion, and any other stdcall clang's (i386) type reports but the text
    does not say gets `__stdcall` before the name."""
    sig = re.sub(r"\bSTDAPI_\(\s*([^()]*?)\s*\)", r"\1 WINAPI", sig, count=1)
    sig = re.sub(r"\bSTDAPI\b", "HRESULT WINAPI", sig, count=1)
    head = sig.split(f"{name}(", 1)[0] if f"{name}(" in sig else sig
    if "stdcall" in qual_type and not _STDCALL_SPELLED.search(head):
        sig = re.sub(rf"\b{re.escape(name)}(?=\s*\()", f"__stdcall {name}", sig, count=1)
    return sig


def _file_of(node: dict, key: str = "loc") -> str | None:
    loc = node.get(key, {})
    if key == "range":
        loc = loc.get("begin", {})
    return cdp._loc(loc).get("_file")


_PACK_RE = re.compile(
    r"^[ \t]*#[ \t]*(?:include[ \t]*[<\"](?P<inc>pshpack(?P<incn>\d+)|poppack)\.h[>\"]"
    r"|pragma[ \t]+pack[ \t]*\((?P<args>[^)]*)\))",
    re.M,
)


def pragma_pack_at(text: str) -> int | None:
    """The `#pragma pack` value in force at the end of `text` (pshpackN.h pushes N,
    poppack.h pops), or None when natural alignment is."""
    stack: list[int | None] = []
    cur: int | None = None
    for m in _PACK_RE.finditer(text):
        if m.group("inc"):
            if m.group("incn"):
                stack.append(cur)
                cur = int(m.group("incn"))
            else:
                cur = stack.pop() if stack else None
            continue
        args = [a.strip() for a in m.group("args").split(",") if a.strip()]
        nums = [int(a) for a in args if a.isdigit()]
        if args and args[0] == "push":
            stack.append(cur)
            cur = nums[0] if nums else cur
        elif args and args[0] == "pop":
            cur = stack.pop() if stack else None
        else:
            cur = nums[0] if nums else None  # `pack()` restores the default
    return cur


def _span(node: dict) -> tuple[str, int, int] | None:
    """(file, begin, end-exclusive) of a node's source range, at its EXPANSION site."""
    rng = node.get("range")
    if not rng:
        return None
    b, e = cdp._loc(rng["begin"]), cdp._loc(rng["end"])
    if "offset" not in b or "offset" not in e or b.get("_file") != e.get("_file"):
        return None
    return b["_file"], b["offset"], e["offset"] + e.get("tokLen", 0)


class _Sources:
    def __init__(self) -> None:
        self._cache: dict[str, bytes] = {}

    def typedef_text(self, span: tuple[str, int, int] | None) -> str | None:
        """A typedef through its `;`: clang's range for a function-pointer typedef ENDS at
        the name (`typedef HWND (WINAPI *FN_HtmlHelpW`), short of its parameter list."""
        if span is None or self.text(span) is None:
            return None
        f, b, _e = span
        data = self._cache[f]
        depth, i = 0, b
        while i < len(data):
            c = data[i : i + 1]
            depth += (c in (b"(", b"{")) - (c in (b")", b"}"))
            if c == b";" and depth == 0:
                return data[b : i + 1].decode("utf-8", errors="replace")
            i += 1
        return None

    def node_text(self, node: dict) -> str | None:
        span = self.node_span(node)
        return None if span is None else self.text(span)

    def node_span(self, node: dict) -> tuple[str, int, int] | None:
        """A node's source span. A function-like MACRO call (`RGB(255, 255, 255)` as an
        initializer) has its expansion END reported at the macro NAME by clang's JSON, so
        the span is just `RGB`: extend it through the call's balanced parentheses. The
        lowering needs this as much as the text does: a ctor init lowered over the short
        span came out as `m_rgbBack = RGB;`."""
        span = _span(node)
        text = self.text(span)
        if span is None or text is None:
            return span
        end = (node.get("range") or {}).get("end", {})
        if "expansionLoc" not in end or not re.fullmatch(r"[\s\S]*\b\w+", text):
            return span
        f, b, e = span
        data = self._cache[f]
        i = e
        while i < len(data) and data[i : i + 1] in (b" ", b"\t"):
            i += 1
        if data[i : i + 1] != b"(":
            return span
        depth = 0
        while i < len(data):
            c = data[i : i + 1]
            depth += (c == b"(") - (c == b")")
            i += 1
            if depth == 0:
                return f, b, i
        return span

    def text(self, span: tuple[str, int, int] | None) -> str | None:
        if span is None:
            return None
        f, b, e = span
        if f not in self._cache:
            self._cache[f] = Path(f).read_bytes()
        return self._cache[f][b:e].decode("utf-8", errors="replace")


_FN_TYPE_RE = re.compile(r"^(?P<ret>.*?)\s*\((?P<params>.*)\)(?P<quals>[^()]*)$")


def _fn_type(n: dict) -> str:
    """A function decl's type with its parameter list: `static EVT_WDFDEVICE_WDM_IRP_PREPROCESS
    EvtShutdown;` (usbhub3) declares a method through a FUNCTION TYPEDEF, whose qualType is
    the bare typedef name -- `_return_type` found no `(` and said "void", so the lowering told
    the model `void HubFdo__EvtShutdown(..)` for an NTSTATUS callback. The desugared type
    spells it out."""
    t = n.get("type", {})
    qt = t.get("qualType", "")
    return qt if "(" in qt else t.get("desugaredQualType") or qt


def _return_type(qual_type: str) -> str:
    m = _FN_TYPE_RE.match(qual_type)
    return m.group("ret").strip() if m else "void"


def _is_const_method(qual_type: str) -> bool:
    m = _FN_TYPE_RE.match(qual_type)
    return bool(m and re.search(r"\bconst\b", m.group("quals")))


_MSG_MAP_RE = re.compile(r"BEGIN_MSG_MAP\s*\(\s*\w+\s*\)(?P<body>.*?)END_MSG_MAP\s*\(\s*\)", re.S)
_MSG_ENTRY_RE = re.compile(r"\b([A-Z][A-Z0-9_]+)\s*\(((?:[^()]|\([^()]*\))*)\)")


def parse_msg_map(class_text: str) -> list[MsgMapEntry] | None:
    """The BEGIN_MSG_MAP entries, in order. ATL dispatches FIRST MATCH, so order is
    semantics: two handlers for one message means the second is dead unless the first sets
    bHandled = FALSE."""
    m = _MSG_MAP_RE.search(class_text)
    if m is None:
        return None
    body = re.sub(r"//[^\n]*|/\*.*?\*/", "", m.group("body"), flags=re.S)
    return [
        MsgMapEntry(e.group(1), [a.strip() for a in _split_top(e.group(2))])
        for e in _MSG_ENTRY_RE.finditer(body)
    ]


_COM_MAP_RE = re.compile(r"BEGIN_COM_MAP\s*\(\s*\w+\s*\)(?P<body>.*?)END_COM_MAP\s*\(\s*\)", re.S)


_CONN_MAP_RE = re.compile(
    r"BEGIN_CONNECTION_POINT_MAP\s*\(\s*\w+\s*\)(?P<body>.*?)END_CONNECTION_POINT_MAP\s*\(\s*\)",
    re.S,
)


def parse_conn_map(class_text: str) -> list[str] | None:
    """The CONNECTION_POINT_ENTRY(iid) arguments of a BEGIN_CONNECTION_POINT_MAP, in order.
    The macro expands to `GetConnMap`, which `_method` drops as macro-generated; cpp_app
    renders the map (offsets of the matching IConnectionPointImpl bases) instead."""
    m = _CONN_MAP_RE.search(class_text)
    if m is None:
        return None
    body = re.sub(r"//[^\n]*|/\*.*?\*/", "", m.group("body"), flags=re.S)
    out = []
    for e in _MSG_ENTRY_RE.finditer(body):
        if e.group(1) != "CONNECTION_POINT_ENTRY":
            raise CppModelError(f"connection point map entry {e.group(1)}: not ATL's")
        out.append(e.group(2).strip())
    return out


def parse_com_map(class_text: str) -> list[MsgMapEntry] | None:
    """The BEGIN_COM_MAP entries, in order: QueryInterface walks them FIRST MATCH, and
    `IID_IUnknown` answers with the first one's interface."""
    m = _COM_MAP_RE.search(class_text)
    if m is None:
        return None
    body = re.sub(r"//[^\n]*|/\*.*?\*/", "", m.group("body"), flags=re.S)
    return [
        MsgMapEntry(e.group(1), [a.strip() for a in _split_top(e.group(2))])
        for e in _MSG_ENTRY_RE.finditer(body)
    ]


# What CComObject<T> declares over a class with a COM map: the IUnknown its vtables call.
_COM_OBJECT_UNKNOWN = (
    ("QueryInterface", [Param("riid", "REFIID"), Param("ppvObject", "void **")], "HRESULT"),
    ("AddRef", [], "ULONG"),
    ("Release", [], "ULONG"),
)


_ATL_DECLARE_RE = re.compile(r"\b(DECLARE_[A-Z_]+)\s*\(((?:[^()]|\([^()]*\))*)\)")


def parse_atl_declares(class_text: str) -> dict[str, str]:
    """The class's own `DECLARE_*(..)` lines (not a nested class's), name -> arguments."""
    body = re.sub(r"//[^\n]*|/\*.*?\*/", "", class_text, flags=re.S)
    brace = body.find("{")
    if brace < 0:
        return {}
    # Blank out nested braces' contents (member bodies, nested classes) at depth > 1.
    depth, own = 0, []
    for ch in body[brace:]:
        if ch == "{":
            depth += 1
        own.append(ch if depth <= 1 else " ")
        if ch == "}":
            depth -= 1
    return {m.group(1): m.group(2).strip() for m in _ATL_DECLARE_RE.finditer("".join(own))}


def _add_com_object_unknown(cls: ClassModel) -> None:
    """`CComObject<T>`'s QueryInterface/AddRef/Release, as members of T: body-less (nothing is
    translated), rendered by cpp_app's COM-object glue, found by the interface vtables and by
    a body's `p->AddRef()` like any member."""
    for name, params, ret in _COM_OBJECT_UNKNOWN:
        if not cls.method(name):
            m = Method(name, "method", list(params), ret)
            m.rust_name = name
            cls.methods.append(m)


def _split_top(text: str) -> list[str]:
    """Split on top-level commas. `<>` nests too: a map entry's template argument
    (`CHAIN_MSG_MAP(CBase<CCanvasWindow, x>)`) is one argument."""
    out, depth, cur = [], 0, []
    for ch in text:
        if ch in "([{<":
            depth += 1
        elif ch in ")]}>":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur))
            cur = []
            continue
        cur.append(ch)
    if "".join(cur).strip():
        out.append("".join(cur))
    return out


# Classes outside the module a module class derives from, by the header that defines them.
EXTERNAL_CLASSES = {
    "CWindow": "sdk/lib/atl/atlwin.h",
    # atltypes.h: value types over the SDK structs (CRect : tagRECT), used by value.
    "CRect": "sdk/lib/atl/atltypes.h",
    "CPoint": "sdk/lib/atl/atltypes.h",
    "CSize": "sdk/lib/atl/atltypes.h",
    # atlbase.h: CRegKey holds an HKEY, which is island-NOMINAL: translated per module, it
    # uses that module's own HKEY rather than a shared crate's guess at it.
    "CRegKey": "sdk/lib/atl/atlbase.h",
    # ReactOS's RAII wait cursor: its ctor/dtor swap the cursor, so it must be modeled, not
    # stubbed. Its static members are DECLSPEC_SELECTANY zero/NULL.
    "CWaitCursor": "sdk/include/reactos/ui/CWaitCursor.h",
    # shellutils.h's IObjectWithSite implementation (browseui's CRegTreeOptions derives it):
    # a site pointer and a virtual destructor that releases it.
    "CObjectWithSiteBase": "sdk/include/reactos/shellutils.h",
    # atlimage.h: mspaint calls CImage's STATIC GetImporterFilterString/
    # GetExporterFilterString (GDI+ codec lists); only what is reached is translated.
    "CImage": "sdk/lib/atl/atlimage.h",
    # rosctrls.h: header-only common-control wrappers over CWindow (no data of their own).
    # certmgr hand-ported its slice before these were modeled; rapps derives from them, and
    # CToolbar<TItemData> is a template, laid out per instantiation like a module one.
    "CListView": "sdk/include/reactos/ui/rosctrls.h",
    "CToolbar": "sdk/include/reactos/ui/rosctrls.h",
    "CStatusBar": "sdk/include/reactos/ui/rosctrls.h",
    "CTreeView": "sdk/include/reactos/ui/rosctrls.h",
    "CTooltips": "sdk/include/reactos/ui/rosctrls.h",
    # GDI+'s C++ API (psdk gdiplus*.h): header-only wrappers over the flat Gdip* exports.
    # rapps draws its screenshot preview with Graphics/SolidBrush/Bitmap.
    "GdiplusBase": "sdk/include/psdk/gdiplusbase.h",
    "Graphics": "sdk/include/psdk/gdiplusgraphics.h",
    "Image": "sdk/include/psdk/gdiplusheaders.h",
    "Bitmap": "sdk/include/psdk/gdiplusheaders.h",
    "Brush": "sdk/include/psdk/gdiplusbrush.h",
    "SolidBrush": "sdk/include/psdk/gdiplusbrush.h",
    "Color": "sdk/include/psdk/gdipluscolor.h",
    "GdiplusStartupInput": "sdk/include/psdk/gdiplusinit.h",
}
# ATL's window templates are, for layout and member lookup, their CWindow: the template's own
# machinery (thunk, Create, DefWindowProc, message routing) is atl_rust::win plus the per-class
# glue cpp_app generates, never a translated body.
ATL_BASE_ALIASES = {
    "CWindowImpl": "CWindow",
    "CDialogImpl": "CWindow",
    "CWindowImplBaseT": "CWindow",
    "CDialogImplBaseT": "CWindow",
    # ReactOS rosdlgs.h: `CPropertyPageImpl<T> : CDialogImplBaseT<CWindow>`. Its `m_psp` is not
    # a field here -- comctl32 copies the page at CreatePropertySheetPage, so the glue builds it
    # on the stack (atl_rust::win::create_property_page).
    "CPropertyPageImpl": "CWindow",
}
# Their methods a subclass calls through an implicit `this`: they stay on the object, where the
# generated glue answers them, instead of resolving to CWindow (whose `Create` takes a class
# name -- a different function).
ATL_IMPL_METHODS = cpp_lower.ATL_IMPL_METHODS


def short_name(name: str) -> str:
    return name.split("<")[0].split("::")[-1].strip()


# ATL's window-implementation classes whose DATA (`m_pCurrentMsg`, `m_dwState`,
# `m_pfnSuperWindowProc`) a body can reach; cpp_app renders it as one `__atl_win` field on the
# class deriving from the template (base_path routes members of these there).
ATL_WINDOW_STATE_OWNERS = frozenset(
    {"CWindowImplRoot", "CWindowImplBaseT", "CWindowImplBase", "CDialogImplBaseT"}
)
ATL_WINDOW_STATE_FIELD = "__atl_win"
_ATL_WINDOW_STATE_TEMPLATES = frozenset({"CWindowImpl", "CDialogImpl", "CPropertyPageImpl"})

# Which template argument of an ATL window template is its TBase (the class it derives from).
_ATL_TBASE_ARG = {"CWindowImpl": 1, "CDialogImpl": 1, "CWindowImplBaseT": 0}


def atl_base_alias(name: str) -> str:
    """A base's short name for layout and member lookup: an ATL window template is its TBase
    -- CWindow by default, but rapps' `CWindowImpl<CAppsListView, CListView>` derives from
    rosctrls' CListView, whose methods the class calls as its own."""
    t = short_name(name)
    if t not in ATL_BASE_ALIASES:
        return t
    k = _ATL_TBASE_ARG.get(t)
    if k is not None and "<" in name:
        args = _split_top(name[name.index("<") + 1 : name.rindex(">")])
        if len(args) > k:
            return short_name(args[k])
    return ATL_BASE_ALIASES[t]


def _sig(m: Method) -> str:
    """A signature with qualification dropped: `A::B` and `B` name one type here."""
    return re.sub(r"\b\w+::", "", m.signature_key).replace(" ", "")


def _const_value(node: dict) -> int | None:
    """An enumerator's value as clang folded it (a ConstantExpr's `value`), or None."""
    for x in node.get("inner", []):
        if "value" in x:
            try:
                return int(x["value"])
            except ValueError:
                return None
        v = _const_value(x)
        if v is not None:
            return v
    return None


def _bitfield_width(field: dict) -> int:
    """A bit-field FieldDecl's width: its first child is the width expression, which clang
    folds (a ConstantExpr's `value`). Loud when it does not: a guessed width is a layout."""
    inner = field.get("inner") or []
    width = _const_value({"inner": inner[:1]}) if inner else None
    if width is None:
        raise CppModelError(f"bit-field {field.get('name')}: clang gave no folded width")
    return width


#: Rust keywords no `r#` can escape (`r#Self` is an error, not an identifier). C++ has none
#: of them, so in a module's C++ each is an ordinary name: ucx01000's `UcxPipe* Self;` and
#: smengine.h's `Machine* Self()`.
RUST_UNRAWABLE = ("Self", "self", "super", "crate")


def rename_rust_reserved(model: ModuleModel) -> list[str]:
    """Every member, parameter and use named by RUST_UNRAWABLE gets a trailing `_`, in the
    model and in every lowered body, so the struct, the signatures and the text a worker
    translates agree. Lowering emits no Rust of its own (`this_->Self()`), so `Self`/`super`/
    `crate` are renamed as whole words; `self`, which a body may plausibly mention in a
    comment, only as a member access or call. Returns what it renamed, for the log."""
    done: list[str] = []
    whole = re.compile(r"(?<![\w$])(Self|super|crate)(?![\w$])")
    member = re.compile(r"((?:->|\.|::)\s*)self(?![\w$])|(?<![\w$])self(?=\s*\()")

    def text(t: str | None) -> str | None:
        if not t:
            return t
        t = whole.sub(lambda m: m.group(1) + "_", t)
        return member.sub(lambda m: (m.group(1) or "") + "self_", t)

    def name(n: str, where: str) -> str:
        if n in RUST_UNRAWABLE:
            done.append(f"{where}{n}")
            return n + "_"
        return n

    for cls in model.classes.values():
        for f in cls.fields:
            f.name = name(f.name, f"{cls.qualified}::")
            f.default_init = text(f.default_init)
        for m in cls.methods:
            m.name = name(m.name, f"{cls.qualified}::")
            if m.rust_name in RUST_UNRAWABLE:
                m.rust_name += "_"
            for prm in m.params:
                prm.name = name(prm.name, f"{cls.qualified}::{m.name}(") if prm.name else prm.name
            m.lowered = text(m.lowered)
            m.lowered_inits = [(text(a) or a, text(b) or b) for a, b in m.lowered_inits]
    for fn in model.functions:
        fn.lowered = text(fn.lowered) or fn.lowered
    for g in model.globals:
        g.init = text(g.init)
    return done


def _assign_names(cls: ClassModel) -> None:
    """Rust has no overloading: the Nth overload of a name is `name__N` (declaration order),
    constructors are `__ctor_N`, the destructor `__dtor`. Unique names stay as written."""
    counts: dict[str, int] = {}
    for m in cls.methods:
        counts[m.name] = counts.get(m.name, 0) + 1
    seen: dict[str, int] = {}
    ctor = 0
    for m in cls.methods:
        if m.kind == "ctor":
            m.rust_name = f"__ctor_{ctor}"
            ctor += 1
        elif m.kind == "dtor":
            m.rust_name = "__dtor"
        elif m.kind == "operator":
            op = m.name[len("operator") :].strip()
            # A conversion operator (`operator HWND`) is `op_to_HWND`; cpp_lower calls it
            # where C++ converts implicitly.
            conv = "op_to_" + re.sub(r"\W+", "_", op).strip("_")
            m.rust_name = _OPERATOR_NAMES.get(
                op, conv if re.match(r"[A-Za-z_]", op) else "op_unknown"
            )
            # Overloads (framedyn's seven CHString::operator=) need distinct names like any
            # other method: one shared `op_assign` made the synthetic TU define seven C
            # functions of one name, and the class seven methods of one name.
            if counts[m.name] > 1:
                m.rust_name = f"{m.rust_name}__{seen.get(m.name, 0)}"
        elif counts[m.name] > 1:
            m.rust_name = f"{m.name}__{seen.get(m.name, 0)}"
        else:
            m.rust_name = m.name
        seen[m.name] = seen.get(m.name, 0) + 1


_OPERATOR_NAMES = {
    "==": "op_eq",
    "!=": "op_ne",
    "=": "op_assign",
    "<": "op_lt",
    ">": "op_gt",
    "<=": "op_le",
    ">=": "op_ge",
    "[]": "op_index",
    "()": "op_call",
    "+": "op_add",
    "-": "op_sub",
    "+=": "op_add_assign",
    "-=": "op_sub_assign",
    "*": "op_deref",
    "->": "op_arrow",
    "!": "op_not",
}


def _ctor_args(text: str | None, names: tuple[str, ...]) -> str | None:
    """Normalize an initializer's source text to what the C++ WROTE.

    clang's range for a construct-expression covers the declarator: a global
    `audio_format UNKNOWN_FORMAT(0, 0, 0);` reads `UNKNOWN_FORMAT(0, 0, 0)`, and an implicit
    default construction (`OPENFILENAME ofn;`, or a base class the init list never names)
    reads as the bare name. The first becomes `(0, 0, 0)`; the second becomes None, which
    means value-initialized, exactly as the C++ default does.
    """
    if text is None:
        return None
    t = text.strip()
    for n in names:
        if t == n:
            return None
        if t.startswith(n) and t[len(n) :].lstrip().startswith(("(", "{")):
            return t[len(n) :].strip()
        # A templated base, named with the PATTERN's arguments in the source and the
        # instance's in clang's type: `CIC_IMCC_LOCK<T_DATA>(hIMCC)` for base
        # `CIC_IMCC_LOCK<tagCOMPOSITIONSTRING>`. Unstripped, the prologue took the first and
        # last characters for the parentheses: `__ctor_0(IC_IMCC_LOCK<T_DATA>(hIMCC)`.
        head = n.split("<", 1)[0].strip()
        m = re.match(rf"{re.escape(head)}\s*<[^(){{}};]*>\s*(?=[({{])", t) if "<" in n else None
        if m is not None and head:
            return t[m.end() :].strip()
    return t


# ---------------------------------------------------------------------------------------
# extraction
# ---------------------------------------------------------------------------------------


def _method_kind(node: dict) -> str:
    k = node["kind"]
    if k == "CXXConstructorDecl":
        return "ctor"
    if k == "CXXDestructorDecl":
        return "dtor"
    if node.get("name", "").startswith("operator"):
        return "operator"
    return "method"


_METHOD_KINDS = ("CXXMethodDecl", "CXXConstructorDecl", "CXXDestructorDecl", "CXXConversionDecl")


class _Extractor:
    def __init__(self, repo: Path, module_dir: Path, own: tuple[Path, ...] = ()) -> None:
        self.repo = repo
        self.module_dir = str(module_dir.resolve())
        # Headers outside the module dir whose C++ the module OWNS: its classes, templates
        # and inline bodies are modelled, instantiated and lowered as the module's own.
        # ucx01000/usbhub3 derive their state machines from sdk/include/reactos/drivers/
        # usb3/smengine.h's SmMachine<Machine, Event>, a CRTP engine no Rust layout exists for.
        self.own = frozenset(str(p.resolve()) for p in own)
        self.src = _Sources()
        self.model = ModuleModel()
        self.unicode = False  # the TU compiles with -DUNICODE: TEXT("x") is L"x"
        # Per TU: decl ids mean nothing outside the AST that produced them.
        self.by_id: dict[str, str] = {}  # record decl id -> qualified class name
        self.decls: dict[str, cpp_lower.DeclInfo] = {}
        self._anon_seen: set[str] = set()
        self._anon_registered: set[str] = set()
        self._fn_defaults: dict[str, list[str | None]] = {}
        self._overloads: dict[str, list[str]] = {}
        self.method_by_id: dict[str, Method] = {}
        # Every file-scope typedef seen (`WCHAR` -> `wchar_t`): instance keys (canon_key).
        self.typedef_map: dict[str, str] = {}
        # Aggregate layouts for _init_tree: a record's fields in declared order, each
        # (Rust field name, the anonymous member's own fields or None); by tag/typedef name.
        self.records: dict[str, list[tuple[str, list | None]]] = {}
        self._record_ids: dict[str, list[tuple[str, list | None]]] = {}
        self._typedef_record: dict[str, str] = {}
        self.typedef_nodes: dict[str, dict] = {}
        # (function template, instantiation type) -> its free function's name.
        self._fn_instances: dict[tuple[str, str], str] = {}
        # (Method | FreeFunc, CompoundStmt node, this class) to lower once the TU is walked:
        # a body can name a member of a class defined LATER in the same TU.
        self.pending: list[tuple[Method | FreeFunc, dict, str | None]] = []
        self.pending_inits: list[tuple[Method, str, dict, str]] = []
        self._c_linkage = False  # walking inside `extern "C" { .. }`
        # Method decls whose body is out of line in the TU being walked (per TU: ids are).
        self.defined_out_of_line: set[str] = set()
        # Hand-written C++ COM interfaces from headers outside the module (cicero's cictf.h
        # `struct ITfSysHookSink : IUnknown` with pure STDMETHODs): no IDL, so the island lays
        # them out as `{ _base: IUnknown }` with no Vtbl, and a module class deriving one
        # (msctfime's CicBridge) embedded it with its vptr never set. Seen per TU, recorded
        # only when a module class names one as a base (record_header_interfaces).
        self._header_ifaces: dict[str, tuple[dict, str]] = {}
        self._header_iface_methods: dict[str, str] = {}  # method decl id -> interface

    def record_header_interfaces(self) -> None:
        """Record each header interface a module class derives from (transitively through
        other header interfaces), so the app layer can lay out its vtable as WIDL would.

        A module that only CALLS one counts too: portcls drives its miniports through
        portcls.h's IMiniportWaveCyclicStream, IDmaChannel, IResourceList (43 methods,
        none implemented by a portcls class), and with no record the island's
        `{ _base: IUnknown }` had no method to call -- E0599 at every call site."""
        method_owner = self._header_iface_methods
        called: set[str] = set()
        stack = [body for _, body, _ in self.pending]
        while stack:
            x = stack.pop()
            if not isinstance(x, dict):
                continue
            ref = x.get("referencedMemberDecl")
            if ref in method_owner and method_owner[ref] not in self.model.classes:
                called.add(method_owner[ref])
            stack.extend(x.get("inner", []))
        for name in sorted(called):
            if not any(short_name(q) == name for q in self.model.classes):
                n, scope = self._header_ifaces[name]
                self.record(n, scope, None)
        while True:
            wanted = {
                short_name(b.name)
                for c in self.model.classes.values()
                for b in c.bases
                if short_name(b.name) in self._header_ifaces
                and short_name(b.name) not in {short_name(q) for q in self.model.classes}
            }
            if not wanted:
                return
            for name in sorted(wanted):
                n, scope = self._header_ifaces[name]
                self.record(n, scope, None)

    def mine(self, f: str | None) -> bool:
        if not f:
            return False
        path = str(Path(f).resolve())
        return path.startswith(self.module_dir + "/") or path in self.own

    def external_class(self, n: dict) -> bool:
        """ATL's `CWindow` (atlwin.h), which every CWindowImpl/CDialogImpl subclass is."""
        f = _file_of(n) or ""
        return n.get("name") in EXTERNAL_CLASSES and f.replace("\\", "/").endswith(
            EXTERNAL_CLASSES[n["name"]]
        )

    def rel(self, f: str) -> str:
        return str(Path(f).resolve().relative_to(self.repo.resolve()))

    def win_traits_typedef(self, n: dict) -> None:
        """Records `typedef CWinTraits<A, B> Name;` from its source text: the qualType
        spells the arguments evaluated or as written depending on clang, the text never
        varies."""
        text = self.src.typedef_text(_span(n)) or ""
        m = re.fullmatch(r"\s*typedef\s+CWinTraits\s*<(.*)>\s*(\w+)\s*;?\s*", text, re.S)
        if not m:
            return
        args = [" ".join(a.split()) for a in _split_top(m.group(1))]
        if len(args) != 2:
            raise CppModelError(f"{n['name']}: CWinTraits takes 2 arguments, got {args}")
        self.model.win_traits[m.group(2)] = args

    def walk(self, nodes: list, scope: str = "", record: str | None = None) -> None:
        for n in nodes:
            kind = n.get("kind")
            if kind in ("RecordDecl", "CXXRecordDecl") and n.get("completeDefinition"):
                self._index_record(n)
            if kind == "TypedefDecl" and n.get("name"):
                rid = _record_decl_id(n)
                if rid is not None:
                    self._typedef_record.setdefault(n["name"], rid)
            if kind == "TypedefDecl" and record is None and n.get("name"):
                self.typedef_map.setdefault(n["name"], n.get("type", {}).get("qualType", ""))
                self.typedef_nodes[n.get("id", "")] = n
            if kind == "TypedefDecl" and record is None and self.mine(_file_of(n)):
                self.win_traits_typedef(n)
            if kind in ("NamespaceDecl", "LinkageSpecDecl"):
                inner_scope = f"{scope}{n['name']}::" if n.get("name") else scope
                outer = self._c_linkage
                if kind == "LinkageSpecDecl":
                    self._c_linkage = n.get("language") == "C"
                try:
                    self.walk(n.get("inner", []), inner_scope)
                finally:
                    self._c_linkage = outer
            elif kind == "CXXRecordDecl" and n.get("completeDefinition"):
                if not n.get("isImplicit") and (self.mine(_file_of(n)) or self.external_class(n)):
                    self.record(n, scope, record)
                elif record is None and _header_interface_shape(n, self.repo):
                    self._header_ifaces.setdefault(n["name"], (n, scope))
                    # EVERY TU's copy: clang's node ids are per dump, and a call in the
                    # second TU references that TU's method decls, not the first's
                    # (portcls's IDmaChannel, called from pin_wavecyclic.cpp, went unseen).
                    for c in n.get("inner", []):
                        if c.get("kind") == "CXXMethodDecl" and c.get("id"):
                            self._header_iface_methods[c["id"]] = n["name"]
            elif kind == "ClassTemplateDecl" and record is None:
                self.class_template(n, scope)
            elif kind == "FunctionTemplateDecl" and record is None:
                self.function_template(n)
            elif kind in _METHOD_KINDS and record is None:
                self.out_of_line(n)
            elif (
                kind == "FunctionDecl"
                and record is None
                and n.get("name", "").startswith("operator ")
                and not n.get("isImplicit")
                and ".build-tools" not in (_file_of(n) or "/.build-tools/")
            ):
                # The desugared type too, where clang records one.
                ty = n.get("type", {})
                role = allocator_role(n["name"], ty.get("qualType", "")) or allocator_role(
                    n["name"], ty.get("desugaredQualType", "")
                )
                if role and n.get("mangledName"):
                    # i386 adds the C decoration underscore; rustc adds it itself.
                    self.model.allocators[role] = "_" + n["mangledName"].lstrip("_")
                if self.mine(_file_of(n)):
                    self.free_function(n)
                    if role:
                        self.model.allocator_fns[role] = self.fn_rust_name(n)
            elif kind == "FunctionDecl" and record is None and self.mine(_file_of(n)):
                self._register_function(n)
                self.free_function(n)
            elif (
                kind == "TypedefDecl"
                and record is None
                and self.mine(_file_of(n))
                and (_file_of(n) or "").endswith((".cpp", ".cxx", ".cc"))
            ):
                text = self.src.typedef_text(_span(n))
                src_file = _file_of(n)
                entry = (self.rel(src_file), text) if text and src_file else None
                if entry and entry not in self.model.typedefs:
                    self.model.typedefs.append(entry)
            elif (
                kind == "EnumDecl" and self.mine(_file_of(n)) and (n.get("name") or record is None)
            ):
                # Anonymous too: portcls's miniport_dmus.cpp names its node and pin indices
                # in `enum { eSynthNode = 0, eInputNode };` and its connection table uses
                # them; nothing else would define them.
                self.enum(n)
            elif kind == "VarDecl" and n.get("previousDecl") in self.decls:
                # `CUIFBitmapDC *CUIFBitmapDC::s_phdcDst = NULL;`, a static member's
                # out-of-line definition: every use after it refers to THIS decl's id, and
                # unregistered it left cicero's `CUIFBitmapDC::s_phdcDst` qualified (116
                # unresolved paths on regeneration).
                info = self.decls[n["id"]] = self.decls[n["previousDecl"]]
                # Its initializer is the member's value before any code runs: msctfime's
                # `DWORD TLS::s_dwTlsIndex = (DWORD)-1;` shipped as a static of 0, a TLS
                # index that is valid and somebody else's.
                owner = self.model.classes.get(info.owner)
                field = (
                    next((f for f in owner.fields if f.name == info.name), None) if owner else None
                )
                if field is not None and n.get("init") and n.get("inner"):
                    field.default_init = self.src.node_text(n["inner"][0])
                # `static const SM_EVENT_INFO EventInfo[];` is declared without a bound; the
                # definition's type has it (`const SM_EVENT_INFO[8]`), and a Rust array needs it.
                done = " ".join(n.get("type", {}).get("qualType", "").split())
                if field is not None and field.c_type.endswith("[]") and done.endswith("]"):
                    field.c_type = done
            elif kind == "VarDecl" and record is None and self.mine(_file_of(n)):
                self.global_var(n)

    def class_template(self, n: dict, scope: str) -> None:
        """A module class template: each instantiation clang made is a class of its own.

        The pattern itself is never a class -- its layout depends on its arguments
        (`CUiWindow<T> : .., public T`). An instantiation has the arguments substituted in its
        bases, fields and signatures, and carries the bodies this TU USES (another TU may
        instantiate more of them: _register attaches those).

        Not a template cpp_templates.REGISTRY gives a hand-written generic: cicero's
        `CicArray<T>` is one Rust struct every CTF crate builds against, and instantiating
        it here as `CicArray_CUIFObject` re-ported its methods per argument and broke
        msutb/msctfime's API on cicero's first regeneration."""
        if n.get("name") in cpp_templates.REGISTRY:
            return
        pattern = next((c for c in n.get("inner", []) if c.get("kind") == "CXXRecordDecl"), None)
        if pattern is None or not (self.mine(_file_of(pattern)) or self.external_class(pattern)):
            return
        defaults = _template_defaults(n)
        for spec in n.get("inner", []):
            if spec.get("kind") != "ClassTemplateSpecializationDecl" or not spec.get(
                "completeDefinition"
            ):
                continue
            args = _template_args(spec)
            # An argument equal to its default is bound by the default's SPELLING: clang
            # gives `CToolbar<>`'s argument desugared (`unsigned long`, a width that differs
            # per arch), the header says `DWORD_PTR`.
            for i, a in enumerate(args):
                d = defaults[i] if i < len(defaults) else None
                if d is not None and instance_key(a) in {instance_key(x) for x in d}:
                    args[i] = d[0]
            written = list(args)
            while written and len(written) <= len(defaults):
                d = defaults[len(written) - 1]
                if d is None or written[-1] != d[0]:
                    break
                written.pop()
            name = instance_name(n["name"], written)
            for k in range(len(written), len(args) + 1):
                for form in (args[:k], [self.rewrite(a) for a in args[:k]]):
                    self.model.instances[instance_key(f"{n['name']}<{', '.join(form)}>")] = name
            self.record(spec, scope, None, name=name, template=n["name"])
            params = _template_param_names(n)
            pack = [
                p
                for p in n.get("inner", [])
                if p.get("kind") == "TemplateTypeParmDecl" and p.get("isParameterPack")
            ]
            if (
                pack
                and params
                and params[-1] == pack[-1].get("name")
                and len(args) >= len(params) - 1
            ):
                # A trailing pack binds every remaining argument: CUnknownImpl<IMiniportDMus,
                # IMusicTechnology, IPowerNotify> is Interfaces#0..#2.
                head, pack_name = params[:-1], params[-1]
                params = head + [f"{pack_name}#{i}" for i in range(len(args) - len(head))]
            if len(params) != len(args):
                raise CppModelError(f"template {n['name']}: {len(params)} parameters, {args}")
            self.model.classes[name].template_args = list(zip(params, args, strict=True))

    def instance_sugar(self, nodes: list) -> None:
        """Typedef spellings of an instantiation: clang names `CLocalPtr<WCHAR>`'s
        specialization by its desugared argument (`CLocalPtr<wchar_t>`), while the module's
        text says WCHAR. Every type in the module's own declarations that desugars to a known
        instantiation teaches its written spelling."""
        if not self.model.instances:
            return
        stack = [n for n in nodes if self.mine(_file_of(n))]
        while stack:
            n = stack.pop()
            t = n.get("type")
            if isinstance(t, dict) and "<" in t.get("desugaredQualType", ""):
                for written, sugar in _instance_spellings(t["qualType"], t["desugaredQualType"]):
                    hit = self.model.instances.get(instance_key(sugar))
                    if hit is not None:
                        self.model.instances.setdefault(instance_key(written), hit)
            stack.extend(x for x in n.get("inner", []) if isinstance(x, dict))

    def function_template(self, n: dict) -> None:
        """A module function template (rapps' `template <class T> static CStringW
        BuildPath(const T &Base, LPCWSTR Append)`): each instantiation clang made is a free
        function of its own, `BuildPath__T0`, named in first-seen order and keyed by its
        type so every TU agrees, and calls reach it through the decl map as an overload's do."""
        pattern = next((c for c in n.get("inner", []) if c.get("kind") == "FunctionDecl"), None)
        if pattern is None or not self.mine(_file_of(pattern)):
            return
        for inst in n.get("inner", []):
            if inst.get("kind") != "FunctionDecl" or not any(
                x.get("kind") == "TemplateArgument" for x in inst.get("inner", [])
            ):
                continue
            key = (n["name"], inst.get("type", {}).get("qualType", ""))
            rust = self._fn_instances.setdefault(
                key, f"{n['name']}__T{sum(1 for k in self._fn_instances if k[0] == n['name'])}"
            )
            self.decls[inst["id"]] = cpp_lower.DeclInfo("", "function", n["name"], rust)
            body = next((x for x in inst.get("inner", []) if x["kind"] == "CompoundStmt"), None)
            if body is None or any(f.name == rust for f in self.model.functions):
                continue
            whole = _span(inst)
            if whole is None:
                continue
            ff = FreeFunc(
                rust,
                _signature_from_ast(inst).replace(f" {n['name']}(", f" {rust}(", 1),
                self.rel(whole[0]),
                "",
                inst.get("storageClass") == "static",
            )
            self.model.functions.append(ff)
            self.pending.append((ff, body, None))

    def rewrite(self, text: str) -> str:
        return cpp_templates.rewrite_instances(text, self.model.instances, self.canon_key)

    def canon_key(self, key: str) -> str:
        """An instance key with each argument's typedef names resolved, as clang spells a
        specialization's arguments: `CLocalPtr<WCHAR>` -> `CLocalPtr<wchar_t>`."""
        if "<" not in key:
            return key
        head, args = key.split("<", 1)

        def resolve(m: re.Match) -> str:
            name, seen = m.group(0), set()
            while name in self.typedef_map and name not in seen:
                seen.add(name)
                name = self.typedef_map[name]
            return name

        for _ in range(4):  # typedef chains re-expose names: WCHAR -> wchar_t is one step
            args = re.sub(r"\b[A-Za-z_]\w*\b", resolve, args)
        return instance_key(f"{head}<{args}")

    def resolve_member_typedefs(self) -> None:
        """A class-scope typedef, spelled bare in its class or any class deriving from it, is
        replaced by what it names: ucx01000's `static const State RootHubOn;` (State inherited
        from SmMachine<ControllerResetMachine, CrEvent>) became a static of an unknown type.
        Types and signatures everywhere; in a lowered body only in a pointer/reference
        declarator (`const State* current`), where the name cannot be a value."""
        by_name: dict[str, ClassModel] = {}
        for c in self.model.classes.values():
            by_name.setdefault(c.name, c)
            by_name.setdefault(c.qualified, c)

        def chain(c: ClassModel, seen: frozenset[str] = frozenset()) -> dict[str, str]:
            out: dict[str, str] = {}
            for b in c.bases:
                key = self.rewrite(b.name) if self.model.instances else b.name
                base = by_name.get(key) or by_name.get(key.split("::")[-1])
                if base is not None and base.qualified not in seen:
                    out.update(chain(base, seen | {c.qualified}))
            out.update(c.typedefs)
            return out

        for cls in self.model.classes.values():
            names = chain(cls)
            if not names:
                continue
            word = re.compile(rf"(?<![\w:.])({'|'.join(map(re.escape, names))})(?![\w])")
            decl = re.compile(rf"(?<![\w:.>])({'|'.join(map(re.escape, names))})(?=\s*[*&])")

            def ty(t: str, names: dict[str, str] = names, word: re.Pattern = word) -> str:
                return word.sub(lambda x, names=names: names[x.group(1)], t) if t else t

            for f in cls.fields:
                f.c_type = ty(f.c_type)
            for m in cls.methods:
                m.return_type = ty(m.return_type)
                for p in m.params:
                    p.c_type = ty(p.c_type)
                if m.lowered:
                    m.lowered = decl.sub(lambda x, names=names: names[x.group(1)], m.lowered)

    def apply_instances(self) -> None:
        """Every spelled instantiation in the model -> its concrete class name. Run before a
        TU's bodies are lowered (base paths are found by class name) and after (the lowered
        text still spells `CUiWindow<CTreeView> *`)."""
        self.resolve_member_typedefs()
        if not self.model.instances:
            return
        rw = self.rewrite
        for cls in self.model.classes.values():
            for b in cls.bases:
                b.name = rw(b.name)
            for f in cls.fields:
                f.c_type = rw(f.c_type)
            for m in cls.methods:
                m.return_type = rw(m.return_type)
                for p in m.params:
                    p.c_type = rw(p.c_type)
                m.inits = [(rw(a), rw(b)) for a, b in m.inits]
                m.lowered_inits = [(rw(a), rw(b)) for a, b in m.lowered_inits]
                if cls.template:
                    # The init list is the pattern's text too: cicero's CicArray<T_ITEM>
                    # constructs its base with `sizeof(T_ITEM)`.
                    m.lowered_inits = [(a, self._bind_template(cls, b)) for a, b in m.lowered_inits]
                if m.lowered:
                    m.lowered = rw(m.lowered)
                    if cls.template:
                        m.lowered = self._bind_template(cls, m.lowered)
        for g in self.model.globals:
            g.c_type = rw(g.c_type)
            g.init = rw(g.init) if g.init else g.init
        for fn in self.model.functions:
            fn.signature = rw(fn.signature)
            fn.lowered = rw(fn.lowered)
        self.model.typedefs = [(f, rw(t)) for f, t in self.model.typedefs]

    def _bind_template(self, cls: ClassModel, text: str) -> str:
        """An instantiation's body: the template's own names, bound. The injected class name
        (bare `CPointerArray`) is the instance; a parameter is its argument (`GrowthRate` ->
        `10`, `reinterpret_cast<T *>` -> `<CUiPrimitive *>`). A member reached through a
        dependent base, `T::m_hWnd`, was already given its path by the lowering
        (`T::this_->__base2.m_hWnd`): the qualifier is the dependent base's name for it."""
        text = re.sub(rf"\b{re.escape(cls.template or '')}\b(?!\s*<)", cls.name, text)
        for param, arg in cls.template_args:
            text = re.sub(rf"\b{re.escape(param)}::(?=this_->)", "", text)
            text = re.sub(rf"(?<![\w.>:]){re.escape(param)}\b", self.rewrite(arg), text)
        return text

    def record(
        self,
        n: dict,
        scope: str,
        outer: str | None,
        name: str | None = None,
        template: str | None = None,
    ) -> None:
        name = name or n.get("name") or ""
        if not name:
            return  # an anonymous struct/union member: its fields belong to the parent
        qualified = f"{outer}::{name}" if outer else f"{scope}{name}"
        self.by_id[n["id"]] = qualified
        if qualified in self.model.classes:
            # The same header class seen again from another TU: only its ids are new.
            self._register(n, self.model.classes[qualified], scope)
            return
        span = _span(n)
        cls = ClassModel(
            name=name,
            qualified=qualified,
            tag=n.get("tagUsed", "class"),
            file=self.rel(span[0]) if span else "",
            bases=[
                Base(
                    b["type"]["qualType"],
                    b.get("writtenAccess", b.get("access", "public")),
                    bool(b.get("isVirtual")),
                )
                for b in n.get("bases", [])
            ],
            polymorphic=bool(n.get("definitionData", {}).get("isPolymorphic")),
            nested_in=outer,
            template=template,
        )
        text = self.src.text(span) or ""
        if any(c.get("kind") == "MaxFieldAlignmentAttr" for c in n.get("inner", [])):
            # clang's JSON marks a packed record but not by how much: read the directives
            # in force at it. Refused rather than guessed: a wrong pack is a wrong layout.
            before = self.src.text((span[0], 0, span[1])) if span else None
            cls.pack = pragma_pack_at(before or "")
            if cls.pack is None:
                raise CppModelError(
                    f"{qualified}: packed (MaxFieldAlignmentAttr) but no #pragma pack / "
                    "pshpackN.h before it says how much"
                )
        cls.msg_map = parse_msg_map(text)
        cls.com_map = parse_com_map(text)
        cls.conn_map = parse_conn_map(text)
        cls.atl_declares = parse_atl_declares(text)
        cls.external = self.external_class(n)
        wc = re.search(r"\bDECLARE_WND_CLASS(_EX)?\s*\(((?:[^()]|\([^()]*\))*)\)", text)
        if wc:
            cls.wnd_class = [a.strip() for a in _split_top(wc.group(2))]
            if self.unicode:  # rapps' DECLARE_WND_CLASS_EX(_T("SplitterWindowClass"), ..)
                cls.wnd_class = [cpp_lower.unicode_text_macros(a) for a in cls.wnd_class]
        access = "private" if cls.tag == "class" else "public"
        self.model.classes[qualified] = cls
        for c in n.get("inner", []):
            k = c.get("kind")
            if k == "AccessSpecDecl":
                access = c["access"]
            elif k == "FieldDecl" and not c.get("name"):
                anon = self._anon_record(n, c, cls)
                if anon is not None:
                    cls.fields.append(Field(_anon_field(anon), anon.name, access, False, None))
            elif k == "FieldDecl" and _UNNAMED_TYPE.search(c["type"]["qualType"]):
                named = self._unnamed_typed(n, c, cls)
                cls.fields.append(Field(c["name"], named.name, access, False, None))
            elif k == "FieldDecl":
                init = None
                if c.get("hasInClassInitializer") and c.get("inner"):
                    init = self.src.node_text(c["inner"][-1])
                bits = _bitfield_width(c) if c.get("isBitfield") else None
                cls.fields.append(
                    Field(c["name"], c["type"]["qualType"], access, False, init, bits)
                )
            elif k in ("TypedefDecl", "TypeAliasDecl") and c.get("name"):
                cls.typedefs[c["name"]] = " ".join(c["type"]["qualType"].split())
            elif k == "EnumDecl" and not c.get("name"):
                for e in c.get("inner", []):
                    v = _const_value(e) if e.get("kind") == "EnumConstantDecl" else None
                    if v is not None:
                        cls.constants.append((e["name"], v))
            elif k == "VarDecl":  # a static data member
                # An in-class initializer (`static const int N = 5;`); an out-of-line
                # definition's is attached when walk reaches it.
                init = (
                    self.src.node_text(c["inner"][-1]) if c.get("init") and c.get("inner") else None
                )
                cls.fields.append(Field(c["name"], c["type"]["qualType"], access, True, init))
            elif k in _METHOD_KINDS and not c.get("isImplicit"):
                m = self.method(c, access, external=cls.external)
                if m is not None:
                    m.inline = m.body is not None
                    cls.methods.append(m)
            elif k == "CXXRecordDecl" and c.get("completeDefinition") and not c.get("isImplicit"):
                self.record(c, scope, qualified)
        _assign_names(cls)
        self._register(n, cls, scope, first=True)
        if cls.com_map is not None:
            _add_com_object_unknown(cls)

    def _anon_record(self, n: dict, fdecl: dict, cls: ClassModel) -> ClassModel | None:
        """An anonymous `union { UINT m_uFlags; FN_LAYOUTCHANGE m_fnLayoutChange; };` member
        (msctfime's CTextEventSink) as a generated `{Class}__anonK` union, embedded where C++
        puts it. Skipping it would shift every later field. Its members are reached as
        `this->m_uFlags` in C++, so _register maps them to `__anonK.m_uFlags`."""
        rec = next(
            (
                r
                for r in n.get("inner", [])
                if r.get("kind") == "CXXRecordDecl"
                and not r.get("name")
                and r.get("completeDefinition")
                and f"anonymous {r.get('tagUsed', '?')}" in fdecl["type"]["qualType"]
                and r["id"] not in self._anon_seen
            ),
            None,
        )
        if rec is None:
            raise CppModelError(
                f"{cls.qualified}: an unnamed field whose record cannot be found "
                f"({fdecl['type']['qualType']}); its layout cannot be skipped"
            )
        self._anon_seen.add(rec["id"])
        k = sum(1 for f in cls.fields if f.name.startswith("__anon"))
        anon = ClassModel(
            name=f"{cls.name}__anon{k}",
            qualified=f"{cls.qualified}__anon{k}",
            tag=rec.get("tagUsed", "union"),
            file=cls.file,
        )
        for f in rec.get("inner", []):
            if f.get("kind") == "FieldDecl":
                if not f.get("name"):
                    # ntobjshex's RegPidlEntry: `union { struct { DWORD contentType; USHORT
                    # contentsLength; }; HKEY rootKey; }`. The inner record becomes its own
                    # generated record, embedded in place, as one level is.
                    inner = self._anon_record(rec, f, anon)
                    assert inner is not None
                    anon.fields.append(Field(_anon_field(inner), inner.name))
                    continue
                if _UNNAMED_TYPE.search(f["type"]["qualType"]):
                    named = self._unnamed_typed(rec, f, anon)
                    anon.fields.append(Field(f["name"], named.name))
                    continue
                anon.fields.append(Field(f["name"], f["type"]["qualType"]))
        self.model.classes[anon.qualified] = anon
        return anon

    def _unnamed_typed(self, n: dict, fdecl: dict, cls: ClassModel) -> ClassModel:
        """A NAMED field of an UNNAMED record type -- `union { .. } u;` -- as a generated
        `{Class}__{field}` record. clang spells the field's type `union (unnamed union at
        restypes.h:12:3)`, which cpp_app wrote verbatim into the struct (devmgr's copy of
        CM_PARTIAL_RESOURCE_DESCRIPTOR: a parse error). Unlike `_anon_record`, the members
        stay behind the field's name; their own unnamed-typed fields (`.u.Port`) recurse."""
        recs = [
            r
            for r in n.get("inner", [])
            if r.get("kind") == "CXXRecordDecl"
            and not r.get("name")
            and r.get("completeDefinition")
            and r["id"] not in self._anon_seen
        ]
        # The record is declared just before its field: `union {..} u;` is RecordDecl, FieldDecl.
        inner = n.get("inner", [])
        at = next((i for i, c in enumerate(inner) if c is fdecl), len(inner))
        rec = next((r for r in reversed(inner[:at]) if r in recs), None)
        if rec is None:
            raise CppModelError(
                f"{cls.qualified}.{fdecl['name']}: an unnamed-type field whose record cannot be "
                f"found ({fdecl['type']['qualType']}); its layout cannot be skipped"
            )
        self._anon_seen.add(rec["id"])
        out = ClassModel(
            name=f"{cls.name}__{fdecl['name']}",
            qualified=f"{cls.qualified}__{fdecl['name']}",
            tag=rec.get("tagUsed", "struct"),
            file=cls.file,
        )
        if any(c.get("kind") == "MaxFieldAlignmentAttr" for c in rec.get("inner", [])):
            out.pack = cls.pack  # the same `#pragma pack` region as its parent
        for f in rec.get("inner", []):
            if f.get("kind") != "FieldDecl":
                continue
            if not f.get("name"):
                anon = self._anon_record(rec, f, out)
                assert anon is not None
                out.fields.append(Field(_anon_field(anon), anon.name))
            elif _UNNAMED_TYPE.search(f["type"]["qualType"]):
                named = self._unnamed_typed(rec, f, out)
                out.fields.append(Field(f["name"], named.name))
            else:
                out.fields.append(Field(f["name"], f["type"]["qualType"]))
        self.model.classes[out.qualified] = out
        return out

    def _register(self, n: dict, cls: ClassModel, scope: str, first: bool = False) -> None:
        """Map this AST's member decl ids to the class model, and queue inline bodies."""
        methods = iter(cls.methods)
        fields = {f.name for f in cls.fields}
        anon_fields = iter(f for f in cls.fields if f.name.startswith("__anon"))
        for c in n.get("inner", []):
            k = c.get("kind")
            if k == "FunctionTemplateDecl":
                # A static member TEMPLATE (atlimagedx.h's get_fn<FN_T>): never generated --
                # it is hand-ported once -- but a bare call inside the class still means
                # `Class::get_fn(..)`. Calls reference the INSTANTIATION's decl id, and clang
                # lists each instantiation under the template, so all of them are mapped.
                for d in c.get("inner", []):
                    if d.get("kind") == "CXXMethodDecl" and d.get("storageClass") == "static":
                        self.decls[d["id"]] = cpp_lower.DeclInfo(
                            cls.qualified, "method", d["name"], d["name"], static=True
                        )
                        if first and not any(m.name == d["name"] for m in cls.methods):
                            # Known to the model (so integrate can qualify a bare call), but
                            # body-less: nothing is generated or translated for a template.
                            cls.methods.append(Method(d["name"], "method", [], "void", static=True))
                            cls.methods[-1].rust_name = d["name"]
                continue
            if k == "EnumDecl" and c.get("name"):
                # A NAMED enum nested in the class: bindgen spells its constants
                # Outer_Enum_CONST (`RegistrySettings_WallpaperStyle_TILED`), and C++ writes
                # them `RegistrySettings::TILED` or, inside the class, bare `TILED`.
                prefix = cls.qualified.replace("::", "_") + "_" + c["name"]
                for e in c.get("inner", []):
                    if e.get("kind") == "EnumConstantDecl":
                        self.decls[e["id"]] = cpp_lower.DeclInfo(
                            cls.qualified, "enumconst", e["name"], f"{prefix}_{e['name']}"
                        )
                continue
            if k == "FieldDecl" and not c.get("name"):
                af = next(anon_fields, None)
                rec = next(
                    (
                        r
                        for r in n.get("inner", [])
                        if r.get("kind") == "CXXRecordDecl"
                        and not r.get("name")
                        and r.get("completeDefinition")
                        and r.get("id") not in self._anon_registered
                    ),
                    None,
                )
                if af is None or rec is None:
                    continue
                self._anon_registered.add(rec["id"])
                for f in rec.get("inner", []):
                    if f.get("kind") == "FieldDecl" and f.get("name"):
                        self.decls[f["id"]] = cpp_lower.DeclInfo(
                            cls.qualified, "field", f["name"], f"{af.name}.{f['name']}"
                        )
                continue
            if k in ("FieldDecl", "VarDecl") and c.get("name") in fields:
                self.decls[c["id"]] = cpp_lower.DeclInfo(
                    cls.qualified, "field", c["name"], c["name"], static=k == "VarDecl"
                )
            elif k in _METHOD_KINDS and not c.get("isImplicit"):
                if self.method(c, "public", probe=True, external=cls.external) is None:
                    continue
                m = next(methods)
                self.method_by_id[c["id"]] = m
                self.decls[c["id"]] = cpp_lower.DeclInfo(
                    cls.qualified,
                    m.kind,
                    m.name,
                    m.rust_name,
                    [p.default for p in m.params],
                    m.static,
                )
                if first and m.body is not None:
                    self._queue(m, c, cls.qualified)
                elif not first and cls.template and m.body is None:
                    # An instantiation's member is instantiated where it is USED: this TU may
                    # have the body an earlier one did not.
                    late = self.method(c, m.access)
                    if late is not None and late.body is not None:
                        m.body, m.inits, m.inline = late.body, late.inits, True
                        self._queue(m, c, cls.qualified)
            elif (
                k == "CXXRecordDecl"
                and c.get("completeDefinition")
                and not c.get("isImplicit")
                and c.get("name")
            ):
                self.by_id[c["id"]] = f"{cls.qualified}::{c['name']}"

    def _queue(self, m: Method, node: dict, owner: str) -> None:
        for x in node.get("inner", []):
            if x["kind"] == "CompoundStmt":
                self.pending.append((m, x, owner))
            elif x["kind"] == "CXXCtorInitializer" and x.get("inner"):
                target = x.get("anyInit", {}).get("name") or x.get("baseInit", {}).get(
                    "qualType", "?"
                )
                if not x["inner"][0].get("isImplicit"):
                    self.pending_inits.append((m, target, x["inner"][0], owner))

    def method(
        self, c: dict, access: str, probe: bool = False, external: bool = False
    ) -> Method | None:
        # A macro-generated method (BEGIN_MSG_MAP's ProcessWindowMessage) is rendered from
        # the map, never translated as text. Not for an EXTERNAL class: CWindow's
        # `SendMessage` is spelled through winuser.h's TCHAR macro, and that filter dropped
        # SendMessage, MessageBox and every other TCHAR-named member mspaint calls.
        # Macro-GENERATED means the whole declaration came from the macro: its name AND its
        # first token are spelled outside the module. A TCHAR-renamed method,
        # `BOOL GetOpenFileName(..)` in mspaint's main.h, has only its NAME spelled in
        # commdlg.h (`#define GetOpenFileName GetOpenFileNameW`): the name-only test dropped
        # CMainWindow's GetOpenFileName/GetSaveFileName/ChooseColor entirely. STDMETHOD(Foo)
        # is the converse (begin in objbase.h, name the module's own) and is kept too.
        begin = (c.get("range") or {}).get("begin", {})
        if (
            not external
            and "spellingLoc" in c.get("loc", {})
            and not self.mine(c["loc"]["spellingLoc"].get("_file"))
            and "spellingLoc" in begin
            and not self.mine(begin["spellingLoc"].get("_file"))
            # ...unless the name is a macro ARGUMENT, i.e. the module's own method renamed by
            # a TCHAR macro inside STDMETHOD_: cicero's `STDMETHOD_(LPCTSTR, GetClassName)()`
            # begins in objbase.h AND spells `GetClassNameW` in winuser.h, and dropping it left
            # CUIFWindow's vtable a slot short of the C++ one.
            and not c["loc"].get("expansionLoc", {}).get("isMacroArgExpansion")
            # ...unless the module DEFINES it out of line: portcls's `IMP_IPortWaveCyclic;`
            # (portcls.h) declares the interface methods its .cpp implements one by one.
            # A map-rendered method (ProcessWindowMessage) never has such a definition.
            and c.get("id") not in self.defined_out_of_line
        ):
            return None
        if probe:
            return Method(c["name"], _method_kind(c), [], "void")
        qt = c["type"]["qualType"]
        params = [
            Param(
                p.get("name", f"arg{i}"),
                p["type"]["qualType"],
                self.src.node_text(p["inner"][0]) if p.get("init") and p.get("inner") else None,
            )
            for i, p in enumerate(x for x in c.get("inner", []) if x["kind"] == "ParmVarDecl")
        ]
        body = None
        inits: list[tuple[str, str]] = []
        for x in c.get("inner", []):
            if x["kind"] == "CompoundStmt":
                span = _span(x)
                body = (self.rel(span[0]), span[1], span[2]) if span else None
            elif x["kind"] == "CXXCtorInitializer":
                target = x.get("anyInit", {}).get("name") or x.get("baseInit", {}).get(
                    "qualType", "?"
                )
                if x.get("inner") and not x["inner"][0].get("isImplicit"):
                    text = _ctor_args(self.src.node_text(x["inner"][0]), (target, c["name"]))
                    if text is not None:
                        inits.append((target, text))
        return Method(
            name=c["name"],
            kind=_method_kind(c),
            params=params,
            return_type=_return_type(_fn_type(c)) if c["kind"] == "CXXMethodDecl" else "void",
            virtual=bool(c.get("virtual")),
            pure=bool(c.get("pure")),
            static=c.get("storageClass") == "static",
            variadic=bool(c.get("variadic")),
            const=_is_const_method(qt),
            access=access,
            body=body,
            inits=inits,
            abi=self._abi(c, qt),
            mangled=c.get("mangledName", ""),
        )

    # STDCALL: KMDF's own spelling (`VOID STDCALL EVT_WDF_OBJECT_CONTEXT_DESTROY(..)`).
    _STDCALL_WORDS = re.compile(r"\b(?:CALLBACK|WINAPI|APIENTRY|__stdcall|PASCAL|NTAPI|STDCALL)\b")

    def _abi(self, c: dict, qt: str) -> str:
        """`system` when the member is stdcall: clang spells it in the type on i386, and on
        64-bit (where it is ignored) the declaration still SAYS so -- the same Rust either
        way, `extern "system"` being stdcall on i386 and the C ABI elsewhere."""
        if "stdcall" in qt:
            return "system"
        text = self.src.node_text(c) or ""
        head = text.split(c.get("name", "\0"), 1)[0]
        if self._STDCALL_WORDS.search(head):
            return "system"
        # `static EVT_WDF_OBJECT_CONTEXT_DESTROY EvtDestroy;`: the convention is in the
        # function TYPEDEF (`typedef VOID NTAPI EVT_..(..)`), which a 64-bit AST drops from
        # the type and the member's own text never spells. ucx01000's six WDF/KSTART
        # callbacks came out Rust-ABI and could not be stored in their callback slots.
        alias = self.typedef_nodes.get(c.get("type", {}).get("typeAliasDeclId", ""))
        if alias is not None:
            if "stdcall" in alias.get("type", {}).get("qualType", ""):
                return "system"
            if self._STDCALL_WORDS.search(self.src.node_text(alias) or ""):
                return "system"
        return ""

    def out_of_line(self, n: dict) -> None:
        """`void CCanvasWindow::OnPaint(...) { ... }` in a .cpp: attach the body."""
        if not self.mine(_file_of(n)) or not any(
            x["kind"] == "CompoundStmt" for x in n.get("inner", [])
        ):
            return
        owner = self.by_id.get(n.get("parentDeclContextId", ""))
        if owner is None:
            return  # a method of a class this module does not define (an ATL template)
        cls = self.model.classes[owner]
        defined = self.method(n, "public")
        if defined is None:
            return
        # clang links a definition to its in-class declaration (`previousDecl`); the
        # written types may differ in qualification (`RegistrySettings::WallpaperStyle`).
        prev = self.method_by_id.get(n.get("previousDecl", ""))
        for m in ([prev] if prev is not None else []) + cls.methods:
            if m is prev or (_sig(m) == _sig(defined) and m.kind == defined.kind):
                m.body, m.inits = defined.body, defined.inits or m.inits
                m.mangled = m.mangled or defined.mangled
                # A definition's parameter NAMES are the ones its body uses; the defaults
                # are written only on the declaration.
                for p, d in zip(m.params, defined.params, strict=False):
                    p.name = d.name
                # A call AFTER this definition names the definition's own decl id (clang
                # refers to the most recent redeclaration), so it resolves too.
                self.decls[n["id"]] = cpp_lower.DeclInfo(
                    owner, m.kind, m.name, m.rust_name, [p.default for p in m.params], m.static
                )
                self._queue(m, n, owner)
                return
        raise CppModelError(
            f"{owner}::{defined.signature_key} is defined in {defined.body and defined.body[0]} "
            "but matches no declaration in the class"
        )

    def enum(self, n: dict) -> None:
        """A module enum. Namespaced ones (`snd::audio_wavein_status`) never reach the
        bindgen island, so the class renderer needs them from here."""
        name = n.get("name", "")
        members: list[tuple[str, int]] = []
        nxt = 0
        for c in n.get("inner", []):
            if c.get("kind") != "EnumConstantDecl":
                continue
            value = _const_value(c)
            nxt = nxt if value is None else value
            members.append((c["name"], nxt))
            nxt += 1
        if any(e.name == name and (name or e.members == members) for e in self.model.enums):
            return
        self.model.enums.append(
            EnumModel(
                name,
                n.get("fixedUnderlyingType", {}).get("qualType", "int"),
                members,
                self.rel(_file_of(n) or ""),
                n.get("scopedEnumTag") is not None,
            )
        )

    def scan_overloads(self, nodes: list) -> None:
        """Every module free function's distinct signatures, in first-seen order: drawing.h
        declares `Fill(.., COLORREF)` AND `Fill(.., HBRUSH)`, and keeping one name dropped
        the other overload, so every call went to whichever came first."""
        for n in nodes:
            if n.get("kind") == "TypedefDecl" and n.get("name"):
                # walk() fills this too, but overloads are keyed BEFORE the walk.
                self.typedef_map.setdefault(n["name"], n.get("type", {}).get("qualType", ""))
            if n.get("kind") == "FunctionDecl" and self.mine(_file_of(n)):
                sigs = self._overloads.setdefault(n["name"], [])
                qt = _signature_key(n, self.typedef_map)
                if qt not in sigs:
                    sigs.append(qt)
            elif n.get("kind") in ("NamespaceDecl", "LinkageSpecDecl"):
                self.scan_overloads(n.get("inner", []))

    def fn_rust_name(self, n: dict) -> str:
        """`Fill` alone, or `Fill__0`/`Fill__1` when the module overloads it. An operator is
        `cxx_operator_new[_array]`: `operator new` is no name a C function can have, and
        translate could not extract the body (cicbase.cpp went unbought three times)."""
        sigs = self._overloads.get(n["name"], [])
        base = _spelled_name(self, n) or n["name"]
        if base.startswith("operator "):
            base = "cxx_" + base.replace("operator ", "operator_").replace("[]", "_array")
        elif base.startswith("operator") and not re.match(r"operator\w", base):
            # A free SYMBOL operator (framedyn's `operator+(const CHString&, ..)`): `operator+`
            # is no Rust identifier, and the export shims and every lowered call name it.
            op = base[len("operator") :].strip()
            if op not in _OPERATOR_NAMES:
                raise CppModelError(
                    f"free `{base}`: no Rust name for this operator (_OPERATOR_NAMES)"
                )
            base = "cxx_" + _OPERATOR_NAMES[op]
        if n.get("storageClass") == "static":
            # A file-static is one function PER TU: stobject's volume.cpp, power.cpp and
            # hotplug.cpp each define `static void _ShowContextMenu`, and keeping only the
            # first made the volume and power icons open hotplug's eject menu. A later TU's
            # one is named for its file; its calls resolve through the same decl ids.
            f = _file_of(n)
            here = self.rel(f) if f else None
            if here and any(
                x.name == base and x.static and x.file != here for x in self.model.functions
            ):
                base = f"{base}__{Path(here).stem}"
        if len(sigs) < 2:
            return base
        qt = _signature_key(n, self.typedef_map)
        return f"{base}__{sigs.index(qt) if qt in sigs else len(sigs)}"

    def _register_function(self, n: dict) -> None:
        """A module free function's declaration (a prototype in dib.h counts), for its
        default arguments: `CopyDIBImage(hbm, cx, cy)` must be called with dib.h's
        `stretchMode = STRETCH_HALFTONE` written out, as for a member call."""
        params = [x for x in n.get("inner", []) if x.get("kind") == "ParmVarDecl"]
        defaults = [
            self.src.node_text(p["inner"][0]) if p.get("init") and p.get("inner") else None
            for p in params
        ]
        # A redeclaration (the definition in dib.cpp) repeats no defaults, but a call may
        # reference it: it carries the prototype's.
        rust = self.fn_rust_name(n)
        key = rust  # an overload's defaults are its own
        if any(d is not None for d in defaults):
            self._fn_defaults[key] = defaults
        known = self._fn_defaults.get(key)
        if known is not None and len(known) == len(defaults):
            self.decls[n["id"]] = cpp_lower.DeclInfo("", "function", n["name"], rust, known)
        elif rust != n["name"]:
            self.decls[n["id"]] = cpp_lower.DeclInfo("", "function", n["name"], rust)

    def free_function(self, n: dict) -> None:
        body = next((x for x in n.get("inner", []) if x["kind"] == "CompoundStmt"), None)
        rust = self.fn_rust_name(n)
        if body is None or any(f.name == rust for f in self.model.functions):
            return
        whole, bspan = _span(n), _span(body)
        if whole is None or bspan is None:
            return
        sig = self.src.text((whole[0], whole[1], bspan[1])) or ""
        # The signature is joined onto one line below: a comment between the declarator and
        # the brace (asyncinet.cpp's `BOOL AsyncInetCleanUp(..) // close all handle..`) would
        # swallow everything after it, the `{` included.
        sig = re.sub(r"//[^\n]*|/\*.*?\*/", " ", sig, flags=re.S)
        if not re.search(rf"\b{re.escape(n['name'])}\s*\(", sig):
            # The declarator is a macro's (cabinet.cpp's `FNCLOSE(fnFileClose)`, fdi.h): the
            # text names no function, so the worker was asked for `FNCLOSE` and the planner
            # missed the `fnFileClose` it correctly wrote. Spell it from clang's type instead.
            sig = _signature_from_ast(n)
        if rust != n["name"]:
            sig = re.sub(rf"\b{re.escape(n['name'])}(?=\s*\()", rust, sig, count=1)
        sig = _spell_stdcall(sig, rust, n.get("type", {}).get("qualType", ""))
        ff = FreeFunc(
            rust,
            " ".join(sig.split()),
            self.rel(whole[0]),
            "",
            n.get("storageClass") == "static",
            mangled=n.get("mangledName", ""),
        )
        self.model.functions.append(ff)
        self.pending.append((ff, body, None))

    def base_path(self, frm: str, to: str, *, deep: bool = False) -> str:
        """`__baseK.` hops from class `frm` to its (transitive) base `to`, by short name.
        A base the module does not define (CWindowImpl<...>) is reached as the class's
        external base when `to` is not a module class at all.

        `deep` (a plain-struct field reached through a cast, `_plain_base_field`): the
        external base may sit behind module bases -- rapps' CUiMargin reaches RECT via
        CUiRect -- and clang names that cast `tagRECT` where the base list says `RECT`, so
        names compare through the typedef table. It is opt-in because the lowered text is
        the purchase cache key: widening every caller re-keyed 17 of rapps' paid units."""
        if frm == to:
            return ""
        by_short = {q.split("::")[-1]: c for q, c in self.model.classes.items()}
        start = by_short.get(frm)
        if start is None:
            return ""

        # A COM interface chain (portcls's IPortPinWaveRT : IIrpTarget : IUnknown) renders
        # flat, `{ lpVtbl }`, with no `__base0` to walk; and in Itanium a primary base of a
        # field-less, all-virtual class is at offset 0, so the upcast IS the pointer cast.
        # `&(Pin)->__base0` was 17 E0609s across portcls's filters and ports.
        def flat_to(cls: ClassModel | None) -> bool:
            # A flat interface HAS no `__baseK` field: whichever ancestor `to` is (base_path
            # is only asked for ancestors), it sits at the interface's own address -- even
            # past a base the module never records (portcls's IIrpTarget : IIrpTargetFactory
            # : IUnknown, where the fallback named an outside `__base0`).
            return cls is not None and _is_interface(cls) and len(cls.bases) == 1

        if flat_to(start):
            return ""
        if to in ATL_WINDOW_STATE_OWNERS:
            return self._atl_window_state_path(start, by_short)
        target = self._tag(to) if deep else to
        to_cls = by_short.get(to)
        queue = [(start, "")]
        seen = set()
        external: list[str] | None = None  # the NEAREST class with outside bases decides
        while queue:
            cls, path = queue.pop(0)
            outside = []
            # A base NAMED `to` wins over a flat interface base that merely might hold it:
            # CFindFolder's `IConnectionPointImpl<..>::m_vec` (base 8) went to its flat
            # IShellFolderViewCB (base 5), which "holds" any ancestor the module does not
            # define.
            for i, b in enumerate(cls.bases):
                if atl_base_alias(b.name) == to:
                    return f"{path}__base{i}."
            for i, b in enumerate(cls.bases):
                short = atl_base_alias(b.name)
                hop = f"{path}__base{i}."
                if short == to or (deep and self._tag(short) == target):
                    return hop
                nxt = by_short.get(short)
                if flat_to(nxt):
                    # The interface IS its bases: `to` is at its address -- when `to` can be one
                    # of them. A module class with DATA never is: shdocvw's CMruPidlList :
                    # CMruNode, IMruPidlList reached CMruBase's m_hKey through the interface
                    # (`__base1.m_hKey`, E0609) and CMruBase::AddRef() through its vtable, which
                    # re-enters CMruPidlList::AddRef.
                    if to_cls is None or _is_interface(to_cls):
                        return hop
                    continue
                if nxt is None:
                    outside.append(hop)
                elif short not in seen:
                    seen.add(short)
                    queue.append((nxt, hop))
            if external is None and (outside or not deep):
                external = outside  # not deep: only the starting class's own bases count
        if to not in by_short and external is not None and len(external) == 1:
            return external[0]
        return ""

    @staticmethod
    def _atl_window_state_path(start: ClassModel, by_short: dict[str, ClassModel]) -> str:
        """The path to ATL's window-implementation STATE (`m_pCurrentMsg`, `m_dwState`,
        `m_pfnSuperWindowProc`) of a class: the `__atl_win` field cpp_app renders on the
        class that derives from the ATL window template itself. CShellBrowser's own
        `WindowProc` reads `pThis->m_pCurrentMsg`; the walk below sent it to its flat
        IShellBrowserService base (`__base6.m_pCurrentMsg`), since a flat interface "holds"
        any ancestor the module does not define, and CWindowImplRoot is one. The template
        aliases to its CWindow (atl_base_alias), which has none of this state either, so it
        is routed here by name. "" when no ancestor is an ATL window: unroutable, not guessed."""
        queue = [(start, "")]
        seen: set[str] = set()
        while queue:
            cls, path = queue.pop(0)
            if any(short_name(b.name) in _ATL_WINDOW_STATE_TEMPLATES for b in cls.bases):
                return f"{path}{ATL_WINDOW_STATE_FIELD}."
            for i, b in enumerate(cls.bases):
                nxt = by_short.get(atl_base_alias(b.name))
                if nxt is not None and nxt.name not in seen:
                    seen.add(nxt.name)
                    queue.append((nxt, f"{path}__base{i}."))
        return ""

    def _tag(self, name: str) -> str:
        """A type name with its typedef chain resolved: `RECT` -> `tagRECT`."""
        seen = set()
        while name in self.typedef_map and name not in seen:
            seen.add(name)
            name = re.sub(r"^(?:struct|class|union)\s+", "", self.typedef_map[name])
        return name

    def lower_pending(self) -> None:
        low = cpp_lower.Lowerer(
            self.decls, self.model.classes, self.base_path, self.model.instances, self.canon_key
        )
        own = sorted(
            f
            for pat in ("*.h", "*.hpp", "*.cpp")
            for f in Path(self.module_dir).rglob(pat)
            if f.is_file()
        )
        own_text = [f.read_text(errors="replace") for f in own]
        strings = cpp_lower.string_macros(own_text)
        own_defines = cpp_lower.module_defines(own_text)
        for k, v in self.model.defines.items():
            own_defines.setdefault(k, v)
        for target, node, owner in self.pending:
            span = self.src.node_span(node)
            if span is None:
                continue
            out = low.lower(node, span, owner)
            text = cpp_lower.concat_string_macros(out.text, strings)
            text = cpp_lower.ppv_arg_macros(text)
            text = cpp_lower.resolve_module_conditionals(text, own_defines)
            # clang's (and gcc's) __FUNCTION__ is the unqualified name; the model left it a
            # bare identifier nothing defines (zipfldr's `DbgPrint("%s..", __FUNCTION__)`).
            text = re.sub(r"\b(?:__FUNCTION__|__func__)\b", f'"{target.name}"', text)
            text = cpp_lower.local_enums_to_consts(text)
            text = cpp_lower.com_object_create(text)
            text = cpp_lower.atl_qualified_glue(text)
            text = cpp_lower.drop_base_qualifiers(text)
            target.lowered = cpp_lower.unicode_text_macros(text) if self.unicode else text
            target.unplaced = out.unplaced
            target.calls = [(a, b) for a, b in out.calls]
        for m, member, node, owner in self.pending_inits:
            span = self.src.node_span(node)
            if span is None:
                continue
            out = low.lower(node, span, owner)
            # `calls` round-trips through JSON as lists: back to (class, method) pairs.
            m.calls = sorted({*((a, b) for a, b in m.calls), *out.calls})
            text = _ctor_args(out.text, (member, owner.split("::")[-1]))
            if text is not None:
                m.lowered_inits.append((member, text))
        for g in self.model.globals:
            # A string initializer gets what translation phases 2, 4 and 6 do to it: line
            # splices joined, TEXT() widened, a module string macro beside a literal folded
            # (rapps' `L"RAPPS [/" CMD_KEY_HELP L"] ..."` usage string).
            if g.init and '"' in g.init:
                text = cpp_lower.concat_string_macros(g.init.replace("\\\n", ""), strings)
                g.init = cpp_lower.unicode_text_macros(text) if self.unicode else text
        self.pending.clear()
        self.pending_inits.clear()

    def global_var(self, n: dict) -> None:
        if n.get("storageClass") == "extern" and not n.get("inner"):
            return  # a declaration; the definition is elsewhere in the module
        name = n["name"]
        init = None
        tree = None
        if n.get("inner"):
            init = _ctor_args(self.src.node_text(n["inner"][0]), (name,))
            tree = self._init_tree(n["inner"][0])
        seen = next((g for g in self.model.globals if g.name == name), None)
        if seen is not None:
            here = self.rel(_file_of(n) or "")
            if (
                n.get("storageClass") == "static"
                and seen.static
                and init is not None
                and seen.init is not None
                and here != seen.file
            ):
                # Not one object: never hoisted, and each file gets ITS declaration back.
                seen.per_tu = True
                if not any(g.name == name and g.file == here for g in self.model.globals):
                    self.model.globals.append(
                        GlobalVar(name, n["type"]["qualType"], here, init, True, False, tree, True)
                    )
                return
            if seen.init is None and init is not None:
                seen.init_tree = tree
                # The DEFINITION after its declaration: cabview.h's `EXTERN_C const GUID
                # CLSID_CabFolder;` (no `extern` storage class inside a linkage spec) was seen
                # first, and keeping it dropped cabview.cpp's DEFINE_GUID value, so the
                # crate declared the CLSID and defined it nowhere.
                seen.init, seen.file = init, self.rel(_file_of(n) or "")
            return
        self.model.globals.append(
            GlobalVar(
                name,
                n["type"]["qualType"],
                self.rel(_file_of(n) or ""),
                init,
                n.get("storageClass") == "static",
                self._c_linkage and n.get("storageClass") != "static",
                tree,
            )
        )

    # ---- aggregate initializers, from clang's InitListExpr -------------------------------

    def _index_record(self, n: dict) -> None:
        fields = self._record_fields(n)
        self._record_ids[n.get("id", "")] = fields
        if n.get("previousDecl"):  # a typedef may name the forward declaration's id
            self._record_ids.setdefault(n["previousDecl"], fields)
        if n.get("name"):
            self.records.setdefault(n["name"], fields)

    def _record_fields(self, n: dict) -> list[tuple[str, list | None]]:
        """bindgen's view of a record's members: an anonymous union/struct member is
        `__bindgen_anon_N`, numbered in declaration order."""
        out: list[tuple[str, list | None]] = []
        k, anon = 0, None
        for c in n.get("inner", []):
            kind = c.get("kind")
            if kind in ("RecordDecl", "CXXRecordDecl") and not c.get("name"):
                anon = c
                continue
            if kind != "FieldDecl":
                continue
            if c.get("name"):
                out.append((c["name"], None))
            else:
                k += 1
                out.append((f"__bindgen_anon_{k}", self._record_fields(anon) if anon else None))
                anon = None
        return out

    def _fields_for(self, qual: str) -> list[tuple[str, list | None]] | None:
        t = re.sub(r"\b(?:const|volatile|struct|class|union)\b", " ", qual).strip()
        for _ in range(8):
            if t in self.records:
                return self.records[t]
            if t in self._typedef_record and self._typedef_record[t] in self._record_ids:
                return self._record_ids[self._typedef_record[t]]
            nxt = self.typedef_map.get(t)
            if nxt is None:
                return None
            t = re.sub(r"\b(?:const|volatile|struct|class|union)\b", " ", nxt).strip()
        return None

    def _init_tree(self, e: dict) -> dict | None:
        """A global's aggregate initializer as field-path assignments, or None when any
        part of it is not something this renders exactly (a string, a read of another
        variable, an anonymous member it cannot name): the model gets it, as before."""
        e = _strip_init_wrappers(e)
        if e.get("kind") != "InitListExpr":
            return None
        t = e.get("type", {}).get("qualType", "")
        if t.rstrip().endswith("]"):
            items = []
            for c in e.get("inner", []):
                c = _strip_init_wrappers(c)
                if c.get("kind") == "InitListExpr":
                    sub = self._init_tree(c)
                else:
                    v = self._init_leaf(c)
                    sub = None if v is None else {"kind": "value", "text": v}
                if sub is None:
                    return None
                items.append(sub)
            m = re.search(r"\[(\d+)\]\s*$", t)
            return {"kind": "array", "items": items, "len": int(m.group(1)) if m else len(items)}
        sets: list[list[str]] = []
        return {"kind": "record", "sets": sets} if self._collect(e, "", sets, None) else None

    def _collect(self, e: dict, prefix: str, sets: list, anon: list | None) -> bool:
        if "field" in e:  # a union: clang names the member the braces initialize
            f = e["field"].get("name")
            items = e.get("inner", [])
            if len(items) != 1:
                return False
            if f:
                return self._assign(items[0], f"{prefix}.{f}", sets, None)
            # An ANONYMOUS member (ks.h's KSDATARANGE: `union { struct { FormatSize, ..
            # Specifier }; LONGLONG Alignment; }`): bindgen's `__bindgen_anon_N`, when the
            # union has exactly one -- anything else is not ours to guess.
            members = (
                anon
                if anon is not None
                else self._fields_for(e.get("type", {}).get("qualType", ""))
            ) or []
            anons = [(n, sub) for n, sub in members if n.startswith("__bindgen_anon_")]
            if len(anons) != 1:
                return False
            name, sub = anons[0]
            return self._assign(items[0], f"{prefix}.{name}", sets, sub)
        fields = (
            anon if anon is not None else self._fields_for(e.get("type", {}).get("qualType", ""))
        )
        items = e.get("inner", [])
        if fields is None or len(items) > len(fields):
            return False
        return all(
            self._assign(item, f"{prefix}.{name}", sets, sub)
            for (name, sub), item in zip(fields, items, strict=False)
        )

    def _assign(self, item: dict, path: str, sets: list, anon: list | None) -> bool:
        item = _strip_init_wrappers(item)
        if item.get("kind") == "ImplicitValueInitExpr":
            return True  # zero: the literal starts zeroed
        if item.get("kind") == "InitListExpr":
            if item.get("type", {}).get("qualType", "").rstrip().endswith("]"):
                return all(
                    self._assign(c, f"{path}[{i}]", sets, None)
                    for i, c in enumerate(item.get("inner", []))
                )
            return self._collect(item, path, sets, anon)
        v = self._init_leaf(item)
        if v is None:
            return False
        if v not in ("0", "false"):
            sets.append([path, v])
        return True

    def _init_leaf(self, e: dict) -> str | None:
        """One scalar of an aggregate initializer as Rust, typed by the slot it lands in."""
        k = e.get("kind")
        inner = e.get("inner") or [{}]
        if (
            k == "ConstantExpr"
            and isinstance(e.get("value"), str)
            and re.fullmatch(r"-?\d+", e["value"])
        ):
            return e["value"]
        if k in ("ParenExpr", "ConstantExpr", "ExprWithCleanups", "MaterializeTemporaryExpr"):
            return self._init_leaf(inner[0])
        if k in ("ImplicitCastExpr", "CStyleCastExpr", "CXXFunctionalCastExpr"):
            ck = e.get("castKind", "")
            if ck == "NullToPointer":
                return "0"
            if ck == "FunctionToPointerDecay":
                fn = self._init_fn(inner[0])
                return None if fn is None else f"Some({fn})"
            if ck == "ArrayToPointerDecay":
                if _strip_init_wrappers(inner[0]).get("kind") == "StringLiteral":
                    return self._init_leaf(_strip_init_wrappers(inner[0]))
                var = self._init_var(inner[0])
                return None if var is None else f"core::ptr::addr_of!({var}) as _"
            if ck == "LValueToRValue":
                return None  # a READ of a variable: a static cannot read a static mut
            v = self._init_leaf(inner[0])
            to = e.get("type", {})
            to = to.get("desugaredQualType") or to.get("qualType", "")
            if v is not None and v.startswith("Some(") and "(" not in self._desugar(to):
                # A function cast to a DATA pointer (`(PVOID)Handler`).
                return f"{v[5:-1]} as *const () as _"
            if ck == "IntegralToPointer" and v != "0":
                return None
            return v
        if k == "IntegerLiteral":
            return str(e.get("value"))
        if k == "CharacterLiteral":
            return str(e.get("value"))
        if k == "CXXBoolLiteralExpr":
            return "true" if e.get("value") else "false"
        if k in ("CXXNullPtrLiteralExpr", "GNUNullExpr"):
            return "0"
        if k == "DeclRefExpr":
            ref = e.get("referencedDecl", {})
            if ref.get("kind") == "EnumConstantDecl":
                # Qualified by its enum when it has a name: cpp_app.enum_member spells it as
                # the renderer named it. Bare, usbhub3's `DsmEvent::Count` became `Count`,
                # which names no constant (bindgen's is `DsmEvent_Count`).
                ty = ref.get("type", {}).get("qualType", "")
                ty = re.sub(r"^(?:const\s+|enum\s+)+", "", ty).strip()
                if re.fullmatch(r"[A-Za-z_]\w*", ty):
                    return f"{ty}::{ref.get('name')}"
                return ref.get("name")
            return None
        if k == "UnaryOperator":
            op, sub = e.get("opcode"), _strip_init_wrappers(inner[0])
            if op == "&":
                fn = self._init_fn(sub)
                if fn is not None:
                    return f"Some({fn})"
                if sub.get("kind") == "ArraySubscriptExpr":
                    # `&PinDataRangesBridge[0]` (portcls's miniport_dmus): an element's
                    # address, by a constant index, is a place projection, not a read.
                    base, idx = (_strip_init_wrappers(x) for x in sub.get("inner", [{}, {}])[:2])
                    while base.get("kind") == "ImplicitCastExpr" and base.get("inner"):
                        base = _strip_init_wrappers(base["inner"][0])
                    var = self._init_var(base)
                    i = self._init_leaf(idx)
                    if var is None or i is None or not re.fullmatch(r"\d+", i):
                        return None
                    # Indexing a `static mut` place is unsafe even under addr_of!, and an
                    # array element is not inside a record literal's `unsafe` block.
                    return f"unsafe {{ core::ptr::addr_of!({var}[{i}]) }} as _"
                var = self._init_var(sub)
                return None if var is None else f"core::ptr::addr_of!({var}) as _"
            v = self._init_leaf(sub)
            if v is None or op not in ("-", "~"):
                return None
            return f"(-({v}) as i64)" if op == "-" else f"(!({v} as i64))"
        if k == "StringLiteral" and str(e.get("value", "")).startswith('L"'):
            # A wide literal's ADDRESS (usbhub3's HUB_FAILURE_ID tables): cpp_app gives it
            # static storage, NUL included, as it does for the text path's `L"..."`.
            return f"@@W:{e['value'][1:]}@@"
        if (
            k == "UnaryExprOrTypeTraitExpr"
            and e.get("name") == "sizeof"
            and (lit := _strip_init_wrappers((e.get("inner") or [{}])[0])).get("kind")
            == "StringLiteral"
        ):
            # `sizeof(L"..")`: the array clang typed it as, in bytes, NUL included.
            m = re.fullmatch(r"(?:const\s+)?(\w+(?:\s+\w+)*)\s*\[(\d+)\]", lit["type"]["qualType"])
            unit = {"wchar_t": 2, "char": 1, "char16_t": 2, "unsigned short": 2}.get(
                m.group(1) if m else ""
            )
            return None if m is None or unit is None else str(int(m.group(2)) * unit)
        if k == "UnaryExprOrTypeTraitExpr" and e.get("name") == "sizeof":
            # `sizeof(T)`, or `sizeof(x)` by x's TYPE: SIZEOF_ARRAY(MiniportPins) is
            # `sizeof(MiniportPins) / sizeof(MiniportPins[0])`, and a static initializer may
            # not read the array to measure it.
            arg = e.get("argType") or (e.get("inner") or [{}])[0].get("type") or {}
            qt = arg.get("qualType")
            return None if not qt else f"core::mem::size_of::<@@T:{qt}@@>()"
        if k == "BinaryOperator" and e.get("opcode") in (
            "+",
            "-",
            "*",
            "/",
            "%",
            "|",
            "&",
            "^",
            "<<",
            ">>",
        ):
            a = self._init_leaf(inner[0])
            b = self._init_leaf(e["inner"][1]) if len(e.get("inner", [])) > 1 else None
            if (
                a is None
                or b is None
                or a.startswith(("Some(", "core::ptr"))
                or b.startswith(("Some(", "core::ptr"))
            ):
                return None
            return f"(({a}) as i64 {e['opcode']} ({b}) as i64)"
        return None

    def _desugar(self, t: str) -> str:
        """A typedef chain resolved: `PFNKSHANDLER` -> `NTSTATUS (*)(PIRP, ..)`."""
        seen: set[str] = set()
        while t.strip() in self.typedef_map and t.strip() not in seen:
            seen.add(t.strip())
            t = self.typedef_map[t.strip()]
        return t

    def _init_fn(self, e: dict) -> str | None:
        e = _strip_init_wrappers(e)
        ref = e.get("referencedDecl", {}) if e.get("kind") == "DeclRefExpr" else {}
        if ref.get("kind") != "FunctionDecl":
            return None
        info = self.decls.get(ref.get("id", ""))
        return info.rust_name if info is not None and info.kind == "function" else ref.get("name")

    def _init_var(self, e: dict) -> str | None:
        e = _strip_init_wrappers(e)
        ref = e.get("referencedDecl", {}) if e.get("kind") == "DeclRefExpr" else {}
        return ref.get("name") if ref.get("kind") == "VarDecl" else None


def _strip_init_wrappers(e: dict) -> dict:
    while e.get("kind") in ("ExprWithCleanups", "ParenExpr") and e.get("inner"):
        e = e["inner"][0]
    return e


def _record_decl_id(n: dict) -> str | None:
    """The record a typedef names, however deep clang nests the sugar."""
    stack = list(n.get("inner", []))
    while stack:
        x = stack.pop()
        d = x.get("decl") or x.get("ownedTagDecl")
        if isinstance(d, dict) and d.get("kind") in ("RecordDecl", "CXXRecordDecl"):
            return d.get("id")
        stack.extend(c for c in x.get("inner", []) if isinstance(c, dict))
    return None


def _spelled_name(ex, n: dict) -> str | None:
    """The name a module function is WRITTEN with when a header macro renames it.
    cabview's `inline HRESULT InsertMenuItem(QCMINFO &, ..)` is `InsertMenuItemW` to clang
    (winuser.h's UNICODE `#define`), a C++ OVERLOAD of user32's. Rust has no overloads:
    under the clang name it shadowed the import, and its own user32 call bound to itself.
    Its written spelling is what the module's call sites say, and collides with nothing.
    A name passed as a macro ARGUMENT (`FNCLOSE(fnFileClose)`) is spelled as written."""
    loc = n.get("loc") or {}
    exp = loc.get("expansionLoc")
    if not exp or "spellingLoc" not in loc or exp.get("isMacroArgExpansion"):
        return None
    f, off, tl = exp.get("_file"), exp.get("offset"), exp.get("tokLen")
    if not f or off is None or not tl or not ex.mine(f):
        return None
    word = ex.src.text((f, off, off + tl))
    if word is None or not re.fullmatch(r"[A-Za-z_]\w*", word) or word == n["name"]:
        return None
    return word


def _cache_key(argv: list[str], tu: Path) -> str:
    h = hashlib.sha256(" ".join(argv).encode())
    h.update(tu.read_bytes())
    for f in sorted(tu.parent.glob("*")):
        if f.suffix.lower() in (".h", ".hpp", ".inl"):
            h.update(f.name.encode() + f.read_bytes())
    return h.hexdigest()[:20]


def extract(
    repo: Path,
    module_dir: Path,
    tus: list[Path],
    arch: str = "i386",
    cache_dir: Path | None = None,
    own: tuple[Path, ...] = (),
) -> ModuleModel:
    """The module's class model, merged across its TUs (headers are seen once per TU).
    `own`: headers outside `module_dir` whose C++ is the module's (see _Extractor)."""
    ex = _Extractor(repo, module_dir, own)
    for tu in tus:
        argv = cdp.ma.compile_argv(repo, arch, tu)
        if argv is None:
            raise CppModelError(
                f"no compile command for {tu}\nfix: ./vibeos-cli build --arch {arch}"
            )
        ast = cdp.clang_ast(repo, arch, tu)
        ex.unicode = any(a in ("-DUNICODE", "-D_UNICODE") for a in argv)
        for a in argv:
            m = re.fullmatch(r"-D([A-Za-z_]\w*)=(.*)", a)
            if m:
                ex.model.defines.setdefault(m.group(1), m.group(2))
        # ids are per-AST; record() re-registers them on each TU
        ex.by_id, ex.decls, ex.method_by_id = {}, {}, {}
        ex._anon_seen, ex._anon_registered = set(), set()
        ex.scan_overloads(ast.get("inner", []))
        ex.defined_out_of_line = {
            n["previousDecl"]
            for n in ast.get("inner", [])
            if n.get("kind") in _METHOD_KINDS
            and n.get("previousDecl")
            and ex.mine(_file_of(n))
            and any(x.get("kind") == "CompoundStmt" for x in n.get("inner", []))
        }
        ex._header_ifaces = {}
        ex._header_iface_methods = {}
        ex.walk(ast.get("inner", []))
        ex.record_header_interfaces()
        ex.instance_sugar(ast.get("inner", []))
        ex.apply_instances()
        ex.lower_pending()
        ex.apply_instances()
        del ast
    rename_rust_reserved(ex.model)
    if cache_dir is not None:
        cache_dir.mkdir(parents=True, exist_ok=True)
        (cache_dir / "cpp_model.json").write_text(ex.model.to_json())
    return ex.model
