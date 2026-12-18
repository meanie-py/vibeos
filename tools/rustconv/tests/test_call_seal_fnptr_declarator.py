from rustconv.call_seal import seal_calls


def test_function_pointer_declarator_return_type_is_not_a_call():
    # mscoree get_support_msi: `UINT (WINAPI *p)(...)` is a TYPE; sealing `UINT` put the token
    # in the Rust fn-pointer type (twice, with the transmute) and failed "not exactly once".
    source = (
        "static BOOL f(void) {\n"
        "    UINT (WINAPI *pOpen)(LPCWSTR,ULONG*);\n"
        "    UINT (*pClose)(ULONG);\n"
        "    void (CALLBACK *cbs[2])(void);\n"
        "    return UINT(x) + Open(1);\n"
        "}\n"
    )
    sealed = seal_calls(source, {"UINT", "Open"})
    assert [c.original for c in sealed.calls] == ["UINT", "Open"]
    assert "UINT (WINAPI *pOpen)" in sealed.text
    assert "UINT (*pClose)" in sealed.text
