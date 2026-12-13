"""cpp_app over ATL connection points (atlcom.h, laid out by atl_rust::connpt): CFindFolder's
IConnectionPointImpl, CShellBrowser's MyIConnectionPointImpl, BEGIN_CONNECTION_POINT_MAP."""

import pytest
from test_cpp_app_dll import _ISLAND as _UNK_ISLAND

from rustconv import cpp_app
from rustconv.cpp_model import (
    Base,
    ClassModel,
    Method,
    ModuleModel,
    MsgMapEntry,
    Param,
    _assign_names,
    parse_conn_map,
)


def _slot(name, params, ret="HRESULT", this="IConnectionPoint"):
    ps = "".join(f" {a}: {t}," for a, t in params)
    return (
        f'    pub {name}: ::core::option::Option<unsafe extern "system" fn('
        f"This: *mut {this},{ps}) -> {ret}>,\n"
    )


_ISLAND = (
    _UNK_ISLAND
    + "#[repr(C)]\npub struct IConnectionPointVtbl {\n"
    + _slot("QueryInterface", [("riid", "REFIID"), ("ppvObject", "*mut *mut ::core::ffi::c_void")])
    + _slot("AddRef", [], "ULONG")
    + _slot("Release", [], "ULONG")
    + _slot("GetConnectionInterface", [("pIID", "*mut IID")])
    + _slot("GetConnectionPointContainer", [("ppCPC", "*mut *mut IConnectionPointContainer")])
    + _slot("Advise", [("pUnkSink", "*mut IUnknown"), ("pdwCookie", "*mut DWORD")])
    + _slot("Unadvise", [("dwCookie", "DWORD")])
    + _slot("EnumConnections", [("ppEnum", "*mut *mut IEnumConnections")])
    + "}\n#[repr(C)]\npub struct IConnectionPointContainerVtbl {\n"
    + "".join(
        _slot(n, p, r, "IConnectionPointContainer")
        for n, p, r in (
            ("QueryInterface", [("riid", "REFIID"), ("ppvObject", "*mut *mut c_void")], "HRESULT"),
            ("AddRef", [], "ULONG"),
            ("Release", [], "ULONG"),
            ("EnumConnectionPoints", [("ppEnum", "*mut *mut IEnumConnectionPoints")], "HRESULT"),
            (
                "FindConnectionPoint",
                [("riid", "REFIID"), ("ppCP", "*mut *mut IConnectionPoint")],
                "HRESULT",
            ),
        )
    )
    + "}\n"
)


def _com_class(name, bases, conn_map):
    c = ClassModel(name, name, "class", "x.cpp", polymorphic=True)
    c.bases = [
        Base("CComObjectRootEx<CComMultiThreadModelNoCS>", "public"),
        Base("IFoo", "public"),
        *bases,
    ]
    c.methods = [
        Method("Bar", "method", [], "HRESULT", virtual=True, body=("x.cpp", 0, 1), lowered="{}"),
    ]
    for n, params, ret in (
        ("QueryInterface", [Param("riid", "REFIID"), Param("ppvObject", "void **")], "HRESULT"),
        ("AddRef", [], "ULONG"),
        ("Release", [], "ULONG"),
    ):
        c.methods.append(Method(n, "method", params, ret))
    c.com_map = [
        MsgMapEntry("COM_INTERFACE_ENTRY_IID", ["IID_IFoo", "IFoo"]),
        MsgMapEntry(
            "COM_INTERFACE_ENTRY_IID",
            ["IID_IConnectionPointContainer", "IConnectionPointContainer"],
        ),
    ]
    c.conn_map = conn_map
    _assign_names(c)
    return c


def test_the_connection_point_map_is_parsed_in_order():
    text = (
        "BEGIN_CONNECTION_POINT_MAP(CShellBrowser)\n"
        "    CONNECTION_POINT_ENTRY(DIID_DWebBrowserEvents2) // the new one\n"
        "    CONNECTION_POINT_ENTRY(DIID_DWebBrowserEvents)\n"
        "END_CONNECTION_POINT_MAP()"
    )
    assert parse_conn_map(text) == ["DIID_DWebBrowserEvents2", "DIID_DWebBrowserEvents"]
    assert parse_conn_map("class X {};") is None


def test_cfindfolder_lays_out_its_container_and_point_with_per_instance_tables():
    """CFindFolder: IConnectionPointContainerImpl<T> is its interface vptr, the point is
    atl_rust's (vptr + m_vec), and every slot thunks into atl_rust::connpt."""
    c = _com_class(
        "CFindFolder",
        [
            Base("IConnectionPointContainerImpl<CFindFolder>", "public"),
            Base("IConnectionPointImpl<CFindFolder, &DIID_DSearchCommandEvents>", "public"),
        ],
        ["DIID_DSearchCommandEvents"],
    )
    m = ModuleModel()
    m.classes[c.qualified] = c
    rs = cpp_app.render_classes(m, frozenset(), _ISLAND)
    assert "    pub __base2: IConnectionPointContainer,\n" in rs
    assert "    pub __base3: atl_rust::connpt::IConnectionPointImpl,\n" in rs
    assert "#[derive(Clone, Copy)]\n#[repr(C)]\npub struct CFindFolder" not in rs, "owns sinks"
    assert (
        "pub const CFindFolder__CONNMAP: [atl_rust::connpt::ConnMapEntry; 1] = "
        "[core::mem::offset_of!(CFindFolder, __base3) as isize - "
        "core::mem::offset_of!(CFindFolder, __base2) as isize];" in rs
    )
    assert (
        "atl_rust::connpt::cp_advise(This as *mut atl_rust::connpt::IConnectionPointImpl, "
        "core::ptr::addr_of!(DIID_DSearchCommandEvents) as *const c_void, pUnkSink as *mut "
        "c_void, pdwCookie as *mut u32) as _" in rs
    )
    assert "cp_get_connection_interface(core::ptr::addr_of!(DIID_DSearchCommandEvents)" in rs
    # AddRef/Release/GetConnectionPointContainer are the OBJECT's, through the adjustor.
    assert (
        'unsafe extern "system" fn CFindFolder__cp3_AddRef(This: *mut IConnectionPoint) -> ULONG '
        "{ (*((This as *mut u8).sub(core::mem::offset_of!(CFindFolder, __base3)) as *mut "
        "CFindFolder)).AddRef() }" in rs
    )
    assert "IID_ICONNECTIONPOINTCONTAINER.as_ptr() as _, ppCPC as _)" in rs
    assert "cpc_find_connection_point(This as *mut c_void, &CFindFolder__CONNMAP, riid" in rs
    assert "(*this).__base3.__vtbl = &CFindFolder__cp3_VTBL as *const IConnectionPointVtbl" in rs
    assert "(*this).__base2.lpVtbl = &CFindFolder__cpc_VTBL as *const " in rs
    # COM_INTERFACE_ENTRY_IID(IID_IConnectionPointContainer, IConnectionPointContainer)
    assert "offset: core::mem::offset_of!(CFindFolder, __base2) }" in rs


def _shellbrowser_model():
    mine = []
    for iid in ("DIID_DWebBrowserEvents2", "DIID_DWebBrowserEvents"):
        q = f"MyIConnectionPointImpl_CShellBrowser_{iid}"
        t = ClassModel(q, q, "class", "dll/win32/browseui/newatlinterfaces.h", polymorphic=True)
        t.bases = [
            Base(f"IConnectionPointImpl<CShellBrowser, &{iid}, CComDynamicUnkArray>", "public")
        ]
        t.template = "MyIConnectionPointImpl"
        t.template_args = [
            ("T", "CShellBrowser"),
            ("piid", f"&{iid}"),
            ("CDV", "CComDynamicUnkArray"),
        ]
        t.methods = [
            Method(
                "Advise",
                "method",
                [Param("pUnkSink", "IUnknown *"), Param("pdwCookie", "DWORD *")],
                "HRESULT",
                virtual=True,
                body=("n.h", 0, 1),
                lowered="{}",
            )
        ]
        _assign_names(t)
        mine.append(t)
    c = _com_class(
        "CShellBrowser",
        [
            Base("IConnectionPointContainerImpl<CShellBrowser>", "public"),
            *(Base(t.qualified, "public") for t in mine),
        ],
        ["DIID_DWebBrowserEvents2", "DIID_DWebBrowserEvents"],
    )
    m = ModuleModel()
    for x in (*mine, c):
        m.classes[x.qualified] = x
    return m


def test_my_connection_point_impl_folds_into_atl_rusts_dispatch_advise():
    """browseui's MyIConnectionPointImpl overrides only Advise (the sink is asked for
    IDispatch): atl_rust ports that once, so its instances are not rendered or bought."""
    m = _shellbrowser_model()
    assert cpp_app.fold_connpt_templates(m) == [
        "MyIConnectionPointImpl_CShellBrowser_DIID_DWebBrowserEvents",
        "MyIConnectionPointImpl_CShellBrowser_DIID_DWebBrowserEvents2",
    ]
    assert list(m.classes) == ["CShellBrowser"]
    rs = cpp_app.render_classes(m, frozenset(), _ISLAND)
    assert "    pub __base3: atl_rust::connpt::IConnectionPointImpl,\n" in rs
    assert "    pub __base4: atl_rust::connpt::IConnectionPointImpl,\n" in rs
    assert "atl_rust::connpt::cp_advise_dispatch(This as *mut " in rs
    assert "atl_rust::connpt::cp_advise(" not in rs
    assert "cp_get_connection_interface(core::ptr::addr_of!(DIID_DWebBrowserEvents)" in rs
    # map order is the map's, not the bases'
    assert (
        "[core::mem::offset_of!(CShellBrowser, __base3) as isize - core::mem::offset_of!("
        "CShellBrowser, __base2) as isize, core::mem::offset_of!(CShellBrowser, __base4)" in rs
    )
    assert "Advise__body" not in rs


def test_a_connection_point_template_atl_rust_does_not_port_is_refused():
    m = _shellbrowser_model()
    t = m.classes["MyIConnectionPointImpl_CShellBrowser_DIID_DWebBrowserEvents"]
    t.methods.append(
        Method(
            "Unadvise",
            "method",
            [Param("dw", "DWORD")],
            "HRESULT",
            virtual=True,
            body=("n.h", 0, 1),
            lowered="{}",
        )
    )
    with pytest.raises(cpp_app.CppAppError, match="declares Unadvise"):
        cpp_app.fold_connpt_templates(m)
    m = _shellbrowser_model()
    m.classes["MyIConnectionPointImpl_CShellBrowser_DIID_DWebBrowserEvents"].template = "Other"
    with pytest.raises(cpp_app.CppAppError, match="does not port"):
        cpp_app.fold_connpt_templates(m)


def test_a_map_entry_without_its_point_and_a_locking_root_are_refused():
    c = _com_class(
        "CX",
        [
            Base("IConnectionPointContainerImpl<CX>", "public"),
            Base("IConnectionPointImpl<CX, &DIID_A>", "public"),
        ],
        ["DIID_B"],
    )
    m = ModuleModel()
    m.classes[c.qualified] = c
    with pytest.raises(cpp_app.CppAppError, match=r"CONNECTION_POINT_ENTRY\(DIID_B\)"):
        cpp_app.render_classes(m, frozenset(), _ISLAND)
    c.conn_map = ["DIID_A"]
    c.bases[0] = Base("CComObjectRootEx<CComMultiThreadModel>", "public")
    c.bases[3] = Base("MyIConnectionPointImpl<CX, &DIID_A, CComDynamicUnkArray>", "public")
    with pytest.raises(cpp_app.CppAppError, match="Lock is a no-op"):
        cpp_app.render_classes(m, frozenset(), _ISLAND)


def test_a_qualified_base_member_through_implicit_this_keeps_only_the_path():
    from rustconv import cpp_lower

    text = (
        "CComDynamicUnkArray &subscribers =\n"
        "        IConnectionPointImpl<CFindFolder, &DIID_DSearchCommandEvents>"
        "::this_->__base5.m_vec;"
    )
    assert cpp_lower.drop_base_qualifiers(text) == (
        "CComDynamicUnkArray &subscribers =\n        this_->__base5.m_vec;"
    )
    assert cpp_lower.drop_base_qualifiers("ATL::CWindow::this_->m_hWnd") == "this_->m_hWnd"
    assert cpp_lower.drop_base_qualifiers("CFoo::Bar(this_->x)") == "CFoo::Bar(this_->x)"


def test_a_char_literal_constant_static_is_folded_not_refused():
    """browseui's ITBARSTATE::SIG, a FOURCC spelled with char literals and shifts."""
    v = "('R' << 0) | ('O' << 8) | ('S' << 16) | (('i' ^ 't' ^ 'b') << 24)"
    assert cpp_app._fold_int_constant(v) == 0x7F534F52
    assert cpp_app._fold_int_constant("0x10u | 1") == 17
    assert cpp_app._fold_int_constant("FOO | 1") is None
    assert cpp_app._fold_int_constant("sizeof(X)") is None


def test_an_i_named_template_implementing_its_interface_is_a_class_not_an_interface():
    """browseui's IProfferServiceImpl<T> : IProfferService defines the slots (no `virtual`
    spelled); taken for an interface, its implementations vanished."""
    island = _UNK_ISLAND.replace("IFooVtbl", "IProfferServiceVtbl").replace(
        "This: *mut IFoo", "This: *mut IProfferService"
    )
    c = ClassModel(
        "IProfferServiceImpl_X", "IProfferServiceImpl_X", "class", "n.h", polymorphic=True
    )
    c.bases = [Base("IProfferService", "public")]
    c.methods = [Method("Bar", "method", [], "HRESULT", body=("n.h", 0, 1), lowered="{}")]
    _assign_names(c)
    m = ModuleModel()
    m.classes[c.qualified] = c
    h = cpp_app.Hierarchy(m, cpp_app.parse_com_vtbls(island))
    assert "IProfferServiceImpl_X" in h.by_short and not h.module_ifaces
