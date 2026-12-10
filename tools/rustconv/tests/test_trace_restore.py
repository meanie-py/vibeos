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
    )


def test_plain_declarations_before_the_trace_are_skipped():
    body = (
        "int F(int x)\n{\n    int i, j = 0;\n    char *p;\n"
        '    TRACE("(%d)\\n", x);\n    return x;\n}'
    )
    assert entry_trace(body, PARAMS) == ("TRACE", ['"(%d)\\n"', "x"])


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
