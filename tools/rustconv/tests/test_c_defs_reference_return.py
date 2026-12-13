"""c_functions reads a cppapp synthetic unit's reference-returning definitions."""

from rustconv.c_defs import c_functions


def test_a_definition_returning_a_reference_is_a_definition():
    """framedyn's `const CHString & CHString__op_assign__0(CHString *this_, char ch) {`: the
    inventory missed all eleven, so `port translate --skip-fn` silently skipped none and they
    were bought."""
    text = (
        "const CHString & CHString__op_assign__0(CHString *this_, char ch)\n"
        "{\n    return *this_;\n}\n"
        "CHString& CHString__op_add_assign__1(CHString *this_, WCHAR ch) { return *this_; }\n"
        "BOOL Plain(void) { return a & b(c); }\n"
    )
    assert c_functions(text) == {"CHString__op_assign__0", "CHString__op_add_assign__1", "Plain"}
