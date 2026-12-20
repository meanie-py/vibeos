"""Tests for the bounded deterministic crate-repair pass.

Every fixture below mirrors the SHAPE of real rustc 1.92 JSON (captured from
`rustc --error-format=json` on minimal reproductions), because the guards in
`crate_repair` are all decisions about that shape:

  * the value span carrying `expected X, found Y` may be SECONDARY (the
    "arguments to this function are incorrect" shape puts the CALLEE in the primary span),
  * rustc's conversion `help` child span is a ZERO-LENGTH insertion point whose
    `suggested_replacement` is the panicking `.try_into().unwrap()`.

Each guard has a test that FAILS if the guard is deleted — the zero-length-span and
callee-followed-by-`(` cases produced real debris (`() as u32`, `(two) as u32`) in the
hand-rolled version of this pass.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from rustconv.crate_repair import (
    RULE_ANON_UNION,
    RULE_CPP_BASE_FIELD,
    RULE_FLEX_ARRAY,
    RULE_INDEX_USIZE,
    RULE_MACRO_CALL,
    RULE_MACRO_PLACE_DEREF,
    RULE_MATCH_ARM_GUARD,
    RULE_MATCH_SCRUTINEE,
    RULE_NO_STD_PATH,
    RULE_NUMERIC_CAST,
    RULE_PACKED_FIELD_PTR,
    RULE_POINTER_CAST,
    RULE_REFGUID_DEREF,
    RULE_SIZEOF_TYPE,
    RULE_VARIADIC_PROMOTION,
    CargoCheckRun,
    Edit,
    RepairError,
    apply_edits,
    count_errors,
    flex_array_decls,
    harvest_anon_unions,
    merge_plans,
    parse_cargo_messages,
    pointer_width,
    propose_edits,
    propose_flex_array_edits,
    repair_crate,
    resolve_target,
    select_non_overlapping,
)

# --- fixture helpers --------------------------------------------------------------------------


def _span(
    file_name: str,
    byte_start: int,
    byte_end: int,
    *,
    is_primary: bool = False,
    label: str | None = None,
    line: int = 1,
    column: int = 1,
    replacement: str | None = None,
    applicability: str | None = None,
) -> dict:
    return {
        "file_name": file_name,
        "byte_start": byte_start,
        "byte_end": byte_end,
        "line_start": line,
        "line_end": line,
        "column_start": column,
        "column_end": column,
        "is_primary": is_primary,
        "text": [],
        "label": label,
        "suggested_replacement": replacement,
        "suggestion_applicability": applicability,
        "expansion": None,
    }


def _diag(
    message: str,
    *,
    code: str | None = "E0308",
    level: str = "error",
    spans: list[dict] | None = None,
    children: list[dict] | None = None,
) -> dict:
    return {
        "$message_type": "diagnostic",
        "message": message,
        "code": {"code": code, "explanation": None} if code else None,
        "level": level,
        "spans": spans or [],
        "children": children or [],
        "rendered": None,
    }


def _convert_hint(file_name: str, at: int, found: str, expected: str) -> dict:
    """rustc's real help child: a ZERO-LENGTH insertion span with a panicking replacement."""
    return {
        "message": f"you can convert a `{found}` to a `{expected}` and panic if the converted "
        "value doesn't fit",
        "code": None,
        "level": "help",
        "spans": [
            _span(
                file_name,
                at,
                at,
                is_primary=True,
                replacement=".try_into().unwrap()",
                applicability="MachineApplicable",
            )
        ],
        "children": [],
        "rendered": None,
    }


def _reader(sources: dict[str, bytes]):
    return lambda name: sources.get(name)


# The real single-argument shape: primary span IS the value, plus the callee secondary span.
_ARG_SRC = b"pub fn takes_u32(_x: u32) {}\npub fn f(v: &[u8]) {\n    takes_u32(v.len());\n}\n"
_ARG_VALUE = (_ARG_SRC.index(b"v.len()", 40), _ARG_SRC.index(b"v.len()", 40) + len(b"v.len()"))
_ARG_CALLEE = (_ARG_SRC.index(b"takes_u32(v"), _ARG_SRC.index(b"takes_u32(v") + 9)


def _arg_diag(expected: str = "u32", found: str = "usize", file_name: str = "src/a.rs") -> dict:
    return _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                *_ARG_VALUE,
                is_primary=True,
                label=f"expected `{expected}`, found `{found}`",
                line=3,
            ),
            _span(
                file_name,
                *_ARG_CALLEE,
                label="arguments to this function are incorrect",
                line=3,
            ),
        ],
        children=[_convert_hint(file_name, _ARG_VALUE[1], found, expected)],
    )


# --- rule 1: faithful truncating numeric cast -------------------------------------------------


def test_numeric_cast_is_faithful_not_panicking():
    plan = propose_edits(
        [_arg_diag()], _reader({"src/a.rs": _ARG_SRC}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert [edit.replacement for edit in plan.edits] == ["(v.len()) as u32"]
    edit = plan.edits[0]
    assert edit.rule == RULE_NUMERIC_CAST
    assert "try_into" not in edit.replacement and "unwrap" not in edit.replacement
    assert "panic" in edit.authority  # the authority records WHY rustc's own fix is refused
    assert edit.original == "v.len()"


def _e0617(src: bytes, arg: bytes) -> dict:
    start = src.index(arg)
    end = start + len(arg)
    return _diag(
        "can't pass `u16` to variadic function",
        code="E0617",
        spans=[_span("src/v.rs", start, end, is_primary=True)],
        children=[
            {
                "message": "cast the value to `c_uint`",
                "level": "help",
                "spans": [
                    _span(
                        "src/v.rs",
                        end,
                        end,
                        replacement=" as c_uint",
                        applicability="MachineApplicable",
                    )
                ],
                "children": [],
            }
        ],
    )


@pytest.mark.parametrize(
    ("arg", "want"),
    [
        # `as` binds tighter than `&`: appending would cast VT_TYPEMASK alone (oleaut32).
        (b"(*vt) & VT_TYPEMASK", "((*vt) & VT_TYPEMASK) as core::ffi::c_uint"),
        (b"(*p).wFlags", "(*p).wFlags as core::ffi::c_uint"),
        (b"V_VT(v)", "V_VT(v) as core::ffi::c_uint"),
    ],
)
def test_variadic_promotion_casts_the_whole_argument(arg, want):
    src = b"unsafe fn f() { DbgPrint(fmt, " + arg + b"); }\n"
    plan = propose_edits(
        [_e0617(src, arg)],
        _reader({"src/v.rs": src}),
        target="amd64",
        rules=[RULE_VARIADIC_PROMOTION],
    )
    assert [e.replacement for e in plan.edits] == [want]
    assert plan.edits[0].original == arg.decode()


def test_zero_length_child_span_never_becomes_an_edit():
    """Guard: wrapping rustc's insertion-point span produced `() as u32` debris."""
    file_name = "src/a.rs"
    hint_at = _ARG_VALUE[1]
    diagnostic = _diag(
        "mismatched types",
        spans=[
            # The label sits on the zero-length insertion point (what a naive
            # "use the suggestion span" implementation ends up with).
            _span(
                file_name, hint_at, hint_at, is_primary=True, label="expected `u32`, found `usize`"
            )
        ],
        children=[_convert_hint(file_name, hint_at, "usize", "u32")],
    )
    plan = propose_edits(
        [diagnostic],
        _reader({file_name: _ARG_SRC}),
        target="amd64",
        rules=[RULE_NUMERIC_CAST],
    )
    assert plan.edits == ()
    assert [(item.rule, item.reason) for item in plan.skipped] == [
        (RULE_NUMERIC_CAST, "zero_length_span")
    ]


def test_callee_span_followed_by_paren_is_declined():
    """Guard: the `arguments to this function are incorrect` primary span is the CALLEE."""
    file_name = "src/a.rs"
    diagnostic = _diag(
        "arguments to this function are incorrect",
        spans=[
            _span(file_name, *_ARG_CALLEE, is_primary=True, label="expected `u32`, found `usize`"),
            _span(file_name, *_ARG_VALUE, label="expected `u32`, found `usize`"),
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({file_name: _ARG_SRC}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert [edit.original for edit in plan.edits] == ["v.len()"]  # the value, never the callee
    assert ("takes_u32" in item.detail for item in plan.skipped)
    assert [item.reason for item in plan.skipped] == ["callee_span"]


def test_secondary_label_spans_are_repaired():
    """The multi-bad-argument shape: BOTH value spans are secondary, the callee is primary."""
    source = (
        b"pub fn two(_a: u32, _b: u16) {}\n"
        b"pub fn g(v: &[u8], w: &[u8]) {\n    two(v.len(), w.len());\n}\n"
    )
    first = source.index(b"v.len()", 40)
    second = source.index(b"w.len()", 40)
    callee = source.index(b"two(v")
    diagnostic = _diag(
        "arguments to this function are incorrect",
        spans=[
            _span("src/b.rs", first, first + 7, label="expected `u32`, found `usize`", line=3),
            _span("src/b.rs", second, second + 7, label="expected `u16`, found `usize`", line=3),
            _span("src/b.rs", callee, callee + 3, is_primary=True, line=3),
        ],
        children=[
            _convert_hint("src/b.rs", first + 7, "usize", "u32"),
            _convert_hint("src/b.rs", second + 7, "usize", "u16"),
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/b.rs": source}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert sorted(edit.replacement for edit in plan.edits) == [
        "(v.len()) as u32",
        "(w.len()) as u16",
    ]


def test_hint_that_contradicts_the_label_is_declined():
    file_name = "src/a.rs"
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                *_ARG_VALUE,
                is_primary=True,
                label="expected `u32`, found `usize`",
                line=3,
            )
        ],
        children=[_convert_hint(file_name, _ARG_VALUE[1], "usize", "u16")],
    )
    plan = propose_edits(
        [diagnostic], _reader({file_name: _ARG_SRC}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert plan.edits == ()
    assert [item.reason for item in plan.skipped] == ["hint_label_disagreement"]


def test_span_already_carrying_the_cast_is_declined():
    source = b"pub fn f(v: &[u8]) {\n    takes_u32(v.len() as u32);\n}\n"
    start = source.index(b"v.len() as u32")
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                start,
                start + len(b"v.len() as u32"),
                is_primary=True,
                label="expected `u32`, found `usize`",
                line=2,
            )
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/a.rs": source}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert plan.edits == ()
    assert [item.reason for item in plan.skipped] == ["already_cast"]


def test_unbalanced_span_is_declined():
    source = b"let x = foo(a, b);\n"
    start = source.index(b"foo(a")
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                start,
                start + len(b"foo(a"),  # deliberately unbalanced
                is_primary=True,
                label="expected `u32`, found `usize`",
            )
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/a.rs": source}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert plan.edits == ()
    assert [item.reason for item in plan.skipped] == ["unbalanced_span"]


def test_non_integer_mismatch_stays_red():
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                0,
                4,
                is_primary=True,
                label="expected `MIB_ROW`, found `*mut MIB_ROW`",
            )
        ],
    )
    plan = propose_edits([diagnostic], _reader({"src/a.rs": b"abcd"}), target="amd64")
    assert plan.edits == ()
    assert len(plan.red) == 1
    assert plan.red[0].code == "E0308"


def test_byte_offsets_survive_non_ascii_source():
    """rustc reports BYTE offsets; a str round-trip would shift them past a non-ASCII comment."""
    source = "// width — the em dash makes this line longer in bytes than chars\nlet n = v.len();\n"
    data = source.encode("utf-8")
    start = data.index(b"v.len()")
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                start,
                start + 7,
                is_primary=True,
                label="expected `u16`, found `usize`",
                line=2,
            )
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/a.rs": data}), target="amd64", rules=[RULE_NUMERIC_CAST]
    )
    assert [edit.original for edit in plan.edits] == ["v.len()"]


# --- the width caveat: never bake an i386 width -----------------------------------------------


def _width_plan(target: str, expected: str):
    return propose_edits(
        [_arg_diag(expected=expected)],
        _reader({"src/a.rs": _ARG_SRC}),
        target=target,
        rules=[RULE_NUMERIC_CAST],
    )


def test_pointer_width_cast_from_one_target_is_withheld():
    """`as u32` inferred on i386 may be a SIZE_T/ULONG_PTR that is u64 elsewhere."""
    plan = _width_plan("i386", "u32")
    assert plan.edits[0].requires_target_agreement is True
    merged = merge_plans({"i386": plan})
    assert merged.edits == ()
    assert [item.reason for item in merged.withheld] == ["width_unproven"]
    assert "semantic alias" in merged.withheld[0].detail


def test_pointer_width_cast_applies_when_two_targets_agree():
    merged = merge_plans({"i386": _width_plan("i386", "u32"), "amd64": _width_plan("amd64", "u32")})
    assert [edit.replacement for edit in merged.edits] == ["(v.len()) as u32"]
    assert merged.edits[0].targets == ("amd64", "i386")
    assert "agreed by amd64,i386" in merged.edits[0].authority
    assert merged.withheld == ()


def test_a_target_that_reported_nothing_vetoes_a_width_bake():
    """desk.cpl: 54 call sites that COMPILED on i386 were broken by amd64+arm64 agreeing.

    `SendDlgItemMessage(.., CB_INSERTSTRING, PLACEMENT_CENTER, ..)` needs no cast on i386 --
    WPARAM is u32 there and so is the constant -- so i386 proposes nothing while the 64-bit pair
    both ask for `as u64`. Two targets agreeing is not agreement: silence is evidence the site is
    already right, and the honest answer is the callee's declared name (`as WPARAM`).
    """
    merged = merge_plans(
        {
            "i386": propose_edits(
                [], _reader({"src/a.rs": _ARG_SRC}), target="i386", rules=[RULE_NUMERIC_CAST]
            ),
            "amd64": _width_plan("amd64", "u64"),
            "arm64": _width_plan("arm64", "u64"),
        }
    )
    assert merged.edits == ()
    assert [item.reason for item in merged.withheld] == ["width_unproven"]
    assert "i386 reported nothing here" in merged.withheld[0].detail


def test_divergent_widths_are_withheld_not_guessed():
    """The wkssvc mistake: i386 wants u32, amd64 wants u64 — the real type is SIZE_T."""
    merged = merge_plans({"i386": _width_plan("i386", "u32"), "amd64": _width_plan("amd64", "u64")})
    assert merged.edits == ()
    assert [item.reason for item in merged.withheld] == ["target_divergent"]
    detail = merged.withheld[0].detail
    assert "i386=>(v.len()) as u32" in detail and "amd64=>(v.len()) as u64" in detail


def test_cast_to_usize_is_portable_from_a_single_target():
    """`as usize` IS the width-varying alias, so no cross-target proof is needed."""
    plan = _width_plan("i386", "usize")
    assert plan.edits[0].requires_target_agreement is False
    merged = merge_plans({"i386": plan})
    assert [edit.replacement for edit in merged.edits] == ["(v.len()) as usize"]


def test_non_pointer_width_cast_is_portable_from_a_single_target():
    merged = merge_plans({"i386": _width_plan("i386", "u16")})
    assert [edit.replacement for edit in merged.edits] == ["(v.len()) as u16"]


def test_single_target_width_override_is_recorded_in_the_authority():
    merged = merge_plans({"i386": _width_plan("i386", "u32")}, allow_single_target_width=True)
    assert len(merged.edits) == 1
    assert "single_target_width_override(i386)" in merged.edits[0].authority


def test_pointer_width_is_loud_on_an_unknown_target():
    with pytest.raises(RepairError, match="unknown target"):
        pointer_width("riscv64-unknown-none")
    assert pointer_width("i686-pc-windows-gnu") == 4
    assert pointer_width("x86_64-pc-windows-gnu") == 8
    assert resolve_target("arm64") == "aarch64-pc-windows-gnullvm"


# --- rule 3: std -> core ----------------------------------------------------------------------


def test_std_import_is_rewritten_to_core():
    source = b"#![no_std]\nuse std::mem;\n"
    start = source.index(b"std::")
    diagnostic = _diag(
        "unresolved import `std`",
        code="E0432",
        spans=[
            _span(
                "src/lib.rs",
                start,
                start + 3,
                is_primary=True,
                label="use of unresolved module or unlinked crate `std`",
                line=2,
            )
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/lib.rs": source}), target="amd64", rules=[RULE_NO_STD_PATH]
    )
    assert [(edit.original, edit.replacement) for edit in plan.edits] == [("std", "core")]
    assert "core" in plan.edits[0].authority


def test_std_path_outside_core_is_declined():
    source = b"#![no_std]\nlet m = std::collections::BTreeMap::new();\n"
    start = source.index(b"std::")
    diagnostic = _diag(
        "failed to resolve: use of unresolved module or unlinked crate `std`",
        code="E0433",
        spans=[
            _span(
                "src/lib.rs",
                start,
                start + 3,
                is_primary=True,
                label="use of unresolved module or unlinked crate `std`",
                line=2,
            )
        ],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/lib.rs": source}), target="amd64", rules=[RULE_NO_STD_PATH]
    )
    assert plan.edits == ()
    assert [(item.reason, item.detail) for item in plan.skipped] == [
        ("std_path_not_in_core", "std::collections")
    ]


# --- rule 4: raw-pointer .cast() --------------------------------------------------------------


def _pointer_diag(expected: str, found: str, source: bytes, needle: bytes) -> dict:
    start = source.index(needle)
    return _diag(
        "mismatched types",
        spans=[
            _span(
                "src/c.rs",
                start,
                start + len(needle),
                is_primary=True,
                label=f"expected `{expected}`, found `{found}`",
            )
        ],
    )


def test_same_mutability_pointer_mismatch_becomes_cast():
    source = b"unsafe { Foo((*pkt).Srb); }\n"
    plan = propose_edits(
        [_pointer_diag("*mut c_void", "*mut SRB_HEADER", source, b"(*pkt).Srb")],
        _reader({"src/c.rs": source}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert [edit.replacement for edit in plan.edits] == ["((*pkt).Srb).cast()"]
    assert "INFERS" in plan.edits[0].authority


def test_pointer_mutability_flip_stays_red():
    """const -> mut would grant write access the C never had: red."""
    source = b"unsafe { Foo((*pkt).Srb); }\n"
    plan = propose_edits(
        [_pointer_diag("*mut i8", "*const i8", source, b"(*pkt).Srb")],
        _reader({"src/c.rs": source}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert plan.edits == ()
    assert [item.reason for item in plan.skipped] == ["pointer_mutability_flip"]


def test_pointer_mut_to_const_is_cs_implicit_weakening():
    """pin_wavecyclic's RtlCompareMemory(DataFormat, ..): `T *` -> `const void *`."""
    source = b"unsafe { Foo((*pkt).Srb); }\n"
    plan = propose_edits(
        [_pointer_diag("*const c_void", "*mut KSDATAFORMAT", source, b"(*pkt).Srb")],
        _reader({"src/c.rs": source}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert [e.replacement for e in plan.edits] == ["((*pkt).Srb).cast_const().cast()"]


def test_pointer_indirection_change_stays_red():
    # fastfat passed a `PVOID *` one level too deep; `.cast()` would have compiled it.
    source = b"unsafe { Foo(&raw mut bcb); }\n"
    plan = propose_edits(
        [_pointer_diag("*mut *mut c_void", "*mut *mut *mut c_void", source, b"&raw mut bcb")],
        _reader({"src/c.rs": source}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert plan.edits == ()
    assert [item.reason for item in plan.skipped] == ["indirection_depth"]


def test_bare_void_pointer_converts_at_any_depth():
    source = b"unsafe { Foo(ctx); }\n"
    for expected, found in (("*mut c_void", "*mut *mut BCB"), ("*mut *mut BCB", "*mut c_void")):
        plan = propose_edits(
            [_pointer_diag(expected, found, source, b"ctx")],
            _reader({"src/c.rs": source}),
            target="amd64",
            rules=[RULE_POINTER_CAST],
        )
        assert [edit.replacement for edit in plan.edits] == ["(ctx).cast()"]


def test_two_distinct_named_pointees_stay_red():
    # shell32's hand-written MENUITEMINFOW beside the island's tagMENUITEMINFOW: `.cast()` would
    # bless a second copy of the layout without checking it. Two handles are a wrong argument.
    source = b"unsafe { Foo(p); }\n"
    for expected, found, why in (
        ("*mut tagMENUITEMINFOW", "*mut MENUITEMINFOW", "distinct_pointee_types"),
        ("*mut HWND__", "*mut HMENU__", "distinct_pointee_types"),
        ("*const u16", "*const u8", "integer_pointee_width"),
    ):
        plan = propose_edits(
            [_pointer_diag(expected, found, source, b"p")],
            _reader({"src/c.rs": source}),
            target="amd64",
            rules=[RULE_POINTER_CAST],
        )
        assert plan.edits == (), (expected, found)
        assert [item.reason for item in plan.skipped] == [why]


def test_char_signedness_and_com_upcast_still_cast():
    source = b"unsafe { Foo(p); }\n"
    for expected, found in (
        ("*const i8", "*const u8"),
        ("*mut IShellFolder", "*mut shellcom::IShellFolder2"),
        ("*mut ntdll_sys::nt::HDC__", "*mut com_sys::HDC__"),
    ):
        plan = propose_edits(
            [_pointer_diag(expected, found, source, b"p")],
            _reader({"src/c.rs": source}),
            target="amd64",
            rules=[RULE_POINTER_CAST],
        )
        assert [edit.replacement for edit in plan.edits] == ["(p).cast()"], (expected, found)


# --- rule 2: bindgen flexible-array members ---------------------------------------------------

_TYPES = """
#[repr(C)]
pub struct MIB_IPFORWARDTABLE {
    pub dwNumEntries: DWORD,
    pub table: [MIB_IPFORWARDROW; 1],
}
#[repr(C)]
pub struct IP_ADAPTER_INDEX_MAP {
    pub Name: [WCHAR; 128],
    pub routes: [MIB_ROW; 1],
}
#[repr(C)]
pub struct FIXED {
    pub table: [OTHER; 8],
}
"""


def test_flex_array_decls_refuse_ambiguous_field_names():
    decls = flex_array_decls(_TYPES)
    assert decls.fields == {"routes": "MIB_ROW"}
    assert decls.ambiguous == frozenset({"table"})  # `table` is [_;1] here and [_;8] there
    assert "Name" not in decls.fields


def test_flex_array_decls_do_not_depend_on_rustfmt_layout():
    """A layout-sensitive pattern found ZERO fields in a hand-written types module — a silent
    no-op is the failure mode this rule must never have."""
    one_line = "#[repr(C)]\npub struct T { pub n: u32, pub routes: [MIB_ROW; 1] }\n"
    assert flex_array_decls(one_line).fields == {"routes": "MIB_ROW"}
    spaced = "pub struct T {\n    pub routes : [ MIB_ROW ; 1 ] ,\n}\n"
    assert flex_array_decls(spaced).fields == {"routes": "MIB_ROW"}


def test_flex_array_read_becomes_pointer_arithmetic():
    decls = flex_array_decls(_TYPES)
    source = b"pub unsafe fn f(t: *mut T, i: usize) -> u32 {\n    (*t).routes[i].dest\n}\n"
    edits, skipped = propose_flex_array_edits("src/f.rs", source, decls)
    assert [edit.replacement for edit in edits] == ["(*(*t).routes.as_ptr().add(i))"]
    assert edits[0].original == "(*t).routes[i]"
    assert edits[0].rule == RULE_FLEX_ARRAY
    assert "[MIB_ROW; 1]" in edits[0].authority
    assert skipped and skipped[0].reason == "ambiguous_field_length"


def test_flex_array_write_uses_as_mut_ptr_through_a_field_hop():
    decls = flex_array_decls(_TYPES)
    source = b"pub unsafe fn f(t: *mut T, i: usize) {\n    (*t).routes[i].dest = 0;\n}\n"
    edits, _ = propose_flex_array_edits("src/f.rs", source, decls)
    assert [edit.replacement for edit in edits] == ["(*(*t).routes.as_mut_ptr().add(i))"]


def test_flex_array_borrowed_mut_uses_as_mut_ptr():
    decls = flex_array_decls(_TYPES)
    source = b"pub unsafe fn f(t: *mut T, i: usize) {\n    g(&mut (*t).routes[i]);\n}\n"
    edits, _ = propose_flex_array_edits("src/f.rs", source, decls)
    assert [edit.replacement for edit in edits] == ["(*(*t).routes.as_mut_ptr().add(i))"]


def test_flex_array_under_addr_of_mut_uses_as_mut_ptr():
    # tdihelpers: `addr_of_mut!((*Addr).Address[0 as usize])` came back with as_ptr(), E0596
    decls = flex_array_decls(_TYPES)
    for place in (b"core::ptr::addr_of_mut!((*t).routes[i])", b"&raw mut (*t).routes[i]"):
        source = b"pub unsafe fn f(t: *mut T, i: usize) {\n    g(" + place + b");\n}\n"
        edits, _ = propose_flex_array_edits("src/f.rs", source, decls)
        assert [edit.replacement for edit in edits] == ["(*(*t).routes.as_mut_ptr().add(i))"]


def test_flex_array_index_zero_is_left_alone():
    decls = flex_array_decls(_TYPES)
    source = b"pub unsafe fn f(t: *mut T) -> u32 {\n    (*t).routes[0].dest\n}\n"
    edits, skipped = propose_flex_array_edits("src/f.rs", source, decls)
    assert edits == []
    assert [item.reason for item in skipped] == ["ambiguous_field_length"]


def test_flex_array_outside_unsafe_is_declined():
    decls = flex_array_decls(_TYPES)
    source = b"pub fn f(t: &T, i: usize) -> u32 {\n    t.routes[i].dest\n}\n"
    edits, skipped = propose_flex_array_edits("src/f.rs", source, decls)
    assert edits == []
    assert "not_unsafe_context" in {item.reason for item in skipped}


def test_flex_array_refuses_a_base_it_cannot_close():
    """A method-call/paren chain means our lexical base is a SUFFIX — splicing `*` would corrupt."""
    decls = flex_array_decls(_TYPES)
    source = b"pub unsafe fn f(t: *mut T, i: usize) -> u32 {\n    (*head(t)).q.routes[i].dest\n}\n"
    edits, skipped = propose_flex_array_edits("src/f.rs", source, decls)
    assert edits == []
    assert "base_not_closed" in {item.reason for item in skipped}


def test_flex_array_ignores_comments_and_strings():
    decls = flex_array_decls(_TYPES)
    source = b'pub unsafe fn f() {\n    // (*t).routes[i]\n    let s = "(*t).routes[i]";\n}\n'
    edits, _ = propose_flex_array_edits("src/f.rs", source, decls)
    assert edits == []


# --- span selection + application --------------------------------------------------------------


def test_overlapping_spans_keep_the_outer_one():
    outer = Edit("src/a.rs", 10, 30, "X", RULE_NUMERIC_CAST, "a", original="o")
    inner = Edit("src/a.rs", 15, 20, "Y", RULE_NUMERIC_CAST, "a", original="i")
    later = Edit("src/a.rs", 40, 45, "Z", RULE_NUMERIC_CAST, "a", original="l")
    chosen, dropped = select_non_overlapping([inner, outer, later])
    assert [edit.replacement for edit in chosen] == ["X", "Z"]
    assert [item.reason for item in dropped] == ["overlapping_span"]


def test_apply_edits_splices_back_to_front(tmp_path: Path):
    path = tmp_path / "src" / "a.rs"
    path.parent.mkdir(parents=True)
    original = b"let x = one(a) + two(b);\n"
    path.write_bytes(original)
    first = original.index(b"a)")
    second = original.index(b"b)")
    edits = [
        Edit("src/a.rs", first, first + 1, "(a) as u32", RULE_NUMERIC_CAST, "auth", original="a"),
        Edit("src/a.rs", second, second + 1, "(b) as u16", RULE_NUMERIC_CAST, "auth", original="b"),
    ]
    applied, snapshot, failed = apply_edits(edits, tmp_path)
    assert len(applied) == 2 and failed == []
    assert path.read_bytes() == b"let x = one((a) as u32) + two((b) as u16);\n"
    assert snapshot["src/a.rs"] == original


def test_apply_edits_refuses_a_stale_span(tmp_path: Path):
    path = tmp_path / "a.rs"
    path.write_bytes(b"let x = 1;\n")
    edits = [Edit("a.rs", 0, 3, "REPL", RULE_NUMERIC_CAST, "auth", original="not-there")]
    applied, _, failed = apply_edits(edits, tmp_path)
    assert applied == []
    assert [item.reason for item in failed] == ["stale_span"]
    assert path.read_bytes() == b"let x = 1;\n"


def test_apply_edits_refuses_to_write_a_panicking_conversion(tmp_path: Path):
    """Backstop: no rule may ever write rustc's `.try_into().unwrap()` into a live service."""
    path = tmp_path / "a.rs"
    path.write_bytes(b"let x = v.len();\n")
    edit = Edit(
        "a.rs",
        8,
        15,
        "v.len().try_into().unwrap()",
        RULE_NUMERIC_CAST,
        "auth",
        original="v.len()",
    )
    with pytest.raises(RepairError, match="panicking conversion"):
        apply_edits([edit], tmp_path)
    assert path.read_bytes() == b"let x = v.len();\n"


def test_apply_edits_raises_on_overlap(tmp_path: Path):
    path = tmp_path / "a.rs"
    path.write_bytes(b"0123456789\n")
    edits = [
        Edit("a.rs", 0, 5, "A", RULE_NUMERIC_CAST, "auth", original="01234"),
        Edit("a.rs", 3, 8, "B", RULE_NUMERIC_CAST, "auth", original="34567"),
    ]
    with pytest.raises(RepairError, match="overlapping edits"):
        apply_edits(edits, tmp_path)


# --- cargo message parsing --------------------------------------------------------------------


def test_parse_cargo_messages_unwraps_and_dedupes():
    import json as _json

    diagnostic = _arg_diag()
    lines = [
        _json.dumps({"reason": "compiler-artifact", "target": {}}),
        _json.dumps({"reason": "compiler-message", "message": diagnostic}),
        _json.dumps({"reason": "compiler-message", "message": diagnostic}),  # lib + test target
        _json.dumps(_diag("aborting due to 1 previous error", code=None)),
        "not json at all",
    ]
    parsed = parse_cargo_messages("\n".join(lines))
    assert len(parsed) == 2
    assert count_errors(parsed) == 1  # the summary line is not an error


# --- driver safety invariant -------------------------------------------------------------------


def test_repair_crate_reverts_a_pass_that_raises_the_error_count(tmp_path: Path):
    """The 'never leave it worse' abort: a regressing pass is REVERTED, not left behind."""
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    source = _ARG_SRC
    (crate_dir / "src" / "a.rs").write_bytes(source)
    file_name = "demo-rust/src/a.rs"
    start = source.index(b"v.len()", 40)
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                start,
                start + 7,
                is_primary=True,
                label="expected `u16`, found `usize`",
                line=3,
            )
        ],
    )
    calls = {"n": 0}

    def fake_check(target: str) -> CargoCheckRun:
        calls["n"] += 1
        if calls["n"] == 1:
            return CargoCheckRun(target, (diagnostic,), 1, 101)
        # Pretend our edit made things worse (this is what the guard exists for).
        return CargoCheckRun(target, (diagnostic, diagnostic), 9, 101)

    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[RULE_NUMERIC_CAST],
        check_runner=fake_check,
    )
    assert session.status == "regressed"
    assert "REVERTED" in session.detail
    assert (crate_dir / "src" / "a.rs").read_bytes() == source


def test_repair_crate_reverts_a_pass_that_adds_a_halting_error(tmp_path: Path):
    """A pass that adds an expansion error makes the TOTAL fall (typeck never runs) -- revert."""
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    source = _ARG_SRC
    (crate_dir / "src" / "a.rs").write_bytes(source)
    file_name = "demo-rust/src/a.rs"
    start = source.index(b"v.len()", 40)
    mismatch = _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                start,
                start + 7,
                is_primary=True,
                label="expected `u16`, found `usize`",
                line=3,
            )
        ],
    )
    halting = {"level": "error", "message": "no rules expected `.`", "code": None, "spans": []}
    calls = {"n": 0}

    def fake_check(target: str) -> CargoCheckRun:
        calls["n"] += 1
        if calls["n"] == 1:
            return CargoCheckRun(target, (mismatch,) * 5, 5, 101)
        return CargoCheckRun(target, (halting,), 1, 101)  # "5 -> 1", but only one is real

    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[RULE_NUMERIC_CAST],
        check_runner=fake_check,
    )
    assert session.status == "regressed" and "parse/expansion" in session.detail
    assert (crate_dir / "src" / "a.rs").read_bytes() == source


def _failed_import(code: str, text: str, segment: str) -> dict:
    """rustc's E0432/E0433 for `segment`, the one part of the `use` line it highlights."""
    start = text.index(segment) + 1
    line = {"text": text, "highlight_start": start, "highlight_end": start + len(segment)}
    span = {"is_primary": True, "file_name": "a.rs", "line_start": 7, "text": [line]}
    return {"level": "error", "code": {"code": code}, "message": "unresolved", "spans": [span]}


@pytest.mark.parametrize(
    ("code", "text", "segment", "masks"),
    [
        ("E0432", "use crate::missing::*;", "missing", True),
        ("E0432", "use crate::ok::{a::Z, gone::*};", "gone", True),
        ("E0432", "    gone::*,", "gone", True),
        ("E0433", "use nocrate::deep::*;", "nocrate", True),
        ("E0432", "use crate::ok::Nope;", "crate::ok::Nope", False),
        ("E0432", "use crate::ok::{Nope, a::*};", "Nope", False),
        ("E0433", "    let x = nocrate::f() * 2;", "nocrate", False),
    ],
)
def test_only_a_failed_glob_import_masks(code, text, segment, masks):
    from rustconv.crate_repair import masking_globs

    assert masking_globs([_failed_import(code, text, segment)] * 2) == (["a.rs:7"] if masks else [])


@pytest.mark.parametrize("masked_from", [1, 2])
def test_repair_crate_stops_at_a_failed_glob_import(tmp_path: Path, masked_from: int):
    """Present from the start: nothing is edited. Caused by a pass: that pass is reverted,
    though the total fell."""
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    source = _ARG_SRC
    (crate_dir / "src" / "a.rs").write_bytes(source)
    start = source.index(b"v.len()", 40)
    label = "expected `u16`, found `usize`"
    span = _span("demo-rust/src/a.rs", start, start + 7, is_primary=True, label=label, line=3)
    mismatch = _diag("mismatched types", spans=[span])
    glob = _failed_import("E0432", "use w::*;", "w")
    calls = {"n": 0}

    def fake_check(target: str) -> CargoCheckRun:
        calls["n"] += 1
        if calls["n"] < masked_from:
            return CargoCheckRun(target, (mismatch,) * 5, 5, 101)
        return CargoCheckRun(target, (glob, mismatch), 2, 101)

    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[RULE_NUMERIC_CAST],
        check_runner=fake_check,
    )
    assert session.status == ("masked" if masked_from == 1 else "regressed")
    assert "a.rs:7" in session.detail and calls["n"] == masked_from
    assert (crate_dir / "src" / "a.rs").read_bytes() == source


def test_repair_crate_reaches_a_fixpoint_and_ledgers_every_edit(tmp_path: Path):
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    source = _ARG_SRC
    (crate_dir / "src" / "a.rs").write_bytes(source)
    file_name = "demo-rust/src/a.rs"
    start = source.index(b"v.len()", 40)
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                start,
                start + 7,
                is_primary=True,
                label="expected `u16`, found `usize`",
                line=3,
            )
        ],
    )
    state = {"fixed": False}

    def fake_check(target: str) -> CargoCheckRun:
        if state["fixed"]:
            return CargoCheckRun(target, (), 0, 0)
        state["fixed"] = True
        return CargoCheckRun(target, (diagnostic,), 1, 101)

    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[RULE_NUMERIC_CAST],
        check_runner=fake_check,
    )
    assert session.status == "fixpoint"
    assert (crate_dir / "src" / "a.rs").read_bytes().count(b"(v.len()) as u16") == 1
    ledger = session.to_dict()
    assert ledger["applied_total"] == 1
    entry = ledger["passes"][0]["applied"][0]
    assert entry["rule"] == RULE_NUMERIC_CAST
    assert entry["authority"] and entry["before"] == "v.len()"
    assert entry["targets"] == ["amd64"]


def test_repair_crate_declines_a_rule_re_editing_its_own_output(tmp_path: Path, monkeypatch):
    """A rule whose answer does not hold gets asked again; answering builds a ladder.

    The proposer stands in for a rule with no guard of its own (c_truthiness wrapped its own
    `(x != 0)` every pass on comctl32 until the error count rose and the pass was reverted).
    """
    import rustconv.crate_repair as cr

    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    (crate_dir / "src" / "a.rs").write_bytes(b"pub fn f(x: u32) -> bool {\n    x\n}\n")
    file_name = "demo-rust/src/a.rs"

    def wrap_current(_diags, read_file, *, target, **_kw):
        data = read_file(file_name)
        start = data.index(b"    ", 25) + 4
        end = data.index(b"\n", start)
        text = data[start:end].decode()
        edit = Edit(file_name, start, end, f"({text} != 0)", "c_truthiness", "test", text, 2)
        return cr.RepairPlan(target=target, edits=(edit,))

    monkeypatch.setattr(cr, "propose_edits", wrap_current)
    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[cr.RULE_NUMERIC_CAST],
        check_runner=lambda target: CargoCheckRun(target, (_diag("mismatched types"),), 1, 101),
    )
    assert session.status == "fixpoint"
    assert len(session.passes) == 2
    assert (crate_dir / "src" / "a.rs").read_bytes().count(b"!= 0") == 1
    assert [s.reason for s in session.passes[1].skipped] == ["reapplied_own_edit"]


def test_repair_crate_dry_run_writes_nothing(tmp_path: Path):
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    (crate_dir / "src" / "a.rs").write_bytes(_ARG_SRC)
    file_name = "demo-rust/src/a.rs"
    start = _ARG_SRC.index(b"v.len()", 40)
    diagnostic = _diag(
        "mismatched types",
        spans=[
            _span(
                file_name,
                start,
                start + 7,
                is_primary=True,
                label="expected `u16`, found `usize`",
                line=3,
            )
        ],
    )
    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        rules=[RULE_NUMERIC_CAST],
        dry_run=True,
        check_runner=lambda target: CargoCheckRun(target, (diagnostic,), 1, 101),
    )
    assert session.status == "dry_run"
    assert len(session.applied) == 1
    assert (crate_dir / "src" / "a.rs").read_bytes() == _ARG_SRC


def test_repair_crate_reports_a_missing_types_module_instead_of_guessing(tmp_path: Path):
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    (crate_dir / "src" / "a.rs").write_bytes(b"pub fn f() {}\n")
    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        check_runner=lambda target: CargoCheckRun(target, (), 0, 0),
    )
    reasons = {item.reason for item in session.passes[0].skipped}
    assert "no_bindgen_types_module" in reasons


def test_repair_crate_says_so_when_the_types_module_has_no_flex_members(tmp_path: Path):
    crate_dir = tmp_path / "demo-rust"
    (crate_dir / "src").mkdir(parents=True)
    (crate_dir / "src" / "types.rs").write_text("pub struct T { pub n: u32 }\n")
    (crate_dir / "src" / "a.rs").write_bytes(b"pub fn f() {}\n")
    session = repair_crate(
        "demo-rust",
        root=tmp_path,
        targets=["amd64"],
        check_runner=lambda target: CargoCheckRun(target, (), 0, 0),
    )
    reasons = {item.reason for item in session.passes[0].skipped}
    assert "no_flex_array_members" in reasons


def test_flex_array_decls_parses_real_bindgen_suffix():
    """bindgen writes `[T; 1usize]`, not `[T; 1]`.

    Regression: the original count pattern was `(?P<count>\\d+)\\s*\\]`, so `\\d+` matched the
    `1` and the closing `\\]` then hit the `u`. Result: ZERO fields discovered on every
    generated types module in the tree (iphlpapi_rust declares 32), i.e. the rule was a
    silent no-op. Found only by running the pass against a real crate.
    """
    source = """
#[repr(C)]
pub struct _IP_INTERFACE_INFO {
    pub NumAdapters: ::core::ffi::c_int,
    pub Adapter: [IP_ADAPTER_INDEX_MAP; 1usize],
}
#[repr(C)]
pub struct _MIB_IFTABLE {
    pub table: [MIB_IFROW; 1usize],
}
"""
    decls = flex_array_decls(source)
    assert decls.fields["Adapter"] == "IP_ADAPTER_INDEX_MAP"
    assert decls.fields["table"] == "MIB_IFROW"

    # The unsuffixed spelling must keep working too.
    assert flex_array_decls("pub struct S { pub f: [u8; 1], }").fields["f"] == "u8"
    # A non-1 length is still not a flexible array.
    assert "f" not in flex_array_decls("pub struct S { pub f: [u8; 8usize], }").fields


# --- rule: anonymous-union field routing ------------------------------------------------------

# The real prsht.h shape: one struct with two nested anonymous unions, one of whose members
# (`pszIcon`) is ALSO spelled directly on the outer struct in the C header's other arm.
_PSH_ISLAND = b"""
#[repr(C)]
pub struct _PROPSHEETHEADERW {
    pub dwSize: DWORD,
    pub dwFlags: DWORD,
    pub __bindgen_anon_1: _PROPSHEETHEADERW__bindgen_ty_1,
    pub pszCaption: LPCWSTR,
    pub nPages: UINT,
    pub __bindgen_anon_2: _PROPSHEETHEADERW__bindgen_ty_2,
}
#[repr(C)]
pub union _PROPSHEETHEADERW__bindgen_ty_1 {
    pub hIcon: HICON,
    pub pszIcon: LPCWSTR,
}
#[repr(C)]
pub union _PROPSHEETHEADERW__bindgen_ty_2 {
    pub nStartPage: UINT,
    pub pStartPage: LPCWSTR,
}
"""


def _no_field_diag(field: str, ty: str, file_name: str, at: tuple[int, int], line: int = 1) -> dict:
    return _diag(
        f"no field `{field}` on type `{ty}`",
        code="E0609",
        spans=[_span(file_name, at[0], at[1], is_primary=True, line=line)],
    )


def test_anon_union_field_is_routed_through_the_bindgen_union():
    src = b"pub unsafe fn f(psh: &mut _PROPSHEETHEADERW) {\n    psh.nStartPage = 0;\n}\n"
    at = (src.index(b"nStartPage"), src.index(b"nStartPage") + len(b"nStartPage"))
    plan = propose_edits(
        [_no_field_diag("nStartPage", "_PROPSHEETHEADERW", "src/a.rs", at, line=2)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions({"types_i386.rs": _PSH_ISLAND}),
    )
    assert [e.replacement for e in plan.edits] == ["__bindgen_anon_2.nStartPage"]
    assert plan.edits[0].original == "nStartPage"
    assert not plan.red


def test_anon_union_rule_reads_through_a_raw_pointer_type():
    """rustc spells the type `*mut S` when the access is through a pointer — same struct."""
    src = b"pub unsafe fn f(p: *mut _PROPSHEETHEADERW) {\n    (*p).hIcon = h;\n}\n"
    at = (src.index(b"hIcon"), src.index(b"hIcon") + len(b"hIcon"))
    plan = propose_edits(
        [_no_field_diag("hIcon", "*mut _PROPSHEETHEADERW", "src/a.rs", at, line=2)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions({"types_i386.rs": _PSH_ISLAND}),
    )
    assert [e.replacement for e in plan.edits] == ["__bindgen_anon_1.hIcon"]


def test_anon_union_rule_rewrites_a_struct_literal_field_without_illegal_syntax():
    """E0560 looks like the same mistake but `S { a.b: v }` is not legal Rust.

    Regression guard: the hand-rolled version of this pass rewrote E0560 sites INTO that
    form and every one came back a parse error on the next pass. The rewrite is a zeroed
    value plus field stores, which must parse.
    """
    src = b"pub fn f() -> _PROPSHEETHEADERW {\n    _PROPSHEETHEADERW { nStartPage: 0 }\n}\n"
    at = (src.index(b"nStartPage"), src.index(b"nStartPage") + len(b"nStartPage"))
    plan = propose_edits(
        [
            _diag(
                "struct `_PROPSHEETHEADERW` has no field named `nStartPage`",
                code="E0560",
                spans=[_span("src/a.rs", *at, is_primary=True, line=2)],
            )
        ],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions({"types_i386.rs": _PSH_ISLAND}),
    )
    (edit,) = plan.edits
    assert edit.replacement.startswith("{ let mut __lit: _PROPSHEETHEADERW = core::mem::zeroed();")
    assert "__bindgen_anon_" in edit.replacement and "{ nStartPage" not in edit.replacement
    fixed = src[: edit.byte_start] + edit.replacement.encode() + src[edit.byte_end :]
    from rustconv.c_body_checks import parse_findings

    assert parse_findings(fixed.decode()) == []


def test_anon_union_map_never_shadows_an_outer_field():
    """C's anonymous-member injection loses to an outer member of the same name."""
    island = b"""
pub struct S {
    pub x: DWORD,
    pub __bindgen_anon_1: S__bindgen_ty_1,
}
pub union S__bindgen_ty_1 {
    pub x: UINT,
    pub y: UINT,
}
"""
    amap = harvest_anon_unions({"types_i386.rs": island})
    assert ("S", "x") not in amap
    assert amap[("S", "y")] == "__bindgen_anon_1.y"


def test_anon_union_map_drops_a_field_the_arches_route_differently():
    """Three islands, three bindgen runs: numbering need not agree, and a guess is not allowed."""
    i386 = b"""
pub struct S {
    pub __bindgen_anon_1: A,
}
pub union A {
    pub y: UINT,
}
"""
    amd64 = b"""
pub struct S {
    pub __bindgen_anon_2: A,
}
pub union A {
    pub y: UINT,
}
"""
    assert harvest_anon_unions({"i.rs": i386})[("S", "y")] == "__bindgen_anon_1.y"
    assert ("S", "y") not in harvest_anon_unions({"i.rs": i386, "a.rs": amd64})


def test_anon_union_map_drops_a_field_that_is_direct_on_another_arch():
    """Direct on i386, unionised on amd64: routing it would break the arch that compiles."""
    i386 = b"pub struct S {\n    pub y: UINT,\n}\n"
    amd64 = b"""
pub struct S {
    pub __bindgen_anon_1: A,
}
pub union A {
    pub y: UINT,
}
"""
    assert harvest_anon_unions({"a.rs": amd64})[("S", "y")] == "__bindgen_anon_1.y"
    assert ("S", "y") not in harvest_anon_unions({"i.rs": i386, "a.rs": amd64})


def test_anon_union_rule_declines_a_span_that_is_not_the_field():
    src = b"pub unsafe fn f(psh: &mut _PROPSHEETHEADERW) {\n    psh.nStartPage = 0;\n}\n"
    plan = propose_edits(
        [_no_field_diag("nStartPage", "_PROPSHEETHEADERW", "src/a.rs", (0, 3), line=1)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions({"types_i386.rs": _PSH_ISLAND}),
    )
    assert not plan.edits
    assert [item.reason for item in plan.skipped] == ["span_is_not_the_field"]


def test_anon_union_rule_without_a_map_contributes_nothing():
    """No island parsed -> the rule stands down; it never invents `__bindgen_anon_1`."""
    src = b"pub unsafe fn f(psh: &mut _PROPSHEETHEADERW) {\n    psh.nStartPage = 0;\n}\n"
    at = (src.index(b"nStartPage"), src.index(b"nStartPage") + len(b"nStartPage"))
    plan = propose_edits(
        [_no_field_diag("nStartPage", "_PROPSHEETHEADERW", "src/a.rs", at, line=2)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
    )
    assert not plan.edits
    assert [item.code for item in plan.red] == ["E0609"]


# --- rule: match-scrutinee cast ---------------------------------------------------------------

_MATCH_SRC = b"""pub unsafe fn f(code: UINT) -> i32 {
    match code {
        PSN_APPLY => 1,
        PSN_RESET => 2,
        _ => 0,
    }
}
"""


def _arm_diag(arm: bytes, expected: str, found: str, src: bytes = _MATCH_SRC) -> dict:
    at = src.index(arm)
    return _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                at,
                at + len(arm),
                is_primary=True,
                label=f"expected `{expected}`, found `{found}`",
                line=3,
            )
        ],
    )


def test_match_arm_mismatch_casts_the_scrutinee_not_the_pattern():
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32")],
        _reader({"src/a.rs": _MATCH_SRC}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert len(plan.edits) == 1
    edit = plan.edits[0]
    assert edit.original == "code"
    assert edit.replacement == "(code) as i32"
    # The ARM bytes must be untouched: rewriting a constant in a pattern is the §9.112 shape.
    assert _MATCH_SRC[edit.byte_start : edit.byte_end] == b"code"


def test_match_scrutinee_cast_uses_found_not_expected():
    """`expected` is the SCRUTINEE's type; casting to it writes a no-op that burns a pass."""
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32")],
        _reader({"src/a.rs": _MATCH_SRC}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert plan.edits[0].replacement.endswith("as i32")


def test_match_with_arms_that_disagree_is_left_alone():
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32"), _arm_diag(b"PSN_RESET", "u32", "u16")],
        _reader({"src/a.rs": _MATCH_SRC}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert not plan.edits
    assert [item.reason for item in plan.skipped] == ["arms_disagree"]
    assert "i32" in plan.skipped[0].detail and "u16" in plan.skipped[0].detail


def test_match_arms_that_agree_produce_exactly_one_edit():
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32"), _arm_diag(b"PSN_RESET", "u32", "i32")],
        _reader({"src/a.rs": _MATCH_SRC}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert len(plan.edits) == 1


def test_match_scrutinee_already_cast_is_not_cast_again():
    """Otherwise the cast stack grows once per pass and the loop never reaches a fixpoint."""
    src = _MATCH_SRC.replace(b"match code {", b"match (code) as i32 {")
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32", src=src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert not plan.edits


def test_match_scrutinee_the_translation_cast_to_another_type_is_cast_again():
    """atapi's `match (*Cdb).AsByte[0] as i32` against u32 SCSIOP_* arms: the `as i32` is C's
    integer promotion written out, not an earlier answer. Skipping it left 30 arms red."""
    src = _MATCH_SRC.replace(b"match code {", b"match code as i32 {")
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "i32", "u32", src=src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert [e.replacement for e in plan.edits] == ["(code as i32) as u32"]


def test_match_scrutinee_edit_needs_cross_target_agreement():
    """`found` is a resolved primitive, so one target's answer can bake that arch's width."""
    plan = propose_edits(
        [_arm_diag(b"PSN_APPLY", "u32", "i32")],
        _reader({"src/a.rs": _MATCH_SRC}),
        target="i386",
        rules=[RULE_MATCH_SCRUTINEE],
    )
    assert plan.edits[0].requires_target_agreement
    merged = merge_plans({"i386": plan})
    assert not merged.edits
    assert [item.reason for item in merged.withheld] == ["width_unproven"]


def test_non_arm_mismatch_is_not_treated_as_a_scrutinee():
    """A plain argument mismatch has no enclosing match; the rule must not invent one."""
    plan = propose_edits(
        [_arg_diag()], _reader({"src/a.rs": _ARG_SRC}), target="amd64", rules=[RULE_MATCH_SCRUTINEE]
    )
    assert not plan.edits
    assert [item.code for item in plan.red] == ["E0308"]


# --- rule: packed-field pointer ---------------------------------------------------------------

_PACKED_SRC = b"""pub unsafe fn f(d: *mut SP_DRVINFO_DETAIL_DATA_W) -> *const WCHAR {
    (*d).HardwareID.as_ptr()
}
"""


def _packed_diag(place: bytes, src: bytes = _PACKED_SRC) -> dict:
    at = src.index(place)
    return _diag(
        "reference to packed field is unaligned",
        code="E0793",
        spans=[_span("src/a.rs", at, at + len(place), is_primary=True, line=2)],
    )


def _base_field_diag(src: bytes, field: bytes, paths: list[str]) -> dict:
    at = src.index(b"." + field) + 1
    return _diag(
        f"no field `{field.decode()}` on type `CicIMCLock`",
        code="E0609",
        spans=[_span("src/a.rs", at, at + len(field), is_primary=True)],
        children=[
            _diag(
                "one of the expressions' fields has a field of the same name",
                code=None,
                level="help",
                spans=[_span("src/a.rs", at, at, replacement=p) for p in paths],
            )
        ],
    )


def test_cpp_base_field_goes_through_the_base_subobject():
    """msctfime's `imcLock.m_hr`: `m_hr` is CIC_IMCC_LOCK's, two bases up."""
    src = b"if imcLock.m_hr < 0 { }"
    plan = propose_edits(
        [_base_field_diag(src, b"m_hr", ["__base0.__base0."])],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_CPP_BASE_FIELD],
    )
    assert [(e.byte_start, e.replacement) for e in plan.edits] == [(11, "__base0.__base0.")]


def test_cpp_base_method_goes_through_a_secondary_base():
    """msutb's CUTBMenuItem : CTipbarAccItem, CUIFMenuItem -- `Check` is the second base's."""
    src = b"(*p).Check(TRUE);"
    at = src.index(b"Check")
    diag = _diag(
        "no method named `Check` found for struct `CUTBMenuItem` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + 5, is_primary=True)],
        children=[
            _diag(
                "one of the expressions' fields has a method of the same name",
                code=None,
                level="help",
                spans=[_span("src/a.rs", at, at, replacement="__base1.")],
            )
        ],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="i386", rules=[RULE_CPP_BASE_FIELD]
    )
    assert [(e.byte_start, e.replacement) for e in plan.edits] == [(at, "__base1.")]


def test_cpp_base_field_refuses_a_non_base_path_or_two_candidates():
    src = b"if imcLock.m_hr < 0 { }"
    for paths in (["anon."], ["__base0.", "__base1."]):
        plan = propose_edits(
            [_base_field_diag(src, b"m_hr", paths)],
            _reader({"src/a.rs": src}),
            target="i386",
            rules=[RULE_CPP_BASE_FIELD],
        )
        assert not plan.edits, paths


def _refguid_diag(src: bytes, arg: bytes, label: str) -> dict:
    at = src.index(arg)
    return _diag(
        "mismatched types",
        spans=[_span("src/a.rs", at, at + len(arg), is_primary=True, label=label)],
    )


def test_refguid_pointer_binds_as_a_reference():
    """msctfime's QueryInterface thunks: C++ `REFIID riid` is `const IID &`."""
    src = b"(*o).QueryInterface(riid, ppv)"
    plan = propose_edits(
        [_refguid_diag(src, b"riid", "expected `&_GUID`, found `*const _GUID`")],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_REFGUID_DEREF],
    )
    assert [e.replacement for e in plan.edits] == ["&*(riid)"]


def test_refguid_pointer_binds_as_a_reference_among_several_arguments():
    """The multi-argument shape: each mismatched argument is a child, its label the message."""
    src = b"(*o).QueryInterface(riid, ppv)"
    at = src.index(b"riid")
    diag = _diag(
        "arguments to this method are incorrect",
        spans=[_span("src/a.rs", 5, 19, is_primary=True)],
        children=[
            _diag(
                "expected `&_GUID`, found `*const _GUID`",
                code=None,
                level="note",
                spans=[_span("src/a.rs", at, at + 4, is_primary=True)],
            )
        ],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="i386", rules=[RULE_REFGUID_DEREF]
    )
    assert [e.replacement for e in plan.edits] == ["&*(riid)"]


def test_refguid_rule_leaves_other_pointers_and_const_to_mut_alone():
    src = b"f(p)"
    for label in (
        "expected `&u32`, found `*const u32`",
        "expected `&mut _GUID`, found `*const _GUID`",
    ):
        plan = propose_edits(
            [_refguid_diag(src, b"p", label)],
            _reader({"src/a.rs": src}),
            target="i386",
            rules=[RULE_REFGUID_DEREF],
        )
        assert not plan.edits, label


def test_deref_of_a_macro_that_yields_a_scalar_place_is_dropped():
    """`*V_VT!(&v) = VT_I4`: V_VT is the C lvalue `(p)->n1.n2.vt`, already a u16 place."""
    src = b"    *V_VT!(core::ptr::addr_of_mut!(v)) = VT_I4;"
    at = src.index(b"*V_VT")
    end = src.index(b" = ")
    diag = _diag(
        "type `u16` cannot be dereferenced",
        code="E0614",
        spans=[_span("src/a.rs", at, end, is_primary=True)],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="i386", rules=[RULE_MACRO_PLACE_DEREF]
    )
    assert [(e.byte_start, e.byte_end, e.replacement) for e in plan.edits] == [(at, at + 1, "")]
    ptr = _diag(
        "type `*mut u16` cannot be dereferenced",
        code="E0614",
        spans=[_span("src/a.rs", at, end, is_primary=True)],
    )
    assert not propose_edits(
        [ptr], _reader({"src/a.rs": src}), target="i386", rules=[RULE_MACRO_PLACE_DEREF]
    ).edits


def test_packed_field_as_ptr_becomes_addr_of():
    plan = propose_edits(
        [_packed_diag(b"(*d).HardwareID")],
        _reader({"src/a.rs": _PACKED_SRC}),
        target="i386",
        rules=[RULE_PACKED_FIELD_PTR],
    )
    assert [e.replacement for e in plan.edits] == ["core::ptr::addr_of!((*d).HardwareID).cast()"]
    edit = plan.edits[0]
    # The `.as_ptr()` call must be consumed, not left dangling after the macro.
    assert _PACKED_SRC[edit.byte_start : edit.byte_end] == b"(*d).HardwareID.as_ptr()"
    assert not edit.requires_target_agreement  # no width is baked


def test_packed_field_as_mut_ptr_uses_addr_of_mut():
    src = _PACKED_SRC.replace(b".as_ptr()", b".as_mut_ptr()")
    plan = propose_edits(
        [_packed_diag(b"(*d).HardwareID", src=src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_PACKED_FIELD_PTR],
    )
    assert [e.replacement for e in plan.edits] == [
        "core::ptr::addr_of_mut!((*d).HardwareID).cast()"
    ]


def test_packed_field_that_is_not_an_as_ptr_call_is_declined():
    """E0793 also fires on a plain `&packed.field`, which this rewrite would corrupt."""
    src = b"pub unsafe fn f(d: *mut S) {\n    g(&(*d).field);\n}\n"
    at = src.index(b"(*d).field")
    plan = propose_edits(
        [
            _diag(
                "reference to packed field is unaligned",
                code="E0793",
                spans=[_span("src/a.rs", at, at + len(b"(*d).field"), is_primary=True, line=2)],
            )
        ],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_PACKED_FIELD_PTR],
    )
    assert not plan.edits
    assert [item.reason for item in plan.skipped] == ["not_an_as_ptr_call"]


# --- rule: index cast to usize ----------------------------------------------------------------

_INDEX_SRC = b"pub fn f(t: &[u8], i: UINT) -> u8 {\n    t[i]\n}\n"


def _index_diag(index_type: str = "u32", place: bytes = b"i", src: bytes = _INDEX_SRC) -> dict:
    at = src.index(place, src.index(b"t["))
    return _diag(
        f"the type `[u8]` cannot be indexed by `{index_type}`",
        code="E0277",
        spans=[_span("src/a.rs", at, at + len(place), is_primary=True, line=2)],
    )


def test_non_usize_index_is_cast_to_usize():
    plan = propose_edits(
        [_index_diag()], _reader({"src/a.rs": _INDEX_SRC}), target="i386", rules=[RULE_INDEX_USIZE]
    )
    assert [e.replacement for e in plan.edits] == ["(i) as usize"]
    # `usize` is the width-varying alias itself, so one target's answer is portable.
    assert not plan.edits[0].requires_target_agreement


def test_index_by_a_non_integer_is_left_alone():
    """E0277 also covers `map[key]`; only an integer index has an `as usize` answer."""
    plan = propose_edits(
        [_index_diag(index_type="String")],
        _reader({"src/a.rs": _INDEX_SRC}),
        target="i386",
        rules=[RULE_INDEX_USIZE],
    )
    assert not plan.edits
    assert [item.code for item in plan.red] == ["E0277"]


def test_index_already_cast_is_not_cast_again():
    src = _INDEX_SRC.replace(b"t[i]", b"t[(i) as usize]")
    plan = propose_edits(
        [_index_diag(place=b"(i) as usize", src=src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_INDEX_USIZE],
    )
    assert not plan.edits


# --- rule: a header macro called as a function -------------------------------------------------

_MACRO_SRC = b"pub unsafe fn f(a: &[u8]) -> u32 {\n    _countof(a)\n}\n"


def _found_macro_diag(name: bytes, src: bytes, line: int = 2) -> dict:
    at = src.index(name)
    return _diag(
        f"expected function, found macro `{name.decode()}`",
        code="E0423",
        spans=[_span("src/a.rs", at, at + len(name), is_primary=True, line=line)],
    )


def test_a_macro_called_as_a_function_gets_its_bang():
    plan = propose_edits(
        [_found_macro_diag(b"_countof", _MACRO_SRC)],
        _reader({"src/a.rs": _MACRO_SRC}),
        target="i386",
        rules=[RULE_MACRO_CALL],
    )
    assert [e.replacement for e in plan.edits] == ["_countof!"]
    assert not plan.edits[0].requires_target_agreement


def test_the_long_rustc_wording_is_matched_too():
    """rustc says "expected function, tuple struct or tuple variant, found macro" at most sites.

    Regression: matching only the short wording caught 1 of 61 sites on sysdm.cpl, and a rule
    that fires once looks like a rule with little to do rather than a broken pattern.
    """
    at = _MACRO_SRC.index(b"_countof")
    diagnostic = _diag(
        "expected function, tuple struct or tuple variant, found macro `_countof`",
        code="E0423",
        spans=[_span("src/a.rs", at, at + 8, is_primary=True, line=2)],
    )
    plan = propose_edits(
        [diagnostic], _reader({"src/a.rs": _MACRO_SRC}), target="i386", rules=[RULE_MACRO_CALL]
    )
    assert [e.replacement for e in plan.edits] == ["_countof!"]


def test_a_macro_not_in_call_position_is_declined():
    """Appending `!` where no `(` follows does not even parse."""
    src = b"pub fn f() -> u32 {\n    let x = _countof;\n    0\n}\n"
    plan = propose_edits(
        [_found_macro_diag(b"_countof", src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_MACRO_CALL],
    )
    assert not plan.edits
    assert [item.reason for item in plan.skipped] == ["not_a_call"]


# --- rule: C `sizeof(TYPE)` that lost its operator ---------------------------------------------


def _found_type_diag(name: bytes, src: bytes, line: int = 2) -> dict:
    at = src.index(name)
    return _diag(
        f"expected value, found type alias `{name.decode()}`",
        code="E0423",
        spans=[_span("src/a.rs", at, at + len(name), is_primary=True, line=line)],
    )


def test_bare_type_name_in_value_position_becomes_size_of():
    src = b"pub unsafe fn f(b: &mut B) {\n    b.biSize = BITMAPINFO;\n}\n"
    plan = propose_edits(
        [_found_type_diag(b"BITMAPINFO", src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_SIZEOF_TYPE],
    )
    assert [e.replacement for e in plan.edits] == ["core::mem::size_of::<BITMAPINFO>()"]


def test_size_of_val_wrapper_is_swallowed_whole():
    """Rewriting only the operand leaves `size_of_val(&size_of::<T>())` — the size of a usize.

    That compiles, and is wrong on every arch, which is the worst of both worlds.
    """
    src = b"pub unsafe fn f(n: &mut N) {\n    n.cbSize = core::mem::size_of_val(&NONCLIENTMETRICS) as u32;\n}\n"
    plan = propose_edits(
        [_found_type_diag(b"NONCLIENTMETRICS", src)],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_SIZEOF_TYPE],
    )
    assert [e.replacement for e in plan.edits] == ["core::mem::size_of::<NONCLIENTMETRICS>()"]
    edit = plan.edits[0]
    assert src[edit.byte_start : edit.byte_end] == b"core::mem::size_of_val(&NONCLIENTMETRICS)"


def test_a_macro_type_argument_is_not_a_lost_sizeof():
    """setuplib: `RTL_NUMBER_OF_FIELD(VOLINFO, DeviceName)` became `size_of::<VOLINFO>()`."""
    for call in (
        b"RTL_NUMBER_OF_FIELD(VOLINFO, DeviceName)",
        b"RTL_NUMBER_OF_FIELD!(VOLINFO, DeviceName)",
    ):
        src = b"pub fn f() -> usize {\n    " + call + b" + 1\n}\n"
        plan = propose_edits(
            [_found_type_diag(b"VOLINFO", src)],
            _reader({"src/a.rs": src}),
            target="i386",
            rules=[RULE_SIZEOF_TYPE],
        )
        assert not plan.edits
        assert [s.reason for s in plan.skipped] == ["macro_type_argument"]


def _mismatch(src: bytes, piece: bytes, expected: str, found: str) -> dict:
    at = src.index(piece)
    return _diag(
        "mismatched types",
        code="E0308",
        spans=[
            _span(
                "src/a.rs",
                at,
                at + len(piece),
                is_primary=True,
                line=2,
                label=f"expected `{expected}`, found `{found}`",
            )
        ],
    )


def test_c_truthiness_both_directions():
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = (
        b"fn f() -> u8 {\n    if !Ok(a, b) { return 0; }\n    if Done() { return 1; }\n"
        b"    if !(x & 4) { return 2; }\n    let r: u8 = x == 2;\n    r\n}\n"
    )
    diags = [
        _mismatch(src, b"!Ok(a, b)", "bool", "u8"),
        _mismatch(src, b"Done()", "bool", "u8"),
        _mismatch(src, b"!(x & 4)", "bool", "u32"),
        _mismatch(src, b"x == 2", "u8", "bool"),
    ]
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
    )
    assert sorted(e.replacement for e in plan.edits) == sorted(
        ["((Ok(a, b)) == 0)", "((Done()) != 0)", "(((x & 4)) == 0)", "(x == 2) as u8"]
    )


def test_c_truthiness_a_pointer_condition_is_a_null_test():
    """atapi.h's ASSERT_REQUEST: `ASSERT((Request) && (Request)->Signature == ..)`."""
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f(r: *mut R) {\n    if (r) && x {}\n    if !q {}\n    if (!(r).is_null()) {}\n}\n"
    diags = [
        _mismatch(src, b"(r)", "bool", "*mut R"),
        _mismatch(src, b"!q", "bool", "*const u8"),
        _mismatch(src, b"(!(r).is_null())", "bool", "*mut R"),  # already converted
    ]
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
    )
    assert sorted(e.replacement for e in plan.edits) == ["(!((r)).is_null())", "((q).is_null())"]


def test_c_truthiness_never_bakes_a_pointer_width():
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f() {\n    let n: usize = a == b;\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"a == b", "usize", "bool")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_C_TRUTHINESS],
    )
    assert not plan.edits


def test_a_call_through_an_option_fn_unwraps_the_callee():
    from rustconv.crate_repair import RULE_OPTION_FN_CALL

    src = b"fn f(s: &S) -> u32 {\n    (s.Hook)(1) + g(2)\n}\n"
    diags = []
    for callee in (b"(s.Hook)", b"g"):
        at = src.index(callee + b"(") if callee == b"g" else src.index(callee)
        diags.append(
            _diag(
                'expected function, found `Option<unsafe extern "C" fn(u32) -> u32>`',
                code="E0618",
                spans=[_span("src/a.rs", at, at + len(callee), is_primary=True, line=2)],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OPTION_FN_CALL]
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "((s.Hook).unwrap_unchecked())",
        "(g.unwrap_unchecked())",
    ]


def test_widening_never_casts_a_match_arm_pattern():
    from rustconv.crate_repair import RULE_INFER_WIDEN

    src = b"fn f(t: i32) -> u32 {\n    match t {\n        TYPE_A | TYPE_B => 1,\n        _ => 0,\n    }\n}\n"
    at = src.index(b"TYPE_A")
    diag = _mismatch(src, b"TYPE_A", "i32", "u8")
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_INFER_WIDEN]
    )
    assert not plan.edits, at


def test_widening_under_an_arithmetic_operator_names_the_sibling_or_declines():
    # `a + (n) as _` is E0282 (`u64: Add<u64>` and `Add<&u64>`), so the pass guard would
    # keep a swap of one error for another. A comparison infers, and keeps `as _`.
    from rustconv.crate_repair import RULE_INFER_WIDEN

    src = (
        b"fn f(w: WPARAM, n: u32, m: u32) -> bool {\n"
        b"    let a = w & nn;\n    let b = mm << 2;\n    w == kk\n}\n"
    )
    diags = [
        _mismatch(src, b"nn", "u64", "u32"),
        _mismatch(src, b"mm", "u64", "u32"),
        _mismatch(src, b"kk", "u64", "u32"),
    ]
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_INFER_WIDEN]
    )
    assert sorted(e.replacement for e in plan.edits) == ["(kk) as _", "(nn) as WPARAM"]
    assert [s.reason for s in plan.skipped] == ["uninferable_operand"]


def test_keyword_named_fields_take_bindgens_spelling():
    from rustconv.crate_repair import RULE_KEYWORD_FIELD

    src = b"fn f(c: &C) {\n    let a = c.Self;\n    let b = c.Self_0;\n    let x = c.Nope;\n}\n"
    diags = []
    for field in (b"Self;", b"Self_0", b"Nope"):
        at = src.index(b"c." + field) + 2
        name = field.rstrip(b";")
        diags.append(
            _diag(
                f"no field `{name.decode()}` on type `_ATAPORT_COMMON_EXTENSION`",
                code="E0609",
                spans=[_span("src/a.rs", at, at + len(name), is_primary=True)],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_KEYWORD_FIELD]
    )
    assert sorted((e.original, e.replacement) for e in plan.edits) == [
        ("Self", "Self_"),
        ("Self_0", "Self_"),
    ]


def test_a_keyword_field_in_a_struct_literal_takes_bindgens_spelling():
    # reg.exe's type table: `reg_type_rels { type_0: REG_SZ, .. }` against bindgen's `type_`.
    from rustconv.crate_repair import RULE_KEYWORD_FIELD

    src = b"static T: [R; 1] = [R { type_0: 1, name: N }];\n"
    at = src.index(b"type_0")
    diag = _diag(
        "struct `types_arch::reg_type_rels` has no field named `type_0`",
        code="E0560",
        spans=[_span("src/a.rs", at, at + 6, is_primary=True)],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_KEYWORD_FIELD]
    )
    assert [(e.original, e.replacement) for e in plan.edits] == [("type_0", "type_")]


def test_a_c2rust_suffixed_field_takes_the_c_name_only_when_rustc_offers_it():
    # mmixer's MIXER_CONTEXT `Copy` (a prelude trait name) came through c2rust as `Copy_0`.
    from rustconv.crate_repair import RULE_KEYWORD_FIELD

    src = b"fn f() { (*c).Copy_0.unwrap()(); (*c).Gone_0 = 1; }\n"
    diags = []
    for name, offer in ((b"Copy_0", "Copy"), (b"Gone_0", None)):
        at = src.index(name)
        child = {
            "message": "a field with a similar name exists",
            "level": "help",
            "spans": [_span("src/a.rs", at, at + len(name)) | {"suggested_replacement": offer}],
            "children": [],
        }
        diags.append(
            _diag(
                f"no field `{name.decode()}` on type `MIXER_CONTEXT`",
                code="E0609",
                spans=[_span("src/a.rs", at, at + len(name), is_primary=True)],
                children=[child] if offer else [],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_KEYWORD_FIELD]
    )
    assert [(e.original, e.replacement) for e in plan.edits] == [("Copy_0", "Copy")]


def test_a_c2rust_anonymous_member_hop_is_dropped_where_rustc_says_it_is_absent():
    from rustconv.crate_repair import RULE_C2RUST_HOP

    src = b"fn f() {\n    (*pIC).c2rust_unnamed.hWnd = 0;\n    let h = w.c2rust_unnamed_1;\n}\n"
    diags = []
    for field in (b"c2rust_unnamed.", b"c2rust_unnamed_1;"):
        at = src.index(field)
        name = field[:-1]
        diags.append(
            _diag(
                f"no field `{name.decode()}` on type `INPUTCONTEXTDX`",
                code="E0609",
                spans=[_span("src/a.rs", at, at + len(name), is_primary=True)],
            )
        )
    plan = propose_edits(diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C2RUST_HOP])
    # Only a hop with a field after it: a trailing `.c2rust_unnamed_1` names nothing to keep.
    assert [(e.original, e.replacement) for e in plan.edits] == [(".c2rust_unnamed", "")]


def test_a_c_bitfield_goes_through_bindgens_accessors():
    from rustconv.crate_repair import RULE_BITFIELD

    src = (
        b"unsafe fn f(d: *mut INQ, c: *mut CAPS) {\n"
        b"    (*d).DeviceType = READ_ONLY;\n"
        b"    (*c).Removable =\n        (x & 4 != 0) as u32;\n"
        b"    (*c).Flags |= 2;\n"
        b"    let t = (*d).DeviceType as u8;\n"
        b"}\n"
    )
    sites = [
        (src.index(b"DeviceType ="), "DeviceType"),
        (src.index(b"Removable"), "Removable"),
        (src.index(b"Flags"), "Flags"),
        (src.index(b"DeviceType as"), "DeviceType"),
    ]
    diags = [
        _diag(
            f"attempted to take value of method `{name}` on type `_INQUIRYDATA`",
            code="E0615",
            spans=[_span("src/a.rs", at, at + len(name), is_primary=True)],
        )
        for at, name in sites
    ]
    plan = propose_edits(diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_BITFIELD])
    assert sorted(e.replacement for e in plan.edits) == [
        "(*c).set_Flags(((*c).Flags() | (2)) as _)",
        "(*c).set_Removable(((x & 4 != 0) as u32) as _)",
        "(*d).set_DeviceType((READ_ONLY) as _)",
        "DeviceType()",
    ]


def test_an_uninitialised_c_local_is_zeroed_at_its_declaration():
    from rustconv.crate_repair import RULE_UNINIT_LOCAL

    src = b"unsafe fn f() {\n    let mut buf: [u8; 4];\n    let mut io: IO_STATUS_BLOCK;\n    let n;\n}\n"
    diags = []
    for name in (b"mut buf", b"mut io", b"n;"):
        at = src.index(name)
        n = len(name.rstrip(b";"))
        diags.append(
            _diag(
                "used binding isn't initialized",
                code="E0381",
                spans=[
                    _span(
                        "src/a.rs", at, at + n, label="binding declared here but left uninitialized"
                    ),
                ],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_UNINIT_LOCAL]
    )
    out = src
    for e in sorted(plan.edits, key=lambda e: e.byte_start, reverse=True):
        out = out[: e.byte_start] + e.replacement.encode() + out[e.byte_end :]
    assert b"let mut buf: [u8; 4] = core::mem::zeroed();" in out
    assert b"let mut io: IO_STATUS_BLOCK = core::mem::zeroed();" in out
    assert b"let n;" in out  # no type: left RED


def test_a_zero_literal_compared_with_a_bool_call_becomes_false():
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f() {\n    while IsListEmpty(h) == 0 {}\n    if Flag() != 1 {}\n}\n"
    diags = []
    for lit in (b"== 0", b"!= 1"):
        at = src.index(lit) + 3
        diags.append(
            _diag(
                "mismatched types",
                code="E0308",
                spans=[
                    _span(
                        "src/a.rs",
                        at,
                        at + 1,
                        is_primary=True,
                        label="expected `bool`, found integer",
                    )
                ],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
    )
    assert sorted(e.replacement for e in plan.edits) == ["false", "true"]


def test_rustc_mut_suggestion_is_applied_once_per_binding():
    from rustconv.crate_repair import RULE_MUT_BINDING

    src = b"fn f(x: u32) {\n    x = 1;\n    x = 2;\n}\n"
    at = src.index(b"x: u32")
    child = {
        "message": "consider making this binding mutable",
        "spans": [
            {
                **_span("src/a.rs", at, at),
                "suggested_replacement": "mut ",
                "suggestion_applicability": "MachineApplicable",
            }
        ],
        "children": [],
    }
    diags = [
        {
            **_diag("cannot assign to immutable argument `x`", code="E0384", spans=[]),
            "children": [child],
        }
        for _ in range(2)
    ]
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_MUT_BINDING]
    )
    assert [(e.byte_start, e.replacement) for e in plan.edits] == [(at, "mut ")]


def test_rustc_mut_suggestion_inside_a_const_pointer_type_is_refused():
    """E0596 behind `*const T` suggests `mut ` after the `*`: `*mut const T` does not parse."""
    from rustconv.crate_repair import RULE_MUT_BINDING

    src = b"unsafe fn f(p: *const S) {\n    g(&mut (*p).x);\n}\n"
    at = src.index(b"const S")
    child = {
        "message": "consider changing this to be a mutable pointer",
        "spans": [
            {
                **_span("src/a.rs", at, at),
                "suggested_replacement": "mut ",
                "suggestion_applicability": "MachineApplicable",
            }
        ],
        "children": [],
    }
    diag = {
        **_diag("cannot borrow `(*p).x` as mutable", code="E0596", spans=[]),
        "children": [child],
    }
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_MUT_BINDING]
    )
    assert not plan.edits


def test_an_anon_union_struct_literal_becomes_zeroed_plus_stores():
    from rustconv.crate_repair import RULE_ANON_UNION

    src = b"unsafe fn f() {\n    let mut io: IO_STATUS_BLOCK = IO_STATUS_BLOCK { Status: 0, Information };\n}\n"
    at = src.index(b"Status:")
    diag = _diag(
        "struct `ntdll_sys::nt::_IO_STATUS_BLOCK` has no field named `Status`",
        code="E0560",
        spans=[_span("src/a.rs", at, at + 6, is_primary=True, line=2)],
    )
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_ANON_UNION],
        anon_unions={("_IO_STATUS_BLOCK", "Status"): "__bindgen_anon_1.Status"},
    )
    assert [e.replacement for e in plan.edits] == [
        "{ let mut __lit: IO_STATUS_BLOCK = core::mem::zeroed(); "
        "__lit.__bindgen_anon_1.Status = 0; __lit.Information = Information; __lit }"
    ]
    # functional update is not ours to expand
    src2 = src.replace(b"Information }", b"..base }")
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src2}),
        target="amd64",
        rules=[RULE_ANON_UNION],
        anon_unions={("_IO_STATUS_BLOCK", "Status"): "__bindgen_anon_1.Status"},
    )
    assert not plan.edits


def test_a_bool_from_a_macro_is_cast_at_the_invocation():
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f() {\n    p.Recognized = IsRecognizedPartition!(t);\n}\n"
    call = b"IsRecognizedPartition!(t)"
    at = src.index(call)
    inner = _span(
        "/rustc/core/src/macros/mod.rs",
        10,
        20,
        is_primary=True,
        label="expected `u8`, found `bool`",
    )
    inner["expansion"] = {
        "span": _span("src/a.rs", at, at + len(call), line=2),
        "macro_decl_name": "matches!",
    }
    diag = _diag("mismatched types", code="E0308", spans=[inner])
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
    )
    assert [(e.file_name, e.replacement) for e in plan.edits] == [
        ("src/a.rs", "(IsRecognizedPartition!(t)) as u8")
    ]


def test_a_widening_is_inferred_and_a_narrowing_is_not():
    from rustconv.crate_repair import RULE_INFER_WIDEN

    src = b"fn f() {\n    if io.Information == FILE_CREATED {}\n    let n: u16 = big;\n}\n"
    widen = _mismatch(src, b"FILE_CREATED", "u64", "u32")
    narrow = _mismatch(src, b"big", "u16", "u32")
    plan = propose_edits(
        [widen, narrow], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_INFER_WIDEN]
    )
    assert [e.replacement for e in plan.edits] == ["(FILE_CREATED) as _"]


def test_truthiness_fixes_our_macro_body_and_never_stacks():
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"macro_rules! M { ($c:expr) => { isalnum($c) || $c == 1 }; }\nfn f() {\n    if ((M!(x)) != 0) {}\n}\n"
    inner_at = src.index(b"isalnum($c)")
    inner = _span(
        "src/a.rs",
        inner_at,
        inner_at + len(b"isalnum($c)"),
        is_primary=True,
        label="expected `bool`, found `i32`",
    )
    call = b"((M!(x)) != 0)"
    at = src.index(call)
    inner["expansion"] = {"span": _span("src/a.rs", at, at + len(call)), "macro_decl_name": "M!"}
    wrapped = _mismatch(src, call, "bool", "i32")
    plan = propose_edits(
        [_diag("mismatched types", code="E0308", spans=[inner]), wrapped],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_C_TRUTHINESS],
    )
    # the macro body is fixed in place; the already-converted call site is left alone
    assert [e.replacement for e in plan.edits] == ["((isalnum($c)) != 0)"]


def test_truthiness_converts_at_the_call_when_the_macro_body_is_the_whole_value():
    # cmd's `_istspace!` is `iswctype(..)`: an int used as a number at most sites and as a
    # condition at one. `!= 0` written into the body broke the numeric uses (+45 errors).
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"macro_rules! S { ($c:expr) => { iswctype($c, 8) }; }\nfn f() {\n    if S!(x) {}\n}\n"
    body_at = src.index(b"iswctype($c, 8)")
    body = _span(
        "src/a.rs",
        body_at,
        body_at + len(b"iswctype($c, 8)"),
        is_primary=True,
        label="expected `bool`, found `i32`",
    )
    call_at = src.index(b"S!(x)")
    body["expansion"] = {
        "span": _span("src/a.rs", call_at, call_at + len(b"S!(x)")),
        "macro_decl_name": "S!",
    }
    plan = propose_edits(
        [_diag("mismatched types", code="E0308", spans=[body])],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_C_TRUTHINESS],
    )
    assert [(e.byte_start, e.replacement) for e in plan.edits] == [(call_at, "((S!(x)) != 0)")]


def test_an_edit_outside_the_repaired_crate_is_refused(tmp_path):
    # rustc points INTO a shared crate's macro body when the misuse is at the call site; the
    # truthiness rule once rewrote win32macros-rust to suit setuplib.
    (tmp_path / "mine" / "src").mkdir(parents=True)
    (tmp_path / "shared" / "src").mkdir(parents=True)
    (tmp_path / "shared" / "src" / "lib.rs").write_text("let x = a;\n")
    edit = Edit("shared/src/lib.rs", 8, 9, "b", RULE_NUMERIC_CAST, "auth", original="a")
    applied, _, failed = apply_edits([edit], tmp_path, within=tmp_path / "mine")
    assert applied == [] and failed[0].reason == "outside_crate"
    assert (tmp_path / "shared" / "src" / "lib.rs").read_text() == "let x = a;\n"


def _one_site(src: str, needle: str, message: str, code: str, nth: int = 0):
    at = -1
    for _ in range(nth + 1):
        at = src.index(needle, at + 1)
    diag = _diag(message, code=code, spans=[_span("a.rs", at, at + len(needle), is_primary=True)])
    plan = propose_edits([diag], {"a.rs": src.encode()}.get, target="x86_64-pc-windows-gnu")
    out = src.encode()
    for edit in sorted(plan.edits, key=lambda e: -e.byte_start):
        out = out[: edit.byte_start] + edit.replacement.encode() + out[edit.byte_end :]
    return plan, out.decode()


def test_option_fn_is_null_becomes_is_none():
    src = "fn f(d: &D) { if !d.ErrorRoutine.is_null() { g(); } }\n"
    _, out = _one_site(
        src,
        "is_null",
        "no method named `is_null` found for enum `Option<T>` in the current scope",
        "E0599",
    )
    assert "!d.ErrorRoutine.is_none()" in out


def test_a_local_shadowing_a_constant_is_renamed_for_its_block():
    src = (
        "fn f(p: *mut S) {\n"
        "    let a = AdapterType;\n"
        "    {\n"
        "        let mut AdapterType: ADAPTER_TYPE = AdapterTypeMax;\n"
        "        (*p).AdapterType = AdapterType;\n"
        "        let s = S { AdapterType: AdapterType, b: E::AdapterType };\n"
        "        g(AdapterType);\n"
        "    }\n"
        "    h(AdapterType);\n"
        "}\n"
    )
    _, out = _one_site(src, "AdapterType", "let bindings cannot shadow constants", "E0530", nth=1)
    assert "let a = AdapterType;" in out
    assert "let mut AdapterType_local: ADAPTER_TYPE = AdapterTypeMax;" in out
    assert "(*p).AdapterType = AdapterType_local;" in out
    assert "S { AdapterType: AdapterType_local, b: E::AdapterType }" in out
    assert "g(AdapterType_local);" in out and "h(AdapterType);" in out


def test_a_fresh_name_used_in_ANOTHER_function_does_not_block_the_rename():
    # devmgr: a hand-banked InsertIntoTreeView's `DeviceNode_local` blocked the rename of
    # RefreshDeviceList's `DeviceNode` file-wide -- E0530 left standing on every replay.
    src = (
        "fn other() {\n    let DeviceNode_local = 1;\n}\n"
        "fn f() {\n    let mut DeviceNode: u32 = 0;\n    g(DeviceNode);\n}\n"
    )
    _, out = _one_site(src, "DeviceNode", "let bindings cannot shadow constants", "E0530", nth=1)
    assert "let mut DeviceNode_local: u32 = 0;\n    g(DeviceNode_local);" in out
    # Inside the block, the fresh name taken still declines (renaming would merge two locals).
    clash = "fn f() {\n    let DeviceNode_local = 1;\n    let mut DeviceNode: u32 = 0;\n}\n"
    _, out = _one_site(clash, "DeviceNode", "let bindings cannot shadow constants", "E0530", nth=1)
    assert out == clash


def test_a_local_shadowing_a_glob_static_is_renamed_too():
    # taskmgr's PerfDataGetSessionId: `ULONG SessionId;` vs ntdll-sys's `static mut SessionId`.
    src = (
        "fn f(i: u32) -> u32 {\n    let mut SessionId: ULONG = 0;\n"
        "    SessionId = (*p.add(i as usize)).SessionId;\n    return SessionId;\n}\n"
    )
    _, out = _one_site(src, "SessionId", "let bindings cannot shadow statics", "E0530", nth=0)
    assert "let mut SessionId_local: ULONG = 0;" in out
    assert "SessionId_local = (*p.add(i as usize)).SessionId;" in out
    assert "return SessionId_local;" in out


def test_a_parameter_shadowing_a_static_is_renamed_for_the_body():
    # autochk's OpenKeyboard(KeyboardHandle: PHANDLE) beside `static mut KeyboardHandle`.
    src = (
        "static mut KeyboardHandle: HANDLE = NULL;\n"
        "fn g() { use_it(KeyboardHandle); }\n"
        "unsafe fn OpenKeyboard(KeyboardHandle: PHANDLE) -> NTSTATUS {\n"
        "    NtOpenFile(KeyboardHandle, 0);\n    (*s).KeyboardHandle = 1;\n    0\n}\n"
        "fn h() { use_it(KeyboardHandle); }\n"
    )
    _, out = _one_site(
        src, "KeyboardHandle", "function parameters cannot shadow statics", "E0530", nth=2
    )
    assert "fn OpenKeyboard(KeyboardHandle_local: PHANDLE)" in out
    assert "NtOpenFile(KeyboardHandle_local, 0);" in out
    assert "(*s).KeyboardHandle = 1;" in out
    assert out.count("use_it(KeyboardHandle);") == 2


def test_a_c2rust_anonymous_type_in_a_null_turbofish_is_dropped():
    # format's FormatExCallback: `PTEXTOUTPUT output = NULL` via c2rust's anchor.
    src = "fn f() {\n    let mut output: PTEXTOUTPUT = core::ptr::null_mut::<C2RustUnnamed_11>();\n}\n"
    _, out = _one_site(
        src, "C2RustUnnamed_11", "cannot find type `C2RustUnnamed_11` in this scope", "E0412"
    )
    assert "let mut output: PTEXTOUTPUT = core::ptr::null_mut();" in out


def test_sizeof_of_a_constant_is_the_size_of_its_value():
    src = "fn f() -> bool { n < core::mem::size_of::<UNICODE_NULL>() as u16 }\n"
    _, out = _one_site(src, "UNICODE_NULL", "constant provided when a type was expected", "E0747")
    assert "n < core::mem::size_of_val(&UNICODE_NULL) as u16" in out


def test_sizeof_of_a_packed_field_never_forms_a_reference():
    src = "fn f(p: *mut D) -> usize { core::mem::size_of_val(&(*p).Dir) / 2 }\n"
    _, out = _one_site(src, "(*p).Dir", "reference to packed field is unaligned", "E0793")
    assert "pointee_size(core::ptr::addr_of!((*p).Dir)) } / 2" in out
    assert "size_of_val" not in out


def test_countof_of_a_packed_field_counts_a_copy():
    """stobject: `_countof!(nim.szTip)` on i386's packed NOTIFYICONDATA borrows the field."""
    src = "fn f(nim: N) -> u32 { (_countof!(nim.szTip)) as _ }\n"
    _, out = _one_site(src, "nim.szTip", "reference to packed field is unaligned", "E0793")
    assert "(_countof!({ nim.szTip })) as _" in out


def test_a_function_cast_to_a_fn_pointer_is_left_to_coerce():
    src = (
        'static T: [S; 1] = [S { F: Some(\n    VfatFormat\n        as unsafe extern "C" fn(\n'
        "            PUNICODE_STRING,\n        ) -> BOOLEAN,\n) }];\n"
    )
    start = src.index("VfatFormat")
    end = src.index(") -> BOOLEAN,") + len(") -> BOOLEAN")
    msg = (
        'non-primitive cast: `unsafe extern "system" fn(*mut _UNICODE_STRING) -> u8 '
        '{prelude::VfatFormat}` as `unsafe extern "C" fn(*mut _UNICODE_STRING) -> u8`'
    )
    diag = _diag(msg, code="E0605", spans=[_span("a.rs", start, end, is_primary=True)])
    plan = propose_edits([diag], {"a.rs": src.encode()}.get, target="i686-pc-windows-gnu")
    (edit,) = plan.edits
    out = src[: edit.byte_start] + edit.replacement + src[edit.byte_end :]
    assert "Some(\n    VfatFormat,\n) }" in out


def _apply_plan(src: str, diag: dict, target: str = "x86_64-pc-windows-gnu") -> str:
    plan = propose_edits([diag], {"a.rs": src.encode()}.get, target=target)
    out = src.encode()
    for edit in sorted(plan.edits, key=lambda e: -e.byte_start):
        out = out[: edit.byte_start] + edit.replacement.encode() + out[edit.byte_end :]
    return out.decode()


def test_a_narrow_variadic_argument_takes_rustcs_promotion():
    src = "fn f(p: *mut P) { DbgPrint(fmt, (*p).PartitionType); }\n"
    at = src.index("(*p).PartitionType")
    end = at + len("(*p).PartitionType")
    child = {
        "message": "cast the value to `c_uint`",
        "level": "help",
        "spans": [
            _span("a.rs", end, end, replacement=" as c_uint", applicability="MachineApplicable")
        ],
        "children": [],
    }
    diag = _diag(
        "can't pass `u8` to variadic function",
        code="E0617",
        spans=[_span("a.rs", at, end, is_primary=True)],
        children=[child],
    )
    assert "(*p).PartitionType as core::ffi::c_uint);" in _apply_plan(src, diag)


def test_a_c_local_static_with_a_pointer_becomes_static_mut():
    src = "fn f() {\n    static DeviceFloppy: _UNICODE_STRING = X;\n}\n"
    at = src.index("_UNICODE_STRING")
    diag = _diag(
        "`*mut u16` cannot be shared between threads safely",
        code="E0277",
        spans=[_span("a.rs", at, at + len("_UNICODE_STRING"), is_primary=True)],
        children=[
            {
                "message": "shared static variables must have a type that implements `Sync`",
                "level": "note",
                "spans": [],
                "children": [],
            }
        ],
    )
    assert "    static mut DeviceFloppy: _UNICODE_STRING = X;" in _apply_plan(src, diag)


def test_pointer_double_negation_is_a_null_test():
    src = "fn f() { Success = !!FindSubStrI(a, b); }\n"
    at = src.index("!FindSubStrI")
    end = src.index(";")
    diag = _diag(
        "cannot apply unary operator `!` to type `*const u16`",
        code="E0600",
        spans=[_span("a.rs", at, end, is_primary=True)],
    )
    assert "Success = (!(FindSubStrI(a, b)).is_null());" in _apply_plan(src, diag)


def test_default_on_a_union_struct_is_zeroed():
    src = "fn f() { let mut q: Q = Default::default(); }\n"
    at = src.index("Default::default()")
    diag = _diag(
        "the trait bound `Q: Default` is not satisfied",
        code="E0277",
        spans=[
            _span(
                "a.rs",
                at,
                at + len("Default::default()"),
                is_primary=True,
                label="the trait `Default` is not implemented for `Q`",
            )
        ],
    )
    assert "let mut q: Q = core::mem::zeroed();" in _apply_plan(src, diag)


def test_a_field_through_a_raw_pointer_is_dereferenced():
    for src, want in (
        (
            "fn f() { x = (*DiskEntry).LayoutBuffer.PartitionEntry.as_mut_ptr(); }\n",
            "x = (*(*DiskEntry).LayoutBuffer).PartitionEntry.as_mut_ptr();",
        ),
        (
            "fn f() { if CONTAINING_RECORD!(cur, DISKENTRY, ListEntry).DiskNumber >= n {} }\n",
            "if (*CONTAINING_RECORD!(cur, DISKENTRY, ListEntry)).DiskNumber >= n {}",
        ),
    ):
        field = "PartitionEntry" if "PartitionEntry" in src else "DiskNumber"
        at = src.index(field)
        diag = _diag(
            f"no field `{field}` on type `*mut _T`",
            code="E0609",
            spans=[_span("a.rs", at, at + len(field), is_primary=True)],
        )
        assert want in _apply_plan(src, diag)


def test_an_unsigned_negative_literal_wraps_like_c():
    src = "fn f() { if Count1 == (-1) as ULONG {} }\n"
    at = src.index("(-1)")
    diag = _diag(
        "cannot apply unary operator `-` to type `u32`",
        code="E0600",
        spans=[_span("a.rs", at, at + 4, is_primary=True)],
    )
    assert "if Count1 == (1 as u32).wrapping_neg() as ULONG {}" in _apply_plan(src, diag)


def test_an_option_fn_passed_as_a_pointer_maps_none_to_null():
    src = "fn f() { g(Callback as *mut core::ffi::c_void); }\n"
    at = src.index("Callback")
    end = src.index(");")
    diag = _diag(
        'non-primitive cast: `Option<unsafe extern "system" fn(u32) -> u8>` as `*mut c_void`',
        code="E0605",
        spans=[_span("a.rs", at, end, is_primary=True)],
    )
    out = _apply_plan(src, diag)
    assert "g((Callback).map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void));" in out


def test_a_function_into_an_option_fn_slot_is_some():
    src = "fn f() { EnumerateBootStoreEntries(h, EnumerateInstallations, d); }\n"
    lo = src.index("EnumerateInstallations")
    hi = lo + len("EnumerateInstallations")
    child = {
        "message": "try wrapping the expression in `core::prelude::v1::Some`",
        "level": "help",
        "spans": [
            _span(
                "a.rs",
                lo,
                lo,
                replacement="core::prelude::v1::Some(",
                applicability="MaybeIncorrect",
            ),
            _span("a.rs", hi, hi, replacement=")", applicability="MaybeIncorrect"),
        ],
        "children": [],
    }
    note = {
        "message": "expected `Option<...>`, found fn item",
        "level": "note",
        "spans": [],
        "children": [],
    }
    diag = _diag(
        "mismatched types",
        code="E0308",
        spans=[_span("a.rs", lo, hi, is_primary=True)],
        children=[note, child],
    )
    assert "EnumerateBootStoreEntries(h, Some(EnumerateInstallations), d);" in _apply_plan(
        src, diag
    )


def test_a_cast_followed_by_less_than_is_parenthesized():
    from rustconv.crate_repair import _guard_cast_before_lt as g

    assert g("(a - b) as i32", b" < h") == "((a - b) as i32)"
    assert g("(a - b) as i32", b" == h") == "(a - b) as i32"
    assert g(" as i32", b" < h") == " as i32"


def test_a_c_literal_into_a_mut_pointer_parameter_casts_mut():
    from rustconv.crate_repair import RULE_LITERAL_MUT, _Ctx, _literal_mut_rule

    src = b"HasPrefix(s, RUSTCONV_WSTR_AB12.as_ptr(), &mut x);\n"
    lo = src.index(b"RUSTCONV")
    hi = src.index(b", &mut")
    diag = {
        "code": {"code": "E0308"},
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": hi,
                "line_start": 1,
                "column_start": lo + 1,
                "label": "types differ in mutability",
            }
        ],
        "children": [
            {"message": "expected raw pointer `*mut u16`\nfound raw pointer `*const u16`"}
        ],
    }
    edits, _, handled = _literal_mut_rule(diag, lambda f: src, _Ctx(target="i386", width=32))
    assert handled and edits[0].rule == RULE_LITERAL_MUT
    assert edits[0].replacement == "RUSTCONV_WSTR_AB12.as_ptr().cast_mut()"


def test_a_handle_out_parameter_takes_the_address_raw_and_casts():
    """menuband: `IUnknown_GetWindow(p, &mut parent)` with `parent: *mut c_void` against the
    header's `*mut *mut HWND__`. A pointer to a pointer is the same layout whatever the
    inner pointee; a reference to a STRUCT of another name is not this rule's."""
    from rustconv.crate_repair import _Ctx, _ref_to_void_pointer

    src = b"F(&mut parent, &mut ps);\n"
    span = {"file_name": "m.rs", "byte_start": 2, "byte_end": 13, "line_start": 1}
    edit = _ref_to_void_pointer(
        span, "*mut *mut HWND__", "&mut *mut c_void", lambda f: src, _Ctx(target="i386", width=32)
    )
    assert edit is not None and edit.replacement == "(&raw mut parent).cast()"
    span2 = {"file_name": "m.rs", "byte_start": 15, "byte_end": 22, "line_start": 1}
    assert (
        _ref_to_void_pointer(
            span2,
            "*mut tagPAINTSTRUCT",
            "&mut PAINTSTRUCT",
            lambda f: src,
            _Ctx(target="i386", width=32),
        )
        is None
    )


def test_a_const_cast_into_a_mut_pointer_parameter_is_respelled_mut():
    """cdrom: `StringsAreMatched(v as *const i8, ..)` against `PCHAR`; a C cast to the
    parameter's type. A cast inside a macro body is left alone."""
    from rustconv.crate_repair import _Ctx, _literal_mut_rule

    src = b"F(v as *const i8, &raw const cdb as *const core::ffi::c_void, &c as *const CDB);\n"
    out = []
    for piece in (
        b"v as *const i8",
        b"&raw const cdb as *const core::ffi::c_void",
        b"&c as *const CDB",
    ):
        lo = src.index(piece)
        diag = {
            "code": {"code": "E0308"},
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + len(piece),
                    "line_start": 1,
                    "column_start": lo + 1,
                    "label": "types differ in mutability",
                }
            ],
            "children": [
                {"message": "expected raw pointer `*mut i8`\nfound raw pointer `*const i8`"}
            ],
        }
        edits, _, handled = _literal_mut_rule(diag, lambda f: src, _Ctx(target="i386", width=32))
        assert handled
        out.append(edits[0].replacement)
    # `&c as *mut CDB` would be E0606: a shared reference goes through its `*const`.
    assert out == [
        "v as *mut i8",
        "&raw const cdb as *mut core::ffi::c_void",
        "(&c as *const CDB).cast_mut()",
    ]


def test_a_shared_address_of_into_a_mut_pointer_parameter_is_raw_mut():
    """atapi: `AtaDevHasFlushCache(&(*DevExt).IdentifyDeviceData)` against a `*mut` param."""
    from rustconv.crate_repair import _Ctx, _literal_mut_rule

    src = b"F(&(*D).Id, &mut y, &raw mut z);\n"

    def diag(needle: bytes) -> dict:
        lo = src.index(needle)
        return {
            "code": {"code": "E0308"},
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + len(needle),
                    "line_start": 1,
                    "column_start": lo + 1,
                    "label": "types differ in mutability",
                }
            ],
            "children": [{"message": "expected raw pointer `*mut ID`\nfound reference `&ID`"}],
        }

    ctx = _Ctx(target="amd64", width=64)
    edits, _, handled = _literal_mut_rule(diag(b"&(*D).Id"), lambda f: src, ctx)
    assert handled and [e.replacement for e in edits] == ["&raw mut (*D).Id"]
    # Already mutable spellings are not this shape and are left alone.
    for needle in (b"&mut y", b"&raw mut z"):
        assert _literal_mut_rule(diag(needle), lambda f: src, ctx)[0] == []


def test_a_constant_that_fits_is_cast_to_the_type_its_use_wants():
    """atapi: `(*Device).QueueFlags & QUEUE_FLAG_FROZEN_POWER` -- LONG & a u32 bindgen const."""
    from rustconv.crate_repair import RULE_CONST_OPERAND

    src = b"fn f(q: i32) -> bool {\n    q & FLAG == 0 && q & BIG == 0\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"FLAG", "i32", "u32"), _mismatch(src, b"BIG", "i32", "u32")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_CONST_OPERAND],
        constants={"FLAG": 0x20, "BIG": 0x8000_0000},
    )
    # 0x80000000 does not fit i32: that one is a promotion question, left alone.
    assert [e.replacement for e in plan.edits] == ["(FLAG as i32)"]
    # An arm is a pattern: a cast there does not parse (the scrutinee rule answers it).
    arm = b"fn f(q: i32) {\n    match q {\n        FLAG => {}\n        _ => {}\n    }\n}\n"
    plan = propose_edits(
        [_mismatch(arm, b"FLAG", "i32", "u32")],
        _reader({"src/a.rs": arm}),
        target="amd64",
        rules=[RULE_CONST_OPERAND],
        constants={"FLAG": 0x20},
    )
    assert not plan.edits


def test_crate_constants_with_two_values_are_not_an_authority(tmp_path):
    from rustconv.crate_repair import local_constants

    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "types_i386.rs").write_text(
        "pub const A: u32 = 0x20;\npub const W: u32 = 4;\n"
    )
    (tmp_path / "src" / "types_amd64.rs").write_text(
        "pub const A: u32 = 32;\npub const W: u32 = 8;\n"
    )
    assert local_constants(tmp_path) == {"A": 32}


def test_an_address_of_where_void_pointer_is_wanted_is_a_raw_cast():
    from rustconv.crate_repair import RULE_POINTER_CAST

    src = b"fn f() {\n    KeWait(&mut Event, 0);\n    Q(&mut (*D).Ev);\n    R(&Shared);\n}\n"
    plan = propose_edits(
        [
            _mismatch(src, b"&mut Event", "*mut c_void", "&mut _KEVENT"),
            _mismatch(src, b"&mut (*D).Ev", "*mut core::ffi::c_void", "&mut _KEVENT"),
            _mismatch(src, b"&Shared", "*mut c_void", "&_KEVENT"),  # mutability: not this rule
        ],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "(&raw mut (*D).Ev).cast()",
        "(&raw mut Event).cast()",
    ]


def test_a_shared_macro_body_is_never_edited_its_call_site_is_cast():
    """atapi: `EntrySize = ALIGN_UP!(..)` -- win32macros' body is `usize`, the C stores ULONG."""
    from rustconv.crate_repair import RULE_NUMERIC_CAST

    shared = b"macro_rules! A { ($x:expr) => { ($x as usize) }; }\n"
    mine = b"fn f() {\n    let e: u32 = A!(3);\n}\n"
    body = shared.index(b"($x as usize)")
    inner = _span(
        "win32macros-rust/src/lib.rs",
        body,
        body + len(b"($x as usize)"),
        is_primary=True,
        label="expected `u32`, found `usize`",
    )
    call = mine.index(b"A!(3)")
    inner["expansion"] = {
        "span": _span("atapi-rust/src/m.rs", call, call + len(b"A!(3)")),
        "macro_decl_name": "A!",
    }
    plan = propose_edits(
        [_diag("mismatched types", code="E0308", spans=[inner])],
        _reader({"win32macros-rust/src/lib.rs": shared, "atapi-rust/src/m.rs": mine}),
        target="amd64",
        rules=[RULE_NUMERIC_CAST],
        own_prefix="atapi-rust/",
    )
    assert [(e.file_name, e.replacement) for e in plan.edits] == [
        ("atapi-rust/src/m.rs", "(A!(3)) as u32")
    ]


def test_a_function_as_a_void_pointer_and_zero_as_a_null_pointer():
    from rustconv.crate_repair import RULE_POINTER_CAST

    src = b"fn f() {\n    Rel(&mut L, Dpc);\n    if (*P).Thread != 0 {}\n    g(1);\n}\n"

    def site(needle: bytes, label: str) -> dict:
        at = src.index(needle)
        return _diag(
            "mismatched types",
            code="E0308",
            spans=[_span("src/a.rs", at, at + len(needle), is_primary=True, label=label)],
        )

    plan = propose_edits(
        [
            site(b"Dpc", "expected `*mut c_void`, found fn item"),
            site(b"0", "expected `*mut _KTHREAD`, found `usize`"),
            site(b"1", "expected `*mut _KTHREAD`, found `i32`"),  # not C's null constant
        ],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "(Dpc as *mut core::ffi::c_void)",
        "core::ptr::null_mut()",
    ]


def test_addr_of_where_the_callee_takes_mut_becomes_addr_of_mut():
    from rustconv.crate_repair import _Ctx, _literal_mut_rule

    src = b"PsCreate(core::ptr::addr_of!(Oa), 0);\n"
    lo, hi = 9, src.index(b", 0")
    diag = {
        "code": {"code": "E0308"},
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": hi,
                "line_start": 1,
                "column_start": lo + 1,
                "label": "types differ in mutability",
            }
        ],
        "children": [{"message": "expected raw pointer `*mut OA`\nfound raw pointer `*const OA`"}],
    }
    edits, _, _ = _literal_mut_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert [e.replacement for e in edits] == ["core::ptr::addr_of_mut!(Oa)"]
    # A C local's immutable `let` gets its `mut` in the same pass.
    pre = b"let Oa: OA = make();\n"
    diag["spans"][0]["byte_start"] += len(pre)
    diag["spans"][0]["byte_end"] += len(pre)
    edits, _, _ = _literal_mut_rule(diag, lambda f: pre + src, _Ctx(target="amd64", width=64))
    assert sorted(e.replacement for e in edits) == ["core::ptr::addr_of_mut!(Oa)", "let mut Oa"]


def test_truthiness_converts_our_macro_bodys_comparison_into_a_boolean_byte():
    """atapi.h IS_ATAPI: `((f & ATAPI) != 0)` returned into a BOOLEAN."""
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f() -> u8 {\n    ((x & 4) != 0)\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"((x & 4) != 0)", "u8", "bool")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_C_TRUTHINESS],
    )
    assert [e.replacement for e in plan.edits] == ["(((x & 4) != 0)) as u8"]


def test_one_c_struct_under_two_rust_paths_is_a_pointer_cast():
    """atapi: the island's full `_SCSI_REQUEST_BLOCK` vs the ddk's opaque one, and
    ntkrnl-sys's hand `SLIST_HEADER` vs bindgen's `_SLIST_HEADER`."""
    from rustconv.crate_repair import RULE_POINTER_CAST

    src = b"fn f() {\n    S.Srb = Srb0;\n    Push(&mut Head, e);\n    g(Other);\n}\n"
    ddk_srb = "ntkrnl_sys::ddk::_SCSI_REQUEST_BLOCK"
    plan = propose_edits(
        [
            _mismatch(src, b"Srb0", ddk_srb, "types_arch::_SCSI_REQUEST_BLOCK"),
            _mismatch(
                src,
                b"&mut Head",
                "*mut ntkrnl_sys::SLIST_HEADER",
                "&mut ntkrnl_sys::ddk::_SLIST_HEADER",
            ),
            _mismatch(src, b"Other", "ntkrnl_sys::ddk::_KEVENT", "types_arch::_KTIMER"),
        ],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_POINTER_CAST],
    )
    assert sorted(e.replacement for e in plan.edits) == ["(&raw mut Head).cast()", "(Srb0).cast()"]


_ADDR_ISLAND = b"""\
pub struct _DEVICE {
    pub Addr: ADDR,
}
pub union _ADDR {
    pub __bindgen_anon_1: _ADDR__bindgen_ty_1,
    pub AsULONG: ULONG,
}
pub struct _ADDR__bindgen_ty_1 {
    pub Lun: UCHAR,
}
pub type ADDR = _ADDR;
"""


def test_a_raw_pointer_autoref_through_an_island_deref_names_the_anonymous_member():
    # atapi: `(*DevExt).Device.AtaScsiAddress.Lun` read Lun through the island's
    # `impl Deref for _ATA_SCSI_ADDRESS` -- deny-by-default dangerous_implicit_autorefs.
    from rustconv.crate_repair import harvest_field_types

    src = b"pub unsafe fn f(d: *mut _DEVICE) -> u8 {\n    (*d).Addr.Lun\n}\n"
    start = src.index(b"(*d)")
    cut = src.index(b".Lun")
    diag = _diag(
        "implicit autoref creates a reference to the dereference of a raw pointer",
        code="dangerous_implicit_autorefs",
        spans=[_span("src/a.rs", start, cut + 4, is_primary=True, line=2)],
        children=[
            {
                "message": "try using a raw pointer method instead",
                "level": "help",
                "spans": [
                    _span("src/a.rs", start, start, replacement="(&"),
                    _span("src/a.rs", cut, cut, replacement=")"),
                ],
                "children": [],
            }
        ],
    )
    sources = {"types_i386.rs": _ADDR_ISLAND}
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions(sources),
        field_types=harvest_field_types(sources),
    )
    assert [e.replacement for e in plan.edits] == ["__bindgen_anon_1.Lun"]
    assert plan.edits[0].original == "Lun"


_KSDATAFORMAT_ISLAND = (
    b"#[repr(C)]\npub union KSDATAFORMAT {\n    pub __bindgen_anon_1: KSDATAFORMAT__bindgen_ty_1,\n"
    b"    pub Alignment: LONGLONG,\n}\n"
    b"#[repr(C)]\npub struct KSDATAFORMAT__bindgen_ty_1 {\n    pub FormatSize: ULONG,\n"
    b"    pub MajorFormat: GUID,\n}\n"
    b"#[repr(C, packed)]\npub struct KSDATAFORMAT_WAVEFORMATEX {\n"
    b"    pub DataFormat: KSDATAFORMAT,\n    pub WaveFormatEx: WAVEFORMATEX,\n}\n"
)


def test_a_raw_pointer_to_the_union_itself_takes_its_type_from_the_lints_label():
    # mmixer: `(*DataRange).MajorFormat` with `DataRange: PKSDATARANGE`. There is no `.owner`
    # field to look up; the lint's secondary label names the pointer's type instead.
    from rustconv.crate_repair import harvest_field_types

    src = b"pub unsafe fn f(r: *mut KSDATAFORMAT) -> ULONG {\n    (*r).FormatSize\n}\n"
    start = src.index(b"(*r)")
    cut = src.index(b".FormatSize")
    diag = _diag(
        "implicit autoref creates a reference to the dereference of a raw pointer",
        code="dangerous_implicit_autorefs",
        spans=[
            _span("src/a.rs", start, cut + len(b".FormatSize"), is_primary=True, line=2),
            _span(
                "src/a.rs",
                start + 2,
                start + 3,
                label="this raw pointer has type `*mut types_arch::KSDATAFORMAT`",
            ),
        ],
        children=[
            {
                "message": "try using a raw pointer method instead",
                "level": "help",
                "spans": [
                    _span("src/a.rs", start, start, replacement="(&"),
                    _span("src/a.rs", cut, cut, replacement=")"),
                ],
                "children": [],
            }
        ],
    )
    sources = {"types_amd64.rs": _KSDATAFORMAT_ISLAND}
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_ANON_UNION],
        anon_unions=harvest_anon_unions(sources),
        field_types=harvest_field_types(sources),
    )
    assert [e.replacement for e in plan.edits] == ["__bindgen_anon_1.FormatSize"]


def test_a_union_in_a_packed_struct_is_reached_through_its_member_not_its_deref():
    # sysaudio: `(*MixerFormat).DataFormat.FormatSize = ..` is E0793 -- the island's Deref on
    # the KSDATAFORMAT union borrows a field of the packed KSDATAFORMAT_WAVEFORMATEX.
    from rustconv.crate_repair import RULE_PACKED_FIELD_PTR, harvest_field_types

    src = (
        b"pub unsafe fn f(w: *mut KSDATAFORMAT_WAVEFORMATEX) {\n"
        b"    (*w).DataFormat.FormatSize = 0;\n}\n"
    )
    start = src.index(b"(*w)")
    end = src.index(b".FormatSize")
    diag = _diag(
        "reference to packed field is unaligned",
        code="E0793",
        spans=[_span("src/a.rs", start, end, is_primary=True, line=2)],
    )
    sources = {"types_amd64.rs": _KSDATAFORMAT_ISLAND}
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_PACKED_FIELD_PTR],
        anon_unions=harvest_anon_unions(sources),
        field_types=harvest_field_types(sources),
    )
    assert [(e.original, e.replacement) for e in plan.edits] == [
        ("FormatSize", "__bindgen_anon_1.FormatSize")
    ]


def test_truthiness_converts_a_foreign_macros_argument_not_its_result():
    """`assert!(x as INT)`: rustc blames the argument tokens inside the invocation. Wrapping the
    call's `()` result grew one `!= 0` layer around comctl32's 34 asserts every pass."""
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    src = b"fn f() {\n    assert!(ok as INT);\n}\n"
    call = b"assert!(ok as INT)"
    at = src.index(call)
    arg = src.index(b"ok as INT")
    inner = _span(
        "src/a.rs",
        arg,
        arg + len(b"ok as INT"),
        is_primary=True,
        label="expected `bool`, found `i32`",
    )
    inner["expansion"] = {
        "span": _span("src/a.rs", at, at + len(call), line=2),
        "macro_decl_name": "assert!",
    }
    diag = _diag("mismatched types", code="E0308", spans=[inner])
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
    )
    assert [e.replacement for e in plan.edits] == ["((ok as INT) != 0)"]


def test_truthiness_converts_an_assert_blamed_as_a_whole():
    """rustc 1.92 blames the WHOLE `assert!((c) as i32)` (span == its own expansion site), so
    the argument case above never fires: dsound's mixer grew 115 `)) != false` layers."""
    from rustconv.crate_repair import RULE_C_TRUTHINESS

    for body, want in (
        (b"assert!((a >= b) as i32)", "(a >= b)"),
        (b'debug_assert!(n, "msg")', "((n) != 0)"),
    ):
        src = b"fn f() {\n    " + body + b";\n}\n"
        at = src.index(body)
        whole = _span(
            "src/a.rs", at, at + len(body), is_primary=True, label="expected `bool`, found `i32`"
        )
        whole["expansion"] = {
            "span": _span("src/a.rs", at, at + len(body), line=2),
            "macro_decl_name": body.split(b"!")[0].decode() + "!",
        }
        diag = _diag("mismatched types", code="E0308", spans=[whole])
        plan = propose_edits(
            [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_C_TRUTHINESS]
        )
        assert [e.replacement for e in plan.edits] == [want], body


def test_fn_item_cast_drops_the_cast_off_some_f():
    """ndis: `DriverUnload = Some(MainUnload) as PDRIVER_UNLOAD` -- `as` never converts
    between Option types, even with identical signatures; `Some(f)` coerces by itself."""
    from rustconv.crate_repair import _Ctx, _fn_item_cast_rule

    src = b"    (*d).DriverUnload = Some(MainUnload) as PDRIVER_UNLOAD;\n"
    start = src.index(b"Some(")
    end = src.index(b";")
    diag = {
        "code": {"code": "E0605"},
        "message": (
            'non-primitive cast: `Option<unsafe extern "system" fn(*mut _DRIVER_OBJECT) '
            '{MainUnload}>` as `Option<unsafe extern "system" fn(*mut _DRIVER_OBJECT)>`'
        ),
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": end,
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }
    edits, _, handled = _fn_item_cast_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled and edits[0].replacement == "Some(MainUnload)"


def test_a_function_erased_to_a_unit_pointer_goes_back_into_its_option_slot():
    """portcls's port_wavert: `.GetPropertyHandler = TopologyPropertyHandler as *const () as _`
    -- no `as` turns `*const ()` into an `Option<fn>`; `Some(f)` coerces by itself."""
    from rustconv.crate_repair import _Ctx, _fn_item_cast_rule

    src = b"    __lit.Get = TopologyPropertyHandler as *const () as _;\n"
    start = src.index(b"Topology")
    end = src.index(b";")
    diag = {
        "code": {"code": "E0605"},
        "message": (
            'non-primitive cast: `*const ()` as `Option<unsafe extern "system" fn(*mut _IRP)'
            " -> i32>`"
        ),
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": end,
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }
    edits, _, handled = _fn_item_cast_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled and edits[0].replacement == "Some(TopologyPropertyHandler)"


def _abi_diag(src: bytes, item: bytes) -> dict:
    start = src.index(item, src.index(b">("))
    return {
        "code": {"code": "E0308"},
        "message": "mismatched types",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": start + len(item),
                "is_primary": True,
                "label": 'expected "C" fn, found "system" fn',
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }


def test_transmute_source_abi_takes_the_functions_abi():
    """crypt32: `(AddContextToStoreFunc)CertAddCRLContextToStore` with a `C` source type."""
    from rustconv.crate_repair import _Ctx, _transmute_source_abi_rule

    src = (
        b"    add: ::core::mem::transmute::<\n"
        b'        Option<unsafe extern "C" fn(HCERTSTORE, DWORD) -> BOOL>,\n'
        b"        AddContextToStoreFunc,\n"
        b"    >(Some(\n        CertAddCRLContextToStore,\n    )),\n"
    )
    diag = _abi_diag(src, b"CertAddCRLContextToStore")
    edits, _, handled = _transmute_source_abi_rule(
        diag, lambda f: src, _Ctx(target="i386", width=32)
    )
    assert handled and len(edits) == 1
    e = edits[0]
    assert e.replacement == 'extern "system"'
    out = src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]
    assert b'Option<unsafe extern "system" fn(HCERTSTORE, DWORD) -> BOOL>' in out
    assert b"AddContextToStoreFunc" in out


def test_transmute_source_abi_leaves_a_non_argument_alone():
    """The item must be the transmute's own argument, not something later in the statement."""
    from rustconv.crate_repair import _Ctx, _transmute_source_abi_rule

    src = (
        b'let x = core::mem::transmute::<Option<unsafe extern "C" fn()>, P>(None);'
        b" call(g, CertFoo);\n"
    )
    diag = _abi_diag(src, b"CertFoo")
    edits, _, handled = _transmute_source_abi_rule(
        diag, lambda f: src, _Ctx(target="i386", width=32)
    )
    assert not handled and not edits


def test_c2rust_anon_member_segment_is_deleted():
    """ndis: `Chars\n    .c2rust_unnamed\n    .ReceiveCompleteHandler` -> C's flattened spelling."""
    from rustconv.crate_repair import _c2rust_anon_rule, _Ctx

    src = b"let h = (*b).Chars\n        .c2rust_unnamed\n        .ReceiveCompleteHandler;\n"
    start = src.index(b"c2rust_unnamed")
    diag = {
        "code": {"code": "E0609"},
        "message": "no field `c2rust_unnamed` on type `_NDIS50_PROTOCOL_CHARACTERISTICS`",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": start + len(b"c2rust_unnamed"),
                "is_primary": True,
                "line_start": 2,
                "column_start": 10,
            }
        ],
    }
    edits, _, handled = _c2rust_anon_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled
    e = edits[0]
    out = src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]
    assert b"".join(out.split()) == b"leth=(*b).Chars.ReceiveCompleteHandler;"


def test_a_zero_argument_reported_in_a_child_note_becomes_null():
    """Several bad arguments are one error; each argument's mismatch is a child note."""
    from rustconv.crate_repair import _Ctx, _pointer_cast_rule

    src = b"MessageBox(0, p, q, 0);"
    diag = _diag(
        "arguments to this function are incorrect",
        spans=[_span("src/a.rs", 0, 10, is_primary=True)],
        children=[
            {
                "message": "expected `*mut HWND__`, found `usize`",
                "code": None,
                "level": "note",
                "spans": [_span("src/a.rs", 11, 12, is_primary=True)],
                "children": [],
                "rendered": None,
            }
        ],
    )
    edits, _, handled = _pointer_cast_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled and [(e.byte_start, e.replacement) for e in edits] == [
        (11, "core::ptr::null_mut()")
    ]


def test_a_cpp_reference_argument_is_borrowed():
    """mspaint: `ImageToCanvas(POINT& pt)` called with the POINT itself; a `&mut` wants a
    place, a const reference also binds a temporary, and a call result stays red for `&mut`."""
    from rustconv.crate_repair import _cpp_reference_arg, _Ctx

    src = b"f(pt); g(rc.__base0); h(make());"
    ctx = _Ctx(target="amd64", width=64)
    load = lambda f: src  # noqa: E731

    e = _cpp_reference_arg(_span("a.rs", 2, 4), "&mut tagPOINT", "tagPOINT", load, ctx)
    assert e is not None and e.replacement == "&mut pt"
    e = _cpp_reference_arg(_span("a.rs", 9, 19), "*const tagRECT", "tagRECT", load, ctx)
    assert e is not None and e.replacement == "&rc.__base0"
    assert _cpp_reference_arg(_span("a.rs", 24, 30), "&mut X", "X", load, ctx) is None
    e = _cpp_reference_arg(_span("a.rs", 24, 30), "&X", "X", load, ctx)
    assert e is not None and e.replacement == "&(make())"
    assert _cpp_reference_arg(_span("a.rs", 2, 4), "&mut tagPOINT", "tagRECT", load, ctx) is None


def test_a_method_receiver_is_not_an_argument_position():
    from rustconv.crate_repair import harvest_signatures

    src = b"impl W { pub unsafe fn DefWindowProc(&mut self, msg: UINT, w: WPARAM, l: LPARAM) {} }"
    assert harvest_signatures({"a.rs": src})["DefWindowProc"] == ["UINT", "WPARAM", "LPARAM"]


_WIDE_MATCH_SRC = b"""pub unsafe fn f(wParam: WPARAM) -> i32 {
    match wParam {
        VK_ESCAPE => 1,
        WMSZ_TOP | WMSZ_BOTTOM => 2,
        _ => 0,
    }
}
"""


def test_match_scrutinee_wider_than_arms_converts_the_labels_not_the_scrutinee():
    """mspaint's `match wParam` (u64 on amd64) against u32 VK_*: `wParam as u32` would match
    VK_ESCAPE for 0x1_0000_001B. C converts each label, so each arm becomes a guard with
    `as _`, which needs no cross-target agreement (i386's u32 WPARAM reports nothing)."""
    src = _WIDE_MATCH_SRC
    diags = [
        _arm_diag(arm, "u64", "u32", src=src) for arm in (b"VK_ESCAPE", b"WMSZ_TOP", b"WMSZ_BOTTOM")
    ]
    plan = propose_edits(
        diags,
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_MATCH_SCRUTINEE, RULE_MATCH_ARM_GUARD],
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "__c if __c == VK_ESCAPE as _",
        "__c if __c == WMSZ_TOP as _ || __c == WMSZ_BOTTOM as _",
    ]
    assert not any(e.requires_target_agreement for e in plan.edits)
    assert len(merge_plans({"amd64": plan}).edits) == 2


def test_a_parenthesised_negative_literal_wraps_too():
    src = "fn f() { x.nPosition = (-(1)) as ULONG; }\n"
    at = src.index("-(1)")
    diag = _diag(
        "cannot apply unary operator `-` to type `u32`",
        code="E0600",
        spans=[_span("a.rs", at, at + 4, is_primary=True)],
    )
    assert "x.nPosition = ((1 as u32).wrapping_neg()) as ULONG;" in _apply_plan(src, diag)


def test_a_negated_int_macro_stays_signed():
    """mspaint `(-GRIP_SIZE / 2) as i32`: C's `#define GRIP_SIZE 3` is an int, so the quotient
    is -1. Wrapping in bindgen's u32 would make it 0x7FFF_FFFE."""
    from rustconv.crate_repair import RULE_UNSIGNED_NEGATE

    src = b"fn f() { g((-GRIP_SIZE / 2) as i32); }\n"
    at = src.index(b"-GRIP_SIZE")
    diag = _diag(
        "cannot apply unary operator `-` to type `u32`",
        code="E0600",
        spans=[_span("src/a.rs", at, at + len(b"-GRIP_SIZE"), is_primary=True)],
    )
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_UNSIGNED_NEGATE],
        constants={"GRIP_SIZE": 3},
    )
    assert [e.replacement for e in plan.edits] == ["(-(GRIP_SIZE as i32))"]


def test_a_constant_argument_of_a_compared_call_is_not_a_comparison_operand():
    """`GetKeyState(VK_SHIFT) < 0`: the comparison is the CALL's; VK_SHIFT mismatches the
    parameter. The comparison rule claimed it and declined, so nothing answered."""
    from rustconv.crate_repair import RULE_COMPARISON, RULE_CONST_OPERAND

    src = b"fn f() -> bool {\n    GetKeyState(VK_SHIFT) < 0\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"VK_SHIFT", "i32", "u32")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_COMPARISON, RULE_CONST_OPERAND],
        constants={"VK_SHIFT": 0x10},
    )
    assert [e.replacement for e in plan.edits] == ["(VK_SHIFT as i32)"]


def test_crate_constants_follow_the_public_ntdll_sys_glob(tmp_path):
    from rustconv.crate_repair import local_constants

    crate = tmp_path / "app-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "src" / "types_amd64.rs").write_text(
        "pub use ntdll_sys::nt::*;\npub const OWN: u32 = 1;\n"
    )
    sys_src = tmp_path / "ntdll-sys" / "src"
    sys_src.mkdir(parents=True)
    (sys_src / "bindgen_amd64.rs").write_text(
        "pub const VK_SHIFT: u32 = 16;\npub const OWN: u32 = 9;\npub const W: u32 = 4;\n"
    )
    (sys_src / "bindgen_i386.rs").write_text(
        "pub const VK_SHIFT: u32 = 16;\npub const W: u32 = 8;\n"
    )
    assert local_constants(crate) == {"OWN": 1, "VK_SHIFT": 16}


def test_an_option_fn_cast_to_an_integer_maps_none_to_zero():
    src = 'fn f() { let a = GetProcAddress(h, b"X\\0".as_ptr() as *const i8) as usize; }\n'
    at = src.index("GetProcAddress")
    end = src.index("; }")
    diag = _diag(
        'non-primitive cast: `Option<unsafe extern "system" fn() -> i64>` as `usize`',
        code="E0605",
        spans=[_span("a.rs", at, end, is_primary=True)],
    )
    out = _apply_plan(src, diag)
    assert (
        '(GetProcAddress(h, b"X\\0".as_ptr() as *const i8)).map_or(0, |f| f as usize) as usize'
        in out
    )


def test_logical_not_of_a_pointer_is_a_null_test():
    src = "fn f() { if !w.DoCreate() { g(); } }\n"
    at = src.index("!w")
    end = src.index(" {", at)
    diag = _diag(
        "cannot apply unary operator `!` to type `*mut HWND__`",
        code="E0600",
        spans=[_span("a.rs", at, end, is_primary=True)],
    )
    assert "if (w.DoCreate()).is_null() { g(); }" in _apply_plan(src, diag)


def test_an_integer_literal_where_a_float_is_wanted_is_a_float_literal():
    from rustconv.crate_repair import RULE_FLOAT_LITERAL

    src = b"fn f() { let mut x: f32 = 0; let e = M_PI * 2.0 / 180; }\n"
    at = src.index(b"0;")
    lit = _diag(
        "mismatched types",
        spans=[
            _span("src/a.rs", at, at + 1, is_primary=True, label="expected `f32`, found integer")
        ],
    )
    op = src.index(b"/ 180")
    div = _diag(
        "cannot divide `f64` by `{integer}`",
        code="E0277",
        spans=[_span("src/a.rs", op, op + 1, is_primary=True)],
    )
    plan = propose_edits(
        [lit, div], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_FLOAT_LITERAL]
    )
    assert sorted(e.replacement for e in plan.edits) == ["0.0", "180.0"]


def test_an_address_of_a_place_for_a_cpp_reference_is_the_reference():
    """mspaint: `canvasWindow.GetImageRect(core::ptr::addr_of_mut!(rcImage.__base0))` where
    GetImageRect takes `RECT&`."""
    from rustconv.crate_repair import _cpp_reference_arg, _Ctx

    src = b"f(core::ptr::addr_of_mut!(rc.__base0)); g(addr_of!(pt)); h(p);"
    ctx = _Ctx(target="amd64", width=64)
    load = lambda f: src  # noqa: E731
    a = src.index(b"core::ptr::addr_of_mut!")
    e = _cpp_reference_arg(
        _span("a.rs", a, src.index(b"); g")), "&mut tagRECT", "*mut tagRECT", load, ctx
    )
    assert e is not None and e.replacement == "&mut rc.__base0"
    b = src.index(b"addr_of!(pt)")
    e = _cpp_reference_arg(_span("a.rs", b, b + 12), "&tagPOINT", "*const tagPOINT", load, ctx)
    assert e is not None and e.replacement == "&pt"
    # A const address is not a mutable reference, and a bare pointer is not a place.
    assert (
        _cpp_reference_arg(_span("a.rs", b, b + 12), "&mut tagPOINT", "*const tagPOINT", load, ctx)
        is None
    )
    c = src.index(b"p);")
    assert _cpp_reference_arg(_span("a.rs", c, c + 1), "&mut X", "*mut X", load, ctx) is None


def test_a_deref_of_a_class_object_drops_the_star():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"fn f() { g((*toolsModel).GetBgBrush()); }\n"
    at = src.index(b"*toolsModel")
    diag = _diag(
        "type `cpp_classes::ToolsModel` cannot be dereferenced",
        code="E0614",
        spans=[_span("src/a.rs", at, at + len(b"*toolsModel"), is_primary=True)],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert [e.replacement for e in plan.edits] == ["toolsModel"]


def test_a_generic_reference_parameter_binds_any_place():
    """precomp.h's `Swap(T& a, T& b)` with two HBITMAP places (a pointer type)."""
    from rustconv.crate_repair import _cpp_reference_arg, _Ctx

    src = b"Swap((*this_).m_hbmMaster, (*part).m_hbmImage); Swap(f(), x);"
    ctx = _Ctx(target="amd64", width=64)
    load = lambda f: src  # noqa: E731
    a = src.index(b"(*this_)")
    e = _cpp_reference_arg(
        _span("a.rs", a, a + len(b"(*this_).m_hbmMaster")), "&mut _", "*mut HBITMAP__", load, ctx
    )
    assert e is not None and e.replacement == "&mut (*this_).m_hbmMaster"
    c = src.index(b"f()")
    assert _cpp_reference_arg(_span("a.rs", c, c + 3), "&mut _", "i32", load, ctx) is None


def test_a_method_on_a_raw_pointer_to_a_class_goes_through_the_pointee():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"fn f() { CImageDx::_shared().Release(); }\n"
    at = src.index(b"Release")
    diag = _diag(
        "no method named `Release` found for raw pointer `*mut cpp_classes::SHARED` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + len(b"Release"), is_primary=True)],
    )
    plan = propose_edits(
        [diag], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert [e.replacement for e in plan.edits] == ["(*CImageDx::_shared())"]


def test_atl_format_with_a_string_table_id_is_atl_format_id():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"fn f() { atl_format!(strSize, IDS_FILESIZE, g_fileSize); }\n"
    plan = propose_edits(
        [_mismatch(src, b"IDS_FILESIZE", "*const u16", "u32")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert [e.replacement for e in plan.edits] == ["atl_format_id!"]


def test_cstringw_implicit_conversions_are_written_out():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"fn f() { g(registrySettings.strFontName); s.strFontName = szText.as_ptr(); }\n"
    plan = propose_edits(
        [
            _mismatch(src, b"registrySettings.strFontName", "*const u16", "CStringW"),
            _mismatch(src, b"szText.as_ptr()", "CStringW", "*const u16"),
        ],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "CStringW::from_ptr(szText.as_ptr())",
        "registrySettings.strFontName.GetString()",
    ]


def test_compound_assign_through_a_reference_zero_pointer_and_int_float():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = (
        b"fn f(strFilter: &mut CStringW) {\n    strFilter += p;\n"
        b"    k.Create(h, REG_NONE);\n    g((*this_).newWidth / g_xDpi);\n}\n"
    )
    a = src.index(b"strFilter +=")
    assign = _diag(
        "binary assignment operation `+=` cannot be applied to type `&mut atl_rust::CStringW`",
        code="E0368",
        spans=[
            _span("src/a.rs", a, a + 9, label="cannot use `+=` on type `&mut CStringW`"),
            _span("src/a.rs", a, a + 14, is_primary=True),
        ],
    )
    op = src.index(b"/ g_xDpi")
    div = _diag(
        "cannot divide `i32` by `f32`",
        code="E0277",
        spans=[_span("src/a.rs", op, op + 1, is_primary=True)],
    )
    plan = propose_edits(
        [assign, _mismatch(src, b"REG_NONE", "*mut u16", "u32"), div],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
        constants={"REG_NONE": 0},
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "((*this_).newWidth as f32)",
        "*strFilter",
        "core::ptr::null_mut()",
    ]


def test_an_option_fn_integer_cast_inside_its_own_parentheses():
    src = "fn f() { if ((*this_).m_Shutdown as usize) == 0 {} }\n"
    at = src.index("((*this_)")
    end = src.index(" == 0")
    diag = _diag(
        'non-primitive cast: `Option<unsafe extern "system" fn(u64)>` as `usize`',
        code="E0605",
        spans=[_span("a.rs", at, end, is_primary=True)],
    )
    assert "if ((*this_).m_Shutdown).map_or(0, |f| f as usize) as usize == 0 {}" in _apply_plan(
        src, diag
    )


def test_a_constant_operand_for_a_64bit_want_infers_its_width():
    from rustconv.crate_repair import RULE_CONST_OPERAND

    src = b"fn f(wParam: WPARAM) -> bool {\n    wParam == VK_ESCAPE\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"VK_ESCAPE", "u64", "u32")],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_CONST_OPERAND],
        constants={"VK_ESCAPE": 0x1B},
    )
    # The compared operand's declared type name, which every target agrees on.
    assert [e.replacement for e in plan.edits] == ["(VK_ESCAPE as WPARAM)"]


def test_a_compared_constant_takes_the_operands_declared_type_on_i386_too():
    # stobject: `lParam == WM_LBUTTONDOWN` wants i32 on i386 and i64 on 64-bit; a width
    # could never agree, `as LPARAM` does.
    from rustconv.crate_repair import RULE_CONST_OPERAND

    src = b"fn f(lParam: LPARAM) -> bool {\n    lParam == WM_LBUTTONDOWN\n}\n"
    plan = propose_edits(
        [_mismatch(src, b"WM_LBUTTONDOWN", "i32", "u32")],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_CONST_OPERAND],
        constants={"WM_LBUTTONDOWN": 0x201},
    )
    assert [e.replacement for e in plan.edits] == ["(WM_LBUTTONDOWN as LPARAM)"]


def test_a_baked_constant_width_and_a_bitwise_sibling_use_portable_types():
    from rustconv.crate_repair import RULE_CONST_OPERAND, _cpp_reference_arg, _Ctx

    src = (
        b"fn f(wParam: WPARAM) {\n    if wParam == (IDD_X as u64) {}\n"
        b"    if wParam & MK_LBUTTON != 0 {}\n}\n"
    )
    plan = propose_edits(
        [
            _mismatch(src, b"(IDD_X as u64)", "u32", "u64"),
            _mismatch(src, b"MK_LBUTTON", "u64", "u32"),
        ],
        _reader({"src/a.rs": src}),
        target="i386",
        rules=[RULE_CONST_OPERAND],
        constants={"IDD_X": 5, "MK_LBUTTON": 1},
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "(IDD_X as WPARAM)",
        "(MK_LBUTTON as WPARAM)",
    ]
    # `original` must be the span's own text, or apply_edits declines it as stale.
    assert sorted(e.original for e in plan.edits) == ["(IDD_X as u64)", "MK_LBUTTON"]
    # Parenthesised places bind to a C++ reference too.
    ref = b"g((rc).__base0); h((*core::ptr::addr_of_mut!(rcImage)).__base0);"
    ctx = _Ctx(target="amd64", width=64)
    a = ref.index(b"(rc)")
    e = _cpp_reference_arg(_span("a.rs", a, a + 12), "&mut tagRECT", "tagRECT", lambda f: ref, ctx)
    assert e is not None and e.replacement == "&mut (rc).__base0"
    b = ref.index(b"(*core")
    e = _cpp_reference_arg(
        _span("a.rs", b, ref.index(b");", b)), "*mut tagRECT", "tagRECT", lambda f: ref, ctx
    )
    assert e is not None and e.replacement == "&mut (*core::ptr::addr_of_mut!(rcImage)).__base0"


def test_an_uninferable_constant_cast_takes_the_siblings_type():
    from rustconv.crate_repair import RULE_CONST_OPERAND

    src = b"fn f(wParam: WPARAM) {\n    if wParam & (MK_LBUTTON as _) != 0 {}\n}\n"
    at = src.index(b"_)")
    diag = _diag(
        "type annotations needed",
        code="E0282",
        spans=[_span("src/a.rs", at, at + 1, is_primary=True, label="cannot infer type")],
    )
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_CONST_OPERAND],
        constants={"MK_LBUTTON": 1},
    )
    assert [e.replacement for e in plan.edits] == ["WPARAM"]


def test_an_uninferable_constant_cast_beside_a_cast_takes_the_cast_type():
    # hdaudbus: `CorbBase as ULONG_PTR + (PAGE_SIZE as _)` -- the sibling is a cast, not a
    # declared name, and its type is the one it was cast to.
    from rustconv.crate_repair import RULE_CONST_OPERAND

    src = b"fn f() {\n    let r = (b as ULONG_PTR + (PAGE_SIZE as _)) as P;\n}\n"
    at = src.index(b"_)")
    diag = _diag(
        "type annotations needed",
        code="E0282",
        spans=[_span("src/a.rs", at, at + 1, is_primary=True, label="cannot infer type")],
    )
    plan = propose_edits(
        [diag],
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_CONST_OPERAND],
        constants={"PAGE_SIZE": 4096},
    )
    assert [e.replacement for e in plan.edits] == ["ULONG_PTR"]


def test_a_widening_blamed_on_the_crates_own_macro_value_casts_the_invocation():
    # hdaudbus: `ULONG x = GLOBAL_CAP_INPUT_STREAMS(ushort)` -- rustc blames the macro body,
    # which is the macro's whole value; C converts it at each use.
    from rustconv.crate_repair import RULE_NUMERIC_CAST

    prelude = (
        b"macro_rules! CAP {\n    ($c:expr $(,)?) => {\n        ((($c) >> 8) & 15)\n    };\n}\n"
    )
    body = b"fn f(v: u16) {\n    let mut x: ULONG = 0;\n    x = CAP!(v);\n}\n"
    b0 = prelude.index(b"(((")
    b1 = prelude.index(b"15)") + 3
    c0 = body.index(b"CAP!(v)")
    c1 = c0 + len(b"CAP!(v)")
    span = _span("src/prelude.rs", b0, b1, is_primary=True, label="expected `u32`, found `u16`")
    span["expansion"] = {"span": _span("src/m.rs", c0, c1), "macro_decl_name": "CAP!"}
    plan = propose_edits(
        [_diag("mismatched types", code="E0308", spans=[span])],
        _reader({"src/prelude.rs": prelude, "src/m.rs": body}),
        target="amd64",
        rules=[RULE_NUMERIC_CAST],
    )
    assert [(e.file_name, e.replacement) for e in plan.edits] == [("src/m.rs", "(CAP!(v)) as u32")]


def test_a_guid_comparison_is_is_equal_guid():
    """cleanmgr: `*riid == IID_IUnknown` -- C++'s guiddef.h operator==, i.e. IsEqualGUID."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"if *riid == IID_IUnknown || *riid != IID_X { }\n"
    diags = []
    for op, rhs in ((b"==", b"IID_IUnknown"), (b"!=", b"IID_X")):
        o = src.index(op)
        lhs_at = src.rindex(b"*riid", 0, o)
        r = src.index(rhs, o)
        diags.append(
            _diag(
                f"binary operation `{op.decode()}` cannot be applied to type `_GUID`",
                code="E0369",
                spans=[
                    _span("src/a.rs", lhs_at, lhs_at + 5, label="_GUID"),
                    _span("src/a.rs", r, r + len(rhs), label="_GUID"),
                    _span("src/a.rs", o, o + 2, is_primary=True),
                ],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "!IsEqualGUID!(&(*riid), &(IID_X))",
        "IsEqualGUID!(&(*riid), &(IID_IUnknown))",
    ]


def test_c_pointer_arithmetic_is_a_scaled_wrapping_add():
    """rtl8139: `(*Adapter).IoBase + R_CMD` -- C scales by the pointee, as wrapping_add does;
    a signed offset subtracted stays negative through wrapping_offset."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"f((*a).IoBase + R_CMD); g(p - delta);\n"
    diags = []
    for lhs, op, rhs, msg in (
        (b"(*a).IoBase", b"+", b"R_CMD", "cannot add `u32` to `*mut u8`"),
        (b"p", b"-", b"delta", "cannot subtract `i32` from `*const u16`"),
    ):
        a = src.index(lhs)
        o = src.index(op, a + len(lhs))
        r = src.index(rhs, o)
        diags.append(
            _diag(
                msg,
                code="E0369",
                spans=[
                    _span("src/a.rs", a, a + len(lhs), label="ptr"),
                    _span("src/a.rs", r, r + len(rhs), label="int"),
                    _span("src/a.rs", o, o + 1, is_primary=True),
                ],
            )
        )
    plan = propose_edits(
        diags, _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert sorted(e.replacement for e in plan.edits) == [
        "((*a).IoBase).wrapping_add((R_CMD) as usize)",
        "(p).wrapping_offset(-((delta) as isize))",
    ]


def test_a_heap_ptr_where_a_pointer_is_wanted_is_its_held_pointer():
    """cleanmgr: `SetWindowTextW((*h).wszBtnText)` on a CComHeapPtr<WCHAR> field."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"w.SetWindowTextW((*h).wszBtnText);\n"
    a = src.index(b"(*h)")
    d = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                a,
                src.index(b");"),
                is_primary=True,
                label="expected `*const u16`, found `CHeapPtr<u16, CComAllocator>`",
            )
        ],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    assert [e.replacement for e in plan.edits] == ["(*h).wszBtnText.m_pData"]


def test_a_resource_id_format_is_found_through_the_macro_expansion():
    """cleanmgr: rustc reports `atl_format!(s, IDS_X, ..)`'s mismatch at the macro's own `$fmt`
    use inside atlclasses-rust; the edit belongs at the outermost invocation in the module."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"    atl_format!(Caption, IDS_CALCULATING, s.GetString());\n"
    at = src.index(b"atl_format!")
    call = _span("src/a.rs", at, src.index(b";"))
    inner = _span(
        "/x/atlclasses-rust/src/lib.rs",
        7798,
        7803,
        is_primary=True,
        label="expected `*const u16`, found `u32`",
    )
    inner["expansion"] = {"span": {**_span("/x/lib.rs", 6821, 6983), "expansion": {"span": call}}}
    d = _diag("mismatched types", spans=[inner])
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    assert [(e.replacement, e.file_name, e.byte_start) for e in plan.edits] == [
        ("atl_format_id!", "src/a.rs", at)
    ]


def test_an_interface_method_on_a_com_ptr_goes_through_the_pointer():
    """cleanmgr: `self.m_spProgress.SetTitle(t)` -- C++'s `m_spProgress->SetTitle(t)`."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"    (*this_).m_spProgress.SetTitle(t);\n"
    at = src.index(b"SetTitle")
    d = _diag(
        "no method named `SetTitle` found for struct `atl_rust::CComPtr<types_arch::"
        "IProgressDialog>` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + len(b"SetTitle"), is_primary=True)],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    assert [e.replacement for e in plan.edits] == ["(*(*this_).m_spProgress.p)"]


def test_an_hwnd_where_a_cwindow_is_wanted_is_constructed():
    """cleanmgr: `m_HandlerListControl = GetDlgItem(IDC_HANDLERLIST)` -- CWindow's
    operator=(HWND)."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"    (*this_).m_ctl = (*this_).__base0.GetDlgItem(7);\n"
    a = src.index(b"(*this_).__base0")
    d = _diag(
        "mismatched types",
        spans=[
            _span(
                "src/a.rs",
                a,
                src.index(b";"),
                is_primary=True,
                label="expected `CWindow`, found `*mut HWND__`",
            )
        ],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    assert [e.replacement for e in plan.edits] == [
        "CWindow__make_0((*this_).__base0.GetDlgItem(7))"
    ]


def test_a_null_for_a_mut_pointer_parameter_is_null_mut():
    """stobject: `TrackPopupMenuEx(.., core::ptr::null())` against `LPTPMPARAMS`."""
    from rustconv.crate_repair import _Ctx, _literal_mut_rule

    src = b"F(h, core::ptr::null());\n"
    lo = src.index(b"core::ptr::null()")
    diag = {
        "code": {"code": "E0308"},
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + len(b"core::ptr::null()"),
                "line_start": 1,
                "column_start": lo + 1,
                "label": "types differ in mutability",
            }
        ],
        "children": [{"message": "expected raw pointer `*mut T`\nfound raw pointer `*const _`"}],
    }
    edits, _, handled = _literal_mut_rule(diag, lambda f: src, _Ctx(target="i386", width=32))
    assert handled
    assert [e.replacement for e in edits] == ["core::ptr::null_mut()"]


def test_a_const_method_through_a_const_pointer_casts_the_receiver():
    """fontext: `(*fontEntry1).Name__1()` with `fontEntry1: *const FontPidlEntry`."""
    from rustconv.crate_repair import _const_receiver_rule, _Ctx

    src = b"f((*e).Name__1());\n"
    lo = src.index(b"(*e)")
    diag = {
        "code": {"code": "E0596"},
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + 4,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
                "label": "`e` is a `*const` pointer, so the data it refers to cannot be "
                "borrowed as mutable",
            }
        ],
    }
    edits, _, handled = _const_receiver_rule(diag, lambda f: src, _Ctx(target="i386", width=32))
    assert handled and [e.replacement for e in edits] == ["(*e.cast_mut())"]


def test_cpp_this_converted_to_an_interface_goes_through_its_subobject():
    """zipfldr: `CDefFolderMenu_Create2(.., this, ..)` -- `this` is the IShellFolder2 base."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"f(this_);"
    layout = (
        b"pub struct CZipFolder {\n    pub __base2: IShellFolder2,\n"
        b"    pub __base0: atl_rust::com::CComCoClass,\n    pub __base6: IPersistFolder2,\n}\n"
    )
    d = _diag(
        "mismatched types",
        spans=[_span("z-rust/src/z/u.rs", 2, 7, is_primary=True)],
        children=[
            {
                "message": "expected raw pointer `*mut types_arch::IShellFolder`\n"
                "   found raw pointer `*mut cpp_classes::CZipFolder`",
                "code": None,
                "level": "note",
                "spans": [],
                "children": [],
                "rendered": None,
            }
        ],
    )
    plan = propose_edits(
        [d],
        _reader({"z-rust/src/z/u.rs": src, "z-rust/src/z/cpp_classes.rs": layout}),
        target="i386",
        rules=[RULE_OBJECT_DEREF],
    )
    assert [e.replacement for e in plan.edits] == [
        "core::ptr::addr_of_mut!((*this_).__base2) as *mut IShellFolder"
    ]


def test_a_c_enum_written_as_a_rust_enum_path_becomes_its_bindgen_const():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"return eZipExtractError::eNoError;"
    at = src.index(b"eNoError")
    d = _diag(
        "no function or associated item named `eNoError` found for type `u32` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + len(b"eNoError"), is_primary=True)],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="i386", rules=[RULE_OBJECT_DEREF])
    assert [(e.byte_start, e.replacement) for e in plan.edits] == [
        (src.index(b"eZip"), "eZipExtractError_eNoError")
    ]


def test_an_enum_path_whose_member_already_carries_the_prefix_is_not_doubled():
    """usbhub3: the model wrote `HubChange::HubChange_None`; `HubChange_HubChange_None` shipped."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"return HubChange::HubChange_None;"
    at = src.index(b"HubChange_None")
    d = _diag(
        "no associated item named `HubChange_None` found for type `u8` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + len(b"HubChange_None"), is_primary=True)],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="i386", rules=[RULE_OBJECT_DEREF])
    assert [e.replacement for e in plan.edits] == ["HubChange_None"]


def test_a_cast_is_never_wrapped_around_a_binding_pattern():
    """shlwapi: `let szWebLen: DWORD` under a file-scope `const szWebLen: usize` drew E0308 on
    the NAME; truncating_numeric_cast's `(szWebLen) as u32` there was a parse error."""
    from rustconv.crate_repair import Edit, drop_pattern_position_casts

    src = b"fn f(Unknown: u32) { let szWebLen: u32 = 1; g(szWebLen); h(a::b); }"

    def at(name: str, nth: int = 0) -> Edit:
        i = -1
        for _ in range(nth + 1):
            i = src.index(name.encode(), i + 1)
        return Edit(
            "x.rs", i, i + len(name), f"({name}) as u32", "truncating_numeric_cast", "t", name
        )

    kept, skipped = drop_pattern_position_casts(
        [at("Unknown"), at("szWebLen"), at("szWebLen", 1), at("a")], lambda _n: src
    )
    assert [e.original for e in kept] == ["szWebLen", "a"]  # the use site, and `a::b`
    assert {s.reason for s in skipped} == {"pattern_position"} and len(skipped) == 2


def test_a_binding_is_never_rewritten_to_a_value_either():
    """usbhub3: a module enum's bare `Device` shadowed the parameter `Device: WDFDEVICE`, and
    object_deref rewrote the BINDING to `core::ptr::null_mut()` -- 55 signatures broken."""
    from rustconv.crate_repair import Edit, drop_pattern_position_casts

    src = b"fn FromDevice(Device: WDFDEVICE) { g(Device); }"
    i, j = src.index(b"Device:"), src.rindex(b"Device")
    edits = [
        Edit("x.rs", k, k + 6, "core::ptr::null_mut()", "object_deref", "t", "Device")
        for k in (i, j)
    ]
    kept, skipped = drop_pattern_position_casts(edits, lambda _n: src)
    assert [e.byte_start for e in kept] == [j]
    assert [s.reason for s in skipped] == ["pattern_position"]


def test_an_arm_that_already_matches_everything_becomes_the_wildcard():
    """shlwapi UrlIsA: C `case`s falling into `default:` lowered to `A | B | _`. The guard
    form wrote `__c == _ as _`, a parse error; the arm is `_`."""
    src = b"""pub unsafe fn f(wParam: WPARAM) -> i32 {
    match wParam {
        VK_ESCAPE => 1,
        WMSZ_TOP | WMSZ_BOTTOM | _ => 0,
    }
}
"""
    diags = [_arm_diag(arm, "u64", "u32", src=src) for arm in (b"VK_ESCAPE", b"WMSZ_TOP")]
    plan = propose_edits(
        diags,
        _reader({"src/a.rs": src}),
        target="amd64",
        rules=[RULE_MATCH_SCRUTINEE, RULE_MATCH_ARM_GUARD],
    )
    assert sorted(e.replacement for e in plan.edits) == ["_", "__c if __c == VK_ESCAPE as _"]


def _e0268(src: bytes, at: int) -> dict:
    return _diag(
        "`break` outside of a loop or labeled block",
        code="E0268",
        spans=[_span("src/s.rs", at, at + 5, is_primary=True)],
    )


def test_a_c_switch_break_closing_a_match_arm_is_dropped():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # wined3d cs.c: `case OP: ...; break;` -> `OP => { ...; break; }` (no loop around it).
    src = (
        b"fn f(o: u32) {\n"
        b"    match o {\n"
        b"        A => {\n"
        b"            g();\n"
        b"            break;\n"
        b"        }\n"
        b"        _ => {}\n"
        b"    }\n"
        b"}\n"
    )
    plan = propose_edits(
        [_e0268(src, src.index(b"break"))],
        _reader({"src/s.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert len(plan.edits) == 1
    e = plan.edits[0]
    assert src[: e.byte_start] + src[e.byte_end :] == (
        b"fn f(o: u32) {\n"
        b"    match o {\n"
        b"        A => {\n"
        b"            g();\n"
        b"        }\n"
        b"        _ => {}\n"
        b"    }\n"
        b"}\n"
    )


def _unit_value(src: bytes, value: bytes) -> dict:
    at = src.index(value)
    return _diag(
        "mismatched types",
        spans=[
            _span(
                "src/s.rs",
                at,
                at + len(value),
                is_primary=True,
                label="expected `()`, found integer",
            )
        ],
    )


def test_a_c_assignment_compared_reads_the_assigned_value_back():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # dmime audiopath.c: `if (FAILED(hr = parse(..)))` -> `(hr = parse(x)) < 0`.
    src = b"fn f() { if (hr = parse(x)) < 0 { return; } }\n"
    plan = propose_edits(
        [_unit_value(src, b"0")],
        _reader({"src/s.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert len(plan.edits) == 1
    e = plan.edits[0]
    assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == (
        b"fn f() { if { hr = parse(x); hr } < 0 { return; } }\n"
    )


def test_an_assignment_to_a_place_with_a_call_stays_red():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # `(*get()).x = v` would evaluate get() twice if read back.
    src = b"fn f() { if ((*get()).x = v) == 0 {} }\n"
    plan = propose_edits(
        [_unit_value(src, b"0")],
        _reader({"src/s.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert not plan.edits


def test_a_break_deeper_in_the_arm_stays_red():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # `if x { break; }` leaves the switch early: that needs a labelled block, not a deletion.
    src = (
        b"fn f(o: u32) {\n"
        b"    match o {\n"
        b"        A => {\n"
        b"            if x { break; }\n"
        b"            g();\n"
        b"        }\n"
        b"    }\n"
        b"}\n"
    )
    plan = propose_edits(
        [_e0268(src, src.index(b"break"))],
        _reader({"src/s.rs": src}),
        target="amd64",
        rules=[RULE_OBJECT_DEREF],
    )
    assert not plan.edits


def test_is_null_on_an_integer_vulkan_handle_compares_with_zero():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # wine/vulkan.h: VkPipeline is uint64_t on every target.
    src = b"if !(*p).pipeline.is_null() { g(); }"
    at = src.index(b"is_null")
    d = _diag(
        "no method named `is_null` found for type `u64` in the current scope",
        code="E0599",
        spans=[_span("src/a.rs", at, at + len(b"is_null"), is_primary=True)],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    assert len(plan.edits) == 1
    e = plan.edits[0]
    assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == (
        b"if !((*p).pipeline == 0) { g(); }"
    )


def test_is_null_on_a_character_width_integer_is_refused_not_compared_with_zero():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # vbscript SubMatches_get_Item: C `!V_BSTR(v)` came back as `(*V_BSTR(v)).is_null()`.
    # `== 0` would test the first WCHAR -- an empty submatch reported E_OUTOFMEMORY.
    src = b"if (*V_BSTR!(v)).is_null() { return E_OUTOFMEMORY; }"
    at = src.index(b"is_null")
    for ty in ("u16", "u8", "i16"):
        d = _diag(
            f"no method named `is_null` found for type `{ty}` in the current scope",
            code="E0599",
            spans=[_span("src/a.rs", at, at + len(b"is_null"), is_primary=True)],
        )
        plan = propose_edits(
            [d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
        )
        assert not plan.edits, ty
        assert [s.rule for s in plan.skipped] == [RULE_OBJECT_DEREF], ty


def test_a_const_vtable_stored_into_lpvtbl_borrows_it_shared():
    """msxml3: `(*d).IDispatchEx_iface.lpVtbl = core::ptr::addr_of_mut!(DispatchExVtbl);`."""
    from rustconv.crate_repair import _const_vtbl_addr_rule, _Ctx

    src = b"    (*d).IDispatchEx_iface.lpVtbl = core::ptr::addr_of_mut!(DispatchExVtbl);\n"
    other = b"    let p = core::ptr::addr_of_mut!(DispatchExVtbl);\n"

    def diag(text: bytes) -> dict:
        lo = text.index(b"core::ptr")
        hi = text.index(b";")
        inner = {"file_name": "/rustlib/core/src/ptr/mod.rs", "byte_start": 0, "byte_end": 4}
        return {
            "code": {"code": "E0596"},
            "message": "cannot borrow immutable static item `DispatchExVtbl` as mutable",
            "spans": [
                dict(
                    inner,
                    is_primary=True,
                    expansion={
                        "span": {
                            "file_name": "m.rs",
                            "byte_start": lo,
                            "byte_end": hi,
                            "line_start": 1,
                            "column_start": lo + 1,
                        }
                    },
                )
            ],
        }

    ctx = _Ctx(target="i386", width=32)
    edits, _, handled = _const_vtbl_addr_rule(diag(src), lambda f: src, ctx)
    assert handled and [e.replacement for e in edits] == [
        "core::ptr::addr_of!(DispatchExVtbl) as _"
    ]
    # Not an lpVtbl store: a mutable borrow of an immutable static stays a loud E0596.
    assert _const_vtbl_addr_rule(diag(other), lambda f: other, ctx) == ([], [], False)


def test_a_cfg_gated_copy_is_vouched_for_only_by_the_targets_that_compile_it():
    """abi_enforce's x86 stdcall / non-x86 C twin: each copy errors on its own arches only,
    and the other arches' silence is absence, not "already compiles" (ucx01000's rhub.cpp)."""
    from rustconv.crate_repair import compiled_on

    src = (
        b'#[cfg(target_arch = "x86")]\n'
        b'unsafe extern "stdcall" fn F(s: *mut S) {\n'
        b"    match (*s).b {\n"
        b"        X => {}\n"
        b"    }\n"
        b"}\n"
        b'#[cfg(not(target_arch = "x86"))]\n'
        b'unsafe extern "C" fn F(\n'
        b"    s: *mut S,\n"
        b") {\n"
        b"    match (*s).b {\n"
        b"        X => {}\n"
        b"    }\n"
        b"}\n"
        b"fn G() { let y = 1; }\n"
    )
    all3 = ("amd64", "arm64", "i386")
    first = src.index(b"(*s).b")
    second = src.index(b"(*s).b", first + 1)
    assert compiled_on(src, first, all3) == {"i386"}
    assert compiled_on(src, second, all3) == {"amd64", "arm64"}
    assert compiled_on(src, src.index(b"let y"), all3) == set(all3)


def test_a_const_guid_passed_by_address_borrows_it_shared():
    """ucx01000: `WDF_QUERY_INTERFACE_CONFIG_INIT(.., core::ptr::addr_of_mut!(GUID_X), ..)`."""
    from rustconv.crate_repair import _const_vtbl_addr_rule, _Ctx

    def site(name: str) -> tuple[bytes, dict]:
        text = f"    f(a, core::ptr::addr_of_mut!({name}), b);\n".encode()
        lo = text.index(b"core::ptr")
        hi = text.index(b"), b") + 1
        return text, {
            "code": {"code": "E0596"},
            "message": f"cannot borrow immutable static item `{name}` as mutable",
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": hi,
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                }
            ],
        }

    ctx = _Ctx(target="i386", width=32)
    for name in ("GUID_UCXHUB_PARENT_INTERFACE", "USB_BUS_INTERFACE_USBDI_GUID"):
        src, d = site(name)
        edits, _, handled = _const_vtbl_addr_rule(d, lambda f, src=src: src, ctx)
        assert handled and [e.replacement for e in edits] == [f"core::ptr::addr_of!({name}) as _"]
    # Already cast by the translation: no second `as _` in front of it (E0282).
    cast = b"    f(core::ptr::addr_of_mut!(GUID_X) as PGUID);\n"
    lo = cast.index(b"core")
    d2 = dict(site("GUID_X")[1])
    d2["spans"] = [dict(d2["spans"][0], byte_start=lo, byte_end=cast.index(b") as") + 1)]
    edits, _, _ = _const_vtbl_addr_rule(d2, lambda f: cast, ctx)
    assert [e.replacement for e in edits] == ["core::ptr::addr_of!(GUID_X)"]
    # Any other immutable static stays a loud E0596.
    src, d = site("g_Table")
    assert _const_vtbl_addr_rule(d, lambda f: src, ctx) == ([], [], False)


def test_a_function_cast_to_an_option_slot_is_wrapped_in_some():
    """ucx01000: `Attrs.EvtDestroyCallback = UcxController::EvtDestroy as Option<..>;`."""
    from rustconv.crate_repair import _Ctx, _some_fn_item_rule

    src = (
        b"    a.EvtDestroyCallback = UcxController::EvtDestroy as "
        b'Option<unsafe extern "system" fn(*mut c_void)>;\n'
    )
    lo = src.index(b"UcxController")
    hi = src.index(b";")
    d = {
        "code": {"code": "E0605"},
        "message": "non-primitive cast: `unsafe fn(*mut c_void) {hostctl_cpp_h::<impl "
        'cpp_classes::UcxController>::EvtDestroy}` as `Option<unsafe extern "system" '
        "fn(*mut c_void)>`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": hi,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    ctx = _Ctx(target="i386", width=32)
    edits, _, handled = _some_fn_item_rule(d, lambda f: src, ctx)
    assert handled and [e.replacement for e in edits] == ["Some(UcxController::EvtDestroy)"]
    alias = b"    f(UcxController::WorkerThreadRoutine as PKSTART_ROUTINE);\n"
    d["spans"][0]["byte_start"] = alias.index(b"Ucx")
    d["spans"][0]["byte_end"] = alias.index(b");")
    edits, _, handled = _some_fn_item_rule(d, lambda f: alias, ctx)
    assert handled and [e.replacement for e in edits] == [
        "Some(UcxController::WorkerThreadRoutine)"
    ]
    d["spans"][0]["byte_start"] = lo
    inferred = b"    a.EvtDestroyCallback = UcxController::EvtDestroy as _;\n"
    d["spans"][0]["byte_end"] = inferred.index(b";")
    edits, _, handled = _some_fn_item_rule(d, lambda f: inferred, ctx)
    assert handled and [e.replacement for e in edits] == ["Some(UcxController::EvtDestroy)"]
    # A pointer cast to a non-fn Option is neither a fn item nor a fn pointer: left alone.
    d["message"] = "non-primitive cast: `*mut c_void` as `Option<NonNull<u8>>`"
    assert _some_fn_item_rule(d, lambda f: src, ctx) == ([], [], False)


def test_a_typed_let_named_like_a_constant_is_renamed_like_e0530():
    """ucx01000: `let Isoch: *mut _URB_ISOCH_TRANSFER = ..` beside `pub const Isoch`."""
    from rustconv.crate_repair import _Ctx, _shadowed_const_rule

    src = (
        b"fn f(u: *mut U) {\n"
        b"    let Isoch: *mut T = core::ptr::addr_of_mut!((*u).x);\n"
        b"    let n = (*Isoch).N;\n"
        b"}\n"
    )
    at = src.index(b"Isoch")

    def diag(lo: int) -> dict:
        return {
            "code": {"code": "E0308"},
            "message": "mismatched types",
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + 5,
                    "line_start": 2,
                    "column_start": 9,
                    "is_primary": True,
                }
            ],
            "children": [{"message": "`Isoch` is interpreted as a constant, not a new binding"}],
        }

    ctx = _Ctx(target="amd64", width=64)
    edits, _, handled = _shadowed_const_rule(diag(at), lambda f: src, ctx)
    assert handled and {e.replacement for e in edits} == {"Isoch_local"}
    assert len(edits) == 2
    arm = b"    match x {\n        Isoch => {}\n    }\n"
    assert _shadowed_const_rule(diag(arm.index(b"Isoch")), lambda f: arm, ctx)[2] is False


def test_a_pointer_member_dereferenced_twice_loses_the_outer_star():
    """ucx01000: `(*(*(*this_).m_Controller)).m_X` for C++'s `m_Controller->m_X`."""
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = b"fn f() { (*(*(*this_).m_Controller)).m_X = 1; }"
    lo = src.index(b"(*(*(*this_)")  # rustc's span includes the outer parentheses
    hi = src.index(b")).m_X") + 2
    d = _diag(
        message="type `cpp_classes::UcxController` cannot be dereferenced",
        code="E0614",
        spans=[_span("src/a.rs", lo, hi, is_primary=True)],
    )
    plan = propose_edits([d], _reader({"src/a.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF])
    (e,) = plan.edits
    assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == (
        b"fn f() { ((*(*this_).m_Controller)).m_X = 1; }"
    )


def test_a_pvoid_cast_to_a_function_pointer_is_a_transmute():
    """ucx01000: `(*Callbacks).Reserved1 as PFN_UCX_HCD_ENDPOINT_ENABLE_FORWARD_PROGRESS`."""
    from rustconv.crate_repair import _Ctx, _some_fn_item_rule

    src = b"    (*t).F = (*c).Reserved1 as PFN_X;\n"
    lo = src.index(b"(*c)")
    d = {
        "code": {"code": "E0605"},
        "message": 'non-primitive cast: `*mut c_void` as `Option<unsafe extern "system" '
        "fn(*mut UCXENDPOINT__, u32) -> i32>`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": src.index(b";"),
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    edits, _, handled = _some_fn_item_rule(d, lambda f: src, _Ctx(target="i386", width=32))
    assert handled and [e.replacement for e in edits] == [
        "core::mem::transmute::<*mut core::ffi::c_void, PFN_X>((*c).Reserved1)"
    ]


def test_a_flag_constant_cast_to_a_pointer_takes_the_left_operand_type():
    """ucx01000: `(*f).Flags & (UCX_URB_DEFAULT_PIPE as PULONG)`."""
    from rustconv.crate_repair import _Ctx, _flag_ptr_cast_rule

    src = b"    if (*f).Flags & (UCX_URB_DEFAULT_PIPE as PULONG) != 0 {}\n"
    lo = src.index(b"& (")
    d = {
        "code": {"code": "E0277"},
        "message": "no implementation for `u8 & *mut u32`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + 1,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    edits, _, handled = _flag_ptr_cast_rule(d, lambda f: src, _Ctx(target="i386", width=32))
    (e,) = edits
    assert handled and src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == (
        b"    if (*f).Flags & (UCX_URB_DEFAULT_PIPE as u8) != 0 {}\n"
    )
    # A non-constant operand (a real pointer) is left red.
    src2 = src.replace(b"UCX_URB_DEFAULT_PIPE", b"p")
    assert _flag_ptr_cast_rule(d, lambda f: src2, _Ctx(target="i386", width=32))[2] is False


def test_a_comparison_with_a_struct_size_is_done_in_the_fields_type():
    """ucx01000: `(*I).Size != core::mem::size_of::<T>()` and a prelude size constant."""
    from rustconv.crate_repair import _comparison_rule, _Ctx

    files = {
        "c-rust/src/m/a.rs": b"fn f() { if s == core::mem::size_of::<T>() {} if s == SZ {} }",
        "c-rust/src/prelude.rs": b"pub const SZ: usize = core::mem::size_of::<T>();\n",
    }
    src = files["c-rust/src/m/a.rs"]
    ctx = _Ctx(target="amd64", width=64)
    got = []
    for needle in (b"core::mem::size_of::<T>()", b"SZ"):
        lo = src.index(needle)
        d = {
            "code": {"code": "E0308"},
            "message": "mismatched types",
            "spans": [
                {
                    "file_name": "c-rust/src/m/a.rs",
                    "byte_start": lo,
                    "byte_end": lo + len(needle),
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                    "label": "expected `u32`, found `usize`",
                }
            ],
        }
        edits, _, _ = _comparison_rule(d, files.get, ctx)
        got += [e.replacement for e in edits]
    assert got == ["(core::mem::size_of::<T>()) as u32", "(SZ) as u32"]


def test_a_bindgen_union_member_goes_through_its_accessor():
    """ucx01000: `Params.Parameters.Others.Arg1` (read) and `Config.Settings.Parallel.N = v`."""
    from rustconv.crate_repair import _bindgen_union_field_rule, _Ctx

    ctx = _Ctx(target="amd64", width=64)
    for src, field, want in (
        (
            b"    x = Params.Parameters.Others.Arg1;\n",
            b"Arg1",
            b"    x = Params.Parameters.Others.as_ref().Arg1;\n",
        ),
        (
            b"    Config.Settings.Parallel.N = v;\n",
            b"N",
            b"    Config.Settings.Parallel.as_mut().N = v;\n",
        ),
        (
            b"    if Config.Settings.Parallel.N == v {}\n",
            b"N",
            b"    if Config.Settings.Parallel.as_ref().N == v {}\n",
        ),
    ):
        lo = src.index(field)
        d = {
            "code": {"code": "E0609"},
            "message": "no field `X` on type `kmdf_sys::__BindgenUnionField<T>`",
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + len(field),
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                }
            ],
        }
        (e,), _, _ = _bindgen_union_field_rule(d, lambda f, s=src: s, ctx)
        assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == want


def test_a_bindgen_union_member_inside_offset_of_is_declined_not_broken():
    """d2d1: `offset_of!(d2d_geometry, u.path.ID2D1GeometrySink_iface)` takes a field PATH;
    `.as_ref()` there is a parse error that halted the whole pass. Decline, naming the fix."""
    from rustconv.crate_repair import _bindgen_union_field_rule, _Ctx

    ctx = _Ctx(target="amd64", width=64)
    for src in (
        b"    x - core::mem::offset_of!(d2d_geometry, u.path.Iface) as usize\n",
        b"    x - FIELD_OFFSET!(d2d_geometry, u.path.Iface) as usize\n",
    ):
        lo = src.index(b"Iface")
        d = {
            "code": {"code": "E0609"},
            "message": "no field `Iface` on type `__BindgenUnionField<T>`",
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + 5,
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                }
            ],
        }
        edits, skipped, handled = _bindgen_union_field_rule(d, lambda f, s=src: s, ctx)
        assert handled and edits == []
        assert [k.reason for k in skipped] == ["offset_of_field_path"]
    # Outside the macro the accessor is still inserted.
    src = b"    y = offset_of!(T, f) + g.u.path.Iface;\n"
    lo = src.index(b"Iface")
    d["spans"][0].update(byte_start=lo, byte_end=lo + 5, column_start=lo + 1)
    (e,), _, _ = _bindgen_union_field_rule(d, lambda f, s=src: s, ctx)
    assert e.replacement == ".as_ref()"


def test_a_signed_right_operand_of_an_unsigned_one_converts_like_c():
    """ucx01000: `UCX_USER_HEADER_SIZE + FIELD_OFFSET!(T, F) + Length`."""
    from rustconv.crate_repair import _Ctx, _mixed_sign_arith_rule

    src = b"    if H + FIELD_OFFSET!(T, F) + Length > x {}\n"
    lo = src.index(b"+ F")
    d = {
        "code": {"code": "E0277"},
        "message": "cannot add `i32` to `u32`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + 1,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    (e,), _, _ = _mixed_sign_arith_rule(d, lambda f: src, _Ctx(target="amd64", width=64))
    assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == (
        b"    if H + (FIELD_OFFSET!(T, F) as u32) + Length > x {}\n"
    )
    d["message"] = "cannot add `i64` to `u32`"  # different rank: C's result type differs
    assert _mixed_sign_arith_rule(d, lambda f: src, _Ctx(target="amd64", width=64))[2] is False


def test_an_uninferable_as_underscore_takes_the_c_conversion():
    """ucx01000's six E0282 `as _` sites, by shape."""
    from rustconv.crate_repair import _Ctx, _uninferred_as_rule

    ctx = _Ctx(target="amd64", width=64)
    for src, want in (
        (b"f(core::ptr::addr_of!(G) as _ as PGUID);", b"f(core::ptr::addr_of!(G) as PGUID);"),
        (b"t[((*d).b as usize) & (MASK as _)];", b"t[((*d).b as usize) & (MASK as usize)];"),
        (b"RtlZeroMemory!(Name as _, Space as _);", b"RtlZeroMemory!(Name as _, Space);"),
        (b"n = SIZE!((k) as _) as u32;", b"n = SIZE!((k)) as u32;"),
    ):
        lo = src.rindex(b"_")
        d = {
            "code": {"code": "E0282"},
            "message": "type annotations needed",
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + 1,
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                }
            ],
        }
        (e,), _, _ = _uninferred_as_rule(d, lambda f, s=src: s, ctx)
        assert src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :] == want
    # Not a macro argument: left red.
    src = b"let x = f(k as _);"
    lo = src.rindex(b"_")
    d["spans"][0].update(byte_start=lo, byte_end=lo + 1)
    assert _uninferred_as_rule(d, lambda f: src, ctx)[2] is False


def test_a_static_objects_address_is_taken_and_typed_by_the_slot():
    """ucx01000 smengine: `SmInitialize(RootHubOff as *const ())` for C++'s `&RootHubOff`."""
    from rustconv.crate_repair import _Ctx, _static_address_cast_rule

    ctx = _Ctx(target="amd64", width=64)

    def run(src: bytes, needle: bytes, code: str, message: str, label: str = "") -> bytes:
        lo = src.index(needle)
        d = {
            "code": {"code": code},
            "message": message,
            "spans": [
                {
                    "file_name": "m.rs",
                    "byte_start": lo,
                    "byte_end": lo + len(needle),
                    "line_start": 1,
                    "column_start": lo + 1,
                    "is_primary": True,
                    "label": label,
                }
            ],
        }
        (e,), _, _ = _static_address_cast_rule(d, lambda f: src, ctx)
        return src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]

    src = b"    m.SmInitialize(C__RootHubOff as *const ());\n"
    assert run(
        src,
        b"C__RootHubOff as *const ()",
        "E0605",
        "non-primitive cast: `cpp_classes::S` as `*const ()`",
    ) == (b"    m.SmInitialize(core::ptr::addr_of!(C__RootHubOff) as _);\n")
    src = b"    S::SmTransition(core::ptr::addr_of!(C__Off) as *const ());\n"
    assert run(
        src,
        b"core::ptr::addr_of!(C__Off) as *const ()",
        "E0308",
        "mismatched types",
        "expected `*const S`, found `*const ()`",
    ) == (b"    S::SmTransition(core::ptr::addr_of!(C__Off) as _);\n")


def test_a_helper_abi_pair_passed_as_a_system_callback_becomes_system():
    """ucx01000: `static IO_COMPLETION_ROUTINE UcxRootHubGetInfoCompletion;`."""
    from rustconv.crate_repair import _Ctx, _system_abi_callback_rule

    src = (
        b'#[cfg(target_arch = "x86")]\n'
        b'unsafe extern "stdcall" fn Cb(a: PVOID) -> NTSTATUS { 0 }\n'
        b'#[cfg(not(target_arch = "x86"))]\n'
        b'unsafe extern "C" fn Cb(a: PVOID) -> NTSTATUS { 0 }\n'
        b"fn f() { Set(Some(Cb)); }\n"
    )
    lo = src.index(b"Some(Cb)")
    d = {
        "code": {"code": "E0308"},
        "message": "mismatched types",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + 8,
                "line_start": 5,
                "column_start": 1,
                "is_primary": True,
                "label": 'expected "system" fn, found "C" fn',
            }
        ],
    }
    edits, _, handled = _system_abi_callback_rule(d, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled and len(edits) == 2
    out = src
    for e in sorted(edits, key=lambda e: -e.byte_start):
        out = out[: e.byte_start] + e.replacement.encode() + out[e.byte_end :]
    assert out.count(b'extern "system" fn Cb(') == 2


def test_an_unsigned_hex_literal_into_a_signed_slot_converts_its_bits():
    """ucx01000: `IsoPacket[i].Status = 0xFFFFFFFF` (a LONG)."""
    from rustconv.crate_repair import _Ctx, _unsigned_hex_literal_rule

    src = b"    (*p).Status = 0xFFFFFFFF;\n"
    lo = src.index(b"0x")
    d = {
        "code": {"code": "overflowing_literals"},
        "message": "literal out of range for `i32`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": lo + 10,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    (e,), _, _ = _unsigned_hex_literal_rule(d, lambda f: src, _Ctx(target="i386", width=32))
    assert e.replacement == "(0xFFFFFFFFu32 as i32)"
    dec = b"    (*p).Status = 4294967295;\n"
    d["spans"][0]["byte_end"] = lo + 10
    assert _unsigned_hex_literal_rule(d, lambda f: dec, _Ctx(target="i386", width=32))[2] is False


def test_a_type_taking_macro_called_as_a_generic_fn_becomes_a_macro_call():
    """ucx01000: `WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE::<S>(addr_of_mut!(P))`."""
    from rustconv.crate_repair import _Ctx, _turbofish_macro_rule

    src = b"    M_INIT::<Streams>(core::ptr::addr_of_mut!(P));\n"
    lo, hi = src.index(b"M_INIT"), src.index(b"(")
    d = {
        "code": {"code": "E0423"},
        "message": "expected function, tuple struct or tuple variant, found macro `M_INIT`",
        "spans": [
            {
                "file_name": "m.rs",
                "byte_start": lo,
                "byte_end": hi,
                "line_start": 1,
                "column_start": lo + 1,
                "is_primary": True,
            }
        ],
    }
    (e,), _, ok = _turbofish_macro_rule(d, lambda f: src, _Ctx(target="i386", width=32))
    assert ok and e.replacement == "M_INIT!(core::ptr::addr_of_mut!(P), Streams)"
    bare = b"    M_INIT(x);\n"
    d["spans"][0]["byte_end"] = lo + 6
    assert _turbofish_macro_rule(d, lambda f: bare, _Ctx(target="i386", width=32))[2] is False


def _slot_mutability(src: bytes, name: bytes, expected: str) -> dict:
    at = src.index(b"Some(" + name) + len(b"Some(")
    return _diag(
        "mismatched types",
        spans=[
            _span(
                "src/s.rs", at, at + len(name), is_primary=True, label="types differ in mutability"
            )
        ],
        children=[
            {
                "message": f"expected fn pointer `{expected}`\n   found fn item `...`",
                "level": "note",
                "spans": [],
                "children": [],
            }
        ],
    )


def _apply(src: bytes, edits) -> bytes:
    for e in sorted(edits, key=lambda e: e.byte_start, reverse=True):
        src = src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]
    return src


def test_a_vtable_slot_retypes_a_const_pointer_param_to_mut():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    # dpnet peer.c: `IDirectPlay8Address * const pHostAddr` (a const POINTER to a mutable
    # object) came back `*const IDirectPlay8Address`; the slot says `*mut`. The note resolves
    # aliases (`*mut u32` for DPNHANDLE), so only the pointer prefix is taken from it.
    src = (
        b'unsafe extern "system" fn Connect(\n'
        b"    iface: *mut IPeer,\n"
        b"    desc: *const DESC,\n"
        b"    host: *const IAddr,\n"
        b"    handle: *const DPNHANDLE,\n"
        b"    flags: DWORD,\n"
        b") -> HRESULT { 0 }\n"
        b"static V: Vtbl = Vtbl { Connect: Some(Connect) };\n"
    )
    diag = _slot_mutability(
        src, b"Connect", 'unsafe extern "system" fn(_, _, *mut types_arch::IAddr, *mut u32, _) -> _'
    )
    plan = propose_edits(
        [diag], _reader({"src/s.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert _apply(src, plan.edits) == src.replace(
        b"host: *const IAddr", b"host: *mut IAddr"
    ).replace(b"handle: *const DPNHANDLE", b"handle: *mut DPNHANDLE")


def test_a_vtable_slot_at_another_pointer_depth_stays_red():
    from rustconv.crate_repair import RULE_OBJECT_DEREF

    src = (
        b'unsafe extern "system" fn Get(iface: *mut I, out: *const *const T) -> HRESULT { 0 }\n'
        b"static V: Vtbl = Vtbl { Get: Some(Get) };\n"
    )
    diag = _slot_mutability(src, b"Get", 'unsafe extern "system" fn(_, *mut T) -> _')
    plan = propose_edits(
        [diag], _reader({"src/s.rs": src}), target="amd64", rules=[RULE_OBJECT_DEREF]
    )
    assert not plan.edits


def test_a_raw_pointer_index_is_c_pointer_arithmetic():
    """portcls: `(*Descriptor).Factory.Instances[(*Pin).PinId as usize]` -- a C array member
    bindgen lays out as the pointer it is (E0608, 32 sites)."""
    from rustconv.crate_repair import _Ctx, _pointer_index_rule

    src = b"    x = (*Descriptor).Factory.Instances[(*Pin).PinId as usize].Max;\n"
    start = src.index(b"[(*Pin)")  # rustc's span: the `[idx]` alone
    end = src.index(b"].Max") + 1
    diag = {
        "code": {"code": "E0608"},
        "message": "cannot index into a value of type `*mut PIN_INSTANCE_INFO`",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": end,
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }
    edits, _, handled = _pointer_index_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled
    assert edits[0].replacement == "(*((*Descriptor).Factory.Instances).add((*Pin).PinId as usize))"


def test_a_call_whose_arguments_were_split_off_is_rejoined():
    """portcls's dispatcher.cpp: `Target->DeviceIoControl(DeviceObject, Irp)` came back as
    `((*Target).DeviceIoControl())(DeviceObject, Irp)` at 11 sites."""
    from rustconv.crate_repair import _Ctx, _split_call_rule

    src = b"    return ((*(*Ctx).Target).DeviceIoControl())(DeviceObject, Irp);\n"
    start = src.index(b"DeviceIoControl")
    diag = {
        "code": {"code": "E0061"},
        "message": "this method takes 2 arguments but 0 arguments were supplied",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": start + len(b"DeviceIoControl"),
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }
    edits, _, handled = _split_call_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert handled
    e = edits[0]
    fixed = src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]
    assert fixed == b"    return (*(*Ctx).Target).DeviceIoControl(DeviceObject, Irp);\n"


def test_a_cpp_upcast_along_first_fields_is_a_pointer_cast(tmp_path):
    """portcls: `Pin->Init(m_Port, this, ..)` passes `*mut CPortFilterWaveCyclic` where
    `*mut IPortFilterWaveCyclic` is wanted. The interface is the first field of
    CUnknownImpl, which is the first field of the class: offset 0, so the cast is exact."""
    from rustconv.crate_repair import _Ctx, _local_first_fields, _upcast_at_zero

    src = tmp_path / "src"
    src.mkdir()
    (src / "c.rs").write_text(
        "#[repr(C)]\npub struct CImpl {\n    pub __base0: IFilter,\n    pub m_Ref: LONG,\n}\n"
        "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct CFilter {\n    pub __base0: CImpl,\n}\n"
        "#[repr(C)]\npub struct COther {\n    pub m_Ref: LONG,\n    pub __base1: IFilter,\n}\n"
    )
    ctx = _Ctx(target="amd64", width=64, first_fields=_local_first_fields(tmp_path))
    assert _upcast_at_zero("*mut IFilter", "*mut CFilter", ctx)
    assert _upcast_at_zero("*mut cpp_classes::IFilter", "*mut CImpl", ctx)
    # A base that is NOT at offset 0 needs its path, never a cast.
    assert not _upcast_at_zero("*mut IFilter", "*mut COther", ctx)
    assert not _upcast_at_zero("*mut CFilter", "*mut IFilter", ctx)  # a downcast


def _apply_one(src, edits):
    (e,) = edits
    return src[: e.byte_start] + e.replacement.encode() + src[e.byte_end :]


def _label_mismatch(src, needle, expected, found, code="E0308"):
    start = src.index(needle)
    return {
        "code": {"code": code},
        "message": "mismatched types",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": start + len(needle),
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
                "label": f"expected `{expected}`, found `{found}`",
            }
        ],
    }


def test_one_pointer_level_too_many_is_undone_where_exact():
    """portcls: `addr_of!(ClassId)` of a REFCLSID, and `*KSEVENT_ITEM_IRP_STORAGE!(Irp) = d`
    where the macro is already the dereferenced lvalue."""
    from rustconv.crate_repair import _Ctx, _extra_indirection_rule

    ctx = _Ctx(target="amd64", width=64)
    src = b"    f(Out, core::ptr::addr_of!(ClassId));\n"
    diag = _label_mismatch(
        src, b"core::ptr::addr_of!(ClassId)", "*const _GUID", "*const *const _GUID"
    )
    edits, _, _ = _extra_indirection_rule(diag, lambda f: src, ctx)
    assert _apply_one(src, edits) == b"    f(Out, ClassId);\n"

    src = b"    *KSEVENT_ITEM_IRP_STORAGE!(Irp) = Descriptor as PKSEVENT_ITEM;\n"
    diag = _label_mismatch(src, b"Descriptor as PKSEVENT_ITEM", "KSEVENT_ITEM", "*mut KSEVENT_ITEM")
    edits, _, _ = _extra_indirection_rule(diag, lambda f: src, ctx)
    assert (
        _apply_one(src, edits)
        == b"    KSEVENT_ITEM_IRP_STORAGE!(Irp) = Descriptor as PKSEVENT_ITEM;\n"
    )

    # A plain value one level off is not this rule's: no shape proves the fix.
    src = b"    x = p;\n"
    diag = _label_mismatch(src, b"p", "KSEVENT_ITEM", "*mut KSEVENT_ITEM")
    assert _extra_indirection_rule(diag, lambda f: src, ctx)[0] == []


def test_a_zero_argument_split_call_is_rejoined():
    """portcls: `((*ServiceGroup).RequestService())()` -- E0618, calling the `()` result."""
    from rustconv.crate_repair import _Ctx, _split_call_rule

    src = b"        ((*ServiceGroup).RequestService())();\n"
    start = src.index(b"((*")
    end = src.index(b"())()") + 3
    diag = {
        "code": {"code": "E0618"},
        "message": "expected function, found `()`",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": start,
                "byte_end": end,
                "is_primary": True,
                "line_start": 1,
                "column_start": start + 1,
            }
        ],
    }
    edits, _, _ = _split_call_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert _apply_one(src, edits) == b"        (*ServiceGroup).RequestService();\n"


def test_a_reference_to_an_array_decays_to_a_const_pointer():
    """portcls: the island's `KSSTRING_Pin: &[u16; 39]` passed where `*const u16` is wanted."""
    from rustconv.crate_repair import _array_decay_rule, _Ctx

    ctx = _Ctx(target="amd64", width=64)
    src = b"    f(KSSTRING_Pin, 0);\n"
    diag = _label_mismatch(src, b"KSSTRING_Pin", "*const u16", "&[u16; 39]")
    edits, _, _ = _array_decay_rule(diag, lambda f: src, ctx)
    assert _apply_one(src, edits) == b"    f((KSSTRING_Pin).as_ptr(), 0);\n"
    # Never a `*mut` out of a shared reference.
    diag = _label_mismatch(src, b"KSSTRING_Pin", "*mut u16", "&[u16; 39]")
    assert _array_decay_rule(diag, lambda f: src, ctx)[0] == []


def test_an_immutable_static_borrowed_mutably_becomes_static_mut():
    """portcls: `pub static InterfaceGuids: [GUID; 4]`, then `addr_of_mut!(InterfaceGuids)` --
    C's file-scope `static GUID InterfaceGuids[4]` is assignable."""
    from rustconv.crate_repair import _Ctx, _mut_binding_rule

    src = (
        b"pub static InterfaceGuids: [GUID; 4] = [];\nfn f() { g(addr_of_mut!(InterfaceGuids)); }\n"
    )
    at = src.index(b"addr_of_mut!")
    diag = {
        "code": {"code": "E0596"},
        "message": "cannot borrow immutable static item `InterfaceGuids` as mutable",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": at,
                "byte_end": at + 30,
                "is_primary": True,
                "line_start": 2,
                "column_start": 12,
            }
        ],
    }
    edits, _, _ = _mut_binding_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert _apply_one(src, edits).startswith(b"pub static mut InterfaceGuids: [GUID; 4]")


def test_a_zero_rustc_calls_a_missing_pointer_argument_is_null():
    """portcls: `ADDRESS_AND_SIZE_TO_SPAN_PAGES(0, count)` with BOTH arguments mistyped reads
    to rustc as a shifted call: "argument #1 of type `*mut c_void` is missing" on the `0`."""
    from rustconv.crate_repair import _Ctx, _pointer_cast_rule

    src = b"    (ADDRESS_AND_SIZE_TO_SPAN_PAGES(0, MmGetMdlByteCount(m))) as ULONG;\n"
    zero = src.index(b"(0") + 1
    diag = {
        "code": {"code": "E0308"},
        "message": "arguments to this function are incorrect",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": zero,
                "byte_end": zero + 1,
                "is_primary": False,
                "line_start": 1,
                "column_start": zero + 1,
                "label": "argument #1 of type `*mut c_void` is missing",
            }
        ],
        "children": [],
    }
    edits, _, _ = _pointer_cast_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert _apply_one(src, edits) == (
        b"    (ADDRESS_AND_SIZE_TO_SPAN_PAGES(core::ptr::null_mut(), MmGetMdlByteCount(m)))"
        b" as ULONG;\n"
    )


def test_an_integer_into_a_macro_ported_as_a_pvoid_fn_is_cast_like_the_macro():
    """irpstream: ADDRESS_AND_SIZE_TO_SPAN_PAGES(MmGetMdlByteOffset(Mdl), n) -- the C macro
    casts Va to ULONG_PTR; only an ALL-CAPS (macro) callee qualifies."""
    from rustconv.crate_repair import _Ctx, _pointer_cast_rule

    for callee, ok in (("ADDRESS_AND_SIZE_TO_SPAN_PAGES", True), ("RtlZeroMemory", False)):
        src = f"    {callee}(MmGetMdlByteOffset(Mdl), n);\n".encode()
        diag = _label_mismatch(src, b"MmGetMdlByteOffset(Mdl)", "*mut c_void", "u32")
        edits, _, _ = _pointer_cast_rule(diag, lambda f, s=src: s, _Ctx(target="amd64", width=64))
        if ok:
            assert b"((MmGetMdlByteOffset(Mdl)) as usize as *mut core::ffi::c_void)" in _apply_one(
                src, edits
            )
        else:
            assert not edits


def test_compound_assign_with_an_uninferable_cast_takes_wrapping_self():
    from rustconv.crate_repair import _compound_infer_rule, _Ctx

    src = b"        (*this_).m_Position.WriteOffset += Data as _;\n"
    under = src.index(b"_;")
    diag = {
        "code": {"code": "E0282"},
        "message": "type annotations needed",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": under,
                "byte_end": under + 1,
                "is_primary": True,
                "line_start": 1,
                "column_start": under + 1,
                "label": "cannot infer type",
            }
        ],
    }
    edits, _, _ = _compound_infer_rule(diag, lambda f: src, _Ctx(target="amd64", width=64))
    assert _apply_one(src, edits) == (
        b"        (*this_).m_Position.WriteOffset = ((*this_).m_Position.WriteOffset)"
        b".wrapping_add(Data as _);\n"
    )
    # A place with a CALL in it would be evaluated twice: left red.
    src2 = b"    (*f()).n += Data as _;\n"
    u2 = src2.index(b"_;")
    diag["spans"][0].update(byte_start=u2, byte_end=u2 + 1)
    assert not _compound_infer_rule(diag, lambda f: src2, _Ctx(target="amd64", width=64))[0]


def test_address_of_a_const_pointee_is_the_pointer():
    """rustc blames core's `addr_of_mut!` body; the rule follows the expansion to the call."""
    from rustconv.crate_repair import _const_place_addr_rule, _Ctx

    src = b"    f(core::ptr::addr_of_mut!(*(*PropertySet).Set), x);\n"
    a = src.index(b"core::ptr")
    end = src.index(b", x")
    call = {
        "file_name": "x.rs",
        "byte_start": a,
        "byte_end": end,
        "line_start": 1,
        "column_start": a + 1,
    }
    diag = {
        "code": {"code": "E0596"},
        "message": "cannot borrow `*PropertySet.Set` as mutable, as it is behind a `*const` pointer",
        "spans": [
            {
                "file_name": "/rustc/abc/library/core/src/ptr/mod.rs",
                "byte_start": 1,
                "byte_end": 9,
                "is_primary": True,
                "line_start": 2775,
                "column_start": 1,
                "label": "cannot borrow as mutable",
                "expansion": {"span": call},
            }
        ],
    }
    edits, _, _ = _const_place_addr_rule(
        diag, lambda f: src if f == "x.rs" else None, _Ctx(target="amd64", width=64)
    )
    assert _apply_one(src, edits) == b"    f(((*PropertySet).Set).cast_mut(), x);\n"


def test_a_class_called_like_a_function_is_put_back_as_placement_new(tmp_path):
    from rustconv.crate_repair import _Ctx, _placement_new_rule

    (tmp_path / "src" / "m").mkdir(parents=True)
    (tmp_path / "src" / "lib.rs").write_text("pub mod m;\n")
    (tmp_path / "src" / "m" / "mod.rs").write_text("pub mod mini;\n")
    (tmp_path / "src" / "m" / "mini.rs").write_text(
        'pub unsafe extern "C" fn cxx_operator_new(s: usize, p: POOL_TYPE, t: u32) -> PVOID {}\n'
    )
    src = b"    This = CPortTopology(CPortTopology__new_in_0(NonPagedPool, TAG_PORTCLASS), core::ptr::null_mut());\n"
    s = src.index(b"CPortTopology(")
    diag = {
        "code": {"code": "E0423"},
        "message": "expected function, tuple struct or tuple variant, found struct `CPortTopology`",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": s,
                "byte_end": s + len("CPortTopology"),
                "is_primary": True,
                "line_start": 1,
                "column_start": s + 1,
                "label": "",
            }
        ],
    }
    ctx = _Ctx(target="amd64", width=64, crate_dir=tmp_path)
    edits, _, _ = _placement_new_rule(diag, lambda f: src, ctx)
    assert _apply_one(src, edits) == (
        b"    This = CPortTopology__new_in_0((crate::m::mini::cxx_operator_new("
        b"core::mem::size_of::<CPortTopology>(), (NonPagedPool) as _, (TAG_PORTCLASS) as _))"
        b" as *mut CPortTopology, core::ptr::null_mut());\n"
    )


@pytest.mark.parametrize(
    "src",
    [
        b"    let n = ((*DataFormat).FormatSize) as SIZE_T;\n",  # an enclosing paren
        b"    let n = (*(*Pin).m_Format).FormatSize as usize;\n",  # a field-expression pointer
    ],
)
def test_anon_union_autoref_through_any_pointer_place(src):
    """portcls's pin_* files: rustc's primary span may include a paren around the place, and
    the pointer may be a field expression; rustc's own `(&` insertion bounds the place, and
    its label names the pointee."""
    from rustconv.crate_repair import _anon_union_autoref, _Ctx

    ptr = src.index(b"(*")
    dot = src.index(b").FormatSize") + 1
    prim = ptr - 1 if src[ptr - 1 : ptr] == b"(" else ptr
    diag = {
        "code": {"code": "dangerous_implicit_autorefs"},
        "message": "implicit autoref creates a reference to the dereference of a raw pointer",
        "spans": [
            {
                "file_name": "x.rs",
                "byte_start": prim,
                "byte_end": dot + 11,
                "is_primary": True,
                "line_start": 1,
                "column_start": prim + 1,
                "label": None,
            },
            {
                "file_name": "x.rs",
                "byte_start": ptr + 2,
                "byte_end": dot - 1,
                "is_primary": False,
                "line_start": 1,
                "column_start": 1,
                "label": "this raw pointer has type `*mut types::types_arch::KSDATAFORMAT`",
            },
        ],
        "children": [
            {
                "message": "try using a raw pointer method instead",
                "spans": [
                    {"byte_start": ptr, "byte_end": ptr, "suggested_replacement": "(&"},
                    {"byte_start": dot, "byte_end": dot, "suggested_replacement": ")"},
                ],
            }
        ],
    }
    ctx = _Ctx(
        target="amd64",
        width=64,
        anon_unions={("KSDATAFORMAT", "FormatSize"): "__bindgen_anon_1.FormatSize"},
    )
    edits, _, _ = _anon_union_autoref(diag, lambda f: src, ctx)
    assert b".__bindgen_anon_1.FormatSize" in _apply_one(src, edits)


def test_a_bare_scoped_enum_member_is_named_through_its_enum(tmp_path):
    """usbhub3: `Container` for `HubIdKind::Container`. cppapp defines only HubIdKind_Container;
    rustc's E0425 proves no binding named Container is in scope there."""
    from rustconv.crate_repair import RULE_SCOPED_ENUM_MEMBER, propose_edits

    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "cpp_classes.rs").write_text(
        "pub type HubIdKind = ULONG;\npub const HubIdKind_Device: HubIdKind = 0;\n"
        "pub const HubIdKind_Container: HubIdKind = 3;\npub const Device: u32 = 9;\n"
        "pub struct HubMachine { x: u8 }\npub type HubMachine_Teardown = UCHAR;\n"
        "pub const HubMachine_Teardown_Fatal: HubMachine_Teardown = 1;\n"
        "pub type Verdict = UCHAR;\npub const Verdict_Fatal: Verdict = 2;\n"
        "pub const Verdict_Failed: Verdict = 1;\npub type DsmEvent = UCHAR;\n"
        "pub const DsmEvent_Failed: DsmEvent = 7;\n"
    )
    src = (
        b"fn f() -> u32 { g(Container, Device, Fatal) }\n"
        b"impl HubMachine {\n    fn h() { k(Fatal) }\n}\n"
        b"fn v(Result: *mut Verdict) { *Result = Failed; }\n"
    )
    diags = (
        [
            {
                "level": "error",
                "code": {"code": "E0425"},
                "message": f"cannot find value `{n}` in this scope",
                "spans": [
                    {
                        "file_name": "src/a.rs",
                        "byte_start": src.index(n.encode()),
                        "byte_end": src.index(n.encode()) + len(n),
                        "is_primary": True,
                    }
                ],
            }
            for n in ("Container", "Device")
        ]
        + [
            {
                "level": "error",
                "code": {"code": "E0425"},
                "message": "cannot find value `Fatal` in this scope",
                "spans": [
                    {
                        "file_name": "src/a.rs",
                        "byte_start": at,
                        "byte_end": at + 5,
                        "is_primary": True,
                    }
                ],
            }
            for at in (src.index(b"Fatal"), src.rindex(b"Fatal"))
        ]
        + [
            {
                "level": "error",
                "code": {"code": "E0425"},
                "message": "cannot find value `Failed` in this scope",
                "spans": [
                    {
                        "file_name": "src/a.rs",
                        "byte_start": src.index(b"Failed"),
                        "byte_end": src.index(b"Failed") + 6,
                        "is_primary": True,
                    }
                ],
            }
        ]
    )
    plan = propose_edits(
        diags,
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_SCOPED_ENUM_MEMBER,),
        crate_dir=tmp_path,
    )
    # Device has a bare definition too, so it is not this rule's to decide. `Fatal` in a free
    # fn is Verdict's; inside `impl HubMachine` both Teardown's and Verdict's fit: declined.
    # `Failed` is Verdict's and DsmEvent's; the enclosing fn names Verdict.
    assert sorted((e.original, e.replacement) for e in plan.edits) == [
        ("Container", "HubIdKind_Container"),
        ("Failed", "Verdict_Failed"),
        ("Fatal", "Verdict_Fatal"),
    ]


def test_a_bare_scoped_enum_member_pattern_binds_and_is_named_through_its_enum(tmp_path):
    """usbhub3: `match Kind { Always => .., Legacy => .. }` for C++ `case Gate::Always:`. The
    bare name BINDS (no error), so GateApplies returned TRUE for every gate. rustc's only trace
    is the `unreachable pattern` warning; its "matches any value" span is the binding."""
    from rustconv.crate_repair import RULE_SCOPED_ENUM_PATTERN, propose_edits

    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "cpp_classes.rs").write_text(
        "pub type Gate = UCHAR;\npub const Gate_Always: Gate = 0;\n"
        "pub const Gate_Legacy: Gate = 1;\n"
        "pub const Plain: u32 = 4;\n"
    )
    src = b"fn g(Kind: Gate) -> u8 { match Kind { Always => 1, Legacy => 2, x => 3 } }\n"

    def span(word: bytes, **kw):
        at = src.index(word)
        return {"file_name": "src/a.rs", "byte_start": at, "byte_end": at + len(word), **kw}

    diags = [
        {
            "level": "warning",
            "code": {"code": "unreachable_patterns"},
            "message": "unreachable pattern",
            "spans": [
                span(b"Legacy", is_primary=True, label="no value can reach this"),
                span(b"Always", is_primary=False, label="matches any value"),
            ],
        },
        {  # an ordinary binding after a catch-all is not this rule's: `x` is no enum member
            "level": "warning",
            "code": {"code": "unreachable_patterns"},
            "message": "unreachable pattern",
            "spans": [
                span(b"x =>", is_primary=True, label="no value can reach this"),
                span(b"Always", is_primary=False, label="matches any value"),
            ],
        },
    ]
    diags[1]["spans"][0]["byte_end"] = diags[1]["spans"][0]["byte_start"] + 1
    plan = propose_edits(
        diags,
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_SCOPED_ENUM_PATTERN,),
        crate_dir=tmp_path,
    )
    assert sorted((e.original, e.replacement) for e in plan.edits) == [
        ("Always", "Gate_Always"),
        ("Legacy", "Gate_Legacy"),
    ]
    assert not plan.red  # warnings are never residual RED

    # No `_` arm (C's switch had no default): the catch-all the binding provided is restated.
    src2 = b"fn e(Kind: Gate) {\n    match Kind {\n        Always => {\n            f();\n        }\n    }\n}\n"
    at = src2.index(b"Always")
    diag = {
        "level": "warning",
        "message": "unreachable pattern",
        "spans": [
            {
                "file_name": "src/a.rs",
                "byte_start": at,
                "byte_end": at + 6,
                "is_primary": False,
                "label": "matches any value",
            },
        ],
    }
    plan = propose_edits(
        [diag],
        lambda _n: src2,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_SCOPED_ENUM_PATTERN,),
        crate_dir=tmp_path,
    )
    out = src2
    for e in sorted(plan.edits, key=lambda e: -e.byte_start):
        out = out[: e.byte_start] + e.replacement.encode() + out[e.byte_end :]
    assert out == (
        b"fn e(Kind: Gate) {\n    match Kind {\n        Gate_Always => {\n            f();\n"
        b"        }\n        _ => {}\n    }\n}\n"
    )


def test_an_aggregate_cast_to_a_pointer_is_its_address():
    """usbhub3: `&HubMachine__X` came back as `(X as usize) as *const T`, `X as usize as
    *const T` and `X as _`; E0605 proves the operand is an aggregate value."""
    from rustconv.crate_repair import RULE_AGGREGATE_ADDR_CAST, propose_edits

    src = (
        b"fn f() { t((A as usize) as *const S); t(B as usize as *const S); t(C as _); "
        b"u(x as usize); }"
    )

    def diag(name, to):
        at = src.index(name)
        return {
            "level": "error",
            "code": {"code": "E0605"},
            "message": f"non-primitive cast: `S` as `{to}`",
            "spans": [
                {"file_name": "src/a.rs", "byte_start": at, "byte_end": at + 4, "is_primary": True}
            ],
        }

    plan = propose_edits(
        [
            diag(b"(A as", "usize"),
            diag(b"B as", "usize"),
            diag(b"C as", "*const S"),
            diag(b"x as", "usize"),
        ],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_AGGREGATE_ADDR_CAST,),
    )
    # `x as usize` with no pointer cast after it is not an address: declined.
    assert sorted((e.original, e.replacement) for e in plan.edits) == [
        ("A", "core::ptr::addr_of!(A)"),
        ("B", "core::ptr::addr_of!(B)"),
        ("C", "core::ptr::addr_of!(C)"),
    ]


def test_a_byte_string_one_short_of_its_c_array_gets_the_nul():
    from rustconv.crate_repair import RULE_BYTE_STRING_NUL, propose_edits

    src = b'pub static T: [u8; 13] = *b"hub TT clear";\npub static U: [u8; 9] = *b"abc";\n'

    def diag(lit, want, got):
        at = src.index(lit)
        return {
            "level": "error",
            "code": {"code": "E0308"},
            "message": "mismatched types",
            "spans": [
                {
                    "file_name": "src/a.rs",
                    "byte_start": at,
                    "byte_end": at + len(lit),
                    "is_primary": True,
                    "label": f"expected an array with a size of {want}, "
                    f"found one with a size of {got}",
                }
            ],
        }

    plan = propose_edits(
        [diag(b'*b"hub TT clear"', 13, 12), diag(b'*b"abc"', 9, 3)],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_BYTE_STRING_NUL,),
    )
    assert [e.replacement for e in plan.edits] == ['\\0"']
    assert plan.edits[0].byte_start == src.index(b'r";') + 1  # the closing quote


def test_a_call_through_a_function_pointer_field_unwraps_it():
    """usbhub3: `(*this_).m_Stack.WorkItemAllocate(a, b)` on a bindgen interface struct."""
    from rustconv.crate_repair import RULE_FN_FIELD_CALL, propose_edits

    src = b"fn f() { return (*this_).m_Stack.WorkItemAllocate(\n a, b); g().Slot(1); }"

    def diag(name):
        at = src.index(name)
        return {
            "level": "error",
            "code": {"code": "E0599"},
            "message": "no method named `x` found for struct `S` in the current scope",
            "spans": [
                {
                    "file_name": "src/a.rs",
                    "byte_start": at,
                    "byte_end": at + len(name),
                    "is_primary": True,
                    "label": "field, not a method",
                }
            ],
        }

    plan = propose_edits(
        [diag(b"WorkItemAllocate"), diag(b"Slot")],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_FN_FIELD_CALL,),
    )
    # `g().Slot(1)`: the receiver is a call result, not a place -- declined.
    assert [e.replacement for e in plan.edits] == [
        "((*this_).m_Stack.WorkItemAllocate.unwrap_unchecked())"
    ]


def test_invented_field_names_over_a_positional_initializer_rename_by_slot(tmp_path):
    """smengine.h: `{ Kind, SM_FRAME_INNERMOST, Ev, Target }` came back naming `Flags`/`Ev`."""
    from rustconv.crate_repair import RULE_POSITIONAL_FIELDS, propose_edits

    (tmp_path / "src").mkdir()
    (tmp_path / "src" / "types.rs").write_text(
        "pub struct _SM_RESULT {\n    pub Kind: UCHAR,\n    pub Frame: UCHAR,\n"
        "    pub Event: USHORT,\n    pub Target: *const c_void,\n}\n"
    )
    src = (
        b"fn f() { let r = SM_RESULT { Kind: K as UCHAR, Flags: F, Ev: Ev, Target: T }; }\n"
        b"fn g() { let r = SM_RESULT { Frame: K, Flags: F, Ev: Ev, Target: T }; }\n"
    )

    def diag(name, nth):
        at = [i for i in range(len(src)) if src.startswith(name + b":", i)][nth]
        return {
            "level": "error",
            "code": {"code": "E0560"},
            "message": f"struct `types_arch::_SM_RESULT` has no field named `{name.decode()}`",
            "spans": [
                {
                    "file_name": "src/a.rs",
                    "byte_start": at,
                    "byte_end": at + len(name),
                    "is_primary": True,
                }
            ],
        }

    plan = propose_edits(
        [diag(b"Flags", 0), diag(b"Ev", 0), diag(b"Flags", 1)],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_POSITIONAL_FIELDS,),
        crate_dir=tmp_path,
    )
    # g's literal puts a real field (`Frame`) in Kind's slot: not a positional list, declined.
    assert sorted((e.original, e.replacement) for e in plan.edits) == [
        ("Ev", "Event"),
        ("Flags", "Frame"),
    ]


def test_some_of_an_object_where_its_address_is_wanted_becomes_addr_of():
    from rustconv.crate_repair import RULE_OPTION_FOR_ADDRESS, propose_edits

    src = b"fn f() { t(Some(M__A)); u(Some(g)); }"

    def diag(lit, msg):
        at = src.index(lit)
        return {
            "level": "error",
            "code": {"code": "E0308"},
            "message": "mismatched types",
            "spans": [
                {
                    "file_name": "src/a.rs",
                    "byte_start": at,
                    "byte_end": at + len(lit),
                    "is_primary": True,
                    "label": msg,
                }
            ],
        }

    plan = propose_edits(
        [
            diag(
                b"Some(M__A)",
                "expected `*const SmState`, found `Option<SmState>`",
            ),
            # A payload that is not the pointee: declined.
            diag(b"Some(g)", "expected `*const SmState`, found `Option<fn()>`"),
        ],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_OPTION_FOR_ADDRESS,),
    )
    assert [e.replacement for e in plan.edits] == ["core::ptr::addr_of!(M__A)"]


def test_a_const_eval_error_is_uncovered_not_halting():
    # rustc evaluates statics only after type checking passes, so this uncoded error is what a
    # pass that clears type errors uncovers; counting it as halting reverted vbscript's 739->68.
    const_eval = {
        "level": "error",
        "message": "pointers cannot be cast to integers during const eval",
        "code": None,
        "spans": [],
    }
    parse = {"level": "error", "message": "no rules expected `.`", "code": None, "spans": []}
    from rustconv.crate_repair import count_halting_errors, halting_summaries

    assert count_halting_errors([const_eval]) == 0
    assert count_halting_errors([const_eval, parse]) == 1
    assert halting_summaries([const_eval, parse]) == ["no rules expected `.`"]


def test_a_str_literal_for_a_c_char_pointer_becomes_its_nul_terminated_bytes():
    from rustconv.crate_repair import RULE_STR_LITERAL_C_STRING, propose_edits

    src = 'fn f() { DbgPrint("[mpr] x %S\\n", p); g("caf\\u{e9}"); h("done\\0"); }'.encode()

    def diag(lit, msg):
        at = src.index(lit)
        return {
            "level": "error",
            "code": {"code": "E0308"},
            "message": "mismatched types",
            "spans": [
                {
                    "file_name": "src/a.rs",
                    "byte_start": at,
                    "byte_end": at + len(lit),
                    "is_primary": True,
                    "label": msg,
                }
            ],
        }

    plan = propose_edits(
        [
            diag(b'"[mpr] x %S\\n"', "expected `*const i8`, found `&str`"),
            # Not ASCII-spellable as a byte string: declined.
            diag(b'"caf\\u{e9}"', "expected `*const i8`, found `&str`"),
            # Already NUL-terminated: no second NUL.
            diag(b'"done\\0"', "expected `*mut u8`, found `&'static str`"),
        ],
        lambda _n: src,
        target="x86_64-pc-windows-gnu",
        rules=(RULE_STR_LITERAL_C_STRING,),
    )
    assert [e.replacement for e in plan.edits] == [
        'b"[mpr] x %S\\n\\0".as_ptr() as *const i8',
        'b"done\\0".as_ptr() as *mut u8',
    ]


def test_a_constant_expression_operand_is_cast_not_the_signed_side():
    # vbscript lex: `sign * e + exp > INT_MAX / 100` -- rustc blames `INT_MAX / 100` (u32, the
    # bindgen type of the #define). The constant side must take the signed type; promoting the
    # signed side to u32 made every negative exponent huge and rejected `56.789e-2` at runtime.
    from rustconv.crate_repair import _constant_expression_value

    consts = {"INT_MAX": 2147483647, "A": 1, "B": 4}
    assert _constant_expression_value("INT_MAX / 100", consts) == 21474836
    assert _constant_expression_value("(A | B) << 2", consts) == 20
    assert _constant_expression_value("-7 / A", consts) == -7
    assert _constant_expression_value("(0 - 7) / B", consts) == -1  # C truncates toward zero
    assert _constant_expression_value("100u32 * A", consts) == 100
    assert _constant_expression_value("42", consts) is None  # no named constant
    assert _constant_expression_value("x / 100", consts) is None  # unknown name
    assert _constant_expression_value("f(A)", consts) is None
    assert _constant_expression_value("A / 0", consts) is None


def test_sibling_declared_type_keeps_a_path_type_whole():
    """`nFolder: core::ffi::c_int` once came back as `core`: `(CSIDL_FOLDER_MASK as core)`."""
    from rustconv.crate_repair import _sibling_declared_type

    src = b"fn f(nFolder: core::ffi::c_int) { if nFolder & CSIDL_FOLDER_MASK != 0 {} }"
    start = src.index(b"CSIDL_FOLDER_MASK")
    end = start + len(b"CSIDL_FOLDER_MASK")
    assert _sibling_declared_type(src, start, end) == "core::ffi::c_int"
