from rustconv.cmp_polarity import COMPARATOR, c_polarity, repair
from rustconv.pointer_depth import c_declarations

C = """static enum xpath_axis xpath_is_axis_name(const WCHAR *name)
{
    if (!wcscmp(name, L"ancestor"))
        return AXIS_ANCESTOR;
    if ((wcsicmp(name, L"child")) == 0)
        return AXIS_CHILD;
    if (wcscmp(name, L"self"))
        return AXIS_NONE;
    return !(memcmp(name, L"x", 2));
}
"""


def _decls():
    return {
        "xpath_is_axis_name": c_declarations("xpath_is_axis_name", [], C.split("{", 1)[1], set())
    }


def test_c_side_reads_every_spelling_of_equal():
    pol = c_polarity(C)
    assert pol == {
        "wcscmp": ((True, "if:return"), (False, "if:return")),
        "wcsicmp": ((True, "if:return"),),
        "memcmp": ((True, "return"),),
    }


def test_a_dropped_not_is_flipped_and_a_right_test_is_left_alone():
    rust = (
        'unsafe extern "C" fn xpath_is_axis_name(name: *const WCHAR) -> xpath_axis {\n'
        "    if wcscmp(name, A.as_ptr()) != 0 {\n        return AXIS_ANCESTOR;\n    }\n"
        "    if ((wcsicmp(name, B.as_ptr())) == 0) {\n        return AXIS_CHILD;\n    }\n"
        "    if wcscmp(name, C.as_ptr()) != 0 {\n        return AXIS_NONE;\n    }\n"
        "    return !(memcmp(name, D, 2) != 0) as i32;\n}\n"
    )
    new, fixed, refused = repair(rust, _decls())
    assert fixed == ["xpath_is_axis_name:wcscmp#0"] and refused == []
    assert "wcscmp(name, A.as_ptr()) == 0 {" in new
    assert "wcscmp(name, C.as_ptr()) != 0 {" in new
    assert "!(memcmp(name, D, 2) != 0)" in new


def test_a_shape_it_cannot_flip_is_reported():
    rust = (
        'unsafe extern "C" fn xpath_is_axis_name(name: *const WCHAR) -> xpath_axis {\n'
        "    if wcscmp(name, A.as_ptr()) > 0 { return 1; }\n"
        "    if ((wcsicmp(name, B.as_ptr())) == 0) { return 2; }\n"
        "    if wcscmp(name, C.as_ptr()) != 0 { return 3; }\n"
        "    return !(memcmp(name, D, 2) != 0) as i32;\n}\n"
    )
    _, fixed, refused = repair(rust, _decls())
    assert fixed == [] and refused == [
        "xpath_is_axis_name:wcscmp#0 (Rust has no `== 0`/`!= 0` to flip)"
    ]


def test_only_zero_tested_comparators_are_in_the_family():
    for n in ("wcscmp", "_wcsicmp", "strncmp", "memcmp", "lstrcmpiW", "xmlStrcmp", "strcasecmp"):
        assert COMPARATOR.match(n), n
    for n in ("CompareStringW", "xmlStrEqual", "saxreader_cmp", "cmp", "wcschr"):
        assert not COMPARATOR.match(n), n


def test_a_wrapped_test_is_flipped_with_the_operator_the_wrapper_needs():
    # xmlregexp's xmlFAEqualAtoms: C `ret = !wcscmp(a, b);` bought as `!(wcscmp(a, b) == 0)`.
    c = "int f(void)\n{\n    ret = !wcscmp(a, b);\n}\n"
    decls = {"f": c_declarations("f", [], c.split("{", 1)[1], set())}
    rust = "unsafe fn f() {\n    ret = !(wcscmp(a, b) == 0);\n}\n"
    new, fixed, refused = repair(rust, decls)
    assert fixed == ["f:wcscmp#0"] and refused == []
    assert "ret = !(wcscmp(a, b) != 0);" in new


def test_an_inverted_branch_is_reported_not_flipped():
    # mxwriter: `if (wcsncmp(..)) continue;` came back as the equal case, branch inverted.
    c = (
        "int f(void)\n{\n    for (;;) {\n        if (wcsncmp(q, a, n)) continue;\n"
        "        *index = i;\n    }\n}\n"
    )
    decls = {"f": c_declarations("f", [], c.split("{", 1)[1], set())}
    rust = (
        "unsafe fn f() {\n    loop {\n        if !(wcsncmp(q, a, n) != 0) {\n"
        "            *index = i;\n        }\n    }\n}\n"
    )
    new, fixed, refused = repair(rust, decls)
    assert new == rust and fixed == []
    assert refused == ["f:wcsncmp#0 (statement differs: C `if:continue`, Rust `if:index`)"]


def test_a_reviewed_inverted_site_is_acknowledged():
    c = "int f(void)\n{\n    if (wcsncmp(q, a, n)) return 1;\n    return 0;\n}\n"
    decls = {"f": c_declarations("f", [], c.split("{", 1)[1], set())}
    rust = (
        "unsafe fn f() -> i32 {\n"
        "    if wcsncmp(q, a, n) == 0 { // nolint: cmp-polarity-vs-c (inverted)\n"
        "        return 0;\n    }\n    1\n}\n"
    )
    assert repair(rust, decls) == (rust, [], [])


def test_xor_one_is_the_c_not():
    # apphelp's SdbpMatchLayer: `return !_wcsicmp(start, compare);`
    c = "int f(void)\n{\n    return !_wcsicmp(start, compare);\n}\n"
    decls = {"f": c_declarations("f", [], c.split("{", 1)[1], set())}
    rust = "unsafe fn f() -> BOOL {\n    return (_wcsicmp(start, compare) != 0) as BOOL ^ 1;\n}\n"
    assert repair(rust, decls) == (rust, [], [])


def test_a_double_not_is_not_an_equal_test():
    # dwrite's format_set_trimming: `*changed = !!memcmp(..);` -- changed when DIFFERENT.
    assert c_polarity("{ *changed = !!memcmp(a, b, n); x = !! wcscmp(p, q); }") == {
        "memcmp": ((False, "changed"),),
        "wcscmp": ((False, "x"),),
    }


def test_a_call_named_in_a_block_comment_is_not_a_call():
    """xmllite's fix note quoted the C's `!wcscmp(..)` in a `/* */` comment, and the extra
    "call" made the counts disagree, so the dropped `!` beside it went unrepaired."""
    rust = (
        'unsafe extern "C" fn xpath_is_axis_name(name: *const WCHAR) -> xpath_axis {\n'
        '    /* C: `!wcscmp(name, L"ancestor")`,\n       i.e. EQUAL. */\n'
        "    if wcscmp(name, A.as_ptr()) != 0 {\n        return AXIS_ANCESTOR;\n    }\n"
        "    if ((wcsicmp(name, B.as_ptr())) == 0) {\n        return AXIS_CHILD;\n    }\n"
        "    if wcscmp(name, C.as_ptr()) != 0 {\n        return AXIS_NONE;\n    }\n"
        "    return !(memcmp(name, D, 2) != 0) as i32;\n}\n"
    )
    new, fixed, refused = repair(rust, _decls())
    assert refused == [], refused
    assert fixed == ["xpath_is_axis_name:wcscmp#0"], fixed
    assert "if wcscmp(name, A.as_ptr()) == 0 {" in new
    assert '`!wcscmp(name, L"ancestor")`' in new  # the comment itself is untouched


def test_only_the_reactos_arm_of_the_c_counts():
    """mpr's get_drive_connection: Wine's body under `#ifndef __REACTOS__`, ours under
    `#else`. The dead arm's `!strncmp` must not be demanded of the Rust."""
    body = (
        '{\n#ifndef __REACTOS__\n    if (!strncmp(p, "unc/", 4)) return 1;\n'
        "#else\n    if (wcscmp(a, b)) return 2;\n#endif\n    return 0;\n}\n"
    )
    assert c_polarity(body) == {"wcscmp": ((False, "if:return"),)}
