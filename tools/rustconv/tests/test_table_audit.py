"""Tests for table_audit — the file-scope DATA TABLE oracle.

Every case below is a false positive or false negative this module actually
produced while being calibrated against shipped ole32/oleaut32 code. A data-table
auditor that cries wolf gets ignored, which is worse than not having one, so the
false-positive cases matter as much as the detection cases.
"""

from __future__ import annotations

import pytest

from rustconv.table_audit import (
    TableParseError,
    audit_tables,
    normalize_element,
    parse_c_tables,
    parse_rust_tables,
)


def _c(tmp_path, body: str):
    p = tmp_path / "t.c"
    p.write_text(body)
    return p


# --------------------------------------------------------------------------
# detection — the bugs it exists to catch
# --------------------------------------------------------------------------


def test_detects_a_wrong_element(tmp_path):
    c = _c(tmp_path, "static const BYTE fmt[3] = { 0x1, 0x2, 0x3 };\n")
    # 0x2 -> 0x9: the single mistranscribed byte that silently changes behavior
    diffs = audit_tables(c, "static fmt: [u8; 3] = [0x1, 0x9, 0x3];")
    (d,) = [d for d in diffs if d.kind != "ok"]
    assert d.kind == "value"
    assert "[1]" in d.detail


def test_detects_a_dropped_table(tmp_path):
    c = _c(tmp_path, "static const BYTE fmt[3] = { 1, 2, 3 };\n")
    (d,) = [d for d in audit_tables(c, "// nothing here") if d.kind != "ok"]
    assert d.kind == "missing"


def test_detects_a_truncated_table(tmp_path):
    c = _c(tmp_path, "static const BYTE fmt[4] = { 1, 2, 3, 4 };\n")
    (d,) = [d for d in audit_tables(c, "static fmt: [u8; 3] = [1, 2, 3];") if d.kind != "ok"]
    assert d.kind == "count"


def test_c_zero_fill_is_modelled(tmp_path):
    """C fills the tail with zeros; Rust must spell them. Both mistakes surface."""
    c = _c(tmp_path, "static const BYTE t[4] = { 7, 8 };\n")  # C: {7,8,0,0}
    assert [d.kind for d in audit_tables(c, "static t: [u8; 4] = [7, 8, 0, 0];")] == ["ok"]
    # a translation that only copied the written elements is a real bug
    (d,) = [d for d in audit_tables(c, "static t: [u8; 2] = [7, 8];") if d.kind != "ok"]
    assert d.kind == "count"


# --------------------------------------------------------------------------
# false positives — every one of these was observed against real shipped code
# --------------------------------------------------------------------------


def test_function_local_statics_are_ignored(tmp_path):
    """wine's variant.c has a DIFFERENT `prio2vt` inside VarAdd and VarMul.

    Scooping up function-local statics made the last one win, so VarMul's C table
    got compared against VarAdd's Rust one and reported a bug that did not exist.
    """
    c = _c(
        tmp_path,
        "void f(void) {\n  static const BYTE t[2] = { 1, 2 };\n}\n"
        "void g(void) {\n  static const BYTE t[3] = { 9, 9, 9 };\n}\n",
    )
    assert parse_c_tables(c) == {}


def test_duplicate_file_scope_names_raise_rather_than_guess(tmp_path):
    c = _c(tmp_path, "static const BYTE t[1] = { 1 };\nstatic const BYTE t[1] = { 2 };\n")
    with pytest.raises(TableParseError, match="refusing to guess"):
        parse_c_tables(c)


def test_dead_preprocessor_branch_is_not_compared(tmp_path):
    """ole32's compobj.c defines classes_rootW twice; #ifdef __REACTOS__ picks the
    first. A preprocessor-blind audit read the dead Wine branch and reported 7
    bogus 'wrong character' diffs against correct code."""
    c = _c(
        tmp_path,
        "#ifdef __REACTOS__\n"
        "static const BYTE t[2] = { 1, 2 };\n"
        "#else\n"
        "static const BYTE t[2] = { 9, 9 };\n"
        "#endif\n",
    )
    assert parse_c_tables(c)["t"] == ["1", "2"]


def test_undecidable_condition_keeps_the_branch(tmp_path):
    """Never blank code we cannot prove dead."""
    c = _c(tmp_path, "#if SOME_UNKNOWN_THING\nstatic const BYTE t[1] = { 5 };\n#endif\n")
    assert parse_c_tables(c)["t"] == ["5"]


def test_multiline_comments_do_not_shift_line_numbers(tmp_path):
    """Collapsing /* */ to one space desynced offsets from the scanner's function
    line-spans, so the function-local test read the wrong lines."""
    c = _c(
        tmp_path,
        "/* a\n * multi-line\n * banner\n */\nstatic const BYTE t[2] = { 3, 4 };\n"
        "void f(void) {\n  static const BYTE inner[1] = { 9 };\n}\n",
    )
    tables = parse_c_tables(c)
    assert tables == {"t": ["3", "4"]}  # `inner` is function-local → ignored


def test_wide_macro_expands(tmp_path):
    """`wide!("ab")` is [u16; 3] incl. the NUL — the C `{'a','b','\\0'}` shape."""
    c = _c(tmp_path, "static const WCHAR s[] = { 'a','b','\\0' };\n")
    assert [d.kind for d in audit_tables(c, 'static s: &[u16] = wide!("ab");')] == ["ok"]


def test_let_binding_without_type_annotation_is_found(tmp_path):
    c = _c(tmp_path, "static const WCHAR s[] = { 'h','i','\\0' };\n")
    assert [d.kind for d in audit_tables(c, '    let s = wide!("hi");')] == ["ok"]


def test_array_type_containing_a_semicolon_is_matched(tmp_path):
    """A Rust array TYPE contains `;` (`[u8; 8]`). Excluding `;` from the type
    pattern silently unmatched every array static — i.e. every table."""
    tables, unparsed = parse_rust_tables("static M: [u8; 3] = [1, 2, 3];")
    assert tables == {"M": [["1", "2", "3"]]} and not unparsed


def test_a_name_defined_at_two_rust_scopes_matches_either(tmp_path):
    """varformat has a file-scope `szPercent` ("Percent") AND a function-local one
    ("%"), and both translations are correct. Keeping only the last Rust
    definition compared the C's file-scope table against the local one and
    reported a bug in correct code."""
    c = _c(tmp_path, "static const WCHAR szPercent[] = { 'P','c','\\0' };\n")
    rust = (
        "pub static szPercent: [u16; 3] = [b'P' as u16, b'c' as u16, 0];\n"
        "fn f() {\n    static szPercent: [u16; 2] = ['%' as u16, 0];\n}\n"
    )
    assert [d.kind for d in audit_tables(c, rust)] == ["ok"]


def test_unparsable_rhs_is_reported_as_unparsed_not_missing(tmp_path):
    """ole32's guid_conv_table is built by a const block. It IS translated; we
    just cannot evaluate it. Calling that 'missing' is the false alarm that gets
    the whole report ignored."""
    c = _c(tmp_path, "static const BYTE guid_conv_table[2] = { 1, 2 };\n")
    (d,) = audit_tables(c, "static guid_conv_table: [u8; 2] = { build() };")
    assert d.kind == "unparsed"


# --------------------------------------------------------------------------
# element normalization
# --------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("elem", "want"),
    [
        ("0x0a", 10),
        ("10", 10),
        ("'A'", 65),
        ("b'A'", 65),
        (r"'\0'", 0),
        (r"'\n'", 10),
        (r"'\005'", 5),  # C octal — stg_prop's property-set names start with \005
        (r"'\x41'", 65),  # Rust hex escape
        ("VT_EMPTY", None),  # symbolic → unchecked, never a silent pass
    ],
)
def test_normalize_element(elem, want):
    assert normalize_element(elem) == want


def test_symbolic_elements_are_unchecked_not_passed(tmp_path):
    c = _c(tmp_path, "static const BYTE t[2] = { FOO, BAR };\n")
    (d,) = audit_tables(c, "static t: [u8; 2] = [FOO, BAZ];")
    assert d.kind == "ok" and "2 symbolic (unchecked)" in d.detail


# --- an apostrophe inside a STRING is data, not a char-literal delimiter --------------------


def test_rust_table_with_an_apostrophe_in_a_string_parses():
    """Regression: sysdm's SMBIOS vendor list contains `L"INT'L"`.

    Both scanners tracked only CHAR literals and toggled on every `'`, so the apostrophe flipped
    the toggle mid-table, every `[`/`]` after it stopped counting, and the initializer came back
    "unbalanced" — a hard TableParseError that aborted assembly of an already-PAID file.
    """
    rust = (
        "static RedundantWords: [REDUNDANT_WORD; 3] = [\n"
        '    REDUNDANT_WORD { pwStr: b"C\\0o\\0r\\0p\\0\\0\\0".as_ptr(), b: FALSE },\n'
        # the apostrophe this test exists for, inside a byte STRING
        '    REDUNDANT_WORD { pwStr: b"I\\0N\\0T\\0\'\\0L\\0\\0\\0".as_ptr(), b: FALSE },\n'
        '    REDUNDANT_WORD { pwStr: b"G\\0r\\0p\\0\\0\\0".as_ptr(), b: FALSE },\n'
        "];\n"
    )
    tables, _ = parse_rust_tables(rust)
    # Rows, not fields: a comma inside the `{ .. }` of one row is depth-1 and never splits.
    assert len(tables["RedundantWords"][0]) == 3


def test_c_table_with_an_apostrophe_in_a_string_parses(tmp_path):
    """The C side had the same bug, and there it MIS-COMPARES instead of crashing."""
    c = _c(tmp_path, 'static const REDUNDANT_WORD t[3] = { {L"Corp"}, {L"INT\'L"}, {L"Grp"} };\n')
    tables = parse_c_tables(c)
    assert len(tables["t"]) == 3


def test_a_comma_inside_a_string_does_not_split_an_element():
    """`{ L"CO.,LTD", X }` is ONE element; the old scanner made it two."""
    rust = 'static t: [&str; 2] = ["CO.,LTD", "X"];\n'
    tables, _ = parse_rust_tables(rust)
    assert tables["t"][0] == ['"CO.,LTD"', '"X"']


def test_a_real_char_literal_is_still_a_char_literal():
    rust = "static t: [u8; 3] = [b'A', b'\\n', 0];"
    tables, _ = parse_rust_tables(rust)
    assert [normalize_element(e) for e in tables["t"][0]] == [65, 10, 0]


def test_a_lifetime_is_not_a_char_literal():
    """`&'static str` has a lone `'`; toggling on it desynchronises everything after."""
    rust = 'static t: [&\'static str; 2] = ["a", "b"];'
    tables, _ = parse_rust_tables(rust)
    assert len(tables["t"][0]) == 2


def test_a_rust_width_suffix_does_not_make_an_element_symbolic():
    """`rstrip("uUlL")` cannot take `u16` — it ends in a DIGIT — so `0x0043u16` fell through
    to `int(e, 0)`, failed, and was reported as symbolic: exempted from the very check this
    module exists to perform. `--seal-wide` types its restored arrays by suffixing the first
    element, so every sealed table had one unverified slot. The lookbehind keeps `0x16` and
    plain `16` intact; third sighting of this class after crate_repair and scan_wide_literals.
    """
    assert normalize_element("0x0043u16") == 0x43
    assert normalize_element("1usize") == 1
    assert normalize_element("0xdeadu32") == 0xDEAD
    assert normalize_element("0x16") == 0x16
    assert normalize_element("16") == 16
    assert normalize_element("SYMBOL") is None


def test_a_count_explained_by_an_undecidable_arm_is_not_a_divergence(tmp_path):
    """shlwapi assoc.c: `.mp2` sits under `#if _WIN32_WINNT > 0x602`, dead in that TU."""
    c = tmp_path / "t.c"
    c.write_text(
        "static const unsigned char t[] = {\n  1,\n"
        "#if _WIN32_WINNT > 0x602\n  2,\n#endif\n  3,\n};\n"
    )
    (d,) = audit_tables(c, "static t: [u8; 2] = [1, 3];")
    assert d.kind == "ok" and "undecidable" in d.detail
    (d,) = audit_tables(c, "static t: [u8; 3] = [1, 2, 3];")
    assert d.kind == "ok"
    # Dropping the arm does not excuse an unrelated loss.
    (d,) = audit_tables(c, "static t: [u8; 1] = [1];")
    assert d.kind == "count"


def test_a_comment_opener_inside_a_string_literal_is_data(tmp_path):
    # wbemprox builtin.c: L"http://winehq.org" ate the row's closing brace.
    from rustconv.table_audit import parse_c_tables

    c = tmp_path / "t.c"
    c.write_text(
        'static const struct r data_qfe[] =\n{\n    { L"http://winehq.org", L"x" },\n'
        '    { L"a/*b", L"c" },\n};\n'
    )
    assert len(parse_c_tables(c)["data_qfe"]) == 2


_PER_ARCH = (
    "#ifdef __i386__\nstatic const BYTE t[2] = { 1, 2 };\n"
    "#elif defined(__x86_64__)\nstatic const BYTE t[2] = { 3, 4 };\n"
    "#else\nstatic const BYTE t[1] = { 5 };\n#endif\n"
)


def test_per_arch_if_arms_are_alternatives_not_a_collision(tmp_path):
    # mscoree metahost.c: `libmono2_arch_dll` once per arch arm. Each arm needs a Rust twin.
    c = _c(tmp_path, _PER_ARCH)
    rust_all = (
        '#[cfg(target_arch = "x86")]\nstatic t: [u8; 2] = [1, 2];\n'
        '#[cfg(target_arch = "x86_64")]\nstatic t: [u8; 2] = [3, 4];\n'
        '#[cfg(target_arch = "aarch64")]\nstatic t: [u8; 1] = [5];\n'
    )
    assert [d.kind for d in audit_tables(c, rust_all)] == ["ok"]
    # An arm with no matching Rust definition is still a finding.
    (d,) = audit_tables(c, rust_all.replace("[3, 4]", "[3, 9]"))
    assert d.kind == "value"


def test_same_arm_repeat_still_raises(tmp_path):
    c = _c(tmp_path, "#if FOO > 1\nstatic const BYTE t[1] = { 1 };\nstatic const BYTE t[1] = { 2 };\n#endif\n")
    with pytest.raises(TableParseError, match="refusing to guess"):
        parse_c_tables(c)
