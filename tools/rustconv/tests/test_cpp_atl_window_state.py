"""ATL window-implementation state (CWindowImplRoot's m_pCurrentMsg / m_dwState,
CWindowImplBaseT's m_pfnSuperWindowProc) and the ATL types bindgen lays out uselessly
(CContainedWindow, _ATL_MSG). browseui's CShellBrowser has its own WindowProc that reads and
writes that state through `pThis->`; the lowering sent it to a flat interface base."""

from pathlib import Path

from rustconv import cpp_app, cpp_lower, cpp_model
from rustconv.cpp_model import Base, ClassModel, Method, ModuleModel, MsgMapEntry


def _browser_model() -> ModuleModel:
    m = ModuleModel()
    iface = ClassModel(
        "IShellBrowserService", "IShellBrowserService", "class", "m.h",
        bases=[Base("IUnknown", "public")],
    )
    iface.methods = [Method("GetPropertyBag", "method", [], "HRESULT", virtual=True, pure=True)]
    m.classes["IShellBrowserService"] = iface
    m.classes["CShellBrowser"] = ClassModel(
        "CShellBrowser", "CShellBrowser", "class", "shellbrowser.cpp",
        bases=[
            Base("CWindowImpl<CShellBrowser, CWindow, CFrameWinTraits>", "public"),
            Base("CComObjectRootEx<CComMultiThreadModelNoCS>", "public"),
            Base("IShellBrowserService", "public"),
        ],
    )
    return m


def test_window_state_members_route_to_the_state_field_not_a_flat_interface():
    ex = cpp_model._Extractor(Path("."), Path("."))
    ex.model = _browser_model()
    # Before: `__base2.` (the flat IShellBrowserService "holds" any outside ancestor).
    for owner in ("CWindowImplRoot", "CWindowImplBaseT"):
        assert ex.base_path("CShellBrowser", owner) == "__atl_win."
        assert ex.base_path("CShellBrowser", owner, deep=True) == "__atl_win."
    # The interface itself, and IUnknown through it, are unchanged.
    assert ex.base_path("CShellBrowser", "IShellBrowserService") == "__base2."
    # A class deriving from the window class reaches the state through its base.
    ex.model.classes["CDerived"] = ClassModel(
        "CDerived", "CDerived", "class", "d.cpp", bases=[Base("CShellBrowser", "public")]
    )
    assert ex.base_path("CDerived", "CWindowImplRoot") == "__base0.__atl_win."
    # No ATL window anywhere: unroutable, never a guess.
    ex.model.classes["CPlain"] = ClassModel(
        "CPlain", "CPlain", "class", "p.cpp", bases=[Base("IShellBrowserService", "public")]
    )
    assert ex.base_path("CPlain", "CWindowImplRoot") == ""


def test_a_template_cast_target_is_named_by_its_template_not_its_last_argument():
    """`pThis->m_pCurrentMsg`: clang casts pThis to `ATL::CWindowImplRoot<ATL::CWindow>`,
    which _strip_type named "CWindow>"."""
    ex = cpp_model._Extractor(Path("."), Path("."))
    ex.model = _browser_model()
    low = cpp_lower.Lowerer({}, ex.model.classes, ex.base_path)
    puts: list[tuple] = []
    member = {"name": "m_pCurrentMsg", "range": {"end": {"offset": 7}}}
    base = {
        "kind": "ImplicitCastExpr",
        "castKind": "UncheckedDerivedToBase",
        "type": {"qualType": "ATL::CWindowImplRoot<ATL::CWindow>"},
        "inner": [{"kind": "DeclRefExpr", "type": {"qualType": "CShellBrowser *"}}],
    }
    assert low._plain_base_field(member, base, lambda *a: puts.append(a))
    assert puts == [({"offset": 7}, 0, "__atl_win.", "m_pCurrentMsg")]


def test_the_window_glue_methods_stay_on_the_object():
    assert {"ProcessWindowMessage", "OnFinalMessage"} <= cpp_lower.ATL_IMPL_METHODS


def _window_model() -> ModuleModel:
    """CShellBrowser without its COM interfaces (rendering those needs their island vtbls)."""
    m = ModuleModel()
    m.classes["CShellBrowser"] = ClassModel(
        "CShellBrowser", "CShellBrowser", "class", "shellbrowser.cpp",
        bases=[Base("CWindowImpl<CShellBrowser, CWindow, CFrameWinTraits>", "public")],
    )
    return m


def _rendered_browser() -> str:
    m = _window_model()
    cls = m.classes["CShellBrowser"]
    cls.msg_map = [MsgMapEntry("MESSAGE_HANDLER", ["WM_SIZE", "OnSize"])]
    on_size = Method("OnSize", "method", [], "LRESULT")
    on_size.rust_name = "OnSize"
    get_proc = Method("GetWindowProc", "method", [], "WNDPROC")
    get_proc.rust_name = "GetWindowProc"
    proc_ = Method("WindowProc", "method", [], "LRESULT", static=True)
    proc_.rust_name = "WindowProc"
    proc_.lowered = (
        "previousMessage = pThis->__atl_win.m_pCurrentMsg;\n"
        "handled = pThis->ProcessWindowMessage(hWnd, uMsg, wParam, lParam, lResult, 0);\n"
        "pThis->OnFinalMessage(hWnd);"
    )
    cls.methods = [on_size, get_proc, proc_]
    m.classes["ATL::CWindow"] = ClassModel("CWindow", "ATL::CWindow", "class", "atlwin.h", external=True)
    island = (
        "pub struct ATL__ATL_MSG {\n    pub bHandled: BOOL,\n}\n"
        "pub type ATL_CContainedWindow = ATL_CContainedWindowT<ATL_CWindow>;\n"
    )
    m.classes["CShellBrowser"].fields = [cpp_model.Field("fA", "CContainedWindow")]
    return cpp_app.render_classes(m, frozenset(), island)


def test_a_window_with_its_own_procedure_carries_the_state_and_hands_atl_rust_its_proc():
    rs = _rendered_browser()
    assert "    pub __atl_win: CWindowImplState," in rs
    assert "pub struct CWindowImplState {" in rs
    assert "pub const WINSTATE_DESTROYED: DWORD = 0x00000001;" in rs
    assert "unsafe fn get_window_proc(&mut self) -> Option<atl_rust::win::WndProc> {" in rs
    assert "atl_rust::win::super_window_proc(self.__base0.m_hWnd as _)" in rs
    # Called by name from the class's own procedure: BEGIN_MSG_MAP's dispatcher and ATL's
    # default OnFinalMessage, which the class does not override.
    assert "pub unsafe fn ProcessWindowMessage(&mut self, hwnd: HWND" in rs
    assert "pub unsafe fn OnFinalMessage(&mut self, _hwnd: HWND) {}" in rs


def test_contained_window_and_atl_msg_are_rendered_not_aliased():
    rs = _rendered_browser()
    assert "pub type CContainedWindow = ATL_CContainedWindow;" not in rs
    assert "pub struct CContainedWindow(pub atl_rust::win::CContainedWindow);" in rs
    assert "type Target = CWindow;" in rs
    assert "pub type _ATL_MSG = ATL__ATL_MSG;" not in rs
    assert "pub unsafe fn _ATL_MSG__make_0(" in rs
    assert "m.bHandled = 1;" in rs


def test_a_window_without_its_own_procedure_keeps_no_state():
    m = _window_model()
    m.classes["CShellBrowser"].msg_map = []
    m.classes["ATL::CWindow"] = ClassModel("CWindow", "ATL::CWindow", "class", "atlwin.h", external=True)
    rs = cpp_app.render_classes(m)
    assert "__atl_win" not in rs and "CWindowImplState" not in rs
    assert "get_window_proc" not in rs


def test_a_const_table_with_a_pointer_typedef_field_is_static_mut():
    """browseui's `static const PREFIX_INFO s_prefixes[] = { { L"https://", 8 }, .. }`: its
    `LPCWSTR psz` spells no `*`, and a plain `static` of it is not Sync (E0277)."""
    from rustconv.cpp_model import Field, GlobalVar

    assert cpp_app.island_pointer_types(
        "pub type LPCWSTR = *const WCHAR;\npub type PCWSTR = LPCWSTR;\npub type UINT = u32;\n"
    ) == {"LPCWSTR", "PCWSTR"}
    c = ClassModel("PREFIX_INFO", "PREFIX_INFO", "struct", "a.cpp")
    c.fields = [Field("psz", "LPCWSTR"), Field("cch", "DWORD")]
    m = ModuleModel()
    m.classes[c.qualified] = c
    g = GlobalVar("s_prefixes", "const PREFIX_INFO []", "a.cpp", '{ { L"www.", 4 } }')
    h = cpp_app.Hierarchy(m)
    assert "pub static s_prefixes" in (cpp_app.aggregate_static(g, h, m) or "")
    h.island_ptr_types = frozenset({"LPCWSTR"})
    assert "pub static mut s_prefixes" in (cpp_app.aggregate_static(g, h, m) or "")


def test_shellutils_helpers_reach_the_prelude_with_their_overload_names():
    """browseui calls SHELL_GetAttributesOf both ways, SHELL_GetAbsolutePidl, SHILCombine and
    ReleaseCComPtrExpectZero: shellutils.h inlines atl_rust::shellutils ports."""
    from rustconv import profile_derive

    out = profile_derive._shellutils_uses(
        ["SHELL_GetAttributesOf(pidl, q); ReleaseCComPtrExpectZero(p); SHILCombine(a, b, &c);"]
    )
    assert out.startswith(
        "pub use atl_rust::shellutils::{ReleaseCComPtrExpectZero, ReleaseCComPtrExpectZeroForce, "
        "SHELL_GetAttributesOf, SHELL_GetAttributesOfAbsolute, SHILCombine};"
    )


def test_a_parameter_named_like_a_substrate_constant_is_renamed_in_rendered_classes():
    """IRegTreeOptions::ShowHelp(HTREEITEM hTI, DWORD Unknown) vs ntdll-sys's
    `pub const Unknown: _MEDIA_TYPE`: as a parameter it is a refutable pattern (E0005)."""
    from rustconv.cpp_model import Param

    m = ModuleModel()
    c = ClassModel("CX", "CX", "class", "x.cpp", polymorphic=True)
    meth = Method("Show", "method", [Param("Unknown", "DWORD"), Param("hTI", "HTREEITEM")], "HRESULT", virtual=True)
    meth.rust_name = "Show"
    c.methods = [meth]
    m.classes["CX"] = c
    assert cpp_app._params(meth, m)[0][0] == "Unknown"
    rs = cpp_app.render_classes(m, substrate="pub const Unknown: _MEDIA_TYPE = _MEDIA_TYPE_Unknown;\n")
    assert "Unknown: " not in rs.replace("Unknown_: ", "")
    assert cpp_app._PARAM_HAZARDS == frozenset()


def test_an_interface_slot_parameter_named_like_a_substrate_constant_is_renamed():
    """The same collision through an interface's own method wrappers (IRegTreeOptions)."""
    from rustconv.cpp_model import Param

    m = ModuleModel()
    i = ClassModel("IRegTreeOptions", "IRegTreeOptions", "struct", "x.h", polymorphic=True)
    meth = Method("ShowHelp", "method", [Param("hTI", "HTREEITEM"), Param("Unknown", "DWORD")], "HRESULT", virtual=True, pure=True)
    meth.rust_name = "ShowHelp"
    i.methods = [meth]
    m.classes["IRegTreeOptions"] = i
    rs = cpp_app.render_classes(m, substrate="pub const Unknown: _MEDIA_TYPE = _MEDIA_TYPE_Unknown;\n")
    assert "Unknown_: " in rs
    assert "Unknown: " not in rs.replace("Unknown_: ", "")
