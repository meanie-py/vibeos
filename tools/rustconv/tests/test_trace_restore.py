from rustconv.trace_restore import entry_trace, restore

PARAMS = {"lpProvider", "hwndOwner", "x"}


def test_a_leading_trace_of_params_is_found():
    body = (
        "DWORD WINAPI F( LPCSTR lpProvider, HWND hwndOwner )\n{\n"
        '    FIXME( "(%s, %p): stub\\n", debugstr_a(lpProvider), hwndOwner );\n'
        "    return 0;\n}"
    )
    assert entry_trace(body, PARAMS) == (
        "FIXME",
        ['"(%s, %p): stub\\n"', "debugstr_a(lpProvider)", "hwndOwner"],
        [],
    )


def test_plain_declarations_before_the_trace_are_skipped():
    body = (
        "int F(int x)\n{\n    int i, j = 0;\n    char *p;\n"
        '    TRACE("(%d)\\n", x);\n    return x;\n}'
    )
    assert entry_trace(body, PARAMS) == ("TRACE", ['"(%d)\\n"', "x"], [])


def test_a_declaration_that_calls_first_refuses():
    body = (
        "int F(int x)\n{\n    HANDLE h = GetProcessHeap();\n"
        '    TRACE("(%d)\\n", x);\n    return x;\n}'
    )
    assert "calls something" in entry_trace(body, PARAMS)


def test_a_non_parameter_argument_refuses():
    body = 'int F(int x)\n{\n    TRACE("(%d)\\n", x->y);\n    return 0;\n}'
    assert "not a parameter" in entry_trace(body, PARAMS)


def test_a_mid_body_trace_is_not_an_entry_trace():
    body = 'int F(int x)\n{\n    if (!x) return 0;\n    TRACE("(%d)\\n", x);\n    return x;\n}'
    assert entry_trace(body, PARAMS) == "first statement is not a trace"


def test_restore_inserts_and_replaces_a_comment_ghost(tmp_path):
    c = tmp_path / "a.c"
    c.write_text(
        'int WINAPI Stub(int x)\n{\n    FIXME("(%d): stub\\n", x);\n    return 0;\n}\n'
        'int WINAPI Kept(int x)\n{\n    TRACE("(%d)\\n", x);\n    return x;\n}\n'
    )
    rs = tmp_path / "a.rs"
    rs.write_text(
        'pub unsafe extern "system" fn Stub(x: i32) -> i32 {\n'
        '    // FIXME("(%d): stub\\n", x);\n    0\n}\n'
        'pub unsafe extern "system" fn Kept(x: i32) -> i32 {\n'
        '    TRACE!("(%d)\\n", x);\n    x\n}\n'
    )
    new, n, refused = restore(c, rs, "macro_rules! FIXME { () => {} }")
    assert n == 1 and not refused
    assert 'fn Stub(x: i32) -> i32 {\n    FIXME!("(%d): stub\\n", x);\n    0\n}' in new
    assert new.count("TRACE!") == 1


def test_an_impl_from_accessor_before_the_trace_is_pure(tmp_path):
    # Wine's COM methods open `T *This = impl_from_X(iface); TRACE("(%p)", This);` --
    # the accessor is CONTAINING_RECORD, so the trace goes right after the Rust binding.
    c = tmp_path / "a.c"
    c.write_text(
        "static ULONG WINAPI Obj_AddRef(IFoo *iface)\n{\n"
        "    Obj *This = impl_from_IFoo(iface);\n    LONG ref = InterlockedIncrement(&This->ref);\n"
        '    TRACE("(%p) ref=%d\\n", This, ref);\n    return ref;\n}\n'
        "static HRESULT WINAPI Obj_Stub(IFoo *iface, int x)\n{\n"
        "    Obj *This = impl_from_IFoo(iface);\n"
        '    FIXME("(%p)->(%d)\\n", This, x);\n    return E_NOTIMPL;\n}\n'
        "static HRESULT WINAPI Obj_Late(IFoo *iface)\n{\n"
        "    Obj *This = impl_from_IFoo(iface);\n"
        '    TRACE("(%p)\\n", This);\n    return S_OK;\n}\n'
    )
    rs = tmp_path / "a.rs"
    rs.write_text(
        'unsafe extern "system" fn Obj_AddRef(iface: *mut IFoo) -> ULONG {\n'
        "    let This: *mut Obj = impl_from_IFoo(iface);\n    0\n}\n"
        'unsafe extern "system" fn Obj_Stub(iface: *mut IFoo, x: i32) -> HRESULT {\n'
        "    let This: *mut Obj = impl_from_IFoo(iface);\n    E_NOTIMPL\n}\n"
        'unsafe extern "system" fn Obj_Late(iface: *mut IFoo) -> HRESULT {\n'
        "    foo();\n    let This: *mut Obj = impl_from_IFoo(iface);\n    S_OK\n}\n"
    )
    new, n, refused = restore(c, rs, "macro_rules! FIXME { () => {} }")
    # AddRef's trace follows a real call (InterlockedIncrement): not an entry trace.
    assert n == 1
    assert (
        "let This: *mut Obj = impl_from_IFoo(iface);\n"
        '    FIXME!("(%p)->(%d)\\n", This, x);\n    E_NOTIMPL' in new
    )
    assert [r.fn for r in refused if "impl_from_ binding" in r.why] == ["Obj_Late"]


def test_a_narrow_parameter_is_promoted_as_c_promoted_it(tmp_path):
    """A VARIANT_BOOL/WORD reaches C's variadic trace as int; Rust refuses an i16 (E0617)."""
    c = tmp_path / "x.c"
    c.write_text(
        "static HRESULT WINAPI put_Visible(IWebBrowser2 *iface, VARIANT_BOOL Value, WORD w)\n"
        "{\n"
        '    TRACE("(%p)->(%x %x)\\n", iface, Value, w);\n'
        "    return S_OK;\n"
        "}\n"
    )
    rs = tmp_path / "x.rs"
    rs.write_text(
        'unsafe extern "system" fn put_Visible(iface: *mut IWebBrowser2, Value: VARIANT_BOOL, w: WORD) -> HRESULT {\n'
        "    S_OK\n"
        "}\n"
    )
    text, n, _ = restore(c, rs, "macro_rules! TRACE")
    assert n == 1
    assert 'TRACE!("(%p)->(%x %x)\\n", iface, Value as i32, w as i32);' in text
