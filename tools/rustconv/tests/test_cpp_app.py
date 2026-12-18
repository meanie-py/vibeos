import shutil

import pytest

from rustconv import cpp_app, cpp_lower
from rustconv.cpp_model import (
    Base,
    ClassModel,
    Field,
    FreeFunc,
    GlobalVar,
    Method,
    ModuleModel,
    Param,
    _assign_names,
    _ctor_args,
    parse_msg_map,
)


def _m(name, kind="method", params=(), ret="void", **kw):
    return Method(name, kind, [Param(n, t) for n, t in params], ret, **kw)


def _model():
    """sndrec32's shape: a class with two pure-virtual bases, the second at an offset."""
    recv = ClassModel("audio_receiver", "snd::audio_receiver", "class", "r.hpp", polymorphic=True)
    recv.fields = [Field("bytes_received", "unsigned int")]
    recv.methods = [
        _m("audio_receiver", "ctor", body=("r.hpp", 0, 1), lowered="{}"),
        _m(
            "audio_receive",
            params=[("d", "unsigned char *"), ("n", "unsigned int")],
            virtual=True,
            pure=True,
        ),
    ]
    prod = ClassModel("audio_producer", "snd::audio_producer", "class", "p.hpp", polymorphic=True)
    prod.fields = [Field("bytes_played_", "unsigned int")]
    prod.methods = [
        _m(
            "read",
            params=[("b", "BYTE *"), ("n", "unsigned int")],
            ret="unsigned int",
            virtual=True,
            pure=True,
        )
    ]
    buf = ClassModel("audio_membuffer", "snd::audio_membuffer", "class", "m.hpp", polymorphic=True)
    buf.bases = [Base("audio_receiver", "public"), Base("audio_producer", "public")]
    buf.fields = [Field("audio_data", "BYTE *"), Field("cb", "void (*)(unsigned int)")]
    buf.methods = [
        _m(
            "~audio_membuffer",
            "dtor",
            virtual=True,
            body=("m.hpp", 0, 1),
            lowered="{ this_->free_mem_(); }",
        ),
        _m(
            "read",
            params=[("b", "BYTE *"), ("n", "unsigned int")],
            ret="unsigned int",
            body=("m.cpp", 0, 1),
            lowered="{ return 0; }",
        ),
        _m("alloc", params=[("s", "unsigned int")], body=("m.cpp", 0, 1), lowered="{}"),
        _m("alloc", params=[("s", "float")], body=("m.cpp", 0, 1), lowered="{}"),
    ]
    for c in (recv, prod, buf):
        _assign_names(c)
    m = ModuleModel()
    m.classes = {c.qualified: c for c in (recv, prod, buf)}
    return m


def test_overloads_constructors_and_operators_get_unique_names():
    c = _model().classes["snd::audio_membuffer"]
    assert [x.rust_name for x in c.methods] == ["__dtor", "read", "alloc__0", "alloc__1"]
    o = ClassModel("f", "f", "class", "f.h", methods=[_m("operator==", "operator")])
    _assign_names(o)
    assert o.methods[0].rust_name == "op_eq"


def test_layout_vtables_and_thunks():
    rs = cpp_app.render_classes(_model())
    # bases are embedded in declaration order; a root carries the vtable pointer
    assert "pub __base0: audio_receiver,\n    pub __base1: audio_producer," in rs
    assert "pub struct audio_producer {\n    pub __vtbl: *const audio_producer__vtbl," in rs
    # the secondary base's thunk walks back by the field offset, to the BODY
    assert "offset_of!(audio_membuffer, __base1)" in rs
    assert ".read__body(a0, a1)" in rs
    # a pure virtual with no overrider anywhere traps, never jumps through null
    assert 'cpp_pure_virtual_call("snd::audio_receiver::audio_receive")' in rs
    # a real destructor makes Drop (and so no Copy); a destructor-free class is Copy
    assert "impl Drop for audio_membuffer" in rs
    # ...and a polymorphic destructor runs with the class's OWN vtables, as in C++ (rapps'
    # CPointerArray destructor reached the derived OnRemoveItem and double-deleted)
    assert "unsafe { self.__init_vtables(); self.__dtor__body() }" in rs
    assert "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct audio_producer" in rs
    assert 'Option<unsafe extern "C" fn(u32)>' in rs


def test_virtual_method_is_a_dispatcher_and_its_body_is_separate():
    tus = cpp_app.synthetic_tus(_model())
    text = tus["m.cpp"]
    assert "unsigned int audio_membuffer__read__body(audio_membuffer *this_, BYTE * b" in text
    assert "void audio_membuffer__alloc__1(audio_membuffer *this_, float s)" in text
    rs = cpp_app.render_classes(_model())
    assert "pub unsafe fn read(&mut self, b: *mut BYTE, n: u32) -> u32 {" in rs


def test_constructor_prologue_runs_bases_then_vtables_then_members_in_declaration_order():
    m = _model()
    c = m.classes["snd::audio_membuffer"]
    ctor = _m("audio_membuffer", "ctor", body=("m.hpp", 0, 1), lowered="{ go(); }")
    ctor.lowered_inits = [("cb", "(0)"), ("audio_data", "0")]
    c.methods.insert(0, ctor)
    _assign_names(c)
    text = cpp_app.synthetic_tus(m)["m.hpp"]
    body = text[text.index("audio_membuffer____ctor_0") :]
    order = [
        body.index(s)
        for s in (
            "this_->__base0.__ctor_0();",
            "this_->__base1.__ctor_0();",
            "this_->__init_vtables();",
            "this_->audio_data = 0;",
            "this_->cb = 0;",
            "go();",
        )
    ]
    assert order == sorted(order)


def test_global_objects_are_constructed_before_the_entry_point():
    m = _model()
    fmt = ClassModel("audio_format", "snd::audio_format", "class", "f.hpp")
    fmt.methods = [
        _m(
            "audio_format",
            "ctor",
            params=[("a", "int"), ("b", "int")],
            body=("f.hpp", 0, 1),
            lowered="{}",
        )
    ]
    _assign_names(fmt)
    m.classes[fmt.qualified] = fmt
    m.globals = [GlobalVar("FMT", "snd::audio_format", "main.cpp", "(1, 2)")]
    from rustconv.cpp_model import FreeFunc

    m.functions = [FreeFunc("wWinMain", "int wWinMain(void)", "main.cpp", "{\n    return 0;\n}")]
    text = cpp_app.synthetic_tus(m)["main.cpp"]
    assert text.index("__cxx_global_init();") < text.index("return 0;")
    assert "    FMT.__ctor_0(1, 2);" in text
    assert "pub static mut FMT: audio_format" in cpp_app.render_classes(m)


def test_assemble_moves_translated_bodies_into_their_class():
    rust = (
        "use crate::prelude::*;\n"
        '#[no_mangle]\npub unsafe extern "C" fn audio_membuffer__alloc__1('
        "this_: *mut audio_membuffer, s: f32) {\n"
        "    (*this_).audio_data = core::ptr::null_mut();\n}\n"
        "unsafe fn helper() {}\n"
    )
    out = cpp_app.assemble(rust, _model())
    assert "impl audio_membuffer {" in out
    assert "pub unsafe fn alloc__1(&mut self, s: f32) {" in out
    assert "let this_: *mut Self = self;" in out
    assert "unsafe fn helper() {}" in out and "audio_membuffer__alloc__1" not in out
    assert cpp_app.assemble(out, _model()) == out  # idempotent: replay re-runs it


def test_assemble_does_not_count_a_brace_inside_a_literal_or_comment():
    """browseui's LoadMRUList tests `MRUList[n] <= '}' as u16`: counting that brace ended
    the method early, its tail (`return S_OK; }`) was left at the top of the file, and the
    crate stopped parsing. A lifetime is no char literal."""
    rust = (
        "use crate::prelude::*;\n"
        "unsafe fn audio_membuffer__alloc__1(this_: *mut audio_membuffer, c: u16) -> i32 {\n"
        "    if c <= '}' as u16 && c != b'{' as u16 { return 1; } // a } in a comment\n"
        '    let s = "}}"; /* { */\n'
        "    return 0;\n}\n"
        "unsafe fn helper<'a>(x: &'a i32) -> &'a i32 { x }\n"
    )
    out = cpp_app.assemble(rust, _model())
    method = out[out.index("impl audio_membuffer {") :]
    assert "return 0;" in method
    assert out.index("unsafe fn helper<'a>") < out.index("impl audio_membuffer {")
    assert "return 0;" not in out[: out.index("impl audio_membuffer {")]


def test_msg_map_order_is_kept_and_comments_dropped():
    text = """BEGIN_MSG_MAP(CCanvasWindow)
        MESSAGE_HANDLER(WM_SIZE, OnSize) // resize
        COMMAND_ID_HANDLER(IDOK, OnOK)
        CHAIN_MSG_MAP(CBase<CCanvasWindow, x>)
    END_MSG_MAP()"""
    entries = parse_msg_map(text)
    assert [(e.macro, e.args) for e in entries] == [
        ("MESSAGE_HANDLER", ["WM_SIZE", "OnSize"]),
        ("COMMAND_ID_HANDLER", ["IDOK", "OnOK"]),
        ("CHAIN_MSG_MAP", ["CBase<CCanvasWindow, x>"]),
    ]


def test_ctor_args_normalizes_clangs_declarator_ranges():
    assert _ctor_args("UNKNOWN_FORMAT(0, 0, 0)", ("UNKNOWN_FORMAT",)) == "(0, 0, 0)"
    assert _ctor_args("ofn", ("ofn",)) is None
    assert _ctor_args("bytes_received", ("x",)) == "bytes_received"


def test_lowering_edits_apply_right_to_left_keeping_insertion_order():
    assert cpp_lower._apply("a b", [(2, 0, "X"), (2, 0, "Y"), (0, 1, "Z")]) == "Z XYb"


def test_an_insertion_lands_in_front_of_a_replacement_at_the_same_offset():
    """shdocvw: `SID_SWebBrowserApp` inlined to its expansion AND wrapped `&( )` as a
    reference argument, the replacement discovered after the insertion."""
    text = "f(p, SID_X, q)"
    edits = [(5, 0, "&("), (10, 0, ")"), (5, 5, "(IID_Y)")]
    assert cpp_lower._apply(text, edits) == "f(p, &((IID_Y)), q)"


def test_a_derived_class_extends_its_primary_bases_vtable():
    """mspaint: ToolBase owns the vtable, SmoothDrawTool adds OnDraw, PenTool overrides it."""
    tool = ClassModel("ToolBase", "ToolBase", "struct", "t.h", polymorphic=True)
    tool.methods = [
        _m("OnButtonDown", params=[("x", "int")], virtual=True, body=("t.cpp", 0, 1), lowered="{}")
    ]
    smooth = ClassModel("SmoothDrawTool", "SmoothDrawTool", "struct", "t.h", polymorphic=True)
    smooth.bases = [Base("ToolBase", "public")]
    smooth.methods = [_m("OnDraw", params=[("x", "int")], virtual=True, pure=True)]
    pen = ClassModel("PenTool", "PenTool", "struct", "t.h", polymorphic=True)
    pen.bases = [Base("SmoothDrawTool", "public")]
    pen.methods = [
        _m("OnDraw", params=[("x", "int")], virtual=True, body=("t.cpp", 0, 1), lowered="{}")
    ]
    m = ModuleModel()
    for c in (tool, smooth, pen):
        _assign_names(c)
        m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m)
    # the extension begins with the base table, so a ToolBase view of it stays valid
    assert "pub struct SmoothDrawTool__vtbl {\n    pub __base: ToolBase__vtbl," in rs
    assert "pub OnDraw: unsafe fn(*mut ToolBase, i32)," in rs
    # PenTool's table is the extended type, nested, and reaches its OnDraw body
    assert (
        "pub static PenTool__VTBL_b0b0: SmoothDrawTool__vtbl = SmoothDrawTool__vtbl { __base:" in rs
    )
    assert ".OnDraw__body(a0)" in rs
    # dispatch reads the table as the type that declared the slot
    assert "let vt = (*sub).__vtbl as *const SmoothDrawTool__vtbl;" in rs
    assert "offset_of!(PenTool, __base0.__base0)" in rs


def test_an_sdk_struct_base_is_embedded_by_value():
    """mspaint's BITMAPINFOEX : BITMAPINFO -- a zero-size placeholder would shift every field."""
    c = ClassModel("BITMAPINFOEX", "BITMAPINFOEX", "struct", "d.h")
    c.bases = [Base("BITMAPINFO", "public")]
    c.fields = [Field("bmiColorsExtra", "RGBQUAD[255]")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m)
    assert "pub __base0: BITMAPINFO,\n    pub bmiColorsExtra: [RGBQUAD; 255 as usize]," in rs


_ISLAND_VTBL = """
#[repr(C)]
pub struct IEmptyVolumeCacheCallBackVtbl {
    pub QueryInterface: ::core::option::Option<
        unsafe extern "system" fn(
            This: *mut IEmptyVolumeCacheCallBack,
            riid: REFIID,
            ppvObject: *mut *mut ::core::ffi::c_void,
        ) -> HRESULT,
    >,
    pub AddRef: ::core::option::Option<
        unsafe extern "system" fn(This: *mut IEmptyVolumeCacheCallBack) -> ULONG,
    >,
    pub Release: ::core::option::Option<
        unsafe extern "system" fn(This: *mut IEmptyVolumeCacheCallBack) -> ULONG,
    >,
    pub ScanProgress: ::core::option::Option<
        unsafe extern "system" fn(
            This: *mut IEmptyVolumeCacheCallBack,
            dwlSpaceUsed: DWORDLONG,
            dwFlags: DWORD,
            pcwszStatus: LPCWSTR,
        ) -> HRESULT,
    >,
}
"""


def test_a_class_implementing_a_com_interface_fills_the_islands_vtable():
    """cleanmgr's CEmptyVolumeCacheCallBack : IEmptyVolumeCacheCallBack."""
    cb = ClassModel("CCallBack", "CCallBack", "class", "c.hpp", polymorphic=True)
    cb.bases = [Base("IEmptyVolumeCacheCallBack", "public")]
    cb.fields = [Field("m_cRef", "LONG")]
    for name, params, ret in (
        ("QueryInterface", [("riid", "REFIID"), ("ppv", "void **")], "HRESULT"),
        ("AddRef", [], "ULONG"),
        ("Release", [], "ULONG"),
        ("ScanProgress", [("a", "DWORDLONG"), ("b", "DWORD"), ("c", "LPCWSTR")], "HRESULT"),
    ):
        cb.methods.append(
            _m(
                name,
                params=params,
                ret=ret,
                virtual=True,
                body=("c.hpp", 0, 1),
                lowered="{ return 0; }",
            )
        )
    _assign_names(cb)
    m = ModuleModel()
    m.classes[cb.qualified] = cb
    rs = cpp_app.render_classes(m, frozenset(), _ISLAND_VTBL)
    # the interface struct IS the object's vptr: no vtable of ours, no dispatchers
    assert "pub __vtbl" not in rs and "dispatch through the vtable" not in rs
    assert "pub __base0: IEmptyVolumeCacheCallBack," in rs
    assert (
        'unsafe extern "system" fn CCallBack__IEmptyVolumeCacheCallBack_ScanProgress('
        "This: *mut IEmptyVolumeCacheCallBack, dwlSpaceUsed: DWORDLONG, dwFlags: DWORD, "
        "pcwszStatus: LPCWSTR) -> HRESULT" in rs
    )
    assert "AddRef: Some(CCallBack__IEmptyVolumeCacheCallBack_AddRef)" in rs
    # REFIID is a reference in the C++ method and a pointer in the slot: reborrowed.
    assert ".QueryInterface(&*riid, ppvObject) }" in rs
    assert "(*this).__base0.lpVtbl = &CCallBack__IEmptyVolumeCacheCallBack_VTBL" in rs
    # the bodies are plain methods (the COM vtable is their dispatch)
    text = cpp_app.synthetic_tus(m, _ISLAND_VTBL)["c.hpp"]
    assert "HRESULT CCallBack__ScanProgress(CCallBack *this_" in text


def test_a_com_slot_takes_the_overload_with_its_arity():
    """mmc_new's CConsoleWnd implements IConsole2::Expand(item, bExpand) AND
    IConsoleNameSpace2::Expand(item): each vtable gets the overload whose arity matches."""
    island = (
        "#[repr(C)]\npub struct IAVtbl {\n    pub Expand: ::core::option::Option<\n"
        '        unsafe extern "system" fn(This: *mut IA, h: HSCOPEITEM, b: BOOL) -> HRESULT,\n'
        "    >,\n}\n"
        "#[repr(C)]\npub struct IBVtbl {\n    pub Expand: ::core::option::Option<\n"
        '        unsafe extern "system" fn(This: *mut IB, h: HSCOPEITEM) -> HRESULT,\n'
        "    >,\n}\n"
    )
    c = ClassModel("W", "W", "class", "w.h", polymorphic=True)
    c.bases = [Base("IA", "public"), Base("IB", "public")]
    for params in ([("h", "HSCOPEITEM"), ("b", "BOOL")], [("h", "HSCOPEITEM")]):
        c.methods.append(
            _m(
                "Expand",
                params=params,
                ret="HRESULT",
                virtual=True,
                body=("w.h", 0, 1),
                lowered="{ return 0; }",
            )
        )
    _assign_names(c)
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m, frozenset(), island)
    one, two = c.methods[0].rust_name, c.methods[1].rust_name
    assert one != two
    assert f".{one}(h, b) }}" in rs
    assert f".{two}(h) }}" in rs


def test_a_com_slot_picks_the_same_arity_overload_whose_types_match():
    """browseui's CInternetToolbar: IExplorerToolbar::SetState(guid, long, long) beside a
    private SetState(guid, long, OLECMD*). Declaration order put the OLECMD* helper in the
    slot and handed it a long."""
    island = (
        "#[repr(C)]\npub struct IAVtbl {\n    pub SetState: ::core::option::Option<\n"
        '        unsafe extern "system" fn(This: *mut IA, c: i32, s: i32) -> HRESULT,\n'
        "    >,\n}\n"
    )
    c = ClassModel("W", "W", "class", "w.h", polymorphic=True)
    c.bases = [Base("IA", "public")]
    for params, virtual in (
        ([("c", "long"), ("p", "OLECMD *")], False),
        ([("c", "long"), ("s", "long")], True),
    ):
        c.methods.append(
            _m(
                "SetState",
                params=params,
                ret="HRESULT",
                virtual=virtual,
                body=("w.h", 0, 1),
                lowered="{ return 0; }",
            )
        )
    _assign_names(c)
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m, frozenset(), island)
    helper, over = c.methods[0].rust_name, c.methods[1].rust_name
    assert f".{over}(c, s) }}" in rs
    assert f".{helper}(c, s) }}" not in rs


def test_a_struct_table_is_zipped_with_its_declared_fields():
    """mspaint's CommandToToolMapping: the model guessed `nCommand`/`nTool` for `id`/`tool`."""
    from rustconv.cpp_model import GlobalVar

    c = ClassModel("COMMAND_TO_TOOL", "COMMAND_TO_TOOL", "struct", "t.cpp")
    c.fields = [Field("id", "UINT"), Field("tool", "TOOLTYPE")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    m.globals = [
        GlobalVar(
            "CommandToToolMapping",
            "const COMMAND_TO_TOOL[2]",
            "t.cpp",
            "{\n    { ID_FREESEL, TOOL_FREESEL },\n    { ID_RECTSEL, TOOL_RECTSEL },\n}",
        )
    ]
    rs = cpp_app.render_classes(m)
    assert "pub static CommandToToolMapping: [COMMAND_TO_TOOL; 2] = [" in rs
    assert "COMMAND_TO_TOOL { id: (ID_FREESEL) as _, tool: (TOOL_FREESEL) as _ }" in rs
    assert "CommandToToolMapping" not in "".join(cpp_app.synthetic_tus(m).values())


def test_a_translated_copy_of_a_generated_static_is_dropped():
    rs = "pub static T: [X; 2] = [\n    X { a: 1 },\n    X { a: 2 },\n];\nfn f() { T[0]; }\n"
    assert cpp_app.drop_generated_statics(rs, {"T"}) == "fn f() { T[0]; }\n"
    assert cpp_app.drop_generated_statics(rs, {"U"}) == rs


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_anonymous_union_member_keeps_its_slot(tmp_path):
    """msctfime's CTextEventSink: `union { UINT m_uFlags; FN m_fn; };` between two fields.
    Skipping it would shift every later field; its members are reached through `__anon0`."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef unsigned int UINT; typedef int (*FN)(int);\n"
        "class Sink { long m_cRefs; union { UINT m_uFlags; FN m_fn; }; void *m_after;\n"
        "public: void Set(UINT f); };\n"
        "void Sink::Set(UINT f) { m_uFlags = f; Sink *o = this; o->m_fn = 0; }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    sink = ex.model.classes["Sink"]
    assert [f.name for f in sink.fields] == ["m_cRefs", "__anon0", "m_after"]
    assert ex.model.classes["Sink__anon0"].tag == "union"
    (body,) = [m.lowered for m in sink.methods if m.name == "Set"]
    assert "this_->__anon0.m_uFlags = f" in body and "o->__anon0.m_fn = 0" in body
    assert "pub union Sink__anon0 {" in cpp_app.render_classes(ex.model)


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_nothrow_tag_new_lowers_like_new_and_a_buffer_placement_constructs_in_place(tmp_path):
    """CTF's `new(cicNoThrow) T(args)` (~130 audit rejects across msutb/cicuif/msctf), and
    ucx01000's `new (UcxGetEndpointContext(Object)) UcxEndpoint()` into a WDF context."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef __SIZE_TYPE__ size_t; struct CicNoThrow { };\n"
        "#define cicNoThrow CicNoThrow{}\n"
        "void* operator new(size_t size, const CicNoThrow&) noexcept;\n"
        "void* operator new(size_t, void* p) noexcept { return p; }\n"
        "class Item { public: int v; Item(int x) : v(x) {} };\n"
        "Item* make(int a) { Item *p = new(cicNoThrow) Item(a); return p; }\n"
        "Item* inplace(void *buf) { return new(buf) Item(1); }\n"
        "class Ctx { public: int v; Ctx() : v(0) {} };\n"
        "void* ctx_of(int h);\n"
        "Ctx* adopt(int h) { Ctx *c = new (ctx_of(h)) Ctx(); return c; }\n"
        "Ctx* bare(void *b) { return new (b) Ctx; }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    by = {f.name: f.lowered for f in ex.model.functions}
    # The tag's allocator, by its mangled name, so a C++ half and a Rust half share a heap.
    assert "Item *p = Item__new_in_0(cpp_alloc_CicNoThrow::<Item>(), a);" in by["make"]
    # A buffer placement constructs IN PLACE -- never a fresh allocation.
    assert "return Item__new_in_0((buf) as *mut Item, 1);" in by["inplace"]
    assert "Ctx *c = Ctx__new_in_0((ctx_of(h)) as *mut Ctx);" in by["adopt"]
    assert "return Ctx__new_in_0((b) as *mut Ctx);" in by["bare"]
    assert ex.model.allocators["new:CicNoThrow"] == "_ZnwjRK10CicNoThrow"
    rs = cpp_app.render_classes(ex.model)
    assert "if __p.is_null() { return __p; } (*__p).__ctor_0(x)" in rs
    assert 'link_name = "_ZnwyRK10CicNoThrow"' in rs
    assert "pub unsafe fn cpp_alloc_CicNoThrow<T>()" in rs


def test_an_override_two_levels_below_its_virtual_is_still_a_body():
    """RubberTool : SmoothDrawTool : ToolBase, OnSpecialTweak declared only in ToolBase."""
    from rustconv.cpp_model import Base, Method

    def cls(name, base=None, methods=()):
        c = ClassModel(name, name, "struct", "t.cpp")
        c.bases = [Base(base, "public", False)] if base else []
        c.methods = list(methods)
        c.polymorphic = True
        return c

    tweak = Method("OnSpecialTweak", "method", [], "void", virtual=True)
    over = Method("OnSpecialTweak", "method", [], "void")
    m = ModuleModel()
    for c in (
        cls("ToolBase", methods=[tweak]),
        cls("SmoothDrawTool", "ToolBase"),
        cls("RubberTool", "SmoothDrawTool", [over]),
    ):
        m.classes[c.qualified] = c
    h = cpp_app.Hierarchy(m)
    assert h.is_virtual(m.classes["RubberTool"], over)


def test_an_invented_this_member_for_a_global_is_dropped():
    from rustconv.cpp_model import GlobalVar

    c = ClassModel("CMainWindow", "CMainWindow", "class", "t.cpp")
    c.fields = [Field("m_hMenu", "HMENU")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    m.globals = [GlobalVar("selectionModel", "SelectionModel", "t.cpp", None)]
    rs = "(*this_).selectionModel.moveSelection(-1, 0); (*this_).m_hMenu = x;"
    assert (
        cpp_app.unthis_globals(rs, m)
        == "selectionModel.moveSelection(-1, 0); (*this_).m_hMenu = x;"
    )


def test_a_bare_call_to_a_unique_static_method_is_qualified():
    c = ClassModel("CImageDx", "CImageDx", "class", "t.cpp")
    c.methods = [_m("_shared", ret="SHARED *", static=True), _m("Attach")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = "get((*_shared()).x); CImageDx::_shared(); o._shared(); fn _shared() {}"
    out = cpp_app.qualify_static_calls(rs, m)
    assert out.startswith("get((*CImageDx::_shared()).x); CImageDx::_shared(); o._shared();")


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_implicit_conversion_operator_is_an_explicit_call(tmp_path):
    """mspaint's `IsWindowVisible(textEditWindow)` through CWindow::operator HWND()."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef struct HWND__ *HWND; int IsWindowVisible(HWND);\n"
        "class CWindow { public: HWND m_hWnd; operator HWND() const { return m_hWnd; } };\n"
        "class CEdit : public CWindow { public: void Go(); };\n"
        "CEdit textEditWindow;\n"
        "void CEdit::Go() { IsWindowVisible(textEditWindow); IsWindowVisible(*this); }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["CEdit"].methods if m.name == "Go"]
    assert go == (
        "{ IsWindowVisible((textEditWindow).op_to_HWND()); "
        "IsWindowVisible((*this_).op_to_HWND()); }"
    )


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_static_method_called_through_an_object_is_an_associated_call(tmp_path):
    """mspaint's `toolsModel.CreateBrush(..)`, a static method: Rust needs `ToolsModel::`."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "class TM { public: static int CreateBrush(int a); int x; };\nTM toolsModel;\n"
        "class P { public: TM m; void Go(); };\n"
        "void P::Go() { toolsModel.CreateBrush(1); m.CreateBrush(toolsModel.x); }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert go == "{ TM::CreateBrush(1); TM::CreateBrush(toolsModel.x); }"


def test_a_cpp_global_qualifier_is_not_a_crate_path():
    rs = "if ::IsWindow(h) != 0 { ::core::ptr::null::<u8>(); x.f(::GetDC(h)); }"
    assert cpp_app.drop_global_qualifier(rs) == (
        "if IsWindow(h) != 0 { ::core::ptr::null::<u8>(); x.f(GetDC(h)); }"
    )


def test_a_function_scope_using_namespace_maps_bare_names_to_the_island():
    from rustconv.cpp_app import _apply_using

    chunk = "void f(){\n    using namespace Gdiplus;\n    GpBitmap *p = NULL; x.GpBitmap;\n}"
    out = _apply_using(chunk, frozenset({"Gdiplus_GpBitmap"}))
    assert out == "void f(){\n    Gdiplus_GpBitmap *p = NULL; x.GpBitmap;\n}"


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_overloaded_free_functions_keep_both_and_calls_pick_the_resolved_one(tmp_path):
    """mspaint's drawing.h: Fill(.., COLORREF) and Fill(.., HBRUSH). One name dropped one."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef unsigned long COLORREF; typedef struct HBRUSH__ *HBRUSH; typedef void* HDC;\n"
        "void Fill(HDC hdc, long x, COLORREF color);\nvoid Fill(HDC hdc, long x, HBRUSH b);\n"
        "void Fill(HDC hdc, long x, COLORREF color) { }\n"
        "void Fill(HDC hdc, long x, HBRUSH b) { Fill(hdc, x, (COLORREF)0); }\n"
        "void Use(HDC h, HBRUSH b) { Fill(h, 1, b); }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.scan_overloads(ast["inner"])
    ex.walk(ast["inner"])
    ex.lower_pending()
    by = {f.name: f for f in ex.model.functions}
    assert set(by) == {"Fill__0", "Fill__1", "Use"}
    assert by["Fill__1"].signature.startswith("void Fill__1(")
    assert by["Fill__1"].lowered == "{ Fill__0(hdc, x, (COLORREF)0); }"
    assert by["Use"].lowered == "{ Fill__1(h, 1, b); }"


def test_assemble_leaves_extern_declarations_alone():
    """atlimage: a worker's `extern "C" { fn CImage__s_x(..) -> i32; }` was moved into impl."""
    c = ClassModel("CImage", "CImage", "class", "t.cpp")
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = (
        'extern "C" {\n    fn CImage__s_x(n: u32) -> i32;\n}\n'
        "pub unsafe fn CImage__Go(this_: *mut CImage) {\n    CImage__s_x(1);\n}\n"
    )
    out = cpp_app.assemble(rs, m)
    assert 'extern "C" {\n    fn CImage__s_x(n: u32) -> i32;\n}\n' in out
    assert "impl CImage {" in out and "pub unsafe fn Go(&mut self)" in out


def test_external_reach_follows_resolved_calls_and_the_dtor():
    """mspaint: a static `CImage::GetImporterFilterString` reaches the helper it calls, not
    the CImage methods the module never calls; and CImage's dtor (always translated, Drop
    calls it) reaches `Destroy`."""
    img = ClassModel("CImage", "ATL::CImage", "class", "atlimage.h", external=True)
    img.methods = [
        _m("CImage", "ctor", rust_name="__ctor_0"),
        _m("~CImage", "dtor", rust_name="__dtor", calls=[("CImage", "Destroy")]),
        _m("Destroy", rust_name="Destroy"),
        _m(
            "GetImporterFilterString",
            static=True,
            rust_name="GetImporterFilterString",
            calls=[("CImage", "BuildCodecFilterString")],
        ),
        _m("BuildCodecFilterString", static=True, rust_name="BuildCodecFilterString"),
        _m("Attach", rust_name="Attach"),
    ]
    model = ModuleModel(classes={"ATL::CImage": img})
    model.functions = [
        FreeFunc("f", "void f()", "m.cpp", "{}", calls=[("CImage", "GetImporterFilterString")])
    ]
    reached = cpp_app._reached_by_calls(model, [img])
    assert reached == {
        ("CImage", "GetImporterFilterString"),
        ("CImage", "BuildCodecFilterString"),
        ("CImage", "Destroy"),
    }


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_functional_cast_to_a_scalar_is_a_c_cast(tmp_path):
    """dib.cpp's `INT(cx * eTan)`: left as written, the model called `INT(..)` like a fn."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef int INT;\nclass P { public: void Go(double e); int d; };\n"
        "void P::Go(double e) { d = INT(3 * e) + 1; }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert go == "{ this_->d = ((INT)(3 * e)) + 1; }"


def test_text_macros_are_wide_literals_in_a_unicode_tu():
    out = cpp_lower.unicode_text_macros(
        's += TEXT(\';\'); s += _T(" (" ); f(TEXT("a\\"b"), TEXTX(1));'
    )
    assert out == 's += L\';\'; s += L" ("; f(L"a\\"b", TEXTX(1));'


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_object_macro_over_a_callers_local_is_inlined(tmp_path):
    """palette.cpp's `#define Y_MARGIN ((rcClient.bottom / 2) - CXY_COLORBOX)`: it names
    the caller's local, which no Rust item can, so it is inlined where it was expanded."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "#define CXY 5\n#define Y_MARGIN ((rc.bottom / 2) - CXY) /* centre */\n"
        "struct R { int bottom; };\nclass P { public: int Go(R rc); };\n"
        "int P::Go(R rc) { int dy = 3 - Y_MARGIN; return CXY + dy; }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert go == "{ int dy = 3 - (((rc.bottom / 2) - CXY)); return CXY + dy; }"


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_statement_macro_over_its_own_local_is_inlined_bare(tmp_path):
    """debug.h's UNIMPLEMENTED_ONCE (`do { static int w = 0; .. } while (0)`) references its
    own local: parenthesized it was `(do { .. } while (0));`, no C at all, and the scanner
    lost every function after it (portcls's pin_wavert: 15 of 18)."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "#define ONCE do { static int w = 0; if (!w) { w++; } } while (0)\n"
        "class P { public: int Go(int x); };\n"
        "int P::Go(int x) { if (x) ONCE; return x; }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert "(do" not in go
    assert "if (x) do { static int w = 0; if (!w) { w++; } } while (0);" in go


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_token_pasted_local_is_left_to_the_macro(tmp_path):
    """cleanmgr: a `##`-pasted name is spelled in clang's `<scratch space>`, which is no
    file and no `#define` line; the inliner must leave it alone, not open it."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "#define V(n) v##n\nclass P { public: int Go(int v1); };\n"
        "int P::Go(int v1) { return V(1); }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert go == "{ return V(1); }"


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_ctor_init_through_a_macro_call_keeps_its_arguments(tmp_path):
    """selectionmodel.cpp's `m_rgbBack(RGB(255, 255, 255))` was lowered as `RGB`."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "#define RGB(r, g, b) ((r) | ((g) << 8) | ((b) << 16))\n"
        "class S { public: S(); int m_rgb; };\nS::S() : m_rgb(RGB(255, 255, 255)) {}\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (ctor,) = [m for m in ex.model.classes["S"].methods if m.kind == "ctor"]
    assert ctor.lowered_inits == [("m_rgb", "RGB(255, 255, 255)")]


def test_a_header_static_function_is_visible_to_the_crate():
    rs = (
        'unsafe extern "C" fn Zoomed__0(x: i32) -> i32 {\n    fn inner() {}\n    x\n}\n'
        "pub fn Keep() {}\nfn Plain() {}\n"
    )
    out = cpp_app.publish_header_statics(rs)
    assert out.startswith('pub unsafe extern "C" fn Zoomed__0')
    assert "    fn inner() {}" in out and "pub fn Keep()" in out and "pub fn Plain()" in out
    assert cpp_app.publish_header_statics(out) == out


def test_a_nested_module_class_field_is_the_rendered_class_not_bindgens():
    tm = ClassModel("ToolsModel", "ToolsModel", "class", "t.h")
    island = frozenset({"ToolsModel_VirtualBrush", "ToolsModel_FN_X"})
    out = cpp_app._nested_names("VirtualBrush", tm, island, frozenset({"VirtualBrush"}))
    assert out == "VirtualBrush"
    assert (
        cpp_app._nested_names("FN_X", tm, island, frozenset({"VirtualBrush"})) == "ToolsModel_FN_X"
    )


def test_a_nested_type_in_a_unit_signature_and_body_is_the_islands():
    """registry.cpp's `SetWallpaper(LPCWSTR, WallpaperStyle style)` and atlimagedx's
    `FN_Startup Startup = ..` reached the model bare; the island spells them Outer_Inner."""
    rs = ClassModel("RegistrySettings", "RegistrySettings", "class", "r.h")
    rs.methods = [
        _m(
            "SetWallpaper",
            params=[
                ("szFileName", "LPCWSTR"),
                ("style", "WallpaperStyle"),
                ("s", "CSimpleString &"),
            ],
            static=True,
            rust_name="SetWallpaper",
            body=("r.cpp", 0, 1),
            lowered="{ FN_Startup f; }",
        )
    ]
    model = ModuleModel(classes={"RegistrySettings": rs})
    island = (
        "pub type RegistrySettings_WallpaperStyle = u32;\n"
        "pub type RegistrySettings_FN_Startup = u32;\n"
        "pub type RegistrySettings_CSimpleString = u32;\n"
    )
    unit = cpp_app.synthetic_tus(model, island)["r.cpp"]
    # An atl_rust type keeps its bare name even where the island has an Outer_ spelling.
    assert "LPCWSTR szFileName, RegistrySettings_WallpaperStyle style, CSimpleString & s)" in unit
    assert "{ RegistrySettings_FN_Startup f; }" in unit


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_field_of_a_plain_struct_base_goes_through_the_base(tmp_path):
    """CRect derives from RECT: `m_rcOld.left` is the base subobject's field. Without the
    path Rust reached it through the generated Deref (dangerous_implicit_autorefs)."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "struct tagRECT { int left; int top; };\n"
        "class CRect : public tagRECT { public: int Width(); };\n"
        "class S { public: CRect m_rc; int Go(); };\n"
        "int S::Go() { return m_rc.left + m_rc.Width(); }\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["S"].methods if m.name == "Go"]
    assert go == "{ return this_->m_rc.__base0.left + this_->m_rc.Width(); }"


def _atl_model(*classes):
    cwnd = ClassModel("CWindow", "ATL::CWindow", "class", "atlwin.h", external=True)
    cwnd.fields = [Field("m_hWnd", "HWND")]
    for c in (cwnd, *classes):
        _assign_names(c)
    m = ModuleModel()
    m.classes = {c.qualified: c for c in (cwnd, *classes)}
    return m


def test_a_property_page_gets_rosdlgs_glue_and_its_overrides():
    """cleanmgr's CCleanMgrProperties : CPropertyPageImpl<T>: Create builds the page, the
    class's OnApply overrides the trait default, and CHAIN_MSG_MAP reaches the base's map."""
    page = ClassModel("P", "P", "struct", "p.cpp")
    page.bases = [Base("CPropertyPageImpl<P>", "public")]
    page.constants = [("IDD", 101)]
    page.methods = [_m("OnApply", ret="int", body=("p.cpp", 0, 1), lowered="{ return 0; }")]
    page.msg_map = parse_msg_map(
        "BEGIN_MSG_MAP(P)\n CHAIN_MSG_MAP(CPropertyPageImpl<P>)\nEND_MSG_MAP()"
    )
    rs = cpp_app.render_classes(_atl_model(page))
    assert "pub __base0: CWindow," in rs
    # m_psp is a member the constructor fills (acppage edits its title), and Create uses it.
    assert "pub m_psp: atl_rust::win::PropSheetPage," in rs
    assert "atl_rust::win::property_page_init(this_, 101 as u16, core::ptr::null())" in rs
    assert "atl_rust::win::create_property_page_from(&self.m_psp)" in rs
    assert "impl atl_rust::win::PropertyPage for P {" in rs
    assert "    fn on_apply(&mut self) -> i32 { unsafe { self.OnApply() as i32 } }" in rs
    # A hook the class does not declare keeps the C++ base's default (the trait's).
    assert "on_set_active" not in rs
    assert "atl_rust::win::property_page_map(self as *mut Self, hwnd, msg, l, result)" in rs
    # ...and the implicit constructor stores it before anything else could read it.
    tus = cpp_app.synthetic_tus(_atl_model(page), "")
    assert any("this_->m_psp = P::__psp_init(this_);" in t for t in tus.values())


def test_hand_written_window_glue_and_aliases_win_over_the_generic_ones():
    """mmc_new's MDI frame needs ATL's m_pfnSuperWindowProc honoured (DefFrameProc /
    DefMDIChildProc), which atl_rust's generic DefWindowProc does not do; its windowimpl.rs
    defines DefWindowProc/Create and its own CWndProcThunk. The generic copies are not
    rendered beside them (E0592/E0252), and the rest of the glue still is."""
    w = ClassModel("W", "W", "class", "w.h")
    w.bases = [Base("CWindowImpl<W>", "public")]
    w.msg_map = parse_msg_map("BEGIN_MSG_MAP(W)\nEND_MSG_MAP()")
    rs = cpp_app.render_classes(_atl_model(w))
    assert "pub unsafe fn DefWindowProc(" in rs and "pub unsafe fn Create(" in rs
    rs = cpp_app.render_classes(_atl_model(w), hand_methods={"W": {"DefWindowProc", "Create"}})
    assert "pub unsafe fn DefWindowProc(" not in rs
    assert "pub unsafe fn Create(" not in rs
    assert "pub unsafe fn SubclassWindow(" in rs
    assert "impl atl_rust::win::MessageMap for W {" in rs
    island = "pub struct ATL_CWndProcThunk {\n    pub cd: u32,\n}\n"
    m = ModuleModel()
    f = ClassModel("F", "F", "class", "f.h")
    f.fields = [Field("m_thunk", "CWndProcThunk")]
    m.classes = {"F": f}
    assert "pub type CWndProcThunk = ATL_CWndProcThunk;" in cpp_app._render_island_glue(m, island)
    glue = cpp_app._render_island_glue(m, island, frozenset({"CWndProcThunk"}))
    assert "CWndProcThunk" not in glue


def test_port_reads_hand_definitions_from_the_crate(tmp_path):
    from rustconv import port

    src = tmp_path / "src"
    (src / "m").mkdir(parents=True)
    (src / "windowimpl.rs").write_text(
        "impl CMainWnd {\n    pub unsafe fn DefWindowProc(&mut self) {}\n"
        "    pub fn Create(&mut self) {}\n    fn private_helper() {}\n}\n"
    )
    # Generated files never count, even with an impl block in them.
    (src / "prelude.rs").write_text(
        "pub use crate::windowimpl::{CAtlString, CWndProcThunk};\n"
        "pub use crate::m::cpp_classes::{CMainWnd};\npub use atl_rust::{CStringW};\n"
        "impl X {\n    pub fn not_hand(&self) {}\n}\n"
    )
    (src / "m" / "cpp_classes.rs").write_text("impl CMainWnd {\n    pub fn Gen() {}\n}\n")
    methods, names = port._hand_definitions(src, "m")
    assert methods == {"CMainWnd": {"DefWindowProc", "Create"}}
    assert names == {"CAtlString", "CWndProcThunk"}


def test_a_message_map_entry_can_name_a_member_objects_handler():
    """certmgr's MESSAGE_HANDLER(WM_SIZE, m_Splitter.OnSize): the handler is a method of a
    module class held by value, so the dispatch calls through the field."""
    hp = [("u", "UINT"), ("w", "WPARAM"), ("l", "LPARAM"), ("b", "BOOL &")]
    spl = ClassModel("CSplitter", "CSplitter", "struct", "s.hpp")
    spl.methods = [_m("OnSize", params=hp, ret="LRESULT", body=("s.hpp", 0, 1), lowered="{}")]
    dlg = ClassModel("D", "D", "class", "d.cpp")
    dlg.bases = [Base("CDialogImpl<D>", "public")]
    dlg.constants = [("IDD", 101)]
    dlg.fields = [Field("m_Splitter", "CSplitter")]
    dlg.msg_map = parse_msg_map(
        "BEGIN_MSG_MAP(D)\n MESSAGE_HANDLER(WM_SIZE, m_Splitter.OnSize)\nEND_MSG_MAP()"
    )
    rs = cpp_app.render_classes(_atl_model(spl, dlg))
    assert "*result = self.m_Splitter.OnSize(msg as _, w as _, l as _, &mut handled)" in rs


def test_an_exe_module_gets_win_main_and_its_overrides(tmp_path, monkeypatch):
    """cleanmgr's CCleanMgrModule : CAtlExeModuleT<T> overrides ParseCommandLine and Run;
    the rest (InitializeCom, the message loop) stay ATL's."""
    monkeypatch.setattr(cpp_app, "_REPO", tmp_path)
    (tmp_path / "m.cpp").write_text("class M : public CAtlExeModuleT<M> {};\n")
    mod = ClassModel("M", "M", "class", "m.cpp")
    mod.bases = [Base("ATL::CAtlExeModuleT<M>", "public")]
    mod.methods = [
        _m("ParseCommandLine", params=[("l", "LPCTSTR"), ("hr", "HRESULT *")], ret="bool"),
        _m("Run", params=[("n", "int")], ret="HRESULT"),
    ]
    rs = cpp_app.render_classes(_atl_model(mod))
    assert "pub __base0: atl_rust::exe::CAtlExeModule," in rs
    assert "atl_rust::exe::win_main(self as *mut Self, show as i32)" in rs
    assert "impl atl_rust::exe::ExeModule for M {" in rs
    assert (
        "unsafe fn parse_command_line(&mut self, cmd_line: *const u16, ret_code: *mut i32) "
        "-> bool { (self.ParseCommandLine(cmd_line as _, ret_code as _)) as i32 != 0 }"
    ) in rs
    assert "unsafe fn run(&mut self, show: i32) -> i32 { self.Run(show as _) as i32 }" in rs
    assert "initialize_com" not in rs


def test_an_exe_module_with_a_com_object_map_is_refused(tmp_path, monkeypatch):
    """atl_rust registers no class objects: a module that declares some must not get glue
    that silently skips them."""
    monkeypatch.setattr(cpp_app, "_REPO", tmp_path)
    (tmp_path / "m.cpp").write_text("OBJECT_ENTRY_AUTO(CLSID_X, CX)\n")
    mod = ClassModel("M", "M", "class", "m.cpp")
    mod.bases = [Base("ATL::CAtlExeModuleT<M>", "public")]
    with pytest.raises(cpp_app.CppAppError, match="COM object map"):
        cpp_app.render_classes(_atl_model(mod))


def test_a_callback_static_member_keeps_the_system_abi():
    """cleanmgr: `static BOOL CALLBACK EnumSingleInstanceCallback(HWND, LPARAM)` is handed to
    EnumWindows; assembling it as a plain Rust fn made the call site a type error."""
    c = ClassModel("M", "M", "class", "m.cpp")
    c.methods = [
        _m("Cb", params=[("h", "HWND"), ("l", "LPARAM")], ret="BOOL", static=True, abi="system"),
        _m("Plain", static=True),
    ]
    _assign_names(c)
    m = ModuleModel()
    m.classes[c.qualified] = c
    out = cpp_app.assemble(
        "unsafe fn M__Cb(h: HWND, l: LPARAM) -> BOOL { 1 }\nunsafe fn M__Plain() {}\n", m
    )
    assert 'pub unsafe extern "system" fn Cb(h: HWND, l: LPARAM) -> BOOL' in out
    assert "pub unsafe fn Plain()" in out


def test_assemble_files_a_nested_class_method_under_the_nested_class():
    """msctfime's `CTextEventSink__anon0____ctor_0` belongs to the union, not CTextEventSink."""
    m = ModuleModel()
    for n in ("CTextEventSink", "CTextEventSink__anon0"):
        m.classes[n] = ClassModel(n, n, "struct", "s.h")
    rs = cpp_app.assemble(
        "pub unsafe fn CTextEventSink__anon0____ctor_0(this_: *mut CTextEventSink__anon0) {}\n", m
    )
    assert "impl CTextEventSink__anon0 {" in rs
    assert "pub unsafe fn __ctor_0(&mut self" in rs


def test_a_type_nested_in_a_class_is_reachable_by_its_bare_name():
    """msctfime's sinks.h: `typedef INT (CALLBACK *FN_COMPARE)(..)` inside a class."""
    m = ModuleModel()
    for n in ("CActiveLanguageProfileNotifySink", "CicProfile"):
        m.classes[n] = ClassModel(n, n, "class", "s.h")
    island = (
        "pub type CActiveLanguageProfileNotifySink_FN_COMPARE = Option<fn()>;\n"
        "pub struct CicProfile_tagLANG_PROF_ENUM_ARG {\n    pub a: u32,\n}\n"
        "pub type CicProfile_LANG_PROF_ENUM_ARG = CicProfile_tagLANG_PROF_ENUM_ARG;\n"
        "pub type LANG_PROF_ENUM_ARG = u32;\n"
    )
    glue = cpp_app._render_island_glue(m, island)
    assert "pub type FN_COMPARE = CActiveLanguageProfileNotifySink_FN_COMPARE;" in glue
    assert "pub type tagLANG_PROF_ENUM_ARG = CicProfile_tagLANG_PROF_ENUM_ARG;" in glue
    assert "pub type LANG_PROF_ENUM_ARG =" not in glue  # the island already has one
    m.classes["tagLANG_PROF_ENUM_ARG"] = ClassModel(
        "tagLANG_PROF_ENUM_ARG", "tagLANG_PROF_ENUM_ARG", "struct", "p.h"
    )
    glue = cpp_app._render_island_glue(m, island)
    assert "pub type tagLANG_PROF_ENUM_ARG =" not in glue  # cppapp renders that class


def test_island_glue_gives_a_packed_interface_no_deref():
    """shlobj.h's `#pragma pack`: `&self._base` of a packed field is E0793."""
    island = (
        "#[repr(C, packed)]\n#[derive(Debug, Copy, Clone)]\n"
        "pub struct IShellFolder {\n    pub _base: IUnknown,\n}\n"
        "#[repr(C)]\npub struct ITfLangBarMgr_P {\n    pub _base: ITfLangBarMgr,\n}\n"
    )
    glue = cpp_app._render_island_glue(ModuleModel(), island)
    assert "Deref for IShellFolder" not in glue
    assert "Deref for ITfLangBarMgr_P" in glue


def test_a_module_operator_is_named_translatably_and_exported_under_its_symbol():
    from types import SimpleNamespace

    from rustconv.cpp_model import _Extractor

    ex = SimpleNamespace(_overloads={})
    assert _Extractor.fn_rust_name(ex, {"name": "operator new"}) == "cxx_operator_new"  # type: ignore[arg-type]
    assert _Extractor.fn_rust_name(ex, {"name": "operator delete[]"}) == (  # type: ignore[arg-type]
        "cxx_operator_delete_array"
    )
    m = ModuleModel()
    m.allocators = {"new:CicNoThrow": "_ZnwjRK10CicNoThrow", "delete": "_ZdlPv"}
    m.allocator_fns = {"new:CicNoThrow": "cxx_operator_new__0", "delete": "cxx_operator_delete"}
    rs = cpp_app._allocator_exports(m)
    assert 'export_name = "_ZnwjRK10CicNoThrow"' in rs
    assert 'export_name = "_ZnwyRK10CicNoThrow"' in rs  # size_t is `y` on 64-bit
    assert "fn cxx_operator_new__0(n: usize, tag: *const core::ffi::c_void)" in rs
    assert "cxx_operator_new__0(n, tag)" in rs
    assert 'export_name = "_ZdlPv")]' in rs and "cxx_operator_delete(p) }" in rs
    assert ModuleModel.from_json(m.to_json()).allocator_fns == m.allocator_fns
    assert cpp_app._allocator_exports(ModuleModel()) == ""


def _pair():
    """msctfime's shape: CCompFrameWindow : CUIFWindow, both the module's."""
    m = ModuleModel()
    base = ClassModel("CUIFWindow", "CUIFWindow", "class", "w.h")
    base.fields = [Field("m_hWnd", "HWND")]
    derived = ClassModel("CCompFrameWindow", "CCompFrameWindow", "class", "c.h")
    derived.bases = [Base("CUIFWindow", "public")]
    for c in (base, derived):
        m.classes[c.qualified] = c
    return m


def test_a_class_derefs_to_its_own_modules_primary_base():
    rs = cpp_app.render_classes(_pair())
    assert "impl core::ops::Deref for CCompFrameWindow { type Target = CUIFWindow;" in rs
    assert "impl core::ops::DerefMut for CCompFrameWindow {" in rs


def test_a_class_over_a_dependencys_class_does_not_derive_copy():
    m = ModuleModel()
    grip = ClassModel("CDefCompFrameGripper", "CDefCompFrameGripper", "class", "g.h")
    grip.bases = [Base("CUIFGripper", "public")]
    held = ClassModel("CHolder", "CHolder", "class", "h.h")
    held.fields = [Field("m_grip", "const CUIFGripper")]
    plain = ClassModel("CPlain", "CPlain", "class", "p.h")
    plain.fields = [Field("x", "int")]
    for c in (grip, held, plain):
        m.classes[c.qualified] = c
    island = "pub use cicero_rust::cicero::cpp_classes::CUIFGripper; // cicero-rust owns it\n"
    rs = cpp_app.render_classes(m, frozenset(), island)
    for name in ("CDefCompFrameGripper", "CHolder"):
        assert f"#[repr(C)]\npub struct {name} {{" in rs
        assert f"Copy)]\n#[repr(C)]\npub struct {name} {{" not in rs
    assert "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct CPlain {" in rs


def test_a_reference_member_of_an_aggregate_static_takes_the_address():
    assert cpp_app._is_reference("REFGUID") and cpp_app._is_reference("const GUID &")
    assert not cpp_app._is_reference("GUID") and not cpp_app._is_reference("REFERENCE_TIME_x")
    m = ModuleModel()
    mb = ClassModel("MODEBIAS", "MODEBIAS", "struct", "m.cpp")
    mb.fields = [Field("m_guid", "REFGUID"), Field("m_dwBias", "DWORD")]
    m.classes[mb.qualified] = mb
    g = GlobalVar("g_ModeBias", "const MODEBIAS [1]", "m.cpp", "{ { GUID_MODEBIAS_NONE, 0 } }")
    rs = cpp_app.aggregate_static(g, cpp_app.Hierarchy(m), m)
    assert rs is not None
    assert "m_guid: core::ptr::addr_of!(GUID_MODEBIAS_NONE) as _" in rs
    assert "m_dwBias: (0) as _" in rs


def test_an_elaborated_const_table_of_pointers_renders_by_declared_fields():
    """cabview's `static const struct FOLDERCOLUMN {..} g_Columns[] = {..}`: the `struct`
    keyword hid it from the zip and the model invented every field name. A raw pointer is
    not Sync, so the never-written const table is a `static mut`."""
    m = ModuleModel()
    fc = ClassModel("FOLDERCOLUMN", "FOLDERCOLUMN", "struct", "f.cpp")
    fc.fields = [Field("TextId", "BYTE"), Field("pkg", "const GUID *"), Field("pki", "BYTE")]
    m.classes[fc.qualified] = fc
    g = GlobalVar(
        "g_Columns",
        "const struct FOLDERCOLUMN [2]",
        "f.cpp",
        "{ { IDS_A, &FMTID_Storage, PID_STG_NAME }, { IDS_B, &CLSID_X, 0 } }",
    )
    rs = cpp_app.aggregate_static(g, cpp_app.Hierarchy(m), m)
    assert rs is not None and rs.startswith("pub static mut g_Columns: [FOLDERCOLUMN; 2]")
    assert "TextId: (IDS_A) as _, pkg: core::ptr::addr_of!(FMTID_Storage) as _" in rs
    assert "pkg: core::ptr::addr_of!(CLSID_X) as _, pki: (0) as _" in rs


def test_a_constructor_parameter_named_like_a_rust_keyword_is_escaped():
    """certmgr's CStoreList(StoreType type): the __make/__new wrappers took `type` bare."""
    c = ClassModel("CStoreList", "CStoreList", "class", "s.hpp")
    c.methods = [
        _m("CStoreList", "ctor", params=[("type", "StoreType")], body=("s.hpp", 0, 1), lowered="{}")
    ]
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m)
    assert "CStoreList__make_0(r#type: StoreType)" in rs
    assert "(type:" not in rs


def test_a_global_with_a_no_argument_constructor_is_initialized_by_cpp_classes():
    """certmgr's `CCertMgrModule _AtlModule;`: the model turned the C stub's
    `_AtlModule.__ctor_0();` into an invented extern twice, so it is rendered, not bought."""
    from rustconv.cpp_model import GlobalVar

    mod = ClassModel("M", "M", "class", "m.cpp")
    mod.methods = [_m("M", "ctor", body=("m.cpp", 0, 1), lowered="{}")]
    m = ModuleModel()
    m.classes[mod.qualified] = mod
    m.globals = [GlobalVar("_AtlModule", "M", "m.cpp", None)]
    rs = cpp_app.render_classes(m)
    assert 'pub unsafe extern "C" fn __cxx_global_init() {' in rs
    assert "(*core::ptr::addr_of_mut!(_AtlModule)).__ctor_0();" in rs
    h = cpp_app.Hierarchy(m)
    # no synthetic C at all: a new preamble line is a unit the response cache never bought
    assert cpp_app._global_init(m, h) == ""


def test_a_class_holding_an_stl_container_is_not_copy():
    """drwtsn32's ModuleData holds a std::string: its destructor frees, so no Copy."""
    c = ClassModel("ModuleData", "ModuleData", "struct", "d.h")
    c.fields = [Field("ModuleName", "std::string"), Field("Size", "DWORD")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m)
    assert "pub ModuleName: StdString," in rs
    assert "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct ModuleData" not in rs


def test_a_string_macro_beside_a_literal_is_concatenated_before_the_model_sees_it():
    """drwtsn32's `xfprintf(output, "%5d: %ls" NEWLINE, ...)` came back as
    `xfprintf(output, NEWLINE, ...)`: the literal was dropped. Fold it like phase 6 does."""
    from rustconv import cpp_lower

    macros = cpp_lower.string_macros(['#define NEWLINE "\\r\\n"\n#define K L"k"\n'])
    fold = cpp_lower.concat_string_macros
    assert fold('f(o, "%5d: %ls" NEWLINE, p);', macros) == 'f(o, "%5d: %ls\\r\\n", p);'
    assert fold('f(o, NEWLINE "a" NEWLINE NEWLINE);', macros) == 'f(o, "\\r\\na\\r\\n\\r\\n");'
    assert fold('g("x" K);', macros) == 'g(L"xk");'
    # standalone uses stay names: their bodies keep the response-cache key they were bought under
    assert fold("f(o, NEWLINE);", macros) == "f(o, NEWLINE);"
    # a hex escape would swallow the next literal's first chars: left as written
    assert fold('f("\\x4" NEWLINE);', macros) == 'f("\\x4" NEWLINE);'


def test_a_method_with_a_lifetime_parameter_is_still_moved_into_its_impl():
    """mmc_new's `CRecentFileEntry__FileName<'a>(this_: *mut ..) -> &'a CAtlString`."""
    c = ClassModel("CRecentFileEntry", "CRecentFileEntry", "class", "r.h")
    m = ModuleModel()
    m.classes[c.qualified] = c
    rust = (
        "pub unsafe fn CRecentFileEntry__FileName<'a>(this_: *mut CRecentFileEntry)"
        " -> &'a CAtlString {\n    &(*this_).m_FileName\n}\n"
    )
    out = cpp_app.assemble(rust, m)
    assert "impl CRecentFileEntry {" in out
    assert "pub unsafe fn FileName<'a>(&mut self) -> &'a CAtlString {" in out
    assert "CRecentFileEntry__FileName" not in out


def test_a_wide_string_global_is_a_static_of_its_units():
    from rustconv.cpp_app import wide_string_static
    from rustconv.cpp_model import GlobalVar

    g = GlobalVar("UsageString", "const WCHAR[6]", "x.h", 'L"a\\\\\\n"')
    assert wide_string_static(g) == "pub static UsageString: [u16; 6] = [97, 92, 10, 0, 0, 0];"
    g = GlobalVar("s", "WCHAR []", "x.h", 'L"hi"')
    assert wide_string_static(g) == "pub static mut s: [u16; 3] = [104, 105, 0];"
    # Not a lone wide literal (a macro the model must resolve): the model gets it.
    assert wide_string_static(GlobalVar("t", "const WCHAR[4]", "x.h", 'L"a" X')) is None
    assert wide_string_static(GlobalVar("u", "const WCHAR[1]", "x.h", 'L"ab"')) is None


def test_a_class_member_with_no_initializer_is_default_constructed():
    # rapps: CUiContainer has no constructor of its own; its `CUiCollection m_Children`
    # (a CPointerArray whose constructor calls DPA_Create) was left zeroed, and the first
    # GetCount read address 0. A plain member, a pointer member and a member whose class
    # has nothing to construct get no call.
    arr = ClassModel(
        "CPointerArray",
        "CPointerArray",
        "class",
        "r.h",
        polymorphic=True,
        methods=[_m("CPointerArray", "ctor", [("GrowthRate", "INT")])],
    )
    arr.methods[0].params[0].default = "10"
    coll = ClassModel(
        "CUiCollection", "CUiCollection", "class", "r.h", [Base("CPointerArray", "public")]
    )
    plain = ClassModel("CPlain", "CPlain", "struct", "r.h", fields=[Field("x", "INT")])
    cont = ClassModel(
        "CUiContainer",
        "CUiContainer",
        "class",
        "r.h",
        fields=[
            Field("m_Children", "CUiCollection"),
            Field("m_pOther", "CUiCollection *"),
            Field("m_Plain", "CPlain"),
            Field("n", "INT"),
        ],
    )
    model = ModuleModel(classes={c.name: c for c in (arr, coll, plain, cont)})
    h = cpp_app.Hierarchy(model)
    for c in model.classes.values():
        _assign_names(c)
    lines = cpp_app._ctor_prologue(cont, None, h, model)
    assert lines == ["    this_->m_Children.__ctor_0();"]


def test_a_qualified_base_call_is_non_virtual():
    # rapps: CUiWindow<CToolbar>::ComputeMinimalSize's `return CUiBox::ComputeMinimalSize(size);`
    # reached the virtual dispatcher -- its own override -- and recursed forever.
    box = ClassModel(
        "CUiBox",
        "CUiBox",
        "class",
        "r.h",
        polymorphic=True,
        methods=[
            _m("ComputeMinimalSize", params=[("size", "SIZE *")], virtual=True, body=("r.h", 0, 1)),
            _m("Plain", body=("r.h", 0, 1)),
        ],
    )
    win = ClassModel("CWin", "CWin", "class", "r.h", [Base("CUiBox", "public")], polymorphic=True)
    model = ModuleModel(classes={c.name: c for c in (box, win)})
    for c in model.classes.values():
        _assign_names(c)
    h = cpp_app.Hierarchy(model)
    body = (
        "{ return CUiBox::this_->__base0.ComputeMinimalSize(size); "
        "CUiBox::this_->__base0.Plain(); CListView::this_->Create(p); }"
    )
    out = cpp_app._qualified_base_calls(body, h)
    assert "this_->__base0.ComputeMinimalSize__body(size)" in out
    assert "this_->__base0.Plain()" in out and "CUiBox::" not in out
    assert "CListView::this_->Create(p)" in out  # no base path: left alone


def test_an_empty_constructor_is_a_definition_the_scanner_sees(tmp_path):
    # cicero's `CUIFSystemInfo() { }`: wrapped as `{ { } }` it parses as a declaration with
    # a brace initializer, the scanner dropped it, and `__make_0` called a missing `__ctor_0`.
    from pathlib import Path

    from rustconv.cpp_app import Hierarchy, _synthetic_method
    from rustconv.scanner import scan_file

    m = _model()
    info = ClassModel("SysInfo", "SysInfo", "class", "s.h")
    info.fields = [Field("n", "unsigned int")]
    info.methods = [_m("SysInfo", "ctor", body=("s.h", 0, 1), lowered="{ }")]
    _assign_names(info)
    m.classes[info.qualified] = info
    unit = _synthetic_method(info, info.methods[0], Hierarchy(m), m)
    p = Path(tmp_path) / "s_h.hpp"
    p.write_text(unit)
    assert [f.name for f in scan_file(p).functions] == ["SysInfo____ctor_0"]


def test_a_module_declared_interface_is_laid_out_as_an_interface_not_a_class():
    # zipfldr's IZip.hpp: `struct IZip : public IUnknown { virtual unzFile getZip() PURE; };`
    izip = ClassModel(
        "IZip",
        "IZip",
        "struct",
        "IZip.hpp",
        polymorphic=True,
        bases=[Base("IUnknown", "public")],
        methods=[_m("getZip", ret="unzFile", virtual=True, pure=True)],
    )
    model = ModuleModel(classes={"IZip": izip})
    island = (
        "pub struct IUnknownVtbl {\n"
        '    pub QueryInterface: ::core::option::Option<unsafe extern "system" fn(This: *mut '
        "IUnknown, riid: *const IID, ppvObject: *mut *mut c_void) -> HRESULT>,\n"
        '    pub AddRef: ::core::option::Option<unsafe extern "system" fn(This: *mut IUnknown) '
        "-> ULONG>,\n"
        '    pub Release: ::core::option::Option<unsafe extern "system" fn(This: *mut IUnknown) '
        "-> ULONG>,\n}\n"
    )
    h = cpp_app.Hierarchy(model, cpp_app.parse_com_vtbls(island))
    assert "IZip" in h.module_ifaces and "IZip" not in h.by_short
    assert [s.name for s in h.com["IZip"]] == ["QueryInterface", "AddRef", "Release", "getZip"]
    text = cpp_app._render_module_interface("IZip", h.com["IZip"])
    assert 'pub getZip: Option<unsafe extern "system" fn(This: *mut IZip) -> unzFile>,' in text
    assert "pub unsafe fn getZip(&mut self) -> unzFile {" in text


_IUNKNOWN_ISLAND = (
    "pub struct IUnknownVtbl {\n"
    '    pub QueryInterface: ::core::option::Option<unsafe extern "system" fn(This: *mut '
    "IUnknown, riid: *const IID, ppvObject: *mut *mut c_void) -> HRESULT>,\n"
    '    pub AddRef: ::core::option::Option<unsafe extern "system" fn(This: *mut IUnknown) '
    "-> ULONG>,\n"
    '    pub Release: ::core::option::Option<unsafe extern "system" fn(This: *mut IUnknown) '
    "-> ULONG>,\n}\n"
)


def _iwineventhandler():
    # shlobj_undoc.h: DECLARE_INTERFACE_(IWinEventHandler, IUnknown) re-declares
    # QueryInterface/AddRef/Release before its own two methods.
    return ClassModel(
        "IWinEventHandler",
        "IWinEventHandler",
        "struct",
        "shlobj_undoc.h",
        polymorphic=True,
        bases=[Base("IUnknown", "public")],
        methods=[
            # with the base's own arity, as the header declares it: the override is
            # keyed by (name, arity), so a fixture without the parameters adds a slot
            _m(
                "QueryInterface",
                params=[("riid", "REFIID"), ("ppvObject", "void **")],
                ret="HRESULT",
                virtual=True,
                pure=True,
            ),
            _m("AddRef", ret="ULONG", virtual=True, pure=True),
            _m("Release", ret="ULONG", virtual=True, pure=True),
            _m("OnWinEvent", ret="HRESULT", virtual=True, pure=True),
            _m("IsWindowOwner", ret="HRESULT", virtual=True, pure=True),
        ],
    )


def test_a_redeclared_base_method_overrides_its_slot_and_adds_none():
    model = ModuleModel(classes={"IWinEventHandler": _iwineventhandler()})
    h = cpp_app.Hierarchy(model, cpp_app.parse_com_vtbls(_IUNKNOWN_ISLAND))
    assert [s.name for s in h.com["IWinEventHandler"]] == [
        "QueryInterface",
        "AddRef",
        "Release",
        "OnWinEvent",
        "IsWindowOwner",
    ]


def test_c_comments_are_stripped_but_literals_kept():
    text = '{ A, 1 }, // { B, 2 },\n/* { C, 3 }, */ { D, L"//x" }'
    assert cpp_app._strip_c_comments(text) == '{ A, 1 }, \n { D, L"//x" }'


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_std_nothrow_new_lowers_like_a_plain_new(tmp_path):
    """shlwapi's querysrc.cpp: `new(std::nothrow) CRegistrySource()`. Unlowered, the call
    seal tokenized `new(std::nothrow)` and `CRegistrySource()` as two calls and rejected
    both bodies on every sample."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef __SIZE_TYPE__ size_t;\n"
        "namespace std { typedef ::size_t size_t;\n"
        "  struct nothrow_t { }; extern const nothrow_t nothrow; }\n"
        "void* operator new(std::size_t size, const std::nothrow_t&) noexcept;\n"
        "class Item { public: int v; Item() : v(0) {} Item(int x) : v(x) {} };\n"
        "Item* make() { return new(std::nothrow) Item(); }\n"
        "Item* make2(int a) { return new (std::nothrow) Item(a); }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    by = {f.name: f.lowered for f in ex.model.functions}
    assert "nothrow" not in by["make"] and "Item__new_0()" in by["make"]
    assert "nothrow" not in by["make2"] and "Item__new_1(a)" in by["make2"]


def test_a_com_base_with_a_virtual_dtor_keeps_the_interface_vptr_at_offset_0():
    """shlwapi's CBasePropertyBag : IPropertyBag, with `virtual ~CBasePropertyBag()` and
    derived bags. Its own `__vtbl` (the destructor table) must not take offset 0 from the
    interface: `CComPtr<CMemPropertyBag>` AddRefs/Releases through slots 1 and 2 of offset 0,
    and with `__vtbl` there it called `__drop` on a fresh bag."""
    base = ClassModel("CBase", "CBase", "class", "c.hpp", polymorphic=True)
    base.bases = [Base("IEmptyVolumeCacheCallBack", "public")]
    base.fields = [Field("m_cRef", "LONG")]
    for name, params, ret in (
        ("QueryInterface", [("riid", "REFIID"), ("ppv", "void **")], "HRESULT"),
        ("AddRef", [], "ULONG"),
        ("Release", [], "ULONG"),
        ("ScanProgress", [("a", "DWORDLONG"), ("b", "DWORD"), ("c", "LPCWSTR")], "HRESULT"),
    ):
        base.methods.append(
            _m(name, params=params, ret=ret, virtual=True, body=("c.hpp", 0, 1), lowered="{ 0 }")
        )
    base.methods.append(_m("~CBase", kind="dtor", virtual=True, body=("c.hpp", 0, 1), lowered="{}"))
    derived = ClassModel("CDerived", "CDerived", "class", "c.hpp", polymorphic=True)
    derived.bases = [Base("CBase", "public")]
    derived.fields = [Field("m_x", "int")]
    derived.methods.append(
        _m("~CDerived", kind="dtor", virtual=True, body=("c.hpp", 0, 1), lowered="{}")
    )
    for c in (base, derived):
        _assign_names(c)
    m = ModuleModel()
    m.classes[base.qualified] = base
    m.classes[derived.qualified] = derived
    rs = cpp_app.render_classes(m, frozenset(), _ISLAND_VTBL)
    assert (
        "pub struct CBase {\n    pub __base0: IEmptyVolumeCacheCallBack,\n"
        "    pub __vtbl: *const CBase__vtbl," in rs
    )
    assert "pub struct CDerived {\n    pub __base0: CBase," in rs


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_member_function_address_lowers_to_some_path(tmp_path):
    """ucx01000's `StartOperation(Request, &UcxUsbDevice::CompleteHubRequest, 0)`."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "class Dev { public: int v;\n"
        "  void Done() { v = 1; }\n"
        "  void Start(void (Dev::*cb)()) { (this->*cb)(); }\n"
        "  void Go() { Start(&Dev::Done); }\n"
        "};\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["Dev"].methods if m.name == "Go"]
    assert "Start(Some(Dev::Done))" in go


def test_construction_helpers_follow_an_island_typedef_name():
    """ucx01000: `typedef struct _UCXENDPOINT_INIT UcxEndpointInit;` lands in the island as
    `pub type UcxEndpointInit = _UCXENDPOINT_INIT;`, and pipe.cpp's body asked for
    `UcxEndpointInit__zeroed()`."""
    from rustconv.cpp_model import ModuleModel

    rendered = (
        "pub unsafe fn _UCXENDPOINT_INIT__zeroed() -> _UCXENDPOINT_INIT { core::mem::zeroed() }\n"
        "pub unsafe fn _UCXENDPOINT_INIT__new_in_0(__p: *mut _UCXENDPOINT_INIT) "
        "-> *mut _UCXENDPOINT_INIT { __p }\n"
        "pub unsafe fn Other__zeroed() -> Other { core::mem::zeroed() }\n"
    )
    island = "pub type UcxEndpointInit = _UCXENDPOINT_INIT;\npub type ULONG = u32;\n"
    got = cpp_app._typedef_helper_aliases(rendered, ModuleModel(), island, frozenset())
    assert got == [
        "pub use self::_UCXENDPOINT_INIT__new_in_0 as UcxEndpointInit__new_in_0;",
        "pub use self::_UCXENDPOINT_INIT__zeroed as UcxEndpointInit__zeroed;",
    ]


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_placement_operator_spelled_in_typedefs_still_constructs_in_place(tmp_path):
    """ucx01000's ucxutil.h: `inline PVOID operator new(size_t Size, PVOID Where) noexcept`
    -- clang's type is `PVOID (size_t, PVOID) noexcept`, not `void *(..)`."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef __SIZE_TYPE__ size_t; typedef void *PVOID;\n"
        "inline PVOID operator new(size_t Size, PVOID Where) noexcept { return Where; }\n"
        "class Ep { public: int v; Ep() : v(0) {} };\n"
        "PVOID ctx_of(int h);\n"
        "Ep* adopt(int h) { Ep *c = new (ctx_of(h)) Ep(); return c; }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    by = {f.name: f.lowered for f in ex.model.functions}
    assert "Ep *c = Ep__new_in_0((ctx_of(h)) as *mut Ep);" in by["adopt"]


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_lvalue_to_an_external_reference_parameter_passes_its_address(tmp_path):
    """guiddef.h's C++ `IsEqualGUID(REFGUID, REFGUID)`: bindgen and the shared macro take
    pointers, the C++ text passes objects (ucx01000's rhubpdo.cpp)."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    hdr = tmp_path / "sdk.h"
    hdr.write_text(
        "struct GUID { unsigned a; };\n"
        "int IsEqualGUID(const GUID &x, const GUID &y);\n"
        "int ByValue(GUID x);\n"
        "extern const GUID G1;\n"
    )
    src = tmp_path / "t.cpp"
    src.write_text(
        '#include "sdk.h"\n'
        "class Pdo { public: int v;\n"
        "  int Is(const GUID *Type) { return IsEqualGUID(*Type, G1) + ByValue(*Type); }\n"
        "};\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
            cwd=tmp_path,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (body,) = [m.lowered for m in ex.model.classes["Pdo"].methods if m.name == "Is"]
    assert "IsEqualGUID(&(*Type), &(G1))" in body
    assert "ByValue(*Type)" in body


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_static_member_declared_by_a_stdcall_typedef_is_system_on_64_bit(tmp_path):
    """ucx01000: `static EVT_WDF_OBJECT_CONTEXT_DESTROY EvtDestroy;` -- the convention is
    in wdfobject.h's typedef (`VOID STDCALL EVT_..(..)`), and a 64-bit AST drops it."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef void *WDFOBJECT;\n"
        "#define STDCALL __stdcall\n"
        "typedef void STDCALL EVT_DESTROY(WDFOBJECT Object);\n"
        "class A { public: int v; static EVT_DESTROY EvtDestroy; static void Plain(int); };\n"
        "void A::EvtDestroy(WDFOBJECT o) { (void)o; }\n"
        "void A::Plain(int x) { (void)x; }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=x86_64-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    abis = {m.name: m.abi for m in ex.model.classes["A"].methods}
    assert abis == {"EvtDestroy": "system", "Plain": ""}


def test_an_assembled_stdcall_static_member_is_brought_up_to_system():
    from rustconv.cpp_model import ClassModel, Method, ModuleModel

    model = ModuleModel()
    cls = ClassModel(name="UcxController", qualified="UcxController", tag="class", file="h.h")
    cls.methods = [
        Method(
            name="EvtDestroy",
            kind="method",
            params=[],
            return_type="void",
            static=True,
            abi="system",
        ),
        Method(name="Plain", kind="method", params=[], return_type="void", static=True),
    ]
    model.classes["UcxController"] = cls
    rust = (
        "impl UcxController {\n"
        "    pub unsafe fn EvtDestroy(Object: WDFOBJECT) {\n"
        "        let x = 1;\n"
        "    }\n"
        "    pub unsafe fn Plain(a: u32) {}\n"
        "}\n"
    )
    once = cpp_app.system_statics(rust, model)
    assert 'pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT)' in once
    assert "    pub unsafe fn Plain(a: u32)" in once
    assert cpp_app.system_statics(once, model) == once


def test_a_pool_allocator_new_allocates_then_constructs_into_it(tmp_path):
    """portcls (kcom.h): `operator new(size_t, POOL_TYPE, ULONG)` and
    `new(NonPagedPool, TAG) CPort(NULL)` -- 25 sites the model rewrote as an invented
    `new(..)` plus a method named after the class."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef __SIZE_TYPE__ size_t; typedef void *PVOID; typedef unsigned long ULONG;\n"
        "typedef int POOL_TYPE;\n"
        "PVOID operator new(size_t Size, POOL_TYPE Pool, ULONG Tag);\n"
        "class Port { public: int v; Port(PVOID o) : v(0) {} };\n"
        "Port* make() { Port *p = new(1, 0x6c6f6f50) Port(0); return p; }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    by = {f.name: f.lowered for f in ex.model.functions}
    assert (
        "Port *p = Port__new_in_0((cxx_operator_new(core::mem::size_of::<Port>(), 1, "
        "0x6c6f6f50)) as *mut Port, 0);"
    ) in by["make"]


def test_a_redeclared_base_method_overrides_its_interface_slot():
    """portcls: every interface opens with kcom.h's DEFINE_ABSTRACT_UNKNOWN() -- IUnknown's
    three methods declared AGAIN -- and each Vtbl got them twice (735 duplicate fields)."""
    from rustconv.cpp_app import ComSlot, _module_interface_slots
    from rustconv.cpp_model import Base, ClassModel, Method, ModuleModel, Param

    def pure(name, params, ret="ULONG"):
        return Method(name, "method", params, ret, virtual=True, pure=True)

    unk = [
        ComSlot("QueryInterface", [("riid", "*const IID"), ("ppv", "*mut *mut c_void")], "HRESULT"),
        ComSlot("AddRef", [], "ULONG"),
        ComSlot("Release", [], "ULONG"),
    ]
    cls = ClassModel(
        "IIrpTarget", "IIrpTarget", "struct", "i.hpp", bases=[Base("IUnknown", "public")]
    )
    cls.methods = [
        pure(
            "QueryInterface",
            [Param("InterfaceId", "REFIID"), Param("Interface", "PVOID *")],
            "NTSTATUS",
        ),
        pure("AddRef", []),
        pure("Release", []),
        pure("Close", [Param("Irp", "PIRP")], "NTSTATUS"),
    ]
    slots = _module_interface_slots(cls, {"IUnknown": unk}, ModuleModel())
    assert slots is not None
    assert [s.name for s in slots] == ["QueryInterface", "AddRef", "Release", "Close"]


def test_a_descriptor_table_takes_addresses_and_lengths_of_static_arrays():
    """portcls's miniport_dmus: a static may take a `static mut`'s address, never read it."""
    from rustconv.cpp_app import _data_static_value, _static_guid

    arrays = {"MiniportPins": 5}
    assert _data_static_value("SIZEOF_ARRAY(MiniportPins)", arrays) == "5 as _"
    # A single (non-array) static measured by sizeof: its declared type, no reference taken.
    assert (
        _data_static_value(
            "sizeof(EventSet) / sizeof(KSEVENT_ITEM)", arrays, "*", {"EventSet": "KSEVENT_ITEM"}
        )
        == "(core::mem::size_of::<@@T:KSEVENT_ITEM@@>() / "
        "core::mem::size_of::<@@T:KSEVENT_ITEM@@>()) as _"
    )
    assert (
        _data_static_value("(const KSPROPERTY_ITEM*)&MiniportPins", arrays)
        == "core::ptr::addr_of!(MiniportPins) as _"
    )
    # ks.h's DEFINE_KSPROPERTY_SET measures the table by the item type.
    assert _data_static_value("sizeof(MiniportPins) / sizeof(PCPIN_DESCRIPTOR)", arrays) == "5 as _"
    assert _data_static_value("(MiniportPins)", arrays) == "core::ptr::addr_of!(MiniportPins) as _"
    # A NULL handler slot of an island-only struct is None, not `0 as Option<fn>` ...
    assert _data_static_value("NULL", arrays) == "unsafe { core::mem::zeroed() }"
    # ... but a known integer field keeps the plain cast.
    assert _data_static_value("0", arrays, "DWORD") is None
    # ks.h's `{STATICGUIDOF(KSCATEGORY_AUDIO)}`: the GUID's own eleven numbers.
    assert _static_guid("KSCATEGORY_AUDIO") == (
        "GUID { Data1: 0x6994AD04, Data2: 0x93EF, Data3: 0x11D0, "
        "Data4: [0xA3, 0xCC, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] }"
    )


def test_a_macro_built_property_table_renders_from_clangs_own_layout(tmp_path):
    """portcls: `DEFINE_KSPROPERTY_TOPOLOGYSET(Set, Handler);` expands to the whole table; the
    model, given the macro, left every PropertyId 0 in two TUs and invented a field in a
    third. clang's InitListExpr names every member, anonymous unions included."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_app, cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef unsigned long ULONG; typedef unsigned char BOOLEAN;\n"
        "typedef long (*PFNH)(void *irp, void *id, void *data);\n"
        "typedef struct { ULONG Set; ULONG Id; } KSPROPERTY;\n"
        "typedef struct { ULONG PropertyId; union { PFNH GetPropertyHandler; BOOLEAN GetSupported; };\n"
        "  ULONG MinProperty; ULONG MinData; union { PFNH SetPropertyHandler; BOOLEAN SetSupported; };\n"
        "} KSPROPERTY_ITEM;\n"
        "enum { KSPROPERTY_TOPOLOGY_CATEGORIES, KSPROPERTY_TOPOLOGY_NODES };\n"
        "#define ITEM(Id, H, D) { Id, {(PFNH)H}, sizeof(KSPROPERTY), D, {(PFNH)0} }\n"
        "#define DEFINE_SET(Name, H) const KSPROPERTY_ITEM Name[] = { "
        "ITEM(KSPROPERTY_TOPOLOGY_CATEGORIES, H, 0), ITEM(KSPROPERTY_TOPOLOGY_NODES, H, sizeof(ULONG)) }\n"
        "long Handler(void *irp, void *id, void *data) { return 0; }\n"
        "DEFINE_SET(TopoSet, Handler);\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    (g,) = [g for g in ex.model.globals if g.name == "TopoSet"]
    rs = cpp_app._init_tree_static(g, ex.model)
    assert rs is not None
    assert rs.startswith("pub static mut TopoSet: [KSPROPERTY_ITEM; 2] = [")
    # The second item: its id by NAME, the handler through bindgen's anonymous union, both
    # sizes by type; the zero SetPropertyHandler left to the zeroed start.
    assert (
        "__lit.PropertyId = (KSPROPERTY_TOPOLOGY_NODES) as _; "
        "__lit.__bindgen_anon_1.GetPropertyHandler = Some(Handler); "
        "__lit.MinProperty = (core::mem::size_of::<KSPROPERTY>()) as _; "
        "__lit.MinData = (core::mem::size_of::<ULONG>()) as _; } __lit }"
    ) in rs
    assert "SetPropertyHandler" not in rs


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_method_alias_macro_is_expanded_as_the_preprocessor_did(tmp_path):
    """portcls.h's `#define FindTranslatedPort(n) FindTranslatedEntry(CmResourceTypePort, (n))`:
    the model kept the alias as a method name nothing has."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    inc = tmp_path / "inc"
    inc.mkdir()
    (inc / "rl.h").write_text(
        "enum { CmResourceTypePort = 1 };\n"
        "struct IResourceList { virtual void *FindTranslatedEntry(int t, int i) = 0; };\n"
        "#define FindTranslatedPort(n) \\\n  FindTranslatedEntry(CmResourceTypePort, (n))\n"
    )
    mod = tmp_path / "mod"
    mod.mkdir()
    (mod / "t.cpp").write_text(
        '#include "rl.h"\n'
        "class P { public: void *Go(IResourceList *r); };\n"
        "void *P::Go(IResourceList *r) { return r->FindTranslatedPort(2); }\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "-x",
                "c++",
                f"-I{inc}",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(mod / "t.cpp"),
            ],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(mod, mod)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (go,) = [m.lowered for m in ex.model.classes["P"].methods if m.name == "Go"]
    assert "r->FindTranslatedEntry(CmResourceTypePort, (2))" in go


def test_an_interface_virtual_missing_pure_and_defined_nowhere_is_still_a_slot():
    """portcls's interfaces.hpp: `STDMETHOD_(NTSTATUS, Work)(THIS);` -- no PURE, no body
    anywhere. Refused as an interface, IKsWorkSink became a class calling `Work__body`."""
    from rustconv.cpp_app import ComSlot, _module_interface_slots
    from rustconv.cpp_model import Base, ClassModel, Method, ModuleModel

    unk = [ComSlot("AddRef", [], "ULONG")]
    cls = ClassModel(
        "IKsWorkSink", "IKsWorkSink", "struct", "i.hpp", bases=[Base("IUnknown", "public")]
    )
    cls.methods = [Method("Work", "method", [], "NTSTATUS", virtual=True, pure=False)]
    slots = _module_interface_slots(cls, {"IUnknown": unk}, ModuleModel())
    assert slots is not None and [s.name for s in slots] == ["AddRef", "Work"]
    # A virtual the module DEFINES is a class's method, not an interface slot.
    cls.methods[0].body = ("x.cpp", 0, 1)
    assert _module_interface_slots(cls, {"IUnknown": unk}, ModuleModel()) is None


def test_a_non_virtual_inline_helper_is_no_interface_slot():
    """portcls.h's IDmaChannel: beside the slot `PhysicalAddress(PHYSICAL_ADDRESS*)` sits an
    inline non-virtual `PhysicalAddress()` (its C++ ABI hack); it is not in the vtable."""
    from rustconv.cpp_app import ComSlot, _module_interface_slots
    from rustconv.cpp_model import Base, ClassModel, Method, ModuleModel, Param

    unk = [ComSlot("AddRef", [], "ULONG")]
    cls = ClassModel(
        "IDmaChannel", "IDmaChannel", "struct", "p.h", bases=[Base("IUnknown", "public")]
    )
    cls.methods = [
        Method(
            "PhysicalAddress",
            "method",
            [Param("pRet", "PHYSICAL_ADDRESS *")],
            "PHYSICAL_ADDRESS *",
            virtual=True,
            pure=True,
        ),
        Method("PhysicalAddress", "method", [], "PHYSICAL_ADDRESS", body=("p.h", 0, 1)),
    ]
    slots = _module_interface_slots(cls, {"IUnknown": unk}, ModuleModel())
    assert slots is not None and [(s.name, len(s.params)) for s in slots] == [
        ("AddRef", 0),
        ("PhysicalAddress", 1),
    ]


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_an_anonymous_union_member_and_an_element_address_render_from_clang(tmp_path):
    """portcls's miniport_dmus: KSDATARANGE is `union { struct {..}; LONGLONG Alignment; }`,
    and `&PinDataRangesBridge[0]` is an element's address. Refused, the model wrote both
    tables from memory and invented a `TechnologyGuid` field."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    src = tmp_path / "t.cpp"
    src.write_text(
        "typedef union { struct { unsigned FormatSize; unsigned Flags; }; long long Align; } DR;\n"
        "typedef struct { DR DataRange; unsigned Channels; } DRM;\n"
        "DRM Legacy = { { { sizeof(DRM), 0 } }, 0xFFFF };\n"
        "DR Bridge[] = { { { sizeof(DR), 4 } } };\n"
        "DR *Ptrs[] = { &Bridge[0] };\n"
    )
    ast = json.loads(
        subprocess.run(
            ["clang", "-x", "c++", "-fsyntax-only", "-Xclang", "-ast-dump=json", str(src)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    trees = {g.name: g.init_tree for g in ex.model.globals}
    assert trees["Legacy"]["sets"] == [
        [".DataRange.__bindgen_anon_1.FormatSize", "core::mem::size_of::<@@T:DRM@@>()"],
        [".Channels", "65535"],
    ]
    assert trees["Bridge"]["items"][0]["sets"][1] == [".__bindgen_anon_1.Flags", "4"]
    assert trees["Ptrs"]["items"][0]["text"] == "unsafe { core::ptr::addr_of!(Bridge[0]) } as _"


def test_a_method_alias_macro_is_also_a_wrapper_method(tmp_path):
    """portcls.h's FindTranslatedPort(n) inside a compiled-out DPRINT: clang never saw the
    call, and the prelude's DPRINT! type-checks it, so the interface carries the alias."""
    from rustconv.cpp_app import ComSlot, _alias_methods

    h = tmp_path / "portcls.h"
    h.write_text(
        "#define FindTranslatedPort(n) \\\n  FindTranslatedEntry(CmResourceTypePort, (n))\n"
        "#define NumberOfPorts() \\\n  NumberOfEntriesOfType(CmResourceTypePort)\n"
        "#define Unrelated(x) SomethingElse(x)\n"
    )
    slots = [
        ComSlot(
            "FindTranslatedEntry",
            [("Type", "CM_RESOURCE_TYPE"), ("Index", "ULONG")],
            "PCM_PARTIAL_RESOURCE_DESCRIPTOR",
        ),
        ComSlot("NumberOfEntriesOfType", [("Type", "CM_RESOURCE_TYPE")], "ULONG"),
    ]
    out = "\n".join(_alias_methods("IResourceList", slots, h))
    assert (
        "pub unsafe fn FindTranslatedPort(&mut self, n: ULONG) -> PCM_PARTIAL_RESOURCE_DESCRIPTOR"
        in out
    )
    assert "self.FindTranslatedEntry((CmResourceTypePort) as _, n)" in out
    assert "pub unsafe fn NumberOfPorts(&mut self) -> ULONG" in out
    assert "Unrelated" not in out


def test_a_member_function_pointer_is_two_words():
    """Itanium lays a pointer to member function out as { fn, this-adjustment }; the Rust
    `Option<unsafe fn>` is one word, so ucx01000's UcxUsbDevice was short after
    m_PendingOperationDone. The predicate that adds the zero `__<name>_adj` word:"""
    from rustconv import cpp_app
    from rustconv.cpp_model import ModuleModel

    m = ModuleModel()
    assert cpp_app._is_member_fn_ptr("void (UcxUsbDevice::*)()", m)
    assert cpp_app._is_member_fn_ptr(
        "SM_RESULT (ControllerResetMachine::*)(CrEvent) __attribute__((thiscall))", m
    )
    assert not cpp_app._is_member_fn_ptr("void (*)(void)", m)
    assert not cpp_app._is_member_fn_ptr("PVOID", m)


def test_a_dropped_generated_static_takes_its_attributes():
    text = (
        "// ---- file-scope preamble (translated) ----\n"
        "#[no_mangle]\n"
        "pub static CLSID_X: GUID = GUID { Data1: 1, Data4: [0; 8] };\n"
        "\n"
        "#[no_mangle]\n"
        'pub unsafe extern "system" fn Keep() {}\n'
    )
    got = cpp_app.drop_generated_statics(text, {"CLSID_X"})
    assert got == (
        "// ---- file-scope preamble (translated) ----\n"
        "\n"
        "#[no_mangle]\n"
        'pub unsafe extern "system" fn Keep() {}\n'
    )


def test_a_creator_class_call_lowers_to_the_atl_creator():
    plain = ClassModel("CFoo", "CFoo", "class", "f.h", polymorphic=True)
    model = ModuleModel(classes={"CFoo": plain})
    rust = "    return CFoo::_CreatorClass::CreateInstance(pUnkOuter, riid, ppv);\n"
    assert cpp_app.lower_creator_class(rust, model) == (
        "    return atl_rust::dll::creator::<CFoo>(pUnkOuter as _, riid as _, ppv as _);\n"
    )
    nested = "CFoo::_CreatorClass::CreateInstance(f(a), riid, ppv)"
    assert cpp_app.lower_creator_class(nested, model) == nested


def test_an_aggregatable_creator_class_lowers_to_the_aggregating_creator():
    # shellbars' CBandSite: explorer's taskbar site aggregates it, and the non-aggregating
    # creator would answer CLASS_E_NOAGGREGATION.
    agg = ClassModel("CBandSite", "CBandSite", "class", "b.h", polymorphic=True)
    agg.atl_declares["DECLARE_AGGREGATABLE"] = "CBandSite"
    only = ClassModel("COnly", "COnly", "class", "o.h", polymorphic=True)
    only.atl_declares["DECLARE_ONLY_AGGREGATABLE"] = "COnly"
    model = ModuleModel(classes={"CBandSite": agg, "COnly": only})
    rust = "CBandSite::_CreatorClass::CreateInstance(pUnkOuter, riid, ppv)"
    assert cpp_app.lower_creator_class(rust, model) == (
        "atl_rust::dll::agg_creator::<CBandSite>(pUnkOuter as _, riid as _, ppv as _)"
    )
    with pytest.raises(cpp_app.CppAppError, match="DECLARE_ONLY_AGGREGATABLE"):
        cpp_app.lower_creator_class(rust.replace("CBandSite", "COnly"), model)


def test_module_ancestors_reach_a_method_three_bases_up():
    """shdocvw's CMruPidlList : CMruNode : CMruLongList : CMruBase, where CMruBase defines
    IMruDataList::InitData: the slot search walks every module ancestor, nearest first."""
    classes = {}
    prev = None
    for name in ("CMruBase", "CMruLongList", "CMruNode", "CMruPidlList"):
        c = ClassModel(name, name, "class", "mrulist.cpp", polymorphic=True)
        if prev is not None:
            c.bases = [Base(prev, "public")]
        classes[name] = c
        prev = name
    m = ModuleModel()
    m.classes.update(classes)
    h = cpp_app.Hierarchy(m)
    got = [c.name for c in cpp_app._module_ancestors(h, classes["CMruPidlList"])]
    assert got == ["CMruNode", "CMruLongList", "CMruBase"]
    assert cpp_app.h_path(h, classes["CMruPidlList"], classes["CMruBase"]) == (
        "__base0.__base0.__base0."
    )


def test_wnd_class_name_through_an_object_like_define(tmp_path, monkeypatch):
    """shdocvw's `DECLARE_WND_CLASS_EX(NSCBANDCLASSNAME, 0, COLOR_3DFACE)` with
    `#define NSCBANDCLASSNAME L"..."` in the class's own header."""
    (tmp_path / "CNSCBand.h").write_text(
        '#define NSCBANDCLASSNAME L"ReactOS NSC"\n'
        '#define WC_DROPDOWNW L"Auto-Suggest Dropdown" // the window class name\n'
    )
    monkeypatch.setattr(cpp_app, "_REPO", tmp_path)
    c = ClassModel("CNSCBand", "CNSCBand", "class", "CNSCBand.h")
    assert cpp_app._object_macro_literal("NSCBANDCLASSNAME", c) == 'L"ReactOS NSC"'
    assert cpp_app._object_macro_literal("WC_DROPDOWNW", c) == 'L"Auto-Suggest Dropdown"'
    assert cpp_app._object_macro_literal("NULL", c) == "NULL"
    assert cpp_app._object_macro_literal("UNDEFINED_NAME", c) == "UNDEFINED_NAME"


def test_an_island_struct_holding_an_anonymous_union_is_not_zipped_positionally():
    island = (
        "pub struct tagVARIANT {\n    pub n1: tagVARIANT__bindgen_ty_1,\n}\n"
        "pub type VARIANT = tagVARIANT;\n"
        "pub struct tagRECT {\n    pub left: LONG,\n}\n"
    )
    assert cpp_app.island_anon_holders(island) == frozenset({"tagVARIANT", "VARIANT"})


def test_a_guid_member_of_a_static_initializer_is_the_headers_value():
    """shellfind's `g_pidlBrowseDir = { FIELD_OFFSET(..), 0, SPECIAL_BROWSE, CLSID_FindFolder,
    0 }`: a static initializer cannot read the extern GUID static (E0080), so the member is
    the value shlguid_undoc.h's DEFINE_GUID gives it."""
    from rustconv.cpp_model import GlobalVar

    c = ClassModel("SPECIALFINDITEMID", "SPECIALFINDITEMID", "struct", "t.cpp")
    c.fields = [
        Field("cb", "WORD"),
        Field("Type", "BYTE"),
        Field("Id", "BYTE"),
        Field("Cls", "CLSID"),
        Field("Terminator", "WORD"),
    ]
    m = ModuleModel()
    m.classes[c.qualified] = c
    m.globals = [
        GlobalVar(
            "g_pidlBrowseDir",
            "const SPECIALFINDITEMID",
            "t.cpp",
            "{ FIELD_OFFSET(SPECIALFINDITEMID, Terminator), 0, SPECIAL_BROWSE,\n"
            "  CLSID_FindFolder, 0 }",
        )
    ]
    rs = cpp_app.render_classes(m)
    assert (
        "Cls: GUID { Data1: 0xE17D4FC0, Data2: 0x5564, Data3: 0x11D1, "
        "Data4: [0x83, 0xF2, 0x0, 0xA0, 0xC9, 0xD, 0xC8, 0x49] }"
    ) in rs
    assert "Id: (SPECIAL_BROWSE) as _" in rs
    # ...and its FIELD_OFFSET is `offset_of!`, not a call of the macro's name (E0423).
    assert "cb: (core::mem::offset_of!(SPECIALFINDITEMID, Terminator)) as _" in rs
    # Only a GUID-shaped name that a header defines is folded.
    assert cpp_app.guid_literal("CLSID_NoSuchThingAnywhere") is None
    assert cpp_app.guid_literal("SPECIAL_BROWSE") is None


@pytest.mark.skipif(shutil.which("clang") is None, reason="needs clang for a JSON AST")
def test_a_macro_that_spells_two_reference_arguments_is_left_to_its_expansion(tmp_path):
    """shellfind's `IUnknown_QueryService(site, SID_SShellBrowser, IID_PPV_ARG(IShellBrowser,
    &pSB))`: IID_PPV_ARG is the `riid, ppv` PAIR, one source span for two arguments. Wrapped
    as one REFIID argument it came out `&(IID_PPV_ARG)(..)`, and the model dropped an
    argument from every such call."""
    import json
    import subprocess

    from rustconv import c_data_port as cdp
    from rustconv import cpp_model

    hdr = tmp_path / "sdk.h"
    hdr.write_text(
        "struct GUID { unsigned a; };\n"
        "struct IUnknown { int x; };\n"
        "struct IShellBrowser { int y; };\n"
        "extern const GUID IID_IShellBrowser;\n"
        "#define SID_SShellBrowser IID_IShellBrowser\n"
        "#define IID_PPV_ARG(Itype, ppType) IID_##Itype, reinterpret_cast<void**>("
        "(static_cast<Itype**>(ppType)))\n"
        "long IUnknown_QueryService(IUnknown *p, const GUID &svc, const GUID &riid, void **ppv);\n"
    )
    src = tmp_path / "t.cpp"
    src.write_text(
        '#include "sdk.h"\n'
        "class Bar { public: IUnknown *m_pSite;\n"
        "  long Get(IShellBrowser **pp) {\n"
        "    return IUnknown_QueryService(m_pSite, SID_SShellBrowser,\n"
        "                                 IID_PPV_ARG(IShellBrowser, pp)); }\n"
        "};\n"
    )
    ast = json.loads(
        subprocess.run(
            [
                "clang",
                "--target=i686-w64-mingw32",
                "-x",
                "c++",
                "-fsyntax-only",
                "-Xclang",
                "-ast-dump=json",
                str(src),
            ],
            capture_output=True,
            text=True,
            check=True,
            cwd=tmp_path,
        ).stdout
    )
    cdp._attach_files(ast)
    ex = cpp_model._Extractor(tmp_path, tmp_path)
    ex.walk(ast["inner"])
    ex.lower_pending()
    (body,) = [m.lowered for m in ex.model.classes["Bar"].methods if m.name == "Get"]
    assert "&(IID_PPV_ARG)" not in body
    assert "&IID_IShellBrowser, (void**)(pp)" in body


def _heap_exception_model() -> ModuleModel:
    """framedyn's provexce.h/chstring.cpp: `CHeap_Exception(HEAP_ERROR e) : m_Error(e) {}`,
    `CHeap_Exception HeapException(CHeap_Exception::E_ALLOCATION_ERROR);`, and an aggregate
    `CHStringData afxNullData = {0, 0, 0};` -- with the module's entry point in a C TU."""
    ex = ClassModel("CHeap_Exception", "CHeap_Exception", "class", "provexce.h")
    ex.fields = [Field("m_Error", "HEAP_ERROR", access="private")]
    ex.methods = [
        _m("CHeap_Exception", "ctor", params=[("e", "HEAP_ERROR")], body=("provexce.h", 0, 1),
           lowered="{}", inits=[("m_Error", "e")], lowered_inits=[("m_Error", "e")]),
    ]  # fmt: skip
    data = ClassModel("CHStringData", "CHStringData", "struct", "chstring.h")
    data.fields = [
        Field("nRefs", "long"),
        Field("nDataLength", "int"),
        Field("nAllocLength", "int"),
    ]
    m = ModuleModel()
    m.classes = {ex.qualified: ex, data.qualified: data}
    m.globals = [
        GlobalVar("HeapException", "CHeap_Exception", "chstring.cpp",
                  "(CHeap_Exception::E_ALLOCATION_ERROR)"),
        GlobalVar("afxNullData", "CHStringData", "chstring.cpp", "{0, 0, 0}"),
    ]  # fmt: skip
    return m


ISLAND_HEAP_ERROR = (
    "pub type CHeap_Exception_HEAP_ERROR = ::core::ffi::c_int;\n"
    "pub const CHeap_Exception_HEAP_ERROR_E_ALLOCATION_ERROR: CHeap_Exception_HEAP_ERROR = 0;\n"
)


def test_a_constant_evaluable_global_is_data_not_a_constructor_call():
    """C++ constant-initializes `HeapException` (its constructor only stores its argument):
    no dynamic initializer, so none is owed -- framedyn's entry point is C, and asking for
    `__cxx_global_init` there refused the port. The aggregate needs no constructor either."""
    m = _heap_exception_model()
    rs = cpp_app.render_classes(m, island=ISLAND_HEAP_ERROR)
    assert (
        "pub static mut HeapException: CHeap_Exception = CHeap_Exception "
        "{ m_Error: CHeap_Exception_HEAP_ERROR_E_ALLOCATION_ERROR as _ };"
    ) in rs
    assert "__cxx_global_init" not in rs
    assert "__cxx_global_init" not in "".join(cpp_app.synthetic_tus(m, ISLAND_HEAP_ERROR).values())


def test_a_constructor_with_a_body_is_still_run_at_startup():
    m = _heap_exception_model()
    m.classes["CHeap_Exception"].methods[0].lowered = "{ Log(e); }"
    h = cpp_app.Hierarchy(m)
    h.island_enum_consts = cpp_app.island_enum_constants(ISLAND_HEAP_ERROR)
    assert [c[0] for c in cpp_app._global_init_calls(m, h)] == ["HeapException"]


def test_overloaded_operators_get_distinct_names():
    """framedyn's seven CHString::operator= all became `op_assign`: seven C functions of one
    name in the synthetic TU (the stitch lost one) and seven methods of one name."""
    c = ClassModel("CHString", "CHString", "class", "chstring.h")
    c.methods = [
        _m("operator=", "operator", params=[("ch", "char")], ret="const CHString &"),
        _m("operator=", "operator", params=[("lpsz", "LPCSTR")], ret="const CHString &"),
        _m("operator+=", "operator", params=[("ch", "char")], ret="const CHString &"),
        _m("operator[]", "operator", params=[("i", "int")], ret="WCHAR"),
    ]
    _assign_names(c)
    assert [m.rust_name for m in c.methods] == [
        "op_assign__0",
        "op_assign__1",
        "op_add_assign",
        "op_index",
    ]
